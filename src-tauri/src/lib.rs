mod apps;
mod search;

use apps::AppEntry;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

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

#[tauri::command]
fn hide_window(window: tauri::Window) {
    eprintln!("[duomo] hide_window called from frontend");
    let _ = window.hide();
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        eprintln!("[duomo] show_window");
        let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize { width: 640.0, height: 48.0 }));
        let _ = window.center();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn toggle_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        eprintln!("[duomo] toggle_window: visible={visible}");
        if visible {
            let _ = window.hide();
        } else {
            show_window(app);
        }
    } else {
        eprintln!("[duomo] toggle_window: window 'main' not found!");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_list = apps::scan_desktop_entries();
    eprintln!("[duomo] Scanned {} desktop entries", app_list.len());

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(Mutex::new(AppState { apps: app_list }))
        .invoke_handler(tauri::generate_handler![search_apps, launch_app, hide_window])
        .setup(|app| {
            eprintln!("[duomo] Setting up global shortcuts...");

            let alt_space =
                Shortcut::new(Some(Modifiers::ALT), Code::Space);
            let super_d =
                Shortcut::new(Some(Modifiers::SUPER), Code::KeyD);

            let handle = app.handle().clone();

            match app.global_shortcut().on_shortcut(alt_space, {
                let handle = handle.clone();
                move |_app, _shortcut, event| {
                    if event.state() != ShortcutState::Pressed { return; }
                    eprintln!("[duomo] Alt+Space pressed");
                    toggle_window(&handle);
                }
            }) {
                Ok(_) => eprintln!("[duomo] Registered Alt+Space"),
                Err(e) => eprintln!("[duomo] Failed to register Alt+Space: {e}"),
            }

            match app.global_shortcut().on_shortcut(super_d, {
                let handle = handle.clone();
                move |_app, _shortcut, event| {
                    if event.state() != ShortcutState::Pressed { return; }
                    eprintln!("[duomo] Super+D pressed");
                    toggle_window(&handle);
                }
            }) {
                Ok(_) => eprintln!("[duomo] Registered Super+D"),
                Err(e) => eprintln!("[duomo] Failed to register Super+D: {e}"),
            }

            eprintln!("[duomo] Setup complete. Waiting for hotkeys...");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
