
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tauri::{AppHandle, Manager};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct UserSettings {
    pub workbook_path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SettingsState {
    pub workbook_path: Option<String>,
    pub workbook_exists: bool,
}

fn settings_file(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let directory = app.path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    fs::create_dir_all(&directory)
        .map_err(|e| e.to_string())?;

    Ok(directory.join("settings.json"))
}

fn read_settings(app: &AppHandle) -> Result<UserSettings, String> {
    let path = settings_file(app)?;

    if !path.exists() {
        return Ok(UserSettings::default());
    }

    let contents = fs::read_to_string(path)
        .map_err(|e| e.to_string())?;

    serde_json::from_str(&contents)
        .map_err(|e| e.to_string())
}

fn write_settings(
    app: &AppHandle,
    settings: &UserSettings
) -> Result<(), String> {
    let path = settings_file(app)?;

    let contents = serde_json::to_string_pretty(settings)
        .map_err(|e| e.to_string())?;

    fs::write(path, contents)
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<SettingsState, String> {
    let settings = read_settings(&app)?;

    let workbook_exists = settings.workbook_path
        .as_ref()
        .map(|p| Path::new(p).is_file())
        .unwrap_or(false);

    Ok(SettingsState {
        workbook_path: settings.workbook_path,
        workbook_exists,
    })
}

#[tauri::command]
pub fn set_workbook_path(
    app: AppHandle,
    path: String
) -> Result<SettingsState, String> {
    if !Path::new(&path).is_file() {
        return Err("Selected workbook does not exist.".into());
    }

    if Path::new(&path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| !e.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(true)
    {
        return Err("Selected file must be an XLSX workbook.".into());
    }

    let settings = UserSettings {
        workbook_path: Some(path),
    };

    write_settings(&app, &settings)?;

    get_settings(app)
}
