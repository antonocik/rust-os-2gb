//! Driver serial 16550 (COM1). Dipakai untuk log dan sebagai konsol alternatif,
//! sehingga OS bisa diuji headless lewat `-serial stdio`.

use core::fmt;
use spin::Mutex;
use x86_64::instructions::port::Port;

const COM1: u16 = 0x3F8;

pub struct Serial {
    data: Port<u8>,
    ier: Port<u8>,
    lcr: Port<u8>,
    mcr: Port<u8>,
    lsr: Port<u8>,
    fcr: Port<u8>,
}

impl Serial {
    pub const fn new() -> Self {
        Self {
            data: Port::new(COM1),
            ier: Port::new(COM1 + 1),
            fcr: Port::new(COM1 + 2),
            lcr: Port::new(COM1 + 3),
            mcr: Port::new(COM1 + 4),
            lsr: Port::new(COM1 + 5),
        }
    }

    pub fn init(&mut self) {
        unsafe {
            self.ier.write(0x00);
            self.lcr.write(0x80); // DLAB
            self.data.write(0x01); // divisor 1 -> 115200 baud
            self.ier.write(0x00);
            self.lcr.write(0x03); // 8 bit, no parity, 1 stop
            self.fcr.write(0xC7); // FIFO on, clear, 14 byte threshold
            self.mcr.write(0x0B); // DTR + RTS + OUT2
        }
    }

    /// Kirim satu byte tanpa memblokir kernel: kalau UART tidak pernah siap
    /// (tidak ada pembaca di ujung chardev), byte dibuang. Tanpa batas ini,
    /// desktop bisa membeku di tengah boot saat serial tidak didrain.
    pub fn send(&mut self, byte: u8) {
        unsafe {
            for _ in 0..100_000 {
                if self.lsr.read() & 0x20 != 0 {
                    self.data.write(byte);
                    return;
                }
                core::hint::spin_loop();
            }
        }
    }

    pub fn try_recv(&mut self) -> Option<u8> {
        unsafe {
            if self.lsr.read() & 0x01 != 0 {
                Some(self.data.read())
            } else {
                None
            }
        }
    }
}

pub static SERIAL: Mutex<Serial> = Mutex::new(Serial::new());

pub fn init() {
    SERIAL.lock().init();
}

pub fn try_read() -> Option<u8> {
    SERIAL.lock().try_recv()
}

// ---------------------------------------------------------------------------
// Jalur "unlocked": dipakai handler panic/fault. Tidak menyentuh Mutex sama
// sekali, karena lock bisa saja sedang dipegang kode yang terinterupsi.
// ---------------------------------------------------------------------------

fn put_raw(byte: u8) {
    let mut data = Port::<u8>::new(COM1);
    let mut lsr = Port::<u8>::new(COM1 + 5);
    unsafe {
        for _ in 0..100_000 {
            if lsr.read() & 0x20 != 0 {
                break;
            }
            core::hint::spin_loop();
        }
        data.write(byte);
    }
}

pub fn write_str_unlocked(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            put_raw(b'\r');
        }
        put_raw(b);
    }
}

pub fn write_hex_unlocked(value: u64) {
    let mut buffer = [0u8; 18];
    buffer[0] = b'0';
    buffer[1] = b'x';
    for i in 0..16 {
        let nibble = (value >> (60 - i * 4)) & 0xF;
        buffer[2 + i] = if nibble < 10 {
            b'0' + nibble as u8
        } else {
            b'a' + (nibble - 10) as u8
        };
    }
    if let Ok(text) = core::str::from_utf8(&buffer) {
        write_str_unlocked(text);
    }
}

pub struct UnlockedWriter;

impl fmt::Write for UnlockedWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write_str_unlocked(s);
        Ok(())
    }
}
