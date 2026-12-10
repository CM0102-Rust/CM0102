# the defaults of the award and ruling body bases and the shared return-one (reader fz_a, 10/12/2026). Tiny default virtual methods, each confirmed in the disassembly of cm0102.exe
# (bytes, ret N; the vtable slots that hold it found by scanning .rdata for the address). The prologue is the whole
# body plus the alignment padding, cut at an instruction boundary of at least 5 bytes (precedent: 0x81b850,
# c3 90 90 90 90); no relative instruction. All are thiscall-compatible: ecx unused, the stack popped by ret N.
# - 0x412ec0 AWARD::write_news: c2 0c 00 90 90; ret 0xc; empty
# - 0x7e7850 RulingBody::is_one_booking_from_ban: 33 c0 c2 10 00; ret 0x10; returns 0 (u32)
# - 0x48ce90 shared_return_one: b8 01 00 00 00; ret 0x0; returns 1 (u32)
SAVE = False
ROTINAS = [('award_write_news', 0x412ec0, [0xc2, 0x0c, 0x00, 0x90, 0x90]), ('ruling_body_is_one_booking_from_ban', 0x7e7850, [0x33, 0xc0, 0xc2, 0x10, 0x00]), ('comp_shared_return_one', 0x48ce90, [0xb8, 0x01, 0x00, 0x00, 0x00])]
_F = None
DOCS = ('os métodos padrão das bases do prêmio e da entidade disciplinar e o devolve-1 compartilhado',
        'the defaults of the award and ruling body bases and the shared return-one',
        [
         ('award_write_news', 'AWARD::write_news', '0x412ec0', 'award_manager.cpp', 'thiscall, ret 0xc',
          'notícia do prêmio base: não faz nada (cada classe de prêmio escreve a sua); só a tabela virtual da base AWARD a tem',
          'news of the base award: does nothing (each award class writes its own); only the AWARD base vtable holds it'),
         ('ruling_body_is_one_booking_from_ban', 'RulingBody::is_one_booking_from_ban', '0x7e7850', 'ruling_body.cpp', 'thiscall, ret 0x10',
          'a entidade disciplinar base nunca diz que um jogador está a um cartão da suspensão (devolve 0); só a tabela virtual da base RulingBody a tem, e as 43 regras disciplinares a substituem',
          'the base ruling body never reports a player one booking away from a ban (returns 0); only the RulingBody base vtable holds it, and the 43 discipline rules override it'),
         ('comp_shared_return_one', 'shared_return_one', '0x48ce90', 'comp.cpp', 'thiscall, ret 0',
          'corpo compartilhado que devolve 1: as regras padrão (Comp, amistoso e as duas subcompetições da França) e a escolha do uniforme, que só o chama depois de um shared_return_zero diferente de 0, o que nunca acontece',
          'shared body that returns 1: the default rule set-up (Comp, Friendly and the two France sub-competitions) and the kit choice, which only calls it after a shared_return_zero other than 0, which never happens'),
        ])
CAMPOS = []
INTERESSA = []
