//! Write CSV / minimal XLSX tables for tracker and usage exports.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Write `headers` + `rows` using the path suffix (`.xlsx` or `.csv`).
pub fn write_table(
    path: &Path,
    headers: &[String],
    rows: &[Vec<String>],
    sheet: &str,
) -> Result<()> {
    if path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xlsx"))
    {
        write_xlsx(path, headers, rows, sheet)
    } else {
        write_csv(path, headers, rows)
    }
}

/// Suggested filename: `{stem}.xlsx` or `{stem}.csv`.
pub fn suggested_name(stem: &str, prefer_xlsx: bool) -> String {
    if prefer_xlsx {
        format!("{stem}.xlsx")
    } else {
        format!("{stem}.csv")
    }
}

/// Prompt for a save path, then write the table. `then` runs on the UI thread.
pub fn save_with_dialog(
    cx: &mut gpui_kit::App,
    start_dir: PathBuf,
    suggested: String,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    sheet: String,
    then: impl FnOnce(&mut gpui_kit::App, Result<PathBuf, String>) + 'static,
) {
    let _ = std::fs::create_dir_all(&start_dir);
    let rx = cx.prompt_for_new_path(&start_dir, Some(&suggested));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = rx.await else {
            return;
        };
        let result = write_table(&path, &headers, &rows, &sheet)
            .map(|()| path)
            .map_err(|err| format!("{err:#}"));
        let _ = cx.update(|cx| then(cx, result));
    })
    .detach();
}

fn write_csv(path: &Path, headers: &[String], rows: &[Vec<String>]) -> Result<()> {
    let mut text = String::new();
    text.push_str(&csv_line(headers));
    for row in rows {
        text.push_str(&csv_line(row));
    }
    std::fs::write(path, text).with_context(|| format!("Failed to write {}", path.display()))
}

fn csv_line(values: &[String]) -> String {
    let cells: Vec<String> = values.iter().map(|value| csv_cell(value)).collect();
    format!("{}\n", cells.join(";"))
}

fn csv_cell(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn write_xlsx(path: &Path, headers: &[String], rows: &[Vec<String>], sheet: &str) -> Result<()> {
    let sheet_name = sanitize_sheet_name(sheet);
    let parts = [
        ("[Content_Types].xml", CONTENT_TYPES.to_string()),
        ("_rels/.rels", ROOT_RELS.to_string()),
        ("xl/workbook.xml", workbook_xml(&sheet_name)),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS.to_string()),
        ("xl/styles.xml", STYLES.to_string()),
        ("xl/worksheets/sheet1.xml", sheet_xml(headers, rows)),
    ];
    write_archive(path, &parts.map(|(name, body)| (name.to_string(), body)))
}

/// Write named text parts into a ZIP archive, which is what an Excel file is.
pub(crate) fn write_archive(path: &Path, parts: &[(String, String)]) -> Result<()> {
    let file =
        File::create(path).with_context(|| format!("Failed to create {}", path.display()))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, body) in parts {
        zip.start_file(name.as_str(), options)?;
        zip.write_all(body.as_bytes())?;
    }
    zip.finish()
        .with_context(|| format!("Failed to finish {}", path.display()))?;
    Ok(())
}

pub(crate) fn sanitize_sheet_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|ch| match ch {
            ':' | '\\' | '/' | '?' | '*' | '[' | ']' => '_',
            other => other,
        })
        .collect();
    let cleaned = if cleaned.is_empty() {
        "Table".into()
    } else {
        cleaned
    };
    cleaned.chars().take(31).collect()
}

fn workbook_xml(sheet_name: &str) -> String {
    let name = xml_escape(sheet_name);
    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
            "<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" ",
            "xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">",
            "<sheets><sheet name=\"{name}\" sheetId=\"1\" r:id=\"rId1\"/></sheets>",
            "</workbook>"
        ),
        name = name
    )
}

fn sheet_xml(headers: &[String], rows: &[Vec<String>]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
    );
    xml.push_str(&xml_row(1, headers));
    for (offset, row) in rows.iter().enumerate() {
        xml.push_str(&xml_row(offset + 2, row));
    }
    xml.push_str("</sheetData></worksheet>");
    xml
}

fn xml_row(row_number: usize, values: &[String]) -> String {
    let mut cells = String::new();
    for (col, value) in values.iter().enumerate() {
        let r#ref = format!("{}{row_number}", column_letters(col));
        cells.push_str(&format!(
            "<c r=\"{ref}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
            xml_escape(value),
            r#ref = r#ref,
        ));
    }
    format!("<row r=\"{row_number}\">{cells}</row>")
}

pub(crate) fn column_letters(mut index: usize) -> String {
    let mut letters = String::new();
    index += 1;
    while index > 0 {
        let rem = (index - 1) % 26;
        letters.insert(0, (b'A' + rem as u8) as char);
        index = (index - 1) / 26;
    }
    letters
}

/// Escape text for XML. Control characters are dropped, they make a file unreadable.
pub(crate) fn xml_escape(value: &str) -> String {
    value
        .replace(
            |ch: char| ch.is_ascii_control() && !matches!(ch, '\t' | '\n' | '\r'),
            "",
        )
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const CONTENT_TYPES: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
    "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>",
    "<Default Extension=\"xml\" ContentType=\"application/xml\"/>",
    "<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>",
    "<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>",
    "<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>",
    "</Types>"
);

const ROOT_RELS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>",
    "</Relationships>"
);

const WORKBOOK_RELS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>",
    "<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>",
    "</Relationships>"
);

const STYLES: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
    "<fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>",
    "<fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill>",
    "<fill><patternFill patternType=\"gray125\"/></fill></fills>",
    "<borders count=\"1\"><border/></borders>",
    "<cellStyleXfs count=\"1\"><xf/></cellStyleXfs>",
    "<cellXfs count=\"1\"><xf/></cellXfs>",
    "</styleSheet>"
);
