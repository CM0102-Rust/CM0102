//! The Windows functions of the original's import table in the 64-bit build.
//!
//! The game's code keeps every address, handle and size in 4 bytes and lays Windows' structures out as 32-bit Windows
//! has them. What the game sees stays below 4 GB (exe/build.rs), so 4 bytes hold any of its addresses, and memory that
//! Windows would give above that is refused as if there were no more. What is left to do is here: each import gets a stub
//! that widens its arguments to 8 bytes (zeros above an address; the sign for the handles just below 4 GB, as -1), and the functions whose structures have another layout get a version of ours that
//! translates it.

use core::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;

use crate::registro::linha;

/// The number of arguments of each import (from the 32-bit import libraries: `_name@bytes`).
const ARGUMENTS: &[(&str, u8)] = &[
    ("SetEnvironmentVariableA", 2), ("CompareStringW", 6), ("CompareStringA", 6), ("CreateProcessA", 10),
    ("WaitForSingleObject", 2), ("GetExitCodeProcess", 2), ("CreateFileA", 7), ("FlushFileBuffers", 1),
    ("SetStdHandle", 2), ("IsBadCodePtr", 1), ("IsBadReadPtr", 2), ("SetUnhandledExceptionFilter", 1),
    ("SetEndOfFile", 1), ("GetStringTypeA", 5), ("CreateMutexA", 3), ("GetEnvironmentStrings", 0),
    ("FreeEnvironmentStringsW", 1), ("FreeEnvironmentStringsA", 1), ("UnhandledExceptionFilter", 1),
    ("GetFileType", 1), ("GetStdHandle", 1), ("SetHandleCount", 1), ("SetFilePointer", 4), ("LCMapStringW", 6),
    ("LCMapStringA", 6), ("MultiByteToWideChar", 6), ("GetDiskFreeSpaceA", 5), ("LoadLibraryA", 1),
    ("GetProcAddress", 2), ("FreeLibrary", 1), ("GetSystemInfo", 1), ("GlobalMemoryStatus", 1),
    ("GetVersionExA", 1), ("GetCommandLineA", 0), ("GetStringTypeW", 4), ("WinExec", 2),
    ("WideCharToMultiByte", 8), ("HeapSize", 3), ("WriteFile", 5), ("ReadFile", 5), ("GetLastError", 0),
    ("CloseHandle", 1), ("GlobalAlloc", 2), ("GlobalFree", 1), ("GetLogicalDriveStringsA", 2),
    ("GetEnvironmentStringsW", 0), ("GetDriveTypeA", 1), ("IsBadWritePtr", 2), ("VirtualAlloc", 4),
    ("VirtualFree", 3), ("HeapCreate", 3), ("HeapDestroy", 1), ("GetEnvironmentVariableA", 3),
    ("GetModuleFileNameA", 3), ("GetOEMCP", 0), ("GetACP", 0), ("GetCPInfo", 2), ("GetVersion", 0),
    ("RaiseException", 4), ("GetStartupInfoA", 1), ("GetModuleHandleA", 1), ("GetFileAttributesA", 1),
    ("SetCurrentDirectoryA", 1), ("GetSystemTimeAsFileTime", 1), ("GetLocalTime", 1), ("GetSystemTime", 1),
    ("GetTimeZoneInformation", 1), ("HeapAlloc", 3), ("RtlUnwind", 4), ("HeapFree", 3), ("HeapReAlloc", 4),
    ("ExitProcess", 1), ("TerminateProcess", 2), ("GetCurrentProcess", 0), ("MoveFileA", 2),
    ("CreateDirectoryA", 2), ("DeleteFileA", 1), ("FindFirstFileA", 2), ("FindNextFileA", 2), ("FindClose", 1),
    ("FileTimeToSystemTime", 2), ("FileTimeToLocalFileTime", 2), ("GetCurrentDirectoryA", 2),
    ("GetFullPathNameA", 4), ("ChangeDisplaySettingsA", 2), ("UpdateWindow", 1), ("CreateWindowExA", 12),
    ("GetWindowRect", 2), ("GetDesktopWindow", 0), ("GetSystemMetrics", 1), ("RegisterClassA", 1),
    ("LoadIconA", 2), ("SetCursor", 1), ("ShowCursor", 1), ("LoadCursorA", 2), ("GetCursor", 0),
    ("DestroyWindow", 1), ("DestroyCursor", 1), ("MessageBoxA", 4), ("GetKeyboardLayout", 1),
    ("DispatchMessageA", 1), ("TranslateMessage", 1), ("GetMessageA", 4), ("MoveWindow", 6), ("SetWindowLongA", 3),
    ("PeekMessageA", 5), ("DefWindowProcA", 4), ("BeginPaint", 2), ("EndPaint", 2), ("CloseWindow", 1),
    ("ShowWindow", 2), ("GetDeviceCaps", 2), ("CreateFontA", 14), ("GetTextMetricsA", 2), ("EndPage", 1),
    ("StartPage", 1), ("SelectObject", 2), ("TextOutA", 5), ("DeleteObject", 1), ("EndDoc", 1), ("StartDocA", 2),
    ("EnumPrintersA", 7), ("PrintDlgA", 1), ("RegOpenKeyExA", 5), ("RegQueryValueExA", 6), ("DirectDrawCreate", 3),
    ("gethostname", 2), ("WSAStartup", 2), ("WSACleanup", 0), ("closesocket", 1), ("accept", 3),
    ("gethostbyaddr", 3), ("WSAGetLastError", 0), ("send", 4), ("recv", 4), ("sendto", 6), ("recvfrom", 6),
    ("listen", 2), ("bind", 3), ("ioctlsocket", 3), ("connect", 3), ("setsockopt", 5), ("socket", 3), ("htons", 1),
    ("#1", 3),
];

/// The functions of WSOCK32.dll by number (the game imports them that way).
const SOCKETS: &[(u32, &str)] = &[
    (1, "accept"), (2, "bind"), (3, "closesocket"), (4, "connect"), (9, "htons"), (12, "ioctlsocket"),
    (13, "listen"), (16, "recv"), (17, "recvfrom"), (19, "send"), (20, "sendto"), (21, "setsockopt"),
    (23, "socket"), (51, "gethostbyaddr"), (57, "gethostname"), (111, "WSAGetLastError"), (115, "WSAStartup"),
    (116, "WSACleanup"),
];

#[link(name = "kernel32")]
extern "system" {
    fn GetProcAddress(module: usize, name: usize) -> usize;
    fn LoadLibraryA(name: usize) -> usize;
    fn FreeLibrary(module: usize) -> i32;
    fn GetModuleHandleA(name: usize) -> usize;
    fn HeapAlloc(heap: usize, flags: u32, n: usize) -> usize;
    fn HeapReAlloc(heap: usize, flags: u32, p: usize, n: usize) -> usize;
    fn HeapSize(heap: usize, flags: u32, p: usize) -> usize;
    fn HeapFree(heap: usize, flags: u32, p: usize) -> i32;
    fn GlobalAlloc(flags: u32, n: usize) -> usize;
    fn GlobalFree(p: usize) -> usize;
    fn VirtualAlloc(at: usize, n: usize, kind: u32, protection: u32) -> usize;
    fn VirtualFree(at: usize, n: usize, kind: u32) -> i32;
    fn GetCommandLineA() -> usize;
    fn GetEnvironmentStringsA() -> usize;
    fn GetEnvironmentStringsW() -> usize;
    fn CreateProcessA(app: isize, line: isize, pa: isize, ta: isize, inherit: i32, flags: u32, env: isize, dir: isize, si: *mut c_void, pi: *mut c_void) -> i32;
    fn GetStartupInfoA(si: *mut c_void);
    fn GetSystemInfo(si: *mut c_void);
    fn CreateFileA(path: isize, access: u32, share: u32, security: *const c_void, create: u32, attributes: u32, template: isize) -> isize;
}
#[link(name = "ws2_32")]
extern "system" {
    fn WSAStartup(version: u16, data: *mut c_void) -> i32;
    fn gethostbyaddr(address: *const c_void, len: i32, kind: i32) -> *const HostEnt;
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassA(class: *const c_void) -> u16;
    fn PeekMessageA(msg: *mut Msg, hwnd: isize, min: u32, max: u32, remove: u32) -> i32;
    fn GetMessageA(msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageA(msg: *const Msg) -> isize;
    fn BeginPaint(hwnd: isize, ps: *mut c_void) -> isize;
    fn EndPaint(hwnd: isize, ps: *const c_void) -> i32;
    fn DefWindowProcA(hwnd: isize, msg: u32, wparam: isize, lparam: isize) -> isize;
    fn SetWindowLongPtrA(hwnd: isize, index: i32, value: isize) -> isize;
}
#[link(name = "gdi32")]
extern "system" {
    fn StartDocA(hdc: isize, info: *const c_void) -> i32;
}

unsafe fn rd(a: u32) -> u32 {
    core::ptr::read_unaligned(a as *const u32)
}

unsafe fn wr(a: u32, v: u32) {
    core::ptr::write_unaligned(a as *mut u32, v);
}

/// MSG as 64-bit Windows has it.
#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: isize,
    message: u32,
    wparam: isize,
    lparam: isize,
    time: u32,
    x: i32,
    y: i32,
}

/// The game's MSG: hwnd, message, wParam, lParam, time, x, y (7 dwords).
unsafe fn store_msg(at: u32, m: &Msg) {
    for (k, v) in [m.hwnd as u32, m.message, m.wparam as u32, m.lparam as u32, m.time, m.x as u32, m.y as u32].into_iter().enumerate() {
        wr(at + 4 * k as u32, v);
    }
}

unsafe fn load_msg(at: u32) -> Msg {
    let w = |k: u32| rd(at + 4 * k);
    Msg { hwnd: w(0) as i32 as isize, message: w(1), wparam: w(2) as i32 as isize, lparam: w(3) as i32 as isize, time: w(4), x: w(5) as i32, y: w(6) as i32 }
}

unsafe extern "system" fn peek_message(msg: u32, hwnd: i32, min: u32, max: u32, remove: u32) -> i32 {
    let mut m = Msg::default();
    let r = PeekMessageA(&mut m, hwnd as isize, min, max, remove);
    if r != 0 {
        store_msg(msg, &m);
    }
    r
}

unsafe extern "system" fn get_message(msg: u32, hwnd: i32, min: u32, max: u32) -> i32 {
    let mut m = Msg::default();
    let r = GetMessageA(&mut m, hwnd as isize, min, max);
    store_msg(msg, &m);
    r
}

unsafe extern "system" fn translate_message(msg: u32) -> i32 {
    TranslateMessage(&load_msg(msg))
}

unsafe extern "system" fn dispatch_message(msg: u32) -> i32 {
    DispatchMessageA(&load_msg(msg)) as i32
}

/// The game's window procedure, as registered (its address in the original).
static WINDOW_PROC: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn window_proc(hwnd: isize, msg: u32, wparam: isize, lparam: isize) -> isize {
    let f: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = core::mem::transmute(WINDOW_PROC.load(Relaxed) as usize);
    // Windows may send addresses above 4 GB: the message is kept whole for the `DefWindowProcA` the game passes it on to
    let before = MESSAGE.replace(Some((hwnd, msg, wparam, lparam, None)));
    let r = f(hwnd as u32, msg, wparam as u32, lparam as u32) as isize;
    let whole = MESSAGE.replace(before);
    whole.and_then(|m| m.4).unwrap_or(r)
}

/// A message to the game's window: window, number, the two parameters, and what `DefWindowProcA` answered it.
type Message = (isize, u32, isize, isize, Option<isize>);
thread_local!(static MESSAGE: core::cell::Cell<Option<Message>> = const { core::cell::Cell::new(None) });

unsafe extern "system" fn def_window_proc(hwnd: i32, msg: u32, wparam: u32, lparam: u32) -> i32 {
    match MESSAGE.get() {
        Some((h, m, w, l, _)) if m == msg && w as u32 == wparam && l as u32 == lparam && h as i32 == hwnd => {
            let r = DefWindowProcA(h, m, w, l);
            MESSAGE.set(Some((h, m, w, l, Some(r))));
            r as i32
        }
        _ => DefWindowProcA(hwnd as isize, msg, wparam as i32 as isize, lparam as i32 as isize) as i32,
    }
}

/// WNDCLASSA: style, procedure, two extra sizes, instance, icon, cursor, brush, menu, name.
unsafe extern "system" fn register_class(class: u32) -> u16 {
    let w = |k: u32| rd(class + 4 * k);
    WINDOW_PROC.store(w(1), Relaxed);
    let wide = |k: u32| w(k) as i32 as i64 as u64;
    let c: [u64; 9] = [w(0) as u64, window_proc as *const () as u64, w(2) as u64 | (w(3) as u64) << 32, wide(4), wide(5), wide(6), wide(7), w(8) as u64, w(9) as u64];
    RegisterClassA(c.as_ptr() as *const c_void)
}

unsafe extern "system" fn set_window_long(hwnd: i32, index: i32, value: i32) -> i32 {
    SetWindowLongPtrA(hwnd as isize, index, value as isize) as i32
}

/// PAINTSTRUCT: the device context has 8 bytes, the rest (60 bytes) is the same.
unsafe extern "system" fn begin_paint(hwnd: i32, ps: u32) -> i32 {
    let mut p = [0u32; 18];
    let dc = BeginPaint(hwnd as isize, p.as_mut_ptr() as *mut c_void);
    wr(ps, p[0]);
    core::ptr::copy_nonoverlapping(p.as_ptr().add(2), (ps + 4) as *mut u32, 15);
    dc as i32
}

unsafe extern "system" fn end_paint(hwnd: i32, ps: u32) -> i32 {
    let mut p = [0u32; 18];
    p[0] = rd(ps);
    p[1] = (rd(ps) as i32 >> 31) as u32;
    core::ptr::copy_nonoverlapping((ps + 4) as *const u32, p.as_mut_ptr().add(2), 15);
    EndPaint(hwnd as isize, p.as_ptr() as *const c_void)
}

/// STARTUPINFOA: cb, three texts, eight dwords, two words, a pointer and three handles (17 dwords in 32 bits).
unsafe extern "system" fn get_startup_info(si: u32) {
    let mut s = [0u64; 13];
    GetStartupInfoA(s.as_mut_ptr() as *mut c_void);
    wr(si, 68);
    for k in 1..4 {
        wr(si + 4 * k, s[k as usize] as u32);
    }
    core::ptr::copy_nonoverlapping(s.as_ptr().add(4) as *const u32, (si + 16) as *mut u32, 9);
    for k in 0..4 {
        wr(si + 52 + 4 * k, s[9 + k as usize] as u32);
    }
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn create_process(app: u32, line: u32, _pa: u32, _ta: u32, inherit: i32, flags: u32, env: u32, dir: u32, si: u32, pi: u32) -> i32 {
    let mut s = [0u64; 13];
    s[0] = 104;
    for k in 1..4 {
        s[k as usize] = rd(si + 4 * k) as u64;
    }
    core::ptr::copy_nonoverlapping((si + 16) as *const u32, s.as_mut_ptr().add(4) as *mut u32, 9);
    for k in 0..4 {
        s[9 + k as usize] = rd(si + 52 + 4 * k) as i32 as i64 as u64;
    }
    let mut p = [0u64; 3]; // the two handles, then the two ids
    let r = CreateProcessA(app as isize, line as isize, 0, 0, inherit, flags, env as isize, dir as isize, s.as_mut_ptr() as *mut c_void, p.as_mut_ptr() as *mut c_void);
    for (k, v) in [p[0] as u32, p[1] as u32, p[2] as u32, (p[2] >> 32) as u32].into_iter().enumerate() {
        wr(pi + 4 * k as u32, v);
    }
    r
}

/// SECURITY_ATTRIBUTES: the length, the descriptor (null in the C runtime's calls), whether a child inherits the handle.
unsafe extern "system" fn create_file(path: u32, access: u32, share: u32, security: u32, create: u32, attributes: u32, template: i32) -> i32 {
    let s: [u64; 3] = if security == 0 { [0; 3] } else { [24, rd(security + 4) as u64, rd(security + 8) as u64] };
    let s = if security == 0 { core::ptr::null() } else { s.as_ptr() as *const c_void };
    CreateFileA(path as isize, access, share, s, create, attributes, template as isize) as i32
}

/// WSADATA: the two versions, then (32 bits) the two texts, the two limits and the vendor's data; in 64 bits the texts
/// come last.
unsafe extern "system" fn wsa_startup(version: u32, data: u32) -> i32 {
    let mut d = [0u64; 51];
    let r = WSAStartup(version as u16, d.as_mut_ptr() as *mut c_void);
    let from = d.as_ptr() as *const u8;
    let to = data as *mut u8;
    core::ptr::copy_nonoverlapping(from, to, 4);
    core::ptr::copy_nonoverlapping(from.add(16), to.add(4), 257 + 129);
    core::ptr::copy_nonoverlapping(from.add(4), to.add(390), 4);
    wr(data + 396, 0);
    r
}

#[repr(C)]
struct HostEnt {
    name: usize,
    aliases: usize,
    kind: i16,
    length: i16,
    addresses: *const usize,
}

/// HOSTENT with the lists the game reads: the name and the first addresses.
unsafe extern "system" fn get_host_by_addr(address: u32, len: i32, kind: i32) -> u32 {
    static mut HOST: [u32; 16] = [0; 16];
    let h = gethostbyaddr(address as *const c_void, len, kind);
    if h.is_null() {
        return 0;
    }
    let at = core::ptr::addr_of_mut!(HOST) as u32;
    let list = at + 20;
    core::ptr::write_bytes(at as *mut u32, 0, 16);
    let mut n = 0;
    while n < 10 && *(*h).addresses.add(n) != 0 {
        wr(list + 4 * n as u32, *(*h).addresses.add(n) as u32);
        n += 1;
    }
    wr(at, (*h).name as u32);
    wr(at + 4, at + 60); // no aliases: an empty list
    wr(at + 8, (*h).kind as u16 as u32 | ((*h).length as u16 as u32) << 16);
    wr(at + 12, list);
    at
}

/// SYSTEM_INFO: the two addresses and the processor mask have 8 bytes.
unsafe extern "system" fn get_system_info(si: u32) {
    let mut s = [0u64; 6];
    GetSystemInfo(s.as_mut_ptr() as *mut c_void);
    let out = [s[0] as u32, (s[0] >> 32) as u32, s[1] as u32, s[2] as u32, s[3] as u32, s[4] as u32, (s[4] >> 32) as u32, s[5] as u32, (s[5] >> 32) as u32];
    core::ptr::copy_nonoverlapping(out.as_ptr(), si as *mut u32, 9);
    wr(si + 24, 586); // the processor as a 32-bit program sees it
}

/// MEMORYSTATUS with the sizes cut to 2 GB, as Windows answers a 32-bit program.
unsafe extern "system" fn global_memory_status(ms: u32) {
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatus(ms: *mut c_void);
    }
    let mut m = [0u64; 7];
    GlobalMemoryStatus(m.as_mut_ptr() as *mut c_void);
    wr(ms, 32);
    wr(ms + 4, (m[0] >> 32) as u32); // the load, after the length
    for k in 1..7u32 {
        wr(ms + 4 + 4 * k, m[k as usize].min(0x7fff_ffff) as u32);
    }
}

/// A function asked for by name may be above 4 GB (kernel32 forwards many to ntdll): the game gets a stub.
unsafe extern "system" fn get_proc_address(module: u32, name: u32) -> u32 {
    let f = GetProcAddress(module_of(module), name as usize);
    if f >> 32 == 0 {
        return f as u32;
    }
    stub(4, f)
}

/// The libraries above 4 GB the game asked for: it gets a number of ours instead (`MODULE` + the place here).
static MODULES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
const MODULE: u32 = 0xffee_0000; // above any memory of the game, below the handles read as negative

fn number_of(module: usize) -> u32 {
    if module >> 32 == 0 {
        return module as u32;
    }
    let mut m = MODULES.lock().unwrap_or_else(|e| e.into_inner());
    let k = m.iter().position(|&x| x == module).unwrap_or_else(|| { m.push(module); m.len() - 1 });
    MODULE + k as u32
}

fn module_of(number: u32) -> usize {
    let m = MODULES.lock().unwrap_or_else(|e| e.into_inner());
    number.checked_sub(MODULE).and_then(|k| m.get(k as usize).copied()).unwrap_or(number as usize)
}

unsafe extern "system" fn load_library(name: u32) -> u32 {
    number_of(LoadLibraryA(name as usize))
}

unsafe extern "system" fn free_library(module: u32) -> i32 {
    FreeLibrary(module_of(module))
}

unsafe extern "system" fn get_module_handle(name: u32) -> u32 {
    number_of(GetModuleHandleA(name as usize))
}

/// Memory the game can address, or 0 (given back) when Windows answers above 4 GB: the low 4 GB are full.
fn low(p: usize, n: usize, give_back: impl FnOnce()) -> u32 {
    if (p + n) >> 32 == 0 {
        return p as u32;
    }
    give_back();
    static SAID: AtomicU32 = AtomicU32::new(0);
    if SAID.fetch_add(1, Relaxed) == 0 {
        linha(&format!("x64: the 4 GB the game can address are full (asking for {} bytes)", n));
    }
    0
}

unsafe extern "system" fn heap_alloc(heap: u32, flags: u32, n: u32) -> u32 {
    let p = HeapAlloc(heap as usize, flags, n as usize);
    low(p, n as usize, || { HeapFree(heap as usize, 0, p); })
}

/// In place when it fits; otherwise a new block, so that a refused one leaves the old as it was.
unsafe extern "system" fn heap_realloc(heap: u32, flags: u32, p: u32, n: u32) -> u32 {
    const IN_PLACE_ONLY: u32 = 0x10;
    if HeapReAlloc(heap as usize, flags | IN_PLACE_ONLY, p as usize, n as usize) != 0 {
        return p;
    }
    if flags & IN_PLACE_ONLY != 0 {
        return 0;
    }
    let q = heap_alloc(heap, flags, n);
    if q != 0 {
        core::ptr::copy_nonoverlapping(p as *const u8, q as *mut u8, HeapSize(heap as usize, 0, p as usize).min(n as usize));
        HeapFree(heap as usize, 0, p as usize);
    }
    q
}

unsafe extern "system" fn global_alloc(flags: u32, n: u32) -> u32 {
    let p = GlobalAlloc(flags, n as usize);
    low(p, n as usize, || { GlobalFree(p); })
}

unsafe extern "system" fn virtual_alloc(at: u32, n: u32, kind: u32, protection: u32) -> u32 {
    let p = VirtualAlloc(at as usize, n as usize, kind, protection);
    low(p, n as usize, || { VirtualFree(p, 0, 0x8000); })
}

/// A text of Windows' (it lives as long as the process), copied below 4 GB if it is above.
unsafe fn low_text<T: Copy + Default + PartialEq>(p: usize, ends: usize) -> u32 {
    if p >> 32 == 0 {
        return p as u32;
    }
    let (p, mut n) = (p as *const T, 0);
    while (0..ends).any(|k| *p.add(n + k) != T::default()) {
        n += 1;
    }
    core::slice::from_raw_parts(p, n + ends).to_vec().leak().as_ptr() as u32
}

unsafe extern "system" fn get_command_line() -> u32 {
    low_text::<u8>(GetCommandLineA(), 1)
}

unsafe extern "system" fn get_environment_strings() -> u32 {
    low_text::<u8>(GetEnvironmentStringsA(), 2)
}

unsafe extern "system" fn get_environment_strings_w() -> u32 {
    low_text::<u16>(GetEnvironmentStringsW(), 2)
}

/// A copy of `low_text` is not Windows' to free.
unsafe extern "system" fn free_environment_strings(_p: u32) -> i32 {
    1
}

/// DOCINFOA: size, three texts, flags.
unsafe extern "system" fn start_doc(hdc: i32, info: u32) -> i32 {
    let d: [u64; 5] = [40, rd(info + 4) as u64, rd(info + 8) as u64, rd(info + 12) as u64, rd(info + 16) as u64];
    StartDocA(hdc as isize, d.as_ptr() as *const c_void)
}

/// simplification: no printing in the 64-bit build yet (PRINTDLG and PRINTER_INFO have another layout): the answer of a
/// machine without a printer.
unsafe extern "system" fn print_dialog(_pd: u32) -> i32 {
    linha("x64: PrintDlgA: printing is not in the 64-bit build yet");
    0
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn enum_printers(_f: u32, _n: u32, _l: u32, _p: u32, _s: u32, needed: u32, returned: u32) -> i32 {
    wr(needed, 0);
    wr(returned, 0);
    1
}

/// The functions with a version of ours.
fn ours(name: &str) -> Option<usize> {
    Some(match name {
        "PeekMessageA" => peek_message as *const () as usize,
        "GetMessageA" => get_message as *const () as usize,
        "TranslateMessage" => translate_message as *const () as usize,
        "DispatchMessageA" => dispatch_message as *const () as usize,
        "RegisterClassA" => register_class as *const () as usize,
        "SetWindowLongA" => set_window_long as *const () as usize,
        "BeginPaint" => begin_paint as *const () as usize,
        "EndPaint" => end_paint as *const () as usize,
        "GetStartupInfoA" => get_startup_info as *const () as usize,
        "CreateProcessA" => create_process as *const () as usize,
        "CreateFileA" => create_file as *const () as usize,
        "WSAStartup" => wsa_startup as *const () as usize,
        "gethostbyaddr" => get_host_by_addr as *const () as usize,
        "GetSystemInfo" => get_system_info as *const () as usize,
        "GlobalMemoryStatus" => global_memory_status as *const () as usize,
        "LoadLibraryA" => load_library as *const () as usize,
        "FreeLibrary" => free_library as *const () as usize,
        "GetModuleHandleA" => get_module_handle as *const () as usize,
        "HeapAlloc" => heap_alloc as *const () as usize,
        "HeapReAlloc" => heap_realloc as *const () as usize,
        "GlobalAlloc" => global_alloc as *const () as usize,
        "VirtualAlloc" => virtual_alloc as *const () as usize,
        "GetCommandLineA" => get_command_line as *const () as usize,
        "GetEnvironmentStrings" => get_environment_strings as *const () as usize,
        "GetEnvironmentStringsW" => get_environment_strings_w as *const () as usize,
        "FreeEnvironmentStringsA" | "FreeEnvironmentStringsW" => free_environment_strings as *const () as usize,
        "DefWindowProcA" => def_window_proc as *const () as usize,
        "GetProcAddress" => get_proc_address as *const () as usize,
        "StartDocA" => start_doc as *const () as usize,
        "PrintDlgA" => print_dialog as *const () as usize,
        "EnumPrintersA" => enum_printers as *const () as usize,
        _ => return None,
    })
}

/// A stub that widens the `n` dword arguments of a call and jumps to `target`: zeros above, or the sign for a value in the
/// last 64 KB below 4 GB, where no memory is (a handle as INVALID_HANDLE_VALUE, a negative coordinate).
unsafe fn stub(n: u8, target: usize) -> u32 {
    let mut c: Vec<u8> = Vec::new();
    // mov ecx, ecx; cmp ecx, 0xffff0000; jb +3; movsxd rcx, ecx (then edx, r8d, r9d)
    for (k, (mov, cmp, sign)) in [(&[0x89u8, 0xc9][..], &[0x81u8, 0xf9][..], [0x48u8, 0x63, 0xc9]), (&[0x89, 0xd2], &[0x81, 0xfa], [0x48, 0x63, 0xd2]),
        (&[0x45, 0x89, 0xc0], &[0x41, 0x81, 0xf8], [0x4d, 0x63, 0xc0]), (&[0x45, 0x89, 0xc9], &[0x41, 0x81, 0xf9], [0x4d, 0x63, 0xc9])].iter().enumerate() {
        if k < n as usize {
            c.extend(*mov);
            c.extend(*cmp);
            c.extend(0xffff_0000u32.to_le_bytes());
            c.extend([0x72, 3]);
            c.extend(sign);
        }
    }
    for k in 4..n as u32 {
        let at = (8 + 8 * k).to_le_bytes();
        c.extend([0x8b, 0x84, 0x24]); // mov eax, dword ptr [rsp + at]
        c.extend(at);
        c.push(0x3d); // cmp eax, 0xffff0000; jb +3; movsxd rax, eax
        c.extend(0xffff_0000u32.to_le_bytes());
        c.extend([0x72, 3, 0x48, 0x63, 0xc0]);
        c.extend([0x48, 0x89, 0x84, 0x24]); // mov qword ptr [rsp + at], rax
        c.extend(at);
    }
    c.extend([0x48, 0xb8]); // mov rax, target; jmp rax
    c.extend((target as u64).to_le_bytes());
    c.extend([0xff, 0xe0]);
    let p = crate::detours::executable(c.len() as u32);
    core::ptr::copy_nonoverlapping(c.as_ptr(), p as *mut u8, c.len());
    p
}

/// (The registry's fixed keys, 0x80000001 and the next, are read as negative too, but the game no longer opens it.)
fn arguments(name: &str) -> u8 {
    ARGUMENTS.iter().find(|a| a.0 == name).map_or(4, |a| a.1)
}

/// The import `name` (at `address` in this process) as the game calls it: what goes in the 4-byte slot.
pub unsafe fn import(dll: &str, name: &str, address: usize) -> u32 {
    let number = name.strip_prefix('#').and_then(|n| n.parse().ok()).unwrap_or(0);
    let name = if dll.eq_ignore_ascii_case("WSOCK32.dll") { SOCKETS.iter().find(|s| s.0 == number).map_or(name, |s| s.1) } else { name };
    if dll.eq_ignore_ascii_case("DSOUND.dll") {
        return stub(3, crate::dsound_x64::wrap(address));
    }
    stub(arguments(name), ours(name).unwrap_or(address))
}

/// One of our functions put in the slot of the import `name` (iat_hooks.rs).
pub unsafe fn replacement(name: &str, f: usize) -> u32 {
    stub(arguments(name), f)
}

/// The import thunk at `at`: a jump to code that jumps to what the slot holds at that moment.
pub unsafe fn thunk(at: usize, slot: u32) {
    let p = crate::detours::executable(9);
    let mut c: Vec<u8> = vec![0x8b, 0x04, 0x25]; // mov eax, dword ptr [slot]; jmp rax
    c.extend(slot.to_le_bytes());
    c.extend([0xff, 0xe0]);
    core::ptr::copy_nonoverlapping(c.as_ptr(), p as *mut u8, c.len());
    *(at as *mut u8) = 0xe9;
    core::ptr::write_unaligned((at + 1) as *mut i32, (p as i32).wrapping_sub(at as i32 + 5));
}

/// An access violation in the log: where, the address touched and the callers (the first three: Windows also probes
/// memory this way).
pub unsafe fn log_fault(record: usize) {
    static SEEN: AtomicU32 = AtomicU32::new(0);
    let r = record as *const u64;
    if SEEN.fetch_add(1, Relaxed) < 3 {
        linha(&format!("x64 fault at {:x}: {} {:x}; callers {}", *r.add(2), if *r.add(4) == 0 { "reads" } else { "writes" }, *r.add(5), callers()));
    }
}

/// The callers of this point (addresses of the exe, for the log and the linker's map), from the unwind tables.
pub fn callers() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn RtlCaptureStackBackTrace(skip: u32, count: u32, frames: *mut usize, hash: *mut u32) -> u16;
    }
    let mut f = [0usize; 40];
    let n = unsafe { RtlCaptureStackBackTrace(1, 40, f.as_mut_ptr(), core::ptr::null_mut()) } as usize;
    f[..n].iter().map(|a| format!("{:x}", a)).collect::<Vec<_>>().join(" ")
}
