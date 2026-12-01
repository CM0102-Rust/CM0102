use super::*;

/// Writes "Turkish cup" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbTurkeyCup::get_name` (0x7e3cc0, rb_turkey_cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_turkey_cup_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79f80), 0xa79f8c, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_cup_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_TURKEY_CUP_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_turkey_cup_get_name(this, b, len, form), "rb_turkey_cup_get_name")
}
