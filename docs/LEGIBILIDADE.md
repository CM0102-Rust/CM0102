*[English version](LEGIBILIDADE.en.md).*

# Placar de legibilidade

Gerado por `python engenharia-reversa/legibilidade.py`. O que ainda atrapalha quem lê o motor de fora (`rust/src/motor.rs` e `rust/src/motor/`); cada rodada da etapa 4 da reorganização deve baixar esses números.

## Total

| Medida | Quantidade |
|---|---:|
| deslocamentos crus | 2114 |
| chaves fixas cruas | 222 |
| chamadas por endereço | 0 |
| cópias de acesso à memória | 0 |
| rotinas sem cabeçalho | 0 |
| locais/parâmetros em português | 128 |
| linhas | 534161 |

## Por arquivo (os 40 piores, pelos deslocamentos crus)

| Arquivo | deslocamentos crus | chaves fixas cruas | chamadas por endereço | cópias de acesso à memória | rotinas sem cabeçalho | locais/parâmetros em português | linhas |
|---|---:|---:|---:|---:|---:|---:|---:|
| `motor.rs` | 217 | 0 | 0 | 0 | 0 | 50 | 26386 |
| `motor/match_pl.rs` | 128 | 0 | 0 | 0 | 0 | 2 | 10522 |
| `motor/match_man.rs` | 122 | 1 | 0 | 0 | 0 | 0 | 4329 |
| `motor/comp_screens.rs` | 118 | 11 | 0 | 0 | 0 | 0 | 9539 |
| `motor/news.rs` | 110 | 0 | 0 | 0 | 0 | 0 | 4304 |
| `motor/club_screens.rs` | 91 | 1 | 0 | 0 | 0 | 0 | 13967 |
| `motor/match_eng.rs` | 90 | 0 | 0 | 0 | 0 | 10 | 11092 |
| `motor/match_screens.rs` | 83 | 0 | 0 | 0 | 0 | 1 | 6374 |
| `motor/fields.rs` | 71 | 0 | 0 | 0 | 0 | 0 | 4516 |
| `motor/manager_manager.rs` | 48 | 0 | 0 | 0 | 0 | 0 | 12175 |
| `motor/database.rs` | 38 | 4 | 0 | 0 | 0 | 3 | 11716 |
| `motor/tactics.rs` | 36 | 0 | 0 | 0 | 0 | 1 | 2007 |
| `motor/staff_screens.rs` | 30 | 1 | 0 | 0 | 0 | 0 | 7899 |
| `motor/national_teams.rs` | 28 | 1 | 0 | 0 | 0 | 1 | 5114 |
| `motor/media.rs` | 27 | 2 | 0 | 0 | 0 | 0 | 15680 |
| `motor/display.rs` | 26 | 0 | 0 | 0 | 0 | 0 | 2326 |
| `motor/comp/cup.rs` | 23 | 3 | 0 | 0 | 0 | 1 | 4676 |
| `motor/setup.rs` | 21 | 0 | 0 | 0 | 0 | 0 | 8257 |
| `motor/injury.rs` | 20 | 0 | 0 | 0 | 0 | 2 | 3537 |
| `motor/award_screens.rs` | 19 | 0 | 0 | 0 | 0 | 0 | 1110 |
| `motor/transfer_manager.rs` | 19 | 0 | 0 | 0 | 0 | 1 | 16491 |
| `motor/network.rs` | 18 | 0 | 0 | 0 | 0 | 0 | 2787 |
| `motor/player_regen.rs` | 18 | 1 | 0 | 0 | 0 | 2 | 4662 |
| `motor/scout_manager.rs` | 18 | 9 | 0 | 0 | 0 | 0 | 2497 |
| `motor/find_screens.rs` | 17 | 0 | 0 | 0 | 0 | 0 | 1315 |
| `motor/shortlist_manager.rs` | 16 | 2 | 0 | 0 | 0 | 0 | 7759 |
| `motor/comp/friendly.rs` | 16 | 3 | 0 | 0 | 0 | 1 | 4917 |
| `motor/human_manager.rs` | 15 | 15 | 0 | 0 | 0 | 0 | 2360 |
| `motor/search_screens.rs` | 15 | 1 | 0 | 0 | 0 | 0 | 4877 |
| `motor/tactics_screens.rs` | 15 | 0 | 0 | 0 | 0 | 0 | 5668 |
| `motor/contract_screens.rs` | 14 | 0 | 0 | 0 | 0 | 0 | 5140 |
| `motor/player_search.rs` | 14 | 0 | 0 | 0 | 0 | 0 | 6325 |
| `motor/training_manager.rs` | 14 | 0 | 0 | 0 | 0 | 0 | 1772 |
| `motor/comp/eurocomp/european_cup.rs` | 14 | 1 | 0 | 0 | 0 | 0 | 2940 |
| `motor/contract_manager.rs` | 13 | 3 | 0 | 0 | 0 | 1 | 8837 |
| `motor/formation.rs` | 13 | 0 | 0 | 0 | 0 | 0 | 2117 |
| `motor/history.rs` | 13 | 0 | 0 | 0 | 0 | 0 | 1085 |
| `motor/file_screens.rs` | 12 | 0 | 0 | 0 | 0 | 0 | 1142 |
| `motor/officials_manager.rs` | 12 | 0 | 0 | 0 | 0 | 0 | 1449 |
| `motor/comp/league.rs` | 12 | 0 | 0 | 0 | 0 | 4 | 4724 |
