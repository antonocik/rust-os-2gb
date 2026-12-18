//! Konsol teks di atas framebuffer, dicerminkan ke serial.
//!
//! Glyph 8x8 dari crate `font8x8`, diskalakan 2x supaya terbaca di layar
//! resolusi tinggi. 80x50 karakter pada 1280x800.

use core::fmt::{self, Write};
use font8x8::UnicodeFonts;
use spin::Mutex;

use crate::framebuffer::{Color, Display};
use crate::serial;

const GLYPH_W: usize = 8;
const GLYPH_H: usize = 8;
const SCALE: usize = 2;
const CELL_W: usize = GLYPH_W * SCALE;
const LINE_SPACING: usize = 6;
const CELL_H: usize = GLYPH_H * SCALE + LINE_SPACING;
const MARGIN_X: usize = 8;
const MARGIN_Y: usize = 8;

pub struct Console {
    display: Option<Display>,
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    fg: Color,
    bg: Color,
}

impl Console {
    pub const fn new() -> Self {
        Self {
            display: None,
            cols: 0,
            rows: 0,
            x: 0,
            y: 0,
            fg: Color::WHITE,
            bg: Color::DARK,
        }
    }

    pub fn attach(&mut self, mut display: Display) {
        display.clear(self.bg);
        self.cols = display.width.saturating_sub(MARGIN_X * 2) / CELL_W;
        self.rows = display.height.saturating_sub(MARGIN_Y * 2) / CELL_H;
        self.display = Some(display);
        self.x = 0;
        self.y = 0;
    }

    pub fn set_color(&mut self, fg: Color) {
        self.fg = fg;
    }

    pub fn size(&self) -> (usize, usize) {
        (self.cols, self.rows)
    }

    fn draw_char(&mut self, ch: char, col: usize, row: usize) {
        let glyph = font8x8::BASIC_FONTS.get(ch).or_else(|| font8x8::BASIC_FONTS.get('?'));
        let Some(bitmap) = glyph else { return };

        let x0 = MARGIN_X + col * CELL_W;
        let y0 = MARGIN_Y + row * CELL_H;
        let (fg, bg) = (self.fg, self.bg);
        let Some(display) = self.display.as_mut() else { return };

        for (gy, bits) in bitmap.iter().enumerate() {
            for gx in 0..GLYPH_W {
                let on = (bits >> gx) & 1 == 1;
                let color = if on { fg } else { bg };
                for sy in 0..SCALE {
                    for sx in 0..SCALE {
                        display.put_pixel(x0 + gx * SCALE + sx, y0 + gy * SCALE + sy, color);
                    }
                }
            }
        }
    }

    fn newline(&mut self) {
        self.x = 0;
        self.y += 1;
        if self.y >= self.rows {
            if let Some(display) = self.display.as_mut() {
                display.scroll_up(CELL_H);
            }
            self.y = self.rows.saturating_sub(1);
        }
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.newline(),
            b'\r' => self.x = 0,
            0x08 => {
                if self.x > 0 {
                    self.x -= 1;
                    self.draw_char(' ', self.x, self.y);
                }
            }
            _ => {
                let ch = if byte.is_ascii() { byte as char } else { '?' };
                if self.x >= self.cols {
                    self.newline();
                }
                self.draw_char(ch, self.x, self.y);
                self.x += 1;
            }
        }
    }

    pub fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    pub fn clear(&mut self) {
        if let Some(display) = self.display.as_mut() {
            display.clear(self.bg);
        }
        self.x = 0;
        self.y = 0;
    }
}

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        Console::write_str(self, s);
        Ok(())
    }
}

pub static CONSOLE: Mutex<Console> = Mutex::new(Console::new());

pub fn init() {
    match crate::limine::framebuffer().and_then(Display::from_limine) {
        Some(display) => CONSOLE.lock().attach(display),
        None => {
            // Tanpa framebuffer (mis. boot headless), serial tetap jadi konsol.
            let mut console = CONSOLE.lock();
            console.cols = 80;
            console.rows = 50;
        }
    }
}

pub fn size() -> (usize, usize) {
    CONSOLE.lock().size()
}

pub fn has_framebuffer() -> bool {
    CONSOLE.lock().display.is_some()
}

pub fn set_color(color: Color) {
    CONSOLE.lock().set_color(color);
}

pub fn clear() {
    CONSOLE.lock().clear();
}

pub fn _print(args: fmt::Arguments) {
    let mut console = CONSOLE.lock();
    let mut serial = serial::SERIAL.lock();
    let mut sink = DualWriter {
        console: &mut *console,
        serial: &mut *serial,
    };
    let _ = sink.write_fmt(args);
}

struct DualWriter<'a> {
    console: &'a mut Console,
    serial: &'a mut serial::Serial,
}

impl Write for DualWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.console.write_str(s);
        for b in s.bytes() {
            if b == b'\n' {
                self.serial.send(b'\r');
            }
            self.serial.send(b);
        }
        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::console::_print(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::console::_print(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::console::_print(format_args!("{}\n", format_args!($($arg)*)))
    };
}
