# the base competition's defaults that no live competition uses (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x48c690 Comp::add_result: b8 01 00 00 00; ret 0x8; returns 1 (u32)
# - 0x48ce60 Comp::check_complete: 32 c0 c2 08 00; ret 0x8; returns 0 (u8)
# - 0x48ce80 Comp::update_for_date: b0 01 c2 08 00; ret 0x8; returns 1 (u8)
SAVE = False
ROTINAS = [('comp_add_result', 0x48c690, [0xb8, 0x01, 0x00, 0x00, 0x00]), ('comp_check_complete', 0x48ce60, [0x32, 0xc0, 0xc2, 0x08, 0x00]), ('comp_update_for_date', 0x48ce80, [0xb0, 0x01, 0xc2, 0x08, 0x00])]
_F = None
DOCS = ('os métodos padrão da competição base que nenhuma competição viva usa',
        "the base competition's defaults that no live competition uses",
        [
         ('comp_add_result', 'Comp::add_result', '0x48c690', 'comp.cpp', 'thiscall, ret 0x8',
          'resultado padrão da competição base: aceita o resultado (devolve 1) sem registrar nada; só a tabela virtual da própria Comp o tem, e toda competição viva (liga, copa e subclasses) o substitui',
          "default result of the base competition: accepts the result (returns 1) without recording anything; only Comp's own vtable holds it, and every live competition (league, cup and subclasses) overrides it"),
         ('comp_check_complete', 'Comp::check_complete', '0x48ce60', 'comp.cpp', 'thiscall, ret 0x8',
          'teste de conclusão da competição base: nunca concluída (devolve 0 no byte baixo); só a tabela virtual da própria Comp o tem',
          "completion test of the base competition: never complete (returns 0 in the low byte); only Comp's own vtable holds it"),
         ('comp_update_for_date', 'Comp::update_for_date', '0x48ce80', 'comp.cpp', 'thiscall, ret 0x8',
          'atualização diária da competição base: nada a fazer, devolve 1 (sucesso) no byte baixo; só a tabela virtual da própria Comp a tem',
          "daily update of the base competition: nothing to do, returns 1 (success) in the low byte; only Comp's own vtable holds it"),
        ])
CAMPOS = []
INTERESSA = []
