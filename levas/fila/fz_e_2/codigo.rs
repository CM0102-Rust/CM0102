// ---------- fz_e_2: the T2K TrueType font object's constructor and release, and the interpreter's entry (library_without_asserts, T2K truetype.c, fnt.c) ----------

/// The TrueType font record (`tt_font`, 0x68 bytes): +0x38 the hinter parameters block (`t2k_set_up_hinting_for_size`),
/// +0x3c the outline style function, +0x58 and +0x60 two dwords left zero.
const TT_FONT_SIZE: u32 = 0x68;
const TT_FONT_HINTER_PARAMS: usize = 0x38;
const TT_FONT_STYLE_OUTLINE_FN: usize = 0x3c;
const TT_FONT_ZERO_58: usize = 0x58;
const TT_FONT_ZERO_60: usize = 0x60;
const TT_FONT_GLYPH_COUNT: usize = 0x64;
/// The font kind whose tables are read (TrueType); the style block given to `tt_font_new`: the two style functions
/// and their four parameters (6 dwords).
const TT_FONT_KIND_TRUETYPE: u16 = 2;
const TT_FONT_STYLE_DWORDS: usize = 6;

/// rule: a font object over a font stream: the tables read for a TrueType font, the style of the caller copied, and
/// the glyph count kept
///
/// `tt_font_new(mem, kind, ttc_index, stream, style, status)`: with `status`, first the guard on the context's jump
/// buffer (an error: the code in `*status`, every block of the context freed, null returned). A new 0x68-byte record
/// (`lib_ctx_alloc`): the stream (`tt_font::STREAM`) and the context (`tt_font::MEM`); the directory, head, maxp, loca,
/// hhea, vhea, hmtx, vmtx, cmap, kern and the dwords +0x58 and +0x60 zero; with a style block, its two functions
/// (+0x3c, `tt_font::STYLE_METRICS_FN`) and its four parameters (`tt_font::STYLE_PARAMS`) copied, else the two
/// functions zero; the hinter parameters, the hinting context and the collection header zero. Kind 2 (a 16-bit
/// compare): the tables read (`tt_font_load_tables` with the stream and `ttc_index`). Then the glyph count
/// (`tt_font_get_glyph_count`: maxp's, cut to the loca entries minus one) kept at +0x64.
/// Defect of the original: the glyph count reads maxp with no null check, so a kind other than 2 (no tables) reads
/// address 8 (an access violation); the game always passes 2.
/// Original: `tt_font_new` (0x942ff0, library_without_asserts, T2K truetype.c, cdecl).
pub(crate) unsafe extern "C" fn tt_font_new(mem: usize, kind: u32, ttc_index: i32, stream: usize, style: usize, status: usize) -> usize {
    let build = || {
        let f = lib_ctx_alloc(mem, TT_FONT_SIZE);
        write_usize(f + tt_font::STREAM, stream);
        write_usize(f + tt_font::MEM, mem);
        for field in [TT_FONT_ZERO_58, tt_font::DIRECTORY, tt_font::HEAD, tt_font::HHEA, tt_font::VHEA, tt_font::HMTX, tt_font::VMTX,
            tt_font::MAXP, tt_font::LOCA, tt_font::CMAP, tt_font::KERN, TT_FONT_ZERO_60] {
            write_u32(f + field, 0);
        }
        if style != 0 {
            for k in 0..TT_FONT_STYLE_DWORDS {
                write_u32(f + TT_FONT_STYLE_OUTLINE_FN + 4 * k, read_u32(style + 4 * k));
            }
        } else {
            write_u32(f + TT_FONT_STYLE_OUTLINE_FN, 0);
            write_u32(f + tt_font::STYLE_METRICS_FN, 0);
        }
        write_u32(f + TT_FONT_HINTER_PARAMS, 0);
        write_u32(f + tt_font::EXEC, 0);
        write_u32(f + tt_font::COLLECTION, 0);
        if kind as u16 == TT_FONT_KIND_TRUETYPE {
            covered!("fz_e_2 truetype tables read");
            tt_font_load_tables(f, read_usize(f + tt_font::STREAM), ttc_index);
        }
        write_i32(f + TT_FONT_GLYPH_COUNT, tt_font_get_glyph_count(f));
        f
    };
    if status != 0 {
        return t2k_guard_or_free_all(mem, status, 0, build);
    }
    build()
}

/// rule: a font object released with every table it read
///
/// `tt_font_free(font, status)`: with `status`, first the guard on the font's context (an error: the code in
/// `*status` and every block of the context freed). Each table record is freed with its own context (+0), its arrays
/// first: the collection header (with its font offsets), the table directory (each entry, then the entry array), head,
/// hhea, vhea, hmtx and vmtx (bearings and advances), maxp, loca (its offsets, +4), the character map
/// (`tt_font_free_cmap`), kern (each subtable, with its format 0 body and its pairs when the subtable's format, +4, is
/// 0; then the subtable array), then the hinting context (`tt_exec_destroy`) and the record. No null check on the font.
/// Original: `tt_font_free` (0x943f30, library_without_asserts, T2K truetype.c, cdecl).
pub(crate) unsafe extern "C" fn tt_font_free(font: usize, status: usize) {
    let release = || {
        free_t2k_record(read_usize(font + tt_font::COLLECTION), &[tt_collection::FONT_OFFSETS]);
        let dir = read_usize(font + tt_font::DIRECTORY);
        if dir != 0 {
            let mut k = 0;
            while k < read_i16(dir + 8) as i32 {
                free_t2k_record(read_usize(read_usize(dir + tt_table_directory::ENTRIES) + 4 * k as usize), &[]);
                k += 1;
            }
            free_t2k_record(dir, &[tt_table_directory::ENTRIES]);
        }
        free_t2k_record(read_usize(font + tt_font::HEAD), &[]);
        free_t2k_record(read_usize(font + tt_font::HHEA), &[]);
        free_t2k_record(read_usize(font + tt_font::VHEA), &[]);
        free_t2k_record(read_usize(font + tt_font::HMTX), &[tt_metrics::BEARINGS, tt_metrics::ADVANCES]);
        free_t2k_record(read_usize(font + tt_font::VMTX), &[tt_metrics::BEARINGS, tt_metrics::ADVANCES]);
        free_t2k_record(read_usize(font + tt_font::MAXP), &[]);
        free_t2k_record(read_usize(font + tt_font::LOCA), &[4]); // +4: the offsets
        tt_font_free_cmap(font); // it also clears +0x28 of the record freed below
        let kern = read_usize(font + tt_font::KERN);
        if kern != 0 {
            covered!("fz_e_2 kern freed");
            let mut k = 0;
            while k < read_i32(kern + 6) {
                let sub = read_usize(read_usize(kern + tt_kern::SUBTABLES) + 4 * k as usize);
                if read_u16(sub + 4) == 0 {
                    free_t2k_record(read_usize(sub + tt_kern_subtable::FORMAT0), &[tt_kern_format0::PAIRS]);
                }
                lib_ctx_free(read_usize(sub), sub);
                k += 1;
            }
            free_t2k_record(kern, &[tt_kern::SUBTABLES]);
        }
        tt_exec_destroy(read_usize(font + tt_font::EXEC));
        lib_ctx_free(read_usize(font + tt_font::MEM), font);
    };
    if status != 0 {
        return t2k_guard_or_free_all(read_usize(font + tt_font::MEM), status, (), release);
    }
    release()
}

/// The interpreter's state functions given at the start, by their exe addresses (the detours lead to the Rust copies):
/// the point mover, the projector, the control value and single width readers (plain and stretched for non-square
/// pixels), and the two instruction loops.
const EXE_TT_MOVE_POINT_AND_TOUCH: usize = 0x937260;
const EXE_TT_PROJECT_X: usize = 0x937290;
const EXE_TT_READ_CVT: usize = 0x9372a0;
const EXE_TT_SINGLE_WIDTH: usize = 0x937350;
const EXE_TT_READ_CVT_STRETCHED: usize = 0x9372c0;
const EXE_TT_SINGLE_WIDTH_STRETCHED: usize = 0x937360;
const EXE_TT_RUN_INS_RANGE: usize = 0x937500;
const EXE_TT_RUN_INS_RANGE_WITH_CALLBACK: usize = 0x937410;
/// The local state's size; the program index of the font program (fpgm); the handler of opcode 0 (SVTCA y) the
/// control value program must find in the table (its low 24 bits); the fourth angle point (sanity check of the table);
/// the interpreter's error code; 1.0 in 2.14 and in 16.16.
const TT_LOCAL_STATE_SIZE: usize = 0xa0;
const TT_PROGRAM_FONT: u8 = 1;
const TT_OPCODE_0_HANDLER: u32 = 0x937550;
const TT_ANGLE_POINT_3: u32 = 0x2d413ccd;
const TT_ERR_INTERPRETER: i32 = 0x1102;
const F2DOT14_ONE: i16 = 0x4000;
const FIXED_ONE: i32 = 0x10000;

/// rule: a TrueType program runs over the glyph zone with a fresh local state; nothing runs at 1 pixel per em or
/// less, nor when a stretched pixel is not bigger than one
///
/// `tt_interpreter_run(zones, start, end, global, trace)` -> 0 or the error code. A local state of 0xa0 bytes on the
/// stack: the three zone pointers at the glyph zone (`zones` + `TtZone::SIZE`), the zone array, the global state, the
/// projection, freedom and dual vectors (1, 0), their dot product 1, the reference points 0 and the loop 0, the point
/// mover `tt_move_point_and_touch`, both projectors `tt_project_x`, the readers `tt_read_cvt` and `tt_single_width`.
/// Unless the running program is the font program (`tt_global_state::CURRENT_PROGRAM` 1): with the pixels per em
/// (u16) at most 1, 0 and nothing runs; without square pixels the stretched readers, and 0 when the pixels per em
/// (16.16) times the x or the y stretch is at most 1.0 (`fixed_mul`); then, while the control value program may set
/// INSTCTRL (`INSTRUCT_CONTROL_ALLOWED`), the code 0x1102 unless the opcode table's first handler is SVTCA y (low 24
/// bits), else, with a single width in font units, the single width scaled (`scale`). The stack pointer = the global
/// state's stack base (+0). Then the guard on the state's jump buffer (`tt_local_state::JUMP_BUFFER`; an error raised
/// by an opcode returns its code): the angle tables set inside the opcode block (`set_angle_tables`), 0x1102 raised when
/// its fourth angle point is not 0x2d413ccd, the trace hook kept and the instruction loop chosen
/// (`tt_run_ins_range_with_callback` with a hook, else `tt_run_ins_range`), kept in the state and run over
/// [`start`, `end`); 0.
/// The original leaves the state's instruction pointer, opcode, round state code and the bytes past the jump buffer
/// unwritten (stack residue until an opcode writes them); the copy starts the state zeroed.
/// Original: `tt_interpreter_run` (0x937090, library_without_asserts, T2K fnt.c, cdecl).
pub(crate) unsafe extern "C" fn tt_interpreter_run(zones: usize, start: usize, end: usize, global: TtGlobalState, trace: usize) -> i32 {
    let mut state = [0u8; TT_LOCAL_STATE_SIZE];
    let gs = TtLocalState(state.as_mut_ptr() as usize);
    for k in 0..3 {
        write_usize(gs.0 + 8 + 4 * k, zones + TtZone::SIZE);
    }
    write_usize(gs.0 + tt_local_state::ZONES, zones);
    write_usize(gs.0 + tt_local_state::GLOBAL, global.0);
    gs.set_proj(F2DOT14_ONE, 0);
    gs.set_free(F2DOT14_ONE, 0);
    gs.set_dual(F2DOT14_ONE, 0);
    gs.set_proj_dot_free(F2DOT14_ONE);
    for k in 0..3 {
        gs.set_reference_point(k, 0);
    }
    gs.set_loop(0);
    gs.set_move_point(EXE_TT_MOVE_POINT_AND_TOUCH);
    gs.set_project(EXE_TT_PROJECT_X);
    gs.set_dual_project(EXE_TT_PROJECT_X);
    write_usize(gs.0 + tt_local_state::READ_CVT_FN, EXE_TT_READ_CVT);
    write_usize(gs.0 + tt_local_state::READ_SINGLE_WIDTH_FN, EXE_TT_SINGLE_WIDTH);
    let g = global.0;
    if read_u8(g + tt_global_state::CURRENT_PROGRAM) != TT_PROGRAM_FONT {
        if read_u16(g + tt_global_state::PPEM) <= 1 {
            return 0;
        }
        if read_u8(g + tt_global_state::SQUARE_PIXELS) == 0 {
            covered!("fz_e_2 stretched pixels");
            write_usize(gs.0 + tt_local_state::READ_CVT_FN, EXE_TT_READ_CVT_STRETCHED);
            write_usize(gs.0 + tt_local_state::READ_SINGLE_WIDTH_FN, EXE_TT_SINGLE_WIDTH_STRETCHED);
            if fixed_mul(read_i32(g + tt_global_state::FIXED_PPEM), global.x_stretch()) <= FIXED_ONE
                || fixed_mul(read_i32(g + tt_global_state::FIXED_PPEM), global.y_stretch()) <= FIXED_ONE {
                return 0;
            }
        }
        if read_u8(g + tt_global_state::INSTRUCT_CONTROL_ALLOWED) != 0 {
            if (read_u32(global.opcode_table()) ^ TT_OPCODE_0_HANDLER) & 0xff_ffff != 0 {
                return TT_ERR_INTERPRETER;
            }
        } else if read_i16(g + tt_global_state::SINGLE_WIDTH_UNITS) != 0 {
            global.set_single_width(global.scale(read_i16(g + tt_global_state::SINGLE_WIDTH_UNITS)));
        }
    }
    gs.set_stack_ptr(read_usize(g));
    t2k_guarded(gs.0 + tt_local_state::JUMP_BUFFER, 0, || {
        let points = global.opcode_table() + tt_opcode_block::ANGLE_POINTS;
        global.set_angle_tables(points, points + 0xa0);
        if read_u32(points + 0xc) != TT_ANGLE_POINT_3 {
            tt_raise(gs, TT_ERR_INTERPRETER);
        }
        write_usize(gs.0 + tt_local_state::TRACE, trace);
        let run = if trace != 0 { EXE_TT_RUN_INS_RANGE_WITH_CALLBACK } else { EXE_TT_RUN_INS_RANGE }; // fz_e_2: the loop by the hook
        write_usize(gs.0 + tt_local_state::INTERPRETER_FN, run);
        covered!("fz_e_2 program run");
        let f: TtInterpreterFn = core::mem::transmute(run);
        f(gs, start, end);
    })
}

/// Comparers: the font constructor and release allocate or free, and the interpreter runs programs that change the
/// global state and the zones (they cannot run twice), so only the original runs.
pub(crate) unsafe extern "C" fn compare_tt_font_new(mem: usize, kind: u32, ttc_index: i32, stream: usize, style: usize, status: usize) -> usize {
    original_fn::<unsafe extern "C" fn(usize, u32, i32, usize, usize, usize) -> usize>(%%I0%%)(mem, kind, ttc_index, stream, style, status)
}

pub(crate) unsafe extern "C" fn compare_tt_font_free(font: usize, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize)>(%%I1%%)(font, status)
}

pub(crate) unsafe extern "C" fn compare_tt_interpreter_run(zones: usize, start: usize, end: usize, global: TtGlobalState, trace: usize) -> i32 {
    original_fn::<unsafe extern "C" fn(usize, usize, usize, TtGlobalState, usize) -> i32>(%%I2%%)(zones, start, end, global, trace)
}
