//! The routines that stay out of the DLL's detours (levas/fila/fora_do_desvio.txt): static constructors and the
//! destructors they register with `atexit`, unwinding helpers, tiny shared bodies and linker jump thunks. In the DLL
//! the original runs them; here they are Rust, hooked at their original addresses like every other routine.
//! (`WinMain`, the main loop and the message pump are in `main_loop.rs`.)

use ddraw::standalone::hook;

unsafe fn this_call(f: usize, this: usize) -> usize {
    core::mem::transmute::<usize, unsafe extern "thiscall" fn(usize) -> usize>(f)(this)
}

unsafe fn atexit(f: usize) {
    core::mem::transmute::<usize, unsafe extern "C" fn(usize) -> i32>(0x94627a)(f);
}

const DATE_DEFAULT: usize = 0x54a110; // Date::Date()
const DATE_DAY_MONTH_YEAR: usize = 0x549f70; // Date::Date(day, month, year, flag)
const LLIST_NEW: usize = 0x68d020; // LLIST::LLIST
const LLIST_DROP: usize = 0x68d040; // LLIST::~LLIST
const VECTOR_DESTRUCTOR: usize = 0x9462bb; // eh vector destructor iterator

/// The bodies that only return (`ret`): the destructors of dates and the no-op `atexit` functions.
unsafe extern "C" fn nothing() {}

/// `xor eax, eax; ret` (`shared_return_zero` 0x48ce70, `shared_return_false` 0x5dce00).
unsafe extern "C" fn zero() -> u32 {
    0
}

/// `mov eax, 1; ret` (`shared_return_one`, 0x48ce90).
unsafe extern "C" fn one() -> u32 {
    1
}

/// `mov eax, ecx; ret` (0x5961c0): returns `this`.
unsafe extern "thiscall" fn this_itself(this: usize) -> usize {
    this
}

/// `xor eax, eax; ret 8` (0x5c6b60, `Friendly::add_result`: the friendlies keep no results; 0x5839d0,
/// `shared_return_zero_ret8`, vtable slot 0x60 of the European cups: no fixture clash counts).
unsafe extern "thiscall" fn zero_eax_ret8(_this: usize, _a: u32, _b: u32) -> u32 {
    0
}

/// `xor al, al; ret 8` (0x5b9420, `stub_return_zero_ret8`).
unsafe extern "thiscall" fn zero_ret8(_this: usize, _a: u32, _b: u32) -> u8 {
    0
}

/// The static constructors of the dates of contract_manager.cpp (`Date::Date()` on the global, a no-op destructor).
macro_rules! date_ctors {
    ($($name:ident: $global:expr, $dtor:expr;)*) => {
        $(unsafe extern "C" fn $name() {
            this_call(DATE_DEFAULT, $global);
            atexit($dtor);
        })*
        const DATE_CTORS: &[(usize, unsafe extern "C" fn(), usize)] = &[$(($dtor - 0x20, $name, $dtor)),*];
    };
}

date_ctors! {
    contract_date_ae1048: 0xae1048, 0x4c6d60;
    contract_date_ae1030: 0xae1030, 0x4c6d90;
    contract_date_ae1058: 0xae1058, 0x4c6dc0;
    contract_date_ae1010: 0xae1010, 0x4c6df0;
    contract_date_ae1060: 0xae1060, 0x4c6e20;
    contract_date_ae1040: 0xae1040, 0x4c6e50;
    contract_date_ae1090: 0xae1090, 0x4c6e80;
    contract_date_ae1068: 0xae1068, 0x4c6eb0;
    contract_date_ae1008: 0xae1008, 0x4c6ee0;
    contract_date_ae1020: 0xae1020, 0x4c6f10;
    contract_date_ae1070: 0xae1070, 0x4c6f40;
    contract_date_ae1018: 0xae1018, 0x4c6f70;
    contract_date_ae1038: 0xae1038, 0x4c6fa0;
    contract_date_ae1028: 0xae1028, 0x4c6fd0;
    contract_date_ae1078: 0xae1078, 0x4c7000;
    contract_date_ae1088: 0xae1088, 0x4c7030;
}

/// `coach_init_static_global` (0x487c50): only registers its no-op destructor (0x487c60).
unsafe extern "C" fn coach_init_static_global() {
    atexit(0x487c60);
}

/// `crt_init_register_atexit_84c7d0` (0x84c7d0): registers the no-op 0x84c7e0.
unsafe extern "C" fn simulated_stats_register_noop() {
    atexit(0x84c7e0);
}

/// `fix_man_init_fixture_legs_list` (0x5a9cc0): the list of fixture legs (0xae2a48).
unsafe extern "C" fn fixture_legs_list_init() {
    this_call(LLIST_NEW, 0xae2a48);
    atexit(0x5a9ce0);
}

/// `fix_man_destroy_fixture_legs_list` (0x5a9ce0).
unsafe extern "C" fn fixture_legs_list_drop() {
    this_call(LLIST_DROP, 0xae2a48);
}

/// `scout_manager_static_destroy_list_b74438` (0x7f6750).
unsafe extern "C" fn scout_list_drop() {
    this_call(LLIST_DROP, 0xb74438);
}

/// `screen_manager_static_init` (0x7fc350): the screen manager (0xb74450).
unsafe extern "C" fn screen_manager_init() {
    this_call(0x7fc380, 0xb74450);
    atexit(0x7fc370);
}

/// `screen_manager_static_destroy` (0x7fc370).
unsafe extern "C" fn screen_manager_drop() {
    this_call(0x7fc530, 0xb74450);
}

/// `simulated_stats_atexit_static_match_record` (0x84c500): the destructor of the match record at 0xdd7168.
unsafe extern "C" fn simulated_stats_match_record_drop() {
    this_call(0x453bc0, 0xdd7168);
}

/// `staff_contracts_init_static_date` (0x85e3d0): the date 23/06/1971 (0xdd7ef8).
unsafe extern "C" fn staff_contracts_date_init() {
    core::mem::transmute::<usize, unsafe extern "thiscall" fn(usize, u32, u32, u32, i32) -> usize>(DATE_DAY_MONTH_YEAR)(0xdd7ef8, 0x17, 6, 0x7b3, -1);
    atexit(0x85e400);
}

/// The VIRTUAL_STAFF destructor (0x90d2e0): the list at +0x5c.
unsafe extern "thiscall" fn virtual_staff_drop(this: usize) {
    this_call(LLIST_DROP, this + 0x5c);
}

unsafe fn destroy_vector(p: usize, size: usize, count: u32, dtor: usize) {
    core::mem::transmute::<usize, unsafe extern "system" fn(usize, usize, u32, usize)>(VECTOR_DESTRUCTOR)(p, size, count, dtor);
}

/// `friendly_dates_request_destroy_slots` (0x5c9630): 10 slots of 0x19 bytes from +9.
unsafe extern "thiscall" fn friendly_dates_slots_drop(this: usize) {
    destroy_vector(this + 9, 0x19, 0xa, 0x5a53c0);
}

/// `SearchEditSession::unwind_destroy_working_criteria` (0x8042c0): 10 criteria of 0x2b0 bytes from +1.
unsafe extern "thiscall" fn search_criteria_drop(this: usize) {
    destroy_vector(this + 1, 0x2b0, 0xa, 0x7ae4f0);
}

/// `TRAINING_EDIT_SESSION::destroy_schedule_slots` (0x8b0b20): 11 slots of 0x9b bytes from +0xfa.
unsafe extern "thiscall" fn training_slots_drop(this: usize) {
    destroy_vector(this + 0xfa, 0x9b, 0xb, 0x5a53c0);
}

/// `WorldClubChamp::scalar deleting destructor` (0x9292b0): the destructor (0x9292d0), and `delete` when bit 0 is set.
unsafe extern "thiscall" fn world_club_champ_delete(this: usize, flags: u32) -> usize {
    this_call(0x9292d0, this);
    if flags & 1 != 0 {
        core::mem::transmute::<usize, unsafe extern "C" fn(usize)>(0x944c94)(this);
    }
    this
}

/// Installs them all; the linker's jump thunks become jumps to their targets.
pub unsafe fn install() {
    let mut n = 0;
    let mut put = |a: usize, f: usize| {
        hook(a, f);
        n += 1;
    };
    for a in [0x487c60, 0x524d00, 0x54c760, 0x54c8d0, 0x54caa0, 0x54cc20, 0x54cda0, 0x54cf60, 0x5cc670, 0x5cc6a0, 0x5d5f10,
              0x62ce00, 0x62ce10, 0x62ce20, 0x84c7e0, 0x85e400, 0x5a53c0, 0x93a710, 0x5a8f60] {
        put(a, nothing as *const () as usize);
    }
    for &(ctor, f, dtor) in DATE_CTORS {
        put(ctor, f as *const () as usize);
        put(dtor, nothing as *const () as usize);
    }
    put(0x487c50, coach_init_static_global as *const () as usize);
    put(0x84c7d0, simulated_stats_register_noop as *const () as usize);
    put(0x5a9cc0, fixture_legs_list_init as *const () as usize);
    put(0x5a9ce0, fixture_legs_list_drop as *const () as usize);
    put(0x7f6750, scout_list_drop as *const () as usize);
    put(0x7fc350, screen_manager_init as *const () as usize);
    put(0x7fc370, screen_manager_drop as *const () as usize);
    put(0x84c500, simulated_stats_match_record_drop as *const () as usize);
    put(0x85e3d0, staff_contracts_date_init as *const () as usize);
    put(0x90d2e0, virtual_staff_drop as *const () as usize);
    put(0x5c9630, friendly_dates_slots_drop as *const () as usize);
    put(0x8042c0, search_criteria_drop as *const () as usize);
    put(0x8b0b20, training_slots_drop as *const () as usize);
    put(0x9292b0, world_club_champ_delete as *const () as usize);
    put(0x48ce70, zero as *const () as usize);
    put(0x5dce00, zero as *const () as usize);
    put(0x48ce90, one as *const () as usize);
    put(0x5961c0, this_itself as *const () as usize);
    put(0x5b9420, zero_ret8 as *const () as usize);
    put(0x5c6b60, zero_eax_ret8 as *const () as usize);
    put(0x5839d0, zero_eax_ret8 as *const () as usize);
    // linker jump thunks: a jump to the target, which is itself hooked
    for (a, t) in [(0x89f700, 0x899ea0), (0x8a4830, 0x8a2db0), (0x55f1a0, 0x4031a0), (0x55f1b0, 0x5eef00), (0x90c510, 0x947299)] {
        put(a, t);
    }
    *(0x646e6f as *mut u8) = 0x90; // a nop of padding in front of 0x646e70, as in the original
    cm0102_base::registro::linha(&format!("exe: {} routines outside the detours in Rust", n));
}
