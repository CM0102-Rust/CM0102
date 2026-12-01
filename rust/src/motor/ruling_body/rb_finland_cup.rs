use super::*;

/// Writes "Finnish cup" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb4).
/// Original: `RbFinlandCup::get_name` (0x7dd8f0, rb_finland_cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_finland_cup_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa797c4), 0xa797d0, 0xb4)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_cup_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_FINLAND_CUP_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_finland_cup_get_name(this, b, len, form), "rb_finland_cup_get_name")
}
