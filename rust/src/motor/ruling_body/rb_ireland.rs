use super::*;

/// Writes the Irish nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xe3).
/// Original: `RbIreland::get_name` (0x7df850, rb_ireland.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_ireland_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_REPUBLIC_OF_IRELAND), 0xa799f8, 0xe3)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_IRELAND_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_ireland_get_name(this, b, len, form), "rb_ireland_get_name")
}

/// Whether one more booking bans the player under the body's rules (at 4, 7, 10 or every 3 from 13 bookings): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbIreland::is_one_booking_from_ban` (0x7df910, rb_ireland.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_ireland_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let y = read_u8(e + ruling_body_entry::YELLOW_CARDS);
    (matches!(y, 4 | 7 | 0xa) || (y >= 0xd && (y - 0xd) % 3 == 0)) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_IRELAND_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_ireland_is_one_booking_from_ban(this, e, m, d, competition), "rb_ireland_is_one_booking_from_ban")
}
