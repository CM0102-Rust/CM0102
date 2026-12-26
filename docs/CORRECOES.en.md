# Fixes of the original's defects (CM0102-Fixes)

This repository starts from the public main (64099b76, 18/12/2026) and fixes, in the Rust (`rust/src/motor/...`), the defects listed in [DEFEITOS_DO_ORIGINAL.en.md](DEFEITOS_DO_ORIGINAL.en.md). The fix holds for the DLL and for the standalone exe (`exe/`, built by `montar_exe.py`), which share the code. Each item's status is in the list's "Status" column; this document says how the fixes were made and proven, and what is left for Lucas to decide.

## 1. How each fix is marked

- In the code, a short comment `fix (DEFEITOS_DO_ORIGINAL <address>)` says what the original did.
- When the fix changes the result, the `fixed!` macro (in `rust/src/motor/macros.rs`) writes a line `fix <address> (#n): <what it did> (the original would ...)` to `ddraw.log`. It comes out on the 1st, 2nd, 3rd, 10th, 100th, 1000th... time, with the count. It proves the defective path happens in a career, and shows the value the original would have used (the defect before) and the fixed value (its absence after).
- In the list, the status is "**fixed** (Fixes, 18/12/2026): ...". The items the Rust copy already handled since the port (stack garbage replaced by 0, null guards) are marked "fixed (since the port)". Two items are "not applicable" and one is "no defect in 3.9.68".
- `engenharia-reversa/marcar_defeito.py ITEMS.tsv` marks the list's rows in pt and en at once.

## 2. What was fixed

| Group | Items |
|---|---|
| Names and texts | renewed referees' second name (0x79cee0); the board's squad sentences (0x693850); link and gender of the relegated reserve side news (0x48ee40); the "2009/0" season text |
| Sums | the away manager's rating (0x868830); days cut on appeal (0x557000); money in 64 bits: transfer budget (0x599135), the offer check (0x8cfe51), board requests and ultimatum (0x6a8e56, 0x6acfa5), maximum wage (0x5968ee); free memory (0x7a1737) |
| Players | pace lost to injury (0x62b7b0); creativity with CA ≥ 125 (0x6ec010); player-coach in one slot only (0x7a65d0); friction on the player's own contract (0x5d6d10); squads without repeated copies (0x53bd10, 0x7a6f10, 0x53c190, the 0x4cbd20 path and the loan to the B side); age byte (0x53ab90); caps and international goals stop at 255; marking and positioning above 127 (0x6ef644, 0x6ef6d8) |
| Stack garbage | the league N in the board's confidence (0x697c40, approved on 26/10); the year awards (0x931ae0); the average of a side without minutes (0x6d1cc0); bit 0x80 of the person record at creation (0x828548); the 2002 World Cup slots (0x92bf50) |
| Competitions | referees beyond 15 leagues (0x79bf60); Irish Super Cup (0x63b2ae); Argentine Second averages (0x409d41, 0x409e24, 0x409d7e); a Swedish section with fewer clubs (0x892693); Serie A tie-break (0x641dc0); European qualifying (0x584990); full entrant book (0x585a5a, 0x5862a4, 0x633e03); call-up counts (0x7772f7); history order (0x444500); rating record (0x4a19f0); Intercontinental Cup menu (0x6695ac); penalty shoot-out (0x6be931) |
| Market and board | bid markers in state 2 (0x84aec6); termination cancels the offers (0x4e567f); "reject below the asking price" on holiday (0x8c8233); work permit of loanees (0x8c3ba6); the viewed club slot (0x90d893) |
| Database and save | per-nation name index (0x539750, both rows); database index resolution (0x5315a0, both rows); club keys after the trim (0x60ba80); reputation drawn at creation (+0x80); international ban found by id (0x556c10) |
| Null guards (community) | 0x8e7bec, 0x85a556, 0x8e8827, 0x48ce46, 0x84aebb, 0x86d606, 0x8c94c5, 0x5f74ac, 0x4b07b0, 0x8c3caa, 0x85d8a0 (approved), 0x4ae300, 0x88bc70; History of the divisions without statistics (0x4901b7); call-up with duplicates (0x76c021) |

## 3. The proofs

### 3.1 Long careers (the standalone exe against the DLL, both with the fixes)

`comparar_exe.py` runs the automatic holiday career twice in the same test folder (`D:\Sistemas\clz_testes\fixes_jogo`, a clean copy of `jogo_testes`): first the DLL in Rust mode, then the standalone exe. Both have the fixes; they must reach the date and be equal to each other. Each run's binaries are in `D:\Sistemas\clz_testes\fixes_bin\<batch>` and the result in `D:\Sistemas\clz_testes\fixes_notas\`.

| Career | Binaries | Result |
|---|---|---|
| ENG to 2002-01-01 | batch 1 (26 fixes) | equal: 245,798,433 draws, fingerprint `d5ada91c4b24048d`, 10,254 matches, bank `a54d7954d6518932` |
| 8 leagues to 2003-01-31 | batch 5 | equal: 2,519,436,398 draws, fingerprint `c71f1a7f124dab61`, 99,330 matches, bank `e16e6462992a7ce7` (1,684 s the DLL, 1,399 s the exe) |
| ENG to 2002-01-01 | final | equal: 247,131,693 draws, fingerprint `c1c4e5217af76546`, 10,314 matches, bank `9c7f43dbc4cbb9ef` |
| 8 leagues to 2003-01-31 | final2 (with Lucas's answers) | equal: 2,536,036,562 draws, fingerprint `4e1def0d34a866da`, 99,420 matches, bank `15856d8e5e65de0f` (1,688 s the DLL, 1,514 s the exe); 22 fixes show up in the log, among them the Australian league (0x411d82), the national teams (0x544859, 0x69bafb), the regens (0x5d4d52) and fitness (0x62c976) |

The career without the fixes (public main, `docs/EXE_INDEPENDENTE.md` §6) gave 245,349,756 draws and fingerprint `2e5838c65cb77a0a` under the same conditions: the fixes change the career, as expected, and the change is the same in both binaries.

### 3.2 The fixes seen in the careers

`fix` lines of the careers' logs (DLL and exe give the same ones). Each shows the defect (the original's value) and the fixed value. Examples from the ENG career to 2002-01-01:

```
fix 0x697c40 (#1): club 0x1b20dba6: league size 20 (the original would read 0)
fix 0x697c40 (#100): club 0x1b22fe9b: league size 24 (the original would read 20)
fix 0x868830 (#1): away manager season points 1171 (the original would add the home side's 34)
fix 0x6ec010 (#1): CA 132 creativity from vision 12 (the original would keep -40)
fix 0x5d6d10 (#1): friction on the player's own contract (the original would use squad slot 10, 0x1b9afd28)
fix 0x7772f7 (#1): call-ups of the last club 0x1b2fb762 (1) recorded
fix 0x4a19f0 (#1): all-time rating record not given to a holder of 3 games
fix 0x8c3ba6 (#1): loaned player 0x1b9c4872: the match counts for his work permit
fix 0x84aec6 (#1): bid markers cleared for a club in state 2
```

The 8-league career to 2003-01-31 also showed:

```
fix 0x79cee0 (#1): referee second name from the second-name table
fix 0x62b7b0 (#1): injury lowers pace 19 (the original would lower acceleration 18)
fix 0x7a65d0 (#1): player-coach 0x1b9bda04 in one empty coach slot only
fix 0x6ef644 (#1): match player byte +0x112 251 kept at 127
fix 0x931ae0 (#1): year rating entry 0x27282bc5 found in an unfilled slot: collected
fix 0x60ba80 (#1): club row 1215 -> 669: 2 keys rewritten (the original would rewrite 1)
fix 0x539750 (#1): nation 56 name stretch of 3 rows written (the last group)
fix 0x92bf50 (#1): World Cup draw slots zeroed (the heap left something there)
fix 0x7a1737 (#1): free memory 4095 + 4095 MB (the 32-bit sum would wrap)
fix club +0x80 (#1): club 2340 without reputation: 3483 (the original would write -101)
```

The DLL's and the exe's `fix` lines are the same, except 0x7a1737: in simulation mode the DLL fixes the free memory at 2047 MB, and the exe reads the machine's (with more than 4 GB the original's sum would wrap).

Fixes seen in the careers (19 of the 64 `fixed!` marks): 0x697c40, 0x5d6d10, 0x868830, 0x6ec010, 0x7772f7, 0x84aec6, 0x8c3ba6, 0x90d893, 0x4a19f0, 0x539750, 0x60ba80, 0x62b7b0, 0x6ef644, 0x79cee0, 0x7a1737, 0x7a65d0, 0x92bf50, 0x931ae0, club +0x80.

### 3.3 The normal game

`normal_exe.py` (no `CM_*` variable, no simulation, a window on a desktop of its own) with the final exe, in `D:\Sistemas\clz_testes\fixes_normal`: settings, new game and save load (FeriasTesteSave), 300 s each, no stop, no box and in the 800×600 window (result in `fixes_notas\normal_exe_final.txt`).

### 3.4 What was not exercised

The fixes of rare paths do not show up in the test careers: the unedited 2001 database has no club without a nation, no league without clubs, no nation with 16 leagues, no incomplete Swedish section (the extra division is not chosen), no money above 2 billion, no age above 127 and no player with more than 255 caps. For those the proof is the reading of the code against the disassembly cited in the list. The other fixes (the null guards, money above 2 billion, the extra Swedish division, the screen texts) were not exercised by a career; the exe with all of them passed the normal game (§3.3) and the careers above.

## 4. The questions to Lucas and what was done (18/12/2026)

Lucas answered: follow the suggestions, except 5 (postponed to the work on save and simulation speed and the simulation's logic, with the 2D pitch in mind) and 11 (fix it: it is a real problem).

| # | Item | Decision | Status |
|---|---|---|---|
| 1 | Attribute drift in the regens (0x5d4d52, 0x7abb1f) | fix for new regens | **fixed**: the regen draws Positioning, Anticipation and Decisions anew (1 to 20; a defender's Positioning the better of two draws). The repair of a career already played is left for a separate tool |
| 2 | Goalkeepers' Handling and Reflexes (0x538e7d) | leave | no change |
| 3 | Fitness at the season's end (0x62c976, 0x669bd0) | fix the club with a match | **fixed**: with a match in the next 3 weeks the club stays in season for fitness; the part of the nations not selected stays |
| 4 | The AI's sweeper (0x6e0230) | leave | no change |
| 5 | Background matches and machine speed (0x6b5ce0) | postponed (Lucas) | postponed |
| 6 | National teams without a manager (0x544859, 0x69bafb) | fix | **fixed**: the senior national team can always have a manager and opens its vacancy |
| 7 | Olympic squad (0x76ce1c) | the senior team first | **fixed**: with the senior squad called up, the Olympic one takes none of its players |
| 8 | Holiday options in the prediction (0x84b025) | turn on | **fixed** in the planned bids; loans keep the original |
| 9 | Champions League draw (0x585650) | change only the case that hangs | **fixed**: only when the half is full, the club goes to the other half |
| 10 | Qualifying verdicts (0x911bcb, 0x92028b) | Africa as Oceania; investigate Asia | **Africa fixed**. Asia investigated: the verdict comes from 0x920260 (the same as Oceania's) and counts only code 1; in the Asian final groups the top two get code 4 (`wc_asia_progress`), so a qualified team can be judged a failure. What code 0x13 holds must be confirmed before touching it |
| 11 | 32-bit Cash on the screens (0x43f460) | fix (Lucas) | **fixed**: the value that does not fit is kept beside the Cash (`cash_set_wide`); unit test `wide_cash_tests` |
| 12 | Ground works of the promoted club (0x599e9d) | convert without raising the capacity | **fixed** |
| 13 | Retirement age without a job (0x7a79c0) | the common limit | **fixed**: 61 + draw(5) with a club, else 55 + draw(10) |
| 14 | Australian league (0x411ce0) | reset the competition; the 24/10 split stays | **fixed**: the stage goes back to −1 every season |
| 15 | Third place after the final | schedule it before the final | **fixed another way** (19/12/2026): the long career with every league showed the real effect: with the semi-final postponed past 26/5, the third place was never created and the Asian cups stopped for good in 2005. The fix creates the late third place before the final (0x51a150, see `DEFEITOS_DO_ORIGINAL`), without touching the rounds' order or the dates |
| 16 | Qualifiers in edited databases (0x91df0e) | only if you use those databases | **deferred to the new version** (Lucas, 19/12/2026): he uses databases that start before 2000; the fix goes in with the NickPatcher's incorporation, which already handles the case (`fixworldcuppre2000`), so the same defect is not fixed two ways |
| 17 | Polish history (0x442e80), state league (0x444190) | fix the Polish one; investigate the Brazilian | **pending**: reading the routine, the Polish case (stage 1 only, with 14 games added) looks like deliberate handling of the Polish league's format, not a defect; the Brazilian one was not investigated |
| 18 | The year ratings' filter (0x414b40) | leave | no change |
| 19 | Comp_Stats in the save (0x4ab890, 0x4ac4e0) | yes, if the save keeps loading both ways | **fixed**: the load frees the old tables and the save writes only the live runs (capacity = count; the original reads it the same way). The tables' order stayed out of the save: it would change the format |
| 20 | `.his` files (0x5f2840, 0x5f1e50, 0x443cd0) | fix | **fixed**: closes the file on errors, keeps the first letter, bounds the names and checks the nations; 0x443cd0 already warns with a box |
| 21 | Network, memory, destructor, `-media` | only those that crash | **fixed** 0x7fc7e0 and 0x4ae770; the others no change |
| 22 | Scout with an age (0x4cba5e) | leave | no change |
| 23 | CPU at 100% when idle | a short wait | **fixed**: a pass with no click yields 1 ms (not in the tests' simulation). on the settings screen, with no click, the exe's CPU fell from 4.1% of the machine (a whole core) to 0.1% (`normal_exe.py --teste config`, 47 samples of 5 s each). The screen-by-screen test with Lucas is still to do |
| 24 | Called-up player stuck (GoHome) | investigate | **pending**: not investigated in this round |
| 25 | Person without a name at load | investigate | **no visible defect**: in the 2001 database no person has a negative name id |
| 26 | LOAN lines of `player_setup.cfg` (0x7a50f0) | fix | **fixed**: the person with a player sheet comes first; the loan refuses a non-player or someone already at the destination |
| 27 | A banned player lent to a club of another country in the same league (0x7e833c) | fix (Lucas, 22/12/2026) | **fixed**: a country's body also covers the clubs that play in its divisions. With three edited databases (English clubs put in Scotland and in Ireland, Scottish ones in England) the career stopped at the box on 08/03/2002, 19/03/2002 and 19/04/2003; with the fix it reaches 15/07/2004 in all three. On the original database the career of England is the same, draw by draw |
| 28 | Referee Stats in a country with more than 100 officials (0x79d1f0) | fix (Lucas, 23/12/2026) | **fixed**: the screen has room for 100, the original copies all those of the country when the competition has none of its own, and the game closes. Now the first 100 are copied. It only shows in a country with more than 15 divisions (0x79bf60), with more competitions than the original's. Only the screen changes: no career uses this copy |
| 29 | A coach in none of the five places of his own club (0x527240) | fix (found in an edited database, 23/12/2026) | **fixed**: when a game is created the original shows the box "Database..cpp 1583" without saying who it is, and goes on. Now there is no box: `ddraw.log` names the person and the club, and the career goes on the same. The original database has no such case |
| 30 | A player lent to a club that closed by `player_setup.cfg` (0x7a3a10, 0x8d1130) | fix (found in an edited database, 23/12/2026) | **fixed**: the game drops a club without a country, and the player was left with the loan contract and no club; each bid for him opened the box "Database..cpp 17353". Now the loan is not made, he stays at his own club, and a career already saved like that no longer opens the box. The original database has no such case |
| 31 | A loan that ends when the player no longer has a contract with his owner (0x4d07e0) | fix (found in an edited database, 23/12/2026) | **fixed**: the original shows the box "contract_manager..cpp 5941" and leaves the loan as it is. Now he leaves the club he is lent to and is free |

## 5. The defects found while fixing (fixed, 18/12/2026)

- `Finance::get_transfer_budget` (0x598800): the wage of a person repeated in the future transfers comes off once; with a negative balance, the reputation ratio scales V instead of replacing it.
- `MANAGER_MANAGER::decide_ultimatum_response` (0x6aca50): funds already granted refuse a second grant.
- `os_get_cpu_speed_class` (0x7a1750): without `cpuspeed` in the library, the speed is unknown (the original crashed).
- `SweSecond::create_section_stage` (0x892670): a club beyond the count keeps its division.
- `match_pl.cpp`: the ten bytes +0x10e..+0x117 stop at 127 (before, only marking and positioning).
- `cash_format_money` (0x441c10): a one-digit amount comes out with its digit (the original wrote "0").

## 6. Match, rules and screens (23/12/2026)

Seventeen defects of the original, fixed in v2.0.5. The defect and the effect of each are in the section "Match, rules and screens" of [DEFEITOS_DO_ORIGINAL.en.md](DEFEITOS_DO_ORIGINAL.en.md).

| Group | Items | Does it change a career in which nothing goes wrong? |
|---|---|---|
| The match | nobody to take a set piece (0x6ceb90); the squares of the pitch: the 12th on one square (0x6f484d, 0x6f3a60, 0x6cdd00), who is not on the square he says (0x6f472d, 0x6cdd50), the empty place (0x6cd35c and five more) and the square off the pitch (0x6f46b0); the person who is twice in the squad at the computer's substitution (0x6e1090); the order of action (0x6bd840) | no: they only act where the original closes or writes out of place |
| Rare crashes | the club that is not in the statistics (0x850880 and the other `set_club_progress`); the club without a country in the reserves (0x7e6c07); the ban of who has no club (0x669bd0) | no |
| Rule | the second team in the relegation play-off (0x68527e) | **yes**: it changes who goes down. Of the game's leagues only Sweden's Second Division has second teams that may not go up and the relegation play-off |
| Screens and texts | the news "No league fate yet" (0x48c6d0); 127 clubs in the Team Stats (0x495976); the menu higher than the screen in columns (0x40344c) | no |
| Edited databases | rows 29, 30 and 31 of section 4 | no |
| No effect in the plain game | Select Team with one league (0x822696, in an exe with NickPatcher's "Manage any team"); the hall of fame in a country without a table (0x5ef330); the mark past the 32nd league (0x5ed461, 0x81ea7e) | no |

**The proofs:**

- **Unit tests** with synthetic memory: the squares of the pitch (`grid_tests`), who takes a set piece and the order of action (`set_piece_tests`), the substitution (`substitution_tests`), the progress without the club (`progress_tests`), the menu in columns (`popup_tests`) and the mark (`menu_button_tests`).
- **The forced faults:** a test DLL, at the extension point `botao.dll` ([EXTENSAO.en.md](EXTENSAO.en.md)), puts the matches of a career of England, with the match engine on, in each state, to 01/09/2001. Before is v2.0.4:

| Forced fault | Before | Now |
|---|---|---|
| an empty place in the list of a square | the game closes | reaches the date |
| the count of a square above its players | the game closes | reaches the date |
| a player who says he is in another place | reaches the date | reaches the date |
| a player sent off the pitch | the game closes | reaches the date |
| a 12th on the pitch and the twelve on one square | the game closes | reaches the date |
| a substitute who is the same person as one who plays | the game closes | reaches the date |
| only the goalkeeper on the pitch | the game closes | reaches the date |
| nobody of a side on the pitch | the game closes | reaches the date: the quick simulation decides the rest |
| the season of who has no club | the game closes | reaches the date |
| the reserve match of a club without a country | the game closes | reaches the date |
| the season's end in each country | the box hall_of_fame.cpp 315 | reaches the date, with the 213 countries asked |
| the news of who goes through or is out | "ERROR: No league fate yet for ..." | the game's own line ("... qualified ...", "... failed to qualify ..."), and nothing when there is nothing to say |

- **The career does not change** when nothing goes wrong. England to 01/07/2002 is v2.0.4's: 465,303,994 draws, `768dbc45e24a1ace`, 19,519 matches and the same bank. With the match engine on, to 20/06/2002, too: 2,333,078,796 draws, `a91557abb3425161`, and none of the repairs acted. The eight leagues (ENG SCO IRL ITA ESP FRA GER POR) to 01/07/2002, too: 1,499,741,256 draws, `3ef798df043d6f7c`. In Sweden to 01/01/2004 the play-off rule never had to act.
- **The standalone exe** equals the DLL in England and in the eight leagues. The normal game, at 800 × 600 and at 1920 × 1080: the settings, a new game and the load of a save, without a crash.
- **Against the original's machine code:** `conferir_assinaturas.py` (2,477 functions) and `convencoes.py` (6,589 routines), without an error.
- **In the game:** the Team Stats of the FA Cup with 127 clubs, down to the last one of the list. The menu in columns is proven only in the unit test: in a new game of six seasons, with the original database, no menu needed it.

## 7. What was found reading the port (26/12/2026)

Fixed in v2.0.6. Our own errors are in [ERROS_DO_PORTE.en.md](ERROS_DO_PORTE.en.md), and the original's in the section "Found while reading the port and in the long careers" of [DEFEITOS_DO_ORIGINAL.en.md](DEFEITOS_DO_ORIGINAL.en.md).

| Group | Items | Does it change a career in which nothing goes wrong? |
|---|---|---|
| Errors of the port | scouts, sound, job applications, old commentary lines, the lost international, the team of the season and smaller ones | only that of who uses them: no career without a manager changed |
| Rule | the exchange of players with a Spanish or Portuguese club (0x859a27, 0x7d42ec) | **yes**, when there is such an exchange |
| Crashes and boxes | the scouts' list, the long nickname, the missing contract, the save with an empty list of entrants, the physical record of a new game and the others of the table | no |
| Edited databases | Select Team in pages, the Conference of 24, `euro.cfg`, "Netherlands" and "Timor-Leste", another database's names, the competition of one club | no |
| Texts | the press, the national teams, the languages, the euro sign | no |

**The proofs:**

- **Unit tests:** the library's, all right, with the new ones of the long wage, the graph, the euro, the menu under its button, the side bar and the null text.
- **The career does not change** when nothing goes wrong: England to 01/07/2002 comes out the same in the exe of v2.0.5 and in that of v2.0.6, in the same folder (462,226,544 draws, `d1be5b85f776d0b4`, 19,369 matches and the same bank), and the eight leagues (ENG SCO IRL ITA ESP FRA GER POR) give the numbers of v2.0.5: 1,499,741,256 draws, `3ef798df043d6f7c`.
- **The standalone exe** equals the DLL in both. The normal game, at 800 × 600 and at 1920 × 1080: the settings, a new game and the load of a save, without a crash.
- **Against the original's machine code:** `convencoes.py` (6,589 routines), without an error.
- **In the game:** the scout who brings names, the sound loaded and the euro sign, seen on the screen; Select Team in pages, with pages of 40 clubs for the test; two games of 20 minutes with clicks at random (6,856) without a crash; and the new game at 1920 × 1080 went by itself to June 2010.
- **Only read in the code, not seen in the game:** the exchange with clubs of Spain and Portugal, the request to delay a transfer, the network screen, the Contract tab of a loan with no contract, the fans' reaction, the report on a fine, the relegation records, the Leinster cup and the Swedish codes.
