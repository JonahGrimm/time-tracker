use std::path::Path;
use tauri::AppHandle;
use umya_spreadsheet::*;
use umya_spreadsheet::structs::HorizontalAlignmentValues;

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
    // D and G: Center aligned
    for col in ["D"] {
        sheet
            .column_dimension_mut(col)
            .style_mut()
            .alignment_mut()
            .set_horizontal(HorizontalAlignmentValues::Center);
    }
    
    // Save the workbook.
    writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("Failed to save workbook: {}", e))?;
    
    // Remember this workbook as the selected timesheet.
    crate::settings::set_workbook_path(app, path)
}