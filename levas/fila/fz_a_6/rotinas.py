# the table layout of the competition history (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x48e180 Comp::get_table_layout_type: b0 02 c3 90 90; ret 0x0; returns 2 (u8)
# - 0x4110b0 AusNsl::get_table_layout_type: b0 03 c3 90 90; ret 0x0; returns 3 (u8)
SAVE = False
ROTINAS = [('comp_get_table_layout_type', 0x48e180, [0xb0, 0x02, 0xc3, 0x90, 0x90]), ('aus_nsl_get_table_layout_type', 0x4110b0, [0xb0, 0x03, 0xc3, 0x90, 0x90])]
_F = None
DOCS = ('o leiaute das tabelas do histórico das competições',
        'the table layout of the competition history',
        [
         ('comp_get_table_layout_type', 'Comp::get_table_layout_type', '0x48e180', 'comp.cpp', 'thiscall, ret 0',
          'leiaute padrão da tabela de uma competição: 2 (no byte baixo); lido pelas telas do histórico da competição (a aba dos campeões e as colunas)',
          'default table layout of a competition: 2 (low byte); read by the competition history screens (the Winners tab and its columns)'),
         ('aus_nsl_get_table_layout_type', 'AusNsl::get_table_layout_type', '0x4110b0', 'aus_nsl.cpp', 'thiscall, ret 0',
          'leiaute da tabela da NSL australiana, das Olimpíadas e da Copa do Mundo: 3 (no byte baixo), outras colunas nas telas do histórico',
          'table layout of the Australian NSL, the Olympics and the World Cup: 3 (low byte), another column set in the history screens'),
        ])
CAMPOS = []
INTERESSA = []
