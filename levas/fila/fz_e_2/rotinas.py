# The T2K (library_without_asserts): the TrueType font object's constructor and release (truetype.c) and the
# interpreter's entry (fnt.c) (reader fz_e, 10/12/2026). The three stayed in the exe because they call setjmp (the
# CRT _setjmp3 0x947998): with the guard of fz_e_1 (t2k_setjmp_guard) they come to Rust.
# Item of TELAS: the font code. In the game tt_font_new runs at each font load (FONT::load_font_file: (mem, 2, 0,
# stream, style or 0, &err)), tt_font_free at the unload and when the bold bits change (FONT, (font, &err)), and
# tt_interpreter_run at each font load (tt_exec_create runs the fpgm of symbol.ttf; the prep and the glyph programs
# only with grid fitting, which the game does not use: T2K_RenderGlyph cmd 2). Path in the game: open the game.
# Conventions checked in the disassembly and at the call sites: all cdecl (plain ret, the caller pops):
# - 0x942ff0 tt_font_new(mem, kind, ttc_index, stream, style, status) -> font. Prologue push ebp; mov ebp, esp; mov
#   eax, [ebp+0x1c] (6 bytes).
# - 0x943f30 tt_font_free(font, status). Prologue push ebp; mov ebp, esp; push ecx; mov eax, [ebp+0xc] (7 bytes).
# - 0x937090 tt_interpreter_run(zones, start, end, global, trace) -> 0 or the error code (t2k_run_program in the
#   motor: (zones, start, end, global, 0)). Prologue push ebp; mov ebp, esp; sub esp, 0xa0 (9 bytes). The setjmp here
#   is on the local state's own jump buffer (+0x5a), not the context's.
# The three are the same bytes in cm0102-1080.exe (whole routines); no relative instruction in the prologues.
# Depends on fz_e_1 (t2k_setjmp_guard, t2k_guarded, t2k_guard_or_free_all, free_t2k_record).
# Comparers: only the original (they allocate, free or run programs).
SAVE = False
TELAS = True
ROTINAS = [('tt_font_new', 0x942ff0, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x1c]),
           ('tt_font_free', 0x943f30, [0x55, 0x8b, 0xec, 0x51, 0x8b, 0x45, 0x0c]),
           ('tt_interpreter_run', 0x937090, [0x55, 0x8b, 0xec, 0x81, 0xec, 0xa0, 0x00, 0x00, 0x00])]
_A = 'library_without_asserts'
DOCS = ('a T2K: o construtor e a liberação do objeto da fonte TrueType e a entrada do interpretador',
        'the T2K: the TrueType font object\'s constructor and release and the interpreter\'s entry',
        [('tt_font_new', 'tt_font_new', '0x942ff0', _A, 'cdecl',
          'regra: o objeto da fonte sobre o fluxo do arquivo: as tabelas zeradas, o estilo de quem chama copiado (as duas funções e os quatro parâmetros), as tabelas lidas quando o tipo é 2 (TrueType) e a contagem de glifos guardada; com o ponteiro do status, a guarda do setjmp no contexto (defeito: com outro tipo a contagem lê o maxp nulo)',
          'rule: the font object over the file stream: the tables zeroed, the caller\'s style copied (the two functions and the four parameters), the tables read when the kind is 2 (TrueType) and the glyph count kept; with the status pointer, the setjmp guard on the context (defect: with another kind the count reads the null maxp)'),
         ('tt_font_free', 'tt_font_free', '0x943f30', _A, 'cdecl',
          'regra: libera o objeto da fonte com todas as tabelas que leu, cada uma com o próprio contexto (coleção, diretório e entradas, head, hhea, vhea, hmtx, vmtx, maxp, loca, cmap, kern com as subtabelas), o contexto de ajuste e o registro; com o ponteiro do status, a guarda do setjmp',
          'rule: frees the font object with every table it read, each with its own context (collection, directory and entries, head, hhea, vhea, hmtx, vmtx, maxp, loca, cmap, kern with its subtables), the hinting context and the record; with the status pointer, the setjmp guard'),
         ('tt_interpreter_run', 'tt_interpreter_run', '0x937090', _A, 'cdecl',
          'regra: roda um programa TrueType sobre a zona do glifo com um estado local novo (vetores (1, 0), as funções de mover, projetar e ler os valores de controle); fora do programa da fonte, nada roda com até 1 pixel por em nem quando o pixel esticado não passa de 1; o erro 0x1102 quando a tabela dos opcodes não é a esperada; o laço com ou sem o gancho de rastro; devolve 0 ou o código do erro do setjmp',
          'rule: runs a TrueType program over the glyph zone with a fresh local state (vectors (1, 0), the move, project and control value reader functions); outside the font program nothing runs at 1 pixel per em or less nor when a stretched pixel is not above 1; the error 0x1102 when the opcode table is not the expected one; the loop with or without the trace hook; returns 0 or the setjmp error code')])
CAMPOS = []
INTERESSA = []
