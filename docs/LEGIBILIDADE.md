*[English version](LEGIBILIDADE.en.md).*

# Placar de legibilidade

Gerado por `python engenharia-reversa/legibilidade.py`. O que ainda atrapalha quem lê o motor de fora (`rust/src/motor.rs` e `rust/src/motor/`); cada rodada da etapa 4 da reorganização deve baixar esses números.

## Total

| Medida | Quantidade |
|---|---:|
| deslocamentos crus | 337 |
| chaves fixas cruas | 223 |
| chamadas por endereço | 3 |
| cópias de acesso à memória | 0 |
| rotinas sem cabeçalho | 0 |
| locais/parâmetros em português | 129 |
| linhas | 539375 |

## Por arquivo (os 40 piores, pelos deslocamentos crus)

| Arquivo | deslocamentos crus | chaves fixas cruas | chamadas por endereço | cópias de acesso à memória | rotinas sem cabeçalho | locais/parâmetros em português | linhas |
|---|---:|---:|---:|---:|---:|---:|---:|
| `motor/comp/intercomp/euro_champ_qual.rs` | 37 | 0 | 0 | 0 | 0 | 0 | 2037 |
| `motor/display.rs` | 25 | 0 | 0 | 0 | 0 | 0 | 2326 |
| `motor/comp/intercomp/asia_nations.rs` | 23 | 0 | 0 | 0 | 0 | 0 | 783 |
| `motor.rs` | 21 | 0 | 0 | 0 | 0 | 50 | 26559 |
| `motor/comp/intercomp/fifa_confed.rs` | 21 | 0 | 0 | 0 | 0 | 1 | 893 |
| `motor/tactics.rs` | 16 | 0 | 0 | 0 | 0 | 1 | 2041 |
| `motor/comp/worldcup/wc_europe_league.rs` | 15 | 0 | 0 | 0 | 0 | 0 | 2251 |
| `motor/staff_screens.rs` | 13 | 1 | 0 | 0 | 0 | 0 | 7899 |
| `motor/comp_screens.rs` | 11 | 11 | 0 | 0 | 0 | 0 | 9551 |
| `motor/match_screens.rs` | 9 | 0 | 0 | 0 | 0 | 1 | 6415 |
| `motor/player_stats.rs` | 9 | 0 | 0 | 0 | 0 | 1 | 2682 |
| `motor/scout_manager.rs` | 9 | 9 | 0 | 0 | 0 | 0 | 2546 |
| `motor/comp/intercomp/euro_champ.rs` | 9 | 0 | 0 | 0 | 0 | 0 | 1150 |
| `motor/transfer_manager.rs` | 8 | 0 | 0 | 0 | 0 | 1 | 16585 |
| `motor/officials_manager.rs` | 7 | 0 | 0 | 0 | 0 | 0 | 1449 |
| `motor/club_screens.rs` | 6 | 1 | 0 | 0 | 0 | 0 | 13968 |
| `motor/contract_manager.rs` | 6 | 3 | 0 | 0 | 0 | 1 | 8865 |
| `motor/formation.rs` | 6 | 0 | 0 | 0 | 0 | 0 | 2146 |
| `motor/media.rs` | 6 | 2 | 0 | 0 | 0 | 0 | 15680 |
| `motor/manager_manager.rs` | 5 | 0 | 0 | 0 | 0 | 0 | 12182 |
| `motor/shortlist_manager.rs` | 5 | 2 | 0 | 0 | 0 | 0 | 7761 |
| `motor/transfer/scotland_rules.rs` | 4 | 0 | 0 | 0 | 0 | 0 | 173 |
| `motor/club_records.rs` | 3 | 3 | 0 | 0 | 0 | 0 | 3870 |
| `motor/match_day.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 1790 |
| `motor/national_teams.rs` | 3 | 1 | 0 | 0 | 0 | 1 | 5122 |
| `motor/player_search.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 6331 |
| `motor/staff_records.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 2826 |
| `motor/comp/league.rs` | 3 | 0 | 0 | 0 | 0 | 4 | 4736 |
| `motor/comp/intercomp/goldcup.rs` | 3 | 5 | 0 | 0 | 0 | 2 | 3661 |
| `motor/transfer/turkey_rules.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 101 |
| `motor/area.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 1003 |
| `motor/file_screens.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 1142 |
| `motor/gui_utils.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 574 |
| `motor/human_manager.rs` | 2 | 15 | 0 | 0 | 0 | 0 | 2386 |
| `motor/match_eng.rs` | 2 | 0 | 0 | 0 | 0 | 10 | 11095 |
| `motor/network.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 2787 |
| `motor/award/award_manager.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 946 |
| `motor/award/award_shortlist.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 555 |
| `motor/award/year_award.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 561 |
| `motor/comp/friendly.rs` | 2 | 3 | 0 | 0 | 0 | 1 | 4923 |
