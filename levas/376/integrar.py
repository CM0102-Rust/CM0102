"""Integra a 376a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('argentina_rules_daily_update', 4237072, [106, 255, 104, 40, 55, 149, 0]), ('argentina_rules_record_transfer', 4237328, [139, 68, 36, 4, 86]), ('argentina_rules_can_sign_player', 4237408, [81, 86, 87, 139, 124, 36, 28]), ('argentina_rules_can_make_offer', 4237568, [81, 83, 85, 86, 87]), ('korea_rules_fill_squad_restrictions', 6743888, [139, 84, 36, 8, 87]), ('korea_rules_get_ineligibility_code', 6743920, [139, 68, 36, 8, 139, 84, 36, 4]), ('argentina_rules_fill_squad_restrictions', 4237840, [139, 84, 36, 8, 87]), ('fra_cup_set_fixture_substitutes', 6009088, [139, 68, 36, 4, 102, 129, 120, 48, 150, 0]), ('fra_cup_club_in_higher_division', 6008880, [139, 68, 36, 4, 86]), ('fra_lge_cup_set_up_rounds', 6018512, [86, 139, 241, 106, 0]), ('jap_emp_cup_set_up_rounds', 6695680, [86, 139, 241, 106, 0]), ('kor_league_cup_points_for_result', 6739824, [139, 68, 36, 8, 83]), ('compare_clubs_by_seeding_pot', 6555024, [139, 68, 36, 4, 139, 76, 36, 8]), ('kor_league_cup_set_predicted_positions', 6738848, [129, 236, 32, 2, 0, 0]), ('kor_league_cup_set_club_progress', 6739536, [139, 68, 36, 4, 139, 73, 8]), ('kor_league_cup_build_fate_news_text', 6735440, [138, 68, 36, 12, 60, 1]), ('spa_super_set_up_rounds', 8752752, [86, 139, 241, 106, 0]), ('asia_cup_winner_set_up_rounds', 4249600, [86, 139, 241, 106, 0]), ('asia_super_cup_update_for_date', 4263456, [131, 236, 16, 83, 139, 92, 36, 28]), ('spa_first_resolve_b_team_clashes', 8718704, [129, 236, 40, 4, 0, 0])]
BASE = 6429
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
