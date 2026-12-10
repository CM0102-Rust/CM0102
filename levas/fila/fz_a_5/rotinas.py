# the fixed draw slot of the leagues and the shared return-true (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x4011e0 League::get_fixed_draw_slot: 0c ff c2 04 00; ret 0x4; returns 0xff (u8)
# - 0x4011f0 shared_noop_ret8: c2 08 00 90 90; ret 0x8; empty
# - 0x404480 shared_return_true: b8 01 00 00 00; ret 0x0; returns 1 (u32)
SAVE = False
ROTINAS = [('league_get_fixed_draw_slot', 0x4011e0, [0x0c, 0xff, 0xc2, 0x04, 0x00]), ('shared_noop_ret8', 0x4011f0, [0xc2, 0x08, 0x00, 0x90, 0x90]), ('shared_return_true', 0x404480, [0xb8, 0x01, 0x00, 0x00, 0x00])]
_F = None
DOCS = ('a casa fixa no sorteio das ligas e o devolve-verdadeiro compartilhado',
        'the fixed draw slot of the leagues and the shared return-true',
        [
         ('league_get_fixed_draw_slot', 'League::get_fixed_draw_slot', '0x4011e0', 'african_nations.cpp', 'thiscall, ret 0x4',
          'casa fixa de um clube no sorteio da tabela numa liga sem regra própria: nenhuma (−1 no byte baixo); só lida no sorteio de uma liga com a marca das casas fixas, e essas ligas a substituem',
          'fixed slot of a club in the fixture draw of a league without its own rule: none (−1 in the low byte); only read by the draw of a league with the fixed slots flag, and those leagues override it'),
         ('shared_noop_ret8', 'shared_noop_ret8', '0x4011f0', 'african_nations.cpp', 'thiscall, ret 0x8',
          'corpo vazio que descarta dois argumentos: a gravação da casa fixa no sorteio das ligas sem regra própria e um método da entidade disciplinar base',
          'empty body that drops two arguments: the fixed slot write of the leagues without their own rule and a method of the base ruling body'),
         ('shared_return_true', 'shared_return_true', '0x404480', 'arg_prm.cpp', 'thiscall, ret 0',
          'corpo compartilhado que devolve 1: o país-sede (Eurocopa, Olimpíadas, Copa do Mundo) e o acesso automático e o rebaixamento de ligas da Argentina, Alemanha, Espanha, Suécia e Turquia',
          'shared body that returns 1: the host country (European Championship, Olympics, World Cup) and the automatic promotion and relegation of leagues of Argentina, Germany, Spain, Sweden and Turkey'),
        ])
CAMPOS = []
INTERESSA = []
