use std::path::PathBuf;

use redsun_reports::plugins::PluginsReport;
use studio_core::Failure;

#[tauri::command]
async fn read_plugins(folder: String) -> Result<PluginsReport, Failure> {
    tauri::async_runtime::spawn_blocking(move || studio_core::read_plugins(&PathBuf::from(folder)))
        .await
        .unwrap_or_else(|error| {
            Err(Failure::CommandFailed {
                code: None,
                detail: format!("Redsun Studio stopped while reading the folder: {error}"),
            })
        })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![read_plugins])
        .run(tauri::generate_context!())
        .expect("error while running Redsun Studio");
}
