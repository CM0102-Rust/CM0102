// ---------- fz_e_1: the setjmp guard of the T2K entry points and the input stream's constructors and release (library_without_asserts, T2K t2kstrm.c) ----------

/// The exe CRT's `_setjmp3` (VC6, cdecl (jump buffer, 0)): saves ebp, ebx, edi, esi, esp, the return address and the
/// SEH registration. The T2K errors (`lib_ctx_longjmp_error`, `tt_raise`) come back through the CRT `longjmp`.
const FN_CRT_SETJMP3: usize = 0x947998;

/// The setjmp guard of the T2K entry points, as each original sets it in its own frame: `_setjmp3(jump_buffer, 0)`,
/// the result written to `*status` when `status` is not null (the originals that always guard write it without the
/// check; no caller passes null); 0 runs `body(data)` and returns 0; a later `longjmp` to that buffer (a T2K error
/// raised inside `body`) comes back here and returns its code, without running `body` again. The guard is this frame
/// of assembly with no Rust state, so the second return skips nothing Rust keeps in registers; `body` is left mid-run,
/// as the C frames it replaces (`panic = "abort"`: nothing to unwind). No SEH frame is registered on the way, so the
/// CRT `longjmp` finds the registration it saved and unwinds nothing, as in the original.
#[unsafe(naked)]
unsafe extern "C" fn t2k_setjmp_guard(jump_buffer: usize, status: usize, body: unsafe extern "C" fn(usize), data: usize) -> i32 {
    core::arch::naked_asm!(
        "push ebp",
        "mov ebp, esp",
        "push 0",
        "push dword ptr [ebp + 8]",
        "mov eax, {setjmp}",
        "call eax",
        "add esp, 8",
        "mov ecx, dword ptr [ebp + 12]",
        "test ecx, ecx",
        "jz 2f",
        "mov dword ptr [ecx], eax",
        "2:",
        "test eax, eax",
        "jnz 3f",
        "push dword ptr [ebp + 20]",
        "call dword ptr [ebp + 16]",
        "add esp, 4",
        "xor eax, eax",
        "3:",
        "pop ebp",
        "ret",
        setjmp = const FN_CRT_SETJMP3,
    )
}

/// Runs `body` behind `t2k_setjmp_guard`: 0 when it ran to the end, else the T2K error code it raised.
unsafe fn t2k_guarded<F: FnMut()>(jump_buffer: usize, status: usize, mut body: F) -> i32 {
    unsafe extern "C" fn run<F: FnMut()>(data: usize) {
        (*(data as *mut F))()
    }
    t2k_setjmp_guard(jump_buffer, status, run::<F>, &mut body as *mut F as usize)
}

/// The guard of the T2K entry points on the memory context `mem` (`t2k_ctx::JUMP_BUFFER`): `body`'s result; on an
/// error, every block of the context freed (`lib_ctx_free_all_blocks`) and `fail`.
unsafe fn t2k_guard_or_free_all<R: Copy>(mem: usize, status: usize, fail: R, mut body: impl FnMut() -> R) -> R {
    let mut out = fail;
    if t2k_guarded(mem.wrapping_add(t2k_ctx::JUMP_BUFFER), status, || out = body()) != 0 {
        lib_ctx_free_all_blocks(mem);
        return fail;
    }
    out
}

/// Frees the blocks at `fields` of a T2K record with the record's own memory context (+0), then the record; nothing
/// for null.
unsafe fn free_t2k_record(r: usize, fields: &[usize]) {
    if r == 0 {
        return;
    }
    for &f in fields {
        lib_ctx_free(read_usize(r), read_usize(r + f));
    }
    lib_ctx_free(read_usize(r), r);
}

/// The input stream record (`t2k_stream`, 29 bytes, packed): +0x10 the kind, +0x11 the memory context, +0x15 and
/// +0x19 two dwords left zero.
const T2K_STREAM_SIZE: u32 = 0x1d;
const T2K_STREAM_KIND: usize = 0x10;
const T2K_STREAM_MEM: usize = 0x11;
const T2K_STREAM_ZERO_A: usize = 0x15;
const T2K_STREAM_ZERO_B: usize = 0x19;
/// The kinds: the stream owns its data; a slice of another stream's data; the caller's buffer.
const T2K_STREAM_OWNS_DATA: u8 = 1;
const T2K_STREAM_SLICE: u8 = 2;
const T2K_STREAM_BUFFER: u8 = 3;
/// The scratch slot the slice streams of `input_stream_new` can come from.
const T2K_STREAM_SCRATCH_SLOT: usize = 2;

/// rule: a stream over `length` bytes from `offset` of another stream's data
///
/// `input_stream_new(mem, source, offset, length, scratch, status)`: with `status`, first the guard on the context's
/// jump buffer (an error while allocating: the code in `*status`, every block of the context freed, null returned).
/// The 29-byte record comes from scratch slot 2 (`lib_ctx_acquire_scratch_buffer`) when `scratch` is set, else it is
/// a new block (`lib_ctx_alloc`); data = the data pointer of `source` (+0), position and start = `offset`, end =
/// `offset + length`, kind 2 (a slice), the context, and the two dwords +0x15 and +0x19 zero. Without `status` an
/// allocation error longjmps to whatever guard the context last set (the table streams of `tt_open_table_stream`).
/// Original: `input_stream_new` (0x941630, library_without_asserts, T2K t2kstrm.c, cdecl).
pub(crate) unsafe extern "C" fn input_stream_new(mem: usize, source: usize, offset: u32, length: u32, scratch: i32, status: usize) -> usize {
    let build = || {
        let s = if scratch != 0 {
            lib_ctx_acquire_scratch_buffer(mem, T2K_STREAM_SIZE, T2K_STREAM_SCRATCH_SLOT as i32)
        } else {
            lib_ctx_alloc(mem, T2K_STREAM_SIZE)
        };
        covered!("fz_e_1 slice stream");
        write_usize(s + T2K_STREAM_MEM, mem);
        write_usize(s + t2k_stream::DATA, read_usize(source));
        write_u32(s + t2k_stream::POS, offset);
        write_u32(s + t2k_stream::START, offset);
        write_u32(s + t2k_stream::END, offset.wrapping_add(length));
        write_u32(s + T2K_STREAM_ZERO_A, 0);
        write_u32(s + T2K_STREAM_ZERO_B, 0);
        write_u8(s + T2K_STREAM_KIND, T2K_STREAM_SLICE);
        s
    };
    if status != 0 {
        return t2k_guard_or_free_all(mem, status, 0, build);
    }
    build()
}

/// rule: a stream over a buffer the caller keeps (the font file read into memory)
///
/// `input_stream_new_from_buffer(mem, data, size, status)`: with `status`, first the guard on the context's jump
/// buffer (an error: the code in `*status`, every block of the context freed, null returned). A new 29-byte record
/// (`lib_ctx_alloc`): data = `data`, position and start 0, end = `size`, kind 3 (the caller's buffer, never freed
/// with the stream), the context, and the two dwords +0x15 and +0x19 zero.
/// Original: `input_stream_new_from_buffer` (0x9416c0, library_without_asserts, T2K t2kstrm.c, cdecl).
pub(crate) unsafe extern "C" fn input_stream_new_from_buffer(mem: usize, data: usize, size: u32, status: usize) -> usize {
    let build = || {
        let s = lib_ctx_alloc(mem, T2K_STREAM_SIZE);
        covered!("fz_e_1 buffer stream");
        write_u32(s + t2k_stream::POS, 0);
        write_u32(s + t2k_stream::START, 0);
        write_u32(s + T2K_STREAM_ZERO_A, 0);
        write_u32(s + T2K_STREAM_ZERO_B, 0);
        write_usize(s + T2K_STREAM_MEM, mem);
        write_usize(s + t2k_stream::DATA, data);
        write_u32(s + t2k_stream::END, size);
        write_u8(s + T2K_STREAM_KIND, T2K_STREAM_BUFFER);
        s
    };
    if status != 0 {
        return t2k_guard_or_free_all(mem, status, 0, build);
    }
    build()
}

/// rule: a stream released: its data with it when it owns them; a slice stream from the scratch slot only gives the
/// slot back
///
/// `input_stream_free(stream, status)`: nothing for a null stream (not even `*status`). With `status`, first the
/// guard on the stream's context (an error: the code in `*status` and every block of the context freed). Kind 1 (owns
/// its data): the data and the record freed (`lib_ctx_free`); a record that is scratch slot 2's buffer: the slot
/// marked free to reuse (`t2k_ctx::SCRATCH_FREE`); any other: the record freed.
/// Original: `input_stream_free` (0x941760, library_without_asserts, T2K t2kstrm.c, cdecl).
pub(crate) unsafe extern "C" fn input_stream_free(s: usize, status: usize) {
    if s == 0 {
        return;
    }
    let release = || {
        let mem = read_usize(s + T2K_STREAM_MEM);
        if read_u8(s + T2K_STREAM_KIND) == T2K_STREAM_OWNS_DATA {
            covered!("fz_e_1 stream with its data");
            lib_ctx_free(mem, read_usize(s + t2k_stream::DATA));
            lib_ctx_free(read_usize(s + T2K_STREAM_MEM), s);
        } else if s == read_usize(mem + t2k_ctx::SCRATCH + 4 * T2K_STREAM_SCRATCH_SLOT) {
            write_u32(mem + t2k_ctx::SCRATCH_FREE + 4 * T2K_STREAM_SCRATCH_SLOT, 1); // fz_e_1: the scratch slot given back
        } else {
            lib_ctx_free(mem, s);
        }
    };
    if status != 0 {
        return t2k_guard_or_free_all(read_usize(s + T2K_STREAM_MEM), status, (), release);
    }
    release()
}

/// Comparers: the three allocate or free (they cannot run twice), so only the original runs.
pub(crate) unsafe extern "C" fn compare_input_stream_new(mem: usize, source: usize, offset: u32, length: u32, scratch: i32, status: usize) -> usize {
    original_fn::<unsafe extern "C" fn(usize, usize, u32, u32, i32, usize) -> usize>(IDX_INPUT_STREAM_NEW)(mem, source, offset, length, scratch, status)
}

pub(crate) unsafe extern "C" fn compare_input_stream_new_from_buffer(mem: usize, data: usize, size: u32, status: usize) -> usize {
    original_fn::<unsafe extern "C" fn(usize, usize, u32, usize) -> usize>(IDX_INPUT_STREAM_NEW_FROM_BUFFER)(mem, data, size, status)
}

pub(crate) unsafe extern "C" fn compare_input_stream_free(s: usize, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_INPUT_STREAM_FREE)(s, status)
}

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
    original_fn::<unsafe extern "C" fn(usize, u32, i32, usize, usize, usize) -> usize>(IDX_TT_FONT_NEW)(mem, kind, ttc_index, stream, style, status)
}

pub(crate) unsafe extern "C" fn compare_tt_font_free(font: usize, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_TT_FONT_FREE)(font, status)
}

pub(crate) unsafe extern "C" fn compare_tt_interpreter_run(zones: usize, start: usize, end: usize, global: TtGlobalState, trace: usize) -> i32 {
    original_fn::<unsafe extern "C" fn(usize, usize, usize, TtGlobalState, usize) -> i32>(IDX_TT_INTERPRETER_RUN)(zones, start, end, global, trace)
}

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
    original_fn::<unsafe extern "C" fn(usize, usize, usize) -> usize>(IDX_T2K_SCALER_NEW)(mem, font, status)
}

pub(crate) unsafe extern "C" fn compare_t2k_delete_t2k(t: usize, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_T2K_DELETE_T2K)(t, status)
}

pub(crate) unsafe extern "C" fn compare_t2k_purge_memory(t: usize, level: i32, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, i32, usize)>(IDX_T2K_PURGE_MEMORY)(t, level, status)
}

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
    original_fn::<unsafe extern "C" fn(usize, i32, i32, i32, usize, i32, usize)>(IDX_T2K_NEW_TRANSFORMATION)(t, set_up_hinting, x_res, y_res, matrix, unused, status)
}

pub(crate) unsafe extern "C" fn compare_t2k_render_glyph(t: usize, code: i32, dx: i32, dy: i32, grey: i32, cmd: u32, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, i32, i32, i32, i32, u32, usize)>(IDX_T2K_RENDER_GLYPH)(t, code, dx, dy, grey, cmd, status)
}
