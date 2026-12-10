# Three out-of-line contract accessors of game.cpp (reader fz_d, 10/12/2026). Each is a 4-byte routine (mov; ret)
# followed by alignment nops; the 5-byte detour covers the first nop (no jump lands at +3 or +4: refs.py), as tel09_1
# did for the staff_screens.cpp accessors (0x8857b0...). thiscall(contract), ret 0, no stack use.
# - 0x5d5a30 contract_get_playing_time_mood: mov al, [ecx+0x3d]; ret (contract::HAPPINESS, signed byte in AL).
# - 0x5d5a40 contract_get_rotation_complaints: mov al, [ecx+0x3e]; ret (contract::UNHAPPY_FLAG).
# - 0x5d5a50 contract_get_status_flags: mov eax, [ecx+0x45]; ret (contract::GRIEVANCES, the dword).
# Callers (refs.py): game_daily_staff_update 0x5ce2d0 (0x5d4a5c, 0x5d4a67, 0x5d57ef) and the staff profile's Transfer
# tab 0x87dd80 (0x882015..0x8850d0, 47 sites); both already in Rust and reading the fields by name. So the
# accessors run only inside the originals: in the comparison (CM_COMPARAR), when the comparer of 0x5ce2d0 runs the
# original day, every day; and when the Transfer tab's comparer draws the original. Never in the Rust career: no
# mutation can be caught there (SEM_MUTACAO.txt).
# Comparer: compare_value! (the value side by side). Same bytes in cm0102-1080.exe (whole routines).
SAVE = False
ROTINAS = [('contract_get_playing_time_mood', 0x5d5a30, [0x8a, 0x41, 0x3d, 0xc3, 0x90]),
           ('contract_get_rotation_complaints', 0x5d5a40, [0x8a, 0x41, 0x3e, 0xc3, 0x90]),
           ('contract_get_status_flags', 0x5d5a50, [0x8b, 0x41, 0x45, 0xc3, 0x90])]
_F = 'game.cpp'
DOCS = ('três acessos ao contrato fora de linha (game.cpp)',
        'three out-of-line contract accessors (game.cpp)',
        [('contract_get_playing_time_mood', 'contract_get_playing_time_mood', '0x5d5a30', _F, 'thiscall',
          'O humor do contrato pelo tempo de jogo (+0x3d, byte com sinal).', "The contract's playing-time mood (+0x3d, signed byte)."),
         ('contract_get_rotation_complaints', 'contract_get_rotation_complaints', '0x5d5a40', _F, 'thiscall',
          'O byte das queixas de rodízio do contrato (+0x3e).', "The contract's rotation complaints byte (+0x3e)."),
         ('contract_get_status_flags', 'contract_get_status_flags', '0x5d5a50', _F, 'thiscall',
          'Os bits de queixa e de transferência do contrato (+0x45, a palavra dupla inteira).', "The contract's grievance and transfer bits (+0x45, the whole dword).")])
CAMPOS = []
INTERESSA = []
