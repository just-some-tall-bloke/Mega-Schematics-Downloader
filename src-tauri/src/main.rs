#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use cloud::{CancellationToken, Entry, Library};
use std::{io::Write, path::Path};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Manager, State};

struct Session {
    base: PathBuf,
    preference: PathBuf,
    fallback: bool,
    active: Option<(String, CancellationToken)>,
    library: Option<Arc<Library>>,
}
type AppState<'a> = State<'a, Mutex<Session>>;
#[derive(serde::Serialize)]
struct Listing {
    base: PathBuf,
    fallback: bool,
    entries: Vec<Entry>,
}

fn restore(file: &Path, default: PathBuf) -> (PathBuf, bool) {
    match std::fs::read_to_string(file).map(PathBuf::from) {
        Ok(dir) if dir.is_absolute() && dir.is_dir() => (dir, false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (default, false),
        _ => (default, true),
    }
}

fn remember(file: &Path, dir: &Path) -> std::io::Result<()> {
    let parent = file.parent().unwrap();
    std::fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(
        dir.to_str()
            .ok_or(std::io::ErrorKind::InvalidInput)?
            .as_bytes(),
    )?;
    tmp.persist(file)?;
    Ok(())
}

fn snapshot(state: &AppState) -> Result<(Arc<Library>, PathBuf), String> {
    let s = state.lock().unwrap();
    Ok((s.library.clone().ok_or("Refresh first")?, s.base.clone()))
}

#[tauri::command]
async fn refresh(state: AppState<'_>) -> Result<Listing, String> {
    let library = Arc::new(Library::load().await.map_err(|e| e.to_string())?);
    let base = state.lock().unwrap().base.clone();
    let entries = library.entries(&base);
    let mut session = state.lock().unwrap();
    session.library = Some(library);
    Ok(Listing {
        base,
        entries,
        fallback: session.fallback,
    })
}

#[tauri::command]
async fn destination(state: AppState<'_>) -> Result<Option<Listing>, String> {
    let (library, current) = snapshot(&state)?;
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_directory(current)
        .pick_folder()
        .await
    else {
        return Ok(None);
    };
    let base = folder.path().to_owned();
    let entries = library.entries(&base);
    let mut session = state.lock().unwrap();
    if session.active.is_some() {
        return Err("Wait for downloads to finish".into());
    }
    remember(&session.preference, &base)
        .map_err(|e| format!("Cannot save download location: {e}"))?;
    session.base = base.clone();
    session.fallback = false;
    Ok(Some(Listing {
        base,
        entries,
        fallback: false,
    }))
}

#[derive(serde::Serialize)]
struct Failure {
    message: String,
    retryable: bool,
}

#[tauri::command]
async fn download(
    state: AppState<'_>,
    id: String,
    request: String,
    progress: tauri::ipc::Channel<u64>,
) -> Result<(), Failure> {
    let token = CancellationToken::new();
    let (library, base) = {
        let mut session = state.lock().unwrap();
        if session.active.is_some() {
            return Err(Failure {
                message: "Download already running".into(),
                retryable: false,
            });
        }
        let library = session.library.clone().ok_or_else(|| Failure {
            message: "Refresh first".into(),
            retryable: false,
        })?;
        session.active = Some((request, token.clone()));
        (library, session.base.clone())
    };
    // Signal registration before the UI sends any pending cancellation.
    let report = |bytes| {
        if progress.send(bytes).is_err() {
            token.cancel()
        }
    };
    report(0);
    let result = library.save(&id, &base, &token, report).await;
    state.lock().unwrap().active = None;
    result.map(|_| ()).map_err(|e| Failure {
        message: e.to_string(),
        retryable: cloud::retryable(&e),
    })
}

#[tauri::command]
fn cancel(state: AppState<'_>, request: String) {
    if let Some((active, token)) = &state.lock().unwrap().active {
        if active == &request {
            token.cancel()
        }
    }
}

#[tauri::command]
fn reveal(state: AppState<'_>, id: Option<String>) -> Result<(), String> {
    let (library, base) = snapshot(&state)?;
    if let Some(id) = id {
        let path = library.saved(&id, &base).map_err(|e| e.to_string())?;
        #[cfg(windows)]
        return std::process::Command::new("explorer.exe")
            .arg("/select,")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string());
        #[cfg(not(windows))]
        return open::that(path.parent().unwrap()).map_err(|e| e.to_string());
    }
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    open::that(base).map_err(|e| e.to_string())
}

#[tauri::command]
fn link(page: String) -> Result<(), String> {
    let url = match page.as_str() {
        "upload" => "https://mega.nz/filerequest/lLMk9FqdQ_E",
        "github" => "https://github.com/just-some-tall-bloke/Mega-Schematics-Downloader",
        "issues" => "https://github.com/KiKiHUN1/Mega-Schematics-Downloader/issues/new/choose",
        "updates" => "https://github.com/just-some-tall-bloke/Mega-Schematics-Downloader/releases",
        _ => return Err("Unknown page".into()),
    };
    open::that(url).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let preference = app.path().app_config_dir()?.join("download-folder.txt");
            let (base, fallback) = restore(&preference, app.path().download_dir()?);
            app.manage(Mutex::new(Session {
                base,
                preference,
                fallback,
                active: None,
                library: None,
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            refresh,
            destination,
            download,
            cancel,
            reveal,
            link
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Schematics");
}

#[test]
fn remembers_changes_and_handles_missing_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("config/download-folder.txt");
    let default = tmp.path().to_owned();
    assert_eq!(restore(&file, default.clone()), (default.clone(), false));
    remember(&file, &default).unwrap();
    let custom = tempfile::tempdir_in(&default).unwrap();
    remember(&file, custom.path()).unwrap();
    assert_eq!(
        restore(&file, default.clone()),
        (custom.path().to_owned(), false)
    );
    drop(custom);
    assert_eq!(restore(&file, default.clone()), (default, true));
}
