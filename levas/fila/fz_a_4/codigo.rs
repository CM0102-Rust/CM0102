// ---------- fz_a_4: a club's or national team's status in a competition without its own rule ----------

/// Rule: a competition without its own rule records nothing in the staff records for a club's status.
///
/// `Comp::update_staff_records_for_status(a, b, c, d, e, f)`: returns 0 and touches nothing. Slot
/// `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS` of Comp, Friendly, the Irish super cup, the two France
/// sub-competitions and the two CD-check placeholders; League and Cup override it.
/// Original: `Comp::update_staff_records_for_status` (0x48c6c0, comp.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn comp_update_staff_records_for_status(_this: usize, _a: u32, _b: u32, _c: u32, _d: u32, _e: u32, _f: u32) -> u32 {
    0
}

/// Rule: a competition without its own rule gives a national team no expectation code.
///
/// `Comp::get_qualification_status(club)`: returns 0 in `ax` (`xor ax, ax`: only the low word is written; the callers
/// read the word). Slot `comp_vtable::GET_QUALIFICATION_STATUS` of almost every competition (176 vtables); the World
/// Cup, its qualifying sections and the European Championship override it. Read by `set_season_expectations` for a
/// senior national team, from the competition it is playing (`exe::nationalteams_get_current_competition`), as the
/// board's expectation flags.
/// Original: `Comp::get_qualification_status` (0x4011c0, african_nations.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_get_qualification_status(_this: usize, _club: usize) -> u16 {
    0
}

/// Rule: a competition without its own rule grades a national team's manager 0 (no change).
///
/// `Comp::get_qualification_status_change(club)`: returns 0 in `al` (only the low byte is written). Slot
/// `comp_vtable::GET_QUALIFICATION_STATUS_CHANGE` of almost every competition (176 vtables); the World Cup, its
/// qualifying sections and the European Championship override it. Read by `review_national_team_performance` (the
/// grade 0: confidence -250) and by screens.
/// Original: `Comp::get_qualification_status_change` (0x4011d0, african_nations.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_get_qualification_status_change(_this: usize, _club: usize) -> u8 {
    0
}

// Comparer for `comp_update_staff_records_for_status`: the original and the copy side by side (the value).
compare_value!(compare_comp_update_staff_records_for_status, comp_update_staff_records_for_status, %%I0%%, (a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> u32);

// Comparer for `comp_get_qualification_status`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_qualification_status, comp_get_qualification_status, %%I1%%, (club: usize) -> u16);

// Comparer for `comp_get_qualification_status_change`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_qualification_status_change, comp_get_qualification_status_change, %%I2%%, (club: usize) -> u8);
