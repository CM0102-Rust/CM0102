# The T2K (library_without_asserts): the setjmp guard of the entry points, and the input stream's two constructors and
# its release (T2K t2kstrm.c; reader fz_e, 10/12/2026). The three stayed in the exe because they call setjmp
# (0x947998, the CRT _setjmp3) with a status pointer: this item brings the guard to Rust (t2k_setjmp_guard, a naked
# frame of assembly that calls the exe's _setjmp3 and then the Rust body; the longjmp comes back to it), used by
# fz_e_2, fz_e_3 and fz_e_4 too.
# Item of TELAS: the font code. In the game input_stream_new_from_buffer runs at each font load (FONT::load_font_file,
# with &err), input_stream_new for each table stream (tt_open_table_stream, without status: no guard) and
# input_stream_free at the unload (with &err) and after each table read (without). Path in the game: open the game.
# Conventions checked at the call sites: all cdecl (plain ret, the caller pops):
# - 0x941630 input_stream_new(mem, &source, offset, length, scratch, status) -> stream (0x9422d0 tt_open_table_stream
#   pushes 0, 0 for scratch and status). Prologue push ebp; mov ebp, esp; mov eax, [ebp+0x1c] (6 bytes).
# - 0x9416c0 input_stream_new_from_buffer(mem, data, size, status) -> stream (FONT, fog_of_war.rs: (mem, data, size,
#   &err)). Prologue push ebp; mov ebp, esp; mov eax, [ebp+0x14] (6 bytes).
# - 0x941760 input_stream_free(stream, status) (FONT with &err; t2k_stream_close with 0). Prologue push ebp; mov ebp,
#   esp; push esi; mov esi, [ebp+8] (7 bytes).
# The three are the same bytes in cm0102-1080.exe (whole routines); no relative instruction in the prologues.
# Comparers: only the original (they allocate or free).
SAVE = False
TELAS = True
ROTINAS = [('input_stream_new', 0x941630, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x1c]),
           ('input_stream_new_from_buffer', 0x9416c0, [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x14]),
           ('input_stream_free', 0x941760, [0x55, 0x8b, 0xec, 0x56, 0x8b, 0x75, 0x08])]
_A = 'library_without_asserts'
DOCS = ('a T2K: a guarda do setjmp das entradas e os construtores e a liberação do fluxo de entrada',
        'the T2K: the setjmp guard of the entry points and the input stream\'s constructors and release',
        [('input_stream_new', 'input_stream_new', '0x941630', _A, 'cdecl',
          'regra: um fluxo sobre um trecho dos dados de outro fluxo (do deslocamento, com o tamanho dado), o registro de 29 bytes tirado do espaço de rascunho 2 ou alocado; com o ponteiro do status, a guarda do setjmp no contexto (erro: o código no status, todos os blocos do contexto liberados e nulo)',
          'rule: a stream over a slice of another stream\'s data (from the offset, with the given length), the 29-byte record taken from scratch slot 2 or allocated; with the status pointer, the setjmp guard on the context (error: the code in the status, every block of the context freed and null)'),
         ('input_stream_new_from_buffer', 'input_stream_new_from_buffer', '0x9416c0', _A, 'cdecl',
          'regra: um fluxo sobre um buffer que fica com quem chama (o arquivo da fonte lido para a memória), da posição 0 ao tamanho; com o ponteiro do status, a guarda do setjmp no contexto',
          'rule: a stream over a buffer the caller keeps (the font file read into memory), from position 0 to the size; with the status pointer, the setjmp guard on the context'),
         ('input_stream_free', 'input_stream_free', '0x941760', _A, 'cdecl',
          'regra: libera o fluxo: com os dados quando é dono deles; o fluxo do espaço de rascunho 2 só devolve o espaço; nada para nulo; com o ponteiro do status, a guarda do setjmp no contexto do fluxo',
          'rule: frees the stream: with its data when it owns them; the stream of scratch slot 2 only gives the slot back; nothing for null; with the status pointer, the setjmp guard on the stream\'s context')])
CAMPOS = []
INTERESSA = []
