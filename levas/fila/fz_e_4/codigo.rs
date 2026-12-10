// ---------- fz_e_4: the T2K scaler's transformation and the glyph rendering entry (library_without_asserts, T2K t2k.c) ----------

/// The T2K errors of the transformation: no matrix, a resolution not above 0.
const T2K_ERR_NO_MATRIX: i32 = 0x2711;
const T2K_ERR_BAD_RESOLUTION: i32 = 0x2712;
/// Points per inch; the largest glyph count the bit cache keeps bits for; the line metrics record's size.
const POINTS_PER_INCH: i32 = 72;
const BIT_CACHE_MAX_GLYPHS: i32 = 0x800;
const LINE_METRICS_SIZE: usize = 0x18;

/// A line metric of `value` font units scaled to 16.16 pixels by the scaler's `scale` field and turned by the matrix,
/// written to `out` as an (x, y) pair: a vertical length gives (m1 × v, m3 × v), a horizontal one (m0 × v, m2 × v);
/// with the identity matrix (0, v) or (v, 0).
unsafe fn t2k_turned_metric(t: usize, value: i16, scale: usize, vertical: bool, out: usize) {
    let m = t + t2k_scaler_layout::MATRIX;
    let v = fixed_mul((value as i32).wrapping_shl(16), read_i32(t + scale));
    let (x_of, y_of) = if vertical { (4, 0xc) } else { (0, 8) };
    let (x, y) = if read_u32(t + t2k_scaler_layout::IDENTITY) != 0 {
        if vertical { (0, v) } else { (v, 0) }
    } else {
        (fixed_mul(read_i32(m + x_of), v), fixed_mul(read_i32(m + y_of), v))
    };
    write_i32(out, x);
    write_i32(out + 4, y);
}

/// The caret slope of a line metrics record (x +0xc, y +0x10) written to `out`, turned by the matrix unless it is the
/// identity: (m0 × x + m1 × y, m3 × y + m2 × x).
unsafe fn t2k_turned_caret(t: usize, rec: usize, out: usize) {
    let m = t + t2k_scaler_layout::MATRIX;
    let (x, y) = (read_i32(rec + tt_line_metrics::CARET_DX), read_i32(rec + tt_line_metrics::CARET_DY));
    write_i32(out, x);
    write_i32(out + 4, y);
    if read_u32(t + t2k_scaler_layout::IDENTITY) == 0 {
        write_i32(out, fixed_mul(read_i32(m), x).wrapping_add(fixed_mul(read_i32(m + 4), y)));
        write_i32(out + 4, fixed_mul(read_i32(m + 0xc), y).wrapping_add(fixed_mul(read_i32(m + 8), x)));
    }
}

/// rule: the scaler's size: the pixel sizes from the resolution and the matrix, the matrix without its scale, the
/// scale records, the bit cache for the size and the font's line metrics in pixels
///
/// `t2k_new_transformation(t, set_up_hinting, x_res, y_res, matrix, _, status)` (the sixth argument is not read): the
/// guard on the scaler's context (an error: the code in `*status` and every block of the context freed). No matrix:
/// the error 0x2711; a resolution not above 0 (signed): 0x2712. The units per em (`tt_font_get_units_per_em`) kept
/// (u16, `t2k_scaler::UNITS_PER_EM`); the lengths of the matrix columns (`fixed_hypot` of m0, m2 and of m1, m3) times
/// the resolution in 16.16 / 72 (truncated) give the x and y scales (`fixed_mul`), and each over the units per em
/// (16.16, `fixed_div`) the unit scales. The pixel sizes are the scales rounded ((s + 0x8000) >> 16, signed); with both
/// above 0 the matrix columns are divided by their lengths, else the matrix becomes zero; it is copied to the scaler
/// with the identity flag (exactly 1, 0, 0, 1). With `set_up_hinting`, the hinting set up for the size
/// (`t2k_set_up_hinting_for_size`). The scale records of the two sizes (`tt_compute_scale_factor` with the units per
/// em). The bit cache, made on first use (a 0x18-byte record: the context, the two sizes −1, the byte count =
/// ((glyphs, at most 0x800) + 7) / 8 × 2, the bits and their second half), is cleared when its sizes are not the x pixel
/// size, and both become it. The line metrics flags 0, the dword +0x133 0, +0x122 = the smaller pixel size × 64 / (2 ×
/// units per em) (signed). Then the font's line metrics (`tt_font_get_line_metrics`): when present, the caret turned by
/// the matrix and the lengths in 16.16 pixels turned by it: horizontally the ascender, descender, line gap and
/// underline position and thickness as vertical lengths at the y unit scale and the maximum advance as a horizontal one
/// at the x unit scale; vertically the ascender, descender and line gap as horizontal lengths at the x unit scale and
/// the maximum advance as a vertical one at the y unit scale; each flag 1.
/// Defect of the original: the bit cache compares and stores the x pixel size in both of its size fields, so a new y
/// size alone does not clear it.
/// Original: `t2k_new_transformation` (0x93de70, library_without_asserts, T2K t2k.c, cdecl).
pub(crate) unsafe extern "C" fn t2k_new_transformation(t: usize, set_up_hinting: i32, x_res: i32, y_res: i32, matrix: usize, _unused: i32, status: usize) {
    use t2k_scaler_layout as l;
    t2k_guard_or_free_all(read_usize(t + t2k_scaler::MEM), status, (), || {
        if matrix == 0 {
            lib_ctx_longjmp_error(read_usize(t + t2k_scaler::MEM), T2K_ERR_NO_MATRIX);
        }
        if x_res <= 0 || y_res <= 0 {
            lib_ctx_longjmp_error(read_usize(t + t2k_scaler::MEM), T2K_ERR_BAD_RESOLUTION);
        }
        let upem = tt_font_get_units_per_em(read_usize(t + t2k_scaler::FONT));
        write_u16(t + t2k_scaler::UNITS_PER_EM, upem as u16);
        let units = (upem & 0xffff) as i32;
        let (hx, hy) = (fixed_hypot(read_i32(matrix), read_i32(matrix + 8)), fixed_hypot(read_i32(matrix + 4), read_i32(matrix + 0xc)));
        let x_scale = fixed_mul(hx, x_res.wrapping_shl(16) / POINTS_PER_INCH);
        let y_scale = fixed_mul(hy, y_res.wrapping_shl(16) / POINTS_PER_INCH);
        write_i32(t + l::X_SCALE, x_scale);
        write_i32(t + l::Y_SCALE, y_scale);
        write_i32(t + l::X_UNIT_SCALE, fixed_div(read_i32(t + l::X_SCALE), units.wrapping_shl(16)));
        write_i32(t + l::Y_UNIT_SCALE, fixed_div(read_i32(t + l::Y_SCALE), units.wrapping_shl(16)));
        let x_ppem = x_scale.wrapping_add(0x8000) >> 16;
        let y_ppem = y_scale.wrapping_add(0x8000) >> 16;
        if x_ppem > 0 && y_ppem > 0 {
            for (k, h) in [(0, hx), (8, hx), (0xc, hy), (4, hy)] {
                write_i32(matrix + k, fixed_div(read_i32(matrix + k), h));
            }
        } else {
            covered!("fz_e_4 matrix zeroed");
            for k in [0, 8, 0xc, 4] {
                write_i32(matrix + k, 0);
            }
        }
        for k in (0..0x10).step_by(4) {
            write_u32(t + l::MATRIX + k, read_u32(matrix + k));
        }
        let m = |k: usize| read_i32(t + l::MATRIX + k);
        let identity = m(0) == FIXED_ONE && m(4) == 0 && m(8) == 0 && m(0xc) == FIXED_ONE;
        write_i32(t + t2k_scaler::Y_PPEM, y_ppem);
        write_u32(t + l::IDENTITY, identity as u32);
        write_i32(t + t2k_scaler::X_PPEM, x_ppem);
        if set_up_hinting != 0 {
            t2k_set_up_hinting_for_size(t);
        }
        tt_compute_scale_factor(x_ppem, units, t + l::X_SCALE_RECORD);
        tt_compute_scale_factor(y_ppem, units, t + l::Y_SCALE_RECORD);
        if read_u32(t + l::BIT_CACHE) == 0 {
            covered!("fz_e_4 bit cache made");
            let glyphs = tt_font_get_glyph_count(read_usize(t + t2k_scaler::FONT)).min(BIT_CACHE_MAX_GLYPHS);
            let mem = read_usize(t + t2k_scaler::MEM);
            let c = lib_ctx_alloc(mem, 0x18);
            write_i32(c + 8, -1);
            write_i32(c + 4, -1);
            write_usize(c, mem);
            let bytes = (glyphs.wrapping_add(7) >> 3).wrapping_shl(1);
            write_i32(c + 0xc, bytes);
            let bits = lib_ctx_alloc(mem, bytes as u32);
            write_usize(c + 0x10, bits);
            write_usize(c + 0x14, bits.wrapping_add((bytes >> 1) as isize as usize));
            write_usize(t + l::BIT_CACHE, c);
        }
        let c = read_usize(t + l::BIT_CACHE);
        if read_i32(c + 4) != x_ppem || read_i32(c + 8) != x_ppem {
            write_i32(c + 4, x_ppem);
            write_i32(c + 8, x_ppem); // fz_e_4: the original's x size in both fields
            let bytes = read_i32(c + 0xc);
            if bytes > 0 {
                core::ptr::write_bytes(read_usize(c + 0x10) as *mut u8, 0, bytes as usize);
            }
        }
        write_u32(t + l::H_PRESENT, 0);
        write_u32(t + l::V_PRESENT, 0);
        write_u32(t + l::CLEARED_133, 0);
        write_i32(t + l::PPEM_PER_UNITS, x_ppem.min(y_ppem).wrapping_shl(6) / units.wrapping_mul(2));
        let (mut h, mut v) = ([0u8; LINE_METRICS_SIZE], [0u8; LINE_METRICS_SIZE]);
        let (h, v) = (h.as_mut_ptr() as usize, v.as_mut_ptr() as usize);
        tt_font_get_line_metrics(read_usize(t + t2k_scaler::FONT), h, v);
        if read_u32(h) != 0 {
            covered!("fz_e_4 horizontal metrics");
            t2k_turned_caret(t, h, t + l::H_CARET);
            write_u32(t + l::H_PRESENT, 1);
            for (field, out) in [(4, l::H_ASCENDER), (6, l::H_DESCENDER), (8, l::H_LINE_GAP)] {
                t2k_turned_metric(t, read_i16(h + field), l::Y_UNIT_SCALE, true, t + out);
            }
            t2k_turned_metric(t, read_i16(h + 0xa), l::X_UNIT_SCALE, false, t + l::H_MAX_ADVANCE);
            t2k_turned_metric(t, read_i16(h + tt_line_metrics::UNDERLINE_POSITION), l::Y_UNIT_SCALE, true, t + l::H_UNDERLINE_POSITION);
            t2k_turned_metric(t, read_i16(h + tt_line_metrics::UNDERLINE_THICKNESS), l::Y_UNIT_SCALE, true, t + l::H_UNDERLINE_THICKNESS);
        }
        if read_u32(v) != 0 {
            covered!("fz_e_4 vertical metrics");
            t2k_turned_caret(t, v, t + l::V_CARET);
            write_u32(t + l::V_PRESENT, 1);
            for (field, out) in [(4, l::V_ASCENDER), (6, l::V_DESCENDER), (8, l::V_LINE_GAP)] {
                t2k_turned_metric(t, read_i16(v + field), l::X_UNIT_SCALE, false, t + out);
            }
            t2k_turned_metric(t, read_i16(v + 0xa), l::Y_UNIT_SCALE, true, t + l::V_MAX_ADVANCE);
        }
    })
}

/// rule: one glyph rendered by the scaler, under the guard; command bit 0x100 adds the five-tap filter
///
/// `t2k_render_glyph(t, code, dx, dy, grey, cmd, status)`: the guard on the scaler's context (an error: the code in
/// `*status` and every block of the context freed). A context already in error (`t2k_ctx::STATE` not
/// `STATE_OK`): the error 0x2723. Then +0xe2 cleared, the glyph rendered (`t2k_render_glyph_internal` at depth 0 with
/// the offsets, the grey level and the command), +0x90 = 1 and +0xac = 0, and with command bit 0x100 the bitmap
/// filtered (`t2k_apply_five_tap_bitmap_filter`).
/// Original: `t2k_render_glyph` (0x93e8c0, library_without_asserts, T2K t2k.c, cdecl).
pub(crate) unsafe extern "C" fn t2k_render_glyph(t: usize, code: i32, dx: i32, dy: i32, grey: i32, cmd: u32, status: usize) {
    use t2k_scaler_layout as l;
    t2k_guard_or_free_all(read_usize(t + t2k_scaler::MEM), status, (), || {
        let mem = read_usize(t + t2k_scaler::MEM);
        if read_u32(mem + t2k_ctx::STATE) != t2k_ctx::STATE_OK {
            lib_ctx_longjmp_error(mem, T2K_ERR_CONTEXT_IN_ERROR);
        }
        write_u32(t + l::CLEARED_BEFORE_RENDER, 0);
        t2k_render_glyph_internal(t, code, 0, dx, dy, grey, cmd);
        write_u32(t + l::RENDERED, 1);
        write_u32(t + l::CLEARED_AFTER_RENDER, 0);
        if cmd & 0x100 != 0 {
            covered!("fz_e_4 five-tap filter");
            t2k_apply_five_tap_bitmap_filter(t);
        }
    })
}

/// Comparers: the transformation rewrites the scaler and the caller's matrix and the rendering allocates the glyph and
/// its bitmap (they cannot run twice), so only the original runs.
pub(crate) unsafe extern "C" fn compare_t2k_new_transformation(t: usize, set_up_hinting: i32, x_res: i32, y_res: i32, matrix: usize, unused: i32, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, i32, i32, i32, usize, i32, usize)>(%%I0%%)(t, set_up_hinting, x_res, y_res, matrix, unused, status)
}

pub(crate) unsafe extern "C" fn compare_t2k_render_glyph(t: usize, code: i32, dx: i32, dy: i32, grey: i32, cmd: u32, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, i32, i32, i32, i32, u32, usize)>(%%I1%%)(t, code, dx, dy, grey, cmd, status)
}
