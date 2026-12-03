"""Integra a 365a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('construct_ita_ser_c2a', 6631056, [106, 255, 104, 217, 187, 149, 0]), ('construct_ita_ser_c2b', 6648656, [106, 255, 104, 121, 188, 149, 0]), ('ita_ser_c2a_create_table', 6634128, [129, 236, 0, 2, 0, 0]), ('ita_ser_c2a_set_up_rules', 6634384, [83, 86, 139, 241, 178, 3]), ('ita_ser_c2b_create_table', 6651728, [129, 236, 0, 2, 0, 0]), ('ita_ser_c2b_set_up_rules', 6651984, [83, 86, 139, 241, 178, 3]), ('ita_ser_c2a_create_schedule', 6631840, [138, 68, 36, 4, 129, 236, 0, 2, 0, 0]), ('ita_ser_c2b_create_schedule', 6649440, [138, 68, 36, 4, 129, 236, 0, 2, 0, 0]), ('ita_ser_c2a_start_new_season', 6634560, [129, 236, 0, 2, 0, 0]), ('ita_ser_c2b_start_new_season', 6652160, [129, 236, 0, 2, 0, 0]), ('ita_ser_c2a_advance_stage', 6635008, [139, 81, 44, 139, 65, 48]), ('ita_ser_c2a_create_play_off_stages', 6635152, [106, 255, 104, 44, 188, 149, 0]), ('ita_ser_c2b_advance_stage', 6652608, [139, 81, 44, 139, 65, 48]), ('ita_ser_c2b_create_playoff_stages', 6652752, [106, 255, 104, 204, 188, 149, 0]), ('ita_ser_c2a_set_club_progress', 6636720, [139, 68, 36, 4, 139, 73, 8]), ('ita_ser_c2b_set_club_progress', 6653504, [139, 68, 36, 4, 139, 73, 8]), ('ita_ser_c2a_set_up_fixed_fixtures', 6636992, [106, 255, 104, 78, 188, 149, 0]), ('ita_ser_c2b_set_up_fixed_fixtures', 6653776, [106, 255, 104, 238, 188, 149, 0]), ('construct_ita_ser_c2c', 6665440, [106, 255, 104, 25, 189, 149, 0]), ('ita_ser_c2c_create_table', 6668512, [129, 236, 0, 2, 0, 0]), ('ita_ser_c2c_set_up_rules', 6668768, [83, 86, 139, 241, 178, 3]), ('ita_ser_c2c_create_schedule', 6666224, [138, 68, 36, 4, 129, 236, 0, 2, 0, 0]), ('ita_ser_c2c_start_new_season', 6668944, [129, 236, 0, 2, 0, 0]), ('ita_ser_c2c_advance_stage', 6669392, [139, 81, 44, 139, 65, 48]), ('ita_ser_c2c_create_playoff_stages', 6669536, [106, 255, 104, 108, 189, 149, 0]), ('ita_ser_c2c_set_club_progress', 6670288, [139, 68, 36, 4, 139, 73, 8]), ('ita_ser_c2c_set_up_fixed_fixtures', 6670560, [106, 255, 104, 142, 189, 149, 0]), ('ita_ser_a_exchange_serie_d_clubs', 6562240, [129, 236, 20, 2, 0, 0]), ('ita_ser_a_regroup_serie_c2_clubs', 6563728, [161, 128, 245, 156, 0])]
BASE = 6211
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
