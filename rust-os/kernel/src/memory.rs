//! Ringkasan memory map dari Limine.

use crate::limine::{self, memmap_type};

#[derive(Clone, Copy, Default)]
pub struct MemorySummary {
    /// Region yang benar-benar dipetakan bootloader ke HHDM.
    pub mapped_bytes: u64,
    pub usable_bytes: u64,
    pub entries: usize,
    pub largest_usable: u64,
}

pub fn human(bytes: u64) -> (f64, &'static str) {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        (bytes as f64 / GIB as f64, "GiB")
    } else if bytes >= MIB {
        (bytes as f64 / MIB as f64, "MiB")
    } else if bytes >= KIB {
        (bytes as f64 / KIB as f64, "KiB")
    } else {
        (bytes as f64, "B")
    }
}

pub fn summary() -> MemorySummary {
    let mut summary = MemorySummary::default();
    let Some(map) = limine::memmap() else {
        return summary;
    };

    for index in 0..map.entry_count as usize {
        let entry = unsafe { (*map.entries.add(index)).as_ref() };
        let Some(entry) = entry else { continue };
        summary.entries += 1;
        match entry.entry_type {
            memmap_type::USABLE => {
                summary.usable_bytes += entry.length;
                summary.mapped_bytes += entry.length;
                summary.largest_usable = summary.largest_usable.max(entry.length);
            }
            // Hanya tipe ini yang dipetakan HHDM (base revision 4+).
            memmap_type::BOOTLOADER_RECLAIMABLE
            | memmap_type::EXECUTABLE_AND_MODULES
            | memmap_type::ACPI_RECLAIMABLE
            | memmap_type::ACPI_NVS
            | memmap_type::RESERVED_MAPPED => summary.mapped_bytes += entry.length,
            _ => {}
        }
    }
    summary
}

/// Cetak tabel memory map. `limit` = 0 berarti cetak semua entri.
pub fn print_map(limit: usize) {
    let Some(map) = limine::memmap() else {
        crate::println!("memory map tidak tersedia dari bootloader");
        return;
    };

    crate::println!(
        "{:<4} {:<18} {:<12} {:<18} {}",
        "#",
        "base",
        "size",
        "end",
        "type"
    );

    let count = map.entry_count as usize;
    for index in 0..count {
        if limit != 0 && index >= limit {
            crate::println!("... {} entri lainnya", count - limit);
            break;
        }
        let entry = unsafe { (*map.entries.add(index)).as_ref() };
        let Some(entry) = entry else { continue };
        let (size, unit) = human(entry.length);
        crate::println!(
            "{:<4} {:#018x} {:>9.1} {:<3} {:#018x} {}",
            index,
            entry.base,
            size,
            unit,
            entry.base + entry.length,
            memmap_type::name(entry.entry_type)
        );
    }
}

pub fn print_summary() {
    let summary = summary();
    let (usable, usable_unit) = human(summary.usable_bytes);
    let (mapped, mapped_unit) = human(summary.mapped_bytes);
    let (largest, largest_unit) = human(summary.largest_usable);

    crate::println!("RAM usable    : {:.2} {} ({} entri map)", usable, usable_unit, summary.entries);
    crate::println!("Dipetakan HHDM: {:.2} {}", mapped, mapped_unit);
    crate::println!("Blok usable terbesar: {:.2} {}", largest, largest_unit);
}
