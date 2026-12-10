# The Date word getters and the shared empty body (club_records.cpp, Fine.cpp; reader fz_b, 10/12/2026).
# - 0x450a70 Date::get_day thiscall() ret 0: mov ax, [ecx]; ret (4 bytes + nops). Prologue 66 8b 01 c3 90 (the nop
#   after the ret completes the 5 bytes of the jmp, as the c3 90 90 90 90 destructors of the motor). Callers: only
#   club_records_write_record_news_text 0x44c650 (5 calls) and comp_stats_write_record_news_text 0x4a7f50 (1 call),
#   both already Rust (they read the date words inline): in the Rust career it is never called; in comparison mode the
#   original callers run inside their comparers and reach it. The return goes to Match_Stats::fixture_entry_matches
#   0x729500 as a short (only ax counts).
# - 0x450a80 Date::get_year thiscall() ret 0: mov ax, [ecx+2]; ret. Prologue 66 8b 41 02 c3. Same callers (call just
#   before each get_day).
# - 0x5a8f60 shared_noop_ret0_5a8f60: ret (1 byte + nops), ret 0. Prologue c3 90 90 90 90. ~450 call sites, 11
#   absolute refs (vtable slots, atexit) and one tail jmp (0x95d3d5); none expects a stack pop from it.
# The three are byte for byte the same in cm0102-1080.exe; no relative instruction in the prologues.
# Not here (see the report of fz_b): Date::get_nearest_weekday 0x54a2d0 and Date::add_weeks 0x54c770 are already Rust
# (rust/src/date.rs, adjust_week and add_weeks); player_stats_get_apps_for_club 0x7c3a40 is already Rust
# (motor/match_day.rs); the jmp thunks 0x89f700, 0x8a4830, 0x90c510 and 0x90d2e0 (add ecx, 0x5c; jmp) start with a
# jmp rel32, which the trampoline does not rebuild (build_trampoline/RELATIVAS in rust/src/detours.rs know only call
# rel32 and jcc rel8).
# Comparers: the two getters side by side on the low word; the empty body runs only the original.
SAVE = False
ROTINAS = [('date_get_day', 0x450a70, [0x66, 0x8b, 0x01, 0xc3, 0x90]),
           ('date_get_year', 0x450a80, [0x66, 0x8b, 0x41, 0x02, 0xc3]),
           ('shared_noop_ret0_5a8f60', 0x5a8f60, [0xc3, 0x90, 0x90, 0x90, 0x90])]
DOCS = ('as palavras da data e o corpo vazio compartilhado',
        'the date words and the shared empty body',
        [('date_get_day', 'Date::get_day', '0x450a70', 'club_records.cpp', 'thiscall, ret 0',
          'devolve o dia do ano da data (0 = 1º de janeiro), a palavra em +0 da Date de 8 bytes; só ax (quem chama usa como short)',
          'returns the day of the year of the date (0 = January 1st), the word at +0 of the 8-byte Date; only ax (the callers use it as a short)'),
         ('date_get_year', 'Date::get_year', '0x450a80', 'club_records.cpp', 'thiscall, ret 0',
          'devolve o ano da data, a palavra em +2 da Date de 8 bytes; só ax',
          'returns the year of the date, the word at +2 of the 8-byte Date; only ax'),
         ('shared_noop_ret0_5a8f60', 'shared_noop_ret0_5a8f60', '0x5a8f60', 'Fine.cpp', 'cdecl/thiscall sem argumentos na pilha, ret 0',
          'não faz nada: o corpo vazio compartilhado de muitos métodos virtuais, destrutores vazios e chamadas diretas',
          'does nothing: the shared empty body of many virtual methods, empty destructors and direct calls')])
CAMPOS = []
INTERESSA = []
