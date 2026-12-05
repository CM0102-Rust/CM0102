"""Integra a 370a leva ao motor.rs (gerado por fila.py: as âncoras são achadas no motor.rs)."""
import os
import re
aqui = os.path.dirname(os.path.abspath(__file__))
p = os.path.join(aqui, '..', '..', 'rust', 'src', 'motor.rs')
s = open(p, encoding='utf-8').read()
ROTINAS = [('write_sale_percentage_news_text', 9287040, [106, 255, 104, 251, 68, 150, 0]), ('write_appearance_money_news_text', 9288320, [106, 255, 104, 70, 69, 150, 0]), ('write_transfer_delay_request_news_text', 9297008, [129, 236, 60, 1, 0, 0]), ('write_exchange_player_removed_news_text', 9298720, [106, 255, 104, 251, 69, 150, 0]), ('write_offer_on_hold_news_text', 9311088, [129, 236, 164, 1, 0, 0]), ('write_loan_offer_news_text', 9312704, [106, 255, 104, 54, 71, 150, 0]), ('write_loan_cancelled_news_text', 9315696, [139, 68, 36, 8, 129, 236, 64, 1, 0, 0]), ('write_work_permit_delay_news_text', 9317584, [139, 68, 36, 8, 129, 236, 128, 2, 0, 0]), ('write_player_rejects_move_news_text', 9274592, [129, 236, 216, 2, 0, 0]), ('write_swap_player_rejects_news_text', 9276144, [106, 255, 104, 43, 68, 150, 0]), ('write_player_released_news_text', 9306080, [106, 255, 104, 123, 70, 150, 0]), ('write_offer_negotiation_news_text', 9268864, [106, 255, 104, 150, 67, 150, 0]), ('write_offer_collapsed_news_text', 9300352, [129, 236, 176, 1, 0, 0]), ('write_transfer_listed_news_text', 5076848, [106, 255, 104, 43, 111, 149, 0]), ('write_transfer_request_news_text', 5081488, [129, 236, 108, 11, 0, 0]), ('transfer_manager_build_refusal_reasons_text', 9325280, [129, 236, 232, 4, 0, 0]), ('staff_assign', 5453296, [131, 236, 8, 86, 87]), ('schedule_reserve_fixtures', 8283008, [106, 255, 104, 140, 7, 150, 0]), ('add_b_or_under21_fixture', 8283936, [100, 161, 0, 0, 0, 0]), ('reserve_comp_add_result', 8286064, [106, 255, 104, 33, 8, 150, 0]), ('reserve_result_news_text', 8286848, [106, 255, 104, 59, 8, 150, 0]), ('award_destruct', 4271856, [199, 1, 100, 120, 150, 0]), ('award_scalar_destruct', 4271824, [138, 68, 36, 4, 86]), ('write_shortlist_news', 4277280, [106, 255, 104, 107, 61, 149, 0]), ('player_setup_apply_line', 8010256, [106, 255, 104, 52, 241, 149, 0]), ('player_setup_cfg_load', 8007872, [129, 236, 232, 3, 0, 0]), ('add_config_future_transfer', 9171040, [106, 255, 104, 22, 59, 150, 0])]
BASE = 6318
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
