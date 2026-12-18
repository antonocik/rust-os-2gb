//! IDT, handler exception, dan timer LAPIC.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use x86_64::registers::control::Cr2;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};

use crate::{apic, gdt};

pub const TIMER_VECTOR: u8 = 32;

pub static TICKS: AtomicU64 = AtomicU64::new(0);
static TIMER_ACTIVE: AtomicBool = AtomicBool::new(false);
static TIMER_HZ: AtomicU64 = AtomicU64::new(0);

static mut IDT: InterruptDescriptorTable = InterruptDescriptorTable::new();

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

pub fn timer_active() -> bool {
    TIMER_ACTIVE.load(Ordering::Relaxed)
}

/// Frekuensi timer hasil kalibrasi (0 kalau belum/tidak terukur).
pub fn timer_hz() -> u64 {
    TIMER_HZ.load(Ordering::Relaxed)
}

/// Menghitung ulang initial count supaya timer mendekati `target_hz`.
/// Clock LAPIC berbeda-beda antar CPU, jadi diukur memakai TSC.
fn calibrate(initial_count: u32, target_hz: u64) -> Option<u32> {
    let tsc_hz = crate::timer::frequency()?;
    let start_ticks = ticks();
    let start = crate::timer::rdtsc();
    let window = tsc_hz / 5; // 200 ms

    while crate::timer::rdtsc().wrapping_sub(start) < window {
        core::hint::spin_loop();
    }

    let delta = ticks().wrapping_sub(start_ticks);
    if delta == 0 {
        return None;
    }
    let measured_hz = delta * 5;
    TIMER_HZ.store(measured_hz, Ordering::Relaxed);

    let count = (initial_count as u64 * measured_hz / target_hz).clamp(1, u32::MAX as u64);
    Some(count as u32)
}

/// Memasang IDT lalu mencoba menyalakan timer LAPIC. Mengembalikan `true`
/// kalau timer benar-benar aktif (artinya interrupt eksternal akan datang).
pub fn init() -> bool {
    let idt = unsafe { &mut *core::ptr::addr_of_mut!(IDT) };

    idt.breakpoint.set_handler_fn(breakpoint_handler);
    idt.page_fault.set_handler_fn(page_fault_handler);
    idt.general_protection_fault
        .set_handler_fn(general_protection_handler);
    idt.invalid_opcode.set_handler_fn(invalid_opcode_handler);
    unsafe {
        idt.double_fault
            .set_handler_fn(double_fault_handler)
            .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
    }
    idt[TIMER_VECTOR].set_handler_fn(timer_handler);

    idt.load();

    // divide 0b1011 = bagi 1; count awal hanya titik mulai kalibrasi.
    let initial_count = 1_000_000;
    let mut timer_ok = apic::init() && apic::start_periodic_timer(TIMER_VECTOR, 0b1011, initial_count);
    TIMER_ACTIVE.store(timer_ok, Ordering::Relaxed);

    x86_64::instructions::interrupts::enable();

    if timer_ok {
        if let Some(count) = calibrate(initial_count, 100) {
            timer_ok = apic::start_periodic_timer(TIMER_VECTOR, 0b1011, count);
            TIMER_HZ.store(100, Ordering::Relaxed);
        }
    }
    timer_ok
}

extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    TICKS.fetch_add(1, Ordering::Relaxed);
    apic::eoi();
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    crate::println!("\n[exception] breakpoint\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn page_fault_handler(stack_frame: InterruptStackFrame, _error: PageFaultErrorCode) {
    crate::serial::write_str_unlocked("\n[panic] PAGE FAULT\n  alamat=");
    crate::serial::write_hex_unlocked(Cr2::read_raw());
    crate::halt_forever(&stack_frame);
}

extern "x86-interrupt" fn general_protection_handler(stack_frame: InterruptStackFrame, _error: u64) {
    crate::serial::write_str_unlocked("\n[panic] GENERAL PROTECTION FAULT\n");
    crate::halt_forever(&stack_frame);
}

extern "x86-interrupt" fn invalid_opcode_handler(stack_frame: InterruptStackFrame) {
    crate::serial::write_str_unlocked("\n[panic] INVALID OPCODE\n");
    crate::halt_forever(&stack_frame);
}

extern "x86-interrupt" fn double_fault_handler(stack_frame: InterruptStackFrame, _error: u64) -> ! {
    crate::serial::write_str_unlocked("\n[panic] DOUBLE FAULT\n");
    let _ = stack_frame;
    loop {
        x86_64::instructions::hlt();
    }
}
