# a club's or national team's status in a competition without its own rule (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x48c6c0 Comp::update_staff_records_for_status: 33 c0 c2 18 00; ret 0x18; returns 0 (u32)
# - 0x4011c0 Comp::get_qualification_status: 66 33 c0 c2 04 00; ret 0x4; returns 0 (u16)
# - 0x4011d0 Comp::get_qualification_status_change: 32 c0 c2 04 00; ret 0x4; returns 0 (u8)
SAVE = False
ROTINAS = [('comp_update_staff_records_for_status', 0x48c6c0, [0x33, 0xc0, 0xc2, 0x18, 0x00]), ('comp_get_qualification_status', 0x4011c0, [0x66, 0x33, 0xc0, 0xc2, 0x04, 0x00]), ('comp_get_qualification_status_change', 0x4011d0, [0x32, 0xc0, 0xc2, 0x04, 0x00])]
_F = None
DOCS = ('a situação de um clube ou seleção numa competição sem regra própria',
        "a club's or national team's status in a competition without its own rule",
        [
         ('comp_update_staff_records_for_status', 'Comp::update_staff_records_for_status', '0x48c6c0', 'comp.cpp', 'thiscall, ret 0x18',
          'atualização dos registros do técnico pela situação do clube numa competição sem regra própria: nada (devolve 0)',
          "staff record update for a club's status in a competition without its own rule: nothing (returns 0)"),
         ('comp_get_qualification_status', 'Comp::get_qualification_status', '0x4011c0', 'african_nations.cpp', 'thiscall, ret 0x4',
          'código de expectativa de uma seleção numa competição sem regra própria: 0 (só a palavra baixa); lido nas expectativas da temporada da seleção principal',
          'expectation code of a national team in a competition without its own rule: 0 (low word only); read by the senior national team season expectations'),
         ('comp_get_qualification_status_change', 'Comp::get_qualification_status_change', '0x4011d0', 'african_nations.cpp', 'thiscall, ret 0x4',
          'nota do técnico de uma seleção numa competição sem regra própria: 0, sem mudança (no byte baixo); lida na avaliação da seleção (confiança −250) e nas telas',
          'grade of a national team manager in a competition without its own rule: 0, no change (low byte); read by the national team review (confidence −250) and by screens'),
        ])
CAMPOS = []
INTERESSA = []
