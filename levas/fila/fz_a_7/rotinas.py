# the default extra save and load and the empty one-argument body (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x48cea0 shared_noop_ret4_48cea0: c2 04 00 90 90; ret 0x4; empty
# - 0x48ceb0 shared_return_zero_ret4: 33 c0 c2 04 00; ret 0x4; returns 0 (u32)
# - 0x583470 shared_noop_ret4: c2 04 00 90 90; ret 0x4; empty
SAVE = False
ROTINAS = [('comp_shared_noop_ret4', 0x48cea0, [0xc2, 0x04, 0x00, 0x90, 0x90]), ('comp_shared_return_zero_ret4', 0x48ceb0, [0x33, 0xc0, 0xc2, 0x04, 0x00]), ('shared_noop_ret4', 0x583470, [0xc2, 0x04, 0x00, 0x90, 0x90])]
_F = None
DOCS = ('a gravação e a carga extras padrão e o corpo vazio de um argumento',
        'the default extra save and load and the empty one-argument body',
        [
         ('comp_shared_noop_ret4', 'shared_noop_ret4_48cea0', '0x48cea0', 'comp.cpp', 'thiscall, ret 0x4',
          'gravação extra de uma competição sem a sua: nada (descarta o argumento); também um método dos prêmios da Coreia',
          'extra save of a competition without its own: nothing (drops its argument); also a method of the Korean awards'),
         ('comp_shared_return_zero_ret4', 'shared_return_zero_ret4', '0x48ceb0', 'comp.cpp', 'thiscall, ret 0x4',
          'carga extra de uma competição sem a sua: nada, devolve 0 (descarta o argumento)',
          'extra load of a competition without its own: nothing, returns 0 (drops its argument)'),
         ('shared_noop_ret4', 'shared_noop_ret4', '0x583470', 'european_awards.cpp', 'thiscall, ret 0x4',
          'corpo vazio que descarta um argumento: o prêmio por fase das competições, a atualização diária e o registro de transferências e empréstimos das nações sem regra própria, e métodos dos prêmios e das entidades disciplinares',
          'empty body that drops one argument: the stage prize money of the competitions, the daily update and the transfer and loan records of the nations without their own rules, and methods of the awards and ruling bodies'),
        ])
CAMPOS = []
INTERESSA = []
