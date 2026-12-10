# The T2K (library_without_asserts): the scaler's transformation and the glyph rendering entry (T2K t2k.c; reader
# fz_e, 10/12/2026). The two stayed in the exe because they call setjmp (the CRT _setjmp3 0x947998): with the guard
# of fz_e_1 (t2k_guard_or_free_all) they come to Rust.
# Item of TELAS: the font code. In the game (FONT, fog_of_war.rs) t2k_new_transformation runs when the slant or the
# pixel size change ((scaler, 0, 0x60, 0x60, &matrix, 1, &err): 96 dpi, no hinting set up) and t2k_render_glyph for
# each new glyph ((scaler, char, 0, 0, 5, 2, &err)). Path in the game: open the game.
# Conventions checked in the disassembly and at the call sites: both cdecl (plain ret, the caller pops):
# - 0x93de70 t2k_new_transformation(scaler, set_up_hinting, x_res, y_res, &matrix, unused, status) (the sixth
#   argument, [ebp+0x1c], is never read). Prologue push ebp; mov ebp, esp; sub esp, 0x44 (6 bytes).
# - 0x93e8c0 t2k_render_glyph(scaler, code, dx, dy, grey, cmd, status). Prologue push ebp; mov ebp, esp; mov eax,
#   [ebp+8] (6 bytes).
# The two are the same bytes in cm0102-1080.exe (whole routines); no relative instruction in the prologues.
# Depends on fz_e_1 (the guard), fz_e_2 (FIXED_ONE) and fz_e_3 (t2k_scaler_layout, T2K_ERR_CONTEXT_IN_ERROR).
# Comparers: only the original (the transformation rewrites the scaler and the caller's matrix; the rendering
# allocates the glyph and its bitmap).
SAVE = False
TELAS = True
ROTINAS = [('t2k_new_transformation', 0x93de70, [0x55, 0x8b, 0xec, 0x83, 0xec, 0x44]),
           ('t2k_render_glyph', 0x93e8c0, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x08])]
_A = 'library_without_asserts'
DOCS = ('a T2K: a transformação do escalador e a entrada do desenho de um glifo',
        'the T2K: the scaler\'s transformation and the glyph rendering entry',
        [('t2k_new_transformation', 't2k_new_transformation', '0x93de70', _A, 'cdecl',
          'regra: o tamanho do escalador: as escalas x e y = comprimento de cada coluna da matriz × resolução em 16.16 / 72, os tamanhos em pixels arredondados, a matriz sem a escala (zerada se um tamanho não passa de 0) e a marca de identidade, os registros de escala, o cache de bits do tamanho e as métricas de linha da fonte em pixels giradas pela matriz; sem matriz o erro 0x2711, resolução até 0 o erro 0x2712; sob a guarda do setjmp (defeito: o cache de bits guarda o tamanho x nos dois campos)',
          'rule: the scaler\'s size: the x and y scales = the length of each matrix column × the resolution in 16.16 / 72, the pixel sizes rounded, the matrix without its scale (zeroed when a size is not above 0) and the identity flag, the scale records, the size\'s bit cache and the font\'s line metrics in pixels turned by the matrix; no matrix: the error 0x2711, a resolution up to 0: the error 0x2712; under the setjmp guard (defect: the bit cache keeps the x size in both fields)'),
         ('t2k_render_glyph', 't2k_render_glyph', '0x93e8c0', _A, 'cdecl',
          'regra: desenha um glifo pelo escalador (t2k_render_glyph_internal na profundidade 0) e, com o bit 0x100 do comando, aplica o filtro de cinco pontos; contexto já em erro dá o erro 0x2723; sob a guarda do setjmp',
          'rule: renders one glyph through the scaler (t2k_render_glyph_internal at depth 0) and, with command bit 0x100, applies the five-tap filter; a context already in error gives the error 0x2723; under the setjmp guard')])
CAMPOS = []
INTERESSA = []
