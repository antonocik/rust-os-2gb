//! Driver mouse PS/2 (port AUX) dengan polling, tanpa IRQ12.
//!
//! Alasannya sama dengan keyboard: IRQ12 butuh IOAPIC, dan MMIO IOAPIC tidak
//! dipetakan HHDM. Polling cukup untuk desktop.

use spin::Mutex;
use x86_64::instructions::port::Port;

pub struct Mouse {
    x: i32,
    y: i32,
    buttons: u8,
    packet: [u8; 3],
    index: usize,
    max_x: i32,
    max_y: i32,
}

impl Mouse {
    const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            buttons: 0,
            packet: [0; 3],
            index: 0,
            max_x: 1,
            max_y: 1,
        }
    }

    fn apply(&mut self, packet: [u8; 3]) {
        let flags = packet[0];
        if flags & 0xC0 != 0 {
            return; // overflow, buang paket
        }
        let mut dx = packet[1] as i32;
        if flags & 0x10 != 0 {
            dx -= 256;
        }
        let mut dy = packet[2] as i32;
        if flags & 0x20 != 0 {
            dy -= 256;
        }
        self.x = (self.x + dx).clamp(0, (self.max_x - 1).max(0));
        self.y = (self.y - dy).clamp(0, (self.max_y - 1).max(0));
        self.buttons = flags & 0x07;
    }
}

static MOUSE: Mutex<Mouse> = Mutex::new(Mouse::new());

fn status_port() -> Port<u8> {
    Port::new(0x64)
}

fn data_port() -> Port<u8> {
    Port::new(0x60)
}

fn wait_write() {
    let mut status = status_port();
    for _ in 0..100_000 {
        if unsafe { status.read() } & 0x02 == 0 {
            return;
        }
    }
}

fn wait_read() {
    let mut status = status_port();
    for _ in 0..100_000 {
        if unsafe { status.read() } & 0x01 != 0 {
            return;
        }
    }
}

fn command(value: u8) {
    wait_write();
    unsafe { status_port().write(value) };
}

fn write_data(value: u8) {
    wait_write();
    unsafe { data_port().write(value) };
}

fn read_data() -> u8 {
    wait_read();
    unsafe { data_port().read() }
}

pub fn init(screen_width: usize, screen_height: usize) {
    command(0xA8); // aktifkan port AUX

    command(0x20); // baca configuration byte
    let configuration = read_data() | 0x02;
    command(0x60); // tulis kembali, bit1 = IRQ12 (tidak dipakai, aman)
    write_data(configuration);

    command(0xD4); // kirim perintah ke mouse
    write_data(0xF6); // set default
    let _ = read_data();

    command(0xD4);
    write_data(0xF4); // aktifkan pelaporan data
    let _ = read_data();

    let mut mouse = MOUSE.lock();
    mouse.max_x = screen_width as i32;
    mouse.max_y = screen_height as i32;
    mouse.x = (screen_width / 2) as i32;
    mouse.y = (screen_height / 2) as i32;
    mouse.index = 0;
}

/// Mengambil semua byte dari controller PS/2: keyboard diteruskan ke driver
/// keyboard, byte mouse dirakit jadi paket 3 byte.
pub fn poll() {
    let mut status = status_port();
    let mut data = data_port();
    for _ in 0..32 {
        let state = unsafe { status.read() };
        if state & 0x01 == 0 {
            break;
        }
        let byte = unsafe { data.read() };
        if state & 0x20 == 0 {
            crate::keyboard::handle_scancode(byte);
            continue;
        }
        let mut mouse = MOUSE.lock();
        match mouse.index {
            0 => {
                if byte & 0x08 == 0 {
                    continue; // bukan byte pertama paket
                }
                mouse.packet[0] = byte;
                mouse.index = 1;
            }
            1 => {
                mouse.packet[1] = byte;
                mouse.index = 2;
            }
            _ => {
                mouse.packet[2] = byte;
                mouse.index = 0;
                let packet = mouse.packet;
                mouse.apply(packet);
            }
        }
    }
}

pub fn state() -> (i32, i32, u8) {
    let mouse = MOUSE.lock();
    (mouse.x, mouse.y, mouse.buttons)
}
