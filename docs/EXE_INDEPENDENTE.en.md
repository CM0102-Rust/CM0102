# The standalone exe

Destination decided by Lucas (23/11/2026, restated on 15/12/2026): a `cm0102.exe` compiled from the Rust, which **neither loads nor reads the original exe at run time**. The DLL (`rust/`, loaded by the original exe) remains the routine-by-routine proof until the port ends; the standalone exe is proven by careers against the DLL's Rust career (§6).

Division of the work (15/12/2026): the main session finishes the remaining routines (the queue); this front does the part of the exe that does not depend on them. The numbers below are from commit 155750d46 and are redone with `python engenharia-reversa/inventario_exe.py --lista`.

## 1. What the exe needs besides the routines already ported

| Item | Size | Who |
|---|---|---|
| Routines hooked to Rust | 6,498 (6,481 in the `routines!` table, 17 in `date.rs`, `rng.rs`, `simulation.rs` and the engine's gates) | done |
| Routines still to port (the queue) | 81 | main session |
| Outside the detours (`levas/fila/fora_do_desvio.txt`) | 83 | this exe (§1.1) |
| The compiler's C library (Visual C++ 6 CRT) | 0x944c10–0x967000, ~137 KB, outside the function map | this exe (§1.2) |
| Game functions the Rust code calls that have no Rust yet | 12 | done or in the queue (§1.3) |
| Fallbacks to the original (`original_fn` outside the comparers) | 296 routines | done (§1.4) |
| Windows imports | 9 DLLs, 145 functions | done in the exe (§3) |
| PE resources | 3 cursors, 5 icons and the 2 groups of each (`.rsrc`, 4.6 KB) | done: the original's, at its address (§5) |
| `.rdata` | 127 KB (95 KB outside the zeros) | done: data as Rust (§4) |
| Initial values of `.data` | 1.39 MB (1.38 MB outside the zeros) | done: data as Rust (§4) |
| `.bss` (the rest of `.data`) | 3.2 MB | zeroed memory |

### 1.1 Outside the detours (83)

- **Static constructors and `atexit` destructors** (~55): the C++ constructor table (`__xc_a..__xc_z`, 0x987000..0x98709c) has 39 entries; 21 are already Rust (hooked), 18 are not: `coach_init_static_global`, 15 `contract_manager_static_date_*_init`, `fix_man_init_fixture_legs_list`, `screen_manager_static_init`, `crt_init_register_atexit_84c7d0`, `staff_contracts_init_static_date`. They are 16 to 48 bytes: the constructor of a global date or list and the `atexit` of its destructor.
- **Exception unwinding** (6): destructors the exception handling calls; the Rust exe has no C++ exceptions, but the destructor may be reached another way (check each one).
- **`WinMain`** (0x68d370), **the main loop** (0x5cc6b0, 0x5cccd0) and **the message pump** (0x68d520, `pump_messages`, called by the Rust code in 4 places).
- **`utils_get_time_ms`** (0x90c510, a jump thunk: hooking it changed the simulation clock in the DLL; in the exe it is just the function).
- Linker thunks (4) and fragments that are not routines (7): they do not exist in the exe.

### 1.2 The compiler's CRT

The original exe carries the Visual C++ 6 C library linked inside it. The community map treats it as a single block (0x944c10, 140 KB), and the scoreboard leaves it out; but the standalone exe needs it:

- **The entry point** (`WinMainCRTStartup`, 0x947a13), in order: `GetVersion` into the CRT's variables; `_heap_init` (0x948aeb); the thread data (0x94c5ec); `GetCommandLineA` and `GetEnvironmentStringsA`; `_setargv` and `_setenvp`; `_cinit` (0x945907: the floating-point pointer `[0xad6c14]`, the 5 C initializers at 0x9870a0 and the 39 C++ constructors); `GetStartupInfoA`; `_wincmdln`; `WinMain`; `exit`.
- **The 44 CRT entry points the Rust code calls** (names from `exe_fns.rs`): memory (`malloc`, `free`, `calloc`, `realloc`, `operator new`/`delete`, the vector iterators), files (`fopen`, `fread`, `fwrite`, `fseek`, `ftell`, `fclose`, `remove`, `rename`, and a dozen unnamed in the map, probably `fgets`/`fprintf`/`_mkdir`...), text (`sprintf`, `strtok`, `strstr`, `strncmp`, `stricmp`, `makepath`, `splitpath`, `bsearch`...), `atexit`, `exit`, `srand`. Another 4 of the CRT are already Rust in the DLL (`time`, `clock`, `rand` and the free disk space, in `simulation.rs`).
- **The heap must be the same.** The game breaks some sorting ties by pointer order (see `allocator.rs`), so the exe only gives the same career as the DLL if every `malloc` returns the same address. The CRT's active heap (`[0xde4404]`) is chosen at start-up by 0x9489a3: on Windows 2000 and later (NT version ≥ 5) it is **1, the system heap**, and `malloc` is a `HeapAlloc` of the CRT heap rounded to 16 bytes (the V5/V6 small-block heaps only apply to older systems; the Rust version stops with a message on them). The Rust `malloc` reproduces that (and the CRT start-up's own allocations: the 0x80-byte `atexit` table, the stdio array, the copies of the environment and the command line), over the same `HeapAlloc`/`VirtualAlloc` the DLL already swaps for the reproducible allocator. The starting point is `rust/src/allocator.rs` (the simulation's allocator, wired by `cm0102-base/src/ganchos.rs`): the Rust SBH sits on it, with no other reproduction mechanism.
- **`sprintf` and friends** must write the same text as the VC6 CRT (floating point with `%f`/`%g`, a null `%s`...): the text goes to news, screens and the save.

### 1.3 Game functions the Rust code calls that have no Rust yet

Done by this front and hooked only in the exe (`standalone.rs`, `install_exe_only`), since in the DLL they stay with the original (pass-through gates of the comparisons' tape):
- `game_run` and `game_main_day_loop`, from the queue's item fz_d_1. The loop calls each routine through its address, as the original does: the detour runs the routine on the simulation's private stack, and the match engine keeps the address of one of its locals.
- `LLIST::add_tail` and the node's constructor;
- `Match_Events::add_event`;
- `STAFF_CONTRACT::apply_event_flags`;
- `player_stats_get_apps_for_club`;
- `Friendly::add_result`.

The ones that were missing were in the main session's queue. `load_database_from_files` and `database_free_all_tables` (r7_02_2), `shared_noop_ret4` (fz_a_7) and `Comp::get_match_importance` (fz_a_3) came with batch 385. `WorldClubChamp::WorldClubChamp` (rx10_11) and, only with the 8 leagues, three Italian ones (rx12_14, rx12_15) came with 386; the provisional commit that brought them earlier is gone. The list comes from the exploration mode (§6).

### 1.4 The fallbacks to the original (296 → 0)

These were the Rust routines that handed a rare branch to the original. Almost always it was the error path: a null argument leads to the game's error box and the return value. On 15/12/2026 the branches moved to Rust, read from the disassembly. Each one follows the original's order of tests, with the box (`show_error_at`, or `fatal_error_at` when the game exits) with the original's file and line, and the same return value. Where the original crashes (a null read, a division by zero), the copy crashes at the same point (`read_volatile`, `x86_idiv` in `cup.rs`).

The branches where the original reads stack bytes it never wrote or overruns its own frame were corrected by Lucas's decision and are noted in `DEFEITOS_DO_ORIGINAL`:
- the 9 date texts with a negative day of the year;
- `fill_team_stats_rows`;
- `auto_respond`;
- `build_board_player_performance_text`;
- `text_draw_wrapped` with more than 50 lines.

The two setup screens the 1080 exe rewrites read their columns from the exe (§5). `inventario_exe.py` counts 0 fallbacks outside the comparers.

## 2. The memory layout (decision)

The Rust code uses fixed addresses of the original exe in three forms: the globals (`G_*`, `KEY_*`, ~6,400 named constants, `read_u32(0x…)` reads), the functions (2,105 `FN_*`, called through `transmute`) and the pointers that live **inside the data**: the virtual method tables in `.rdata` point into `.text`, `.data` holds pointers to texts, tables and functions, and the game's records hold pointers to each other.

**A. The same addresses (recommended now).** The exe rebuilds the original's address space before the game starts: the range 0x400000..0xde7000 is its own, `.rdata` and `.data` are copied into it (generated as Rust, §4), fills `.text` with `int3` and writes, at the original address of each ported routine, the same `jmp` the DLL writes. Every `FN_*`, every virtual method and every function pointer stored in the data still land on the Rust copy; what is not ported stops with its address. The import table is filled as the Windows loader would. The Rust code does not change (3 small points in `rust/`: `detours.rs`, `iat_hooks.rs`, `lib.rs`, plus the `standalone.rs` module).
- Cost: done in this session (~250 lines in `exe/`, ~80 in `rust/`, ~90 in `montar_exe.py`). Constraint: the exe is 32-bit and **its own image** covers the range. Proven on the first run: in an ordinary process Windows has already put mapped files, thread stacks and heaps at 0x400000..0xe30000 before any code of ours (in the original game the exe is what holds the range); reserving it at start-up does not work. Solution: the exe links at 0x400000 with `/ALIGN:0x1000000` (the linker's first section goes to 0x1400000) and `montar_exe.py` adds, without moving anything, the section `.orig` (no bytes in the file; read, write, execute) from 0x401000 up to the first section; since Windows wants the sections contiguous, the alignment goes back to the page and each section is extended up to the next. The loader hands over the range zeroed and writable (copy-on-write).

**B. Replace the addresses with symbols.** Each global becomes a Rust `static`, each `FN_*` the function, and the data become structures with pointers resolved by the linker.
- Cost: the ~6,400 constants and 2,105 functions are mechanical, but the pointers inside the data are not: the original exe **has no relocation table** (`.reloc`), so each pointer in `.rdata` and `.data` has to be found by analysis, and one that slips through becomes silent corruption. Add the raw offsets still left in the code. It is the readability campaign carried to the end: months, and it unlocks nothing A does not.

**Recommendation: A now, B gradually after the 1:1 exe.** With A the exe runs as soon as the routines are done; B becomes the clean-up (and the road to 64 bits, `PROJETO.en.md` §6 item 10), done region by region, with the exe already proven as the reference.

## 3. The exe crate (`exe/`)

`exe/` is a binary that depends on `rust/` as a library (`rust/Cargo.toml` now builds `cdylib` and `rlib`; the DLL does not change). Start-up (`exe/src/main.rs`):

1. checks that the original image's range (the `.orig` section of its own image) is there and writable;
2. copies the generated data (`exe/src/data/`); the PE header at 0x400000 is the exe's own, so the original's import directory comes as a constant (`data::IMPORT_DIRECTORY`);
3. fills `.text` with `int3`; a vectored exception handler turns the `int3` into "the routine 0x… is not ported yet" (message box, or only the log with `CM_OCULTO`, and exit code 3);
4. fills the original's import table (`DDRAW!DirectDrawCreate` is the core's own video; the folder's `ddraw.dll` is never loaded);
5. calls `ddraw::standalone::install`: the same detours as the DLL's Rust mode, without checking the original bytes (there are none), and the originals' trampolines replaced by a stop with the address;
6. redoes the original CRT entry point in its order, calling each step through its original address.

Build: `python engenharia-reversa/dados_exe.py` (only after renaming in `rust/`; the generated data are in git), then `python engenharia-reversa/montar_exe.py` (`cargo build --release` in `exe/` plus the `.orig` section; output in `exe/target/i686-pc-windows-msvc/release/cm0102-rust.exe`; the linker's `cm0102.exe` alone does not run). The log is `ddraw.log` next to the exe, as with the DLL.

## 4. The data as Rust (`engenharia-reversa/dados_exe.py`)

Reads cm0102.exe 3.9.68 (checks the MD5) and writes `exe/src/data/{rdata,data,rsrc}.rs`: every run outside the zeros as `(address, b"bytes")`, cut at each address `rust/src` already names, with the name beside it (690 names in `.rdata`, 1,635 in `.data`). After writing, it rebuilds the image from the generated files and compares it byte by byte with the exe (`--conferir` does only that): the three parts come out equal.

The generated files add up to 2.8 MB of code, nearly all bytes without a name yet (`.data` has 1.38 MB outside the zeros). They go into git, by the 23/11 decision (the `.rdata`/`.data` data written as Rust); the items' names grow with `rust/src`, regenerating with the tool.

## 5. Where the exe stops today

**State on 15/12/2026 (night):** the CRT in Rust (`rust/src/vc6crt.rs`, `vc6print.rs`, `vc6stdio.rs`, `vc6spawn.rs`) does the original's whole start-up, in its order: Windows version, heap, `_ioinit`, environment, `argv`/`environ`, `_fpmath`, the 5 C initialisers. The 39 C++ constructors run; the 18 that were outside the detours are in `exe/src/fora.rs`.

The library covers:
- the heap, `atexit`/`exit`, strings, `bsearch`, `qsort`, `rand`;
- `_splitpath`/`_makepath`, `getenv`, `clock`, `_findfirst`/`_findnext`, `localtime`/`gmtime`;
- `_stat`/`_access`/`_getcwd`, the whole `sprintf`, `sscanf` for integers;
- the file stdio, `setjmp`/`longjmp` (with the SEH unwinding), `system`/`_spawnlp`.

Each part has a self-test against the original CRT in the DLL (`crt_selftest.txt`).

`WinMain` and the message pump are in Rust (`exe/src/main_loop.rs`), in the portable exe's variant: the game folder is the exe's and the CD is never asked for (Lucas, 15/12/2026). The resources (icons, cursors) are the original's, at its address: `montar_exe.py` points the header's resource directory to 0xde5000, and the start-up checks that the icon and the cursor are found.

**Windowed by default (18/12/2026, Lucas).** The standalone exe opens in a window in both modes, as if the command line always had `-windowed`: `win_main` adds ` -windowed` when the line has neither `-windowed` nor `-fullscreen`. `-fullscreen` asks for the original's full screen.

**Portable by default (18/12/2026, Lucas).** The standalone exe does by itself, without a patch, what `patch_portatil.py` does to the `*-portatil.exe` copies: the CD checks take the portable copy's path (the first drive counts as the CD and the file counts as found; decision of 15/12, in the core); `win_main` does `chdir` to the exe's own folder and never reads the key `HKLM\...\Championship Manager 01-02\Location` (nothing in the Rust uses the IAT entries `RegOpenKeyExA` 0x967000 and `RegQueryValueExA` 0x967004); the user folder saved in game.cfg is read and ignored (`config_read_game_cfg`, decision of 15/12), and the saves stay in the game folder. **Several instances:** the single-instance mutex ("Championship Manager 2001/02 Process") gets the hash of the exe's path (`iat_hooks::create_mutex_a`, the same as the DLL's). The same exe in the same folder stays blocked ("Already Running"); another folder or another exe opens alongside. The "already running" Lucas saw on 18/12 was real: the old `cm0102-rust-1080.exe`, the black-screen one, had been open since 11:43 in the same `CM0102_Rust` folder, in an 800×600 window.

Proof (`normal_exe.py`, load under cdb, 300 s):
- two instances at once, 800 in `exe_normal` and 1080 in `exe_normal_2`, each on its own desktop (`--mesa`), with different mutexes; Lucas's one was still open alongside: OK;
- registry (`--cdb`): 388 and 390 keys opened, none of the game's (the key exists on this machine and points to the CLZ folder);
- game.cfg (`--pasta-cfg`) with the user folder `exe_normal_outra` (which exists): the save folder the game holds in memory (Config +0xf) is the test's own. The mutation that takes the saved folder (as the original does) makes the test fail. The load alone did not discriminate: `-load` does not use that folder, only the save and load dialogs do.

**The two modes.** The exe chooses by its own name, like the original pair: with "1080" in the name (for example `cm0102-rust-1080.exe`) it runs at 1920×1080, otherwise at 800×600. **Provisional (Lucas, 16/12/2026):** 1080 will become an option on the settings screen (where is still to be decided); until then the name decides.
- The 1080 mode applies the bytes that `cm0102-1080.exe` has differently and the engine reads: `TEXT_READS_1080`, generated by `dados_exe.py`, and the `.data` swaps (`DATA_1080`).
- The scaled text width (0x602174) is in Rust.
- The nationality and team screens read their columns from the exe.
- `comparar_exe.py --1080` runs this mode against the DLL on `cm0102-1080.exe`.

**State on 16/12/2026:** the exe runs the whole career without the exploration and without reading `cm0102.exe`, in both modes (§6). The queue routines that were missing came with batches 385 and 386 (before that, in a provisional commit hooked only in the exe, now gone), and the CRT's x87 math (`_CIpow` and its chain, `_ftol`) was transcribed into `rust/src/vc6math.rs` by `asm_crt.py`.

To find who called a routine that is not ported, the stop logs the return address (`exe: called from`) and the Rust function's name from the linker map (`exe/target/i686-pc-windows-msvc/release/deps/cm0102.map`).

**CRT self-test in the DLL** (`crt_selftest.txt` in the game folder, bench 9): each Rust routine and the original side by side, on random cases, gave 0 differences:

- `sprintf`: 2,000,000 formats;
- `qsort`: 20,000 arrays;
- strings: 50,000 cases;
- `sscanf`: 300,000 cases;
- `localtime`/`gmtime`: 200,000 cases;
- files: 3,000 scripts;
- `_stat`/`_findfirst`: 19 cases.

**Proof in the DLL (`engenharia-reversa/prova_crt.py`, bench 9):** the same Rust career with the original CRT start-up and heap and with the Rust ones (`crt_rust.txt` in the game folder) comes out equal up to 2001-231: 48,264,322 draws, fingerprint `966350d6dbbecb35`, matches and bank equal; in the CRT globals right after the start-up only `_acmdln` differs (the pointer Windows returns, per process), now left out of the comparison.

First run (15/12/2026, `CM_OCULTO=1`, outside the game folder):

```
exe: original image mapped at 0x400000..0xde7000; 145 imports from 9 DLLs
standalone: 6490 routines hooked to Rust at their original addresses
exe: detours installed; original start-up
exe: STOP The game reached the routine at 0x948aeb, which is not ported to Rust yet.
```

Exit code 3. The 145 imports resolve; 6,490 detours installed (the other 8 exist only in the batch simulation or in comparing mode). The first unported routine on the path is the CRT's `_heap_init` (§1.2 and §7, item 1).

## 6. The exe's proofs (`comparar_exe.py`, `prova_save_exe.py`)

**The career.** With the same seed, the exe's career must give the same fingerprint, draws, matches and bank as the DLL's Rust career. `comparar_exe.py` runs both in the same game folder, one of its own (bench 9, never `jogo\` nor the main session's `jogo_testes`), with `simular.py`'s machinery:
- first the DLL on `cm0102-portatil.exe` (with `--1080`, on `cm0102-1080.exe`);
- then the exe, under a name of the same length (`cm0102-rust-800.exe`, `cmrust-1080.exe`). The command line goes to the heap at the start-up, and a longer name moves the heap and changes the career (the game breaks ties in sorts by address).

```
python engenharia-reversa/comparar_exe.py --jogo D:\Sistemas\CM0102\copias\bancada9\jogo_testes --ate 2002-01-01 [--1080] [--ligas "ENG ESP ITA FRA BRA JPN AUS USA"]
```

**The exploration mode** (`--explorar`, `CM_EXPLORAR`; diagnosis only, never in the delivered exe). The exe takes the `.text` of the DLL career's exe before the hooks and puts an `int3` at the start of every routine left with the original. The first time the game reaches one, the byte goes back, the routine is logged ("exe: explore") and the game goes on. So one career lists everything missing and can already be compared with the DLL's.

Results on 16/12/2026 (bench 9), **without `CM_EXPLORAR`**: the exe neither reads nor copies anything from `cm0102.exe`.

| Career | Result (exe = DLL) |
|---|---|
| ENG to 2002-01-01, 800×600 | equal: 245,349,756 draws, fingerprint `2e5838c65cb77a0a`, 10,254 matches, bank `71851cd7641c4ccc` |
| ENG to 2002-01-01, 1080 | equal: 244,590,253 draws, fingerprint `ebbd082ec2f56552`, 10,223 matches, bank `dcceafab26ad6640` |
| 8 leagues to 2002-06-01, 800×600 | equal: 1,598,596,014 draws, fingerprint `bf93a2e862f43bbf`, 63,187 matches, bank `c61ddf1dfb3802fd` |
| 8 leagues to 2002-06-01, 1080 | equal: 1,603,464,959 draws, fingerprint `f9b308c4be1b42dc`, 63,282 matches, bank `6ffda2609ea067ab` |
| 8 leagues to 2003-01-31, 800×600 (17/12) | equal: 2,526,262,325 draws, fingerprint `e8e739d4c4888e89`, 99,388 matches, bank `7ac6afc0fa5c5f7f` |
| 8 leagues to 2003-01-31, 1080 (17/12) | equal: 2,528,354,886 draws, fingerprint `54f442a48004bb82`, 99,460 matches, bank `6c5ab95b49aa9ce7` |

**The save.** `prova_save_exe.py` writes the quick start's `qstart\PROVA.qst` with the DLL (Rust) and with the exe and compares them item by item, with `prova_save.py`'s clock mask. Result, without `CM_EXPLORAR`: equal at 800×600 (16,823,046 bytes, 106 items) and at 1080 (16,826,963 bytes).

**Loading a save** (`prova_save_exe.py --sav SAVE --ate DATE`): a copy of the save is loaded (`-load`) by the DLL and by the exe, with the save proof's holiday manager (`CM_FERIAS`), and both careers run to the date; the logs stay in `ddraw_dll.log` and `ddraw_exe.log`. Results on 17/12/2026, without `CM_EXPLORAR`, all equal to the DLL:

| Save | 800×600 | 1080 |
|---|---|---|
| FeriasTesteSave (137 MB, July 2001), to 2001-08-28 | equal: 720,813,640 draws, fingerprint `74e424a32848e57f` | equal |
| Inter.sav (247 MB, January 2002), to 2002-01-31 | equal: 1,895,424,722 draws, fingerprint `f0003f8e07636db6` | equal: 1,906,853,811 draws, fingerprint `720dbdca85befee4` |

For the load the exe needed:
- the CRT's `_flush`, which the save container (`cm0102-base`) calls by address;
- the `exit` terminators (`__endstdio`, the exception filter's restore) and the rest of the stdio shutdown;
- `CM_FERIAS` installed after the engine's detours (in the exe it wraps the Rust routine).

And two real defects showed up, original code read as data:
- the `.text` tables read with a variable index (`is_undisputed_action_code`'s jump table, three case tables), which `dados_exe.py`'s literal scan did not see (`TABELAS_TEXT`). Without them the first match after the load called `exit(-1)`;
- in 1080, the squad tab's positions view's 12 column weights at 0x601eeb, inside the patch's code, loaded by `mov edx, 0x601eeb` (0x459a22). The 1080 exe has only two immediates pointing at data inside its own code (0x459a23 and 0x82259f), both now in `LEITURAS_1080_EXTRA`.

**Diagnosis:**
- `CM_EXE_SEM=0x…,0x…` leaves `install_exe_only` addresses with the exploration's code.
- `CM_EXPLORAR_FAIXA=lo-hi` (with `CM_EXPLORAR`): the original code only in that range of `.text`. When the exploration matches the DLL and the exe does not, halving the range finds the code byte the engine reads as data (that is how 0x601eeb was found).
- `dump_engine.txt` in the game folder writes each match engine's hash to `engines.txt` and the memory of match number N to `engine.bin`.
- `foto.txt` in the game folder, with `CM_RASTRO`: only the day's memory snapshot (`dados.bin`, `heap.bin`), without the draw list.
- The daily log carries the FPU control word (`fcw=`); `exit` logs the code addresses on its stack.

**The normal game** (`normal_exe.py`, 18/12/2026). The proofs above run in simulation mode, which hooks routines of its own (the fixed clock, `time()`, the disk and the memory). A routine only the simulation hooks never reaches the trap in those proofs. That happened with the CRT's `time()` (0x946ebb): Lucas opened `cm0102-rust-1080.exe` in a clean folder and the exe stopped right after the hall of fame. `time()` is now Rust (`vc6crt::time`, with GetLocalTime, GetSystemTime and the time zone, like the original). `inventario_exe.py` no longer counts the simulation's and the stack probe's hooks, which exist only under their variables; with the port, nothing else is missing.

`normal_exe.py` opens the exe as a player does, with no `CM_*` variable and no simulation, in a copy of the clean folder (`clz_testes\exe_normal`). The window is real, on a desktop of its own, off Lucas's screen. It runs three tests and fails on `exe: STOP`, `exe: FATAL`, a game message box or the exe leaving early:
- `config`: with no `game.cfg` the game stops on the Game Settings screen. In 800×600 the test clicks Sound Off and Ok through `PostMessage` and checks that the game writes `game.cfg` and reaches the Setup Game menu;
- `novo`: with the test `game.cfg`, a new game from `auto_setup.cfg` (holiday manager);
- `carga`: with the test `game.cfg`, `-load` of a copy of FeriasTesteSave.

The new game found a second defect, of the port and not only of the exe: the offer news (`write_offer_made_news_text`, 0x8d3520) read the selling club's gender before knowing whether there was a seller. With a free agent (seller −1) the read fell 0x245 bytes before the club table. In the exe that table starts a heap region and the address is not mapped, so the game crashed while building the news screen. The original reads the seller only on the branch where it exists, and the port now does the same.

`--dll` runs the reference (the original exe with `ddraw.dll`) in the same conditions; `--dll --puro --gdi` runs the bare `cm0102_GDI`, with nothing of ours, which draws through GDI and so shows in the photo (the bare DirectDraw original does not open on Windows 11 and is black on a desktop of its own). They showed that:
- ~~the black screen with ellipses of 1080 in an 800×600 window is the presentation~~ (wrong, corrected below: it was a defect of the port, the same in the DLL);
- the translucent Setup Game menu over the Game Settings screen, after Ok, is the game's own behaviour: the bare GDI exe shows the same picture.

**The 1080 in the normal game (18/12/2026).** Lucas opened `cm0102-rust-1080.exe` and saw a black screen in an 800×600 window. game_config.cpp's opening of the display (`config_open_display`) passed a fixed 800×600 where the 1080 exe pushes 1920×1080. The DLL on `cm0102-1080.exe` hooks that same routine (the 1080's signatures are in `signatures.rs`) and had the same defect; the career proofs did not see it because the simulation does not look at the screen. Now the three calls read the width and height from the running exe's immediates (`exe_immediate`). The other routines the 1080 changes already read the 1080: checked routine by routine through the difference between `cm0102-portatil.exe` and `cm0102-1080.exe`.

The 1080's reference is the DLL in original mode (`normal_exe.py --dll --original --1080`, `CM_ORIGINAL=1`): the 1080 exe's own code with our video layer, photographable. `normal_exe.py` now fails a frame of the wrong size (1920×1080 in the 1080, 800×600 otherwise) and clicks in the 1080 too, taking the 800×600 layout through the same scaling as the patch's stubs.

**The window 10 pixels smaller.** The exe's client area came out 790×590 (1910×1061 in the 1080) against the original's 800×600. The original is a subsystem 4.0 program and the linked exe was 6.0: from there on Windows reports the window frame without its padding, and the game, which sizes its window from `GetSystemMetrics`, came out smaller. The linker takes nothing below 5.01 for x86; `montar_exe.py` writes 4.0 in the header after the link.

`--cdb` runs under cdb (Windows Kits, x86): a crash leaves `cdb.txt` (registers and stack) and `queda.dmp`; the stack addresses resolve through the linker's map (`comparar_exe.chamador`). The test keeps each test's window photo (`foto_*.png`) and log (`ddraw_*.txt`). Result on 18/12/2026, exe with both fixes, 15 minutes per test under cdb: settings, new game and load with no STOP and no crash, in both resolutions.

## 7. Next steps of this front

1. ~~The whole CRT; the constructors, `WinMain`, the message pump and the game loop; the resources; the fallbacks to the original; the 1080 mode, including the 15 routines the 1080 rewrites; the career and save proofs~~ (done, §1 to §6).
2. ~~The queue routines that were missing; the final test without `CM_EXPLORAR` in both modes~~ (done, §6). Batches 385/386 brought the routines; the provisional commit is gone.
3. The screen test with Lucas (§8).

## 8. A guide for Lucas

1. Copy `exe\target\i686-pc-windows-msvc\release\cm0102-rust.exe` (made by `montar_exe.py`) to the game folder. To play at 1920×1080, give it a name with "1080", for example `cm0102-rust-1080.exe`. The folder needs the game's `Data\` and, for 1080, the backgrounds `resolucao.py` makes.
2. Double-click it: it opens in a window without `-windowed` (`-fullscreen` for the full screen). It does not read `cm0102.exe` and needs no `ddraw.dll`; the video is the core's own. A routine still missing shows the box "routine at 0x… not ported" and goes to `ddraw.log`.
3. Create a game, play some days, open screens, save and load the save.
4. If something stops or differs from the usual game, the folder's `ddraw.log` says where.
