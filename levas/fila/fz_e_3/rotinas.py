# The T2K (library_without_asserts): the scaler's constructor, release and memory purge (T2K t2k.c; reader fz_e,
# 10/12/2026). The three stayed in the exe because they call setjmp (the CRT _setjmp3 0x947998): with the guard of
# fz_e_1 (t2k_guard_or_free_all) they come to Rust.
# Item of TELAS: the font code. In the game (FONT, fog_of_war.rs) t2k_scaler_new runs at each font load and when the
# bold bits change ((sfnt mem, font, &err)), t2k_delete_t2k at the unload and on that change ((scaler, &err)) and
# t2k_purge_memory after each glyph drawn ((scaler, 1, &err)). Path in the game: open the game.
# Conventions checked in the disassembly and at the call sites: all cdecl (plain ret, the caller pops):
# - 0x93dd90 t2k_scaler_new(mem, font, status) -> scaler. Prologue push ebp; mov ebp, esp; mov eax, [ebp+8] (6 bytes).
# - 0x93fa90 t2k_delete_t2k(scaler, status). Prologue push ebp; mov ebp, esp; mov eax, [ebp+8] (6 bytes).
# - 0x93e780 t2k_purge_memory(scaler, level, status). Prologue push ebp; mov ebp, esp; mov eax, [ebp+8] (6 bytes).
# The three are the same bytes in cm0102-1080.exe (whole routines); no relative instruction in the prologues.
# Depends on fz_e_1 (the guard, free_t2k_record) and fz_e_2 (TT_FONT_HINTER_PARAMS).
# Comparers: only the original (they allocate or free).
SAVE = False
TELAS = True
ROTINAS = [('t2k_scaler_new', 0x93dd90, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x08]),
           ('t2k_delete_t2k', 0x93fa90, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x08]),
           ('t2k_purge_memory', 0x93e780, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x08])]
_A = 'library_without_asserts'
DOCS = ('a T2K: o construtor, a liberação e a limpeza de memória do escalador',
        'the T2K: the scaler\'s constructor, release and memory purge',
        [('t2k_scaler_new', 't2k_scaler_new', '0x93dd90', _A, 'cdecl',
          'regra: um escalador para a fonte: as duas palavras mágicas, tudo vazio, os tamanhos ajustados −1 e a tabela de 0x95 dwords em −1; a plataforma e a codificação do cmap da fonte em 0xffff; sem contexto, o erro 0x2710 sem guarda; com contexto, a guarda do setjmp',
          'rule: a scaler for the font: the two magic words, everything empty, the hinted sizes −1 and the table of 0x95 dwords at −1; the font\'s cmap platform and encoding at 0xffff; without a context, the error 0x2710 with no guard; with one, the setjmp guard'),
         ('t2k_delete_t2k', 't2k_delete_t2k', '0x93fa90', _A, 'cdecl',
          'regra: libera o escalador e tudo o que ele tem (a limpeza no nível 2, o bloco dos parâmetros do ajustador da fonte, os dois blocos de trabalho, o cache de bits, os espaços de rascunho do contexto); palavras mágicas erradas dão o erro 0x2717; sob a guarda do setjmp',
          'rule: frees the scaler and everything it holds (the purge at level 2, the font\'s hinter parameters block, the two work blocks, the bit cache, the context\'s scratch buffers); wrong magic words give the error 0x2717; under the setjmp guard'),
         ('t2k_purge_memory', 't2k_purge_memory', '0x93e780', _A, 'cdecl',
          'regra: a memória do glifo do escalador liberada até o nível pedido (t2k_purge_memory_internal), sob a guarda do setjmp',
          'rule: the scaler\'s glyph memory freed down to the level asked (t2k_purge_memory_internal), under the setjmp guard')])
CAMPOS = []
INTERESSA = []
