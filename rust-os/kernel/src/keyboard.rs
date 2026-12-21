//! Driver keyboard PS/2 (scancode set 1) + antrian input SPSC.
//!
//! Antrian memakai array `AtomicU8` dengan indeks head/tail, bukan Mutex,
//! supaya handler IRQ tidak mungkin deadlock dengan loop utama.

use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use x86_64::instructions::port::Port;

const QUEUE_LEN: usize = 256;

static QUEUE: [AtomicU8; QUEUE_LEN] = [const { AtomicU8::new(0) }; QUEUE_LEN];
static HEAD: AtomicUsize = AtomicUsize::new(0);
static TAIL: AtomicUsize = AtomicUsize::new(0);

static SHIFT: AtomicBool = AtomicBool::new(false);
static CAPS: AtomicBool = AtomicBool::new(false);
static EXTENDED: AtomicBool = AtomicBool::new(false);

#[rustfmt::skip]
static NORMAL: [u8; 128] = [
    0,    0x1B, b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'0', b'-', b'=', 0x08, b'\t',
    b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i', b'o', b'p', b'[', b']', b'\n', 0,   b'a', b's',
    b'd', b'f', b'g', b'h', b'j', b'k', b'l', b';', b'\'', b'`', 0,   b'\\', b'z', b'x', b'c', b'v',
    b'b', b'n', b'm', b',', b'.', b'/', 0,   b'*', 0,   b' ', 0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
];

#[rustfmt::skip]
static SHIFTED: [u8; 128] = [
    0,    0x1B, b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(', b')', b'_', b'+', 0x08, b'\t',
    b'Q', b'W', b'E', b'R', b'T', b'Y', b'U', b'I', b'O', b'P', b'{', b'}', b'\n', 0,   b'A', b'S',
    b'D', b'F', b'G', b'H', b'J', b'K', b'L', b':', b'"', b'~', 0,   b'|', b'Z', b'X', b'C', b'V',
    b'B', b'N', b'M', b'<', b'>', b'?', 0,   b'*', 0,   b' ', 0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0,
];

fn push(byte: u8) {
    let tail = TAIL.load(Ordering::Relaxed);
    let next = (tail + 1) % QUEUE_LEN;
    if next == HEAD.load(Ordering::Acquire) {
        return; // antrian penuh, buang byte
    }
    QUEUE[tail].store(byte, Ordering::Relaxed);
    TAIL.store(next, Ordering::Release);
}

pub fn pop() -> Option<u8> {
    let head = HEAD.load(Ordering::Relaxed);
    if head == TAIL.load(Ordering::Acquire) {
        return None;
    }
    let byte = QUEUE[head].load(Ordering::Relaxed);
    HEAD.store((head + 1) % QUEUE_LEN, Ordering::Release);
    Some(byte)
}

/// Dipanggil dari handler IRQ1.
pub fn handle_scancode(scancode: u8) {
    if scancode == 0xE0 {
        EXTENDED.store(true, Ordering::Relaxed);
        return;
    }

    let released = scancode & 0x80 != 0;
    let code = scancode & 0x7F;

    if EXTENDED.swap(false, Ordering::Relaxed) {
        // Panah/Home/End dsb. tidak dipakai shell; abaikan.
        return;
    }

    // F1..F10 dikirim sebagai 0xF1..0xFA supaya desktop bisa memakai pintasan.
    if (0x3B..=0x44).contains(&code) {
        if !released {
            push(0xF1 + (code - 0x3B));
        }
        return;
    }

    match code {
        0x2A | 0x36 => {
            SHIFT.store(!released, Ordering::Relaxed);
            return;
        }
        0x3A if !released => {
            CAPS.store(!CAPS.load(Ordering::Relaxed), Ordering::Relaxed);
            return;
        }
        _ => {}
    }

    if released {
        return;
    }

    let shift = SHIFT.load(Ordering::Relaxed);
    let caps = CAPS.load(Ordering::Relaxed);
    let byte = if shift { SHIFTED[code as usize] } else { NORMAL[code as usize] };
    if byte == 0 {
        return;
    }

    // Caps lock hanya mempengaruhi huruf.
    let byte = if caps && byte.is_ascii_alphabetic() {
        if shift {
            byte.to_ascii_lowercase()
        } else {
            byte.to_ascii_uppercase()
        }
    } else {
        byte
    };

    push(byte);
}

/// Membaca byte dari controller PS/2 tanpa interrupt (polling).
pub fn poll() {
    let mut status = Port::<u8>::new(0x64);
    let mut data = Port::<u8>::new(0x60);

    for _ in 0..16 {
        let state = unsafe { status.read() };
        if state & 0x01 == 0 {
            break;
        }
        let byte = unsafe { data.read() };
        if state & 0x20 != 0 {
            continue; // data dari mouse, bukan keyboard
        }
        handle_scancode(byte);
    }
}

pub unsafe fn init() {
    // Buang byte sisa di buffer controller.
    let mut status = Port::<u8>::new(0x64);
    let mut data = Port::<u8>::new(0x60);
    for _ in 0..16 {
        if status.read() & 0x01 != 0 {
            data.read();
        } else {
            break;
        }
    }
}
