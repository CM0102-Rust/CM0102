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

## 4. Questions for Lucas

Items that change a game rule in a debatable way, or whose fix is not clear from the list. None was touched.

1. **Attribute drift in long careers** (0x5d4d52 defenders' Positioning; 0x7abb1f regens' Anticipation and Decisions and the goalkeepers' step). The community proposes a new attribute for each regen and a repair of a career already played. Fix it, and how?
2. **Goalkeepers' Handling and Reflexes** (0x538e7d, 0x539406): the normalisation takes half of the sum of both. Defect or rule?
3. **Fitness at the season's end** (0x62c976, 0x669bd0): a club with a European final or a play-off after the league ends loses fitness; nations not selected use fixed dates. Fix it (the club stays "in season" until its last match)?
4. **The AI's sweeper** (0x6e0230): may be a rule. Touch it?
5. **Background matches depend on the machine's speed** (0x6b5ce0): their fix is a second generator per match day. Do it?
6. **National teams without a manager** (0x544859, 0x69bafb): the vacancy opens only for a nation with more than 150 (100) players at creation. Always open it for the senior national team?
7. **Olympic squad taking players of the senior one** (0x76ce1c): their fix skips the senior squad player "with an open window". Which is the right rule: never take, or only when the senior team has a match scheduled?
8. **Holiday options in the response prediction** (0x84b025): the options' test is dead code. Turn it on?
9. **Champions League draw** (0x585650): the 5th club of the same nation gets no group. Their fix changes the choice only when no draw completes. Do it that way?
10. **Qualifying verdicts** (0x911bcb Africa, 0x92028b Asia): the meaning of codes 0x12/0x13 is unclear (the list says "predicted", the Rust says "before/now"), and Asia uses codes 4, 5 and 7 for qualified. Confirm the rule is Oceania's (−1 only when it becomes 1) plus the Asian codes?
11. **32-bit Cash on the screens** (0x43f460): widen the Cash to 64 bits in the 9 stores and the news? It is a big interface change.
12. **Ground works of the promoted club** (0x599e9d): the seats count twice. What should the sum be (convert the standing places without raising the capacity)?
13. **Retirement age of a non-player** (0x7a79c0): it uses the low byte of a pointer. Which limit?
14. **Australian league** (0x411ce0): reset the competition at the season's end and split 24/10 instead of 36/5 (the community's numbers). Apply?
15. **Third place after the final** (0x797474, 0x40aede, 0x40cfce): drop the third-place play-off or schedule it before the final?
16. **Qualifiers with early-start databases** (0x91df0e): only with edited databases. Fix the order of the draws?
17. **Polish history and leagues with short stages** (0x442e80), **Brazilian state league in the history** (0x444190): they change what goes into the history. Touch them?
18. **The year ratings' per-nation filter** (0x414b40): Holland, France, Sweden, Denmark and Belgium with different rules. Unify (person or competition)?
19. **Comp_Stats in the save** (0x4ab890, 0x4ac4e0): saving the tables' order and the right count of the runs changes the save format. May I?
20. **`.his` history files** (0x5f2840, 0x5f1e50, 0x443cd0): check the nations, close the file on errors and warn when the history disappears. Do it?
21. **Network game** (0x7ff500, 0x77ac00, 0x568560, 0x7fc7e0, 0x7ff630), **out of memory** (0x4ae770), **Comp_Stats destructor** (0x49f450) and **`-media`** (0x7da190): no effect in the normal game. Fix them anyway?
22. **Scout with an age** (0x4cba5e): the comparison with 28 decides nothing. Was there meant to be an age limit?
23. **CPU at 100% when idle** (NickPatcher inventory #5): a wait in the interface loop changes the screens' pace. Do it?
24. **Called-up player stuck in the national team** (GoHome): the cause is unknown. Investigate?
25. **Person without a name at load** (`load_database`): [inference] the three names go to the common names table. Investigate before touching?
26. **LOAN lines of `player_setup.cfg`** (0x7a50f0, 0x8bf400): only with databases that bring these lines. Fix (players only, and check the destination)?

## 5. Other defects found while fixing

Comments of the port itself that are not in the list (left for another round):
- `Finance::get_transfer_budget` (0x598800): after a person repeated in the future transfers, it reads the contract of the next row; with a negative balance, the reputation ratio replaces V instead of scaling it.
- `MANAGER_MANAGER::decide_ultimatum_response`: funds already granted do not stop a second grant.
- `os_get_cpu_speed_class` (0x7a1750): `GetProcAddress` unchecked.
- `SweSecond::create_section_stage`: a club beyond the count loses its division.
- `match_pl.cpp`: the other bytes +0x10e..+0x117 may also pass 127 (only marking and positioning were measured).
