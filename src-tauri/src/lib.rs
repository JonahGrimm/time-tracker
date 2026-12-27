mod settings;
mod workbook;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            settings::get_settings,
            settings::set_workbook_path,
            workbook::create_workbook,
            workbook::open_workbook,
            workbook::get_tracking_state,
            workbook::start_tracking,
            workbook::stop_tracking,
            workbook::get_hourly_rate,
            workbook::set_hourly_rate,
            workbook::get_workbook_totals,
            workbook::get_sessions,
            ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application")
}
