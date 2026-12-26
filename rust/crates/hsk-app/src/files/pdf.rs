//! Shrink PDF pages to leave a 4 cm bottom field.

use std::path::{Path, PathBuf};

use gpui_kit::*;
use lopdf::{Document, Object};

const DEFAULT_BOTTOM_MARGIN_CM: f64 = 4.0;
const PT_PER_CM: f64 = 72.0 / 2.54;

pub fn run_action(cx: &mut App, root: &Path, dark: bool) {
    const TITLE: &str = "PDF: shrink for bottom margin…";
    const FILTERS: crate::path_picker::Filters =
        &[("PDF files (*.pdf)", "*.pdf"), ("All files (*.*)", "*.*")];
    let start = super::start_folder(root, "path_articles");
    crate::file_drop::open(cx, dark, "Select PDF", start, FILTERS, move |cx, paths| {
        let pdfs: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
            })
            .collect();
        if pdfs.is_empty() {
            super::show_now(cx, dark, TITLE, "⚠️ No PDF files selected.".into());
            return;
        }
        super::show_bg(cx, dark, TITLE, move || shrink_many(&pdfs));
    });
}
fn shrink_many(sources: &[PathBuf]) -> String {
    let mut lines = Vec::new();
    for source in sources {
        lines.push(format!(
            "🔵 Shrinking PDF for a {DEFAULT_BOTTOM_MARGIN_CM} cm bottom margin: {}",
            source.display()
        ));
        match shrink_pdf(source, DEFAULT_BOTTOM_MARGIN_CM) {
            Ok((output, page_count, scale)) => {
                let percent = scale * 100.0;
                lines.push(format!(
                    "✅ Wrote {} ({page_count} page(s), scale {percent:.1}%, bottom margin {DEFAULT_BOTTOM_MARGIN_CM} cm).",
                    output.display()
                ));
            }
            Err(err) => lines.push(format!("❌ {}: {err}", source.display())),
        }
    }
    lines.join("\n")
}

fn shrink_pdf(source: &Path, bottom_margin_cm: f64) -> Result<(PathBuf, usize, f64), String> {
    if !source.is_file() {
        return Err(format!("PDF not found: {}", source.display()));
    }
    if source
        .extension()
        .and_then(|ext| ext.to_str())
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("pdf"))
    {
        return Err(format!("Not a PDF file: {}", source.display()));
    }
    let output = default_output_path(source, bottom_margin_cm);
    if output == source {
        return Err("Output path must differ from the source PDF".into());
    }
    let mut doc = Document::load(source).map_err(|err| err.to_string())?;
    let pages: Vec<(u32, lopdf::ObjectId)> = doc.get_pages().into_iter().collect();
    if pages.is_empty() {
        return Err(format!("PDF has no pages: {}", source.display()));
    }
    let margin_pt = bottom_margin_cm * PT_PER_CM;
    let mut scale = 0.0;
    for (_, page_id) in &pages {
        let (width, height) = page_size(&doc, *page_id)?;
        if height <= margin_pt {
            return Err(format!(
                "Page height {height:.2} pt is not greater than bottom margin {margin_pt:.2} pt"
            ));
        }
        if width <= 0.0 || height <= 0.0 {
            return Err(format!("Invalid page size: {width} x {height}"));
        }
        scale = (height - margin_pt) / height;
        let new_width = width * scale;
        let tx = (width - new_width) / 2.0;
        let ty = margin_pt;
        let original = doc.get_page_content(*page_id);
        let mut wrapped = format!("q\n{scale:.6} 0 0 {scale:.6} {tx:.6} {ty:.6} cm\n").into_bytes();
        wrapped.extend_from_slice(&original);
        wrapped.extend_from_slice(b"\nQ\n");
        if let Ok(Object::Dictionary(dict)) = doc.get_object_mut(*page_id) {
            dict.remove(b"Contents");
        }
        doc.add_page_contents(*page_id, wrapped)
            .map_err(|err| err.to_string())?;
    }
    if let Some(parent) = output.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    doc.save(&output).map_err(|err| err.to_string())?;
    Ok((output, pages.len(), scale))
}

fn page_size(doc: &Document, page_id: lopdf::ObjectId) -> Result<(f64, f64), String> {
    let media = media_box(doc, page_id)?;
    if media.len() < 4 {
        return Err("Page MediaBox is incomplete".into());
    }
    Ok((media[2] - media[0], media[3] - media[1]))
}

fn media_box(doc: &Document, page_id: lopdf::ObjectId) -> Result<Vec<f64>, String> {
    let mut current = page_id;
    for _ in 0..32 {
        let dict = doc.get_dictionary(current).map_err(|err| err.to_string())?;
        if let Ok(Object::Array(values)) = dict.get(b"MediaBox") {
            return Ok(values.iter().map(object_f64).collect());
        }
        match dict.get(b"Parent") {
            Ok(Object::Reference(parent)) => current = *parent,
            _ => break,
        }
    }
    Err("Page has no MediaBox".into())
}

fn object_f64(value: &Object) -> f64 {
    match value {
        Object::Integer(n) => *n as f64,
        Object::Real(n) => f64::from(*n),
        _ => 0.0,
    }
}

fn default_output_path(source: &Path, bottom_margin_cm: f64) -> PathBuf {
    let label = if bottom_margin_cm.fract() == 0.0 {
        format!("{}cm", bottom_margin_cm as i64)
    } else {
        let text = format!("{bottom_margin_cm:.2}");
        format!("{}cm", text.trim_end_matches('0').trim_end_matches('.'))
    };
    let stem = source
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let ext = source
        .extension()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "pdf".into());
    source.with_file_name(format!("{stem}_bottom_{label}.{ext}"))
}
