//! Heap kernel.
//!
//! Memori diambil dari region "usable" terbesar pada memory map yang diberikan
//! bootloader, lalu diakses lewat HHDM. Tidak ada array statis besar, jadi
//! ukuran file kernel (dan ISO) tetap kecil.

use core::sync::atomic::{AtomicUsize, Ordering};

use linked_list_allocator::LockedHeap;

use crate::limine::{self, memmap_type};

pub const HEAP_MAX: usize = 16 * 1024 * 1024;
const PAGE_SIZE: usize = 4096;

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

static HEAP_SIZE: AtomicUsize = AtomicUsize::new(0);

pub fn init() -> bool {
    let Some(map) = limine::memmap() else {
        return false;
    };

    let mut best: Option<(u64, u64)> = None;
    for index in 0..map.entry_count as usize {
        let Some(entry) = (unsafe { (*map.entries.add(index)).as_ref() }) else {
            continue;
        };
        if entry.entry_type != memmap_type::USABLE {
            continue;
        }
        if best.map_or(true, |(_, length)| entry.length > length) {
            best = Some((entry.base, entry.length));
        }
    }

    let Some((base, length)) = best else {
        return false;
    };

    let size = core::cmp::min(length as usize, HEAP_MAX) & !(PAGE_SIZE - 1);
    if size == 0 {
        return false;
    }

    let virtual_base = limine::phys_to_virt(base) as *mut u8;
    unsafe { ALLOCATOR.lock().init(virtual_base, size) };
    HEAP_SIZE.store(size, Ordering::Relaxed);
    true
}

pub fn stats() -> (usize, usize) {
    let heap = ALLOCATOR.lock();
    (heap.used(), heap.free())
}

pub fn size() -> usize {
    HEAP_SIZE.load(Ordering::Relaxed)
}
