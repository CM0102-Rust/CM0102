# the friendly's defaults: importance, schedule and announcement (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x48c5f0 Comp::get_match_importance: b0 14 c2 0c 00; ret 0xc; returns 20 (u8)
# - 0x48c6a0 Comp::create_schedule: 33 c0 c2 10 00; ret 0x10; returns 0 (usize)
# - 0x48c6b0 Comp::announce_team_status: 33 c0 c2 14 00; ret 0x14; returns 0 (u32)
SAVE = False
ROTINAS = [('comp_get_match_importance', 0x48c5f0, [0xb0, 0x14, 0xc2, 0x0c, 0x00]), ('comp_create_schedule', 0x48c6a0, [0x33, 0xc0, 0xc2, 0x10, 0x00]), ('comp_announce_team_status', 0x48c6b0, [0x33, 0xc0, 0xc2, 0x14, 0x00])]
_F = None
DOCS = ('os métodos padrão do amistoso: importância, calendário e anúncio',
        "the friendly's defaults: importance, schedule and announcement",
        [
         ('comp_get_match_importance', 'Comp::get_match_importance', '0x48c5f0', 'comp.cpp', 'thiscall, ret 0xc',
          'importância de uma partida numa competição sem regra própria: 20 (no byte baixo); usada pelo amistoso e por competições sem a sua, mas o único leitor (o registro do jogo para o técnico) pula os amistosos',
          "importance of a match in a competition without its own rule: 20 (in the low byte); used by the friendly and competitions without their own, but the only reader (the manager's match record) skips friendlies"),
         ('comp_create_schedule', 'Comp::create_schedule', '0x48c6a0', 'comp.cpp', 'thiscall, ret 0x10',
          'calendário de uma competição sem o seu: nenhum (devolve nulo, sem escrever as saídas); usado pelo amistoso e por competições sem o seu',
          'schedule of a competition without its own: none (returns null, writes no output); used by the friendly and competitions without their own'),
         ('comp_announce_team_status', 'Comp::announce_team_status', '0x48c6b0', 'comp.cpp', 'thiscall, ret 0x14',
          'anúncio da situação de um time numa competição sem o seu: nada (devolve 0)',
          'team status announcement in a competition without its own: nothing (returns 0)'),
        ])
CAMPOS = []
INTERESSA = []
