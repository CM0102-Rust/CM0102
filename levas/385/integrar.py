"""Integra a 385a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('comp_shared_noop_ret4', 4771488, [194, 4, 0, 144, 144]), ('comp_shared_return_zero_ret4', 4771504, [51, 192, 194, 4, 0]), ('shared_noop_ret4', 5780592, [194, 4, 0, 144, 144]), ('comp_get_match_importance', 4769264, [176, 20, 194, 12, 0]), ('comp_create_schedule', 4769440, [51, 192, 194, 16, 0]), ('comp_announce_team_status', 4769456, [51, 192, 194, 20, 0]), ('database_free_all_tables', 5406848, [161, 164, 35, 174, 0]), ('load_database_from_files', 5393744, [139, 68, 36, 8, 139, 76, 36, 4]), ('comp_add_result', 4769424, [184, 1, 0, 0, 0]), ('comp_check_complete', 4771424, [50, 192, 194, 8, 0]), ('comp_update_for_date', 4771456, [176, 1, 194, 8, 0]), ('award_write_news', 4271808, [194, 12, 0, 144, 144]), ('ruling_body_is_one_booking_from_ban', 8288336, [51, 192, 194, 16, 0]), ('comp_shared_return_one', 4771472, [184, 1, 0, 0, 0]), ('comp_update_staff_records_for_status', 4769472, [51, 192, 194, 24, 0]), ('comp_get_qualification_status', 4198848, [102, 51, 192, 194, 4, 0]), ('comp_get_qualification_status_change', 4198864, [50, 192, 194, 4, 0]), ('league_get_fixed_draw_slot', 4198880, [12, 255, 194, 4, 0]), ('shared_noop_ret8', 4198896, [194, 8, 0, 144, 144]), ('shared_return_true', 4211840, [184, 1, 0, 0, 0]), ('comp_get_table_layout_type', 4776320, [176, 2, 195, 144, 144]), ('aus_nsl_get_table_layout_type', 4264112, [176, 3, 195, 144, 144]), ('comp_shared_return_zero', 4771440, [51, 192, 195, 144, 144]), ('date_get_day', 4524656, [102, 139, 1, 195, 144]), ('date_get_year', 4524672, [102, 139, 65, 2, 195]), ('shared_noop_ret0_5a8f60', 5934944, [195, 144, 144, 144, 144]), ('sco_first_advance_stage', 8319600, [129, 236, 0, 2, 0, 0]), ('sco_first_create_playoff_group', 8319808, [106, 255, 104, 158, 11, 150, 0]), ('contract_get_playing_time_mood', 6117936, [138, 65, 61, 195, 144]), ('contract_get_rotation_complaints', 6117952, [138, 65, 62, 195, 144]), ('contract_get_status_flags', 6117968, [139, 65, 69, 195, 144])]
BASE = 6566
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
