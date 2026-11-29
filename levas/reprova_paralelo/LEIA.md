*[English version](LEIA.en.md).*

# Reprova das mutações das bancadas (28 e 29/11/2026)

## O defeito
De 27 a 28/11/2026, as mutações de uma leva se dividiam entre a pasta principal e as bancadas (`mutacoes.py --paralelo`). Cada bancada recebia a base calculada na pasta principal (`--base-dada`).

Só que o diário do dia (o hash encadeado da memória, `memory=`) e a impressão final dependem da pasta do jogo. Por isso, toda mutação rodada numa bancada "divergia da base em 2001-001" em 5 a 10 s: era um falso acusado. As partes das bancadas das levas 341 e 343 a 348 não provaram nada. A 342ª rodou numa worktree, sem bancadas.

## A correção
No `mutacoes.py`, cada bancada começa já no início e roda a própria base, ao mesmo tempo que a base da pasta principal. A fila compartilhada de mutações continua como antes.

## A reprova
As 130 mutações "acusadas no dia 1" foram refeitas, cada bancada sozinha com a própria base:
- as listas estão em `engenharia-reversa/mutacoes/_reprova_N.py`;
- as saídas estão nesta pasta;
- os roteiros são o `rodar.sh` (carreira, comparação e carga em português) e o `rodar_jogo.sh` (só a comparação).

Na 345ª, 11 mutações foram "acusadas" na comparação por um alarme falso de comparador, o das vagas da Copa dos Campeões, corrigido na 349ª. Elas foram refeitas só pela comparação (`_reprova_345c`), e as que faltavam, pelo `_reprova_345b`.

| Leva | Refeitas | Escapadas e lacunas medidas |
|---|---|---|
| 341ª | 26 | 8 |
| 343ª | 8 | 1 |
| 344ª | 9 | 1 |
| 345ª | 48 | 10 (5 só aparecem depois de 2001-08-20) |
| 346ª | 6 | 1 |
| 347ª | 4 | 0 |
| 348ª | 29 | 5 (2 com o ramo fora da base) |

Cada escapada está explicada no `escapadas.py` da sua leva.
