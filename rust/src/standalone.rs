//! The standalone exe's side of the core (docs/EXE_INDEPENDENTE.en.md): the same routines, installed in an address
//! space that has no original code.
//!
//! The `exe/` crate fills the original image's range (0x400000.., a section of its own image) itself: the `.rdata`/`.data`
//! values written as Rust code, `.bss` zeroed, the import table filled, and every byte of `.text` an `int3`. Then it
//! calls [`install`]: each hooked routine gets its `jmp` at its original address, as in the DLL, so every `FN_*` call,
//! every vtable and every function pointer stored in the data still lands on the Rust copy. What is not ported is an
//! `int3`: the exe stops with the address instead of running garbage. The `original_fn` fallbacks (a Rust routine
//! that hands a rare branch back to the original) get a stub that stops the same way, naming the routine.

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static HOOKS: AtomicUsize = AtomicUsize::new(0);
/// The original's import directory: the PE header at 0x400000 is the standalone exe's own, not the original's.
static IMPORT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

/// Base of the original image (fixed: the data and the calls use its virtual addresses).
pub const IMAGE_BASE: usize = 0x40_0000;

/// True inside the standalone exe (set by [`install`] before the first hook).
pub fn active() -> bool {
    ACTIVE.load(Relaxed)
}

/// Where the exe reports a stop; set by the exe (message box, log). Arguments: the address, and true when it is the
/// `original_fn` fallback of a hooked routine rather than an unported routine.
static mut REPORT: Option<unsafe fn(usize, bool) -> !> = None;

/// The original's import directory (absolute address), for `iat_hooks`.
pub fn import_directory() -> usize {
    IMPORT_DIRECTORY.load(Relaxed)
}

/// Installs the hooks over the mapped image. `report` is called when the game reaches code that is not ported;
/// `import_directory` is the address of the original's import directory (with its import table already filled).
pub unsafe fn install(report: unsafe fn(usize, bool) -> !, import_directory: usize) {
    REPORT = Some(report);
    IMPORT_DIRECTORY.store(import_directory, Relaxed);
    ACTIVE.store(true, Relaxed);
    crate::iat_hooks::install_early();
    crate::detours::install_standalone();
    install_exe_only();
    crate::registro::linha(&format!("standalone: {} routines hooked to Rust at their original addresses", HOOKS.load(Relaxed)));
}

/// Hooks `target` at `address` in the standalone exe (the exe's own routines: the ones outside the DLL's detours).
pub unsafe fn hook(address: usize, target: usize) {
    crate::detours::hook_plain(&format!("exe {:#x}", address), &crate::detours::Prologue { address, bytes: &[] }, target);
}

/// The stop for an unported routine, called by the exe's exception handler on an `int3` inside `.text`.
pub unsafe fn stop(address: usize, fallback: bool) -> ! {
    match REPORT {
        Some(f) => f(address, fallback),
        None => std::process::abort(),
    }
}

unsafe extern "C" fn fallback_called(address: usize) -> ! {
    stop(address, true)
}

/// The trampoline of a hooked routine in the standalone exe: `push address; call fallback_called` (there is no
/// original to run). 16 bytes of executable memory from the detours' blocks.
pub unsafe fn fallback_stub(address: usize, code: *mut u8) {
    HOOKS.fetch_add(1, Relaxed);
    *code = 0x68;
    core::ptr::write_unaligned(code.add(1) as *mut u32, address as u32);
    *code.add(5) = 0xe8;
    let rel = (fallback_called as *const () as usize).wrapping_sub(code as usize + 10);
    core::ptr::write_unaligned(code.add(6) as *mut u32, rel as u32);
    *code.add(10) = 0xcc;
}

/// The game's routines that only the standalone exe hooks: in the DLL they stay with the original (hooked, the
/// database load would run on the private stack and its caller read stack leftovers; the others have no proof there).
unsafe fn install_exe_only() {
    use crate::motor::*;
    hook(0x524d50, load_database_from_files as *const () as usize);
    hook(0x528080, database_free_all_tables as *const () as usize);
}
