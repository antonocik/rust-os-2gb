//! Kalibrasi TSC dan uptime.
//!
//! Sumber waktu utama adalah TSC. Frekuensinya diambil dari CPUID (leaf 0x16
//! atau 0x15); kalau firmware tidak melaporkannya, diukur sendiri memakai
//! PIT channel 2 sebagai referensi 10 ms.

use core::sync::atomic::{AtomicU64, Ordering};
use x86_64::instructions::port::Port;

static TSC_HZ: AtomicU64 = AtomicU64::new(0);
static BOOT_TSC: AtomicU64 = AtomicU64::new(0);

pub fn rdtsc() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}

pub fn init() {
    BOOT_TSC.store(rdtsc(), Ordering::Relaxed);
    if let Some(hz) = cpuid_frequency().or_else(calibrate_with_pit) {
        TSC_HZ.store(hz, Ordering::Relaxed);
    }
}

pub fn frequency() -> Option<u64> {
    match TSC_HZ.load(Ordering::Relaxed) {
        0 => None,
        hz => Some(hz),
    }
}

pub fn uptime_ms() -> Option<u64> {
    let hz = frequency()?;
    let elapsed = rdtsc().wrapping_sub(BOOT_TSC.load(Ordering::Relaxed));
    Some(elapsed / (hz / 1000).max(1))
}

fn cpuid_frequency() -> Option<u64> {
    let max_leaf = core::arch::x86_64::__cpuid(0).eax;
    if max_leaf >= 0x16 {
        let base_mhz = core::arch::x86_64::__cpuid(0x16).eax;
        if base_mhz > 0 {
            return Some(base_mhz as u64 * 1_000_000);
        }
    }
    if max_leaf >= 0x15 {
        let leaf = core::arch::x86_64::__cpuid(0x15);
        if leaf.eax != 0 && leaf.ebx != 0 && leaf.ecx != 0 {
            return Some(leaf.ecx as u64 * leaf.ebx as u64 / leaf.eax as u64);
        }
    }
    None
}

/// Mengukur frekuensi TSC dengan PIT channel 2 (one-shot ~10 ms).
fn calibrate_with_pit() -> Option<u64> {
    let mut port61 = Port::<u8>::new(0x61);
    let mut port43 = Port::<u8>::new(0x43);
    let mut port42 = Port::<u8>::new(0x42);

    unsafe {
        let original = port61.read();
        // Gate low + speaker off.
        port61.write(original & !0x03);

        port43.write(0xB0); // channel 2, mode 0, lobyte/hibyte
        let divisor: u16 = 11_932; // 11_932 / 1_193_182 Hz = 10 ms
        port42.write((divisor & 0xFF) as u8);
        port42.write((divisor >> 8) as u8);

        let start = rdtsc();
        port61.write((original & !0x02) | 0x01); // gate high

        let mut spins = 0u64;
        while port61.read() & 0x20 == 0 {
            spins += 1;
            if spins > 200_000_000 {
                port61.write(original);
                return None;
            }
        }
        let elapsed = rdtsc().wrapping_sub(start);
        port61.write(original);

        if elapsed == 0 {
            return None;
        }
        Some(elapsed * 100) // 10 ms -> per detik
    }
}
