//! `WinMain` and the message pump (si\code\main.cpp), outside the DLL's detours (levas/fila/fora_do_desvio.txt).
//!
//! The exe follows the portable copy (`cm0102-portatil.exe`, engenharia-reversa/patch_portatil.py) and not the
//! original on the game folder: Lucas, 15/12/2026, "the Rust version will not ask for the CD, even the 1:1 one". So
//! `WinMain` changes into the exe's own folder instead of the registry's `Location`.

use ddraw::standalone::hook;

unsafe fn rd(a: u32) -> u32 {
    *(a as *const u32)
}

unsafe fn wr(a: u32, v: u32) {
    *(a as *mut u32) = v;
}

/// The address in the original's import slot, as a function of type F.
unsafe fn iat<F: Copy>(slot: u32) -> F {
    let f = rd(slot);
    core::mem::transmute_copy(&(f as usize))
}

unsafe fn cdecl0(f: u32) -> u32 {
    core::mem::transmute::<usize, unsafe extern "C" fn() -> u32>(f as usize)()
}

const APP_INSTANCE: u32 = 0xb67a18;
const SINGLE_INSTANCE_MUTEX: u32 = 0xb67a28;
const MOUSE_LEFT_BUTTON_DOWN: u32 = 0xb67a34;
const SCROLL_KEY_HELD: u32 = 0xb67a3c;
const DISPLAY_TICKS: u32 = 0xb67a08;
const GAME_FATAL_CLEANUP: u32 = 0x5cc7d0;
const GAME_RUN: u32 = 0x5cc6b0;
const MESSAGE_BOX: u32 = 0x5e8290; // gui_show_message_box(title, text, allow exit)
const EXIT: u32 = 0x945934;

/// The game's error box for main.cpp at `line`: "v<version> <name>.<ext> <line>" (as `crt::error_box`).
unsafe fn main_cpp_error(line: u32) {
    let (mut name, mut ext) = ([0u8; 0x100], [0u8; 0x100]);
    core::mem::transmute::<usize, unsafe extern "C" fn(u32, u32, u32, *mut u8, *mut u8)>(0x944cff as usize)(0x9f1734, 0, 0, name.as_mut_ptr(), ext.as_mut_ptr());
    let version = cdecl0(0x90d130) as u32;
    core::mem::transmute::<usize, unsafe extern "C" fn(u32, u32, u32, *const u8, *const u8, u32) -> i32>(0x944c9f as usize)(0xae24d0, 0x9870e8, version, name.as_ptr(), ext.as_ptr(), line);
    core::mem::transmute::<usize, unsafe extern "C" fn(u32, u32, u32) -> i32>(MESSAGE_BOX as usize)(0x9870e0, 0xae24d0, 0);
    wr(MOUSE_LEFT_BUTTON_DOWN, 0);
}

/// The command line with " -windowed" added when it has neither "-windowed" nor "-fullscreen" (decision of 18/12/2026:
/// the standalone exe opens in a window by default, in both modes; "-fullscreen" asks for the original's full screen).
/// A line that already says either is passed as it is (the proofs pass "-windowed": the same line, the same heap).
unsafe fn windowed_by_default(command_line: u32) -> u32 {
    static mut LINE: [u8; 0x400] = [0; 0x400];
    if command_line == 0 {
        return command_line;
    }
    let text = core::ffi::CStr::from_ptr(command_line as *const core::ffi::c_char).to_bytes();
    let has = |switch: &[u8]| text.windows(switch.len()).any(|w| w == switch); // as the game's strstr
    const ADDED: &[u8] = b" -windowed";
    if has(b"-windowed") || has(b"-fullscreen") || text.len() + ADDED.len() >= 0x400 {
        return command_line;
    }
    let line = &mut *core::ptr::addr_of_mut!(LINE);
    line[..text.len()].copy_from_slice(text);
    line[text.len()..text.len() + ADDED.len()].copy_from_slice(ADDED);
    line[text.len() + ADDED.len()] = 0;
    line.as_ptr() as u32
}

/// Original: `WinMain` (0x68d370, stdcall), as in the portable copy: the single-instance mutex, the exe's folder as the
/// current folder, the command line, then the game until it ends.
pub unsafe extern "system" fn win_main(instance: u32, _previous: u32, command_line: u32, _show: i32) -> i32 {
    wr(APP_INSTANCE, instance);
    type CreateMutexA = unsafe extern "system" fn(u32, i32, u32) -> u32;
    wr(SINGLE_INSTANCE_MUTEX, iat::<CreateMutexA>(0x967080)(0, 0, 0x9f183c));
    type GetLastError = unsafe extern "system" fn() -> u32;
    if iat::<GetLastError>(0x9670e8)() == 0xb7 {
        // ERROR_ALREADY_EXISTS: "Already Running"
        core::mem::transmute::<usize, unsafe extern "C" fn(u32, u32, u32) -> i32>(MESSAGE_BOX as usize)(0x9f17e8, 0x9f17f8, 0);
        core::mem::transmute::<usize, unsafe extern "C" fn(i32)>(EXIT as usize)(-1);
    }
    core::mem::transmute::<usize, unsafe extern "C" fn(u32)>(0x5e8280 as usize)(1); // set_software_cursor_flag
    // the portable copy: the folder of the exe (with its final '\', so "D:\" stays valid)
    let mut path = [0u8; 0x104];
    type GetModuleFileNameA = unsafe extern "system" fn(u32, *mut u8, u32) -> u32;
    if iat::<GetModuleFileNameA>(0x96711c)(0, path.as_mut_ptr(), 0x104) != 0 {
        let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
        if let Some(k) = path[..end].iter().rposition(|&c| c == b'\\') {
            path[k + 1] = 0;
            core::mem::transmute::<usize, unsafe extern "C" fn(*const u8) -> i32>(0x953344 as usize)(path.as_ptr()); // _chdir
        }
    }
    if core::mem::transmute::<usize, unsafe extern "C" fn(u32) -> u32>(0x5cc6d0 as usize)(windowed_by_default(command_line)) == 0 {
        main_cpp_error(0xd6); // game_init_from_command_line failed
        return -1;
    }
    if cdecl0(GAME_RUN) != 0 {
        loop {
            pump_messages();
            if cdecl0(GAME_RUN) == 0 {
                break;
            }
        }
    }
    cdecl0(GAME_FATAL_CLEANUP);
    let m = rd(SINGLE_INSTANCE_MUTEX);
    if m != 0 {
        type CloseHandle = unsafe extern "system" fn(u32) -> i32;
        iat::<CloseHandle>(0x9670ec)(m);
        wr(SINGLE_INSTANCE_MUTEX, 0);
    }
    0
}

/// Original: `pump_messages` (0x68d520, cdecl): the held scroll key's countdown, every pending Windows message, and the
/// display clock. `WM_QUIT` ends the game with the error box of main.cpp 276.
pub unsafe extern "C" fn pump_messages() {
    let held = rd(SCROLL_KEY_HELD);
    if held != 0 {
        wr(SCROLL_KEY_HELD, held - 1);
        if held == 1 {
            wr(MOUSE_LEFT_BUTTON_DOWN, 0);
        }
    }
    type PeekMessageA = unsafe extern "system" fn(*mut [u32; 7], u32, u32, u32, u32) -> i32;
    type GetMessageA = unsafe extern "system" fn(*mut [u32; 7], u32, u32, u32) -> i32;
    type Message = unsafe extern "system" fn(*const [u32; 7]) -> i32;
    let mut msg = [0u32; 7];
    while iat::<PeekMessageA>(0x9671f0)(&mut msg, 0, 0, 0, 0) != 0 {
        if iat::<GetMessageA>(0x9671e4)(&mut msg, 0, 0, 0) == 0 {
            main_cpp_error(0x114);
            cdecl0(GAME_FATAL_CLEANUP);
            core::mem::transmute::<usize, unsafe extern "C" fn(i32)>(EXIT as usize)(msg[2] as i32);
        }
        iat::<Message>(0x9671e0)(&msg);
        iat::<Message>(0x9671dc)(&msg);
    }
    // clock(), on pump_messages' own clock in the simulation (simulation::clock_as)
    wr(DISPLAY_TICKS, ddraw::standalone::clock_as(0x68d520, || cdecl0(0x947299)) as u32);
}

pub unsafe fn install() {
    hook(0x68d370, win_main as *const () as u32);
    hook(0x68d520, pump_messages as *const () as u32);
}
