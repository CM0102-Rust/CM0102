"""Integra a 369a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('ger_first_create_table', 6140464, [129, 236, 0, 2, 0, 0]), ('ger_first_split_regional_north_south', 6142928, [85, 139, 236, 131, 228, 248]), ('hol_cup_select_entrants', 6244384, [129, 236, 184, 6, 0, 0]), ('hol_cup_update_for_date', 6242336, [129, 236, 0, 2, 0, 0]), ('den_cup_set_up_rounds', 5576368, [86, 139, 241, 106, 0]), ('ger_lge_cup_set_up_rounds', 6146960, [86, 139, 241, 106, 0]), ('ger_cup_club_in_higher_division', 6134064, [161, 76, 245, 156, 0]), ('hol_cup_set_club_progress', 6247312, [139, 68, 36, 4, 139, 73, 8]), ('hol_cup_build_fate_news_text', 6241360, [138, 68, 36, 12, 60, 19]), ('bel_second_create_schedule', 4322112, [138, 68, 36, 4, 129, 236, 0, 2, 0, 0]), ('bel_first_move_third_division_clubs', 4320400, [81, 161, 252, 173, 173, 0]), ('bel_first_process_promotion_relegation_chain', 4320896, [161, 252, 173, 173, 0]), ('bel_first_split_third_division_groups', 4321136, [161, 164, 245, 156, 0]), ('hol_first_create_schedule', 6248336, [138, 68, 36, 4, 129, 236, 0, 2, 0, 0]), ('hol_first_create_period_stage', 6253264, [106, 255, 104, 158, 173, 149, 0]), ('hol_first_update_positions_and_status', 6253856, [131, 236, 8, 83, 85]), ('bel_third_build_fate_news_text', 4338448, [83, 139, 92, 36, 16]), ('bel_third_get_club_array', 4341504, [129, 236, 0, 2, 0, 0])]
BASE = 6300
m = re.search(r'\n\}\nconst N: usize = (\d+);', s)
assert m and int(m.group(1)) == BASE, ('o motor.rs mudou desde a materialização', m and m.group(1), BASE)
# one line per routine in `routines! { .. }` (rust/src/motor.rs; read by engenharia-reversa/tabela_motor.py)
linhas = ''.join('\n    Prologue { address: %#x, bytes: &[%s] } => %s, compare_%s;' % (e, ', '.join('0x%02x' % b for b in bs), a, a)
                 for a, e, bs in ROTINAS)
s = s[:m.start()] + linhas + '\n}\nconst N: usize = %d;' % (BASE + len(ROTINAS)) + s[m.end():]
anc = 'compare_value!(compare_staff_criterion, staff_criterion, IDX_STAFF_CRITERION, () -> u32);\n'
assert s.count(anc) == 1
s = s.replace(anc, anc + '\n' + open(os.path.join(aqui, 'codigo.rs'), encoding='utf-8').read().strip('\n') + '\n')
open(p, 'w', encoding='utf-8').write(s)
print('ok')
