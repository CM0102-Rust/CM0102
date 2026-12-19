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
| The screen of a manager on holiday goes on 250 ms after the stamp, not 2 s; a click renews the stamp and holds the screen | `menubar.rs` `HOLIDAY_SCREEN_MS` |
| The screen loop's 1 ms wait (question 23) does not apply on a match day | `scrman.rs` |
| Club −1 gives a zeroed record (`club_at`): the exe crashed on the completed-transfer news of a player with no club, a porting defect that only showed up because the game now gets further | `mem.rs` |

**Normal game, 600 s of holiday** (`normal_exe.py --teste novo --segundos 600`): before, to 2002-090; without the fixtures screen, to 2004-330; with the 250 ms holiday screen, to **2008-030**. That is about 4 game days per second, 9 times the start. The human's turn fell from 352 s to 87 s. Not tested: a click during the holiday (the test does not click). Lucas still has to check it by hand.

**Testable:** the matches' fingerprint now leaves out the fixture's address kept in the engine (+0x4792 and its copies at +0x9069 and +0x9139, a stack address). Two different executables, one with 256 more bytes on the stack, give the same fingerprint (`d22b62dd652caf35`), the same draws, game and bank. Comparing builds works again, and the DLL × exe comparison stays equal.

## 4. Next steps

1. **The day's matches in parallel.** Each match already builds its own engine and the results are applied afterwards, in a separate loop. Still needed:
   - a draw generator per match, seeded by the day and the fixture, so the career does not depend on the threads (it also settles question 5: the background matches depend on the machine's speed);
   - an allocator per match (the game's heap is single-threaded and reproducible by its addresses);
   - detours that do not use the private stack outside the game's thread;
   - what the engine writes outside itself, collected and applied in a fixed order.

   The career becomes another one, but the same from run to run.
2. **The simulated matches** (~7 thousand matches in 4 months): the same requirements, per group.
3. **The line-up** (`match_man_init`, `lineup_slot_score`): the same player is rated for the same positions many times; keep the ratings.
4. **The AI bids**: one club per thread in the evaluation, the bids applied in order.
5. **The real-time pace outside the holiday**: what is left of the `pick` and the screens when the manager plays.
6. **64 bits**: needs the fixed addresses and the data's 32-bit pointers replaced by symbols and indices (option B of `EXE_INDEPENDENTE.en.md`) and on doing the x87's 80-bit arithmetic without it (§5); in parts, after the parallelism.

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
