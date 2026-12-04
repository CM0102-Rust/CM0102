"""Integra a 366a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('friendly_save_to_temp_file', 6067792, [129, 236, 16, 2, 0, 0]), ('friendly_load_from_temp_file', 6064640, [106, 255, 104, 59, 163, 149, 0]), ('drop_player_stats', 8129792, [83, 86, 139, 241, 87, 51, 219]), ('player_stats_load', 8145072, [100, 161, 0, 0, 0, 0]), ('wc_europe_league_load_extra_data', 9546224, [129, 236, 84, 2, 0, 0]), ('wc_europe_league_save_extra_data', 9547392, [129, 236, 20, 2, 0, 0]), ('construct_league_stage_for_load', 6862064, [106, 255, 104, 11, 203, 149, 0]), ('league_stage_load_from_file', 6862624, [129, 236, 20, 2, 0, 0]), ('league_stage_save_to_file', 6867520, [129, 236, 24, 2, 0, 0]), ('transfer_manager_save_to_disk', 9163952, [129, 236, 8, 2, 0, 0]), ('transfer_manager_destructor', 9158176, [106, 255, 104, 227, 57, 150, 0]), ('award_manager_construct', 4272512, [106, 255, 104, 133, 59, 149, 0]), ('award_manager_destruct', 4273168, [83, 139, 217, 86, 139, 67, 8]), ('award_manager_load', 4276192, [106, 255, 104, 73, 61, 149, 0]), ('award_manager_create_nation_awards', 4273584, [106, 255, 104, 6, 61, 149, 0]), ('award_manager_save', 4276640, [139, 68, 36, 4, 129, 236, 4, 2, 0, 0]), ('shortlist_manager_load', 8628688, [100, 161, 0, 0, 0, 0, 106, 255]), ('transfer_manager_load_from_disk', 9158688, [106, 255, 104, 48, 58, 150, 0]), ('tactics_read_from_save', 9012672, [100, 161, 0, 0, 0, 0]), ('save_database', 5429968, [129, 236, 16, 10, 0, 0])]
BASE = 6240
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
