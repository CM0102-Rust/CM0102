# Batch 372 — the squad limits of Belgium and Germany and who a German club may sign; Belgium: who a Belgian club may sign in each window and which offers it may take part in; the progress codes of the Dutch Premier Division and the German Regional League; the Dutch First Division's progress codes and period winner news

**Routines:**
- `belgium_rules_fill_squad_restrictions()` = 0x424f80 (belgium_rules.cpp, thiscall, ret 8): rule: the age rule (+6 = 21) with two outside it (+8);
- `germany_rules_fill_squad_restrictions()` = 0x5e02d0 (germany_rules.cpp, thiscall, ret 8): rule: the non-EU (+5): 3 in the German Cup, 5 elsewhere;
- `germany_rules_can_sign_player()` = 0x5e00e0 (germany_rules.cpp, thiscall, ret 0x14): rule: outside the windows no (9); in the first window the base rule; in the second, a German club outside the top two divisions may not sign (9), nor buy from a German club of a less reputed division or of none (9); else the base rule;
- `belgium_rules_can_sign_player()` = 0x424d30 (belgium_rules.cpp, thiscall, ret 0x14): rule: in the first window the base rule; in the second, from a Belgian club only from a more reputed division (or the first division), else 9; in the third only first division clubs sign, and not from a Belgian club (9); outside them 9;
- `belgium_rules_can_make_offer()` = 0x424eb0 (belgium_rules.cpp, thiscall, ret 0x10): rule: the buyer goes through the rule set's own signing check (with the target's club as the seller, none for a type 5 contract); a seller with exchange players too, as if signing the target from the buyer; else the base rule;
- `hol_prm_set_club_progress()` = 0x5f87e0 (hol_prm.cpp, thiscall, ret 0x14): stores the club's three progress codes in the statistics; the play-off codes 16 and 17 become 15 in the best and 18 in the worst;
- `ger_regional_set_club_progress()` = 0x5de2a0 (ger_regional.cpp, thiscall, ret 0x14): stores the club's three progress codes in the statistics as odd values: each code c becomes 2c − 1;
- `hol_first_set_club_progress()` = 0x5f73d0 (hol_first.cpp, thiscall, ret 0x14): stores the club's three progress codes by the stage: in the league, a period winner is skipped, the best 2 to 7 becomes 2 and the worst 2 to 7 becomes 7; in the play-off groups, a Premier Division club stores them in its statistics (1 becomes 15, 2 to 4 become 18) and a First Division club adds 1 to each code;
- `hol_first_add_period_winner_news()` = 0x5f7330 (hol_first.cpp, thiscall, ret 8): sends the managers of the division the news of the club that won a period, with the period and the competition;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (10):** 9 caught. `cx10_10_regional_sem_impar` escaped: MEASURED GAP. GerRegional::set_club_progress (0x5de2a0) writes the three progress codes as 2c instead of 2c - 1 into the club's Regionalliga statistics entry (store_club_progress). These comp_stats bytes (current, best, worst) are read by screens and league decisions; the simulation's reader, Comp::is_club_still_in_contention (0x48f150, best == worst != 0), gives the same answer, because 2b == 2w exactly when 2b - 1 == 2w - 1 and the codes (1..36) never give 0. The career bank does not hash comp_stats [inference, from game_blocks in simulation.rs]. The routine has no branch counter; the comparer (compare_club_progress, side by side) would catch it, and did not before 2001-08-20 [inference: the Regionalliga writes no progress before then]. The career to 2002-06-01 (stopped at 2002-151), the comparison to 2001-08-20 and the Portuguese load saw no difference. (gap in `PENDENCIAS.en.md`)
- **Real game comparing to 2002-01-01:** deferred to the audit's accumulated comparison (decision of 5 Nov 2026).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 5faefd0c, original 76cbae71 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 371's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 372`
