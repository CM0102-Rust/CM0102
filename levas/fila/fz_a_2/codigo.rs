// ---------- fz_a_2: the defaults of the award and ruling body bases and the shared return-one ----------

/// Rule: the base award writes no news; each award class writes its own.
///
/// `AWARD::write_news(a, b, c)`: does nothing and drops its three arguments. Only the AWARD base vtable (0x967864,
/// slot 0xc) holds it; every award class overrides the slot.
/// Original: `AWARD::write_news` (0x412ec0, award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn award_write_news(_this: usize, _a: u32, _b: u32, _c: u32) {}

/// Rule: the base ruling body never says a player is one booking away from a ban.
///
/// `RulingBody::is_one_booking_from_ban(a, b, c, d)`: returns 0. Only the RulingBody base vtable (0x96f104, slot 0x14)
/// holds it; the 43 discipline rule classes (vtables 0x96e9f4..) override the slot, and their constructors replace the
/// base vtable right after `RulingBody::RulingBody` (0x7e7760).
/// Original: `RulingBody::is_one_booking_from_ban` (0x7e7850, ruling_body.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ruling_body_is_one_booking_from_ban(_this: usize, _a: u32, _b: u32, _c: u32, _d: u32) -> u32 {
    0
}

/// Rule: a shared body that returns 1.
///
/// `shared_return_one()`: returns 1 in `eax` and pops nothing (so it serves thiscall slots with no arguments and cdecl
/// calls alike). Slot `comp_vtable::SET_UP_RULES` of Comp, Friendly and the two France sub-competitions, and called
/// cdecl with the two colours of a kit by the kit choice (`kit`, 0x6d47e0) only after `shared_return_zero` (0x48ce70)
/// returned non-zero, which it never does.
/// Original: `shared_return_one` (0x48ce90, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn comp_shared_return_one(_this: usize) -> u32 {
    1
}

/// Comparer for `award_write_news`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_award_write_news(this: usize, a: u32, b: u32, c: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(%%I0%%)(this, a, b, c);
    award_write_news(this, a, b, c);
}

// Comparer for `ruling_body_is_one_booking_from_ban`: the original and the copy side by side (the value).
compare_value!(compare_ruling_body_is_one_booking_from_ban, ruling_body_is_one_booking_from_ban, %%I1%%, (a: u32, b: u32, c: u32, d: u32) -> u32);

// Comparer for `comp_shared_return_one`: the original and the copy side by side (the value).
compare_value!(compare_comp_shared_return_one, comp_shared_return_one, %%I2%%, () -> u32);
