use std::path::PathBuf;
use std::sync::Mutex;

use peel_core::{SUPPORTED_FORMATS, default_output_dir, detect_archive, extract_archive};
use serde::Serialize;
use tauri::{Emitter, Manager};

#[derive(Default)]
struct OpenedArchives {
    paths: Mutex<Vec<String>>,
}

#[derive(Debug, Serialize)]
struct ArchiveInfo {
    path: String,
    kind: Option<String>,
    supported: bool,
    default_output: String,
}

#[derive(Debug, Serialize)]
struct ExtractionResult {
    archive: String,
    output: String,
}

#[tauri::command]
fn supported_formats() -> Vec<String> {
    SUPPORTED_FORMATS
        .iter()
        .map(|format| (*format).to_owned())
        .collect()
}

#[tauri::command]
fn inspect_archive(path: String) -> ArchiveInfo {
    let archive = PathBuf::from(&path);
    let kind = detect_archive(&archive);

    ArchiveInfo {
        path,
        kind: kind.map(|kind| kind.to_string()),
        supported: kind.is_some(),
        default_output: default_output_dir(&archive).display().to_string(),
    }
}

#[tauri::command]
fn extract_to(path: String, output: Option<String>) -> Result<ExtractionResult, String> {
    let archive = PathBuf::from(&path);
    let output = output
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| default_output_dir(&archive));

    extract_archive(&archive, &output).map_err(|error| error.to_string())?;

    Ok(ExtractionResult {
        archive: archive.display().to_string(),
        output: output.display().to_string(),
    })
}

#[tauri::command]
fn take_opened_archives(state: tauri::State<'_, OpenedArchives>) -> Vec<String> {
    let mut paths = state.paths.lock().expect("opened archive state poisoned");
    std::mem::take(&mut *paths)
}

pub fn extract_archives_to_sibling(archives: &[PathBuf]) -> Result<(), String> {
    for archive in archives {
        let output = default_output_dir(archive);
        extract_archive(archive, &output)
            .map_err(|error| format!("failed to extract {}: {error}", archive.display()))?;
    }

    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(OpenedArchives::default())
        .invoke_handler(tauri::generate_handler![
            extract_to,
            inspect_archive,
            supported_formats,
            take_opened_archives,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Tauri application")
        .run(handle_run_event);
}

#[cfg(target_os = "macos")]
fn handle_run_event(app: &tauri::AppHandle, event: tauri::RunEvent) {
    if let tauri::RunEvent::Opened { urls } = event {
        let paths = urls.iter().filter_map(file_url_to_path).collect::<Vec<_>>();

        if paths.is_empty() {
            return;
        }

        {
            let state = app.state::<OpenedArchives>();
            let mut opened_paths = state.paths.lock().expect("opened archive state poisoned");
            opened_paths.extend(paths.iter().cloned());
        }

        if let Some(window) = app.get_webview_window("main") {
            let _ = window.emit("archives-opened", paths);
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn handle_run_event(_: &tauri::AppHandle, _: tauri::RunEvent) {}

#[cfg(target_os = "macos")]
fn file_url_to_path(url: &tauri::Url) -> Option<String> {
    if url.scheme() == "file" {
        return url
            .to_file_path()
            .ok()
            .map(|path| path.display().to_string());
    }

    Some(url.to_string())
}
