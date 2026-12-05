"""Integra a 368a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('rb_ireland_construct', 8254592, [139, 68, 36, 4, 86]), ('rb_ireland_process_match_cards', 8254672, [106, 255, 104, 7, 2, 150, 0]), ('rb_northern_ireland_construct', 8260336, [139, 68, 36, 4, 86]), ('rb_northern_ireland_process_match_cards', 8260416, [106, 255, 104, 64, 3, 150, 0]), ('rb_northern_ireland_start_new_season', 8261312, [139, 81, 11, 86, 139, 113, 19]), ('nir_cup_set_up_rounds', 7909344, [86, 139, 241, 106, 0]), ('ire_chal_cup_set_up_rounds', 6507536, [86, 139, 241, 106, 0]), ('ire_pres_cup_club_is_in_leinster', 6527424, [83, 86, 139, 116, 36, 12]), ('ire_lge_cup_build_fate_news_text', 6517920, [138, 68, 36, 12, 60, 7]), ('nir_lge_cup_build_fate_news_text', 7917232, [138, 68, 36, 12, 60, 3]), ('ire_lge_cup_set_club_progress', 6522512, [139, 68, 36, 4, 139, 73, 8]), ('nir_lge_cup_set_club_progress', 7921472, [139, 68, 36, 4, 139, 73, 8]), ('nir_first_update_staff_records_for_status', 7914240, [161, 252, 173, 173, 0]), ('nir_first_build_fate_news_text', 7914736, [83, 139, 92, 36, 40]), ('nir_first_set_club_progress', 7915120, [139, 73, 8, 83, 86]), ('nir_prm_set_club_progress', 7925728, [139, 68, 36, 4, 139, 73, 8])]
BASE = 6284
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
