# Comparadores a corrigir na parada (achados pela confirmação a partir do save de 2002-07-15)

1. `compare_player_regen_sign_for_club` (rust/src/motor/compare/player_regen.rs:57-71): aceitar como destino o time B ligado quando o clube é humano (move_to_reserves 0x4cc0f0 → get_squad_placement 0x4cbb60 devolve 4). Bloqueou a confirmação de cx06_10_sem_estatisticas.
2. `compare_fifa_confed_pick_continental_champion` e `compare_fifa_confed_select_teams` (fifa_confed.rs:486-514, via confed_side_by_side_rng:846): salvar e restaurar também a tabela G_CLUB_COMP_HISTORY_TABLE (0x1a × count); 0x4afd80 reordena com qsort não estável, e os empates dos comps 450/451 (Copa América e Nações Africanas, linhas só do save) mudam a primeira linha. Bloqueou a confirmação de cx05_19_padrao_15.

Depois de corrigir: refazer só essas confirmações (MUT_SO).
