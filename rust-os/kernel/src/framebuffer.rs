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

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Color) {
        for dy in 0..h {
            for dx in 0..w {
                self.put_pixel(x + dx, y + dy, color);
            }
        }
    }

    pub fn clear(&mut self, color: Color) {
        let (w, h) = (self.width, self.height);
        self.fill_rect(0, 0, w, h, color);
    }

    /// Menggeser seluruh layar ke atas sebanyak `rows` baris piksel.
    pub fn scroll_up(&mut self, rows: usize) {
        if rows == 0 || rows >= self.height {
            return;
        }
        let shift = rows * self.pitch;
        let total = (self.height - rows) * self.pitch;
        unsafe {
            core::ptr::copy(self.address.add(shift), self.address, total);
            core::ptr::write_bytes(self.address.add(total), 0, self.height * self.pitch - total);
        }
    }
}
