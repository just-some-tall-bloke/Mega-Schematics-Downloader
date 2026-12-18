#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use cloud::{Entry, Library};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Manager, State};

struct Session {
    base: PathBuf,
    library: Option<Arc<Library>>,
}
type AppState<'a> = State<'a, Mutex<Session>>;
#[derive(serde::Serialize)]
struct Listing {
    base: PathBuf,
    entries: Vec<Entry>,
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
    state.lock().unwrap().library = Some(library);
    Ok(Listing { base, entries })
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
    state.lock().unwrap().base = base.clone();
    Ok(Some(Listing { base, entries }))
}

#[tauri::command]
async fn download(state: AppState<'_>, id: String) -> Result<(), String> {
    let (library, base) = snapshot(&state)?;
    library
        .save(&id, &base)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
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
        "github" => "https://github.com/KiKiHUN1/Mega-Schematics-Downloader",
        "issues" => "https://github.com/KiKiHUN1/Mega-Schematics-Downloader/issues/new/choose",
        "updates" => "https://github.com/KiKiHUN1/Mega-Schematics-Downloader/releases",
        _ => return Err("Unknown page".into()),
    };
    open::that(url).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(Mutex::new(Session {
                base: app.path().download_dir()?,
                library: None,
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            refresh,
            destination,
            download,
            reveal,
            link
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Schematics");
}
