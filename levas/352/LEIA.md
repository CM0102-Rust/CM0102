# 352ª leva — os prêmios da Noruega

**Rotinas:**
- `norway_awards_construct()` = 0x793940 (award/norway_awards.cpp, thiscall, ret 4): monta os prêmios da Noruega: a base com a tabela virtual da classe, a Noruega, o id 0xf e o tipo 1; com arquivo, os salvos; senão as notas do mês e os onze prêmios;
- `norway_awards_init()` = 0x793a80 (award/norway_awards.cpp, thiscall, ret 4): cria os onze prêmios: jogador, goleiro, defensor, meio-campista e atacante do ano, e em cada divisão a equipe da semana e os técnico e jogador do mês (de abril a outubro); os prêmios do mês só vêm do arquivo se o save for da versão 0x3e007 em diante, e um save anterior a 0x3e009 traz dois prêmios de enchimento antes de cada par, lidos e descartados;
- `norway_awards_daily_update()` = 0x7942c0 (award/norway_awards.cpp, thiscall, ret 4): em 20 de novembro, jogador, goleiro, defensor, meio-campista e atacante do ano pelos três melhores das notas do ano por posição; no dia do fim da temporada, os quatro prêmios do mês passam ao ano seguinte; depois, todo dia, a atualização da base;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (3):** 3 acusadas.
- **Jogo real comparando até 2002-01-01:** adiado para a comparação acumulada da auditoria (decisão de 05/11/2026).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 77f1b62b, original 991f83d3 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 351ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 352`
