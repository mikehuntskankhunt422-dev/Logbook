// Tonewell's desktop app: the editor in tonewell/web, in its own window, plus two things a web
// page can't do on its own: a real "Save as" dialog for exports, and opening the pictures the
// person chose with "Open with Tonewell".
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

/// The pictures given on the command line ("Open with", or dropped on the app's icon).
struct Opened(Mutex<Vec<PathBuf>>);

const PICTURES: [&str; 7] = ["jpg", "jpeg", "png", "webp", "bmp", "gif", "avif"];

fn is_picture(p: &PathBuf) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| PICTURES.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// The file name the page sends, percent-encoded so any name fits in a header.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Asks where to save an export (the page sends the file's bytes and suggested name) and writes
/// it there. False when the person cancels.
#[tauri::command]
async fn save_file(app: tauri::AppHandle, request: Request<'_>) -> Result<bool, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("No file was sent.".into());
    };
    let name = request
        .headers()
        .get("x-file-name")
        .and_then(|v| v.to_str().ok())
        .map(percent_decode)
        .unwrap_or_else(|| "picture.jpg".into());
    let ext = name.rsplit('.').next().unwrap_or("jpg").to_ascii_lowercase();
    let kind = match ext.as_str() {
        "png" => "PNG image",
        "webp" => "WebP image",
        "json" => "Tonewell filters",
        _ => "JPEG image",
    };
    let picked = app
        .dialog()
        .file()
        .set_title("Save")
        .set_file_name(&name)
        .add_filter(kind, &[ext.as_str()])
        .blocking_save_file();
    let Some(path) = picked else { return Ok(false) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| format!("Couldn't save {}: {e}", path.display()))?;
    Ok(true)
}

/// The names of the pictures Tonewell was opened with.
#[tauri::command]
fn opened_names(opened: tauri::State<'_, Opened>) -> Vec<String> {
    opened
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
        .collect()
}

/// One of those pictures' bytes. Only those files can be read.
#[tauri::command]
fn opened_file(index: usize, opened: tauri::State<'_, Opened>) -> Result<Response, String> {
    let path = opened.0.lock().unwrap().get(index).cloned().ok_or("No such picture.")?;
    let bytes = std::fs::read(&path).map_err(|e| format!("Couldn't open {}: {e}", path.display()))?;
    Ok(Response::new(bytes))
}

fn main() {
    let files: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| is_picture(p) && p.is_file())
        .collect();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Opened(Mutex::new(files)))
        .invoke_handler(tauri::generate_handler![save_file, opened_names, opened_file])
        .setup(|app| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_focus();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Tonewell couldn't start");
}
