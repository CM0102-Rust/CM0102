use super::*;

/// Writes the Argentine nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0x9f).
/// Original: `RbArgentina::get_name` (0x7db2a0, rb_argentina.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_argentina_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_ARGENTINA), 0xa794dc, 0x9f)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_argentina_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_ARGENTINA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_argentina_get_name(this, b, len, form), "rb_argentina_get_name")
}

/// Writes a ruling body's name into `out` (`len` bytes, `form` for the adjectives): a buffer under 20 bytes shows the
/// version error box (`show_error_at` with the body's file and line) and writes nothing. Returns what the writer
/// returns (nobody reads it).
pub(crate) unsafe fn ruling_body_name(out: usize, len: i32, form: u32, name: RulingBodyName, file: usize, line: u32) -> u32 {
    if len < 0x14 {
        show_error_at(file, line);
        return 0;
    }
    match name {
        RulingBodyName::Text(s) => {
            let text: unsafe extern "C" fn(usize, usize, ...) -> u32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
            text(out, s)
        }
        RulingBodyName::Nationality(key) => {
            let nation = read_usize(G_NATION_TABLE) + read_u32(key) as usize * 0x122;
            exe::nation_get_nationality_adjective(nation, out, len as u32, form)
        }
        RulingBodyName::Continent(key) => {
            exe::get_continent_adjective(read_usize(G_CONTINENT_TABLE) + read_u32(key) as usize * 0xc6, out as *mut u8, len as u32, form);
            0
        }
        RulingBodyName::Region(region, fixed_form) => exe::get_region_name(region, out, len as u32, fixed_form),
    }
}

/// Comparer of the name writers: the copy writes into a local buffer of the same size first, then the original into
/// the caller's; the two strings must match. A buffer under 20 bytes (the error box) runs only the original.
pub(crate) unsafe fn compare_ruling_body_name(out: usize, len: i32, original: impl FnOnce() -> u32, copy: impl FnOnce(usize) -> u32, name: &str) -> u32 {
    if len < 0x14 || out == 0 {
        return original();
    }
    let mut local = vec![0u8; len as usize];
    copy(local.as_mut_ptr() as usize);
    let r = original();
    let text = |p: *const u8| { let s = core::slice::from_raw_parts(p, len as usize); s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())].to_vec() };
    let (a, b) = (text(out as *const u8), text(local.as_ptr()));
    SCOREBOARD.record(a == b, || format!("{}: original {:?}, copy {:?}", name, String::from_utf8_lossy(&a), String::from_utf8_lossy(&b)));
    r
}
