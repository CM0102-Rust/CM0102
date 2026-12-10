# the shared return-zero: the season reset test and the kit test (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x48ce70 shared_return_zero: 33 c0 c3 90 90; ret 0x0; returns 0 (u32)
SAVE = False
ROTINAS = [('comp_shared_return_zero', 0x48ce70, [0x33, 0xc0, 0xc3, 0x90, 0x90])]
_F = None
DOCS = ('o devolve-zero compartilhado: o teste de reinício de temporada e o do uniforme',
        'the shared return-zero: the season reset test and the kit test',
        [
         ('comp_shared_return_zero', 'shared_return_zero', '0x48ce70', 'comp.cpp', 'thiscall, ret 0',
          'corpo compartilhado que devolve 0: o teste de reinício de temporada que a passagem de temporada do jogo pede a toda competição (diferente de 0: a competição é pulada) e o teste de cada uniforme na escolha do uniforme',
          "shared body that returns 0: the season reset test the game's season pass asks of every competition (non-zero: the competition is skipped) and the test of each kit in the kit choice"),
        ])
CAMPOS = []
INTERESSA = []
