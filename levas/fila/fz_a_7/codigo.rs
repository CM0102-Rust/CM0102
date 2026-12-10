// ---------- fz_a_7: the default extra save and load and the empty one-argument body ----------

/// Rule: a competition without its own save has nothing extra to write.
///
/// `shared_noop_ret4_48cea0(file)`: does nothing and drops its argument. Slot 0x24 of 147 competition vtables (the
/// extra save data), slot `comp_vtable::SAVE_TO_TEMP_FILE` of Comp itself and slot 0x10 of the Korean awards.
/// Original: `shared_noop_ret4_48cea0` (0x48cea0, comp.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_shared_noop_ret4(_this: usize, _file: usize) {}

/// Rule: a competition without its own load has nothing extra to read and reports 0.
///
/// `shared_return_zero_ret4(file)`: returns 0 and drops its argument. Slot 0x20 of 147 competition vtables (the extra
/// load data) and slot 0x18 of Comp itself.
/// Original: `shared_return_zero_ret4` (0x48ceb0, comp.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_shared_return_zero_ret4(_this: usize, _file: usize) -> u32 {
    0
}

/// Rule: an empty body that drops one argument.
///
/// `shared_noop_ret4(a)`: does nothing. Slot `comp_vtable::PAY_STAGE_PRIZE_MONEY` of the competitions, slots
/// `transfer_rules_vtable::DAILY_UPDATE`, `RECORD_TRANSFER` and `RECORD_LOAN` of the nations without their own transfer
/// rules (25 vtables), and slots of the awards and ruling bodies.
/// Original: `shared_noop_ret4` (0x583470, european_awards.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn shared_noop_ret4(_this: usize, _a: u32) {}

/// Comparer for `comp_shared_noop_ret4`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_comp_shared_noop_ret4(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(%%I0%%)(this, file);
    comp_shared_noop_ret4(this, file);
}

// Comparer for `comp_shared_return_zero_ret4`: the original and the copy side by side (the value).
compare_value!(compare_comp_shared_return_zero_ret4, comp_shared_return_zero_ret4, %%I1%%, (file: usize) -> u32);

/// Comparer for `shared_noop_ret4`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_shared_noop_ret4(this: usize, a: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(%%I2%%)(this, a);
    shared_noop_ret4(this, a);
}
