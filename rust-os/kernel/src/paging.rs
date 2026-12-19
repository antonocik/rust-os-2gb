//! Laporan page table yang sedang aktif.
//!
//! Belum mengganti apa pun: tonggak M1 dimulai dengan bisa membaca tabel yang
//! dipasang bootloader, karena penggantinya harus memetakan ulang HHDM dan
//! kernel dengan isi yang sama persis.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::limine;

const PRESENT: u64 = 1 << 0;
const PAGE_MASK: u64 = 0x000F_FFFF_FFFF_F000;
const KERNEL_BASE: u64 = 0xffff_ffff_8000_0000;

pub struct Report {
    pub cr3: u64,
    pub present: usize,
    pub hhdm: bool,
    pub kernel: bool,
}

/// Alamat fisik PML4 aktif.
fn cr3() -> u64 {
    let value: u64;
    unsafe {
        asm!("mov {}, cr3", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value & PAGE_MASK
}

/// Baca satu entri PML4 lewat HHDM.
fn entry(pml4: u64, index: u64) -> u64 {
    let address = limine::hhdm_offset() + pml4 + index * 8;
    unsafe { core::ptr::read_volatile(address as *const u64) }
}

fn index_of(address: u64) -> u64 {
    (address >> 39) & 0x1FF
}

pub fn report() -> Report {
    let cr3 = cr3();
    let mut present = 0;
    for index in 0..512 {
        if entry(cr3, index) & PRESENT != 0 {
            present += 1;
        }
    }
    Report {
        cr3,
        present,
        hhdm: entry(cr3, index_of(limine::hhdm_offset())) & PRESENT != 0,
        kernel: entry(cr3, index_of(KERNEL_BASE)) & PRESENT != 0,
    }
}

pub fn print_summary() {
    BOOT_CR3.store(cr3(), Ordering::Relaxed);
    let report = report();
    println!(
        "Paging        : CR3={:#018x}, {} entri PML4, HHDM={}, kernel={}",
        report.cr3,
        report.present,
        ya(report.hhdm),
        ya(report.kernel)
    );
}

pub fn print_detail() {
    let report = report();
    println!("CR3           : {:#018x}", report.cr3);
    println!(
        "Pemilik       : {}",
        if is_own() { "page table sendiri" } else { "bootloader" }
    );
    println!("PML4          : {} entri present dari 512", report.present);
    println!("HHDM mapped   : {}", ya(report.hhdm));
    println!("Kernel mapped : {}", ya(report.kernel));
    println!();
    println!("Entri present :");
    for index in 0..512u64 {
        let value = entry(report.cr3, index);
        if value & PRESENT != 0 {
            println!(
                "  [{:>3}] {:#018x} -> {:#018x}",
                index,
                index << 39,
                value & PAGE_MASK
            );
        }
    }
}

fn ya(value: bool) -> &'static str {
    if value {
        "ya"
    } else {
        "tidak"
    }
}

// --- M1: membangun page table sendiri -------------------------------------

use alloc::alloc::{alloc_zeroed, Layout};

const WRITABLE: u64 = 1 << 1;
const PWT: u64 = 1 << 3;
const PCD: u64 = 1 << 4;
const HUGE: u64 = 1 << 7;
const HHDM_INDEX: u64 = 256;
const IOAPIC_PHYS: u64 = 0xFEC0_0000;
const LAPIC_PHYS: u64 = 0xFEE0_0000;

static BOOT_CR3: AtomicU64 = AtomicU64::new(0);
static BUILT: AtomicU64 = AtomicU64::new(0);

fn alloc_page() -> Option<u64> {
    let layout = Layout::from_size_align(4096, 4096).ok()?;
    let pointer = unsafe { alloc_zeroed(layout) };
    if pointer.is_null() {
        return None;
    }
    Some(pointer as u64 - limine::hhdm_offset())
}

fn read_table(table: u64, index: u64) -> u64 {
    let address = limine::hhdm_offset() + table + index * 8;
    unsafe { core::ptr::read_volatile(address as *const u64) }
}

fn write_table(table: u64, index: u64, value: u64) {
    let address = limine::hhdm_offset() + table + index * 8;
    unsafe { core::ptr::write_volatile(address as *mut u64, value) };
}

fn copy_table(from: u64, to: u64) {
    for index in 0..512 {
        write_table(to, index, read_table(from, index));
    }
}

/// Terjemahkan alamat virtual memakai tabel tertentu.
pub fn translate(pml4: u64, virt: u64) -> Option<u64> {
    let mut table = pml4;
    for level in [39u64, 30, 21] {
        let entry = read_table(table, (virt >> level) & 0x1FF);
        if entry & PRESENT == 0 {
            return None;
        }
        if level != 39 && entry & HUGE != 0 {
            let size = 1u64 << level;
            return Some((entry & PAGE_MASK & !(size - 1)) + (virt & (size - 1)));
        }
        table = entry & PAGE_MASK;
    }
    let entry = read_table(table, (virt >> 12) & 0x1FF);
    if entry & PRESENT == 0 {
        return None;
    }
    Some((entry & PAGE_MASK) + (virt & 0xFFF))
}

/// Bangun PML4 baru: salinan tabel aktif, ditambah MMIO LAPIC/IOAPIC tanpa cache.
pub fn build() -> Option<u64> {
    let current = cr3();
    if BOOT_CR3.load(Ordering::Relaxed) == 0 {
        BOOT_CR3.store(current, Ordering::Relaxed);
    }

    let pml4 = alloc_page()?;
    copy_table(current, pml4);

    let flags = read_table(current, HHDM_INDEX) & 0xFFF;
    let old_pdpt = read_table(current, HHDM_INDEX) & PAGE_MASK;
    let pdpt = alloc_page()?;
    if old_pdpt != 0 {
        copy_table(old_pdpt, pdpt);
    }

    let probe = limine::hhdm_offset() + IOAPIC_PHYS;
    if (probe >> 39) & 0x1FF != HHDM_INDEX {
        return None;
    }
    let region = (probe >> 30) & 0x1FF;
    let old_pd = read_table(pdpt, region);
    let pd = alloc_page()?;
    if old_pd & PRESENT != 0 && old_pd & HUGE == 0 {
        copy_table(old_pd & PAGE_MASK, pd);
    } else if old_pd & PRESENT != 0 {
        let base = old_pd & PAGE_MASK & !0x3FFF_FFFF;
        let inherited = (old_pd & 0xFFF) | HUGE;
        for index in 0..512u64 {
            write_table(pd, index, base + index * 0x20_0000 | inherited);
        }
    }

    for phys in [IOAPIC_PHYS, LAPIC_PHYS] {
        let index = (phys >> 21) & 0x1FF;
        write_table(
            pd,
            index,
            (phys & !0x1F_FFFF) | PRESENT | WRITABLE | HUGE | PCD | PWT,
        );
    }

    write_table(pdpt, region, pd | flags | PRESENT | WRITABLE);
    write_table(pml4, HHDM_INDEX, pdpt | flags | PRESENT | WRITABLE);
    BUILT.store(pml4, Ordering::Relaxed);
    Some(pml4)
}

fn ioapic_version() -> u32 {
    let base = limine::hhdm_offset() + IOAPIC_PHYS;
    unsafe {
        core::ptr::write_volatile(base as *mut u32, 0x01);
        core::ptr::read_volatile((base + 0x10) as *const u32)
    }
}

pub fn build_and_check() {
    let Some(pml4) = build() else {
        println!("gagal membangun page table (heap habis?)");
        return;
    };
    let samples = [
        ("kernel", KERNEL_BASE),
        ("hhdm+0", limine::hhdm_offset()),
        ("ioapic", limine::hhdm_offset() + IOAPIC_PHYS),
        ("lapic", limine::hhdm_offset() + LAPIC_PHYS),
    ];
    println!("PML4 baru     : {:#018x}", pml4);
    for (name, virt) in samples {
        match translate(pml4, virt) {
            Some(phys) => println!("  {name:<8} {virt:#018x} -> {phys:#018x}"),
            None => println!("  {name:<8} {virt:#018x} -> TIDAK TERPETAKAN"),
        }
    }
}

/// Baca IOAPIC tanpa mengganti page table: apakah MMIO sudah terpetakan?
pub fn probe_mmio() {
    println!("IOAPIC (tabel bootloader): versi {:#06x}", ioapic_version() & 0xFFFF);
}

pub fn switch_and_probe() {
    let built = BUILT.load(Ordering::Relaxed);
    if built == 0 {
        println!("belum ada tabel hasil 'paging build'.");
        return;
    }
    unsafe {
        asm!("mov cr3, {}", in(reg) built, options(nostack, preserves_flags));
    }
    println!("CR3 baru      : {:#018x} (page table sendiri)", cr3());
    let version = ioapic_version();
    println!("IOAPIC        : versi {:#06x} lewat MMIO", version & 0xFFFF);
    if version == 0 || version == 0xFFFF_FFFF {
        println!("MMIO belum terbaca dengan benar.");
    }
}

pub fn is_own() -> bool {
    let boot = BOOT_CR3.load(Ordering::Relaxed);
    boot != 0 && cr3() != boot
}
