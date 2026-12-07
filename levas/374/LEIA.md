# 374ª leva — os passos da Regionalliga na virada alemã; as ligas divididas em seções e o construtor, as regras e a tabela da Regionalliga alemã; o calendário, a fase Sul e a lista de clubes da Regionalliga alemã; as posições previstas e a virada da Regionalliga alemã

**Rotinas:**
- `ger_first_exchange_regional_lower_division_clubs()` = 0x5db980 (ger_first.cpp, thiscall, ret 0): com a Regionalliga carregada, os rebaixados das duas seções caem para a divisão inferior e o mesmo número de clubes alemães da inferior (um a menos com 19 na Regionalliga), pela força com os melhores sorteados, sobe;
- `ger_first_relegate_b_teams_of_relegated_clubs()` = 0x5dbf50 (ger_first.cpp, thiscall, ret 0): o time B da Regionalliga cujo clube principal cai da 2. Bundesliga também é rebaixado (com a notícia);
- `construct_ger_regional()` = 0x5dcbd0 (ger_regional.cpp, thiscall, ret 8): regra: a Regionalliga é uma liga do ano do jogo com as regras disciplinares da liga alemã, em duas seções (a Norte na tabela própria, a Sul como fase); sem estado salvo, monta as regras, a tabela Norte, a ordem, as estatísticas, os jogos, a fase Sul e as posições previstas;
- `ger_regional_set_up_rules()` = 0x5dd9f0 (ger_regional.cpp, thiscall, ret 0): regra: a Regionalliga tem turno e returno, 3 pontos por vitória e 1 por empate; dois de cada seção sobem para a 2. Bundesliga e quatro caem (cinco em 2000), sem liga abaixo;
- `ger_regional_create_table()` = 0x5dd7f0 (ger_regional.cpp, thiscall, ret 0): regra: a Regionalliga Norte tem 18 clubes (19 em 2000), os da seção Norte na ordem da base; o time B cujo clube principal está acima não pode subir;
- `ger_regional_create_schedule()` = 0x5dcef0 (ger_regional.cpp, thiscall, ret 0x10): regra: a Norte tem 34 rodadas de 30 de julho a 20 de maio (38 em 2000); a Sul tem 34 rodadas na mesma temporada, com as rodadas 21 e 22 no mesmo dia (25 de fevereiro: defeito do original);
- `ger_regional_create_south_stage()` = 0x5ddc50 (ger_regional.cpp, thiscall, ret 4): regra: a Regionalliga Sul é uma fase própria com os 18 clubes da seção Sul, turno e returno, dois sobem e quatro caem; o time B cujo clube principal está acima não pode subir;
- `ger_regional_get_club_array()` = 0x5ddff0 (ger_regional.cpp, thiscall, ret 8): regra: os clubes da Regionalliga são os da tabela Norte seguidos dos da fase Sul: 36 (37 em 2000);
- `ger_regional_set_predicted_positions()` = 0x5de130 (ger_regional.cpp, thiscall, ret 0): regra: as posições previstas da Regionalliga: os clubes de cada seção pela reputação, o melhor primeiro, nas posições 1, 3, 5... (as duas seções recebem as mesmas posições ímpares);
- `ger_regional_start_new_season()` = 0x5dda90 (ger_regional.cpp, thiscall, ret 0): regra: na virada a Regionalliga arquiva a temporada, limpa a tabela Norte, as datas e a fase Sul, passa o ano e refaz as regras, a tabela Norte, a ordem, os jogos e a fase Sul; depois as posições previstas e a renovação dos árbitros;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (9):** 8 acusadas. `rx10_4_tabela_invertida` escapou: LACUNA MEDIDA. GerRegional::create_table (0x5dd7f0, "rx10_4 regionalliga north table" 2: a criacao do jogo e a virada) poe os clubes da Regionalliga Norte nas linhas da tabela em ordem inversa. Os clubes sao os mesmos; so a linha inicial de cada um muda. O comparador (compare_section_table) so roda a original e confere o plano (cada linha com um clube da divisao e da secao certas), que a inversao mantem. A ordem inicial nao muda nada na carreira: a impressao, as partidas e o banco sairam iguais [inferencia: a tabela e reordenada pela classificacao antes de ser lida, e o calendario nao sai da ordem das linhas]. A carreira ate 2002-08-01 (parada em 2002-212), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca. (lacuna em `PENDENCIAS.md`)
- **Jogo real comparando até 2002-01-01:** 0 divergências (e54c9be3).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 def44500, original 123411c8 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 373ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 374`
