//! Local OCR via Windows.Media.Ocr.

use std::path::Path;

use anyhow::{Context, Result};

/// Recognize text in an image file, one paragraph per line.
///
/// Languages: user profile, then `ru` / `en`.
pub fn recognize_file(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    recognize_bytes(&bytes)
}

/// Recognize text in encoded image bytes.
pub fn recognize_bytes(bytes: &[u8]) -> Result<String> {
    #[cfg(windows)]
    {
        windows_ocr(bytes)
    }
    #[cfg(not(windows))]
    {
        let _ = bytes;
        anyhow::bail!("Local OCR is available on Windows")
    }
}

#[cfg(windows)]
fn windows_ocr(bytes: &[u8]) -> Result<String> {
    use windows::core::HSTRING;
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.get()?;
    writer.FlushAsync()?.get()?;
    stream.Seek(0)?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
    let limit = OcrEngine::MaxImageDimension()?;
    if decoder.PixelWidth()?.max(decoder.PixelHeight()?) > limit {
        let (smaller, _) = crate::ai::prepare_image(bytes, limit)?;
        return windows_ocr(&smaller);
    }
    let bitmap = decoder.GetSoftwareBitmapAsync()?.get()?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .ok()
        .or_else(|| {
            Language::CreateLanguage(&HSTRING::from("ru"))
                .ok()
                .and_then(|lang| OcrEngine::TryCreateFromLanguage(&lang).ok())
        })
        .or_else(|| {
            Language::CreateLanguage(&HSTRING::from("en"))
                .ok()
                .and_then(|lang| OcrEngine::TryCreateFromLanguage(&lang).ok())
        })
        .context("Windows OCR engine is not available")?;
    let result = engine.RecognizeAsync(&bitmap)?.get()?;
    let mut lines = Vec::new();
    for line in result.Lines()? {
        let (mut top, mut bottom) = (f32::MAX, f32::MIN);
        for word in line.Words()? {
            let rect = word.BoundingRect()?;
            top = top.min(rect.Y);
            bottom = bottom.max(rect.Y + rect.Height);
        }
        lines.push(TextLine {
            text: line.Text()?.to_string(),
            top,
            bottom,
        });
    }
    Ok(join_paragraphs(&lines))
}

/// Recognized line and its vertical place in pixels.
struct TextLine {
    text: String,
    top: f32,
    bottom: f32,
}

/// Join wrapped lines with spaces and start a new line after a vertical gap.
fn join_paragraphs(lines: &[TextLine]) -> String {
    let mut out = String::new();
    for (index, line) in lines.iter().enumerate() {
        if let Some(previous) = index.checked_sub(1).map(|index| &lines[index]) {
            let height = (line.bottom - line.top).min(previous.bottom - previous.top);
            let gap = line.top - previous.bottom;
            // A line far above the previous one starts the next column.
            let apart = gap > height * 0.9 || line.bottom < previous.top;
            out.push(if apart { '\n' } else { ' ' });
        }
        out.push_str(line.text.trim());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{join_paragraphs, TextLine};

    fn line(text: &str, top: f32) -> TextLine {
        TextLine {
            text: text.into(),
            top,
            bottom: top + 20.,
        }
    }

    #[test]
    fn gap_starts_a_new_paragraph() {
        let lines = [line("one", 0.), line("two", 30.), line("three", 80.)];
        assert_eq!(join_paragraphs(&lines), "one two\nthree");
    }

    #[test]
    fn next_column_starts_a_new_paragraph() {
        let lines = [line("left", 200.), line("right", 0.)];
        assert_eq!(join_paragraphs(&lines), "left\nright");
    }
}
