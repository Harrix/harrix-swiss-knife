//! Local OCR via Windows.Media.Ocr.

use std::path::Path;

use anyhow::{Context, Result};

/// Recognize text in an image file. Languages: user profile, then `ru` / `en`.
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
    Ok(result.Text()?.to_string())
}
