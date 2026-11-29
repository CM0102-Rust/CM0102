# 349ª leva — os prêmios da Itália; os prêmios da Espanha; os prêmios franceses: o objeto, os seus 21 prêmios e os dias dos prêmios; a equipe da semana dos prêmios franceses; os prêmios da Austrália; os prêmios do mês da Austrália

**Rotinas:**
- `italy_awards_construct()` = 0x65fe30 (award/italy_awards.cpp, thiscall, ret 4): monta os prêmios da Itália: a base com a tabela virtual da classe, a Itália como nação, o id 0xd e o tipo 1; com arquivo, os prêmios salvos; senão cria os prêmios;
- `italy_awards_init()` = 0x65fec0 (award/italy_awards.cpp, thiscall, ret 4): cria 25 prêmios (40 com as divisões inferiores): na Série A a equipe da semana e a do ano, técnico, jogador, jovem, artilheiro, defensor, goleiro, italiano e estrangeiro do ano; na B, C1 A e C1 B (e nos três grupos da C2) a equipe da semana e a do ano, técnico, jogador e artilheiro; os artilheiros só vêm do arquivo se o save for da versão 0x3e007 em diante;
- `italy_awards_daily_update()` = 0x660ec0 (award/italy_awards.cpp, thiscall, ret 4): em 6 de junho, o técnico do ano de cada divisão, os prêmios de jogador da Série A pelas estatísticas (jogador, jovem até 23, defensor, goleiro, artilheiro, italiano e estrangeiro), jogador e artilheiro das outras divisões e a equipe da temporada de cada uma (os grupos da C2 só com as divisões inferiores); depois, todo dia, a atualização da base;
- `spain_awards_construct()` = 0x858ea0 (award/spain_awards.cpp, thiscall, ret 4): monta os prêmios da Espanha: a base com a tabela virtual da classe, a Espanha, o id 0x12 e o tipo 1; com arquivo, os salvos; senão os oito prêmios;
- `spain_awards_init()` = 0x858f30 (award/spain_awards.cpp, thiscall, ret 4): cria os oito prêmios: técnico e jogador espanhol do ano e, em cada divisão, a equipe da semana, o artilheiro e o goleiro do ano;
- `spain_awards_daily_update()` = 0x8592c0 (award/spain_awards.cpp, thiscall, ret 4): em 16 de junho, o técnico do ano (pela Primeira Divisão), os artilheiros e os goleiros do ano das duas divisões e o jogador do ano pelas estatísticas; depois, todo dia, a atualização da base;
- `france_awards_construct()` = 0x5c0980 (award/france_awards.cpp, thiscall, ret 4): regra: os prêmios franceses são da França; de um jogo salvo na versão 0x3e028 ou depois são lidos, senão criados;
- `france_awards_init()` = 0x5c0a20 (award/france_awards.cpp, thiscall, ret 4): regra: a França tem 21 prêmios: o técnico do ano e cinco jogadores do ano (jogador, estrangeiro, sub-23, o mais popular e o mais impopular); depois, em cada divisão (Primeira, Segunda, National), a equipe da semana, a equipe do ano, o jogador dos jogadores, o jogador e o goleiro do ano;
- `france_awards_daily_update()` = 0x5c1260 (award/france_awards.cpp, thiscall, ret 4): regra: em 20 de dezembro saem o jogador, o estrangeiro, o mais popular e o mais impopular do ano pelas notas do ano; em 6 de junho o técnico do ano e o sub-23 (da Primeira Divisão) e, em cada divisão, o jogador dos jogadores, o goleiro e o jogador do ano pelas estatísticas e a equipe da temporada; depois, todo dia, a atualização da base;
- `france_awards_update_team_of_the_week()` = 0x5c1540 (award/france_awards.cpp, thiscall, ret 4): regra: a equipe da semana é montada para o prêmio da equipe da semana da Primeira Divisão, da Segunda ou do National franceses;
- `australia_awards_construct()` = 0x412540 (award/australia_awards.cpp, thiscall, ret 4): monta os prêmios da Austrália: a base com a tabela virtual da classe, a Austrália como nação, o id 0x18 e o tipo 1; com arquivo, os prêmios salvos; senão as notas do mês e os nove prêmios;
- `australia_awards_init()` = 0x412680 (award/australia_awards.cpp, thiscall, ret 4): cria os nove prêmios australianos, todos da NSL: a equipe da semana; o técnico, o jogador e o jovem do mês (de outubro a maio); o jogador, o sub-21, o goleiro, o artilheiro e o técnico do ano;
- `australia_awards_daily_update()` = 0x412ac0 (award/australia_awards.cpp, thiscall, ret 4): em 20 de junho, os prêmios do ano da NSL pelas estatísticas da temporada: jogador, sub-21 (até 21), goleiro, artilheiro e técnico do ano; no fim da temporada da Austrália, os três prêmios do mês passam à temporada seguinte; depois, todo dia, a atualização da base;
- `australia_awards_on_month_change()` = 0x412c20 (award/australia_awards.cpp, thiscall): na virada do mês, o técnico do mês da NSL (o melhor técnico do mês dos registros, com o clube dele), depois o jogador do mês, sem limite de idade, e o jovem do mês, até 21 anos, pelas notas do mês;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (14):** 13 acusadas. `sx04c_1_reputacao_menor` escapou: LACUNA MEDIDA. O jogador do ano da Serie A com a reputacao minima de 500 em vez de 8500: o escolhido da carreira de teste ja passa de 8500, entao o piso nao muda o premio. A carreira ate 2002-08-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca. (lacuna em `PENDENCIAS.md`)
- **Jogo real comparando até 2002-01-01:** 0 divergências (aa00eb8c).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 1bfb8790, original 88515f10 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 348ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 349`
