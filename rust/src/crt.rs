//! Bridges to the game's own routines that the Rust versions still call (CRT and SI utilities).

/// The game's standard error message (SI's "assert"), in the same call sequence as the original:
///   _splitpath(source, 0, 0, name, ext); version(); sprintf(0xae24d0, "v%s %s.%s %d", version, name, ext, line);
///   box("Error", 0xae24d0, 0); [0xb67a34] = 0.
/// `source` is the address of the .cpp path string in the exe.
pub unsafe fn error_box(source: u32, line: u32) {
    let splitpath: unsafe extern "C" fn(u32, u32, u32, *mut u8, *mut u8) = core::mem::transmute(0x944cffu32 as usize);
    let version: unsafe extern "C" fn() -> u32 = core::mem::transmute(0x90d130u32 as usize);
    let sprintf: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(0x944c9fu32 as usize);
    let message_box: unsafe extern "C" fn(u32, u32, u32) -> i32 = core::mem::transmute(0x5e8290u32 as usize);
    let (mut name, mut ext) = ([0u8; 0x100], [0u8; 0x100]);
    splitpath(source, 0, 0, name.as_mut_ptr(), ext.as_mut_ptr());
    let v = version();
    sprintf(0xae24d0, 0x9870e8, v, name.as_ptr(), ext.as_ptr(), line);
    message_box(0x9870e0, 0xae24d0, 0);
    *(0xb67a34 as *mut u32) = 0;
}

/// The game CRT's atexit (used by the initialization of C++ local static variables).
pub unsafe fn atexit(f: u32) {
    let g: unsafe extern "C" fn(u32) -> i32 = core::mem::transmute(0x94627au32 as usize);
    g(f);
}
