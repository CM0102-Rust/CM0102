*[English version](LEGIBILIDADE.en.md).*

# Placar de legibilidade

Gerado por `python engenharia-reversa/legibilidade.py`. O que ainda atrapalha quem lê o motor de fora (`rust/src/motor.rs` e `rust/src/motor/`); cada rodada da etapa 4 da reorganização deve baixar esses números.

## Total

| Medida | Quantidade |
|---|---:|
| deslocamentos crus | 5443 |
| chaves fixas cruas | 1151 |
| chamadas por endereço | 0 |
| cópias de acesso à memória | 0 |
| rotinas sem cabeçalho | 0 |
| locais/parâmetros em português | 222 |
| linhas | 504721 |

## Por arquivo (os 40 piores, pelos deslocamentos crus)

| Arquivo | deslocamentos crus | chaves fixas cruas | chamadas por endereço | cópias de acesso à memória | rotinas sem cabeçalho | locais/parâmetros em português | linhas |
|---|---:|---:|---:|---:|---:|---:|---:|
| `motor.rs` | 1202 | 0 | 0 | 0 | 0 | 72 | 25823 |
| `motor/comp_screens.rs` | 339 | 11 | 0 | 0 | 0 | 0 | 9539 |
| `motor/club_screens.rs` | 325 | 2 | 0 | 0 | 0 | 0 | 13967 |
| `motor/news.rs` | 170 | 0 | 0 | 0 | 0 | 0 | 4303 |
| `motor/player_search.rs` | 157 | 0 | 0 | 0 | 0 | 0 | 6325 |
| `motor/match_pl.rs` | 134 | 0 | 0 | 0 | 0 | 8 | 10522 |
| `motor/staff_screens.rs` | 123 | 2 | 0 | 0 | 0 | 0 | 7899 |
| `motor/match_man.rs` | 122 | 1 | 0 | 0 | 0 | 1 | 4329 |
| `motor/club_records.rs` | 115 | 3 | 0 | 0 | 0 | 0 | 3862 |
| `motor/human_manager.rs` | 98 | 28 | 0 | 0 | 0 | 0 | 2332 |
| `motor/match_screens.rs` | 92 | 0 | 0 | 0 | 0 | 6 | 6374 |
| `motor/match_eng.rs` | 90 | 0 | 0 | 0 | 0 | 22 | 11092 |
| `motor/database.rs` | 79 | 4 | 0 | 0 | 0 | 8 | 9428 |
| `motor/media.rs` | 75 | 3 | 0 | 0 | 0 | 0 | 15636 |
| `motor/manager_manager.rs` | 69 | 0 | 0 | 0 | 0 | 0 | 12175 |
| `motor/manager_screens.rs` | 65 | 0 | 0 | 0 | 0 | 0 | 1811 |
| `motor/search_screens.rs` | 61 | 1 | 0 | 0 | 0 | 0 | 4877 |
| `motor/transfer_manager.rs` | 61 | 0 | 0 | 0 | 0 | 3 | 13422 |
| `motor/comp/worldcup/wc_europe_league.rs` | 59 | 0 | 0 | 0 | 0 | 0 | 1565 |
| `motor/national_teams.rs` | 57 | 1 | 0 | 0 | 0 | 2 | 5114 |
| `motor/comp/intercomp/euro_champ_qual.rs` | 57 | 0 | 0 | 0 | 0 | 0 | 1399 |
| `motor/fields.rs` | 51 | 0 | 0 | 0 | 0 | 0 | 3420 |
| `motor/comp/cup.rs` | 47 | 3 | 0 | 0 | 0 | 2 | 4676 |
| `motor/scout_manager.rs` | 45 | 9 | 0 | 0 | 0 | 0 | 2497 |
| `motor/award_screens.rs` | 41 | 0 | 0 | 0 | 0 | 0 | 1110 |
| `motor/contract_manager.rs` | 41 | 3 | 0 | 0 | 0 | 4 | 7662 |
| `motor/injury.rs` | 40 | 0 | 0 | 0 | 0 | 4 | 3487 |
| `motor/menubar.rs` | 40 | 0 | 0 | 0 | 0 | 0 | 2904 |
| `motor/comp/worldcup/wc_concacaf_cup.rs` | 39 | 0 | 0 | 0 | 0 | 0 | 1458 |
| `motor/tactics.rs` | 36 | 0 | 0 | 0 | 0 | 4 | 1755 |
| `motor/comp/league.rs` | 36 | 0 | 0 | 0 | 0 | 5 | 4724 |
| `motor/player_stats.rs` | 35 | 0 | 0 | 0 | 0 | 1 | 2447 |
| `motor/training_manager.rs` | 34 | 0 | 0 | 0 | 0 | 1 | 1772 |
| `motor/comp/intercomp/goldcup.rs` | 34 | 5 | 0 | 0 | 0 | 2 | 3437 |
| `motor/tactics_screens.rs` | 32 | 0 | 0 | 0 | 0 | 0 | 5668 |
| `motor/comp/eurocomp/european_cup.rs` | 32 | 1 | 0 | 0 | 0 | 1 | 2940 |
| `motor/printouts.rs` | 31 | 0 | 0 | 0 | 0 | 0 | 2137 |
| `motor/transfer_screens.rs` | 31 | 0 | 0 | 0 | 0 | 0 | 5641 |
| `motor/display.rs` | 30 | 0 | 0 | 0 | 0 | 0 | 2326 |
| `motor/training_screens.rs` | 30 | 0 | 0 | 0 | 0 | 0 | 1909 |
