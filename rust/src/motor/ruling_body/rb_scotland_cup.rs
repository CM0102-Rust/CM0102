use super::*;

/// Whether the next booking bans under the Scottish cup rules: the player carries a booking (one match, no days: `one_booking_outputs`).
/// Original: `RbScotlandCup::is_one_booking_from_ban` (0x7e2440, rb_scotland_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_scotland_cup_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    (entry_bookings(entry) as u32 + 1 >= 2) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_cup_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_SCOTLAND_CUP_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_scotland_cup_is_one_booking_from_ban(this, e, m, d, competition), "rb_scotland_cup_is_one_booking_from_ban")
}

/// Writes "Scottish cup" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbScotlandCup::get_name` (0x7e23a0, rb_scotland_cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_scotland_cup_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79d6c), 0xa79d7c, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_cup_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_SCOTLAND_CUP_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_scotland_cup_get_name(this, b, len, form), "rb_scotland_cup_get_name")
}
