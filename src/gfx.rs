//! Drawing helpers over raylib: colours, shapes and text that scale with the
//! screen, so no layout uses a fixed resolution.

use raylib_sys as rl;
use std::ffi::CString;

pub type Color = rl::Color;

pub const fn rgb(hex: u32) -> Color {
    Color {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
        a: 255,
    }
}

pub const fn rgba(hex: u32, alpha: u8) -> Color {
    Color {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
        a: alpha,
    }
}

pub fn v2(x: f32, y: f32) -> rl::Vector2 {
    rl::Vector2 { x, y }
}

/// A loaded face at a base size, drawn at whatever size a screen needs.
pub struct Face {
    pub font: rl::Font,
    loaded: bool,
}

impl Face {
    /// The runtime's Gizlet Sans, an older runtime's own copy, the copy in
    /// `assets/fonts`, or raylib's built-in face, which has no Chinese.
    pub fn load(codepoints: &[i32]) -> Face {
        let mut candidates: Vec<std::path::PathBuf> = Vec::new();
        if let Some(dir) = std::env::var_os("GIZLET_FONT_DIR") {
            candidates.push(std::path::PathBuf::from(dir).join("GizletSans-Regular.ttf"));
        }
        if let Some(dir) = crate::exe_dir() {
            candidates.push(dir.join("assets/fonts/GizletSans-Regular.ttf"));
            candidates.push(dir.join("assets").join("fonts").join("GizletSans-Regular.ttf"));
        }
        for path in candidates {
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.to_str().and_then(|text| CString::new(text).ok()) else {
                continue;
            };
            let mut points = codepoints.to_vec();
            points.push('?' as i32);
            points.sort_unstable();
            points.dedup();
            let font = unsafe { rl::LoadFontEx(name.as_ptr(), 96, points.as_mut_ptr(), points.len() as i32) };
            if font.texture.id != 0 {
                return Face { font, loaded: true };
            }
        }
        Face { font: unsafe { rl::GetFontDefault() }, loaded: false }
    }

    /// Whether the face can draw Chinese.
    pub fn has_chinese(&self) -> bool {
        self.loaded
    }

    pub fn measure(&self, text: &str, size: f32) -> f32 {
        let Some(text) = CString::new(text).ok() else {
            return 0.0;
        };
        unsafe { rl::MeasureTextEx(self.font, text.as_ptr(), size, size * 0.06).x }
    }

    pub fn draw(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let Some(text) = CString::new(text).ok() else {
            return;
        };
        unsafe { rl::DrawTextEx(self.font, text.as_ptr(), v2(x, y), size, size * 0.06, color) };
    }

    pub fn draw_centered(&self, text: &str, cx: f32, y: f32, size: f32, color: Color) {
        let width = self.measure(text, size);
        self.draw(text, cx - width / 2.0, y, size, color);
    }

    /// `text` at `size`, shrunk to fit `max_width` when it is wider.
    pub fn draw_fitted(&self, text: &str, cx: f32, y: f32, size: f32, max_width: f32, color: Color) -> f32 {
        let width = self.measure(text, size);
        let size = if width > max_width && width > 0.0 { size * max_width / width } else { size };
        self.draw_centered(text, cx, y, size, color);
        size
    }

    /// Centred text with a soft outline, so words stay readable over the sand
    /// without a panel behind them.
    pub fn draw_haloed(&self, text: &str, cx: f32, y: f32, size: f32, color: Color, halo: Color) {
        let x = cx - self.measure(text, size) / 2.0;
        let gap = (size * 0.07).max(1.5);
        for (dx, dy) in [(-gap, 0.0), (gap, 0.0), (0.0, -gap), (0.0, gap), (-gap, -gap), (gap, gap)] {
            self.draw(text, x + dx, y + dy, size, halo);
        }
        self.draw(text, x, y, size, color);
    }
}

impl Drop for Face {
    fn drop(&mut self) {
        if self.loaded {
            unsafe { rl::UnloadFont(self.font) };
        }
    }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32, color: Color) {
    unsafe { rl::DrawRectangleRec(rl::Rectangle { x, y, width: w, height: h }, color) };
}

pub fn rounded(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    unsafe {
        rl::DrawRectangleRounded(rl::Rectangle { x, y, width: w, height: h }, radius, 8, color);
    }
}

pub fn circle(x: f32, y: f32, radius: f32, color: Color) {
    unsafe { rl::DrawCircleV(v2(x, y), radius, color) };
}

pub fn circle_ring(x: f32, y: f32, radius: f32, thickness: f32, color: Color) {
    unsafe { rl::DrawRing(v2(x, y), radius - thickness / 2.0, radius + thickness / 2.0, 0.0, 360.0, 48, color) };
}

pub fn ellipse(x: f32, y: f32, rx: f32, ry: f32, color: Color) {
    unsafe { rl::DrawEllipse(x as i32, y as i32, rx, ry, color) };
}

pub fn triangle(a: rl::Vector2, b: rl::Vector2, c: rl::Vector2, color: Color) {
    // raylib draws only counter-clockwise triangles, so draw both windings and
    // let a call site pass its corners in whatever order reads best.
    unsafe {
        rl::DrawTriangle(a, b, c, color);
        rl::DrawTriangle(a, c, b, color);
    }
}

pub fn line(a: rl::Vector2, b: rl::Vector2, thickness: f32, color: Color) {
    unsafe { rl::DrawLineEx(a, b, thickness, color) };
}

pub fn faded(color: Color, alpha: f32) -> Color {
    Color { a: (color.a as f32 * alpha.clamp(0.0, 1.0)) as u8, ..color }
}
