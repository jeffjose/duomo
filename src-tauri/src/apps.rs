use freedesktop_desktop_entry::{default_paths, get_languages_from_env, Iter};
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub description: String,
}

pub fn scan_desktop_entries() -> Vec<AppEntry> {
    let locales = get_languages_from_env();
    let mut apps = Vec::new();

    for entry in Iter::new(default_paths()).entries(Some(&locales)) {
        if entry.no_display() || entry.hidden() {
            continue;
        }
        if entry.type_() != Some("Application") {
            continue;
        }
        let Some(name) = entry.name(&locales) else {
            continue;
        };
        let Some(raw_exec) = entry.exec() else {
            continue;
        };

        apps.push(AppEntry {
            id: entry.id().to_string(),
            name: name.to_string(),
            exec: clean_exec(raw_exec),
            icon: entry.icon().unwrap_or_default().to_string(),
            description: entry
                .comment(&locales)
                .map(|c| c.to_string())
                .unwrap_or_default(),
        });
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps.dedup_by(|a, b| a.id == b.id);
    apps
}

/// Strip freedesktop field codes (%u, %U, %f, %F, %i, %c, %k, etc.) from Exec lines.
fn clean_exec(exec: &str) -> String {
    exec.split_whitespace()
        .filter(|token| !token.starts_with('%'))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn launch_app(exec: &str) -> Result<(), String> {
    use std::process::Stdio;
    Command::new("sh")
        .arg("-c")
        .arg(exec)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to launch: {}", e))?;
    Ok(())
}
