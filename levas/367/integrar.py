"""Integra a 367a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('rb_scotland_league_construct', 8266864, [139, 68, 36, 4, 86]), ('rb_scotland_league_process_match_cards', 8266944, [106, 255, 104, 176, 4, 150, 0]), ('rb_scotland_league_check_points_ban', 8267552, [106, 255, 104, 200, 4, 150, 0]), ('rb_scotland_league_start_new_season', 8268160, [81, 86, 87, 139, 249]), ('rb_scotland_cup_construct', 8266144, [139, 68, 36, 4, 86]), ('rb_scotland_cup_process_match_cards', 8266224, [106, 255, 104, 136, 4, 150, 0]), ('rb_wales_construct', 8274880, [139, 68, 36, 4, 86]), ('rb_wales_process_match_cards', 8274960, [106, 255, 104, 198, 6, 150, 0]), ('sco_chal_cup_set_up_rounds', 8311520, [86, 139, 241, 106, 0]), ('wel_cup_set_up_rounds', 9588224, [86, 139, 241, 106, 0]), ('sco_lge_cup_collect_entrants', 8324096, [129, 236, 8, 2, 0, 0]), ('wel_lge_cup_build_fate_news_text', 9594336, [138, 68, 36, 12, 60, 5]), ('wel_prm_cup_build_fate_news_text', 9600832, [138, 68, 36, 12, 60, 1]), ('wel_lge_cup_set_club_progress', 9598816, [139, 68, 36, 4, 139, 73, 8]), ('wel_prm_cup_set_club_progress', 9605296, [139, 68, 36, 4, 139, 73, 8]), ('wel_lge_cup_create_knockout_stage', 9596160, [106, 255, 104, 172, 93, 150, 0]), ('wel_prm_cup_create_knockout_stage', 9602640, [106, 255, 104, 62, 94, 150, 0]), ('sco_prm_update_staff_records_for_status', 8335376, [128, 124, 36, 12, 255]), ('sco_prm_build_fate_news_text', 8335488, [138, 68, 36, 12, 60, 255]), ('sco_prm_set_club_progress', 8335808, [139, 68, 36, 4, 86]), ('sco_first_update_staff_records_for_status', 8320464, [139, 21, 220, 245, 156, 0]), ('sco_first_build_fate_news_text', 8320960, [139, 68, 36, 12, 83]), ('sco_prm_compare_split_half', 8335904, [139, 68, 36, 4, 83]), ('wel_first_create_table', 9591600, [129, 236, 0, 2, 0, 0])]
BASE = 6260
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
