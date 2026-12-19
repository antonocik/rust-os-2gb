//! Pengaturan tampilan yang bertahan setelah reboot.
//!
//! Disimpan sebagai satu sektor mentah di disk ATA primary master. Tanpa disk,
//! pengaturan tetap jalan di memori dan kembali ke bawaan saat reboot.

use spin::Mutex;

use crate::disk::{Disk, SECTOR_SIZE};
use crate::gui;

const MAGIC: &[u8; 8] = b"RUSTOS01";
const VERSION: u8 = 1;
const SECTOR: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub dark: bool,
    pub accent: usize,
    pub wallpaper: usize,
}

impl Settings {
    pub const DEFAULT: Self = Self { dark: true, accent: 0, wallpaper: 0 };

    fn sanitised(mut self) -> Self {
        if self.accent >= gui::ACCENT_COUNT {
            self.accent = Self::DEFAULT.accent;
        }
        if self.wallpaper >= gui::WALLPAPER_COUNT {
            self.wallpaper = Self::DEFAULT.wallpaper;
        }
        self
    }

    fn describe(&self) -> (&'static str, &'static str, &'static str) {
        (
            if self.dark { "gelap" } else { "terang" },
            gui::accent_name(self.accent),
            gui::wallpaper_name(self.wallpaper),
        )
    }
}

struct State {
    settings: Settings,
    disk: Option<Disk>,
}

static STATE: Mutex<State> = Mutex::new(State { settings: Settings::DEFAULT, disk: None });

/// Deteksi disk, muat pengaturan, dan laporkan hasilnya ke konsol.
pub fn init() {
    let disk = Disk::detect();
    let mut state = STATE.lock();
    state.disk = disk;

    let Some(disk) = disk else {
        println!("Penyimpanan   : tidak ada disk ATA (pengaturan tidak disimpan)");
        return;
    };
    println!("Penyimpanan   : ATA PIO, {} sektor (primary master)", disk.sectors());

    let mut sector = [0u8; SECTOR_SIZE];
    let loaded = match disk.read_sector(SECTOR, &mut sector) {
        Ok(()) => decode(&sector),
        Err(()) => None,
    };
    match loaded {
        Some(settings) => {
            state.settings = settings;
            let (theme, accent, wallpaper) = settings.describe();
            println!("Pengaturan    : dimuat (tema={theme} aksen={accent} wallpaper={wallpaper})");
        }
        None => println!("Pengaturan    : bawaan (disk kosong)"),
    }
}

pub fn get() -> Settings {
    STATE.lock().settings
}

/// Ubah pengaturan lalu simpan ke disk. Mengembalikan `false` kalau disk tidak
/// bisa ditulis (pengaturan tetap berlaku sampai reboot).
pub fn update(change: impl FnOnce(&mut Settings)) -> bool {
    let mut state = STATE.lock();
    let mut settings = state.settings;
    change(&mut settings);
    state.settings = settings.sanitised();

    let Some(disk) = state.disk else {
        return false;
    };
    let saved = disk.write_sector(SECTOR, &encode(&state.settings)).is_ok();
    let (theme, accent, wallpaper) = state.settings.describe();
    if saved {
        println!("Pengaturan    : disimpan (tema={theme} aksen={accent} wallpaper={wallpaper})");
    } else {
        println!("Pengaturan    : gagal ditulis ke disk");
    }
    saved
}

pub fn is_persistent() -> bool {
    STATE.lock().disk.is_some()
}

fn encode(settings: &Settings) -> [u8; SECTOR_SIZE] {
    let mut sector = [0u8; SECTOR_SIZE];
    sector[..8].copy_from_slice(MAGIC);
    sector[8] = VERSION;
    sector[9] = u8::from(settings.dark);
    sector[10] = settings.accent as u8;
    sector[11] = settings.wallpaper as u8;
    let checksum: u32 = sector[..12].iter().map(|byte| u32::from(*byte)).sum();
    sector[12..16].copy_from_slice(&checksum.to_le_bytes());
    sector
}

fn decode(sector: &[u8; SECTOR_SIZE]) -> Option<Settings> {
    if &sector[..8] != MAGIC || sector[8] != VERSION {
        return None;
    }
    let checksum: u32 = sector[..12].iter().map(|byte| u32::from(*byte)).sum();
    if u32::from_le_bytes([sector[12], sector[13], sector[14], sector[15]]) != checksum {
        return None;
    }
    Some(
        Settings {
            dark: sector[9] & 1 == 1,
            accent: usize::from(sector[10]),
            wallpaper: usize::from(sector[11]),
        }
        .sanitised(),
    )
}
