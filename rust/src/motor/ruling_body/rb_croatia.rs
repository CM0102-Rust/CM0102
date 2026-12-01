use super::*;

/// Writes the Croatian nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbc).
/// Original: `RbCroatia::get_name` (0x7dca20, rb_croatia.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_croatia_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_CROATIA), 0xa796d8, 0xbc)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_croatia_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_CROATIA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_croatia_get_name(this, b, len, form), "rb_croatia_get_name")
}
