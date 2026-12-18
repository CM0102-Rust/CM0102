# The last three bodies of the whole-exe scoreboard (16/12/2026, after batch 386): tiny default virtual methods,
# each confirmed in the disassembly of cm0102.exe and cm0102-1080.exe (the same bytes), the vtable slots from
# rust/src/motor/vtables.rs. The prologue is the whole body (5 bytes, no relative instruction). All are
# thiscall-compatible: ecx unused, the stack popped by ret N. The standalone exe already had them in exe/src/fora.rs.
# - 0x5839d0 shared_return_zero_ret8: 33 c0 c2 08 00; xor eax, eax; ret 0x8; vtable slot 0x60 of the European cups
#   (counts_for_fixture_clash: no fixture clash counts); returns 0 (u32)
# - 0x5b9430 stub_return_zero_ret4: 33 c0 c2 04 00; xor eax, eax; ret 0x4; vtable slot 0x64 (the French CFA and others);
#   returns 0 (u32)
# - 0x5c6b60 Friendly::add_result: 33 c0 c2 08 00; xor eax, eax; ret 0x8; the friendlies keep no results; returns 0
SAVE = False
ROTINAS = [('shared_return_zero_ret8', 0x5839d0, [0x33, 0xc0, 0xc2, 0x08, 0x00]), ('stub_return_zero_ret4', 0x5b9430, [0x33, 0xc0, 0xc2, 0x04, 0x00]), ('friendly_add_result', 0x5c6b60, [0x33, 0xc0, 0xc2, 0x08, 0x00])]
_F = None
DOCS = ('os três últimos corpos mínimos: o choque de datas das copas europeias, o padrão que devolve zero e o resultado do amistoso',
        'the last three tiny bodies: the European cups\' fixture clash, the zero default and the friendly\'s result',
        [
         ('shared_return_zero_ret8', 'shared_return_zero_ret8', '0x5839d0', 'european_cup.cpp', 'thiscall, ret 0x8',
          'choque de datas nas copas europeias: nenhum conta (devolve 0, descarta dois argumentos)',
          'fixture clash in the European cups: none counts (returns 0, drops two arguments)'),
         ('stub_return_zero_ret4', 'stub_return_zero_ret4', '0x5b9430', 'fra_cfa.cpp', 'thiscall, ret 0x4',
          'método padrão que devolve 0 e descarta um argumento (o CFA francês e outras)',
          'default method that returns 0 and drops one argument (the French CFA and others)'),
         ('friendly_add_result', 'Friendly::add_result', '0x5c6b60', 'friendly.cpp', 'thiscall, ret 0x8',
          'resultado de um amistoso: não é guardado (devolve 0)',
          'a friendly\'s result: not kept (returns 0)'),
        ])
CAMPOS = []
INTERESSA = []
