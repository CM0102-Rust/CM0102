# Batch 378 — the Russian players of the month; the Scottish month awards; the squad limits of Greek, Croatian and Polish matches; the squad limits of Russian and Turkish matches and the Greek loan check; the Greek Cup staff records, progress codes and bench; the Greek Cup fate news

**Routines:**
- `russia_awards_on_month_change()` = 0x7ec6c0 (award/russia_awards.cpp, thiscall): at the turn of the month (except June), the player of the month of each division, the best of the month ratings, with his club; never runs, because Russia has no month ratings (defect of the original);
- `scotland_awards_on_month_change()` = 0x7f6010 (award/scotland_awards.cpp, thiscall): at the turn of the month, the manager of the month of each division and, division by division, the player of the month and the young player of the month (up to 21), the best of the month ratings, with their club;
- `greece_rules_fill_squad_restrictions()` = 0x5ed020 (greece_rules.cpp, thiscall, ret 8): rule: no limits (0xff) except the non-EU (+5): 5 in the Greek top flight, 4 elsewhere;
- `croatia_rules_fill_squad_restrictions()` = 0x518620 (croatia_rules.cpp, thiscall, ret 8): rule: no limits (0xff) except four foreign players (+0);
- `poland_rules_fill_squad_restrictions()` = 0x7cd960 (poland_rules.cpp, thiscall, ret 8): rule: no limits (0xff) except five foreign players (+2);
- `russia_rules_fill_squad_restrictions()` = 0x7ec950 (russia_rules.cpp, thiscall, ret 8): rule: no limits (0xff) except three foreign players (+2) in the Russian top flight;
- `turkey_rules_fill_squad_restrictions()` = 0x9021d0 (turkey_rules.cpp, thiscall, ret 8): rule: six foreign players (+2) in the top flight and the Turkish Cup, none in the division below; in reserve matches the age rule (+0x16 = 21, +0x17 = 0, +0x26 = the reserve competition);
- `greece_rules_can_loan_player()` = 0x5ed060 (greece_rules.cpp, thiscall, ret 0x10): rule: every loan is allowed (1); the slot of Greece, Croatia and Poland;
- `gre_cup_update_staff_records_for_status()` = 0x5e9ca0 (gre_cup.cpp, thiscall, ret 0x18): rule: in the Greek Cup a club going through a group (stages 0 to 9) gets the qualified record (round 0x14, weight 40) and one going out the failed record; in the knockout (stage 10) elimination and progress weigh by round (50 to 100 over 5 rounds), and the winner and runner-up get the final records;
- `gre_cup_set_club_progress()` = 0x5ea2d0 (gre_cup.cpp, thiscall, ret 0x14): rule: in the Greek Cup, in the ten groups, 1st and 2nd place become position 17 in the statistics (the best one, 1), 3rd 21 and 4th 30; in the knockout, as they come;
- `gre_cup_set_fixture_substitutes()` = 0x5ea3d0 (gre_cup.cpp, thiscall, ret 4): rule: in the Greek Cup the matches of round 0xa have 7 substitutes named and 7 substitutions; the others, 7 named and 3 substitutions;
- `gre_cup_build_fate_news_text()` = 0x5e9140 (gre_cup.cpp, thiscall, ret 0x28): rule: in the Greek Cup a club going through a group (stages 0 to 9) with no news item gets the line "{club} through to second round" with a link to the club; with a news item, the generic group news; an exit, the generic news; in the knockout (stage 10), the tie result or the win/defeat news;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (11):** 11 caught.
- **Real game comparing to 2002-01-01:** 0 divergences (50da92ba).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 5582f908, original b219a1c0 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 377's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 378`
