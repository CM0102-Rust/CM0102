"""Integra a 351a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('northern_ireland_awards_construct', 7941504, [106, 255, 104, 217, 230, 149, 0]), ('northern_ireland_awards_init', 7941824, [106, 255, 104, 166, 231, 149, 0]), ('northern_ireland_awards_daily_update', 7943264, [131, 236, 16, 86, 87]), ('northern_ireland_awards_on_month_change', 7943728, [161, 176, 248, 156, 0]), ('ire_first_update_staff_records_for_status', 6512672, [139, 21, 12, 248, 156, 0]), ('ire_first_build_fate_news_text', 6513168, [83, 139, 92, 36, 40]), ('ire_first_set_club_progress', 6513552, [139, 73, 8, 83, 86]), ('ireland_awards_construct', 6534720, [106, 255, 104, 121, 182, 149, 0]), ('ireland_awards_init', 6535056, [106, 255, 104, 140, 183, 149, 0]), ('ireland_awards_daily_update', 6536976, [131, 236, 16, 83, 86]), ('ireland_awards_on_month_change', 6537568, [86, 139, 241, 106, 255]), ('ireland_awards_update_team_of_the_week', 6537712, [139, 81, 4, 139, 68, 36, 4])]
BASE = 4347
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
