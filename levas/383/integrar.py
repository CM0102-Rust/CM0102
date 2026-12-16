"""Integra a 383a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('transfer_manager_submit_loan_contract_offer', 9178944, [106, 255, 104, 150, 59, 150, 0]), ('wc_europe_league_add_fixed_result', 9558880, [100, 161, 0, 0, 0, 0]), ('wc_south_american_league_add_fixed_fixture', 9577296, [100, 161, 0, 0, 0, 0]), ('wc_south_american_league_load_2002_campaign', 9574096, [86, 139, 241, 139, 6]), ('wc_europe_league_load_2002_campaign', 9549664, [129, 236, 36, 2, 0, 0]), ('gui_show_message_box', 6193808, [131, 236, 108, 139, 13, 48, 122, 182, 0])]
BASE = 6549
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
