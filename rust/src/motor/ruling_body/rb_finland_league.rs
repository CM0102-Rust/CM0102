use super::*;

/// Writes "Finnish league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb4).
/// Original: `RbFinlandLeague::get_name` (0x7ddc20, rb_finland_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_finland_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79810), 0xa79820, 0xb4)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_FINLAND_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_finland_league_get_name(this, b, len, form), "rb_finland_league_get_name")
}
