use super::*;

/// Writes "Norwegian cup" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xa4).
/// Original: `RbNorwayCup::get_name` (0x7e1080, rb_norway_cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_norway_cup_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79be4), 0xa79bf4, 0xa4)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_cup_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_NORWAY_CUP_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_norway_cup_get_name(this, b, len, form), "rb_norway_cup_get_name")
}

/// Whether one more booking bans the player under the body's rules (at 1 booking): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbNorwayCup::is_one_booking_from_ban` (0x7e1120, rb_norway_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_norway_cup_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    (read_u8(e + ruling_body_entry::YELLOW_CARDS) == 1) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_cup_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_NORWAY_CUP_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_norway_cup_is_one_booking_from_ban(this, e, m, d, competition), "rb_norway_cup_is_one_booking_from_ban")
}
