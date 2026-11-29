# Batch 349 — the Italian awards; the Spanish awards; the French awards: the object, its 21 awards and the awards days; the French awards' team of the week; the Australian awards; the Australian month awards

**Routines:**
- `italy_awards_construct()` = 0x65fe30 (award/italy_awards.cpp, thiscall, ret 4): builds the Italian awards: the base with the class vtable, Italy as the nation, id 0xd and type 1; with a file, the saved awards; otherwise creates the awards;
- `italy_awards_init()` = 0x65fec0 (award/italy_awards.cpp, thiscall, ret 4): creates 25 awards (40 with the lower divisions): in Serie A the team of the week and of the year, manager, player, young player, top goalscorer, defender, goalkeeper, Italian and foreign player of the year; in B, C1 A and C1 B (and the three C2 groups) the team of the week and of the year, manager, player and top goalscorer; the top goalscorers come from the file only when the save is version 0x3e007 or later;
- `italy_awards_daily_update()` = 0x660ec0 (award/italy_awards.cpp, thiscall, ret 4): on 6 June, the manager of the year of each division, the Serie A player awards from the stats (player, young player up to 23, defender, goalkeeper, top goalscorer, Italian and foreign player), player and top goalscorer of the other divisions and the team of the season of each (the C2 groups only with the lower divisions); then, every day, the base daily update;
- `spain_awards_construct()` = 0x858ea0 (award/spain_awards.cpp, thiscall, ret 4): builds the Spanish awards: the base with the class vtable, Spain, id 0x12 and type 1; with a file, the saved ones; otherwise the eight awards;
- `spain_awards_init()` = 0x858f30 (award/spain_awards.cpp, thiscall, ret 4): creates the eight awards: the Spanish manager and player of the year and, in each division, the team of the week, the top goalscorer and the goalkeeper of the year;
- `spain_awards_daily_update()` = 0x8592c0 (award/spain_awards.cpp, thiscall, ret 4): on 16 June, the manager of the year (from the First Division), the top goalscorers and goalkeepers of the year of both divisions and the player of the year from the stats; then, every day, the base daily update;
- `france_awards_construct()` = 0x5c0980 (award/france_awards.cpp, thiscall, ret 4): rule: the French awards object is built for France; from a saved game of version 0x3e028 or later it loads them, otherwise it creates its awards;
- `france_awards_init()` = 0x5c0a20 (award/france_awards.cpp, thiscall, ret 4): rule: France has 21 awards: the manager of the year and five players of the year (player, foreign player, under 23, most popular and most unpopular); then for each division (First, Second, National) the team of the week, the team of the year, the players' player, the player and the goalkeeper of the year;
- `france_awards_daily_update()` = 0x5c1260 (award/france_awards.cpp, thiscall, ret 4): rule: on 20 December the player, foreign player, most popular and most unpopular player of the year come from the year ratings; on 6 June the manager of the year and the under 23 player (from the First Division) and, for each division, the players' player, the goalkeeper and the player of the year from the stats and the team of the season; then, every day, the base update;
- `france_awards_update_team_of_the_week()` = 0x5c1540 (award/france_awards.cpp, thiscall, ret 4): rule: the team of the week is built for the team of the week award of the French First Division, Second Division or National;
- `australia_awards_construct()` = 0x412540 (award/australia_awards.cpp, thiscall, ret 4): builds the Australian awards: the base with the class vtable, Australia as the nation, id 0x18 and type 1; with a file, the saved awards; otherwise the month ratings and the nine awards;
- `australia_awards_init()` = 0x412680 (award/australia_awards.cpp, thiscall, ret 4): creates the nine Australian awards, all of the NSL: the team of the week; the manager, the player and the young player of the month (October to May); the player, the under 21 player, the goalkeeper, the top goalscorer and the manager of the year;
- `australia_awards_daily_update()` = 0x412ac0 (award/australia_awards.cpp, thiscall, ret 4): on 20 June, the NSL year awards from the season's statistics: player, under 21 player (up to 21), goalkeeper, top goalscorer and manager of the year; on Australia's season end day the three month awards move on; then, every day, the base daily update;
- `australia_awards_on_month_change()` = 0x412c20 (award/australia_awards.cpp, thiscall): at the turn of the month, the NSL manager of the month (the staff records' best manager of the month, with his club), then the player of the month, with no age limit, and the young player of the month, up to 21, from the month ratings;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (14):** 13 caught. `sx04c_1_reputacao_menor` escaped: MEASURED GAP. The Serie A player of the year with a minimum reputation of 500 instead of 8500: the test career's winner is already above 8500, so the floor does not change the award. The career to 2002-08-01, the comparison to 2001-08-20 and the Portuguese load saw no difference. (gap in `PENDENCIAS.en.md`)
- **Real game comparing to 2002-01-01:** 0 divergences (aa00eb8c).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 1bfb8790, original 88515f10 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 348's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 349`
