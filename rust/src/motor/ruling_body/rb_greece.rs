use super::*;

/// Writes the Greek nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbc).
/// Original: `RbGreece::get_name` (0x7dec90, rb_greece.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_greece_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_GREECE), 0xa79934, 0xbc)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_greece_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_GREECE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_greece_get_name(this, b, len, form), "rb_greece_get_name")
}

/// Whether one more booking bans the player under the body's rules (when the next booking is a multiple of 3): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbGreece::is_one_booking_from_ban` (0x7ded50, rb_greece.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_greece_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    ((read_u8(e + ruling_body_entry::YELLOW_CARDS) as u32 + 1) % 3 == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_greece_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_GREECE_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_greece_is_one_booking_from_ban(this, e, m, d, competition), "rb_greece_is_one_booking_from_ban")
}
