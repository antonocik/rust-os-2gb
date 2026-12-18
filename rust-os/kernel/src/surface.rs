//! Backbuffer gambar 32-bit kanonik (0x00RRGGBB).
//!
//! Semua komposisi (wallpaper, jendela, panel) digambar ke sini dulu, lalu
//! di-blit sekali ke framebuffer supaya tidak ada flicker.

use alloc::vec::Vec;
use font8x8::UnicodeFonts;

use crate::framebuffer::{Color, Display};

#[inline]
pub const fn rgb(color: Color) -> u32 {
    ((color.r as u32) << 16) | ((color.g as u32) << 8) | color.b as u32
}

#[inline]
fn unpack(pixel: u32) -> (i32, i32, i32) {
    (
        ((pixel >> 16) & 0xFF) as i32,
        ((pixel >> 8) & 0xFF) as i32,
        (pixel & 0xFF) as i32,
    )
}

fn isqrt(value: u64) -> u64 {
    if value == 0 {
        return 0;
    }
    let mut x = value;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + value / x) / 2;
    }
    x
}

pub struct Surface {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Surface {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        let len = width.checked_mul(height)?;
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(len).ok()?;
        pixels.resize(len, 0);
        Some(Self {
            width,
            height,
            pixels,
        })
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height {
            return;
        }
        self.pixels[y * self.width + x] = rgb(color);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = ((x + w).max(0) as usize).min(self.width);
        let y1 = ((y + h).max(0) as usize).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let pixel = rgb(color);
        for row in y0..y1 {
            let start = row * self.width;
            self.pixels[start + x0..start + x1].fill(pixel);
        }
    }

    /// Menggambar kotak dengan alpha 0..=255 di atas isi yang sudah ada.
    pub fn blend_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color, alpha: u8) {
        if alpha == 0 || w <= 0 || h <= 0 {
            return;
        }
        if alpha == 255 {
            self.fill_rect(x, y, w, h, color);
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = ((x + w).max(0) as usize).min(self.width);
        let y1 = ((y + h).max(0) as usize).min(self.height);
        let (sr, sg, sb) = (color.r as i32, color.g as i32, color.b as i32);
        let a = alpha as i32;
        for row in y0..y1 {
            let start = row * self.width;
            for pixel in &mut self.pixels[start + x0..start + x1] {
                let (dr, dg, db) = unpack(*pixel);
                let r = (sr * a + dr * (255 - a)) / 255;
                let g = (sg * a + dg * (255 - a)) / 255;
                let b = (sb * a + db * (255 - a)) / 255;
                *pixel = ((r as u32) << 16) | ((g as u32) << 8) | b as u32;
            }
        }
    }

    pub fn vgradient(&mut self, top: Color, bottom: Color) {
        for row in 0..self.height {
            let t = if self.height <= 1 {
                0
            } else {
                (row * 255) / (self.height - 1)
            };
            let color = Color::lerp(top, bottom, t as u8);
            let pixel = rgb(color);
            let start = row * self.width;
            self.pixels[start..start + self.width].fill(pixel);
        }
    }

    pub fn hline(&mut self, x: i32, y: i32, w: i32, color: Color) {
        self.fill_rect(x, y, w, 1, color);
    }

    pub fn border(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.hline(x, y, w, color);
        self.hline(x, y + h - 1, w, color);
        self.fill_rect(x, y, 1, h, color);
        self.fill_rect(x + w - 1, y, 1, h, color);
    }

    /// Lingkaran penuh memakai algoritma mid-point (tanpa float).
    pub fn fill_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Color) {
        if radius <= 0 {
            return;
        }
        let mut x = radius;
        let mut y = 0;
        let mut error = 1 - radius;
        while x >= y {
            self.fill_rect(cx - x, cy + y, 2 * x + 1, 1, color);
            self.fill_rect(cx - x, cy - y, 2 * x + 1, 1, color);
            self.fill_rect(cx - y, cy + x, 2 * y + 1, 1, color);
            self.fill_rect(cx - y, cy - x, 2 * y + 1, 1, color);
            y += 1;
            if error < 0 {
                error += 2 * y + 1;
            } else {
                x -= 1;
                error += 2 * (y - x) + 1;
            }
        }
    }

    /// Lingkaran dengan alpha, untuk efek glow di wallpaper.
    ///
    /// Digambar baris per baris supaya setiap piksel hanya di-blend sekali;
    /// kalau memakai algoritma mid-point, sebagian baris kena dua kali dan
    /// muncul cincin.
    pub fn blend_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Color, alpha: u8) {
        if radius <= 0 {
            return;
        }
        let r = radius as i64;
        for dy in -radius..=radius {
            let value = r * r - (dy as i64) * (dy as i64);
            if value <= 0 {
                continue;
            }
            let span = isqrt(value as u64) as i32;
            self.blend_rect(cx - span, cy + dy, span * 2 + 1, 1, color, alpha);
        }
    }

    pub fn stroke_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Color) {
        if radius <= 0 {
            return;
        }
        let mut x = radius;
        let mut y = 0;
        let mut error = 1 - radius;
        while x >= y {
            for (dx, dy) in [
                (x, y),
                (y, x),
                (-x, y),
                (-y, x),
                (x, -y),
                (y, -x),
                (-x, -y),
                (-y, -x),
            ] {
                self.put(cx + dx, cy + dy, color);
            }
            y += 1;
            if error < 0 {
                error += 2 * y + 1;
            } else {
                x -= 1;
                error += 2 * (y - x) + 1;
            }
        }
    }

    pub fn draw_char(&mut self, x: i32, y: i32, ch: char, color: Color, scale: i32) {
        let glyph = font8x8::BASIC_FONTS
            .get(ch)
            .or_else(|| font8x8::BASIC_FONTS.get('?'));
        let Some(bitmap) = glyph else { return };
        let pixel = rgb(color);
        for (gy, bits) in bitmap.iter().enumerate() {
            for gx in 0..8 {
                if (bits >> gx) & 1 == 0 {
                    continue;
                }
                let px = x + gx as i32 * scale;
                let py = y + gy as i32 * scale;
                if px < 0 || py < 0 {
                    continue;
                }
                let (px, py) = (px as usize, py as usize);
                if px >= self.width || py >= self.height {
                    continue;
                }
                for sy in 0..scale as usize {
                    let row = py + sy;
                    if row >= self.height {
                        break;
                    }
                    let start = row * self.width;
                    let end = (px + scale as usize).min(self.width);
                    if px < end {
                        self.pixels[start + px..start + end].fill(pixel);
                    }
                }
            }
        }
    }

    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, color: Color, scale: i32) {
        let mut cursor = x;
        for ch in text.chars() {
            self.draw_char(cursor, y, ch, color, scale);
            cursor += 8 * scale;
        }
    }

    pub fn text_width(text: &str, scale: i32) -> i32 {
        text.chars().count() as i32 * 8 * scale
    }

    pub fn blit_to(&self, display: &mut Display) {
        display.blit(&self.pixels, self.width, self.height);
    }
}
