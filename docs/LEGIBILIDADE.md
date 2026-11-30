*[English version](LEGIBILIDADE.en.md).*

# Placar de legibilidade

Gerado por `python engenharia-reversa/legibilidade.py`. O que ainda atrapalha quem lê o motor de fora (`rust/src/motor.rs` e `rust/src/motor/`); cada rodada da etapa 4 da reorganização deve baixar esses números.

## Total

| Medida | Quantidade |
|---|---:|
| deslocamentos crus | 4364 |
| chaves fixas cruas | 1133 |
| chamadas por endereço | 0 |
| cópias de acesso à memória | 0 |
| rotinas sem cabeçalho | 0 |
| locais/parâmetros em português | 222 |
| linhas | 449052 |

## Por arquivo (os 40 piores, pelos deslocamentos crus)

| Arquivo | deslocamentos crus | chaves fixas cruas | chamadas por endereço | cópias de acesso à memória | rotinas sem cabeçalho | locais/parâmetros em português | linhas |
|---|---:|---:|---:|---:|---:|---:|---:|
| `motor.rs` | 583 | 0 | 0 | 0 | 0 | 72 | 13840 |
| `motor/comp_screens.rs` | 339 | 11 | 0 | 0 | 0 | 0 | 9539 |
| `motor/club_screens.rs` | 321 | 2 | 0 | 0 | 0 | 0 | 13779 |
| `motor/news.rs` | 170 | 0 | 0 | 0 | 0 | 0 | 4297 |
| `motor/match_pl.rs` | 134 | 0 | 0 | 0 | 0 | 8 | 10507 |
| `motor/staff_screens.rs` | 123 | 2 | 0 | 0 | 0 | 0 | 7899 |
| `motor/match_man.rs` | 122 | 1 | 0 | 0 | 0 | 1 | 4329 |
| `motor/match_screens.rs` | 92 | 0 | 0 | 0 | 0 | 6 | 6374 |
| `motor/match_eng.rs` | 90 | 0 | 0 | 0 | 0 | 22 | 11088 |
| `motor/database.rs` | 79 | 4 | 0 | 0 | 0 | 8 | 9428 |
| `motor/media.rs` | 75 | 3 | 0 | 0 | 0 | 0 | 15415 |
| `motor/human_manager.rs` | 67 | 11 | 0 | 0 | 0 | 0 | 1171 |
| `motor/manager_screens.rs` | 65 | 0 | 0 | 0 | 0 | 0 | 1811 |
| `motor/player_search.rs` | 63 | 0 | 0 | 0 | 0 | 0 | 1890 |
| `motor/search_screens.rs` | 61 | 1 | 0 | 0 | 0 | 0 | 4877 |
| `motor/national_teams.rs` | 57 | 1 | 0 | 0 | 0 | 2 | 4845 |
| `motor/comp/worldcup/wc_europe_league.rs` | 57 | 0 | 0 | 0 | 0 | 0 | 1489 |
| `motor/comp/intercomp/euro_champ_qual.rs` | 55 | 0 | 0 | 0 | 0 | 0 | 1308 |
| `motor/manager_manager.rs` | 53 | 0 | 0 | 0 | 0 | 0 | 10363 |
| `motor/club_records.rs` | 51 | 3 | 0 | 0 | 0 | 0 | 3038 |
| `motor/fields.rs` | 51 | 0 | 0 | 0 | 0 | 0 | 3418 |
| `motor/transfer_manager.rs` | 50 | 0 | 0 | 0 | 0 | 3 | 12650 |
| `motor/comp/cup.rs` | 47 | 3 | 0 | 0 | 0 | 2 | 4548 |
| `motor/award_screens.rs` | 41 | 0 | 0 | 0 | 0 | 0 | 1110 |
| `motor/menubar.rs` | 40 | 0 | 0 | 0 | 0 | 0 | 2904 |
| `motor/comp/worldcup/wc_concacaf_cup.rs` | 39 | 0 | 0 | 0 | 0 | 0 | 1385 |
| `motor/contract_manager.rs` | 36 | 3 | 0 | 0 | 0 | 4 | 7288 |
| `motor/tactics.rs` | 36 | 0 | 0 | 0 | 0 | 4 | 1701 |
| `motor/player_stats.rs` | 35 | 0 | 0 | 0 | 0 | 1 | 1972 |
| `motor/scout_manager.rs` | 35 | 9 | 0 | 0 | 0 | 0 | 1851 |
| `motor/comp/league.rs` | 34 | 0 | 0 | 0 | 0 | 5 | 4606 |
| `motor/tactics_screens.rs` | 32 | 0 | 0 | 0 | 0 | 0 | 5668 |
| `motor/printouts.rs` | 31 | 0 | 0 | 0 | 0 | 0 | 2137 |
| `motor/transfer_screens.rs` | 31 | 0 | 0 | 0 | 0 | 0 | 5641 |
| `motor/display.rs` | 30 | 0 | 0 | 0 | 0 | 0 | 2096 |
| `motor/comp/eurocomp/european_cup.rs` | 30 | 1 | 0 | 0 | 0 | 1 | 2517 |
| `motor/training_screens.rs` | 29 | 0 | 0 | 0 | 0 | 0 | 1864 |
| `motor/training_manager.rs` | 28 | 0 | 0 | 0 | 0 | 1 | 1417 |
| `motor/setup.rs` | 27 | 0 | 0 | 0 | 0 | 0 | 8258 |
| `motor/comp/intercomp/oceania_nations.rs` | 27 | 0 | 0 | 0 | 0 | 0 | 506 |
