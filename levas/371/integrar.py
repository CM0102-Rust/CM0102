"""Integra a 371a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('friendly_create_ai_tournament', 6044640, [106, 255, 104, 95, 159, 149, 0]), ('pick_european_final_hosts', 6270240, [129, 236, 4, 2, 0, 0]), ('host_country_compare_entries', 6271984, [139, 84, 36, 4, 86]), ('eng_prm_start_new_season', 5721104, [129, 236, 0, 2, 0, 0]), ('eng_prm_process_promotion_relegation_chain', 5722848, [161, 252, 173, 173, 0]), ('european_awards_construct', 5780480, [106, 255, 104, 216, 137, 149, 0]), ('european_awards_init', 5780608, [100, 161, 0, 0, 0, 0]), ('european_awards_daily_update', 5781152, [100, 161, 0, 0, 0, 0]), ('international_awards_construct', 6499008, [106, 255, 104, 88, 178, 149, 0]), ('international_awards_init', 6499120, [106, 255, 104, 196, 178, 149, 0])]
BASE = 6345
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
