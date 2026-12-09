"""Integra a 377a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('eng_fa_trophy_create_round_table', 5705408, [138, 68, 36, 4, 129, 236, 0, 2, 0, 0]), ('eng_fa_trophy_select_teams', 5706416, [129, 236, 144, 3, 0, 0]), ('construct_eng_fa_trophy', 5704704, [106, 255, 104, 9, 131, 149, 0]), ('eng_fa_trophy_start_new_season', 5706912, [129, 236, 0, 2, 0, 0]), ('construct_eng_conf', 5692256, [106, 255, 104, 73, 130, 149, 0]), ('eng_conf_set_up_rules', 5696992, [83, 86, 139, 241, 176, 3]), ('eng_conf_create_table', 5696688, [129, 236, 0, 2, 0, 0]), ('eng_conf_create_schedule', 5693024, [138, 68, 36, 4, 129, 236, 8, 2, 0, 0]), ('eng_conf_start_new_season', 5697152, [129, 236, 0, 2, 0, 0]), ('eng_prm_exchange_conference_feeder_clubs', 5722272, [129, 236, 28, 2, 0, 0]), ('database_apply_fake_players', 5451264, [83, 85, 86, 87, 232, 119, 2, 0, 0]), ('database_shuffle_player_records', 5451904, [106, 255, 104, 255, 120, 149, 0]), ('database_shuffle_squad_player_attributes', 5453584, [131, 236, 12, 161, 92, 35, 174, 0])]
BASE = 6449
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
