//! Framebuffer linear dari Limine. Mendukung 32/24/16 bpp.

use crate::limine::Framebuffer;

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const WHITE: Color = Color::rgb(0xF2, 0xF2, 0xF2);
    pub const GREEN: Color = Color::rgb(0x6B, 0xE0, 0x6B);
    pub const CYAN: Color = Color::rgb(0x5C, 0xC8, 0xF0);
    pub const YELLOW: Color = Color::rgb(0xF0, 0xD0, 0x60);
    pub const RED: Color = Color::rgb(0xF0, 0x6C, 0x6C);
    pub const GREY: Color = Color::rgb(0x90, 0x98, 0xA0);
    pub const DARK: Color = Color::rgb(0x14, 0x18, 0x20);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Interpolasi linear `t` = 0 -> self, 255 -> other.
    pub const fn lerp(self, other: Color, t: u8) -> Color {
        let t = t as u32;
        let inv = 255 - t;
        let r = ((self.r as u32) * inv + (other.r as u32) * t) / 255;
        let g = ((self.g as u32) * inv + (other.g as u32) * t) / 255;
        let b = ((self.b as u32) * inv + (other.b as u32) * t) / 255;
        Color::rgb(r as u8, g as u8, b as u8)
    }
}

pub struct Display {
    address: *mut u8,
    pub width: usize,
    pub height: usize,
    pitch: usize,
    bpp: u16,
    red_shift: u8,
    red_size: u8,
    green_shift: u8,
    green_size: u8,
    blue_shift: u8,
    blue_size: u8,
}

unsafe impl Send for Display {}

impl Display {
    pub fn from_limine(fb: &Framebuffer) -> Option<Self> {
        if fb.address.is_null() || fb.width == 0 || fb.height == 0 {
            return None;
        }
        if fb.bpp != 16 && fb.bpp != 24 && fb.bpp != 32 {
            return None;
        }
        Some(Self {
            address: fb.address,
            width: fb.width as usize,
            height: fb.height as usize,
            pitch: fb.pitch as usize,
            bpp: fb.bpp,
            red_shift: fb.red_mask_shift,
            red_size: fb.red_mask_size,
            green_shift: fb.green_mask_shift,
            green_size: fb.green_mask_size,
            blue_shift: fb.blue_mask_shift,
            blue_size: fb.blue_mask_size,
        })
    }

    pub fn bytes_per_pixel(&self) -> usize {
        (self.bpp / 8) as usize
    }

    fn pack(&self, color: Color) -> u32 {
        let part = |value: u8, size: u8, shift: u8| -> u32 {
            if size == 0 {
                0
            } else {
                ((value as u32 >> (8 - size.min(8))) << shift) as u32
            }
        };
        part(color.r, self.red_size, self.red_shift)
            | part(color.g, self.green_size, self.green_shift)
            | part(color.b, self.blue_size, self.blue_shift)
    }

    pub fn put_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        let pixel = self.pack(color);
        let offset = y * self.pitch + x * self.bytes_per_pixel();
        unsafe {
            let ptr = self.address.add(offset);
            match self.bpp {
                32 => (ptr as *mut u32).write_volatile(pixel),
                24 => {
                    let bytes = pixel.to_le_bytes();
                    ptr.write_volatile(bytes[0]);
                    ptr.add(1).write_volatile(bytes[1]);
                    ptr.add(2).write_volatile(bytes[2]);
                }
                _ => (ptr as *mut u16).write_volatile(pixel as u16),
            }
        }
    }

    fn is_packed_rgb(&self) -> bool {
        self.bpp == 32
            && self.red_shift == 16
            && self.red_size == 8
            && self.green_shift == 8
            && self.green_size == 8
            && self.blue_shift == 0
            && self.blue_size == 8
    }

    /// Menyalin backbuffer kanonik 0x00RRGGBB ke framebuffer.
    pub fn blit(&mut self, pixels: &[u32], width: usize, height: usize) {
        let copy_w = width.min(self.width);
        let copy_h = height.min(self.height);
        if copy_w == 0 || copy_h == 0 || pixels.len() < width * height {
            return;
        }
        if self.is_packed_rgb() {
            let stride = self.pitch / 4;
            let destination = self.address as *mut u32;
            for row in 0..copy_h {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        pixels.as_ptr().add(row * width),
                        destination.add(row * stride),
                        copy_w,
                    );
                }
            }
            return;
        }
        for row in 0..copy_h {
            for col in 0..copy_w {
                let pixel = pixels[row * width + col];
                let color = Color::rgb(
                    ((pixel >> 16) & 0xFF) as u8,
                    ((pixel >> 8) & 0xFF) as u8,
                    (pixel & 0xFF) as u8,
                );
                self.put_pixel(col, row, color);
            }
        }
    }

}
