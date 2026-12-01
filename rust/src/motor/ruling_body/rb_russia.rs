use super::*;

/// Whether the next booking completes the Russian cycle of four: the count is 3 (one-match warning; the cycle itself
/// never bans, see `russia_card_verdict`).
/// Original: `RbRussia::is_one_booking_from_ban` (0x7e2170, rb_russia.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_russia_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    (entry_bookings(entry) == 3) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_RUSSIA_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_russia_is_one_booking_from_ban(this, e, m, d, competition), "rb_russia_is_one_booking_from_ban")
}

/// Writes the Russian nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbRussia::get_name` (0x7e20b0, rb_russia.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_russia_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_RUSSIA), 0xa79d34, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_RUSSIA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_russia_get_name(this, b, len, form), "rb_russia_get_name")
}
