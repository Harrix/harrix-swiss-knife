//! Screenshot annotation document and rasterization.

use super::raster::{
    blur_rect, draw_arrow, draw_ellipse, draw_line, draw_rect, pixelate_rect, put_pixel,
    restore_rect, ShotImage,
};

/// Annotation tools shown on the preview toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Arrow,
    Rectangle,
    Ellipse,
    Step,
    Line,
    Pen,
    Highlight,
    Blur,
    Pixelate,
    Eraser,
    Text,
    Eyedropper,
    Crop,
}

impl Tool {
    pub fn tip(self) -> &'static str {
        match self {
            Self::Select => "Select / view (Shift+click: several)",
            Self::Arrow => "Arrow (Shift: 0° / 45°)",
            Self::Rectangle => "Rectangle (Shift: square)",
            Self::Ellipse => "Ellipse (Shift: circle)",
            Self::Step => "Step — numbered circles",
            Self::Line => "Line (Shift: 0° / 45°)",
            Self::Pen => "Pen",
            Self::Highlight => "Highlight (Shift: square)",
            Self::Blur => "Blur (Shift: square)",
            Self::Pixelate => "Pixelate (Shift: square)",
            Self::Eraser => "Smart eraser (Shift: square)",
            Self::Text => "Text",
            Self::Eyedropper => "Eyedropper — click a pixel to copy HEX and open color formats",
            Self::Crop => "Crop",
        }
    }
}

/// One committed annotation.
#[derive(Clone, Debug)]
pub enum Annotation {
    Arrow {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: [u8; 4],
    },
    Rect {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: [u8; 4],
    },
    Ellipse {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: [u8; 4],
    },
    Line {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: [u8; 4],
    },
    Pen {
        points: Vec<(i32, i32)>,
        color: [u8; 4],
    },
    Highlight {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    },
    Blur {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    },
    Pixelate {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    },
    Erase {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    },
    Step {
        x: i32,
        y: i32,
        n: u32,
        color: [u8; 4],
    },
    Text {
        x: i32,
        y: i32,
        text: String,
        color: [u8; 4],
    },
}

/// Flatten `annotations` onto a copy of `base`.
pub fn flatten(base: &ShotImage, original: &ShotImage, annotations: &[Annotation]) -> ShotImage {
    let mut out = base.clone();
    for item in annotations {
        paint(&mut out, original, item);
    }
    out
}

fn paint(image: &mut ShotImage, original: &ShotImage, item: &Annotation) {
    const STROKE: i32 = 3;
    match item {
        Annotation::Arrow {
            x0,
            y0,
            x1,
            y1,
            color,
        } => {
            draw_arrow(image, *x0, *y0, *x1, *y1, *color, STROKE);
        }
        Annotation::Rect {
            x0,
            y0,
            x1,
            y1,
            color,
        } => {
            draw_rect(image, *x0, *y0, *x1, *y1, *color, STROKE, false);
        }
        Annotation::Ellipse {
            x0,
            y0,
            x1,
            y1,
            color,
        } => {
            draw_ellipse(image, *x0, *y0, *x1, *y1, *color, STROKE);
        }
        Annotation::Line {
            x0,
            y0,
            x1,
            y1,
            color,
        } => {
            draw_line(image, *x0, *y0, *x1, *y1, *color, STROKE);
        }
        Annotation::Pen { points, color } => {
            for pair in points.windows(2) {
                draw_line(
                    image, pair[0].0, pair[0].1, pair[1].0, pair[1].1, *color, STROKE,
                );
            }
        }
        Annotation::Highlight { x0, y0, x1, y1 } => {
            draw_rect(image, *x0, *y0, *x1, *y1, [255, 225, 74, 96], 1, true);
        }
        Annotation::Blur { x0, y0, x1, y1 } => blur_rect(image, *x0, *y0, *x1, *y1),
        Annotation::Pixelate { x0, y0, x1, y1 } => pixelate_rect(image, *x0, *y0, *x1, *y1, 16),
        Annotation::Erase { x0, y0, x1, y1 } => restore_rect(image, original, *x0, *y0, *x1, *y1),
        Annotation::Step { x, y, n, color } => draw_step(image, *x, *y, *n, *color),
        Annotation::Text { x, y, text, color } => {
            let _ = hsk_win::draw_text_rgba(
                &mut image.rgba,
                image.width,
                image.height,
                *x,
                *y,
                text,
                *color,
                22,
            );
        }
    }
}

fn draw_step(image: &mut ShotImage, x: i32, y: i32, n: u32, color: [u8; 4]) {
    let radius = 16;
    for oy in -radius..=radius {
        for ox in -radius..=radius {
            if ox * ox + oy * oy <= radius * radius {
                put_pixel(image, x + ox, y + oy, color);
            }
        }
    }
    let label = n.to_string();
    let ink = if luminance(color) > 160 {
        [20, 20, 20, 255]
    } else {
        [255, 255, 255, 255]
    };
    let _ = hsk_win::draw_text_rgba(
        &mut image.rgba,
        image.width,
        image.height,
        x - 6,
        y - 10,
        &label,
        ink,
        16,
    );
}

fn luminance(color: [u8; 4]) -> u32 {
    (u32::from(color[0]) * 3 + u32::from(color[1]) * 6 + u32::from(color[2])) / 10
}

/// Parse `#rrggbb` into opaque RGBA.
pub fn parse_hex(text: &str) -> Option<[u8; 4]> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some([
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
        255,
    ])
}

pub fn to_hex(color: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}
