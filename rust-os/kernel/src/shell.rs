//! Shell interaktif. Input datang dari keyboard PS/2 atau serial COM1.
//!
//! `Shell::feed` menerima satu byte dan menjalankan perintah; dipakai desktop
//! (jendela Terminal) maupun mode teks tanpa framebuffer.

use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use x86_64::instructions::port::Port;

use crate::framebuffer::Color;
use crate::memory;
use crate::{
    allocator, apic, console, gui, interrupts, keyboard, limine, paging, serial, settings, timer,
};

/// Alokasi yang sengaja disimpan hidup supaya pengujian heap terlihat di `mem`.
static ALLOCATIONS: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

pub struct Shell {
    line: String,
}

impl Shell {
    pub const fn new() -> Self {
        Self { line: String::new() }
    }

    pub fn start(&mut self) {
        banner();
        prompt();
    }

    pub fn feed(&mut self, byte: u8) {
        match byte {
            b'\r' | b'\n' => {
                print!("\n");
                execute(self.line.trim());
                self.line.clear();
                prompt();
            }
            0x08 | 0x7F => {
                if self.line.pop().is_some() {
                    print!("\x08 \x08");
                }
            }
            b if (0x20..0x7F).contains(&b) => {
                if self.line.len() < 200 {
                    self.line.push(b as char);
                    print!("{}", b as char);
                }
            }
            _ => {}
        }
    }
}

pub static SHELL: Mutex<Shell> = Mutex::new(Shell::new());

pub fn feed(byte: u8) {
    SHELL.lock().feed(byte);
}

pub fn start() {
    SHELL.lock().start();
}

/// Mode tanpa framebuffer: konsol teks penuh dengan input serial/keyboard.
pub fn run_text() -> ! {
    start();
    loop {
        feed(read_byte());
    }
}

fn read_byte() -> u8 {
    loop {
        if let Some(byte) = keyboard::pop() {
            return byte;
        }
        keyboard::poll();
        if let Some(byte) = keyboard::pop() {
            return byte;
        }
        if let Some(byte) = serial::try_read() {
            return byte;
        }
        if interrupts::timer_active() {
            x86_64::instructions::hlt();
        } else {
            core::hint::spin_loop();
        }
    }
}

fn prompt() {
    console::set_color(Color::GREEN);
    print!("rust-os> ");
    console::set_color(Color::WHITE);
}

fn banner() {
    let (cols, rows) = console::size();
    println!("Shell siap. Ketik 'help' untuk daftar perintah.");
    console::set_color(Color::GREY);
    println!("Input: keyboard PS/2 atau serial COM1. Konsol {cols}x{rows} karakter.");
    console::set_color(Color::WHITE);
    println!();
}

fn execute(input: &str) {
    if input.is_empty() {
        return;
    }

    let mut parts = input.splitn(2, ' ');
    let command = parts.next().unwrap_or("");
    let argument = parts.next().unwrap_or("").trim();

    match command {
        "help" => help(),
        "info" => info(),
        "mem" => mem(),
        "map" => memory::print_map(0),
        "paging" => match argument {
            "build" => paging::build_and_check(),
            "probe" => paging::probe_mmio(),
            "switch" => paging::switch_and_probe(),
            _ => paging::print_detail(),
        },
        "cpu" => cpu(),
        "uptime" => uptime(),
        "echo" => println!("{argument}"),
        "alloc" => alloc(argument),
        "release" => release(),
        "clear" => console::clear(),
        "theme" => theme(argument),
        "accent" => accent(argument),
        "wallpaper" => wallpaper(argument),
        "settings" => show_settings(),
        "reboot" => reboot(),
        "halt" => {
            println!("sistem berhenti. Tekan Ctrl+Alt+Del / restart VM.");
            crate::halt();
        }
        "crash" => crash(),
        other => {
            console::set_color(Color::YELLOW);
            println!("perintah tidak dikenal: '{other}'. Coba 'help'.");
            console::set_color(Color::WHITE);
        }
    }
}

fn help() {
    console::set_color(Color::CYAN);
    println!("Perintah yang tersedia:");
    console::set_color(Color::WHITE);
    println!("  help            daftar perintah");
    println!("  info            detail boot: revisi protokol, framebuffer, heap");
    println!("  mem             ringkasan RAM + statistik heap");
    println!("  map             tabel memory map dari bootloader");
    println!("  paging          page table aktif (build/switch untuk M1)");
    println!("  cpu             brand string dan jumlah core (CPUID)");
    println!("  uptime          waktu sejak boot (dari timer PIT)");
    println!("  alloc <KiB>     uji allocator: alokasikan N KiB dan tahan");
    println!("  release         bebaskan semua alokasi uji");
    println!("  echo <teks>     cetak teks");
    println!("  clear           bersihkan layar");
    println!("  theme [x]       tema tampilan: gelap | terang");
    println!("  accent [n]      warna aksen 0-4 (atau namanya)");
    println!("  wallpaper [n]   latar 0-2 (atau namanya)");
    println!("  settings        tampilkan pengaturan tersimpan");
    println!("  crash           demo page fault (sistem berhenti)");
    println!("  reboot          restart mesin");
    println!("  halt            hentikan CPU");
}

fn theme(argument: &str) {
    if argument.is_empty() {
        let (theme, _, _) = describe(settings::get());
        println!("Tema          : {theme}");
        return;
    }
    let dark = match argument {
        "gelap" | "dark" => true,
        "terang" | "light" => false,
        other => {
            console::set_color(Color::YELLOW);
            println!("tema tidak dikenal: '{other}'. Pakai 'gelap' atau 'terang'.");
            console::set_color(Color::WHITE);
            return;
        }
    };
    settings::update(|stored| stored.dark = dark);
    let (theme, _, _) = describe(settings::get());
    println!("Tema          : {theme}");
}

fn accent(argument: &str) {
    let Some(index) = parse_choice(argument, gui::ACCENT_COUNT, gui::accent_name) else {
        if argument.is_empty() {
            println!("Aksen         : {}", gui::accent_name(settings::get().accent));
        } else {
            report_choice(argument, "accent", gui::ACCENT_COUNT, gui::accent_name);
        }
        return;
    };
    settings::update(|stored| stored.accent = index);
    println!("Aksen         : {}", gui::accent_name(index));
}

fn wallpaper(argument: &str) {
    let Some(index) = parse_choice(argument, gui::WALLPAPER_COUNT, gui::wallpaper_name) else {
        if argument.is_empty() {
            println!("Wallpaper     : {}", gui::wallpaper_name(settings::get().wallpaper));
        } else {
            report_choice(argument, "wallpaper", gui::WALLPAPER_COUNT, gui::wallpaper_name);
        }
        return;
    };
    settings::update(|stored| stored.wallpaper = index);
    println!("Wallpaper     : {}", gui::wallpaper_name(index));
}

fn show_settings() {
    let stored = settings::get();
    let (theme, accent, wallpaper) = describe(stored);
    println!("Tema          : {theme}");
    println!("Aksen         : {accent}");
    println!("Wallpaper     : {wallpaper}");
    println!(
        "Penyimpanan   : {}",
        if settings::is_persistent() {
            "tersimpan di sektor 1"
        } else {
            "tidak ada disk ATA (hanya di memori)"
        }
    );
}

fn describe(stored: settings::Settings) -> (&'static str, &'static str, &'static str) {
    (
        if stored.dark { "gelap" } else { "terang" },
        gui::accent_name(stored.accent),
        gui::wallpaper_name(stored.wallpaper),
    )
}

fn parse_choice(argument: &str, count: usize, name: fn(usize) -> &'static str) -> Option<usize> {
    if let Ok(index) = argument.parse::<usize>() {
        return (index < count).then_some(index);
    }
    (0..count).find(|index| name(*index).eq_ignore_ascii_case(argument))
}

fn report_choice(argument: &str, what: &str, count: usize, name: fn(usize) -> &'static str) {
    console::set_color(Color::YELLOW);
    print!("{what} tidak dikenal: '{argument}'. Pilihan: 0-{}", count - 1);
    for index in 0..count {
        print!(", {}", name(index).to_lowercase());
    }
    println!();
    console::set_color(Color::WHITE);
}

fn info() {
    let supported = limine::base_revision().is_supported();
    println!("base revision : 5 (didukung bootloader: {supported})");
    println!("hhdm offset   : {:#018x}", limine::hhdm_offset());

    match limine::framebuffer() {
        Some(fb) => println!(
            "framebuffer   : {}x{} {}bpp pitch={}",
            fb.width, fb.height, fb.bpp, fb.pitch
        ),
        None => println!("framebuffer   : tidak ada (konsol serial saja)"),
    }
    if apic::is_active() {
        println!("APIC ID       : {}", apic::id());
    }
    println!(
        "konsol        : {} ({}x{} karakter)",
        if console::has_framebuffer() {
            "framebuffer + serial"
        } else {
            "serial saja"
        },
        console::size().0,
        console::size().1
    );

    let (used, free) = allocator::stats();
    println!(
        "heap          : {} KiB terpakai, {} KiB bebas",
        used / 1024,
        free / 1024
    );
    match timer::uptime_ms() {
        Some(ms) => println!("uptime        : {}.{:03} detik", ms / 1000, ms % 1000),
        None => println!("uptime        : tidak diketahui"),
    }
}

fn mem() {
    memory::print_summary();
    let (used, free) = allocator::stats();
    println!();
    println!("Heap total    : {} KiB", allocator::size() / 1024);
    println!("Heap terpakai : {} KiB", used / 1024);
    println!("Heap bebas    : {} KiB", free / 1024);
    println!("Alokasi uji   : {} blok", ALLOCATIONS.lock().len());
}

fn cpu() {
    println!("CPU           : {}", cpu_brand());
    println!("Logical core  : {}", logical_cores());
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

fn cpu_brand() -> String {
    let mut brand = String::new();
    let max_leaf = core::arch::x86_64::__cpuid(0x8000_0000).eax;
    if max_leaf >= 0x8000_0004 {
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
        if let Ok(text) = core::str::from_utf8(&bytes) {
            brand.push_str(text.trim());
        }
    }
    if brand.is_empty() {
        brand.push_str("tidak diketahui");
    }
    brand
}

fn uptime() {
    match timer::uptime_ms() {
        Some(ms) => println!(
            "uptime        : {}.{:03} detik ({} interrupt timer)",
            ms / 1000,
            ms % 1000,
            interrupts::ticks()
        ),
        None => println!(
            "uptime        : {} interrupt timer (frekuensi TSC tidak diketahui)",
            interrupts::ticks()
        ),
    }
}

fn alloc(argument: &str) {
    let Ok(kib) = argument.parse::<usize>() else {
        console::set_color(Color::YELLOW);
        println!("pemakaian: alloc <KiB>   contoh: alloc 256");
        console::set_color(Color::WHITE);
        return;
    };

    let heap_size = allocator::size();
    if kib == 0 || kib * 1024 > heap_size {
        println!("ukuran harus 1..{} KiB", heap_size / 1024);
        return;
    }

    let mut block = Vec::new();
    if block.try_reserve_exact(kib * 1024).is_err() {
        console::set_color(Color::RED);
        println!("alokasi gagal: heap tidak cukup");
        console::set_color(Color::WHITE);
        return;
    }
    block.resize(kib * 1024, 0xAA);

    let mut allocations = ALLOCATIONS.lock();
    allocations.push(block);
    let total: usize = allocations.iter().map(|b| b.len()).sum();
    drop(allocations);

    let (used, free) = allocator::stats();
    println!("alokasi {kib} KiB ok. total uji {} KiB", total / 1024);
    println!("heap terpakai {} KiB, bebas {} KiB", used / 1024, free / 1024);
}

fn release() {
    let mut allocations = ALLOCATIONS.lock();
    let count = allocations.len();
    let total: usize = allocations.iter().map(|b| b.len()).sum();
    allocations.clear();
    drop(allocations);

    let (used, free) = allocator::stats();
    println!(
        "membebaskan {count} blok ({} KiB). heap terpakai {} KiB, bebas {} KiB",
        total / 1024,
        used / 1024,
        free / 1024
    );
}

fn reboot() {
    println!("restart...");
    unsafe { Port::<u8>::new(0x64).write(0xFE) };
    crate::halt()
}

fn crash() {
    println!("menulis ke alamat 0x10 untuk memicu page fault...");
    unsafe {
        core::ptr::write_volatile(0x10 as *mut u64, 0xDEAD_BEEF);
    }
}
