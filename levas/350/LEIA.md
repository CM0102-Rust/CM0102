# 350ª leva — os prêmios da Coreia do Sul; o jogador do mês da Coreia do Sul

**Rotinas:**
- `korea_awards_construct()` = 0x66e030 (award/korea_awards.cpp, thiscall, ret 4): monta os prêmios da Coreia do Sul: a base com a tabela virtual da classe, a Coreia do Sul, o id 0x1d e o tipo 1; com arquivo, os salvos; senão as notas do mês (sem memória, a caixa de erro e nenhum prêmio) e os sete prêmios;
- `korea_awards_init()` = 0x66e170 (award/korea_awards.cpp, thiscall, ret 4): cria os sete prêmios coreanos, sem competição: a seleção do ano, o jogador do mês (de março a novembro), técnico, jogador, artilheiro, jovem e o de mais assistências do ano; artilheiro e assistências só vêm do arquivo se o save for da versão 0x3e047 em diante;
- `korea_awards_daily_update()` = 0x66e4d0 (award/korea_awards.cpp, thiscall, ret 4): em 26 de novembro, o técnico do ano da K-League, jogador, jovem, artilheiro e o de mais assistências do ano pelos três melhores das notas do ano, e a seleção do ano pela equipe da temporada; no dia do fim da temporada, o prêmio do mês passa à temporada seguinte; depois, todo dia, a atualização da base;
- `korea_awards_on_month_change()` = 0x66e610 (award/korea_awards.cpp, thiscall): na virada do mês, o jogador do mês coreano pelas notas do mês, sem limite de idade;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (4):** 4 acusadas.
- **Jogo real comparando até 2002-01-01:** adiado para a comparação acumulada da auditoria (decisão de 05/11/2026).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 0cfe340a, original 2cd58156 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 349ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 350`
