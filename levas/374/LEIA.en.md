# Batch 374 — the Regionalliga steps of the German turnover; the leagues divided into sections and the German Regionalliga constructor, rules and table; the German Regionalliga schedule, South stage and club array; the German Regionalliga predicted positions and season turnover

**Routines:**
- `ger_first_exchange_regional_lower_division_clubs()` = 0x5db980 (ger_first.cpp, thiscall, ret 0): with the Regionalliga loaded, the relegated clubs of both sections go down to the lower division and as many German lower division clubs (one fewer with 19 in the Regionalliga), by strength with the best ones shuffled, go up;
- `ger_first_relegate_b_teams_of_relegated_clubs()` = 0x5dbf50 (ger_first.cpp, thiscall, ret 0): a Regionalliga B team whose senior club goes down from the 2. Bundesliga is relegated too (with the news);
- `construct_ger_regional()` = 0x5dcbd0 (ger_regional.cpp, thiscall, ret 8): rule: the Regionalliga is a league of the game's year under the German league discipline rules, in two sections (North in its own table, South as a stage); with nothing saved, it builds the rules, the North table, the order, the statistics, the fixtures, the South stage and the predicted positions;
- `ger_regional_set_up_rules()` = 0x5dd9f0 (ger_regional.cpp, thiscall, ret 0): rule: the Regionalliga is played home and away, 3 points a win and 1 a draw; two from each section go up to the 2. Bundesliga and four go down (five in 2000), with no league below;
- `ger_regional_create_table()` = 0x5dd7f0 (ger_regional.cpp, thiscall, ret 0): rule: the Regionalliga North has 18 clubs (19 in 2000), those of the North section in database order; a B team whose senior club is above cannot go up;
- `ger_regional_create_schedule()` = 0x5dcef0 (ger_regional.cpp, thiscall, ret 0x10): rule: the North has 34 rounds from 30 July to 20 May (38 in 2000); the South has 34 rounds over the same season, with rounds 21 and 22 on the same day (25 February: a defect of the original);
- `ger_regional_create_south_stage()` = 0x5ddc50 (ger_regional.cpp, thiscall, ret 4): rule: the Regionalliga South is a stage of its own with the 18 clubs of the South section, home and away, two going up and four down; a B team whose senior club is above cannot go up;
- `ger_regional_get_club_array()` = 0x5ddff0 (ger_regional.cpp, thiscall, ret 8): rule: the Regionalliga clubs are the North table's followed by the South stage's: 36 (37 in 2000);
- `ger_regional_set_predicted_positions()` = 0x5de130 (ger_regional.cpp, thiscall, ret 0): rule: the Regionalliga predicted positions: each section's clubs by reputation, the best first, in places 1, 3, 5... (both sections get the same odd places);
- `ger_regional_start_new_season()` = 0x5dda90 (ger_regional.cpp, thiscall, ret 0): rule: at the season turn the Regionalliga archives the season, clears the North table, the dates and the South stage, moves the year on and rebuilds the rules, the North table, the order, the fixtures and the South stage; then the predicted positions and the referee renewal;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (9):** 8 caught. `rx10_4_tabela_invertida` escaped: MEASURED GAP. GerRegional::create_table (0x5dd7f0, "rx10_4 regionalliga north table" 2: game creation and the turnover) puts the Regionalliga North clubs into the table rows in reverse order. The clubs are the same; only each one's first row changes. The comparer (compare_section_table) only runs the original and checks the plan (each row a club of the right division and section), which the reversal keeps. The initial order changes nothing in the career: the fingerprint, matches and bank came out equal [inference: the table is re-sorted by standing before it is read, and the schedule does not come from the row order]. The career to 2002-08-01 (stopped at 2002-212), the comparison to 2001-08-20 and the Portuguese load saw no difference. (gap in `PENDENCIAS.en.md`)
- **Real game comparing to 2002-01-01:** 0 divergences (e54c9be3).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 def44500, original 123411c8 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 373's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 374`
