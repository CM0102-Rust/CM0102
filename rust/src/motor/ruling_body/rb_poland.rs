use super::*;

/// Whether the next booking bans under the Polish rules: the count is 3, 6 or 9, or odd from 10 (one match, no days: `one_booking_outputs`).
/// Original: `RbPoland::is_one_booking_from_ban` (0x7e1a10, rb_poland.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_poland_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let n = entry_bookings(entry);
    (n == 3 || n == 6 || n == 9 || (n >= 0xa && n % 2 == 1)) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_poland_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_POLAND_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_poland_is_one_booking_from_ban(this, e, m, d, competition), "rb_poland_is_one_booking_from_ban")
}

/// Writes the Polish nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xc0).
/// Original: `RbPoland::get_name` (0x7e1950, rb_poland.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_poland_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_POLAND), 0xa79cc0, 0xc0)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_poland_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_POLAND_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_poland_get_name(this, b, len, form), "rb_poland_get_name")
}
