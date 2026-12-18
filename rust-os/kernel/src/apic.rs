//! Local APIC lewat x2APIC (akses via MSR, tanpa MMIO).
//!
//! Ini dipilih karena HHDM Limine tidak memetakan halaman MMIO LAPIC/IOAPIC,
//! sedangkan x2APIC mengekspos ID, EOI, dan LVT timer sebagai MSR.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use x86_64::registers::model_specific::Msr;

const MSR_APIC_BASE: u32 = 0x1B;
const MSR_X2APIC_ID: u32 = 0x802;
const MSR_X2APIC_EOI: u32 = 0x80B;
const MSR_X2APIC_LVT_TIMER: u32 = 0x832;
const MSR_X2APIC_TIMER_INIT: u32 = 0x838;
const MSR_X2APIC_TIMER_DIVIDE: u32 = 0x83E;

const APIC_BASE_ENABLE: u64 = 1 << 11;
const APIC_BASE_X2APIC: u64 = 1 << 10;
const LVT_TIMER_PERIODIC: u64 = 1 << 17;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static ID: AtomicU32 = AtomicU32::new(0);

fn read_msr(index: u32) -> u64 {
    unsafe { Msr::new(index).read() }
}

fn write_msr(index: u32, value: u64) {
    unsafe { Msr::new(index).write(value) };
}

/// Mengaktifkan x2APIC. Mengembalikan false kalau CPU/firmware tidak mendukung.
pub fn init() -> bool {
    let ecx = core::arch::x86_64::__cpuid(1).ecx;
    if ecx & (1 << 21) == 0 {
        return false;
    }

    let base = read_msr(MSR_APIC_BASE);
    if base & APIC_BASE_ENABLE == 0 {
        return false;
    }
    if base & APIC_BASE_X2APIC == 0 {
        write_msr(MSR_APIC_BASE, base | APIC_BASE_X2APIC);
    }

    ID.store(read_msr(MSR_X2APIC_ID) as u32, Ordering::Relaxed);
    ACTIVE.store(true, Ordering::Relaxed);
    true
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub fn id() -> u32 {
    ID.load(Ordering::Relaxed)
}

/// Timer LAPIC periodik. `divide` mengikuti encoding x2APIC
/// (0b1011 = bagi 1, 0b0011 = bagi 16).
pub fn start_periodic_timer(vector: u8, divide: u64, initial_count: u32) -> bool {
    if !is_active() {
        return false;
    }
    write_msr(MSR_X2APIC_TIMER_DIVIDE, divide);
    write_msr(
        MSR_X2APIC_LVT_TIMER,
        vector as u64 | LVT_TIMER_PERIODIC,
    );
    write_msr(MSR_X2APIC_TIMER_INIT, initial_count as u64);
    true
}

pub fn eoi() {
    if is_active() {
        write_msr(MSR_X2APIC_EOI, 0);
    }
}
