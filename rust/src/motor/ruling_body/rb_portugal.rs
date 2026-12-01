use super::*;

/// Whether the next booking bans under the Portuguese rules: the count plus one is a multiple of the step, 3 in the
/// competition whose record is the Portuguese Second Division B and 5 in the others (one match, no days: `one_booking_outputs`).
/// Original: `RbPortugal::is_one_booking_from_ban` (0x7e1db0, rb_portugal.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_portugal_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let step = if competition != 0 && read_u32(competition as usize) == read_u32(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B) { 3 } else { 5 }; // sx19_14: the Portuguese steps
    ((entry_bookings(entry) as u32 + 1) % step == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_PORTUGAL_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_portugal_is_one_booking_from_ban(this, e, m, d, competition), "rb_portugal_is_one_booking_from_ban")
}

/// Writes the Portuguese nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbc).
/// Original: `RbPortugal::get_name` (0x7e1cf0, rb_portugal.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_portugal_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_PORTUGAL), 0xa79cf8, 0xbc) // sx19_15: the Portuguese name
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_PORTUGAL_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_portugal_get_name(this, b, len, form), "rb_portugal_get_name")
}
