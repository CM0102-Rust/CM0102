# Batch 350 — the South Korean awards; the South Korean player of the month

**Routines:**
- `korea_awards_construct()` = 0x66e030 (award/korea_awards.cpp, thiscall, ret 4): builds the South Korean awards: the base with the class vtable, South Korea, id 0x1d and type 1; with a file, the saved ones; otherwise the month ratings (out of memory, the error box and no awards) and the seven awards;
- `korea_awards_init()` = 0x66e170 (award/korea_awards.cpp, thiscall, ret 4): creates the seven Korean awards, with no competition: the best 11 of the year, the player of the month (March to November), manager, player, top goalscorer, young player and most assisted player of the year; top goalscorer and assists come from the file only when the save is version 0x3e047 or later;
- `korea_awards_daily_update()` = 0x66e4d0 (award/korea_awards.cpp, thiscall, ret 4): on 26 November, the K-League manager of the year, player, young player, top goalscorer and most assisted player of the year from the year ratings top three, and the best 11 from the team of the season; on the season end day, the month award moves on; then, every day, the base daily update;
- `korea_awards_on_month_change()` = 0x66e610 (award/korea_awards.cpp, thiscall): at the turn of the month, the Korean player of the month from the month ratings, with no age limit;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (4):** 4 caught.
- **Real game comparing to 2002-01-01:** deferred to the audit's accumulated comparison (decision of 5 Nov 2026).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 0cfe340a, original 2cd58156 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 349's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 350`
