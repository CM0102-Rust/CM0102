"""Integra a 373a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('ita_c_cup_build_fate_news_text', 6542528, [138, 68, 36, 12, 60, 15]), ('ita_c_cup_set_club_progress', 6547440, [139, 68, 36, 4, 139, 73, 8]), ('ita_cup_set_club_progress', 6554752, [139, 68, 36, 4, 139, 73, 8]), ('con_merc_cup_build_fate_news_text', 4988096, [138, 68, 36, 12, 60, 3]), ('conmebol_liber_build_fate_news_text', 4994688, [138, 68, 36, 12, 60, 7]), ('conmebol_merc_build_fate_news_text', 5000512, [138, 68, 36, 12, 60, 4]), ('con_merc_cup_set_club_progress', 4992576, [139, 68, 36, 4, 139, 73, 8]), ('conmebol_liber_set_club_progress', 4998672, [139, 68, 36, 4, 139, 73, 8]), ('conmebol_merc_set_club_progress', 5005024, [139, 68, 36, 4, 139, 73, 8]), ('asia_club_champ_set_club_progress', 4246048, [139, 68, 36, 4, 139, 73, 8]), ('asia_cup_winner_set_club_progress', 4253360, [139, 68, 36, 4, 139, 73, 8]), ('asia_cup_winner_build_fate_news_text', 4248672, [139, 68, 36, 12, 60, 1])]
BASE = 6364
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
