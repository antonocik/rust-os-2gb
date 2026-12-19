//! Disk ATA PIO (primary master, LBA28) untuk menyimpan data mentah per sektor.
//!
//! IRQ14 tidak dipakai karena belum ada IOAPIC, jadi seluruh transfer
//! di-polling lewat port status.

use x86_64::instructions::port::Port;

const DATA: u16 = 0x1F0;
const SECTOR_COUNT: u16 = 0x1F2;
const LBA_LO: u16 = 0x1F3;
const LBA_MID: u16 = 0x1F4;
const LBA_HI: u16 = 0x1F5;
const DRIVE: u16 = 0x1F6;
const STATUS: u16 = 0x1F7;
const COMMAND: u16 = 0x1F7;

const ERR: u8 = 1 << 0;
const DRQ: u8 = 1 << 3;
const DF: u8 = 1 << 5;
const BSY: u8 = 1 << 7;

const CMD_READ: u8 = 0x20;
const CMD_WRITE: u8 = 0x30;
const CMD_FLUSH: u8 = 0xE7;
const CMD_IDENTIFY: u8 = 0xEC;

pub const SECTOR_SIZE: usize = 512;

#[derive(Clone, Copy)]
pub struct Disk {
    sectors: u32,
}

impl Disk {
    /// Deteksi disk primary master. `None` kalau tidak ada perangkat ATA.
    pub fn detect() -> Option<Self> {
        unsafe {
            drive_select(0xA0);
            Port::<u8>::new(SECTOR_COUNT).write(0);
            Port::<u8>::new(LBA_LO).write(0);
            Port::<u8>::new(LBA_MID).write(0);
            Port::<u8>::new(LBA_HI).write(0);
            Port::<u8>::new(COMMAND).write(CMD_IDENTIFY);
        }

        if status() == 0 {
            return None;
        }
        wait(false).ok()?;

        // LBA mid/hi tidak nol berarti perangkat bukan ATA (mis. ATAPI).
        unsafe {
            if Port::<u8>::new(LBA_MID).read() != 0 || Port::<u8>::new(LBA_HI).read() != 0 {
                return None;
            }
        }
        wait(true).ok()?;

        let mut identify = [0u16; 256];
        read_words(&mut identify);
        let sectors = u32::from(identify[60]) | (u32::from(identify[61]) << 16);
        if sectors == 0 {
            return None;
        }
        Some(Self { sectors })
    }

    pub fn sectors(&self) -> u32 {
        self.sectors
    }

    pub fn read_sector(&self, lba: u32, out: &mut [u8; SECTOR_SIZE]) -> Result<(), ()> {
        if lba >= self.sectors {
            return Err(());
        }
        unsafe {
            setup(lba, CMD_READ);
        }
        wait(true)?;
        let mut words = [0u16; 256];
        read_words(&mut words);
        for (index, word) in words.iter().enumerate() {
            out[index * 2..index * 2 + 2].copy_from_slice(&word.to_le_bytes());
        }
        Ok(())
    }

    pub fn write_sector(&self, lba: u32, data: &[u8; SECTOR_SIZE]) -> Result<(), ()> {
        if lba >= self.sectors {
            return Err(());
        }
        unsafe {
            setup(lba, CMD_WRITE);
        }
        wait(true)?;
        let mut port = Port::<u16>::new(DATA);
        for chunk in data.chunks_exact(2) {
            unsafe { port.write(u16::from_le_bytes([chunk[0], chunk[1]])) };
        }
        wait(false)?;
        unsafe { Port::<u8>::new(COMMAND).write(CMD_FLUSH) };
        wait(false)
    }
}

unsafe fn drive_select(value: u8) {
    Port::<u8>::new(DRIVE).write(value);
    // Beri waktu 400 ns dengan membaca status empat kali.
    for _ in 0..4 {
        Port::<u8>::new(STATUS).read();
    }
}

unsafe fn setup(lba: u32, command: u8) {
    drive_select(0xA0 | (((lba >> 24) & 0x0F) as u8));
    Port::<u8>::new(SECTOR_COUNT).write(1);
    Port::<u8>::new(LBA_LO).write((lba & 0xFF) as u8);
    Port::<u8>::new(LBA_MID).write(((lba >> 8) & 0xFF) as u8);
    Port::<u8>::new(LBA_HI).write(((lba >> 16) & 0xFF) as u8);
    Port::<u8>::new(COMMAND).write(command);
}

fn status() -> u8 {
    unsafe { Port::<u8>::new(STATUS).read() }
}

/// Tunggu sampai BSY turun. `want_drq` juga menunggu data siap diambil/ditulis.
fn wait(want_drq: bool) -> Result<(), ()> {
    for _ in 0..500_000 {
        let status = status();
        if status & BSY != 0 {
            continue;
        }
        if status & (ERR | DF) != 0 {
            return Err(());
        }
        if !want_drq || status & DRQ != 0 {
            return Ok(());
        }
    }
    Err(())
}

fn read_words(words: &mut [u16; 256]) {
    let mut port = Port::<u16>::new(DATA);
    for word in words.iter_mut() {
        *word = unsafe { port.read() };
    }
}
