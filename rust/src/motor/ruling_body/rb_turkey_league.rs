use super::*;

/// Whether the next booking bans under the Turkish rules (league and cup): the count plus one is a multiple of four.
/// Original: `RbTurkeyLeague::is_one_booking_from_ban` (0x7e40b0, rb_turkey_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    ((entry_bookings(entry) as u32 + 1) % 4 == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_TURKEY_LEAGUE_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_turkey_league_is_one_booking_from_ban(this, e, m, d, competition), "rb_turkey_league_is_one_booking_from_ban")
}

/// Writes "Turkish league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbTurkeyLeague::get_name` (0x7e4010, rb_turkey_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79fc8), 0xa79fd8, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_TURKEY_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_turkey_league_get_name(this, b, len, form), "rb_turkey_league_get_name")
}
