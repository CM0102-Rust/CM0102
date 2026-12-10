// ---------- fz_a_1: the base competition's defaults that no live competition uses ----------

/// Rule: the base competition takes a result without recording anything and reports it accepted.
///
/// `Comp::add_result(fixture, flag)`: returns 1 and touches nothing. Only the vtable of Comp itself (0x9689e8, slot
/// `comp_vtable::ADD_RESULT`) holds it; every live competition (League, Cup and their subclasses) overrides the slot,
/// so it could only run on an object between the Comp constructor and its subclass's, and no virtual call happens there.
/// Original: `Comp::add_result` (0x48c690, comp.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn comp_add_result(_this: usize, _fixture: usize, _flag: u32) -> u32 {
    1
}

/// Rule: the base competition is never complete.
///
/// `Comp::check_complete(a, b)`: returns 0 in `al` (`xor al, al`: only the low byte is written). Only the vtable of
/// Comp itself (0x9689e8, slot `comp_vtable::CHECK_COMPLETE`) holds it; League, Cup and the other live competitions
/// override it.
/// Original: `Comp::check_complete` (0x48ce60, comp.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn comp_check_complete(_this: usize, _a: u32, _b: u32) -> u8 {
    0
}

/// Rule: the base competition has nothing to do on a day and reports success.
///
/// `Comp::update_for_date(date)` (the date passed as two dwords): returns 1 in `al` (only the low byte is written).
/// Only the vtable of Comp itself (0x9689e8, slot `comp_vtable::UPDATE_FOR_DATE`) holds it; League, Cup and the other
/// live competitions override it.
/// Original: `Comp::update_for_date` (0x48ce80, comp.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn comp_update_for_date(_this: usize, _day: u32, _year: u32) -> u8 {
    1
}

// Comparer for `comp_add_result`: the original and the copy side by side (the value).
compare_value!(compare_comp_add_result, comp_add_result, %%I0%%, (fixture: usize, flag: u32) -> u32);

// Comparer for `comp_check_complete`: the original and the copy side by side (the value).
compare_value!(compare_comp_check_complete, comp_check_complete, %%I1%%, (a: u32, b: u32) -> u8);

// Comparer for `comp_update_for_date`: the original and the copy side by side (the value).
compare_value!(compare_comp_update_for_date, comp_update_for_date, %%I2%%, (day: u32, year: u32) -> u8);
