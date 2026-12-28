//! GDI text masks for screenshot labels, plus the installed font list.

use std::collections::BTreeSet;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, LPARAM, SIZE};
use windows::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC,
    DeleteObject, EnumFontFamiliesExW, ExtTextOutW, GdiFlush, GetTextExtentExPointW,
    GetTextMetricsW, SelectObject, SetBkMode, SetTextColor, ANTIALIASED_QUALITY, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS,
    ETO_OPTIONS, FF_DONTCARE, FONT_CHARSET, HDC, HFONT, HGDIOBJ, LOGFONTW, OUT_DEFAULT_PRECIS,
    RUSSIAN_CHARSET, TEXTMETRICW, TRANSPARENT,
};

/// Horizontal text alignment inside a box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlignment {
    #[default]
    Left,
    Center,
    Right,
}

/// Font used for a text mask. `px` is the em height in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct TextFont {
    pub family: String,
    pub px: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
}

/// 8-bit coverage of rendered text.
#[derive(Clone, Debug)]
pub struct TextMask {
    pub width: u32,
    pub height: u32,
    pub coverage: Vec<u8>,
}

struct Context {
    dc: HDC,
    font: HFONT,
    previous: HGDIOBJ,
}

impl Context {
    fn new(font: &TextFont) -> Option<Self> {
        let face: Vec<u16> = font.family.encode_utf16().chain([0]).collect();
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return None;
            }
            let handle = CreateFontW(
                -(font.px.round() as i32).max(4),
                0,
                0,
                0,
                if font.bold { 700 } else { 400 },
                u32::from(font.italic),
                u32::from(font.underline),
                u32::from(font.strikeout),
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                u32::from(DEFAULT_PITCH.0 | FF_DONTCARE.0),
                PCWSTR(face.as_ptr()),
            );
            let previous = SelectObject(dc, handle.into());
            Some(Self {
                dc,
                font: handle,
                previous,
            })
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            let _ = SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.font.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Make bundled fonts available to GDI in this process.
pub fn register_memory_fonts(fonts: &[&[u8]]) {
    for font in fonts {
        let count = 0u32;
        unsafe {
            let _ = AddFontMemResourceEx(font.as_ptr().cast(), font.len() as u32, None, &count);
        }
    }
}

/// Average character width and line height in pixels.
pub fn font_metrics(font: &TextFont) -> (f32, f32) {
    let fallback = (font.px * 0.6, font.px * 1.3);
    let metrics = |font: &TextFont| {
        let context = Context::new(font)?;
        let mut metrics = TEXTMETRICW::default();
        unsafe { GetTextMetricsW(context.dc, &mut metrics) }
            .as_bool()
            .then_some(metrics)
    };
    match (metrics(&enlarged(font)), metrics(font)) {
        (Some(large), Some(own)) => (
            large.tmAveCharWidth as f32 / MEASURE_SCALE,
            own.tmHeight as f32,
        ),
        _ => fallback,
    }
}

/// Height of `text` wrapped to `width` pixels.
pub fn wrapped_text_height(text: &str, font: &TextFont, width: u32) -> u32 {
    let Some(ruler) = Context::new(&enlarged(font)) else {
        return 0;
    };
    let lines = wrap(&ruler, text, width).len();
    (lines as f32 * font_metrics(font).1).ceil() as u32
}

/// Render `text` wrapped and clipped to a `width` x `height` box.
pub fn render_text_box(
    text: &str,
    font: &TextFont,
    align: TextAlignment,
    width: u32,
    height: u32,
) -> Option<TextMask> {
    let ruler = Context::new(&enlarged(font))?;
    let lines = wrap(&ruler, text, width);
    draw(font, &ruler, &lines, align, width, height)
}

/// Render a single line in a mask that is as small as the text.
pub fn render_text_line(text: &str, font: &TextFont) -> Option<TextMask> {
    let ruler = Context::new(&enlarged(font))?;
    let wide: Vec<u16> = text.encode_utf16().collect();
    let width = char_ends(&ruler, &wide).last().copied()?.ceil().max(1.);
    let height = font_metrics(font).1.max(1.);
    let lines = [text.to_string()];
    let left = TextAlignment::Left;
    draw(font, &ruler, &lines, left, width as u32, height as u32)
}

/// GDI rounds character widths to whole pixels, so text is measured in a large font.
const MEASURE_SCALE: f32 = 16.;

fn enlarged(font: &TextFont) -> TextFont {
    TextFont {
        px: font.px * MEASURE_SCALE,
        ..font.clone()
    }
}

/// Right edge of every UTF-16 unit in pixels of the original font.
fn char_ends(ruler: &Context, wide: &[u16]) -> Vec<f32> {
    let mut ends = vec![0i32; wide.len()];
    let mut size = SIZE::default();
    if !wide.is_empty() {
        let _ = unsafe {
            GetTextExtentExPointW(
                ruler.dc,
                PCWSTR(wide.as_ptr()),
                wide.len() as i32,
                0,
                None,
                Some(ends.as_mut_ptr()),
                &mut size,
            )
        };
    }
    ends.iter().map(|end| *end as f32 / MEASURE_SCALE).collect()
}

/// Break lines the way the text editor does: a space counts as part of the line,
/// and a word wider than the box is split.
fn wrap(ruler: &Context, text: &str, width: u32) -> Vec<String> {
    text.replace("\r\n", "\n")
        .split('\n')
        .flat_map(|line| wrap_line(ruler, line, width as f32 + 1.))
        .collect()
}

fn wrap_line(ruler: &Context, line: &str, width: f32) -> Vec<String> {
    let wide: Vec<u16> = line.encode_utf16().collect();
    let ends = char_ends(ruler, &wide);
    let mut lines = Vec::new();
    // Start of the current line and of its last word, in bytes and in pixels.
    let (mut start, mut start_x) = (0, 0.);
    let mut word: Option<(usize, f32)> = None;
    let (mut unit, mut x) = (0, 0.);
    let mut after_space = false;
    for (at, ch) in line.char_indices() {
        if after_space && ch != ' ' && at > start {
            word = Some((at, x));
        }
        after_space = ch == ' ';
        unit += ch.len_utf16();
        let end = ends[unit - 1];
        if end - start_x > width && at > start {
            let (cut, cut_x) = word.take().unwrap_or((at, x));
            lines.push(line[start..cut].trim_end_matches(' ').to_string());
            (start, start_x) = (cut, cut_x);
        }
        x = end;
    }
    lines.push(line[start..].to_string());
    lines
}

/// Paint one line with every character at its measured place.
fn draw_line(context: &Context, ruler: &Context, line: &str, align: TextAlignment, at: (u32, i32)) {
    let wide: Vec<u16> = line.encode_utf16().collect();
    let ends = char_ends(ruler, &wide);
    let Some(length) = ends.last() else {
        return;
    };
    let spare = at.0 as f32 - length;
    let left = match align {
        TextAlignment::Left => 0.,
        TextAlignment::Center => spare / 2.,
        TextAlignment::Right => spare,
    };
    let mut from = 0;
    let steps: Vec<i32> = ends
        .iter()
        .map(|end| {
            let to = end.round() as i32;
            let step = to - from;
            from = to;
            step
        })
        .collect();
    unsafe {
        let _ = ExtTextOutW(
            context.dc,
            left.round() as i32,
            at.1,
            ETO_OPTIONS(0),
            None,
            PCWSTR(wide.as_ptr()),
            wide.len() as u32,
            Some(steps.as_ptr()),
        );
    }
}

fn draw(
    font: &TextFont,
    ruler: &Context,
    lines: &[String],
    align: TextAlignment,
    width: u32,
    height: u32,
) -> Option<TextMask> {
    if width == 0 || height == 0 || width > 32_000 || height > 32_000 {
        return None;
    }
    let context = Context::new(font)?;
    let line_height = font_metrics(font).1;
    unsafe {
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let bitmap =
            CreateDIBSection(Some(context.dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(bitmap.into());
            return None;
        }
        let count = width as usize * height as usize * 4;
        std::ptr::write_bytes(bits.cast::<u8>(), 0, count);
        let previous = SelectObject(context.dc, bitmap.into());
        let _ = SetBkMode(context.dc, TRANSPARENT);
        let _ = SetTextColor(context.dc, COLORREF(0x00FF_FFFF));
        for (index, line) in lines.iter().enumerate() {
            let top = (index as f32 * line_height) as i32;
            draw_line(&context, ruler, line, align, (width, top));
        }
        let _ = GdiFlush();
        let pixels = std::slice::from_raw_parts(bits.cast::<u8>(), count);
        // White text on black: every channel holds the glyph coverage.
        let coverage = pixels.chunks_exact(4).map(|px| px[1]).collect();
        let _ = SelectObject(context.dc, previous);
        let _ = DeleteObject(bitmap.into());
        Some(TextMask {
            width,
            height,
            coverage,
        })
    }
}
/// Installed font families, sorted; optionally only those with Cyrillic.
pub fn font_families(cyrillic_only: bool) -> Vec<String> {
    let mut found: BTreeSet<(String, String)> = BTreeSet::new();
    let charset: FONT_CHARSET = if cyrillic_only {
        RUSSIAN_CHARSET
    } else {
        DEFAULT_CHARSET
    };
    let query = LOGFONTW {
        lfCharSet: charset,
        ..Default::default()
    };
    unsafe {
        let dc = CreateCompatibleDC(None);
        let _ = EnumFontFamiliesExW(
            dc,
            &query,
            Some(collect_family),
            LPARAM(&mut found as *mut _ as isize),
            0,
        );
        let _ = DeleteDC(dc);
    }
    found.into_iter().map(|(_, name)| name).collect()
}

unsafe extern "system" fn collect_family(
    font: *const LOGFONTW,
    _metrics: *const TEXTMETRICW,
    _kind: u32,
    data: LPARAM,
) -> i32 {
    let found = unsafe { &mut *(data.0 as *mut BTreeSet<(String, String)>) };
    let face = unsafe { &(*font).lfFaceName };
    let len = face.iter().position(|&ch| ch == 0).unwrap_or(face.len());
    let name = String::from_utf16_lossy(&face[..len]);
    // `@` families are rotated variants for vertical writing.
    if !name.is_empty() && !name.starts_with('@') {
        found.insert((name.to_lowercase(), name));
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arial() -> TextFont {
        TextFont {
            family: "Arial".into(),
            px: 24.,
            bold: false,
            italic: false,
            underline: false,
            strikeout: false,
        }
    }

    #[test]
    fn line_mask_has_ink() {
        let mask = render_text_line("12", &arial()).unwrap();
        assert!(mask.width > 8 && mask.height > 12);
        assert!(mask.coverage.iter().any(|value| *value > 200));
    }

    #[test]
    fn wrapped_text_is_taller_in_a_narrow_box() {
        let text = "one two three four";
        let wide = wrapped_text_height(text, &arial(), 600);
        let narrow = wrapped_text_height(text, &arial(), 60);
        assert!(narrow > wide);
    }

    #[test]
    fn long_words_are_split_and_spaces_count() {
        let ruler = Context::new(&enlarged(&arial())).unwrap();
        let lines = wrap_line(&ruler, &"w".repeat(20), 100.);
        assert!(lines.len() > 2);
        assert_eq!(lines.concat(), "w".repeat(20));
        let wide: Vec<u16> = "one two".encode_utf16().collect();
        let width = *char_ends(&ruler, &wide).last().unwrap();
        assert_eq!(wrap_line(&ruler, "one two", width), ["one two"]);
        assert_eq!(wrap_line(&ruler, "one two ", width), ["one", "two "]);
    }
    #[test]
    fn cyrillic_list_is_a_subset() {
        let all = font_families(false);
        assert!(all.iter().any(|name| name == "Arial"));
        assert!(font_families(true).len() <= all.len());
    }
}
