# Game performance (branch `desempenho`)

Lucas's request (18/12/2026): multithreading with a measured time gain (game creation, processing), 64 bits if possible, and optimising the processing logic, using parallelism (today the matches are simulated one at a time). The work lives on the `desempenho` branch of CM0102-Fixes.

## 1. The measuring tools

- **The time table** (`rust/src/perf.rs`): `timed!("name", expr)` adds up each phase's time and calls. The day loop, the world slice, the AI bids, the match day (per match: line-up, engine, statistics, result), the simulated matches and `create_game`'s steps are marked. `ddraw.log` gets the table (`perf ...`) every 30 game days and at the end of a test career. It works in the normal game and in the tests' simulation.
- **The sampling profile** (`CM_PERFIL=1`): a thread interrupts the game's thread every millisecond and notes the instruction it is at. `engenharia-reversa/perfil.py LOG --mapa MAP` turns the addresses into functions with the linker's map.
- **`CM_THREADS=N`**: the thread count of the parallel regions (`rust/src/parallel.rs`). With 1 the same work runs in order on the game's thread, which checks that the result does not depend on the threads. `simular.py` passes `CM_PERFIL` and `CM_THREADS` only when asked (the CRT copies the environment to the heap, and one more variable changes the career).

## 2. Where the time goes

**Test career** (exe, ENG to 2002-01-01, 4 months of play, simulation mode), before any change: 64 s.

| Phase | Time |
|---|---|
| the AI position lists (`sort_position_lists`, every day) | 16.6 s |
| the simulated matches of the leagues not chosen (~7 thousand matches through the engine) | 11.9 s |
| the day's matches: line-up (`init_match`) 6.0 s, engine 2.4 s, statistics 0.8 s | 11.3 s |
| the AI bids (each club's list update 6.3 s) | 8.4 s |
| every person's day | 5.7 s |
| game creation | 4.3 s |

**Normal game** (exe, no simulation, holiday career, 600 s through `normal_exe.py --teste novo`): most of the time is waiting, not computing.

| Phase | Time |
|---|---|
| `match day pick` (waits on the background matches' clock) | 198 s |
| the human's turn (screens) | 76 s |
| the world's day | 62 s |
| the AI lists | 29 s |
| simulated matches | 18 s |
| the day's matches | 17 s |

**Sampling profile** (ENG to 2002-01-01, after the §3 optimisations):
- the tests' cost: about 31% of the time. That is 20% in the private-stack detours, which exist only in simulation mode, and 11% in recording every draw (`record_draw`, `check_thread`);
- the game's cost:
  - the line-up, each player rated for each position: about 12% (`lineup_slot_score` 7.8%, `perceived_ability` 4.3%);
  - team strength (`team_strength`): 5.2%;
  - choosing a manager (`score_staff_for_job`): 4.5%;
  - match performance (`match_performance`): 2.6%;
  - the AI shortlists (`fill_shortlist_slot`): 2.5%.

## 3. What has been done (same career, checked)

| Change | Gain | Proof |
|---|---|---|
| `covered!` with a counter of its own per code site. Before: a mutex and a linear search through thousands of names on every pass, qsort comparators included | ENG to 2002-01-01: **64 s → 40 s** in the exe, 67 s → 37 s in the DLL | the DLL × exe career was equal (247,662,790 draws, fingerprint `c189c29a6bec8aea`, bank `7ed3084cd4aefe5a`), the same draws and bank as before |
| `sort_position_lists`: the keys in one pass and the 32 lists sorted by the same VC6 `qsort`, with the Rust comparator called directly, in parallel | 16.6 s → 2.1 s | idem |

The matches' fingerprint changed (`1c2b60d8…` → `5637003a…`) with the same game, the same draws and the same bank: those are uninitialised bytes inside the match engine (stack leftovers), which change with the code. The DLL and the exe stay equal to each other.

### 3.1 The holiday flies (18/12/2026)

Lucas: "a holiday game has to answer the button, but it may fly, must fly, must simulate much faster, in reality and in the tests".

| Change | Where |
|---|---|
| With every human manager on holiday the day's fixtures screen is not opened; the background matches, which moved one engine step per redraw of that screen, run straight in `play_the_day`. A pending click opens the screen as usual | `match_day.rs` `pick_day_match`, `game.rs` `all_humans_on_holiday` |
| The screen of a manager on holiday goes on 100 ms after the stamp, not 2 s (250 ms in the first step); a click renews the stamp and holds the screen | `menubar.rs` `HOLIDAY_SCREEN_MS` |
| The screen loop's 1 ms wait (question 23) does not apply on a match day | `scrman.rs` |
| Club −1 gives a zeroed record (`club_at`): the exe crashed on the completed-transfer news of a player with no club, a porting defect that only showed up because the game now gets further | `mem.rs` |

**Normal game, 600 s of holiday** (`normal_exe.py --teste novo --segundos 600`): before, to 2002-090; without the fixtures screen, to 2004-330; with the 250 ms holiday screen, to **2008-030**. That is about 4 game days per second, 9 times the start. The human's turn fell from 352 s to 87 s. Not tested: a click during the holiday (the test does not click). Lucas still has to check it by hand.

**Testable:** the matches' fingerprint now leaves out the fixture's address kept in the engine (+0x4792 and its copies at +0x9069 and +0x9139, a stack address). Two different executables, one with 256 more bytes on the stack, give the same fingerprint (`d22b62dd652caf35`), the same draws, game and bank. Comparing builds works again, and the DLL × exe comparison stays equal.

### 3.2 The matches in parallel (18/12/2026)

The simulated matches of the leagues not chosen and the day's matches without a human manager play together, on several threads. There are three phases:

1. **In order, on the game's thread:** each match gets its fixture, its virtual players in a block of its own and its engine. It also gets a draw generator of its own (`rng::Stream`), seeded by three draws of the game's generator, and runs `init_match`.
2. **On the threads (`parallel::tasks`):** the engine plays the match to the end, drawing from the match's own generator.
3. **In order again:** the summary, the records, the shared lists and the release.

That is why the career is the same with 1 or N threads.

| What the engine shared | What it became |
|---|---|
| The game's draw generator | One per match, seeded in order; the draws enter the test's count in order |
| The virtual players' block (the original has 1325 rows after the people and one block for all the simulated matches) | 64 more blocks of 50 rows allocated after the 1325; match *k* uses block −4 − *k* |
| The game's heap (the single-threaded CRT does not lock it) | Inside a task the blocks come from a separate allocator (`task_alloc`); freeing a game block is held and done afterwards, in order |
| The injury list and the day's incident list | The entry goes into the list after all the matches, in their order |
| The buffers of the recorded calls (`request_buffers`) | One per thread |
| The engine of the action-order `qsort` (a global) | Each thread's own |
| The detours' private stack in the tests | Another thread goes straight through |
| The fixture lists (the cursor lives inside the list; a year switch reads and writes files) | `init_match`, which reads them when picking the lineups, stays in order; only the engine plays in parallel |

**Proof:**
- With `CM_THREADS=1` and `CM_THREADS=8`, the ENG career to 2002-01-01 came out identical: draws, people, matches and bank.
- The DLL, which plays on 1 thread because the original CRT's heap cannot take two, and the exe on 24 threads also gave the same career. Only the engines' fingerprint differs, because it keeps the task blocks' addresses.
- Before that proof, three crashes and a hang showed what was shared: the injury list, the recorded calls' buffer and the fixture lists' cursor.

**Gain, normal game with 600 s of holiday:** to 2009-150, against 2008-030 with the fast holiday (about 20% more days). The simulated matches went from 116 s to 69 s. With the 100 ms holiday screen it reaches **2010-090**: the human's turn fell from 105 s to 47 s. From the branch's start (2002-090) to here, 8 game years in 10 minutes instead of 9 months.

**The career changed on purpose:** each match draws from its own generator. By the tests' criterion (31/10/2026), what counts is the Rust career ×2 being equal. The routine-by-routine comparison with the original (`CM_COMPARAR`) keeps the one generator, because the parallelism only switches on in the Rust mode.

### 3.3 All the leagues loaded (19/12/2026, Lucas's request)

The test career with every nation of `nation.dat` as a chosen league (`--ligas MUNDO`, MINIMUM database, holiday, seed 12345), from 2001-07 to 2003-07-01, was run twice, each alone on the machine:
- **Reference:** main, before this branch.
- **New:** the `desempenho` branch with the matches in parallel, on 24 threads.

Both versions have the same competition record (`competition_log.rs`). The logs stay outside git, in `clz_testes\fixes_notas\mundo_*.log`, and the comparison in `mundo_comparacao.md` (`competicoes_log.py`).

| | Reference | New | |
|---|---|---|---|
| Process start to the first match closed (the game's creation) | 45.8 s | 43.3 s | step 0xd (object 0x7bfd50) takes 29.6 s |
| 2001, July to December | 2,047 s | 831 s | 2.5× |
| 2002, the whole year (one season) | 4,088 s (68 min) | 1,422 s (24 min) | 2.9× |
| 2003, January to June | 2,413 s | 759 s | 3.2× |
| **Everything, to 2003-07-01** | **8,593 s (2 h 23 min)** | **3,055 s (51 min)** | **2.8×** |
| Competition matches | 87,445 | 87,389 | |
| Crashes (`EXCEPTION`) | 0 | 0 | |

With more leagues there are more matches a day and the parallelism yields more. With ENG alone the gain is around 10%.

**The competitions:**
- All 166 competitions appear in both careers, and 136 have exactly the same total of matches over the period.
- The other 30 vary with the results: cups with replays and deciders (England, Scotland, Portugal, Copa do Brasil), friendlies and reserves, friendly tournaments created on the fly (ids 452 to 458), leagues that end in the calendar year (Sweden, Norway, Finland) and postponed matches still pending at the stop date, plus promotions and relegations between groups (Croatia A and B, French CFA).
- No competition was left without matches. The number of clubs per competition and year only varies where qualification, promotion or relegation change who plays (Asian and national cups, leagues whose calendar year spans two seasons).
- The goals per match are the same (2.26 in 2003).
- The original's fixes show up the same in both (`fix ...` in the log).

### 3.4 The AI bids and the line-up (19/12/2026)

Lucas asked for the next two steps at once: the AI bids with the clubs' shortlists, and the line-up.

**Where the time was.** In the career with every league, the AI bids were 57% of the time (1,748 s of 3,055). The sampling profile showed why: for each slot of a club's list (`fill_shortlist_slot`), the AI walks the whole list of the world's players for that position, or the whole staff for a staff slot. In 10 days of play that was 389 million candidates visited (201 million players and 188 million staff); only 1.25 million got as far as a score.

**The candidates turned away at once** (`shortlist_manager.rs`: `fill_slot_verdict`, `fill_shortlist_slot_body`). Before the walk in order, the threads go through a slot's candidates with the original's tests, in the same order, reading only. Each candidate gets a verdict:

| Verdict | What the walk in order does |
|---|---|
| away (turned away before any draw or write) | skips him |
| known (the club knows him with no draw) | goes straight to the score, the price and the interest |
| draw (a foreigner: his reputation as the manager sees it against random(2000) + base) | draws in the same order, with the reputation already worked out |
| in order (a test that writes or may draw: the work permit's grant, a loan, a future transfer flagged) | runs the whole candidate as before |

A staff member's score (`score_staff_for_job`, which only reads) comes from the threads too. The walk in order changes nothing the tests read, with one exception: a manager without a non-player sheet gets a drawn one in `value_player_for_club`. Such a club, a club with a human manager and the DLL (which runs on one thread) take the old path, whole.

**The threads stay alive** (`parallel.rs`): the parallel regions now use a fixed set of threads that spin 100 µs before sleeping. The calling thread works too and waits only for the threads that joined the work. Starting or waking 24 threads cost 0.165 ms, more than many searches take, and there are thousands of searches a day. The parallel search went from 0.205 to 0.107 ms per slot.

**The line-up** (`match_man.rs`, `pick`): placing the players in the positions asks for the same player's rating in the same position many times (in the conflicts and in up to 100 rounds of swaps). The rating draws nothing and reads nothing `pick` writes, so it is kept for the call, with a simple hash: the standard library's SipHash cost more than it saved (12% of the profile).

**Proof:**
- ENG to 2002-01-01: the DLL (without the fast path) and the exe (with it) gave the career from before, with the same draws (249,824,858), fingerprint (`b34a766f6f890eed`), bank (`7f1e3b9ecf4300db`) and even the same match prints. With `CM_THREADS=1` (fast path off) and `CM_THREADS=8` it was identical, and the same as yesterday (248,472,379, `f923559580ee2e66`, `dffbb645…`, `dabfcc1c…`).
- Every league to 2002-11-04: `par9` (the branch before today) and the new build gave the same career (4,906,712,586 draws, `85dac5f255027988`, bank `301be50eb31acb00`), in 2,087 s and 1,184 s. A variant that recomputes every kept rating and logs when the kept one differs logged none.
- Yesterday's career (§3.3) leaves this one from 2002-306 on. It ran before the holiday screen went from 250 to 100 ms, and that change alters one day's play. `par9` shows that today's changes change nothing.

**Gain, every league to 2003-07-01** (log in `clz_testes\fixes_notas\mundo_fast6.log`, comparison in `mundo_fast6_comparacao.md`):

| | main | yesterday (§3.3) | today |
|---|---|---|---|
| 2001, July to December | 2,047 s | 831 s | 359 s |
| 2002, the whole year | 4,088 s | 1,422 s | 832 s |
| 2003, January to June | 2,413 s | 759 s | 491 s |
| **All of it** | **8,593 s (2 h 23 min)** | **3,055 s (51 min)** | **1,727 s (29 min)** |
| AI bids | | 1,748 s | 684 s |
| line-up (`init_match` of the day's and the simulated matches) | | 240 s | 107 s |

The 2001 competitions match yesterday's, with the same 150 competitions and 27,924 matches; the differences start in November 2002, from the divergence above. No crash.

ENG to 2002-01-01: the exe went from 31 s to 23 s and the DLL from 39 s to 32 s.

**Normal game, 600 s on holiday:** to **2012-000**, against 2010-090 yesterday, no crash. The AI bids took 120 s of the 600, and `init_match` 76 s.

### 3.5 Proofs for the release, two races and the world's creation (19/12/2026, afternoon)

Lucas: the new exe must open the 3.9.68's saves and the career must go on; the behaviour may change by our choice, the save's opening may not.

**The saves:**
- The holiday save written by the original game loaded in the reference (the original exe with our DLL) and in the new exe, and both careers went to 2001-10-01 the same (1,672,902,002 draws, the same fingerprint and bank; `prova_save_exe.py --sav`).
- Twelve real saves opened in the normal game (`normal_exe.py --teste carga`, 120 s each), Lucas's `Inter.sav`, the 2.5 GB one and Pau's two saves with missing files included. `besiktas_cinco_defeitos.sav`, broken on purpose in the save corrector's corpus, crashes after 6 s; the 3.9.68 crashes the same way, and opens `Inter.sav`.
- The save written by the new exe is equal, item by item, to the reference's (`prova_save_exe.py`).
- The routine-by-routine comparison with the original (ENG to 2001-09-01) diverged only in the three fixes of yesterday that change the result on purpose (0x544859, 0x539750, 0x60ba80).

**Two races between threads** (the result changed from one run to the next; the save item by item caught them, the career's fingerprint did not):
- The pending injuries of a match played at once were kept per thread under the task's number, which starts again in every batch. With today's thread pool, a thread found another batch's injuries. The key now carries the batch too (`parallel::task_key`).
- The referee's grade was recorded from inside the match, in the order the threads finished (two matches of a batch may share the referee). It is now recorded after the batch, in task order, like the injuries and the incidents.
- Proof: two ENG careers to 2001-12-30 wrote byte-identical 87 MB saves, and two with every league to 2001-09-29, byte-identical 199 MB saves.

**The world's creation:** everybody's language table was sorted whole (`qsort`) at every new language. Now, with the table strictly sorted and no language 0xff, the record goes to its place, which is the order `qsort` would give. With records the comparison finds equal (the original makes some: the same person and language twice), `qsort` runs as before, because only it gives the order of those pairs. Creation step 0xd with every league went from 30 s to 6 s, with the same career.

**Load and save:** they are timed now (`load: ...`, `save: ...`, and the table goes to `ddraw.log` right after each). `Inter.sav` loads in 0.5 s, the 2.5 GB one in 0.36 s, and an 87 MB save writes in 0.1 s: not a bottleneck.

**The long career** (every league, 2001-07 to 2008-07, seven seasons, 7,592 s): no crash, 159 to 170 competitions and about 41 thousand matches a year. The ones missing in a year are the biennial or four-yearly ones (World Cup, Euro, qualifiers, Copa América, pre-season friendlies), with one exception: both Asian club cups stopped in 2005 for good. The cause is a defect of the original (`DEFEITOS_DO_ORIGINAL`, 0x51a150). The Asian finals put the semi-final on 24/5 and the third place and the final on 26/5. When the semi-final is postponed past that date, the cup creates the final's late match at once, but not the third place's: the cup never finishes and no new edition is drawn. The fix creates the late third place like the final; with Japan alone, the Cup Winners' Cup goes on with 60 matches a year from 2005 to 2007. The long career run again with the fix (7,330 s) had no crash, and both Asian cups played every year up to 2008; apart from the biennial or four-yearly tournaments, no competition had a gap.

**Time, every league to 2003-07-01** (with the career already changed by the third-place fix and other sessions on the machine): 1,823 s, in the same range as the morning's 1,727 s (main: 8,593 s). The world's creation took 44 s. Normal game, 600 s on holiday: to 2011-330, no crash.

**The folder to play and the background pictures** (19/12/2026, reported by Lucas): on the first opening, at 800x600, the Setup Game menu showed drawn over what was left of Game Settings. It was not a defect of the game: the folder had been made from the 1920x1080 working installation, with the background pictures converted to 1920x1080 in `Pictures` (4,147,248 bytes each; the original 800x600 ones have 960,048). `Display::draw_screen` does not paint a picture larger than the screen, and what was on the screen before stays under it. With the 800x600 pictures in `Pictures`, the screen comes out right (`normal_exe.py --teste config`). A folder to play at 800x600 takes the original pictures.

## 4. Next steps

1. **`init_match` in parallel**: the fixture lists keep their cursor inside them (171 places in the code read or write that cursor directly). With a cursor per thread, the lineup choice would go to the threads too.
2. **The rest of the AI bids** (684 s of 1,727 with every league): the parallel search still goes through every candidate of each slot (0.58 ms per slot with every league). The tests that do not depend on the club (job, sheet, retirement) could be remembered between the slots of the same day, if what changes them were tracked.
3. **The contracts' day and every person's day** (272 s and 228 s with every league): still in order.
4. **The real-time pace outside the holiday**: what is left of the `pick` and the screens when the manager plays.
5. **64 bits**: needs the fixed addresses and the data's 32-bit pointers replaced by symbols and indices (option B of `EXE_INDEPENDENTE.en.md`) and on doing the x87's 80-bit arithmetic without it (§5); in parts, after the parallelism. Lucas asked not to start it yet (18/12/2026).

## 5. Milestones measured before (15/11/2026, with the working DLL)

Measured with the working DLL (detours into the original exe), to compare against a future standalone executable.
Always on the same bench with no other tests running; every number was repeated and came out the same.

### Creating a new game (from process start to the career's first day)

`simular.py --ate 2001-07-25 --motor sim --modo {rust|original} --ligas {ENG|MUNDO}`, bench 5, 15/11/2026,
with 2,478 routines in Rust (batch 299 published).

| Leagues | Original | Routines in Rust (DLL) | Difference |
|---|---|---|---|
| ENG | 9 s | 10 s | +11% |
| MUNDO (209 nations) | 238 s | 253 s | +6% |

**Reading:** the Rust copies are currently *slower* than the original, and the cause is the shape of the work, not
the copies: every ported routine is reached through a detour (one extra jump and the DLL's private stack), and
creating the world calls the competition constructors thousands of times. In a single executable, with no DLL and
no trampoline, that layer goes away.

**Where the world-creation time goes** (hypotheses to measure, not measured yet): reading the database in many small
calls (the same pattern we found in the save container), heavy allocation (one competition at a time, on the
period's library allocator) and the fixed-size loops the rewrite keeps finding.

**On 64-bit:** nothing in this measurement depends on pointer size. The 64-bit obstacle is a different one: the
original computes on the x87 with 80-bit intermediates, which SSE does not have; a 64-bit executable would change
results (reputation, morale, value) unless the precision is emulated, which costs the very performance one wanted.
