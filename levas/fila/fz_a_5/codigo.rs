// ---------- fz_a_5: the fixed draw slot of the leagues and the shared return-true ----------

/// Rule: in a league without its own rule no club has a fixed slot in the fixture draw.
///
/// `League::get_fixed_draw_slot(club)`: `or al, 0xff`, returns -1 in `al` (only the low byte is written). Slot 0xa8 of
/// 117 league vtables. Only read by the fixture draw (0x686a70) of a league with `league_flags::FIXED_TABLE_SLOTS`; the
/// leagues that set that flag override the slot.
/// Original: `League::get_fixed_draw_slot` (0x4011e0, african_nations.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn league_get_fixed_draw_slot(_this: usize, _club: usize) -> u8 {
    0xff
}

/// Rule: an empty body that drops two arguments.
///
/// `shared_noop_ret8(a, b)`: does nothing. Slot 0xac of 117 league vtables (the write of a club's fixed slot, only
/// called by the fixture draw of a league with `league_flags::FIXED_TABLE_SLOTS`, whose leagues override it) and slot
/// 0x8 of the RulingBody base vtable (replaced by every discipline rule class).
/// Original: `shared_noop_ret8` (0x4011f0, african_nations.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn shared_noop_ret8(_this: usize, _a: u32, _b: u32) {}

/// Rule: a shared body that returns 1.
///
/// `shared_return_true()`: returns 1 in `eax`. Slot `comp_vtable::HAS_HOST_COUNTRY` of the European Championship, the
/// Olympics and the World Cup (read by the season honours), `league_vtable::HAS_AUTOMATIC_PROMOTION` of the Argentine
/// second division, the German regional leagues, the Spanish Segunda B, the Swedish second division and the Turkish
/// second B, and `league_vtable::HAS_RELEGATION` of the Argentine first and second divisions, the Spanish Segunda B, the
/// Swedish second division and the Turkish second B.
/// Original: `shared_return_true` (0x404480, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn shared_return_true(_this: usize) -> u32 {
    1
}

// Comparer for `league_get_fixed_draw_slot`: the original and the copy side by side (the value).
compare_value!(compare_league_get_fixed_draw_slot, league_get_fixed_draw_slot, %%I0%%, (club: usize) -> u8);

/// Comparer for `shared_noop_ret8`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_shared_noop_ret8(this: usize, a: u32, b: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32)>(%%I1%%)(this, a, b);
    shared_noop_ret8(this, a, b);
}

// Comparer for `shared_return_true`: the original and the copy side by side (the value).
compare_value!(compare_shared_return_true, shared_return_true, %%I2%%, () -> u32);
