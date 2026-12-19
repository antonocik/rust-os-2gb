//! Laporan page table yang sedang aktif.
//!
//! Belum mengganti apa pun: tonggak M1 dimulai dengan bisa membaca tabel yang
//! dipasang bootloader, karena penggantinya harus memetakan ulang HHDM dan
//! kernel dengan isi yang sama persis.

use core::arch::asm;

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
