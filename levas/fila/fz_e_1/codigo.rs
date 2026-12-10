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
    original_fn::<unsafe extern "C" fn(usize, usize, u32, u32, i32, usize) -> usize>(%%I0%%)(mem, source, offset, length, scratch, status)
}

pub(crate) unsafe extern "C" fn compare_input_stream_new_from_buffer(mem: usize, data: usize, size: u32, status: usize) -> usize {
    original_fn::<unsafe extern "C" fn(usize, usize, u32, usize) -> usize>(%%I1%%)(mem, data, size, status)
}

pub(crate) unsafe extern "C" fn compare_input_stream_free(s: usize, status: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize)>(%%I2%%)(s, status)
}
