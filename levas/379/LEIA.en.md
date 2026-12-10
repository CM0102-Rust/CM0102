# Batch 379 — the Portuguese B team limits at the turnover

**Routines:**
- `por_prm_apply_b_team_promotion_limits()` = 0x7d0320 (por_prm.cpp, thiscall, ret 0): with the Second Division B, no B team ends in the same division as its senior club: a Liga de Honra one whose senior club goes down from the Premier Division goes down too (with the news) and saves a relegated club; one that would go up is held back and the place goes to the next undecided club; the same in the Second Division B zones;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (1):** 0 caught. `sbE_13_zonas_trocadas` escaped: MEASURED GAP. PORTUGUESE_B_TEAM_LIMITS lists the Portuguese Second Division B zones as Central, North, South instead of North, Central, South. The table is only read by por_prm_apply_b_team_promotion_limits (0x7d0320, "sbE_13 portuguese b team limits" 1: the Portuguese turnover, in the summer of 2002). The zone order only decides which zone gets its B team clash resolved first; with no clash, the three are walked without changing anything [inference: the fingerprint, matches and bank came out equal]. The comparison (compare_b_team_clashes) would only see the turnover, after 2001-08-20; the save load does not go through it. The career to 2002-08-01 (stopped at 2002-212), the comparison and the Portuguese load saw no difference. (gap in `PENDENCIAS.en.md`)
- **Real game comparing to 2002-01-01:** 0 divergences (077bf4d8).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 c11fa745, original 95e4c19a (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 378's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 379`
