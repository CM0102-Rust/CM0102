# 372ª leva — os limites de elenco da Bélgica e da Alemanha e quem um clube alemão pode contratar; a Bélgica: quem um clube belga pode contratar em cada janela e de que oferta pode participar; os códigos de progresso da Divisão Principal holandesa e da Regionalliga alemã; os códigos de progresso e a notícia do vencedor de período da Primeira Divisão holandesa

**Rotinas:**
- `belgium_rules_fill_squad_restrictions()` = 0x424f80 (belgium_rules.cpp, thiscall, ret 8): regra: a regra da idade (+6 = 21) com dois fora dela (+8);
- `germany_rules_fill_squad_restrictions()` = 0x5e02d0 (germany_rules.cpp, thiscall, ret 8): regra: os de fora da UE (+5): 3 na Copa da Alemanha, 5 nas outras;
- `germany_rules_can_sign_player()` = 0x5e00e0 (germany_rules.cpp, thiscall, ret 0x14): regra: fora das janelas não (9); na primeira janela a regra de base; na segunda, clube alemão fora das duas primeiras divisões não contrata (9), nem compra de clube alemão de divisão menos prestigiada ou sem divisão (9); senão a regra de base;
- `belgium_rules_can_sign_player()` = 0x424d30 (belgium_rules.cpp, thiscall, ret 0x14): regra: na primeira janela a regra de base; na segunda, de clube belga só de divisão mais prestigiada (ou da primeira divisão), senão 9; na terceira só os clubes da primeira divisão contratam, e não de clube belga (9); fora delas 9;
- `belgium_rules_can_make_offer()` = 0x424eb0 (belgium_rules.cpp, thiscall, ret 0x10): regra: o comprador passa pela própria regra de contratação (com o clube do alvo como vendedor, nenhum se o contrato for do tipo 5); o vendedor com jogadores de troca também, como se contratasse o alvo do comprador; senão a regra de base;
- `hol_prm_set_club_progress()` = 0x5f87e0 (hol_prm.cpp, thiscall, ret 0x14): guarda os três códigos de progresso do clube nas estatísticas; os códigos da repescagem 16 e 17 viram 15 no melhor e 18 no pior;
- `ger_regional_set_club_progress()` = 0x5de2a0 (ger_regional.cpp, thiscall, ret 0x14): guarda os três códigos de progresso do clube nas estatísticas como ímpares: cada código c vira 2c − 1;
- `hol_first_set_club_progress()` = 0x5f73d0 (hol_first.cpp, thiscall, ret 0x14): guarda os três códigos de progresso do clube pela fase: na liga, o vencedor de período não grava, o melhor de 2 a 7 vira 2 e o pior de 2 a 7 vira 7; nos grupos da repescagem, o clube da Eredivisie grava nas estatísticas dela (1 vira 15, 2 a 4 viram 18) e o da Eerste Divisie soma 1 a cada código;
- `hol_first_add_period_winner_news()` = 0x5f7330 (hol_first.cpp, thiscall, ret 8): envia aos técnicos da divisão a notícia do clube que venceu um período, com o período e a competição;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (10):** 9 acusadas. `cx10_10_regional_sem_impar` escapou: LACUNA MEDIDA. GerRegional::set_club_progress (0x5de2a0) grava os tres codigos de progresso como 2c em vez de 2c - 1 na entrada do clube na estatistica da Regionalliga (store_club_progress). Esses bytes (atual, melhor, pior) da comp_stats sao lidos por telas e decisoes de liga; o leitor da simulacao, Comp::is_club_still_in_contention (0x48f150, melhor == pior != 0), da a mesma resposta, porque 2b == 2w se e so se 2b - 1 == 2w - 1 e os codigos (1..36) nunca dao 0. O banco da carreira nao hasheia a comp_stats [inferencia, pelo game_blocks do simulation.rs]. A rotina nao tem contador de ramo; o comparador (compare_club_progress, lado a lado) acusaria, e nao acusou ate 2001-08-20 [inferencia: a Regionalliga nao grava progresso antes disso]. A carreira ate 2002-06-01 (parada em 2002-151), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca. (lacuna em `PENDENCIAS.md`)
- **Jogo real comparando até 2002-01-01:** adiado para a comparação acumulada da auditoria (decisão de 05/11/2026).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 5faefd0c, original 76cbae71 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 371ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 372`
