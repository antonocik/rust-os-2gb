//! Rust OS — kernel x86-64 minimal yang boot lewat protokol Limine.
//!
//! Isi: desktop grafis (panel, jendela, mouse), konsol teks + serial, GDT/TSS,
//! IDT, timer LAPIC, keyboard PS/2, heap kernel, dan shell interaktif.

#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod allocator;
mod apic;
#[macro_use]
mod console;
mod disk;
mod framebuffer;
mod fs;
mod gdt;
mod gui;
mod interrupts;
mod keyboard;
mod limine;
mod memory;
mod mouse;
mod rtc;
mod serial;
mod settings;
mod surface;
mod timer;
mod shell;

use core::fmt::Write as _;
use core::panic::PanicInfo;
use x86_64::instructions::hlt;
use x86_64::structures::idt::InterruptStackFrame;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Isi awal ramfs supaya shell dan jendela "Berkas" tidak kosong.
fn seed_ramfs() {
    let _ = fs::write(
        "/selamat-datang.txt",
        b"Rust OS: berkas ini hidup di RAM. Isinya hilang setelah reboot.\n",
    );
    let _ = fs::write(
        "/docs/perintah.txt",
        b"ls, mkdir, write, cat, cp, rm, tree, df, date, sleep, rand\n",
    );
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    limine::keep_alive();
    serial::init();

    if !limine::base_revision().is_supported() {
        serial::write_str_unlocked("Bootloader tidak mendukung base revision 5 (dilaporkan: ");
        serial::write_hex_unlocked(limine::base_revision().loaded() as u64);
        serial::write_str_unlocked(").\n");
        halt();
    }

    // Konsol butuh heap (grid karakter disimpan di Vec), jadi init heap dulu.
    let heap_ok = allocator::init();
    console::init();

    println!();
    println!("  Rust OS {VERSION}   |   x86-64   |   boot protocol: Limine");
    println!("  ------------------------------------------------------------");

    seed_ramfs();
    memory::print_summary();
    if heap_ok {
        println!(
            "Heap kernel   : {} KiB (region usable + HHDM)",
            allocator::size() / 1024
        );
    } else {
        println!("Heap kernel   : GAGAL diinisialisasi (memory map kosong)");
    }
    println!("HHDM offset   : {:#018x}", limine::hhdm_offset());

    timer::init();
    gdt::init();
    unsafe { keyboard::init() };

    let timer_ok = interrupts::init();
    match timer::frequency() {
        Some(hz) => println!("TSC           : {} MHz (sumber uptime)", hz / 1_000_000),
        None => println!("TSC           : frekuensi tidak terdeteksi"),
    }
    if timer_ok {
        println!(
            "Timer LAPIC   : aktif, ~{} Hz (x2APIC, vektor {})",
            interrupts::timer_hz(),
            interrupts::TIMER_VECTOR
        );
    } else {
        println!("Timer LAPIC   : tidak tersedia (x2APIC tidak didukung CPU)");
    }
    println!("Keyboard      : PS/2, polling");
    settings::init();
    println!("Desktop       : panel bawah + jendela (gaya Zorin OS)");
    println!();

    gui::run()
}

pub fn halt() -> ! {
    loop {
        hlt();
    }
}

/// Dipakai handler fault: cetak lokasi kesalahan lewat jalur serial yang tidak
/// memakai lock, lalu berhenti.
pub fn halt_forever(frame: &InterruptStackFrame) -> ! {
    serial::write_str_unlocked("  rip=");
    serial::write_hex_unlocked(frame.instruction_pointer.as_u64());
    serial::write_str_unlocked("  rsp=");
    serial::write_hex_unlocked(frame.stack_pointer.as_u64());
    serial::write_str_unlocked("  rflags=");
    serial::write_hex_unlocked(frame.cpu_flags.bits());
    serial::write_str_unlocked("\n  sistem berhenti.\n");
    halt()
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial::write_str_unlocked("\n[panic] ");
    let _ = write!(serial::UnlockedWriter, "{info}");
    serial::write_str_unlocked("\n");

    // try_lock: kalau panic terjadi saat konsol sedang dipakai, jangan deadlock.
    if let Some(mut console) = console::CONSOLE.try_lock() {
        let _ = write!(console, "\n[panic] {info}\n");
    }
    halt()
}
