use anyhow::{ensure, Context, Result};
use std::path::{Path, PathBuf};
use tokio_util::compat::TokioAsyncWriteCompatExt;
pub use tokio_util::sync::CancellationToken;

pub fn retryable(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<mega::Error>(),
        Some(
            mega::Error::ReqwestError { .. }
                | mega::Error::MaxRetriesReached
                | mega::Error::CondensedMacMismatch
                | mega::Error::IoError { .. }
        )
    )
}

pub struct Library(mega::Client, mega::Nodes);

#[derive(serde::Serialize)]
pub struct Entry {
    pub id: String,
    pub parent: Option<String>,
    pub name: String,
    pub size: u64,
    pub folder: bool,
    pub saved: bool,
}

fn validate(name: &str) -> Result<()> {
    let stem = name
        .split('.')
        .next()
        .unwrap()
        .trim_end()
        .to_ascii_uppercase();
    ensure!(
        !name.is_empty()
            && !name.ends_with(['.', ' '])
            && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
            && !name.chars().any(char::is_control)
            && !matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            )
            && !((stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.chars().count() == 4
                && stem.ends_with(char::is_numeric)),
        "Unsafe filename: {name}"
    );
    Ok(())
}

impl Library {
    pub async fn load() -> Result<Self> {
        let (client, nodes) = fetch().await?;
        ensure!(nodes.roots().count() == 1, "Expected one shared folder");
        Ok(Self(client, nodes))
    }
    fn relative<'a>(&'a self, mut node: &'a mega::Node) -> Result<PathBuf> {
        let mut parts = vec![];
        loop {
            validate(node.name())?;
            parts.push(node.name());
            ensure!(parts.len() < 128, "Invalid folder depth");
            let Some(id) = node.parent() else { break };
            // The public root can reference a private parent outside this share.
            let Some(parent) = self.1.get_node_by_handle(id) else {
                break;
            };
            node = parent;
        }
        Ok(parts.into_iter().rev().collect())
    }
    pub fn entries(&self, base: &Path) -> Vec<Entry> {
        self.1
            .iter()
            .map(|n| Entry {
                id: n.handle().into(),
                parent: n
                    .parent()
                    .filter(|id| self.1.get_node_by_handle(id).is_some())
                    .map(String::from),
                name: n.name().into(),
                size: n.size(),
                folder: !n.kind().is_file(),
                saved: n.kind().is_file()
                    && self.relative(n).is_ok_and(|p| {
                        base.join(p)
                            .metadata()
                            .is_ok_and(|m| m.is_file() && m.len() == n.size())
                    }),
            })
            .collect()
    }
    pub async fn save(
        &self,
        id: &str,
        base: &Path,
        cancel: &CancellationToken,
        progress: impl Fn(u64),
    ) -> Result<PathBuf> {
        let node = self
            .1
            .get_node_by_handle(id)
            .context("Refresh the library and try again")?;
        ensure!(node.kind().is_file(), "Select a file");
        let relative = self.relative(node)?;
        std::fs::create_dir_all(base)?;
        let root = base.canonicalize()?;
        let mut dir = root.clone();
        for part in relative.parent().unwrap().iter() {
            dir.push(part);
            std::fs::create_dir_all(&dir)?;
            ensure!(
                dir.canonicalize()?.starts_with(&root),
                "Folder points outside destination"
            );
        }
        let path = dir.join(node.name());
        ensure!(
            !path.try_exists()?,
            "File already exists. Choose another destination."
        );
        let temp = tempfile::NamedTempFile::new_in(dir)?;
        let mut writer = tokio::fs::File::from_std(temp.reopen()?);
        {
            let mut written = 0;
            let mut last = std::time::Instant::now();
            let tracked = tokio_util::io::InspectWriter::new(&mut writer, |chunk| {
                let first = written == 0;
                written += chunk.len() as u64;
                if first || last.elapsed().as_millis() >= 120 {
                    progress(written);
                    last = std::time::Instant::now();
                }
            });
            tokio::select! {
                biased;
                _ = cancel.cancelled() => anyhow::bail!("Cancelled"),
                result = self.0.download_node(node, tracked.compat_write()) => result?,
            }
        }
        writer.sync_all().await?;
        drop(writer);
        ensure!(
            temp.as_file().metadata()?.len() == node.size(),
            "Incomplete download"
        );
        ensure!(!cancel.is_cancelled(), "Cancelled");
        temp.persist_noclobber(&path)?;
        progress(node.size());
        Ok(base.join(relative))
    }
    pub fn saved(&self, id: &str, base: &Path) -> Result<PathBuf> {
        let node = self.1.get_node_by_handle(id).context("Unknown file")?;
        let path = base.join(self.relative(node)?);
        ensure!(
            path.is_file() && path.canonicalize()?.starts_with(base.canonicalize()?),
            "File missing or outside destination"
        );
        Ok(path)
    }
}

#[test]
fn rejects_unsafe_names() {
    for name in ["..", "a/b", "a\\b", "C:evil", "NUL.pdf", "com1", "a."] {
        assert!(validate(name).is_err());
    }
    assert!(validate("ThinkPad T480 (Rev. 2).pdf").is_ok());
}
pub async fn fetch() -> Result<(mega::Client, mega::Nodes)> {
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()?;
    let client = mega::Client::builder().https(true).build(http)?;
    let nodes = client
        .fetch_public_nodes("https://mega.nz/folder/EWFAzKIT#uUGjAxvc8TlpnQVLUHl5wg")
        .await?;
    Ok((client, nodes))
}

#[tokio::test]
#[ignore]
async fn live() -> Result<()> {
    let lib = Library::load().await?;
    let nodes = &lib.1;
    println!(
        "{} entries, roots {:?}",
        nodes.iter().count(),
        nodes.roots().map(|n| n.name()).collect::<Vec<_>>()
    );
    let node = nodes
        .iter()
        .filter(|n| {
            (1_000_000..2_000_000).contains(&n.size()) && n.name().to_lowercase().ends_with(".pdf")
        })
        .min_by_key(|n| n.size())
        .unwrap();
    let id = node.handle().to_owned();
    println!("Testing a {} byte PDF", node.size());
    let tmp = tempfile::tempdir()?;
    let cancelled = CancellationToken::new();
    assert_eq!(
        lib.save(&id, tmp.path(), &cancelled, |written| {
            assert!(written > 0 && written < node.size());
            cancelled.cancel()
        })
        .await
        .unwrap_err()
        .to_string(),
        "Cancelled"
    );
    let folder = tmp.path().join(lib.relative(node)?);
    assert_eq!(folder.parent().unwrap().read_dir()?.count(), 0);
    let token = CancellationToken::new();
    let bytes = std::cell::Cell::new(0);
    let path = lib.save(&id, tmp.path(), &token, |n| bytes.set(n)).await?;
    assert_eq!(bytes.get(), node.size());
    assert_eq!(lib.saved(&id, tmp.path())?, path);
    assert!(lib.save(&id, tmp.path(), &token, |_| {}).await.is_err());
    assert!(lib
        .entries(tmp.path())
        .iter()
        .any(|e| e.id == id && e.saved));
    Ok(())
}
