// ---------- fz_e_3: the T2K scaler's constructor, release and memory purge (library_without_asserts, T2K t2k.c) ----------

/// More of the T2K scaler (`t2k_scaler`, 0x5ed bytes) than `t2k_scaler` names: the two magic words, the 2×2 matrix
/// (16.16), the per-size bit cache of the scan converter's dropout control, the identity flag, two work blocks freed
/// with the scaler [inference], the horizontal and the vertical line metrics turned by the matrix (16.16 x, y pairs),
/// the glyph index, the scales of `t2k_new_transformation` and a table set to −1 at creation [inference].
pub(crate) mod t2k_scaler_layout {
    pub(crate) const SIZE: u32 = 0x5ed;
    pub(crate) const MAGIC: u32 = 0x5a1234a5;
    pub(crate) const MAGIC_END: usize = 0x5e9;
    pub(crate) const MAGIC_END_VALUE: u32 = 0xa5fedc5a;
    pub(crate) const MATRIX: usize = 0x8;
    pub(crate) const BIT_CACHE: usize = 0x18;
    pub(crate) const IDENTITY: usize = 0x1c;
    pub(crate) const WORK_A: usize = 0x20;
    pub(crate) const WORK_B: usize = 0x24;
    pub(crate) const H_PRESENT: usize = 0x28;
    pub(crate) const H_ASCENDER: usize = 0x2c;
    pub(crate) const H_DESCENDER: usize = 0x34;
    pub(crate) const H_LINE_GAP: usize = 0x3c;
    pub(crate) const H_MAX_ADVANCE: usize = 0x44;
    pub(crate) const H_CARET: usize = 0x4c;
    pub(crate) const H_UNDERLINE_POSITION: usize = 0x54;
    pub(crate) const H_UNDERLINE_THICKNESS: usize = 0x5c;
    pub(crate) const V_PRESENT: usize = 0x64;
    pub(crate) const V_ASCENDER: usize = 0x68;
    pub(crate) const V_DESCENDER: usize = 0x70;
    pub(crate) const V_LINE_GAP: usize = 0x78;
    pub(crate) const V_MAX_ADVANCE: usize = 0x80;
    pub(crate) const V_CARET: usize = 0x88;
    pub(crate) const RENDERED: usize = 0x90; // 1 after each glyph [inference]
    pub(crate) const CLEARED_AFTER_RENDER: usize = 0xac; // 0 after each glyph [inference]
    pub(crate) const GLYPH_INDEX: usize = 0xcc;
    pub(crate) const CLEARED_BEFORE_RENDER: usize = 0xe2; // 0 before each glyph [inference]
    pub(crate) const X_SCALE: usize = 0xee;
    pub(crate) const Y_SCALE: usize = 0xf2;
    pub(crate) const X_UNIT_SCALE: usize = 0xf6;
    pub(crate) const Y_UNIT_SCALE: usize = 0xfa;
    pub(crate) const X_SCALE_RECORD: usize = 0xfe;
    pub(crate) const Y_SCALE_RECORD: usize = 0x110;
    pub(crate) const PPEM_PER_UNITS: usize = 0x122; // the smaller pixel size × 64 / (2 × units per em) [inference]
    pub(crate) const CLEARED_133: usize = 0x133;
    pub(crate) const MINUS_ONE_TABLE: usize = 0x141;
    pub(crate) const MINUS_ONE_TABLE_DWORDS: usize = 0x95;
}

/// The T2K errors of the scaler: no memory context, a broken scaler (its magic words), a context already in error.
const T2K_ERR_NO_CONTEXT: i32 = 0x2710;
const T2K_ERR_BAD_SCALER: i32 = 0x2717;
const T2K_ERR_CONTEXT_IN_ERROR: i32 = 0x2723;
/// The purge level of the release: the glyph, the bitmaps and the hinter.
const T2K_PURGE_ALL: i32 = 2;

/// rule: a scaler for a font object: everything empty, the sizes not set up yet
///
/// `t2k_scaler_new(mem, font, status)`: a null context writes 0x2710 to `*status` and returns null, with no guard.
/// Otherwise the guard on the context's jump buffer (an error: the code in `*status`, every block of the context
/// freed, null). A new 0x5ed-byte record (`lib_ctx_alloc`): the font and the context, the two magic words
/// (0x5a1234a5 at +0, 0xa5fedc5a at +0x5e9), the current glyph, the glyph index (u16), the hinter, both bitmaps, the
/// two work blocks and the bit cache null, the hinted sizes −1, and the 0x95 dwords from +0x141 set to −1; the font's
/// cmap platform and encoding (`tt_font::CMAP_PLATFORM`, `CMAP_ENCODING`) set to 0xffff (none asked for).
/// Original: `t2k_scaler_new` (0x93dd90, library_without_asserts, T2K t2k.c, cdecl).
pub(crate) unsafe extern "C" fn t2k_scaler_new(mem: usize, font: usize, status: usize) -> usize {
    use t2k_scaler_layout as l;
    if mem == 0 {
        write_i32(status, T2K_ERR_NO_CONTEXT);
        return 0;
    }
    t2k_guard_or_free_all(mem, status, 0, || {
        let t = lib_ctx_alloc(mem, l::SIZE);
        covered!("fz_e_3 scaler created");
        write_usize(t + t2k_scaler::FONT, font);
        write_usize(t + t2k_scaler::MEM, mem);
        write_u32(t, l::MAGIC);
        write_u32(t + l::MAGIC_END, l::MAGIC_END_VALUE);
        write_u32(t + t2k_scaler::GLYPH, 0);
        write_u16(t + l::GLYPH_INDEX, 0);
        write_u32(t + t2k_scaler::HINTER, 0);
        write_u32(t + t2k_scaler::BITMAP, 0);
        write_u32(t + t2k_scaler::BITMAP_2, 0);
        write_u32(t + l::WORK_A, 0);
        write_u32(t + l::WORK_B, 0);
        write_i32(t + t2k_scaler::HINTED_Y_PPEM, -1);
        write_i32(t + t2k_scaler::HINTED_X_PPEM, -1);
        for k in 0..l::MINUS_ONE_TABLE_DWORDS {
            write_u32(t + l::MINUS_ONE_TABLE + 4 * k, u32::MAX);
        }
        write_u16(read_usize(t + t2k_scaler::FONT) + tt_font::CMAP_PLATFORM, 0xffff);
        write_u16(read_usize(t + t2k_scaler::FONT) + tt_font::CMAP_ENCODING, 0xffff);
        write_u32(t + l::BIT_CACHE, 0);
        t
    })
}

/// rule: a scaler released with everything it holds; the context's scratch buffers too
///
/// `t2k_delete_t2k(t, status)`: the guard on the scaler's context (an error: the code in `*status` and every block of
/// the context freed). Either magic word wrong: the error 0x2717. Then the purge at level 2
/// (`t2k_purge_memory_internal`: the glyph, the bitmaps, the hinter), the font's hinter parameters block (+0x38)
/// freed and cleared, the two work blocks freed, the bit cache (its buffer, then the record, with the cache's own
/// context), the context's six scratch buffers (`lib_ctx_reset_scratch_buffers`) and the scaler record.
/// Original: `t2k_delete_t2k` (0x93fa90, library_without_asserts, T2K t2k.c, cdecl).
pub(crate) unsafe extern "C" fn t2k_delete_t2k(t: usize, status: usize) {
    use t2k_scaler_layout as l;
    t2k_guard_or_free_all(read_usize(t + t2k_scaler::MEM), status, (), || {
        if read_u32(t) != l::MAGIC || read_u32(t + l::MAGIC_END) != l::MAGIC_END_VALUE {
            lib_ctx_longjmp_error(read_usize(t + t2k_scaler::MEM), T2K_ERR_BAD_SCALER);
        }
        covered!("fz_e_3 scaler released");
        t2k_purge_memory_internal(t, T2K_PURGE_ALL);
        let mem = read_usize(t + t2k_scaler::MEM);
        lib_ctx_free(mem, read_usize(read_usize(t + t2k_scaler::FONT) + TT_FONT_HINTER_PARAMS));
        write_u32(read_usize(t + t2k_scaler::FONT) + TT_FONT_HINTER_PARAMS, 0);
        lib_ctx_free(read_usize(t + t2k_scaler::MEM), read_usize(t + l::WORK_A));
        lib_ctx_free(read_usize(t + t2k_scaler::MEM), read_usize(t + l::WORK_B));
        free_t2k_record(read_usize(t + l::BIT_CACHE), &[0x10]); // +0x10: the cache's bits
        lib_ctx_reset_scratch_buffers(read_usize(t + t2k_scaler::MEM));
        lib_ctx_free(read_usize(t + t2k_scaler::MEM), t);
    })
}

/// rule: the scaler's glyph memory freed down to a level, under the guard
///
/// `t2k_purge_memory(t, level, status)`: the guard on the scaler's context (an error: the code in `*status` and every
/// block of the context freed), then `t2k_purge_memory_internal(t, level)` (the glyph always; from level 1 the
/// bitmaps; from 2 the hinter; from 100 a large scratch bitmap too).
/// Original: `t2k_purge_memory` (0x93e780, library_without_asserts, T2K t2k.c, cdecl).
pub(crate) unsafe extern "C" fn t2k_purge_memory(t: usize, level: i32, status: usize) {
    t2k_guard_or_free_all(read_usize(t + t2k_scaler::MEM), status, (), || {
        covered!("fz_e_3 purge");
        t2k_purge_memory_internal(t, level);
    })
}

/// Comparers: the three allocate or free (they cannot run twice), so only the original runs.
pub(crate) unsafe extern "C" fn compare_t2k_scaler_new(mem: usize, font: usize, status: usize) -> usize {
    original_fn::<unsafe extern "C" fn(usize, usize, usize) -> usize>(%%I0%%)(mem, font, status)
}

pub(crate) unsafe extern "C" fn compare_t2k_delete_t2k(t: usize, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize)>(%%I1%%)(t, status)
}

pub(crate) unsafe extern "C" fn compare_t2k_purge_memory(t: usize, level: i32, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, i32, usize)>(%%I2%%)(t, level, status)
}
