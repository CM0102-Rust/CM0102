// ---------- fz_d_2: the program's entry and the Windows message pump (main.cpp); for the standalone exe, never detoured ----------

/// main.cpp's texts and import table slots (called through the table, as the original does: the DLL's import hooks,
/// such as the single instance mutex and the simulation's PeekMessageA, stay in the way).
pub(crate) mod main_cpp {
    pub(crate) const SOURCE: usize = 0x9f1734; // "E:\dev\CM3\cm3 00-01\si\code\main.cpp"
    pub(crate) const TEXT_MUTEX_NAME: usize = 0x9f183c; // "Championship Manager 2001/02 Process"
    pub(crate) const TEXT_ALREADY_RUNNING: usize = 0x9f17f8; // "Championship Manager 2001/02 is already running on this machine."
    pub(crate) const TEXT_ALREADY_RUNNING_TITLE: usize = 0x9f17e8; // "Already Running"
    pub(crate) const TEXT_REGISTRY_KEY: usize = 0x9f17ac; // "Software\Sports Interactive Ltd\Championship Manager 01-02"
    pub(crate) const TEXT_LOCATION: usize = 0x9f17a0; // "Location"
    pub(crate) const TEXT_CWD_CHANGED: usize = 0x9f1780; // "WinMain() : CWD changed to %s"
    pub(crate) const TEXT_CHDIR_FAILED: usize = 0x9f175c; // "WinMain() : chdir( \"%s\" ) Failed"
    /// The C runtime's `_chdir` (cdecl(path) → 0 on success).
    pub(crate) const FN_CRT_CHDIR: usize = 0x953344;
    /// The C runtime's `clock` (cdecl() → ticks).
    pub(crate) const FN_CRT_CLOCK: usize = 0x947299;
    pub(crate) const IAT_REG_OPEN_KEY_EX_A: usize = 0x967000;
    pub(crate) const IAT_REG_QUERY_VALUE_EX_A: usize = 0x967004;
    pub(crate) const IAT_CREATE_MUTEX_A: usize = 0x967080;
    pub(crate) const IAT_GET_LAST_ERROR: usize = 0x9670e8;
    pub(crate) const IAT_DISPATCH_MESSAGE_A: usize = 0x9671dc;
    pub(crate) const IAT_TRANSLATE_MESSAGE: usize = 0x9671e0;
    pub(crate) const IAT_GET_MESSAGE_A: usize = 0x9671e4;
    pub(crate) const IAT_PEEK_MESSAGE_A: usize = 0x9671f0;
    pub(crate) const ERROR_ALREADY_EXISTS: u32 = 0xb7;
    pub(crate) const HKEY_LOCAL_MACHINE: u32 = 0x8000_0002;
    pub(crate) const KEY_ALL_ACCESS: u32 = 0xf003f;
}

/// `WinMain(instance, previous, command_line, show)`: the program.
///
/// Keeps the instance (`APP_INSTANCE`); creates the named mutex "Championship Manager 2001/02 Process"
/// (`G_SINGLE_INSTANCE_MUTEX`); when it already existed (GetLastError 0xb7), the box "Already Running" and `exit(−1)`.
/// The software cursor flag on (`set_software_cursor_flag(1)`). The game folder: the registry value "Location" of
/// HKLM\Software\Sports Interactive Ltd\Championship Manager 01-02 (a 260-byte buffer) becomes the current folder
/// (`_chdir`), with the line "WinMain() : CWD changed to %s" or "WinMain() : chdir( "%s" ) Failed" written into
/// `BACKGROUND_TEXT` (no key or no value: the folder stays). The command line (`game_init_from_command_line`): 0 shows
/// the "Error" box of main.cpp line 0xd6 (`show_error_box`) and returns −1. Then the game (`game_run`), pumping the
/// messages and running it again while it answers nonzero (it always answers 0), the clean-up
/// (`exe::game_fatal_cleanup`), the mutex closed and cleared, and 0.
///
/// Defects of the original: the registry key is never closed; the value's type is not checked.
/// Not detoured: it is the program's entry (called once by the C runtime start-up) and the whole game runs inside it, so
/// a copy installed by the DLL would hold all of it in one detoured call and no comparer can run it twice. The
/// cm0102-1080.exe (the portable copy) has its own folder lookup in the middle (from 0x68d3de). The copy is for the
/// standalone exe.
/// Original: `win_main` (0x68d370, main.cpp, stdcall, ret 0x10).
#[allow(dead_code)]
pub(crate) unsafe extern "stdcall" fn win_main(instance: usize, _previous: usize, command_line: usize, _show: u32) -> i32 {
    use main_cpp::*;
    write_usize(APP_INSTANCE, instance);
    let create_mutex: unsafe extern "system" fn(usize, u32, usize) -> usize = core::mem::transmute(read_usize(IAT_CREATE_MUTEX_A));
    write_usize(main_window::G_SINGLE_INSTANCE_MUTEX, create_mutex(0, 0, TEXT_MUTEX_NAME));
    let last_error: unsafe extern "system" fn() -> u32 = core::mem::transmute(read_usize(IAT_GET_LAST_ERROR));
    if last_error() == ERROR_ALREADY_EXISTS {
        exe::gui_show_message_box(TEXT_ALREADY_RUNNING_TITLE, TEXT_ALREADY_RUNNING, 0);
        exe::crt_exit(-1);
    }
    set_software_cursor_flag(1);
    let (mut key, mut kind, mut size) = (0usize, 1u32, 0x104u32);
    let mut folder = [0u8; 0x104];
    let open: unsafe extern "system" fn(u32, usize, u32, u32, *mut usize) -> i32 = core::mem::transmute(read_usize(IAT_REG_OPEN_KEY_EX_A));
    if open(HKEY_LOCAL_MACHINE, TEXT_REGISTRY_KEY, 0, KEY_ALL_ACCESS, &mut key) == 0 {
        let query: unsafe extern "system" fn(usize, usize, usize, *mut u32, *mut u8, *mut u32) -> i32 = core::mem::transmute(read_usize(IAT_REG_QUERY_VALUE_EX_A));
        if query(key, TEXT_LOCATION, 0, &mut kind, folder.as_mut_ptr(), &mut size) == 0 {
            let chdir: unsafe extern "C" fn(*const u8) -> i32 = core::mem::transmute(FN_CRT_CHDIR);
            let line = if chdir(folder.as_ptr()) == 0 { TEXT_CWD_CHANGED } else { TEXT_CHDIR_FAILED };
            story_crt!(BACKGROUND_TEXT, line, folder.as_ptr());
        }
    }
    if game_init_from_command_line(command_line) == 0 {
        show_error_box(SOURCE, 0xd6);
        return -1;
    }
    while game_run() != 0 {
        pump_messages();
    }
    exe::game_fatal_cleanup();
    let mutex = read_usize(main_window::G_SINGLE_INSTANCE_MUTEX);
    if mutex != 0 {
        let close: unsafe extern "system" fn(usize) -> i32 = core::mem::transmute(read_usize(main_window::IAT_CLOSE_HANDLE));
        close(mutex);
        write_usize(main_window::G_SINGLE_INSTANCE_MUTEX, 0);
    }
    0
}

/// `pump_messages()`: the Windows message pump of the game's waits.
///
/// The scroll key countdown (`DISPLAY_SCROLL_KEY_HELD`): when nonzero it drops by 1 and on reaching 0 clears
/// `G_MOUSE_LEFT_BUTTON_DOWN`. Then while PeekMessageA (no removal) sees a message: GetMessageA takes it (0 = WM_QUIT:
/// the "Error" box of main.cpp line 0x114, `exe::game_fatal_cleanup` and `exit` with the message's wParam), then
/// TranslateMessage and DispatchMessageA. At the end `DISPLAY_TICKS` = clock().
///
/// Not detoured: the messages it takes cannot be taken twice (no comparer), and in the simulation the clock is kept per
/// calling routine of the exe, by the return address (`simulation.rs`, `fixed_clock`): the copy's clock() would come
/// from the DLL and count on another routine's clock (the stall of batch 318). No mutation would be caught either (the
/// career does not depend on it). The copy is for the standalone exe.
/// Original: `pump_messages` (0x68d520, main.cpp, cdecl).
#[allow(dead_code)]
pub(crate) unsafe extern "C" fn pump_messages() {
    use main_cpp::*;
    let held = read_u32(DISPLAY_SCROLL_KEY_HELD);
    if held != 0 {
        write_u32(DISPLAY_SCROLL_KEY_HELD, held - 1);
        if held - 1 == 0 {
            write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
        }
    }
    let peek: unsafe extern "system" fn(*mut [u32; 7], usize, u32, u32, u32) -> i32 = core::mem::transmute(read_usize(IAT_PEEK_MESSAGE_A));
    let get: unsafe extern "system" fn(*mut [u32; 7], usize, u32, u32) -> i32 = core::mem::transmute(read_usize(IAT_GET_MESSAGE_A));
    let translate: unsafe extern "system" fn(*const [u32; 7]) -> i32 = core::mem::transmute(read_usize(IAT_TRANSLATE_MESSAGE));
    let dispatch: unsafe extern "system" fn(*const [u32; 7]) -> isize = core::mem::transmute(read_usize(IAT_DISPATCH_MESSAGE_A));
    let mut msg = [0u32; 7];
    while peek(&mut msg, 0, 0, 0, 0) != 0 {
        if get(&mut msg, 0, 0, 0) == 0 {
            show_error_box(SOURCE, 0x114);
            exe::game_fatal_cleanup();
            exe::crt_exit(msg[2] as i32); // the WM_QUIT's wParam
        }
        translate(&msg);
        dispatch(&msg);
    }
    let clock: unsafe extern "C" fn() -> u32 = core::mem::transmute(FN_CRT_CLOCK);
    write_u32(DISPLAY_TICKS, clock());
}
