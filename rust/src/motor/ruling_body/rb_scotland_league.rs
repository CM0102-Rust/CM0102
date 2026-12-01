use super::*;

/// Whether two more disciplinary points reach the Scottish 16-point ban, with the ban's length: this season's points
/// bans plus the two past seasons' (entry bytes +0xb and +0xa) plus one.
/// Original: `RbScotlandLeague::is_one_booking_from_ban` (0x7e2930, rb_scotland_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_scotland_league_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    let past = read_u8(entry + 0xa); // the points bans of two seasons ago (bits 0..2) and last season (bits 3..5)
    let season = read_u8(entry + 0xb) & 7; // this season's points bans
    if matches != 0 {
        write_u8(matches, ((past >> 3) & 7).wrapping_add(season).wrapping_add(past & 7).wrapping_add(1));
    }
    if days != 0 {
        write_u8(days, 0xff);
    }
    (read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS) as u32 + 2 >= 0x10) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_league_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_SCOTLAND_LEAGUE_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_scotland_league_is_one_booking_from_ban(this, e, m, d, competition), "rb_scotland_league_is_one_booking_from_ban")
}

/// Writes "Scottish league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0x135).
/// Original: `RbScotlandLeague::get_name` (0x7e2890, rb_scotland_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_scotland_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79dbc), 0xa79dcc, 0x135)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_SCOTLAND_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_scotland_league_get_name(this, b, len, form), "rb_scotland_league_get_name")
}
