"""Integra a 349a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('italy_awards_construct', 6684208, [106, 255, 104, 248, 189, 149, 0]), ('italy_awards_init', 6684352, [106, 255, 104, 64, 192, 149, 0]), ('italy_awards_daily_update', 6688448, [131, 236, 16, 86, 87]), ('spain_awards_construct', 8752800, [106, 255, 104, 184, 40, 150, 0]), ('spain_awards_init', 8752944, [100, 161, 0, 0, 0, 0]), ('spain_awards_daily_update', 8753856, [131, 236, 16, 86, 87]), ('france_awards_construct', 6031744, [106, 255, 104, 104, 155, 149, 0]), ('france_awards_init', 6031904, [100, 161, 0, 0, 0, 0]), ('france_awards_daily_update', 6034016, [131, 236, 16, 86, 87]), ('france_awards_update_team_of_the_week', 6034752, [139, 81, 4, 139, 68, 36, 4]), ('australia_awards_construct', 4269376, [106, 255, 104, 105, 58, 149, 0]), ('australia_awards_init', 4269696, [106, 255, 104, 254, 58, 149, 0]), ('australia_awards_daily_update', 4270784, [131, 236, 16, 86, 87]), ('australia_awards_on_month_change', 4271136, [161, 156, 248, 156, 0])]
BASE = 4329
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
