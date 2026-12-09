# 378ª leva — os jogadores do mês da Rússia; os prêmios do mês da Escócia; os limites de elenco das partidas da Grécia, da Croácia e da Polônia; os limites de elenco das partidas da Rússia e da Turquia e o empréstimo grego; os registros de carreira, os códigos de progresso e o banco da Copa da Grécia; a notícia do destino de um clube na Copa da Grécia

**Rotinas:**
- `russia_awards_on_month_change()` = 0x7ec6c0 (award/russia_awards.cpp, thiscall): na virada do mês (exceto junho), o jogador do mês de cada divisão, o melhor das notas do mês, com o clube dele; nunca roda, porque a Rússia não tem notas do mês (defeito do original);
- `scotland_awards_on_month_change()` = 0x7f6010 (award/scotland_awards.cpp, thiscall): na virada do mês, o técnico do mês de cada divisão e, divisão por divisão, o jogador do mês e o jovem do mês (até 21), os melhores das notas do mês, com o clube;
- `greece_rules_fill_squad_restrictions()` = 0x5ed020 (greece_rules.cpp, thiscall, ret 8): regra: sem limites (0xff) salvo os de fora da UE (+5): 5 na primeira divisão grega, 4 nas outras;
- `croatia_rules_fill_squad_restrictions()` = 0x518620 (croatia_rules.cpp, thiscall, ret 8): regra: sem limites (0xff) salvo quatro estrangeiros (+0);
- `poland_rules_fill_squad_restrictions()` = 0x7cd960 (poland_rules.cpp, thiscall, ret 8): regra: sem limites (0xff) salvo cinco estrangeiros (+2);
- `russia_rules_fill_squad_restrictions()` = 0x7ec950 (russia_rules.cpp, thiscall, ret 8): regra: sem limites (0xff) salvo três estrangeiros (+2) na primeira divisão russa;
- `turkey_rules_fill_squad_restrictions()` = 0x9021d0 (turkey_rules.cpp, thiscall, ret 8): regra: seis estrangeiros (+2) na primeira divisão e na Copa da Turquia, nenhum na divisão de baixo; nas partidas de reservas a regra da idade (+0x16 = 21, +0x17 = 0, +0x26 = a competição de reservas);
- `greece_rules_can_loan_player()` = 0x5ed060 (greece_rules.cpp, thiscall, ret 0x10): regra: todo empréstimo pode (1); slot da Grécia, da Croácia e da Polônia;
- `gre_cup_update_staff_records_for_status()` = 0x5e9ca0 (gre_cup.cpp, thiscall, ret 0x18): regra: na Copa da Grécia, quem passa de um grupo (fases 0 a 9) ganha o registro de classificação (rodada 0x14, peso 40) e quem cai o de não classificado; no mata-mata (fase 10) a eliminação e a passagem pesam pela rodada (50 a 100 em 5 rodadas), e o campeão e o vice ganham os registros da final;
- `gre_cup_set_club_progress()` = 0x5ea2d0 (gre_cup.cpp, thiscall, ret 0x14): regra: na Copa da Grécia, nos dez grupos, o 1º e o 2º lugares viram, nas estatísticas, a posição 17 (o melhor, 1), o 3º 21 e o 4º 30; no mata-mata, como vêm;
- `gre_cup_set_fixture_substitutes()` = 0x5ea3d0 (gre_cup.cpp, thiscall, ret 4): regra: na Copa da Grécia as partidas da rodada 0xa têm 7 reservas e 7 substituições; as outras, 7 reservas e 3 substituições;
- `gre_cup_build_fate_news_text()` = 0x5e9140 (gre_cup.cpp, thiscall, ret 0x28): regra: na Copa da Grécia, quem passa de um grupo (fases 0 a 9) sem notícia ganha a linha "{clube} na segunda fase" com o link do clube; com notícia, a notícia genérica do grupo; a eliminação, a notícia genérica; no mata-mata (fase 10), o resultado do confronto ou a vitória/derrota;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (11):** 11 acusadas.
- **Jogo real comparando até 2002-01-01:** 0 divergências (50da92ba).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 5582f908, original b219a1c0 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 377ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 378`
