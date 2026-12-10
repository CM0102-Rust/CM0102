# 379ª leva — os limites dos times B na virada portuguesa

**Rotinas:**
- `por_prm_apply_b_team_promotion_limits()` = 0x7d0320 (por_prm.cpp, thiscall, ret 0): com a Segunda Divisão B, nenhum time B termina na mesma divisão do clube principal: o da Liga de Honra cujo principal cai da Primeira cai junto (com a notícia) e salva um rebaixado; o que subiria é barrado e a vaga passa ao próximo indefinido; o mesmo nas zonas da Segunda B;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (1):** 0 acusadas. `sbE_13_zonas_trocadas` escapou: LACUNA MEDIDA. PORTUGUESE_B_TEAM_LIMITS passa as zonas da Segunda Divisao B portuguesa na ordem Centro, Norte, Sul em vez de Norte, Centro, Sul. A tabela so e lida por por_prm_apply_b_team_promotion_limits (0x7d0320, "sbE_13 portuguese b team limits" 1: a virada portuguesa, no verao de 2002). A ordem das zonas so decide qual zona tem o choque de times B resolvido primeiro; sem choque, as tres sao percorridas sem mudar nada [inferencia: a impressao, as partidas e o banco sairam iguais]. A comparacao (compare_b_team_clashes) so veria a virada, depois de 2001-08-20; a carga do save nao passa por ela. A carreira ate 2002-08-01 (parada em 2002-212), a comparacao e a carga em portugues nao viram diferenca. (lacuna em `PENDENCIAS.md`)
- **Jogo real comparando até 2002-01-01:** 0 divergências (077bf4d8).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 c11fa745, original 95e4c19a (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 378ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 379`
