"""Integra a 372a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('belgium_rules_fill_squad_restrictions', 4345728, [139, 84, 36, 8, 87]), ('germany_rules_fill_squad_restrictions', 6161104, [139, 84, 36, 8, 87]), ('germany_rules_can_sign_player', 6160608, [81, 83, 139, 92, 36, 24]), ('belgium_rules_can_sign_player', 4345136, [81, 83, 86, 87, 139, 124, 36, 32]), ('belgium_rules_can_make_offer', 4345520, [83, 139, 92, 36, 8]), ('hol_prm_set_club_progress', 6260704, [139, 68, 36, 4, 139, 73, 8]), ('ger_regional_set_club_progress', 6152864, [139, 68, 36, 4, 139, 73, 8]), ('hol_first_set_club_progress', 6255568, [83, 85, 86, 87, 139, 124, 36, 20]), ('hol_first_add_period_winner_news', 6255408, [106, 255, 104, 187, 173, 149, 0])]
BASE = 6355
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
