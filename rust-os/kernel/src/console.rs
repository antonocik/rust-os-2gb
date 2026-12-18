//! Konsol teks berbasis grid karakter.
//!
//! Konsol tidak lagi menggambar langsung ke framebuffer: isinya disimpan
//! sebagai sel karakter, lalu desktop (jendela Terminal) yang merendernya.
//! Semua output tetap dicerminkan ke serial COM1.

use alloc::vec::Vec;
use core::fmt::{self, Write};
use spin::Mutex;

use crate::framebuffer::Color;
use crate::serial;
use crate::surface::Surface;

pub const TERM_COLS: usize = 80;
pub const TERM_ROWS: usize = 24;
pub const CELL_W: i32 = 8;
pub const CELL_H: i32 = 14;

#[derive(Clone, Copy)]
pub struct Cell {
    pub ch: u8,
    pub fg: Color,
    pub bg: Color,
}

const EMPTY: Cell = Cell {
    ch: b' ',
    fg: Color::WHITE,
    bg: Color::DARK,
};

pub struct Console {
    cells: Vec<Cell>,
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    fg: Color,
    bg: Color,
    framebuffer: bool,
}

impl Console {
    pub const fn new() -> Self {
        Self {
            cells: Vec::new(),
            cols: 0,
            rows: 0,
            x: 0,
            y: 0,
            fg: Color::WHITE,
            bg: Color::DARK,
            framebuffer: false,
        }
    }

    pub fn attach(&mut self, cols: usize, rows: usize, framebuffer: bool) {
        self.cols = cols;
        self.rows = rows;
        self.framebuffer = framebuffer;
        self.x = 0;
        self.y = 0;
        self.cells.clear();
        if self.cells.try_reserve_exact(cols * rows).is_ok() {
            self.cells.resize(cols * rows, EMPTY);
        } else {
            self.cols = 0;
            self.rows = 0;
        }
    }

    pub fn set_color(&mut self, fg: Color) {
        self.fg = fg;
    }

    pub fn size(&self) -> (usize, usize) {
        (self.cols, self.rows)
    }

    pub fn has_framebuffer(&self) -> bool {
        self.framebuffer
    }

    fn cell_mut(&mut self, col: usize, row: usize) -> Option<&mut Cell> {
        if col >= self.cols || row >= self.rows {
            return None;
        }
        self.cells.get_mut(row * self.cols + col)
    }

    fn newline(&mut self) {
        self.x = 0;
        self.y += 1;
        if self.y >= self.rows && self.rows > 0 {
            self.scroll();
            self.y = self.rows - 1;
        }
    }

    fn scroll(&mut self) {
        if self.cols == 0 || self.rows < 2 {
            return;
        }
        let line = self.cols;
        self.cells.copy_within(line..line * self.rows, 0);
        let start = line * (self.rows - 1);
        self.cells[start..start + line].fill(EMPTY);
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.newline(),
            b'\r' => self.x = 0,
            0x08 => {
                if self.x > 0 {
                    self.x -= 1;
                    let (col, row) = (self.x, self.y);
                    if let Some(cell) = self.cell_mut(col, row) {
                        cell.ch = b' ';
                    }
                }
            }
            _ => {
                let ch = if (0x20..0x7F).contains(&byte) { byte } else { b'?' };
                if self.x >= self.cols {
                    self.newline();
                }
                let (col, row, fg, bg) = (self.x, self.y, self.fg, self.bg);
                if let Some(cell) = self.cell_mut(col, row) {
                    cell.ch = ch;
                    cell.fg = fg;
                    cell.bg = bg;
                }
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
        self.cells.fill(EMPTY);
        self.x = 0;
        self.y = 0;
    }

    /// Menggambar isi konsol ke backbuffer pada posisi tertentu.
    pub fn render(&self, surface: &mut Surface, x0: i32, y0: i32, scale: i32) {
        let cell_w = CELL_W * scale;
        let cell_h = CELL_H * scale;
        for row in 0..self.rows {
            for col in 0..self.cols {
                let Some(cell) = self.cells.get(row * self.cols + col) else {
                    continue;
                };
                let x = x0 + col as i32 * cell_w;
                let y = y0 + row as i32 * cell_h;
                surface.fill_rect(x, y, cell_w, cell_h, cell.bg);
                if cell.ch != b' ' {
                    surface.draw_char(x, y, cell.ch as char, cell.fg, scale);
                }
            }
        }

        let cursor_x = x0 + self.x as i32 * cell_w;
        let cursor_y = y0 + self.y as i32 * cell_h + cell_h - 2;
        surface.fill_rect(cursor_x, cursor_y, cell_w, 2, Color::GREY);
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
    let framebuffer = crate::limine::framebuffer().is_some();
    CONSOLE.lock().attach(TERM_COLS, TERM_ROWS, framebuffer);
}

pub fn size() -> (usize, usize) {
    CONSOLE.lock().size()
}

pub fn has_framebuffer() -> bool {
    CONSOLE.lock().has_framebuffer()
}

pub fn set_color(color: Color) {
    CONSOLE.lock().set_color(color);
}

pub fn clear() {
    CONSOLE.lock().clear();
}

pub fn render(surface: &mut Surface, x0: i32, y0: i32, scale: i32) {
    CONSOLE.lock().render(surface, x0, y0, scale);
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
