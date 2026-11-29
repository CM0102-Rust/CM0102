# Batch 352 — the Norwegian awards

**Routines:**
- `norway_awards_construct()` = 0x793940 (award/norway_awards.cpp, thiscall, ret 4): builds the Norwegian awards: the base with the class vtable, Norway, id 0xf and type 1; with a file, the saved ones; otherwise the month ratings and the eleven awards;
- `norway_awards_init()` = 0x793a80 (award/norway_awards.cpp, thiscall, ret 4): creates the eleven awards: player, goalkeeper, defender, midfielder and attacker of the year, and in each division the team of the week and the manager and player of the month (April to October); the month awards come from the file only when the save is version 0x3e007 or later, and a save before 0x3e009 holds two placeholder awards before each pair, read and discarded;
- `norway_awards_daily_update()` = 0x7942c0 (award/norway_awards.cpp, thiscall, ret 4): on 20 November, player, goalkeeper, defender, midfielder and attacker of the year from the year ratings top three by position; on the season end day, the four month awards move on to the next year; then, every day, the base daily update;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (3):** 3 caught.
- **Real game comparing to 2002-01-01:** deferred to the audit's accumulated comparison (decision of 5 Nov 2026).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 77f1b62b, original 991f83d3 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 351's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 352`
