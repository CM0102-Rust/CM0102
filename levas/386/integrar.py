"""Integra a 386a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('construct_world_club_champ', 9605440, [106, 255, 104, 105, 94, 150, 0]), ('world_club_champ_start_new_season', 9608512, [86, 139, 241, 87, 106, 0]), ('world_club_champ_advance_stage', 9608656, [139, 81, 44, 139, 65, 48]), ('olympics_draw_finalists', 7997920, [129, 236, 20, 2, 0, 0]), ('world_club_champ_update_staff_records_for_status', 9608304, [138, 68, 36, 12, 60, 2]), ('compare_entrants_by_continent_strength', 9614336, [139, 68, 36, 4, 139, 76, 36, 8]), ('world_club_champ_draw_first_group', 9607840, [129, 236, 4, 2, 0, 0]), ('world_club_champ_set_predicted_positions', 9612192, [129, 236, 0, 2, 0, 0]), ('world_club_champ_create_second_and_third_groups', 9608800, [100, 161, 0, 0, 0, 0]), ('ita_ser_a_advance_stage', 6560224, [139, 81, 44, 139, 65, 48]), ('ita_ser_a_create_tiebreak_playoffs', 6560368, [106, 255, 104, 158, 185, 149, 0]), ('ita_ser_b_advance_stage', 6581024, [139, 81, 44, 139, 65, 48]), ('ita_ser_b_create_tiebreak_playoff_stage', 6581168, [106, 255, 104, 78, 186, 149, 0]), ('ita_ser_b_update_staff_records_for_status', 6581872, [138, 68, 36, 12, 131, 236, 60]), ('world_club_champ_pick_entrants', 9611440, [129, 236, 8, 2, 0, 0]), ('world_club_champ_pick_entrant', 9612896, [184, 68, 33, 0, 0]), ('world_club_champ_create_knockout_stage', 9609536, [106, 255, 104, 236, 94, 150, 0])]
BASE = 6597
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
