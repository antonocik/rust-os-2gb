//! Desktop grafis bergaya Zorin OS: wallpaper gradien, panel bawah dengan
//! peluncur aplikasi, jendela yang bisa digeser, dan kursor mouse.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::console::{self, CELL_H, CELL_W, TERM_COLS, TERM_ROWS};
use crate::framebuffer::{Color, Display};
use crate::surface::Surface;
use crate::{
    allocator, apic, fs, interrupts, keyboard, limine, memory, mouse, rtc, serial, settings, shell,
    timer,
};

const PANEL_H: i32 = 48;
const TITLE_H: i32 = 30;
const CLOSE_W: i32 = 18;

#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum App {
    Terminal,
    System,
    Files,
    Settings,
    About,
}

impl App {
    const ALL: [App; 5] = [
        App::Terminal,
        App::System,
        App::Files,
        App::Settings,
        App::About,
    ];

    fn title(self) -> &'static str {
        match self {
            App::Terminal => "Terminal",
            App::System => "Informasi Sistem",
            App::Files => "Berkas (RAM)",
            App::Settings => "Pengaturan Tampilan",
            App::About => "Tentang Rust OS",
        }
    }

    fn size(self) -> (i32, i32) {
        match self {
            App::Terminal => (TERM_COLS as i32 * CELL_W + 16, TITLE_H + TERM_ROWS as i32 * CELL_H + 14),
            App::System => (470, 330),
            App::Files => (470, 340),
            App::Settings => (470, 340),
            App::About => (470, 300),
        }
    }
}

#[derive(Clone, Copy)]
struct Window {
    app: App,
    rect: Rect,
}

#[derive(Clone, Copy)]
struct Theme {
    wallpaper_top: Color,
    wallpaper_bottom: Color,
    window: Color,
    title: Color,
    text: Color,
    muted: Color,
    panel: Color,
    border: Color,
    terminal_bg: Color,
}

const DARK: Theme = Theme {
    wallpaper_top: Color::rgb(0x1C, 0x2B, 0x4A),
    wallpaper_bottom: Color::rgb(0x08, 0x0B, 0x12),
    window: Color::rgb(0x14, 0x17, 0x1F),
    title: Color::rgb(0x1E, 0x24, 0x30),
    text: Color::rgb(0xE6, 0xE9, 0xF0),
    muted: Color::rgb(0x98, 0xA2, 0xB3),
    panel: Color::rgb(0x10, 0x13, 0x1A),
    border: Color::rgb(0x2A, 0x31, 0x40),
    terminal_bg: Color::DARK,
};

const LIGHT: Theme = Theme {
    wallpaper_top: Color::rgb(0x9F, 0xBE, 0xE8),
    wallpaper_bottom: Color::rgb(0xE8, 0xEE, 0xF7),
    window: Color::rgb(0xFA, 0xFB, 0xFD),
    title: Color::rgb(0xEA, 0xEF, 0xF7),
    text: Color::rgb(0x16, 0x1B, 0x24),
    muted: Color::rgb(0x5A, 0x64, 0x72),
    panel: Color::rgb(0xF3, 0xF6, 0xFB),
    border: Color::rgb(0xC3, 0xCD, 0xDD),
    terminal_bg: Color::rgb(0x0E, 0x11, 0x18),
};

pub(crate) const ACCENTS: [(Color, &str); 5] = [
    (Color::rgb(0x2E, 0x9B, 0xF0), "Biru"),
    (Color::rgb(0x1A, 0xBC, 0x9C), "Teal"),
    (Color::rgb(0x5B, 0xC2, 0x6B), "Hijau"),
    (Color::rgb(0xF2, 0x9B, 0x38), "Oranye"),
    (Color::rgb(0x9B, 0x72, 0xF0), "Ungu"),
];

/// (atas gelap, bawah gelap, atas terang, bawah terang, nama)
pub(crate) const WALLPAPERS: [(Color, Color, Color, Color, &str); 3] = [
    (
        Color::rgb(0x1C, 0x2B, 0x4A),
        Color::rgb(0x08, 0x0B, 0x12),
        Color::rgb(0xC6, 0xD8, 0xF2),
        Color::rgb(0xED, 0xF3, 0xFB),
        "Malam",
    ),
    (
        Color::rgb(0x3B, 0x1E, 0x3A),
        Color::rgb(0x12, 0x08, 0x12),
        Color::rgb(0xE8, 0xD3, 0xEC),
        Color::rgb(0xF9, 0xF2, 0xFA),
        "Senja",
    ),
    (
        Color::rgb(0x0E, 0x3B, 0x42),
        Color::rgb(0x05, 0x12, 0x16),
        Color::rgb(0xC4, 0xE4, 0xE0),
        Color::rgb(0xEF, 0xF9, 0xF7),
        "Samudra",
    ),
];

pub(crate) const ACCENT_COUNT: usize = ACCENTS.len();
pub(crate) const WALLPAPER_COUNT: usize = WALLPAPERS.len();

pub(crate) fn accent_name(index: usize) -> &'static str {
    ACCENTS[index.min(ACCENT_COUNT - 1)].1
}

pub(crate) fn wallpaper_name(index: usize) -> &'static str {
    WALLPAPERS[index.min(WALLPAPER_COUNT - 1)].4
}

#[derive(Clone, Copy)]
enum SettingsAction {
    Theme(bool),
    Accent(usize),
    Wallpaper(usize),
}

pub struct Desktop {
    width: i32,
    height: i32,
    windows: Vec<Window>,
    launcher: bool,
    drag: Option<(App, i32, i32)>,
    cpu_brand: String,
    cores: u32,
}

impl Desktop {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            windows: Vec::new(),
            launcher: false,
            drag: None,
            cpu_brand: cpu_brand(),
            cores: logical_cores(),
        }
    }

    fn dark(&self) -> bool {
        settings::get().dark
    }

    fn accent(&self) -> Color {
        ACCENTS[settings::get().accent].0
    }

    fn wallpaper(&self) -> usize {
        settings::get().wallpaper
    }

    fn theme(&self) -> Theme {
        let mut theme = if self.dark() { DARK } else { LIGHT };
        let (dark_top, dark_bottom, light_top, light_bottom, _) =
            WALLPAPERS[self.wallpaper().min(WALLPAPERS.len() - 1)];
        let (top, bottom) = if self.dark() {
            (dark_top, dark_bottom)
        } else {
            (light_top, light_bottom)
        };
        theme.wallpaper_top = top;
        theme.wallpaper_bottom = bottom;
        theme
    }

    fn index_of(&self, app: App) -> Option<usize> {
        self.windows.iter().position(|w| w.app == app)
    }

    fn focus(&mut self, app: App) {
        if let Some(index) = self.index_of(app) {
            let window = self.windows.remove(index);
            self.windows.push(window);
        }
    }

    fn open(&mut self, app: App) {
        if self.index_of(app).is_some() {
            self.focus(app);
            return;
        }
        let (w, h) = app.size();
        let offset = self.windows.len() as i32 * 32;
        let x = (60 + offset).min(self.width - w - 20).max(10);
        let y = (50 + offset).min(self.height - PANEL_H - h - 10).max(10);
        self.windows.push(Window {
            app,
            rect: Rect::new(x, y, w, h),
        });
    }

    fn close(&mut self, app: App) {
        if let Some(index) = self.index_of(app) {
            self.windows.remove(index);
        }
        self.drag = None;
    }

    // ---------- tata letak ----------

    fn panel_buttons(&self) -> Vec<(Rect, Option<App>)> {
        let mut items = Vec::new();
        let y = self.height - PANEL_H + 9;
        let h = PANEL_H - 18;
        let mut x = 10;
        items.push((Rect::new(x, y, 92, h), None));
        x += 92 + 6;
        for app in App::ALL {
            items.push((Rect::new(x, y, 108, h), Some(app)));
            x += 108 + 4;
        }
        items
    }

    fn launcher_tiles(&self) -> Vec<(Rect, App)> {
        let tile_w = 132;
        let tile_h = 118;
        let gap = 20;
        let count = App::ALL.len() as i32;
        let total = count * tile_w + (count - 1) * gap;
        let start_x = (self.width - total) / 2;
        let start_y = (self.height - PANEL_H - tile_h) / 2 - 20;
        App::ALL
            .iter()
            .enumerate()
            .map(|(index, app)| {
                let x = start_x + index as i32 * (tile_w + gap);
                (Rect::new(x, start_y, tile_w, tile_h), *app)
            })
            .collect()
    }

    fn settings_actions(&self, rect: Rect) -> Vec<(Rect, SettingsAction)> {
        let mut items = Vec::new();
        let x = rect.x + 18;
        let mut y = rect.y + TITLE_H + 20;
        items.push((Rect::new(x, y, 96, 28), SettingsAction::Theme(true)));
        items.push((Rect::new(x + 104, y, 96, 28), SettingsAction::Theme(false)));
        y += 62;
        for index in 0..ACCENTS.len() {
            items.push((Rect::new(x + index as i32 * 40, y, 30, 30), SettingsAction::Accent(index)));
        }
        y += 62;
        for index in 0..WALLPAPERS.len() {
            items.push((
                Rect::new(x + index as i32 * 100, y, 88, 28),
                SettingsAction::Wallpaper(index),
            ));
        }
        items
    }

    // ---------- input ----------

    pub fn on_key(&mut self, byte: u8) -> bool {
        if self.launcher {
            if byte == 0x1B {
                self.launcher = false;
                return true;
            }
            return false;
        }

        // Esc membuka app grid; Esc lagi menutupnya.
        if byte == 0x1B {
            self.launcher = true;
            return true;
        }

        // Pintasan F1..F5: buka aplikasi sesuai urutan App::ALL.
        if (0xF1..=0xF5).contains(&byte) {
            if let Some(app) = App::ALL.get((byte - 0xF1) as usize) {
                self.launcher = false;
                self.open(*app);
            }
            return true;
        }

        let terminal_focused = self
            .windows
            .last()
            .map(|window| window.app == App::Terminal)
            .unwrap_or(false);

        if !terminal_focused && byte == b'`' {
            self.open(App::Terminal);
            return true;
        }

        if terminal_focused {
            shell::feed(byte);
            return true;
        }

        // Mengetik tanpa jendela terminal aktif: buka terminal supaya ketikan
        // tidak hilang.
        self.open(App::Terminal);
        shell::feed(byte);
        true
    }

    pub fn on_mouse(&mut self, x: i32, y: i32, buttons: u8, previous: u8) -> bool {
        let pressed = buttons & 1 == 1;
        let was_pressed = previous & 1 == 1;
        let mut dirty = false;

        if pressed && !was_pressed {
            dirty = true;
            if self.launcher {
                let hit = self
                    .launcher_tiles()
                    .into_iter()
                    .find(|(rect, _)| rect.contains(x, y));
                self.launcher = false;
                if let Some((_, app)) = hit {
                    self.open(app);
                }
                return dirty;
            }

            if y >= self.height - PANEL_H {
                let hit = self
                    .panel_buttons()
                    .into_iter()
                    .find(|(rect, _)| rect.contains(x, y));
                if let Some((_, action)) = hit {
                    match action {
                        Some(app) => self.open(app),
                        None => self.launcher = true,
                    }
                }
                return dirty;
            }

            for index in (0..self.windows.len()).rev() {
                let window = self.windows[index];
                if !window.rect.contains(x, y) {
                    continue;
                }
                self.focus(window.app);
                let close = Rect::new(
                    window.rect.x + window.rect.w - CLOSE_W - 8,
                    window.rect.y + (TITLE_H - CLOSE_W) / 2,
                    CLOSE_W,
                    CLOSE_W,
                );
                if close.contains(x, y) {
                    self.close(window.app);
                    return dirty;
                }
                if window.app == App::Settings {
                    let action = self
                        .settings_actions(window.rect)
                        .into_iter()
                        .find(|(rect, _)| rect.contains(x, y))
                        .map(|(_, action)| action);
                    if let Some(action) = action {
                        match action {
                            SettingsAction::Theme(dark) => {
                                settings::update(|stored| stored.dark = dark);
                            }
                            SettingsAction::Accent(index) => {
                                settings::update(|stored| stored.accent = index);
                            }
                            SettingsAction::Wallpaper(index) => {
                                settings::update(|stored| stored.wallpaper = index);
                            }
                        }
                        return dirty;
                    }
                }
                if y < window.rect.y + TITLE_H {
                    self.drag = Some((window.app, x - window.rect.x, y - window.rect.y));
                }
                return dirty;
            }
        }

        if pressed && was_pressed {
            if let Some((app, offset_x, offset_y)) = self.drag {
                if let Some(index) = self.index_of(app) {
                    let window = &mut self.windows[index];
                    window.rect.x = (x - offset_x).clamp(0, self.width - 120);
                    window.rect.y = (y - offset_y).clamp(0, self.height - PANEL_H - 40);
                }
                dirty = true;
            }
        }

        if !pressed && was_pressed {
            self.drag = None;
        }

        dirty
    }

    // ---------- komposisi ----------

    pub fn compose(&self, surface: &mut Surface) {
        let theme = self.theme();
        surface.vgradient(theme.wallpaper_top, theme.wallpaper_bottom);
        self.draw_wallpaper_detail(surface, &theme);

        for window in &self.windows {
            self.draw_window(surface, window, &theme);
        }

        self.draw_panel(surface, &theme);

        if self.launcher {
            self.draw_launcher(surface, &theme);
        }
    }

    fn draw_wallpaper_detail(&self, surface: &mut Surface, theme: &Theme) {
        let radius = (self.height / 3).max(80);
        surface.blend_circle(self.width / 2, self.height / 2 - 60, radius, self.accent(), 22);
        surface.blend_circle(self.width - radius / 2, 0, radius / 2, self.accent(), 26);
        surface.blend_circle(0, self.height - PANEL_H, radius / 2, self.accent(), 18);

        let center_x = self.width - 250;
        let center_y = self.height / 2 - 30;
        surface.fill_circle(center_x, center_y, 44, self.accent());
        surface.fill_circle(center_x, center_y, 34, theme.wallpaper_top);
        surface.draw_text(center_x - 10, center_y - 14, "R", self.accent(), 4);

        let title = "Rust OS";
        let width = Surface::text_width(title, 3);
        surface.draw_text(center_x - width / 2, center_y + 62, title, theme.text, 3);
        let subtitle = "Desktop bergaya Zorin OS";
        let width = Surface::text_width(subtitle, 1);
        surface.draw_text(
            center_x - width / 2,
            center_y + 94,
            subtitle,
            theme.muted,
            1,
        );
    }

    fn draw_panel(&self, surface: &mut Surface, theme: &Theme) {
        let y = self.height - PANEL_H;
        surface.blend_rect(0, y, self.width, PANEL_H, theme.panel, 240);
        surface.hline(0, y, self.width, theme.border);

        for (rect, action) in self.panel_buttons() {
            let active = match action {
                None => self.launcher,
                Some(app) => self.index_of(app).is_some(),
            };
            if active {
                surface.fill_rect(rect.x, rect.y, rect.w, rect.h, theme.border);
            }
            match action {
                None => {
                    for row in 0..3 {
                        for col in 0..3 {
                            surface.fill_rect(
                                rect.x + 10 + col * 6,
                                rect.y + 7 + row * 6,
                                4,
                                4,
                                theme.text,
                            );
                        }
                    }
                    surface.draw_text(rect.x + 32, rect.y + 6, "Apps", theme.text, 1);
                }
                Some(app) => {
                    draw_icon(surface, rect.x + 20, rect.y + rect.h / 2, 22, app, self.accent());
                    surface.draw_text(rect.x + 38, rect.y + 6, app.title_short(), theme.text, 1);
                }
            }
        }

        let (clock, date, uptime) = self.clock_text();
        let clock_width = Surface::text_width(&clock, 2);
        surface.draw_text(
            self.width - clock_width - 16,
            self.height - PANEL_H + 8,
            &clock,
            theme.text,
            2,
        );
        let info = format!("{date}  ·  {uptime}");
        let info_width = Surface::text_width(&info, 1);
        surface.draw_text(
            self.width - info_width - 16,
            self.height - PANEL_H + 28,
            &info,
            theme.muted,
            1,
        );
    }

    fn clock_text(&self) -> (String, String, String) {
        let uptime = timer::uptime_ms().unwrap_or(0) / 1000;
        let uptime = format!("up {}m {:02}s", uptime / 60, uptime % 60);
        match rtc::read() {
            Some(now) => (
                format!("{:02}:{:02}", now.hour, now.minute),
                format!("{:02}/{:02}/{}", now.day, now.month, now.year),
                uptime,
            ),
            None => {
                let seconds = timer::uptime_ms().unwrap_or(0) / 1000;
                (
                    format!("{:02}:{:02}", (seconds / 3600) % 24, (seconds / 60) % 60),
                    String::from("tanpa RTC"),
                    uptime,
                )
            }
        }
    }

    fn draw_window(&self, surface: &mut Surface, window: &Window, theme: &Theme) {
        let rect = window.rect;
        let focused = self
            .windows
            .last()
            .map(|last| last.app == window.app)
            .unwrap_or(false);

        surface.blend_rect(rect.x + 5, rect.y + 7, rect.w, rect.h, Color::rgb(0, 0, 0), 70);
        surface.fill_rect(rect.x, rect.y, rect.w, rect.h, theme.window);
        surface.border(rect.x, rect.y, rect.w, rect.h, theme.border);

        let title_color = if focused { self.accent() } else { theme.title };
        surface.fill_rect(rect.x + 1, rect.y + 1, rect.w - 2, TITLE_H, title_color);
        surface.hline(rect.x + 1, rect.y + TITLE_H, rect.w - 2, theme.border);

        let title_color = if focused { Color::WHITE } else { theme.text };
        surface.draw_text(rect.x + 12, rect.y + 11, window.app.title(), title_color, 1);

        let close = Rect::new(
            rect.x + rect.w - CLOSE_W - 8,
            rect.y + (TITLE_H - CLOSE_W) / 2,
            CLOSE_W,
            CLOSE_W,
        );
        surface.fill_rect(close.x, close.y, close.w, close.h, Color::rgb(0xE0, 0x5A, 0x5A));
        surface.draw_text(close.x + 5, close.y + 5, "x", Color::WHITE, 1);

        let content = Rect::new(
            rect.x + 8,
            rect.y + TITLE_H + 8,
            rect.w - 16,
            rect.h - TITLE_H - 16,
        );

        match window.app {
            App::Terminal => {
                surface.fill_rect(content.x, content.y, content.w, content.h, theme.terminal_bg);
                console::render(surface, content.x + 4, content.y + 2, 1);
            }
            App::System => self.draw_system(surface, content, theme),
            App::Files => self.draw_files(surface, content, theme),
            App::Settings => self.draw_settings(surface, rect, theme),
            App::About => self.draw_about(surface, content, theme),
        }
    }

    fn draw_system(&self, surface: &mut Surface, content: Rect, theme: &Theme) {
        let summary = memory::summary();
        let (used, free) = allocator::stats();
        let (usable, unit) = memory::human(summary.usable_bytes);
        let uptime = timer::uptime_ms().unwrap_or(0) / 1000;

        let mut lines: Vec<(String, Color)> = Vec::new();
        lines.push((format!("CPU        : {}", truncate(&self.cpu_brand, 34)), theme.text));
        lines.push((format!("Core logik : {}", self.cores), theme.text));
        lines.push((format!("RAM usable : {usable:.2} {unit} ({} entri map)", summary.entries), theme.text));
        lines.push((format!("Heap       : {} KiB terpakai, {} KiB bebas", used / 1024, free / 1024), theme.text));
        lines.push((format!("Uptime     : {}m {:02}s", uptime / 60, uptime % 60), theme.text));
        lines.push((
            format!(
                "Timer      : {}",
                if interrupts::timer_active() {
                    format!("LAPIC ~{} Hz", interrupts::timer_hz())
                } else {
                    String::from("tidak aktif (TSC saja)")
                }
            ),
            theme.text,
        ));
        lines.push((format!("Boot       : Limine rev {}", limine::base_revision().loaded()), theme.text));
        lines.push((format!("Layar      : {}x{}", self.width, self.height), theme.text));
        lines.push((
            format!("APIC       : {}", if apic::is_active() { "x2APIC" } else { "tidak ada" }),
            theme.text,
        ));
        lines.push((String::from("Tekan ` untuk fokus Terminal."), theme.muted));

        let mut y = content.y + 4;
        for (text, color) in lines {
            surface.draw_text(content.x + 4, y, &text, color, 1);
            y += 22;
        }
    }

    fn draw_files(&self, surface: &mut Surface, content: Rect, theme: &Theme) {
        surface.draw_text(
            content.x + 4,
            content.y + 2,
            "Ramfs: isi hilang saat reboot",
            theme.muted,
            1,
        );

        let entries = fs::list("/").unwrap_or_default();
        let mut y = content.y + 28;
        let max_rows = ((content.h - 56) / 20).max(1) as usize;

        if entries.is_empty() {
            surface.draw_text(content.x + 4, y, "(kosong)", theme.muted, 1);
        }
        for entry in entries.iter().take(max_rows) {
            let name = fs::basename(&entry.path);
            let (line, color) = if entry.dir {
                (format!("[dir]  {name}/"), self.accent())
            } else {
                (format!("[file] {name}   {} B", entry.size), theme.text)
            };
            surface.draw_text(content.x + 4, y, &line, color, 1);
            y += 20;
        }

        let (count, bytes) = fs::usage();
        let footer = format!(
            "{count} entri, {bytes} B dari {} KiB",
            fs::MAX_BYTES / 1024
        );
        surface.draw_text(
            content.x + 4,
            content.y + content.h - 18,
            &footer,
            theme.muted,
            1,
        );
    }

    fn draw_settings(&self, surface: &mut Surface, rect: Rect, theme: &Theme) {
        let x = rect.x + 18;
        let mut y = rect.y + TITLE_H + 20;

        surface.draw_text(x, y - 16, "Tema", theme.text, 1);
        for (index, (area, action)) in self.settings_actions(rect).into_iter().enumerate() {
            let _ = index;
            match action {
                SettingsAction::Theme(dark) => {
                    let active = self.dark() == dark;
                    surface.fill_rect(
                        area.x,
                        area.y,
                        area.w,
                        area.h,
                        if active { self.accent() } else { theme.title },
                    );
                    surface.border(area.x, area.y, area.w, area.h, theme.border);
                    let label = if dark { "Gelap" } else { "Terang" };
                    let color = if active { Color::WHITE } else { theme.text };
                    surface.draw_text(area.x + 30, area.y + 10, label, color, 1);
                }
                SettingsAction::Accent(index) => {
                    let (color, name) = ACCENTS[index];
                    surface.fill_rect(area.x, area.y, area.w, area.h, color);
                    if self.accent().r == color.r && self.accent().g == color.g && self.accent().b == color.b
                    {
                        surface.border(area.x - 2, area.y - 2, area.w + 4, area.h + 4, theme.text);
                    }
                    let _ = name;
                }
                SettingsAction::Wallpaper(index) => {
                    let name = WALLPAPERS[index].4;
                    let active = self.wallpaper() == index;
                    surface.fill_rect(
                        area.x,
                        area.y,
                        area.w,
                        area.h,
                        if active { self.accent() } else { theme.title },
                    );
                    surface.border(area.x, area.y, area.w, area.h, theme.border);
                    let color = if active { Color::WHITE } else { theme.text };
                    surface.draw_text(area.x + 22, area.y + 10, name, color, 1);
                }
            }
        }

        y += 62;
        surface.draw_text(x, y - 16, "Warna aksen", theme.text, 1);
        y += 62;
        surface.draw_text(x, y - 16, "Latar", theme.text, 1);
        surface.draw_text(
            x,
            rect.y + rect.h - 26,
            "Klik untuk menerapkan langsung.",
            theme.muted,
            1,
        );
    }

    fn draw_about(&self, surface: &mut Surface, content: Rect, theme: &Theme) {
        surface.draw_text(content.x + 4, content.y + 6, concat!("Rust OS ", env!("CARGO_PKG_VERSION")), theme.text, 2);
        surface.draw_text(
            content.x + 4,
            content.y + 36,
            "Kernel x86-64 no_std, boot lewat Limine.",
            theme.muted,
            1,
        );

        let lines = [
            "Desktop   : panel bawah, app grid, jendela",
            "Input     : keyboard PS/2, mouse PS/2, serial",
            "Memori    : heap 16 MiB dari memory map",
            "ISO       : 828 KB (BIOS), 4,3 MB (BIOS+UEFI)",
            "Target    : mesin RAM 2 GB",
        ];
        let mut y = content.y + 66;
        for line in lines {
            surface.draw_text(content.x + 4, y, line, theme.text, 1);
            y += 22;
        }
        surface.draw_text(
            content.x + 4,
            content.y + 196,
            "Bukan Windows/Linux: aplikasi mereka tidak bisa jalan.",
            theme.muted,
            1,
        );
    }

    fn draw_launcher(&self, surface: &mut Surface, theme: &Theme) {
        surface.blend_rect(0, 0, self.width, self.height, Color::rgb(0, 0, 0), 170);

        for (rect, app) in self.launcher_tiles() {
            surface.blend_rect(rect.x, rect.y, rect.w, rect.h, theme.window, 235);
            surface.border(rect.x, rect.y, rect.w, rect.h, theme.border);
            draw_icon(
                surface,
                rect.x + rect.w / 2,
                rect.y + 42,
                44,
                app,
                self.accent(),
            );
            let title = app.title_short();
            let width = Surface::text_width(title, 1);
            surface.draw_text(
                rect.x + (rect.w - width) / 2,
                rect.y + rect.h - 26,
                title,
                theme.text,
                1,
            );
        }

        let hint = "Klik aplikasi atau tekan F1-F5, Esc untuk menutup";
        let width = Surface::text_width(hint, 1);
        surface.draw_text(
            (self.width - width) / 2,
            self.height - PANEL_H - 40,
            hint,
            Color::GREY,
            1,
        );
    }
}

impl App {
    fn title_short(self) -> &'static str {
        match self {
            App::Terminal => "Terminal",
            App::System => "Sistem",
            App::Files => "Berkas",
            App::Settings => "Tampilan",
            App::About => "Tentang",
        }
    }
}

fn draw_icon(surface: &mut Surface, cx: i32, cy: i32, size: i32, app: App, accent: Color) {
    let half = size / 2;
    match app {
        App::Terminal => {
            surface.fill_rect(cx - half, cy - half + 3, size, size - 6, Color::rgb(0x0E, 0x11, 0x18));
            surface.border(cx - half, cy - half + 3, size, size - 6, accent);
            surface.draw_text(cx - half + 5, cy - half + 9, ">_", accent, 1);
        }
        App::System => {
            let base = cy + half - 4;
            let heights = [10, 18, 14];
            for (index, height) in heights.iter().enumerate() {
                surface.fill_rect(
                    cx - half + 2 + index as i32 * 8,
                    base - height,
                    5,
                    *height,
                    accent,
                );
            }
            surface.hline(cx - half, base, size - 2, accent);
        }
        App::Files => {
            surface.fill_rect(cx - half, cy - half + 8, size, size - 14, accent);
            surface.fill_rect(cx - half, cy - half + 3, half + 4, 6, accent);
            surface.hline(cx - half + 3, cy - half + 15, size - 8, Color::rgb(0x0E, 0x11, 0x18));
        }
        App::Settings => {
            surface.stroke_circle(cx, cy, half - 3, accent);
            surface.fill_circle(cx, cy, 4, accent);
            for (dx, dy) in [(0, -(half - 1)), (0, half - 1), (-(half - 1), 0), (half - 1, 0)] {
                surface.fill_rect(cx + dx - 1, cy + dy - 1, 3, 3, accent);
            }
        }
        App::About => {
            surface.fill_circle(cx, cy, half - 2, accent);
            surface.draw_text(cx - 2, cy - 6, "i", Color::WHITE, 2);
        }
    }
}

fn truncate(text: &str, limit: usize) -> String {
    let mut result = String::new();
    for ch in text.chars().take(limit) {
        result.push(ch);
    }
    result
}

fn cpu_brand() -> String {
    let max_leaf = core::arch::x86_64::__cpuid(0x8000_0000).eax;
    if max_leaf < 0x8000_0004 {
        return String::from("x86-64");
    }
    let mut bytes = [0u8; 48];
    for (index, leaf) in [0x8000_0002u32, 0x8000_0003, 0x8000_0004]
        .into_iter()
        .enumerate()
    {
        let result = core::arch::x86_64::__cpuid(leaf);
        for (offset, register) in [result.eax, result.ebx, result.ecx, result.edx]
            .into_iter()
            .enumerate()
        {
            let start = index * 16 + offset * 4;
            bytes[start..start + 4].copy_from_slice(&register.to_le_bytes());
        }
    }
    let text = core::str::from_utf8(&bytes).unwrap_or("x86-64").trim();
    let cleaned: String = text.chars().filter(|c| !c.is_control()).collect();
    if cleaned.is_empty() {
        String::from("x86-64")
    } else {
        cleaned
    }
}

fn logical_cores() -> u32 {
    let max_leaf = core::arch::x86_64::__cpuid(0).eax;
    if max_leaf >= 0x0B {
        let count = core::arch::x86_64::__cpuid_count(0x0B, 0).ebx & 0xFFFF;
        if count > 0 {
            return count;
        }
    }
    let count = (core::arch::x86_64::__cpuid(1).ebx >> 16) & 0xFF;
    if count > 0 {
        count
    } else {
        1
    }
}

const CURSOR: [&str; 19] = [
    "X...........",
    "XX..........",
    "X#X.........",
    "X##X........",
    "X###X.......",
    "X####X......",
    "X#####X.....",
    "X######X....",
    "X#######X...",
    "X########X..",
    "X#####XXXXX.",
    "X##X##X.....",
    "X#X.X##X....",
    "XX..X##X....",
    "X....X##X...",
    ".....X##X...",
    "......X##X..",
    "......X##X..",
    ".......XX...",
];

fn draw_cursor(display: &mut Display, x: i32, y: i32) {
    for (row, line) in CURSOR.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            let color = match ch {
                b'X' => Color::rgb(0x10, 0x12, 0x18),
                b'#' => Color::WHITE,
                _ => continue,
            };
            let px = x + col as i32;
            let py = y + row as i32;
            if px < 0 || py < 0 {
                continue;
            }
            display.put_pixel(px as usize, py as usize, color);
        }
    }
}

pub fn run() -> ! {
    let Some(framebuffer) = limine::framebuffer() else {
        shell::run_text()
    };
    let Some(mut display) = Display::from_limine(framebuffer) else {
        shell::run_text()
    };
    let Some(mut surface) = Surface::new(display.width, display.height) else {
        println!(
            "Backbuffer {}x{} tidak muat di heap, kembali ke mode teks.",
            display.width, display.height
        );
        shell::run_text()
    };

    mouse::init(display.width, display.height);
    let mut desktop = Desktop::new(display.width as i32, display.height as i32);
    shell::start();
    desktop.open(App::Terminal);

    let mut last_position = (-1, -1);
    let mut last_buttons = 0u8;
    let mut dirty = true;

    loop {
        mouse::poll();

        while let Some(byte) = keyboard::pop() {
            desktop.on_key(byte);
            dirty = true;
        }
        while let Some(byte) = serial::try_read() {
            shell::feed(byte);
            dirty = true;
        }

        let (x, y, buttons) = mouse::state();
        if (x, y) != last_position || buttons != last_buttons {
            desktop.on_mouse(x, y, buttons, last_buttons);
            last_position = (x, y);
            last_buttons = buttons;
            dirty = true;
        }

        if dirty {
            desktop.compose(&mut surface);
            surface.blit_to(&mut display);
            draw_cursor(&mut display, x, y);
            dirty = false;
        }

        if interrupts::timer_active() {
            x86_64::instructions::hlt();
        } else {
            core::hint::spin_loop();
        }
    }
}
