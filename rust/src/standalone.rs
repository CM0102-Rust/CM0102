//! The standalone exe's side of the core (docs/EXE_INDEPENDENTE.en.md): the same routines, installed in an address
//! space that has no original code.
//!
//! The `exe/` crate fills the original image's range (0x400000.., a section of its own image) itself: the `.rdata`/`.data`
//! values written as Rust code, `.bss` zeroed, the import table filled, and every byte of `.text` an `int3`. Then it
//! calls [`install`]: each hooked routine gets its `jmp` at its original address, as in the DLL, so every `FN_*` call,
//! every vtable and every function pointer stored in the data still lands on the Rust copy. What is not ported is an
//! `int3`: the exe stops with the address instead of running garbage. The `original_fn` fallbacks (a Rust routine
//! that hands a rare branch back to the original) get a stub that stops the same way, naming the routine.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static HOOKS: AtomicU32 = AtomicU32::new(0);
/// The original's import directory: the PE header at 0x400000 is the standalone exe's own, not the original's.
static IMPORT_DIRECTORY: AtomicU32 = AtomicU32::new(0);

/// Base of the original image (fixed: the data and the calls use its virtual addresses).
pub const IMAGE_BASE: u32 = 0x40_0000;

/// True inside the standalone exe (set by [`install`] before the first hook).
pub fn active() -> bool {
    ACTIVE.load(Relaxed)
}

/// Where the exe reports a stop; set by the exe (message box, log). Arguments: the address, and true when it is the
/// `original_fn` fallback of a hooked routine rather than an unported routine.
static mut REPORT: Option<unsafe fn(u32, bool) -> !> = None;

/// The simulation's per-routine clock for the exe's ports (`pump_messages` in exe/src/main_loop.rs).
pub use crate::simulation::clock_as;

/// The original's import directory (absolute address), for `iat_hooks`.
pub fn import_directory() -> u32 {
    IMPORT_DIRECTORY.load(Relaxed)
}

/// Installs the hooks over the mapped image. `report` is called when the game reaches code that is not ported;
/// `import_directory` is the address of the original's import directory (with its import table already filled).
pub unsafe fn install(report: unsafe fn(u32, bool) -> !, import_directory: u32) {
    REPORT = Some(report);
    IMPORT_DIRECTORY.store(import_directory, Relaxed);
    ACTIVE.store(true, Relaxed);
    crate::conteiner::BEYOND_4GB.store(true, Relaxed);
    crate::iat_hooks::install_early();
    crate::detours::install_standalone();
    install_exe_only();
    #[cfg(target_arch = "x86_64")]
    {
        // the two routines whose arguments are a list: their 64-bit entries (variadic_x64.rs)
        hook(0x66f4e0, crate::variadic_x64::langlib_sprintf as *const () as u32);
        hook(0x5ed070, crate::variadic_x64::gui_add_text_area as *const () as u32);
    }
    crate::registro::linha(&format!("standalone: {} routines hooked to Rust at their original addresses", HOOKS.load(Relaxed)));
}

/// Hooks `target` at `address` in the standalone exe (the exe's own routines: the ones outside the DLL's detours).
pub unsafe fn hook(address: u32, target: u32) {
    crate::detours::hook_plain(&format!("exe {:#x}", address), &crate::detours::Prologue { address, bytes: &[] }, target);
}

/// The stop for an unported routine, called by the exe's exception handler on an `int3` inside `.text`.
pub unsafe fn stop(address: u32, fallback: bool) -> ! {
    match REPORT {
        Some(f) => f(address, fallback),
        None => std::process::abort(),
    }
}

unsafe extern "C" fn fallback_called(address: u32) -> ! {
    stop(address, true)
}

/// The trampoline of a hooked routine in the standalone exe: `push address; call fallback_called` (there is no
/// original to run). 16 bytes of executable memory from the detours' blocks.
pub unsafe fn fallback_stub(address: u32, code: *mut u8) {
    HOOKS.fetch_add(1, Relaxed);
    *code = 0x68;
    core::ptr::write_unaligned(code.add(1) as *mut u32, address as u32);
    *code.add(5) = 0xe8;
    let rel = (fallback_called as *const () as u32).wrapping_sub(code as u32 + 10);
    core::ptr::write_unaligned(code.add(6) as *mut u32, rel as u32);
    *code.add(10) = 0xcc;
}

/// The game's routines that only the standalone exe hooks: in the DLL they stay with the original (no proof there, or
/// pass-through gates for the comparisons' tape).
unsafe fn install_exe_only() {
    use crate::motor::*;
    // diagnosis (CM_EXE_SEM = addresses, comma separated): leave those to the exploration's original code; out of the
    // environment before the C runtime copies it to the heap
    let skip: Vec<u32> = std::env::var("CM_EXE_SEM").unwrap_or_default().split(',')
        .filter_map(|a| u32::from_str_radix(a.trim().trim_start_matches("0x"), 16).ok()).collect();
    std::env::remove_var("CM_EXE_SEM");
    let hook = |address: u32, target: u32| {
        if skip.contains(&address) {
            crate::registro::linha(&format!("standalone: {:#x} left out (CM_EXE_SEM)", address));
        } else {
            hook(address, target);
        }
    };
    hook(0x5cc6b0, game_run as *const () as u32); // the game's entry and its day loop (the DLL leaves them: never returns)
    hook(0x5cccd0, game_main_day_loop as *const () as u32);
    hook(0x68cfc0, llist_node_construct as *const () as u32); // the DLL leaves them to the original (a pass-through port for the tape)
    hook(0x68d0d0, llist_add_tail as *const () as u32);
    hook(0x6d6f70, match_events_add_event as *const () as u32); // the DLL leaves these three to the original (gates only)
    hook(0x867700, staff_contract_apply_event_flags as *const () as u32);
    hook(0x7c3a40, player_stats_get_apps_for_club as *const () as u32);
    hook(0x602174, width_in_800_layout as *const () as u32); // the 1080 exe's stub (called only in the 1080 mode)
}
