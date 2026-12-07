"""Integra a 374a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('ger_first_exchange_regional_lower_division_clubs', 6142336, [129, 236, 48, 5, 0, 0]), ('ger_first_relegate_b_teams_of_relegated_clubs', 6143824, [129, 236, 16, 2, 0, 0]), ('construct_ger_regional', 6147024, [106, 255, 104, 41, 166, 149, 0]), ('ger_regional_set_up_rules', 6150640, [86, 139, 241, 184, 2, 0, 0, 0]), ('ger_regional_create_table', 6150128, [129, 236, 8, 2, 0, 0]), ('ger_regional_create_schedule', 6147824, [129, 236, 0, 2, 0, 0]), ('ger_regional_create_south_stage', 6151248, [106, 255, 104, 110, 166, 149, 0]), ('ger_regional_get_club_array', 6152176, [129, 236, 0, 2, 0, 0]), ('ger_regional_set_predicted_positions', 6152496, [129, 236, 4, 2, 0, 0]), ('ger_regional_start_new_season', 6150800, [129, 236, 0, 2, 0, 0])]
BASE = 6376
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
