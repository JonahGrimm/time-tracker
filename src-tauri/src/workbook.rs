use std::path::Path;
use tauri::AppHandle;
use umya_spreadsheet::*;
use umya_spreadsheet::structs::HorizontalAlignmentValues;
use chrono::{Local, NaiveDate, NaiveTime, TimeZone};
use serde::Serialize;

#[tauri::command]
pub fn open_workbook(path: String) -> Result<(), String> {
    let file_path = Path::new(&path);

    if !file_path.is_file() {
        return Err("The selected timesheet does not exist.".into());
    }

    if file_path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| !ext.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(true)
    {
        return Err("The selected file is not an XLSX workbook.".into());
    }

    open::that(file_path)
        .map_err(|e| format!("Failed to open workbook: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn create_workbook(
    app: AppHandle,
    path: String,
    hourly_rate: f64,
) -> Result<crate::settings::SettingsState, String> {
    let file_path = Path::new(&path);

    // Validate the destination.
    if file_path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| !ext.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(true)
    {
        return Err("The workbook must have an .xlsx extension.".into());
    }

    if !hourly_rate.is_finite() || hourly_rate < 0.0 {
        return Err("Hourly rate must be a valid non-negative number.".into());
    }

    // Create a new workbook with its default worksheet.
    let mut book = new_file();

    let sheet = book
        .sheet_by_name_mut("Sheet1")
        .map_err(|e| format!("Could not access the default worksheet: {}", e))?;
    
    let mut center_style = Style::default();
    center_style.alignment_mut().set_horizontal(HorizontalAlignmentValues::Center);
    
    // Entry columns.
    sheet.cell_mut("A1").set_value("Date");
    sheet.cell_mut("B1").set_value("Start Time");
    sheet.cell_mut("C1").set_value("End Time");
    sheet.cell_mut("D1").set_value("Duration");
    sheet.cell_mut("E1").set_value("Notes");

    // Summary columns.
    sheet.cell_mut("G1").set_value("Total Hours");
    sheet.cell_mut("G2").set_formula("SUM(D:D)");
    sheet.cell_mut("G2").set_formula_result_number(0.0);
    sheet.set_style("G2", center_style.clone());

    sheet.cell_mut("H1").set_value("Rate");
    sheet.cell_mut("H2").set_value_number(hourly_rate);

    sheet.cell_mut("I1").set_value("Invoice Total");
    sheet.cell_mut("I2").set_formula("G2*H2");
    sheet.cell_mut("I2").set_formula_result_number(0.0);
    
    // Style the entire top row.
    let mut header_style = Style::default();
    header_style.set_background_color("FF2F75B5");
    header_style.alignment_mut().set_horizontal(HorizontalAlignmentValues::Center);
    header_style
        .font_mut()
        .set_bold(true)
        .set_size(13.0);
    header_style
        .font_mut()
        .color_mut()
        .set_argb_str("FFFFFFFF");
    sheet.set_style_by_range("A1:I1", &header_style);
    
    // Currency formatting.
    let mut currency_style = Style::default();
    currency_style.number_format_mut()
                  .set_format_code("$#,##0.00");
    currency_style.alignment_mut().set_horizontal(
                      HorizontalAlignmentValues::Center
                  );
    sheet.set_style("H2", currency_style.clone());
    sheet.set_style("I2", currency_style);
    
    // Column widths.
    sheet.column_dimension_mut("A").set_width(12.0);
    sheet.column_dimension_mut("B").set_width(11.5);
    sheet.column_dimension_mut("C").set_width(11.5);
    sheet.column_dimension_mut("D").set_width(11.5);
    sheet.column_dimension_mut("E").set_width(48.0);
    sheet.column_dimension_mut("G").set_width(15.0);
    sheet.column_dimension_mut("H").set_width(9.0);
    sheet.column_dimension_mut("I").set_width(16.0);
    
    // A and B: Right aligned
    for col in ["A", "B"] {
        sheet
            .column_dimension_mut(col)
            .style_mut()
            .alignment_mut()
            .set_horizontal(HorizontalAlignmentValues::Right);
    }
    // D and G: Display up to 2 decimal places, centered
    let mut decimal_style = Style::default();
    decimal_style.number_format_mut().set_format_code("0.##");
    decimal_style.alignment_mut().set_horizontal(HorizontalAlignmentValues::Center);
    sheet.set_style_by_range("D2:D1000", &decimal_style);
    sheet.set_style("G2", decimal_style);
    
    // Save the workbook.
    writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("Failed to save workbook: {}", e))?;
    
    // Remember this workbook as the selected timesheet.
    crate::settings::set_workbook_path(app, path)
}

// ------------------------------------
// Structs
// ------------------------------------

#[derive(Debug, Serialize)]
pub struct TrackingState {
    pub is_tracking: bool,
    pub start_timestamp: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct WorkbookTotals {
    pub today_hours: f64,
    pub today_earnings: f64,

    pub billing_hours: f64,
    pub hourly_rate: f64,
    pub billing_earnings: f64,
}

#[derive(Debug, Serialize)]
pub struct SessionEntry {
    pub date: String,
    pub start_time: String,
    pub end_time: Option<String>,
    pub duration_hours: Option<f64>,
    pub note: String,
}

// ------------------------------------
// Workbook helpers
// ------------------------------------

fn load_tracking_workbook(
    path: &str,
) -> Result<umya_spreadsheet::Workbook, String> {
    let file_path = Path::new(path);

    if !file_path.is_file() {
        return Err("The selected timesheet does not exist.".into());
    }

    umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("Failed to read workbook: {}", e))
}

fn get_start_timestamp(
    date: &str,
    time: &str,
) -> Result<i64, String> {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| format!("Invalid session date: {}", date))?;

    let time = NaiveTime::parse_from_str(time, "%H:%M:%S")
        .map_err(|_| format!("Invalid session start time: {}", time))?;

    let datetime = date.and_time(time);

    Local
        .from_local_datetime(&datetime)
        .earliest()
        .map(|dt| dt.timestamp_millis())
        .ok_or_else(|| "Could not interpret the session start time.".into())
}

// Returns the row number and start timestamp of an unfinished session.
fn find_active_session(
    sheet: &umya_spreadsheet::Worksheet,
) -> Result<Option<(u32, i64)>, String> {
    let mut active_session: Option<(u32, i64)> = None;

    for row in 2..=sheet.highest_row() {
        let date = sheet.value(format!("A{}", row));
        let start_time = sheet.value(format!("B{}", row));
        let end_time = sheet.value(format!("C{}", row));

        if date.trim().is_empty()
            || start_time.trim().is_empty()
            || !end_time.trim().is_empty()
        {
            continue;
        }

        if active_session.is_some() {
            return Err(
                "Multiple unfinished sessions were found in this workbook."
                    .into()
            );
        }

        let timestamp = get_start_timestamp(&date, &start_time)?;

        active_session = Some((row, timestamp));
    }

    Ok(active_session)
}

fn save_tracking_workbook(
    book: &umya_spreadsheet::Workbook,
    path: &str,
) -> Result<(), String> {
    umya_spreadsheet::writer::xlsx::write(book, Path::new(path))
        .map_err(|e| format!("Failed to save workbook: {}", e))
}

// ------------------------------------
// Get tracking state
// ------------------------------------

#[tauri::command]
pub fn get_tracking_state(
    path: String,
) -> Result<TrackingState, String> {
    let book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    match find_active_session(sheet)? {
        Some((_, timestamp)) => Ok(TrackingState {
            is_tracking: true,
            start_timestamp: Some(timestamp),
        }),

        None => Ok(TrackingState {
            is_tracking: false,
            start_timestamp: None,
        }),
    }
}

// ------------------------------------
// Start tracking
// ------------------------------------

#[tauri::command]
pub fn start_tracking(
    path: String,
) -> Result<TrackingState, String> {
    let mut book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name_mut("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    // Prevent starting another session while one is active.
    if find_active_session(sheet)?.is_some() {
        return Err("A tracking session is already active.".into());
    }

    let now = Local::now();

    let date = now.format("%Y-%m-%d").to_string();
    let time = now.format("%H:%M:%S").to_string();
    let timestamp = now.timestamp_millis();

    // Find the first available entry row.
    let mut row = 2;

    while !sheet.value(format!("A{}", row)).trim().is_empty()
        || !sheet.value(format!("B{}", row)).trim().is_empty()
    {
        row += 1;
    }

    // Write the session start.
    sheet.cell_mut(format!("A{}", row)).set_value(date);
    sheet.cell_mut(format!("B{}", row)).set_value(time);

    // Explicitly leave the remaining session fields empty.
    sheet.cell_mut(format!("C{}", row)).set_value("");
    sheet.cell_mut(format!("D{}", row)).set_value("");
    sheet.cell_mut(format!("E{}", row)).set_value("");

    save_tracking_workbook(&book, &path)?;

    Ok(TrackingState {
        is_tracking: true,
        start_timestamp: Some(timestamp),
    })
}

// ------------------------------------
// Stop tracking
// ------------------------------------

#[tauri::command]
pub fn stop_tracking(
    path: String,
    note: String,
) -> Result<TrackingState, String> {
    let mut book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name_mut("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    let (row, start_timestamp) = find_active_session(sheet)?
        .ok_or_else(|| "There is no active tracking session.".to_string())?;

    let now = Local::now();
    let end_timestamp = now.timestamp_millis();

    if end_timestamp < start_timestamp {
        return Err("The system clock is earlier than the session start.".into());
    }

    // Convert the original timestamp into local time.
    let mut segment_start = Local
        .timestamp_millis_opt(start_timestamp)
        .single()
        .ok_or_else(|| "Invalid session start timestamp.".to_string())?;

    let mut segment_start_timestamp = start_timestamp;
    let mut current_row = row;

    // Split the session at each midnight boundary.
    loop {
        let next_date = segment_start
            .date_naive()
            .succ_opt()
            .ok_or_else(|| "Could not calculate the next session date.".to_string())?;

        let next_midnight = next_date.and_time(chrono::NaiveTime::MIN);

        let midnight = Local
            .from_local_datetime(&next_midnight)
            .single()
            .ok_or_else(|| "Could not resolve the next local midnight.".to_string())?;

        let midnight_timestamp = midnight.timestamp_millis();

        // No more midnight boundaries before the stop time.
        if midnight_timestamp >= end_timestamp {
            break;
        }

        // Calculate duration up to midnight, using the exact timestamp.
        let duration_hours =
            (midnight_timestamp - segment_start_timestamp) as f64 / 3_600_000.0;

        // Close the current session at midnight.
        sheet
            .cell_mut(format!("C{}", current_row))
            .set_value("00:00:00");

        sheet
            .cell_mut(format!("D{}", current_row))
            .set_value_number(duration_hours);

        sheet
            .cell_mut(format!("E{}", current_row))
            .set_value(note.clone());

        // Find the next available entry row.
        let mut next_row = 2;

        while !sheet.value(format!("A{}", next_row)).trim().is_empty()
            || !sheet.value(format!("B{}", next_row)).trim().is_empty()
        {
            next_row += 1;
        }

        current_row = next_row;

        // Start the next session exactly at midnight.
        segment_start = midnight;
        segment_start_timestamp = midnight_timestamp;

        sheet
            .cell_mut(format!("A{}", current_row))
            .set_value(segment_start.format("%Y-%m-%d").to_string());

        sheet
            .cell_mut(format!("B{}", current_row))
            .set_value("00:00:00");

        sheet
            .cell_mut(format!("C{}", current_row))
            .set_value("");

        sheet
            .cell_mut(format!("D{}", current_row))
            .set_value("");

        sheet
            .cell_mut(format!("E{}", current_row))
            .set_value("");
    }

    // Finish the final session at the actual stop time.
    let elapsed_seconds =
        (end_timestamp - segment_start_timestamp) as f64 / 1000.0;

    let duration_hours = elapsed_seconds / 3600.0;

    sheet
        .cell_mut(format!("C{}", current_row))
        .set_value(now.format("%H:%M:%S").to_string());

    sheet
        .cell_mut(format!("D{}", current_row))
        .set_value_number(duration_hours);

    sheet
        .cell_mut(format!("E{}", current_row))
        .set_value(note);

    save_tracking_workbook(&book, &path)?;

    Ok(TrackingState {
        is_tracking: false,
        start_timestamp: None,
    })
}

// ------------------------------------
// Hourly rate
// ------------------------------------

#[tauri::command]
pub fn get_hourly_rate(path: String) -> Result<f64, String> {
    let book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    let value = sheet.value("H2");

    value
        .parse::<f64>()
        .map_err(|e| format!("Invalid hourly rate in H2: {}", e))
}

#[tauri::command]
pub fn set_hourly_rate(
    path: String,
    rate: f64,
) -> Result<(), String> {
    if !rate.is_finite() || rate < 0.0 {
        return Err("Hourly rate must be a valid non-negative number.".into());
    }

    let mut book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name_mut("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    sheet.cell_mut("H2").set_value_number(rate);

    save_tracking_workbook(&book, &path)?;

    Ok(())
}


// ------------------------------------
// Get workbook totals
// ------------------------------------

#[tauri::command]
pub fn get_workbook_totals(
    path: String,
) -> Result<WorkbookTotals, String> {
    let book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    // ------------------------------------
    // Hourly rate
    // ------------------------------------

    let hourly_rate = sheet.value("H2")
        .parse::<f64>()
        .map_err(|e| format!("Invalid hourly rate in H2: {}", e))?;

    // ------------------------------------
    // Calculate session totals
    // ------------------------------------

    let today = Local::now()
        .format("%Y-%m-%d")
        .to_string();

    let mut today_hours = 0.0;
    let mut billing_hours = 0.0;

    for row in 2..=sheet.highest_row() {
        let duration = sheet.value(format!("D{}", row));

        let Ok(hours) = duration.parse::<f64>() else {
            continue;
        };

        // All completed sessions contribute to billing totals.
        billing_hours += hours;

        // Only today's sessions contribute to today's totals.
        let date = sheet.value(format!("A{}", row));

        if date.trim() == today {
            today_hours += hours;
        }
    }

    // ------------------------------------
    // Calculate earnings
    // ------------------------------------

    let today_earnings = today_hours * hourly_rate;
    let billing_earnings = billing_hours * hourly_rate;

    Ok(WorkbookTotals {
        today_hours,
        today_earnings,
        billing_hours,
        hourly_rate,
        billing_earnings,
    })
}

// ------------------------------------
// Excel date/time conversion
// ------------------------------------

fn normalize_excel_date(value: &str) -> Option<String> {
    let value = value.trim();

    // Already in the app's YYYY-MM-DD format.
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Some(date.format("%Y-%m-%d").to_string());
    }

    // Excel may also store dates as MM-DD-YY text.
    if let Ok(date) = NaiveDate::parse_from_str(value, "%m-%d-%y") {
        return Some(date.format("%Y-%m-%d").to_string());
    }

    // Excel's 1900 date system uses 1899-12-30 as its epoch.
    if let Ok(serial) = value.parse::<f64>() {
        let days = serial.floor() as i64;

        let excel_epoch = NaiveDate::from_ymd_opt(1899, 12, 30)?;

        let date = excel_epoch.checked_add_signed(
            chrono::Duration::days(days)
        )?;

        return Some(date.format("%Y-%m-%d").to_string());
    }

    None
}

fn normalize_excel_time(value: &str) -> Option<String> {
    let value = value.trim();

    // Already in HH:MM:SS format.
    if let Ok(time) = NaiveTime::parse_from_str(value, "%H:%M:%S") {
        return Some(time.format("%H:%M:%S").to_string());
    }

    // Also accept HH:MM.
    if let Ok(time) = NaiveTime::parse_from_str(value, "%H:%M") {
        return Some(time.format("%H:%M:%S").to_string());
    }

    // Excel stores times as fractions of a 24-hour day.
    if let Ok(serial) = value.parse::<f64>() {
        let seconds = (serial.fract() * 86_400.0).round() as i64;
        let seconds = seconds.rem_euclid(86_400) as u32;

        let time = NaiveTime::from_num_seconds_from_midnight_opt(
            seconds,
            0
        )?;

        return Some(time.format("%H:%M:%S").to_string());
    }

    None
}

// ------------------------------------
// Get sessions
// ------------------------------------

#[tauri::command]
pub fn get_sessions(
    path: String,
    period: String,
) -> Result<Vec<SessionEntry>, String> {
    let book = load_tracking_workbook(&path)?;

    let sheet = book
        .sheet_by_name("Sheet1")
        .map_err(|e| format!("Could not access worksheet: {}", e))?;

    let today = Local::now().date_naive();

    let target_date = match period.as_str() {
        "today" => Some(today),
        "yesterday" => Some(
            today
                .pred_opt()
                .ok_or_else(|| "Could not calculate yesterday's date.".to_string())?
        ),
        "all" => None,
        _ => return Err("Invalid session date range.".into()),
    };

    let mut sessions = Vec::new();

    for row in 2..=sheet.highest_row() {
        let raw_date = sheet.value(format!("A{}", row));

        let Some(date) = normalize_excel_date(&raw_date) else {
            continue;
        };

        // Filter by date when requested.
        if let Some(target) = target_date {
            if date != target.format("%Y-%m-%d").to_string() {
                continue;
            }
        }

        let raw_start_time = sheet.value(format!("B{}", row));

        let Some(start_time) = normalize_excel_time(&raw_start_time) else {
            continue;
        };

        let raw_end_time = sheet.value(format!("C{}", row));

        let end_time = if raw_end_time.trim().is_empty() {
            None
        } else {
            normalize_excel_time(&raw_end_time)
        };

        let duration = sheet.value(format!("D{}", row));
        let note = sheet.value(format!("E{}", row)).trim().to_string();

        sessions.push(SessionEntry {
            date,
            start_time,
            end_time,
            duration_hours: if duration.trim().is_empty() {
                None
            } else {
                duration.parse::<f64>().ok()
            },
            note,
        });
    }

    // Show newest sessions first.
    sessions.reverse();

    Ok(sessions)
}