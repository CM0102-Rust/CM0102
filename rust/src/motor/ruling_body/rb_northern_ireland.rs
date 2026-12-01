use super::*;

/// Writes the Northern Irish nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xc3).
/// Original: `RbNorthernIreland::get_name` (0x7e0d60, rb_northern_ireland.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_NORTHERN_IRELAND), 0xa79ba0, 0xc3)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_NORTHERN_IRELAND_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_northern_ireland_get_name(this, b, len, form), "rb_northern_ireland_get_name")
}

/// Whether one more booking takes the player over a Northern Irish points threshold (`northern_ireland_one_booking`):
/// within 4 points under 20, 32, 42 or 51, writing the ban of 1, 2, 4 or 6 matches; the days output gets 0xff.
/// Original: `RbNorthernIreland::is_one_booking_from_ban` (0x7e0e20, rb_northern_ireland.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    northern_ireland_one_booking(e, matches, days)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_NORTHERN_IRELAND_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_northern_ireland_is_one_booking_from_ban(this, e, m, d, competition), "rb_northern_ireland_is_one_booking_from_ban")
}

/// The Northern Irish answer: within 4 points under 20, 32, 42 or 51, the ban of 1, 2, 4 or 6 matches (into `matches`
/// when given); `days` gets no days (0xff) in any case.
pub(crate) unsafe fn northern_ireland_one_booking(e: usize, matches: usize, days: usize) -> u32 {
    if days != 0 {
        write_u8(days, 0xff);
    }
    let points = read_u16(e + ruling_body_entry::DISCIPLINE_POINTS);
    for (low, ban) in [(0x10u16, 1u8), (0x1c, 2), (0x26, 4), (0x2f, 6)] { // sx18_26: the Northern Irish points bands
        if points >= low && points < low + 4 {
            if matches != 0 {
                write_u8(matches, ban);
            }
            return 1;
        }
    }
    0
}
