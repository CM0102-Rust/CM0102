use super::*;

/// Whether the next booking bans under the Norwegian league rules: the count is 2 or above 3 (one match, no days: `one_booking_outputs`).
/// Original: `RbNorwayLeague::is_one_booking_from_ban` (0x7e1390, rb_norway_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let n = entry_bookings(entry);
    (n == 2 || n > 3) as u32 // sx19_14: the Norwegian warning
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_NORWAY_LEAGUE_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_norway_league_is_one_booking_from_ban(this, e, m, d, competition), "rb_norway_league_is_one_booking_from_ban")
}

/// Writes "Norwegian league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xa7).
/// Original: `RbNorwayLeague::get_name` (0x7e12f0, rb_norway_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79c30), 0xa79c44, 0xa7) // sx19_15: the Norwegian name
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_NORWAY_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_norway_league_get_name(this, b, len, form), "rb_norway_league_get_name")
}

/// The entry's booking count (`ruling_body_entry::YELLOW_CARDS`).
pub(crate) unsafe fn entry_bookings(entry: usize) -> u8 {
    read_u8(entry + ruling_body_entry::YELLOW_CARDS)
}
