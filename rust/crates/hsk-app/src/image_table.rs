//! Tables recognized in pictures: AI answer, merged-cell layout, TSV, HTML and Excel.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use serde_json::Value;

use crate::table_export::{column_letters, sanitize_sheet_name, write_archive, xml_escape};

const HEADER_FILL: &str = "#5B8DB8";
const HEADER_COLOR: &str = "#FFFFFF";
const BODY_FILL: &str = "#FFFFFF";
const BORDER: &str = "FFB0B0B0";
/// Longest side of a merged range. A wrong answer must not eat the memory.
const MAX_SPAN: usize = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl Align {
    fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// One table cell. Colors are `#RRGGBB`.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub text: String,
    pub bold: bool,
    pub fill: Option<String>,
    pub color: Option<String>,
    pub align: Align,
    pub colspan: usize,
    pub rowspan: usize,
}

/// One extracted table with an optional caption.
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub title: String,
    pub rows: Vec<Vec<Cell>>,
    column_widths: Vec<f64>,
}

/// Cell with its place in the rectangular grid.
#[derive(Clone, Debug)]
pub struct Placed {
    pub cell: Cell,
    pub row: usize,
    pub column: usize,
    pub rowspan: usize,
    pub colspan: usize,
}

/// Rectangular grid of a table.
#[derive(Clone, Debug)]
pub struct Layout {
    pub cells: Vec<Placed>,
    pub rows: usize,
    /// Column widths in Excel units, about one character each.
    pub widths: Vec<f64>,
}

/// Slots of the grid. Each slot holds the number of the cell that covers it.
struct Grid {
    slots: Vec<Vec<Option<usize>>>,
    columns: usize,
}

impl Grid {
    fn ensure_row(&mut self, index: usize) {
        while self.slots.len() <= index {
            self.slots.push(vec![None; self.columns]);
        }
    }

    fn expand(&mut self, columns: usize) {
        if columns > self.columns {
            self.columns = columns;
            for row in &mut self.slots {
                row.resize(columns, None);
            }
        }
    }

    /// Add a column before `at`. Rows above `before_row` stretch the cell on its left.
    fn insert_column(&mut self, at: usize, before_row: usize) {
        self.columns += 1;
        for (index, row) in self.slots.iter_mut().enumerate() {
            let left = at.checked_sub(1).and_then(|left| row[left]);
            row.insert(at, left.filter(|_| index < before_row));
        }
    }

    /// First slot of `row` that is covered by a cell from the row above.
    fn continuation(&self, row: usize, from: usize) -> Option<usize> {
        let above = &self.slots[row.checked_sub(1)?];
        (from..self.columns)
            .find(|&column| self.slots[row][column].is_some_and(|id| above[column] == Some(id)))
    }
}

/// Parse an AI answer: one table or a `tables` list, with or without text around the JSON.
pub fn parse_tables(text: &str) -> Vec<Table> {
    let Some(payload) = json_object(text) else {
        return Vec::new();
    };
    let tables = match payload.get("tables").and_then(Value::as_array) {
        Some(items) => items.iter().filter(|item| item.is_object()).collect(),
        None => vec![&payload],
    };
    tables
        .into_iter()
        .map(parse_table)
        .filter(|table| !table.rows.is_empty())
        .collect()
}

fn json_object(text: &str) -> Option<Value> {
    let parsed = serde_json::from_str::<Value>(text.trim()).ok();
    let parsed = parsed.or_else(|| {
        let (start, end) = (text.find('{')?, text.rfind('}')?);
        serde_json::from_str(text.get(start..=end)?).ok()
    })?;
    match parsed {
        // A bare list of tables is not in the prompt, but the meaning is clear.
        Value::Array(items) => Some(serde_json::json!({ "tables": items })),
        Value::Object(_) => Some(parsed),
        _ => None,
    }
}

fn parse_table(payload: &Value) -> Table {
    let headers = payload.get("headers").and_then(Value::as_array);
    let mut rows = Vec::new();
    if let Some(headers) = headers.filter(|headers| !headers.is_empty()) {
        rows.push(headers.iter().map(|cell| parse_cell(cell, true)).collect());
    }
    let body = payload.get("rows").and_then(Value::as_array);
    for (index, row) in body.into_iter().flatten().enumerate() {
        let header = headers.is_none() && index == 0;
        let cells = row
            .get("cells")
            .or_else(|| row.get("row"))
            .unwrap_or(row)
            .as_array();
        rows.push(
            cells
                .into_iter()
                .flatten()
                .map(|cell| parse_cell(cell, header))
                .collect::<Vec<_>>(),
        );
    }
    rows.retain(|row| !row.is_empty());
    let widths = payload.get("columns").and_then(Value::as_array);
    Table {
        title: payload
            .get("title")
            .map(value_text)
            .unwrap_or_default()
            .trim()
            .to_string(),
        rows,
        column_widths: widths
            .into_iter()
            .flatten()
            .map(|item| {
                let width = item.get("width").unwrap_or(item);
                value_text(width).parse::<f64>().unwrap_or(12.).max(8.)
            })
            .collect(),
    }
}

fn parse_cell(raw: &Value, header: bool) -> Cell {
    let field = |name: &str| raw.get(name);
    let text = match raw {
        Value::Object(_) => field("text")
            .or_else(|| field("value"))
            .map(value_text)
            .unwrap_or_default(),
        other => value_text(other),
    };
    let fallback_fill = if header { HEADER_FILL } else { BODY_FILL };
    let span = |name: &str| {
        field(name)
            .and_then(|value| value_text(value).trim().parse::<usize>().ok())
            .unwrap_or(1)
            .clamp(1, MAX_SPAN)
    };
    Cell {
        text,
        bold: header
            || field("bold").is_some_and(|value| {
                matches!(
                    value_text(value).to_lowercase().trim(),
                    "1" | "true" | "yes"
                )
            }),
        fill: Some(color(field("fill")).unwrap_or_else(|| fallback_fill.into())),
        color: color(field("color")).or_else(|| header.then(|| HEADER_COLOR.into())),
        align: match field("align")
            .map(value_text)
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str()
        {
            "center" => Align::Center,
            "right" => Align::Right,
            _ => Align::Left,
        },
        colspan: span("colspan"),
        rowspan: span("rowspan"),
    }
}

fn value_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn color(value: Option<&Value>) -> Option<String> {
    let text = value_text(value?);
    let hex = text.trim().trim_start_matches('#');
    (hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| format!("#{}", hex.to_uppercase()))
}

/// Place the cells of a table. A cell moves right past slots that are already covered.
pub fn layout(table: &Table) -> Layout {
    let columns = table
        .rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.colspan).sum())
        .max()
        .unwrap_or(0)
        .max(1);
    let mut grid = Grid {
        slots: Vec::new(),
        columns,
    };
    let mut cells: Vec<Cell> = Vec::new();
    for source in &table.rows {
        let mut row = 0;
        loop {
            grid.ensure_row(row);
            if grid.slots[row].iter().any(Option::is_none) {
                break;
            }
            row += 1;
        }
        let mut column = 0;
        for cell in source {
            while column < grid.columns && grid.slots[row][column].is_some() {
                column += 1;
            }
            if column >= grid.columns {
                // Too many cells: widen the blocks on the left, not the side panel.
                match grid.continuation(row, 0) {
                    Some(side) => {
                        grid.insert_column(side, row);
                        column = side;
                    }
                    None => grid.expand(column + cell.colspan),
                }
            }
            let end = column + cell.colspan;
            if end > grid.columns {
                match grid.continuation(row, column) {
                    Some(side) => {
                        for _ in 0..end - grid.columns {
                            grid.insert_column(side, row);
                        }
                    }
                    None => grid.expand(end),
                }
            }
            grid.ensure_row(row + cell.rowspan - 1);
            for slots in &mut grid.slots[row..row + cell.rowspan] {
                slots[column..end].fill(Some(cells.len()));
            }
            cells.push(cell.clone());
            column = end;
        }
    }
    let placed = placed_cells(&grid, &cells);
    let widths = column_widths(table, &placed, grid.columns);
    Layout {
        cells: placed,
        rows: grid.slots.len(),
        widths,
    }
}

fn placed_cells(grid: &Grid, cells: &[Cell]) -> Vec<Placed> {
    let slot = |row: usize, column: usize| {
        grid.slots
            .get(row)
            .and_then(|slots| slots.get(column).copied().flatten())
    };
    let mut out = Vec::new();
    for row in 0..grid.slots.len() {
        for column in 0..grid.columns {
            let Some(id) = slot(row, column) else {
                continue;
            };
            let same = |row, column| slot(row, column) == Some(id);
            if row > 0 && same(row - 1, column) || column > 0 && same(row, column - 1) {
                continue;
            }
            out.push(Placed {
                cell: cells[id].clone(),
                row,
                column,
                rowspan: (1..).find(|step| !same(row + step, column)).unwrap_or(1),
                colspan: (1..).find(|step| !same(row, column + step)).unwrap_or(1),
            });
        }
    }
    out
}

fn column_widths(table: &Table, cells: &[Placed], columns: usize) -> Vec<f64> {
    let title = table.title.chars().count().min(40);
    (0..columns)
        .map(|column| {
            let longest = cells
                .iter()
                .filter(|item| (item.column..item.column + item.colspan).contains(&column))
                .map(|item| (item.cell.text.chars().count() / item.colspan).min(48))
                .max()
                .unwrap_or(0)
                .max(if columns == 1 { title } else { 8 });
            let given = table.column_widths.get(column).copied().unwrap_or(12.);
            given.max((longest as f64 * 1.15 + 2.).min(48.))
        })
        .collect()
}

/// Tab-separated text for a plain paste. A merged cell leaves its other columns empty.
pub fn tables_tsv(tables: &[Table]) -> String {
    let flat = |text: &str| text.replace(['\t', '\n'], " ");
    let blocks: Vec<String> = tables
        .iter()
        .map(|table| {
            let mut lines = Vec::new();
            if !table.title.is_empty() {
                lines.push(flat(&table.title));
            }
            for row in &table.rows {
                let mut cells = Vec::new();
                for cell in row {
                    cells.push(flat(&cell.text));
                    cells.extend(std::iter::repeat_n(String::new(), cell.colspan - 1));
                }
                lines.push(cells.join("\t"));
            }
            lines.join("\n")
        })
        .collect();
    blocks.join("\n\n")
}

/// HTML fragment that Excel pastes with colors and merged cells.
pub fn tables_html(tables: &[Table]) -> String {
    tables.iter().map(table_html).collect()
}

fn table_html(table: &Table) -> String {
    let layout = layout(table);
    let mut html = String::from(
        "<table cellspacing=\"0\" cellpadding=\"0\" style=\"border-collapse:collapse;font-family:Calibri,sans-serif;margin-bottom:12px;\">",
    );
    if !table.title.is_empty() {
        html.push_str(&format!(
            "<tr><td colspan=\"{}\" style=\"font-weight:bold;padding:6px 8px;text-align:left;\">{}</td></tr>",
            layout.widths.len(),
            xml_escape(&table.title)
        ));
    }
    for row in 0..layout.rows {
        html.push_str("<tr>");
        for item in layout.cells.iter().filter(|item| item.row == row) {
            html.push_str(&cell_html(item));
        }
        html.push_str("</tr>");
    }
    html.push_str("</table>");
    html
}

fn cell_html(item: &Placed) -> String {
    let cell = &item.cell;
    let mut style = format!(
        "border:1px solid #b0b0b0;padding:4px 8px;text-align:{};vertical-align:middle",
        cell.align.name()
    );
    if let Some(fill) = &cell.fill {
        style.push_str(&format!(";background-color:{fill}"));
    }
    if let Some(color) = &cell.color {
        style.push_str(&format!(";color:{color}"));
    }
    if cell.bold {
        style.push_str(";font-weight:bold");
    }
    let mut span = String::new();
    if item.colspan > 1 {
        span.push_str(&format!(" colspan=\"{}\"", item.colspan));
    }
    if item.rowspan > 1 {
        span.push_str(&format!(" rowspan=\"{}\"", item.rowspan));
    }
    let tag = if cell.bold { "th" } else { "td" };
    let text = xml_escape(&cell.text).replace('\n', "<br>");
    format!("<{tag}{span} style=\"{style}\">{text}</{tag}>")
}

/// Name for the workbook: the title of the first table, else the picture name.
pub fn workbook_name(images: &[PathBuf], tables: &[Table]) -> String {
    let title: String = tables
        .first()
        .map(|table| table.title.as_str())
        .unwrap_or("")
        .chars()
        .map(|ch| {
            if ch.is_control() || "<>:\"/\\|?*".contains(ch) {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let title: String = title
        .trim_matches([' ', '.', '_'])
        .chars()
        .take(80)
        .collect();
    let stem = match images {
        _ if !title.is_empty() => title.trim_end().to_string(),
        [image] => image
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        _ => "table".into(),
    };
    format!("{stem}.xlsx")
}

/// Write one styled sheet per table.
pub fn write_workbook(path: &Path, tables: &[Table]) -> Result<()> {
    if tables.is_empty() {
        bail!("No table to save");
    }
    let mut styles = Styles::default();
    let mut names: Vec<String> = Vec::new();
    let mut sheets = Vec::new();
    for (index, table) in tables.iter().enumerate() {
        let name = if table.title.is_empty() {
            format!("Table {}", index + 1)
        } else {
            table.title.clone()
        };
        names.push(unique_sheet_name(&name, &names));
        sheets.push(sheet_xml(table, &mut styles));
    }
    let mut parts = vec![
        ("[Content_Types].xml".into(), content_types(sheets.len())),
        ("_rels/.rels".into(), ROOT_RELS.into()),
        ("xl/workbook.xml".into(), workbook_xml(&names)),
        (
            "xl/_rels/workbook.xml.rels".into(),
            workbook_rels(sheets.len()),
        ),
        ("xl/styles.xml".into(), styles.to_xml()),
    ];
    for (index, sheet) in sheets.into_iter().enumerate() {
        parts.push((format!("xl/worksheets/sheet{}.xml", index + 1), sheet));
    }
    write_archive(path, &parts)
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct StyleKey {
    fill: String,
    color: String,
    bold: bool,
    align: Align,
}

/// Unique cell styles of a workbook. Style 0 is the default one.
#[derive(Default)]
struct Styles {
    ids: HashMap<StyleKey, usize>,
    order: Vec<StyleKey>,
}

impl Styles {
    fn id(&mut self, cell: &Cell) -> usize {
        let hex = |color: &Option<String>| {
            color
                .as_deref()
                .unwrap_or("")
                .trim_start_matches('#')
                .to_string()
        };
        let mut key = StyleKey {
            fill: hex(&cell.fill),
            color: hex(&cell.color),
            bold: cell.bold,
            align: cell.align,
        };
        if key.color.is_empty() {
            key.color = "000000".into();
        }
        let next = self.order.len() + 1;
        let order = &mut self.order;
        *self.ids.entry(key.clone()).or_insert_with(|| {
            order.push(key);
            next
        })
    }

    /// Every style has its own font and fill, so their numbers follow the style number.
    fn to_xml(&self) -> String {
        let mut fonts = String::from("<font><sz val=\"11\"/><name val=\"Calibri\"/></font>");
        let mut fills = String::from(
            "<fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill>",
        );
        let mut xfs = String::from(
            "<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"1\" xfId=\"0\" applyBorder=\"1\"/>",
        );
        let mut fill_count = 2;
        for (index, key) in self.order.iter().enumerate() {
            let bold = if key.bold { "<b/>" } else { "" };
            fonts.push_str(&format!(
                "<font>{bold}<sz val=\"11\"/><color rgb=\"FF{}\"/><name val=\"Calibri\"/></font>",
                key.color
            ));
            let fill = if key.fill.is_empty() {
                0
            } else {
                fills.push_str(&format!(
                    "<fill><patternFill patternType=\"solid\"><fgColor rgb=\"FF{}\"/></patternFill></fill>",
                    key.fill
                ));
                fill_count += 1;
                fill_count - 1
            };
            xfs.push_str(&format!(
                "<xf numFmtId=\"0\" fontId=\"{}\" fillId=\"{fill}\" borderId=\"1\" xfId=\"0\" applyFont=\"1\" applyFill=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"{}\" vertical=\"center\" wrapText=\"1\"/></xf>",
                index + 1,
                key.align.name()
            ));
        }
        let side =
            |name: &str| format!("<{name} style=\"thin\"><color rgb=\"{BORDER}\"/></{name}>");
        let border = ["left", "right", "top", "bottom"].map(side).concat();
        let count = self.order.len() + 1;
        format!(
            "{XML_HEAD}<styleSheet xmlns=\"{MAIN_NS}\"><fonts count=\"{count}\">{fonts}</fonts><fills count=\"{fill_count}\">{fills}</fills><borders count=\"2\"><border/><border>{border}</border></borders><cellStyleXfs count=\"1\"><xf/></cellStyleXfs><cellXfs count=\"{count}\">{xfs}</cellXfs></styleSheet>"
        )
    }
}

const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
const MAIN_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const ROOT_RELS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>",
    "</Relationships>"
);

fn content_types(sheets: usize) -> String {
    let kind = "application/vnd.openxmlformats-officedocument.spreadsheetml";
    let sheets: String = (1..=sheets)
        .map(|index| {
            format!("<Override PartName=\"/xl/worksheets/sheet{index}.xml\" ContentType=\"{kind}.worksheet+xml\"/>")
        })
        .collect();
    format!(
        "{XML_HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"{kind}.sheet.main+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"{kind}.styles+xml\"/>{sheets}</Types>"
    )
}

fn workbook_xml(names: &[String]) -> String {
    let sheets: String = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let id = index + 1;
            format!(
                "<sheet name=\"{}\" sheetId=\"{id}\" r:id=\"rId{id}\"/>",
                xml_escape(name)
            )
        })
        .collect();
    format!(
        "{XML_HEAD}<workbook xmlns=\"{MAIN_NS}\" xmlns:r=\"{REL_NS}\"><sheets>{sheets}</sheets></workbook>"
    )
}

fn workbook_rels(sheets: usize) -> String {
    let relation = |id: usize, kind: &str, target: String| {
        format!("<Relationship Id=\"rId{id}\" Type=\"{REL_NS}/{kind}\" Target=\"{target}\"/>")
    };
    let mut relations: String = (1..=sheets)
        .map(|index| relation(index, "worksheet", format!("worksheets/sheet{index}.xml")))
        .collect();
    relations.push_str(&relation(sheets + 1, "styles", "styles.xml".into()));
    format!(
        "{XML_HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{relations}</Relationships>"
    )
}

fn unique_sheet_name(name: &str, used: &[String]) -> String {
    let taken = |name: &str| {
        used.iter()
            .any(|item| item.to_lowercase() == name.to_lowercase())
    };
    let base = sanitize_sheet_name(name);
    if !taken(&base) {
        return base;
    }
    (2..)
        .map(|index| {
            let suffix = format!(" {index}");
            let short: String = base.chars().take(31 - suffix.len()).collect();
            short + &suffix
        })
        .find(|name| !taken(name))
        .unwrap_or(base)
}

fn sheet_xml(table: &Table, styles: &mut Styles) -> String {
    let layout = layout(table);
    let last_column = column_letters(layout.widths.len() - 1);
    let mut rows = String::new();
    let mut merges = Vec::new();
    let mut first_row = 1;
    let mut write_cell = |reference: &str, cell: &Cell| {
        format!(
            "<c r=\"{reference}\" s=\"{}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
            styles.id(cell),
            xml_escape(&cell.text)
        )
    };
    if !table.title.is_empty() {
        let title = Cell {
            text: table.title.clone(),
            bold: true,
            fill: None,
            color: None,
            align: Align::Left,
            colspan: 1,
            rowspan: 1,
        };
        rows.push_str(&format!(
            "<row r=\"1\" ht=\"22\" customHeight=\"true\">{}</row>",
            write_cell("A1", &title)
        ));
        if layout.widths.len() > 1 {
            merges.push(format!("A1:{last_column}1"));
        }
        first_row = 2;
    }
    for row in 0..layout.rows {
        let number = first_row + row;
        rows.push_str(&format!("<row r=\"{number}\">"));
        for item in layout.cells.iter().filter(|item| item.row == row) {
            let reference = format!("{}{number}", column_letters(item.column));
            rows.push_str(&write_cell(&reference, &item.cell));
            if item.rowspan > 1 || item.colspan > 1 {
                merges.push(format!(
                    "{reference}:{}{}",
                    column_letters(item.column + item.colspan - 1),
                    number + item.rowspan - 1
                ));
            }
        }
        rows.push_str("</row>");
    }
    let columns: String = layout
        .widths
        .iter()
        .enumerate()
        .map(|(index, width)| {
            let index = index + 1;
            format!(
                "<col min=\"{index}\" max=\"{index}\" width=\"{width:.2}\" customWidth=\"true\"/>"
            )
        })
        .collect();
    let merged = if merges.is_empty() {
        String::new()
    } else {
        let cells: String = merges
            .iter()
            .map(|item| format!("<mergeCell ref=\"{item}\"/>"))
            .collect();
        format!(
            "<mergeCells count=\"{}\">{cells}</mergeCells>",
            merges.len()
        )
    };
    let last_row = (first_row + layout.rows).saturating_sub(1).max(1);
    format!(
        "{XML_HEAD}<worksheet xmlns=\"{MAIN_NS}\"><dimension ref=\"A1:{last_column}{last_row}\"/><cols>{columns}</cols><sheetData>{rows}</sheetData>{merged}</worksheet>"
    )
}

#[cfg(test)]
mod tests {
    use super::{
        layout, parse_tables, tables_html, tables_tsv, unique_sheet_name, workbook_name,
        write_workbook, HEADER_FILL,
    };
    use std::path::PathBuf;

    #[test]
    fn plain_rows_get_a_header() {
        let tables = parse_tables(r#"{"tables":[{"rows":[["A","B"],["1",2]]}]}"#);
        assert_eq!(tables_tsv(&tables), "A\tB\n1\t2");
        assert!(tables[0].rows[0][0].bold);
        assert_eq!(tables[0].rows[0][0].fill.as_deref(), Some(HEADER_FILL));
        assert!(!tables[0].rows[1][0].bold);
    }

    #[test]
    fn answer_with_text_around_and_without_tables() {
        let tables = parse_tables(
            "Here:\n```json\n{\"title\":\"T\",\"headers\":[\"A\"],\"rows\":[{\"cells\":[{\"value\":\"x\",\"align\":\"right\"}]}]}\n```",
        );
        assert_eq!(tables_tsv(&tables), "T\nA\nx");
        assert!(parse_tables(r#"{"title":"","rows":[]}"#).is_empty());
        assert!(parse_tables("no table").is_empty());
    }

    #[test]
    fn merged_cells_keep_their_places() {
        let tables = parse_tables(
            r#"{"rows":[[{"text":"A","rowspan":2},{"text":"B","colspan":2}],["c","d"]]}"#,
        );
        let places: Vec<_> = layout(&tables[0])
            .cells
            .iter()
            .map(|item| (item.cell.text.clone(), item.row, item.column))
            .collect();
        assert_eq!(
            places,
            [
                ("A".into(), 0, 0),
                ("B".into(), 0, 1),
                ("c".into(), 1, 1),
                ("d".into(), 1, 2)
            ]
        );
        assert_eq!(tables_tsv(&tables), "A\tB\t\nc\td");
        assert!(tables_html(&tables).contains("rowspan=\"2\""));
    }

    #[test]
    fn extra_cells_do_not_pass_the_side_panel() {
        let tables = parse_tables(r#"{"rows":[["a",{"text":"side","rowspan":2}],["b","c"]]}"#);
        let layout = layout(&tables[0]);
        let side = layout.cells.iter().find(|item| item.cell.text == "side");
        assert_eq!(side.map(|item| (item.column, item.rowspan)), Some((2, 2)));
        assert_eq!(layout.cells[0].colspan, 2);
    }

    #[test]
    fn names_are_safe_and_unique() {
        let tables = parse_tables(r#"{"title":"Prices: 2026/27","rows":[["a"]]}"#);
        assert_eq!(workbook_name(&[], &tables), "Prices_ 2026_27.xlsx");
        assert_eq!(
            workbook_name(&[PathBuf::from("x/scan.png")], &[]),
            "scan.xlsx"
        );
        assert_eq!(unique_sheet_name("A", &["a".into()]), "A 2");
    }

    #[test]
    fn workbook_has_a_sheet_per_table() {
        let tables =
            parse_tables(r#"{"tables":[{"title":"One","rows":[["a","b"]]},{"rows":[["<c>"]]}]}"#);
        let path = std::env::temp_dir().join(format!("hsk-table-{}.xlsx", std::process::id()));
        write_workbook(&path, &tables).unwrap();
        let mut archive = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        let sheet = std::io::read_to_string(archive.by_name("xl/worksheets/sheet2.xml").unwrap());
        drop(archive);
        let _ = std::fs::remove_file(&path);
        assert!(sheet.unwrap().contains("&lt;c&gt;"));
    }
}
