//! Implementasi manual subset protokol Limine (base revision 5).
//!
//! Request dikenali bootloader lewat magic 4x u64 di dalam image yang sudah
//! dimuat. Karena bootloader menulis pointer response ke dalam struct request,
//! field tersebut dibungkus `UnsafeCell` supaya rustc menaruhnya di `.data`
//! (writable), bukan `.rodata`.

use core::cell::UnsafeCell;

pub const COMMON_MAGIC: [u64; 2] = [0xc7b1dd30df4c8b88, 0x0a82e883a194f07b];

#[repr(C)]
pub struct Request<Resp> {
    id: [u64; 4],
    revision: u64,
    response: UnsafeCell<*mut Resp>,
}

unsafe impl<Resp> Sync for Request<Resp> {}

impl<Resp> Request<Resp> {
    pub const fn new(id_lo: u64, id_hi: u64) -> Self {
        Self {
            id: [COMMON_MAGIC[0], COMMON_MAGIC[1], id_lo, id_hi],
            revision: 0,
            response: UnsafeCell::new(core::ptr::null_mut()),
        }
    }

    pub fn response(&self) -> Option<&'static Resp> {
        let ptr = unsafe { self.response.get().read_volatile() };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { &*ptr })
        }
    }
}

#[repr(C)]
pub struct BaseRevision(UnsafeCell<[u64; 3]>);

unsafe impl Sync for BaseRevision {}

impl BaseRevision {
    pub const fn new(revision: u64) -> Self {
        Self(UnsafeCell::new([
            0xf9562b2d5c95a6c8,
            0x6a7b384944536bdc,
            revision,
        ]))
    }

    /// `true` jika bootloader mendukung revisi yang kita minta.
    pub fn is_supported(&self) -> bool {
        unsafe { (*self.0.get())[2] == 0 }
    }

    /// Revisi yang benar-benar dipakai bootloader.
    pub fn loaded(&self) -> u64 {
        unsafe { (*self.0.get())[1] }
    }
}

#[repr(C)]
pub struct FramebufferResponse {
    pub revision: u64,
    pub framebuffer_count: u64,
    pub framebuffers: *const *const Framebuffer,
}

#[repr(C)]
pub struct Framebuffer {
    pub address: *mut u8,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
    pub unused: [u8; 7],
    pub edid_size: u64,
    pub edid: *mut u8,
    pub mode_count: u64,
    pub modes: *const *const u8,
    pub upright_rotation: u64,
}

#[repr(C)]
pub struct MemmapResponse {
    pub revision: u64,
    pub entry_count: u64,
    pub entries: *const *const MemmapEntry,
}

#[repr(C)]
pub struct MemmapEntry {
    pub base: u64,
    pub length: u64,
    pub entry_type: u64,
}

pub mod memmap_type {
    pub const USABLE: u64 = 0;
    pub const RESERVED: u64 = 1;
    pub const ACPI_RECLAIMABLE: u64 = 2;
    pub const ACPI_NVS: u64 = 3;
    pub const BAD_MEMORY: u64 = 4;
    pub const BOOTLOADER_RECLAIMABLE: u64 = 5;
    pub const EXECUTABLE_AND_MODULES: u64 = 6;
    pub const FRAMEBUFFER: u64 = 7;
    pub const RESERVED_MAPPED: u64 = 8;

    pub fn name(t: u64) -> &'static str {
        match t {
            USABLE => "usable",
            RESERVED => "reserved",
            ACPI_RECLAIMABLE => "acpi-reclaimable",
            ACPI_NVS => "acpi-nvs",
            BAD_MEMORY => "bad",
            BOOTLOADER_RECLAIMABLE => "bootloader",
            EXECUTABLE_AND_MODULES => "kernel",
            FRAMEBUFFER => "framebuffer",
            RESERVED_MAPPED => "reserved-mapped",
            _ => "unknown",
        }
    }
}

#[repr(C)]
pub struct HhdmResponse {
    pub revision: u64,
    pub offset: u64,
}

#[repr(C)]
pub struct StackSizeResponse {
    pub revision: u64,
}

#[repr(C)]
pub struct StackSizeRequest {
    id: [u64; 4],
    revision: u64,
    response: UnsafeCell<*mut StackSizeResponse>,
    pub stack_size: u64,
}

unsafe impl Sync for StackSizeRequest {}

impl StackSizeRequest {
    pub const fn new(id_lo: u64, id_hi: u64, stack_size: u64) -> Self {
        Self {
            id: [COMMON_MAGIC[0], COMMON_MAGIC[1], id_lo, id_hi],
            revision: 0,
            response: UnsafeCell::new(core::ptr::null_mut()),
            stack_size,
        }
    }
}

// ---------------------------------------------------------------- statics ---

#[used]
#[link_section = ".limine_reqs"]
static BASE_REVISION: BaseRevision = BaseRevision::new(5);

#[used]
#[link_section = ".limine_reqs_start"]
static REQUESTS_START: [u64; 4] = [
    0xf6b8f4b39de7d1ae,
    0xfab91a6940fcb9cf,
    0x785c6ed015d3e316,
    0x181e920a7852b9d9,
];

#[used]
#[link_section = ".limine_reqs"]
static FRAMEBUFFER_REQUEST: Request<FramebufferResponse> =
    Request::new(0x9d5827dcd881dd75, 0xa3148604f6fab11b);

#[used]
#[link_section = ".limine_reqs"]
static MEMMAP_REQUEST: Request<MemmapResponse> =
    Request::new(0x67cf3d9d378a806f, 0xe304acdfc50c3c62);

#[used]
#[link_section = ".limine_reqs"]
static HHDM_REQUEST: Request<HhdmResponse> =
    Request::new(0x48dcf1cb8ad2b852, 0x63984e959a98244b);

#[used]
#[link_section = ".limine_reqs"]
static STACK_SIZE_REQUEST: StackSizeRequest =
    StackSizeRequest::new(0x224ef0460a8e8926, 0xe1cb0fc25f46ea3d, 256 * 1024);

#[used]
#[link_section = ".limine_reqs_end"]
static REQUESTS_END: [u64; 2] = [0xadc0e0531bb10d03, 0x9572709f31764c62];

/// Membuat statics di atas dianggap "dipakai" oleh linker walaupun isinya
/// hanya dibaca bootloader, sehingga LTO tidak membuangnya.
pub fn keep_alive() {
    let _ = (
        &BASE_REVISION,
        &REQUESTS_START,
        &FRAMEBUFFER_REQUEST,
        &MEMMAP_REQUEST,
        &HHDM_REQUEST,
        &STACK_SIZE_REQUEST,
        &REQUESTS_END,
    );
}

// -------------------------------------------------------------- accessors ---

pub fn base_revision() -> &'static BaseRevision {
    &BASE_REVISION
}

pub fn framebuffer() -> Option<&'static Framebuffer> {
    let response = FRAMEBUFFER_REQUEST.response()?;
    if response.framebuffer_count == 0 || response.framebuffers.is_null() {
        return None;
    }
    let first = unsafe { *response.framebuffers };
    if first.is_null() {
        None
    } else {
        Some(unsafe { &*first })
    }
}

pub fn memmap() -> Option<&'static MemmapResponse> {
    MEMMAP_REQUEST.response()
}

pub fn hhdm_offset() -> u64 {
    HHDM_REQUEST.response().map(|r| r.offset).unwrap_or(0)
}

/// Konversi alamat fisik ke virtual lewat Higher Half Direct Map.
pub fn phys_to_virt(phys: u64) -> u64 {
    phys + hhdm_offset()
}
