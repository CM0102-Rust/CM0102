"""Integra a 378a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('russia_awards_on_month_change', 8308416, [86, 139, 241, 87, 139, 78, 10]), ('scotland_awards_on_month_change', 8347664, [161, 220, 245, 156, 0]), ('greece_rules_fill_squad_restrictions', 6213664, [139, 84, 36, 8, 87]), ('croatia_rules_fill_squad_restrictions', 5342752, [139, 84, 36, 8, 87]), ('poland_rules_fill_squad_restrictions', 8182112, [139, 84, 36, 8, 87]), ('russia_rules_fill_squad_restrictions', 8309072, [139, 84, 36, 8, 87]), ('turkey_rules_fill_squad_restrictions', 9445840, [139, 84, 36, 8, 87]), ('greece_rules_can_loan_player', 6213728, [184, 1, 0, 0, 0]), ('gre_cup_update_staff_records_for_status', 6200480, [138, 68, 36, 12, 86]), ('gre_cup_set_club_progress', 6202064, [139, 68, 36, 4, 139, 73, 8]), ('gre_cup_set_fixture_substitutes', 6202320, [139, 68, 36, 4, 102, 131, 120, 48, 10]), ('gre_cup_build_fate_news_text', 6197568, [138, 68, 36, 12, 60, 10])]
BASE = 6462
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
