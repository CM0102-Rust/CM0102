*[Versão em português](LEIA.md).*

# Re-proof of the benches' mutations (2026-11-28 and 2026-11-29)

## The defect
From 2026-11-27 to 2026-11-28, a batch's mutations were split between the main folder and the benches (`mutacoes.py --paralelo`). Each bench was given the base computed in the main folder (`--base-dada`).

But the day's log (the chained memory hash, `memory=`) and the final print depend on the game folder. So every mutation run on a bench "diverged from the base on 2001-001" within 5 to 10 s: a false catch. The bench parts of batches 341 and 343 to 348 proved nothing. Batch 342 ran in a worktree, with no benches.

## The fix
In `mutacoes.py`, each bench now starts right at the beginning and runs its own base, at the same time as the main folder's base. The shared mutation queue works as before.

## The re-proof
The 130 mutations "caught on day 1" were redone, each bench alone with its own base:
- the lists are in `engenharia-reversa/mutacoes/_reprova_N.py`;
- the outputs are in this folder;
- the scripts are `rodar.sh` (career, comparison and Portuguese load) and `rodar_jogo.sh` (comparison only).

In batch 345, 11 mutations had been "caught" in the comparison by a comparer false alarm, the Champions Cup entrant slots one, fixed in batch 349. They were redone with the comparison only (`_reprova_345c`), and the remaining ones with `_reprova_345b`.

| Batch | Redone | Escapes and measured gaps |
|---|---|---|
| 341 | 26 | 8 |
| 343 | 8 | 1 |
| 344 | 9 | 1 |
| 345 | 48 | 10 (5 only show after 2001-08-20) |
| 346 | 6 | 1 |
| 347 | 4 | 0 |
| 348 | 29 | 5 (2 with the branch outside the base) |

Each escape is explained in its batch's `escapadas.py`.
