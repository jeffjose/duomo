mod apps;
mod search;

use apps::AppEntry;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

struct AppState {
    apps: Vec<AppEntry>,
}

#[tauri::command]
fn search_apps(query: &str, state: tauri::State<'_, Mutex<AppState>>) -> Vec<AppEntry> {
    let state = state.lock().unwrap();
    search::fuzzy_search(query, &state.apps)
}

#[tauri::command]
fn launch_app(exec: &str) -> Result<(), String> {
    apps::launch_app(exec)
}

fn toggle_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.center();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_list = apps::scan_desktop_entries();
    log::info!("Scanned {} desktop entries", app_list.len());

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(Mutex::new(AppState { apps: app_list }))
        .invoke_handler(tauri::generate_handler![search_apps, launch_app])
        .setup(|app| {
            let super_space =
                Shortcut::new(Some(Modifiers::SUPER), Code::Space);
            let super_d =
                Shortcut::new(Some(Modifiers::SUPER), Code::KeyD);

            let handle = app.handle().clone();
            app.global_shortcut().on_shortcut(super_space, {
                let handle = handle.clone();
                move |_app, _shortcut, _event| {
                    toggle_window(&handle);
                }
            })?;

            app.global_shortcut().on_shortcut(super_d, {
                let handle = handle.clone();
                move |_app, _shortcut, _event| {
                    toggle_window(&handle);
                }
            })?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
