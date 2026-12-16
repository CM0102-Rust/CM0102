# Batch 384 — the T2K: the setjmp guard of the entry points and the input stream's constructors and release; the T2K: the TrueType font object's constructor and release and the interpreter's entry; the T2K: the scaler's constructor, release and memory purge; the T2K: the scaler's transformation and the glyph rendering entry

**Routines:**
- `input_stream_new()` = 0x941630 (library_without_asserts, cdecl): rule: a stream over a slice of another stream's data (from the offset, with the given length), the 29-byte record taken from scratch slot 2 or allocated; with the status pointer, the setjmp guard on the context (error: the code in the status, every block of the context freed and null);
- `input_stream_new_from_buffer()` = 0x9416c0 (library_without_asserts, cdecl): rule: a stream over a buffer the caller keeps (the font file read into memory), from position 0 to the size; with the status pointer, the setjmp guard on the context;
- `input_stream_free()` = 0x941760 (library_without_asserts, cdecl): rule: frees the stream: with its data when it owns them; the stream of scratch slot 2 only gives the slot back; nothing for null; with the status pointer, the setjmp guard on the stream's context;
- `tt_font_new()` = 0x942ff0 (library_without_asserts, cdecl): rule: the font object over the file stream: the tables zeroed, the caller's style copied (the two functions and the four parameters), the tables read when the kind is 2 (TrueType) and the glyph count kept; with the status pointer, the setjmp guard on the context (defect: with another kind the count reads the null maxp);
- `tt_font_free()` = 0x943f30 (library_without_asserts, cdecl): rule: frees the font object with every table it read, each with its own context (collection, directory and entries, head, hhea, vhea, hmtx, vmtx, maxp, loca, cmap, kern with its subtables), the hinting context and the record; with the status pointer, the setjmp guard;
- `tt_interpreter_run()` = 0x937090 (library_without_asserts, cdecl): rule: runs a TrueType program over the glyph zone with a fresh local state (vectors (1, 0), the move, project and control value reader functions); outside the font program nothing runs at 1 pixel per em or less nor when a stretched pixel is not above 1; the error 0x1102 when the opcode table is not the expected one; the loop with or without the trace hook; returns 0 or the setjmp error code;
- `t2k_scaler_new()` = 0x93dd90 (library_without_asserts, cdecl): rule: a scaler for the font: the two magic words, everything empty, the hinted sizes −1 and the table of 0x95 dwords at −1; the font's cmap platform and encoding at 0xffff; without a context, the error 0x2710 with no guard; with one, the setjmp guard;
- `t2k_delete_t2k()` = 0x93fa90 (library_without_asserts, cdecl): rule: frees the scaler and everything it holds (the purge at level 2, the font's hinter parameters block, the two work blocks, the bit cache, the context's scratch buffers); wrong magic words give the error 0x2717; under the setjmp guard;
- `t2k_purge_memory()` = 0x93e780 (library_without_asserts, cdecl): rule: the scaler's glyph memory freed down to the level asked (t2k_purge_memory_internal), under the setjmp guard;
- `t2k_new_transformation()` = 0x93de70 (library_without_asserts, cdecl): rule: the scaler's size: the x and y scales = the length of each matrix column × the resolution in 16.16 / 72, the pixel sizes rounded, the matrix without its scale (zeroed when a size is not above 0) and the identity flag, the scale records, the size's bit cache and the font's line metrics in pixels turned by the matrix; no matrix: the error 0x2711, a resolution up to 0: the error 0x2712; under the setjmp guard (defect: the bit cache keeps the x size in both fields);
- `t2k_render_glyph()` = 0x93e8c0 (library_without_asserts, cdecl): rule: renders one glyph through the scaler (t2k_render_glyph_internal at depth 0) and, with command bit 0x100, applies the five-tap filter; a context already in error gives the error 0x2723; under the setjmp guard;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (0):** 0 caught.
- **Real game comparing to 2002-01-01:** 0 divergences (72770dab).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 cccd8d2b, original a8542a4e (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 383's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 384`
