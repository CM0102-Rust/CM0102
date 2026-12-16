# Batch 385 — the default extra save and load and the empty one-argument body; the friendly's defaults: importance, schedule and announcement; freeing the database and loading it from the Data folder; the base competition's defaults that no live competition uses; the defaults of the award and ruling body bases and the shared return-one; a club's or national team's status in a competition without its own rule; the fixed draw slot of the leagues and the shared return-true; the table layout of the competition history; the shared return-zero: the season reset test and the kit test; the date words and the shared empty body; the Scottish First Division promotion play-off group (1999 season); three out-of-line contract accessors (game.cpp)

**Routines:**
- `comp_shared_noop_ret4()` = 0x48cea0 (comp.cpp, thiscall, ret 0x4): extra save of a competition without its own: nothing (drops its argument); also a method of the Korean awards;
- `comp_shared_return_zero_ret4()` = 0x48ceb0 (comp.cpp, thiscall, ret 0x4): extra load of a competition without its own: nothing, returns 0 (drops its argument);
- `shared_noop_ret4()` = 0x583470 (european_awards.cpp, thiscall, ret 0x4): empty body that drops one argument: the stage prize money of the competitions, the daily update and the transfer and loan records of the nations without their own rules, and methods of the awards and ruling bodies;
- `comp_get_match_importance()` = 0x48c5f0 (comp.cpp, thiscall, ret 0xc): importance of a match in a competition without its own rule: 20 (in the low byte); used by the friendly and competitions without their own, but the only reader (the manager's match record) skips friendlies;
- `comp_create_schedule()` = 0x48c6a0 (comp.cpp, thiscall, ret 0x10): schedule of a competition without its own: none (returns null, writes no output); used by the friendly and competitions without their own;
- `comp_announce_team_status()` = 0x48c6b0 (comp.cpp, thiscall, ret 0x14): team status announcement in a competition without its own: nothing (returns 0);
- `database_free_all_tables()` = 0x528080 (Database.cpp, cdecl): frees each database table (GlobalFree in the linked layout and free in the separate one, or always free by the table) and zeroes the pointer and the count; in the linked layout the tables inside the shared blocks are only zeroed. Then the clubs' English name index, the English names object, the names language (−1) and the .lng files copied into CM3_TEMP;
- `load_database_from_files()` = 0x524d50 (Database.cpp, cdecl): loads the database from the Data folder: load_database(folder, linked, 0);
- `comp_add_result()` = 0x48c690 (comp.cpp, thiscall, ret 0x8): default result of the base competition: accepts the result (returns 1) without recording anything; only Comp's own vtable holds it, and every live competition (league, cup and subclasses) overrides it;
- `comp_check_complete()` = 0x48ce60 (comp.cpp, thiscall, ret 0x8): completion test of the base competition: never complete (returns 0 in the low byte); only Comp's own vtable holds it;
- `comp_update_for_date()` = 0x48ce80 (comp.cpp, thiscall, ret 0x8): daily update of the base competition: nothing to do, returns 1 (success) in the low byte; only Comp's own vtable holds it;
- `award_write_news()` = 0x412ec0 (award_manager.cpp, thiscall, ret 0xc): news of the base award: does nothing (each award class writes its own); only the AWARD base vtable holds it;
- `ruling_body_is_one_booking_from_ban()` = 0x7e7850 (ruling_body.cpp, thiscall, ret 0x10): the base ruling body never reports a player one booking away from a ban (returns 0); only the RulingBody base vtable holds it, and the 43 discipline rules override it;
- `comp_shared_return_one()` = 0x48ce90 (comp.cpp, thiscall, ret 0): shared body that returns 1: the default rule set-up (Comp, Friendly and the two France sub-competitions) and the kit choice, which only calls it after a shared_return_zero other than 0, which never happens;
- `comp_update_staff_records_for_status()` = 0x48c6c0 (comp.cpp, thiscall, ret 0x18): staff record update for a club's status in a competition without its own rule: nothing (returns 0);
- `comp_get_qualification_status()` = 0x4011c0 (african_nations.cpp, thiscall, ret 0x4): expectation code of a national team in a competition without its own rule: 0 (low word only); read by the senior national team season expectations;
- `comp_get_qualification_status_change()` = 0x4011d0 (african_nations.cpp, thiscall, ret 0x4): grade of a national team manager in a competition without its own rule: 0, no change (low byte); read by the national team review (confidence −250) and by screens;
- `league_get_fixed_draw_slot()` = 0x4011e0 (african_nations.cpp, thiscall, ret 0x4): fixed slot of a club in the fixture draw of a league without its own rule: none (−1 in the low byte); only read by the draw of a league with the fixed slots flag, and those leagues override it;
- `shared_noop_ret8()` = 0x4011f0 (african_nations.cpp, thiscall, ret 0x8): empty body that drops two arguments: the fixed slot write of the leagues without their own rule and a method of the base ruling body;
- `shared_return_true()` = 0x404480 (arg_prm.cpp, thiscall, ret 0): shared body that returns 1: the host country (European Championship, Olympics, World Cup) and the automatic promotion and relegation of leagues of Argentina, Germany, Spain, Sweden and Turkey;
- `comp_get_table_layout_type()` = 0x48e180 (comp.cpp, thiscall, ret 0): default table layout of a competition: 2 (low byte); read by the competition history screens (the Winners tab and its columns);
- `aus_nsl_get_table_layout_type()` = 0x4110b0 (aus_nsl.cpp, thiscall, ret 0): table layout of the Australian NSL, the Olympics and the World Cup: 3 (low byte), another column set in the history screens;
- `comp_shared_return_zero()` = 0x48ce70 (comp.cpp, thiscall, ret 0): shared body that returns 0: the season reset test the game's season pass asks of every competition (non-zero: the competition is skipped) and the test of each kit in the kit choice;
- `date_get_day()` = 0x450a70 (club_records.cpp, thiscall, ret 0): returns the day of the year of the date (0 = January 1st), the word at +0 of the 8-byte Date; only ax (the callers use it as a short);
- `date_get_year()` = 0x450a80 (club_records.cpp, thiscall, ret 0): returns the year of the date, the word at +2 of the 8-byte Date; only ax;
- `shared_noop_ret0_5a8f60()` = 0x5a8f60 (Fine.cpp, cdecl/thiscall sem argumentos na pilha, ret 0): does nothing: the shared empty body of many virtual methods, empty destructors and direct calls;
- `sco_first_advance_stage()` = 0x7ef270 (comp/leagues/sco_first.cpp, thiscall, ret 0): the First Division moves to the play-off stage only once the Premier Division is complete: the Premier positions and statuses are settled, the current stage goes up by one and, on reaching stage 0, the three-club play-off group is built; past the last stage, the error box. There is an extra stage only in the 1999 season: with the game starting in 2001 it never runs;
- `sco_first_create_playoff_group()` = 0x7ef340 (comp/leagues/sco_first.cpp, thiscall, ret 0): the 1999 promotion play-off is a group of three: the two First Division clubs in the play-off places (status 1) and the Premier club with status 2, one leg, 3 points for a win and 1 for a draw, tie-breaks goal difference, goals scored and head-to-head; without exactly two First Division clubs, the error box (the list stays allocated);
- `contract_get_playing_time_mood()` = 0x5d5a30 (game.cpp, thiscall): The contract's playing-time mood (+0x3d, signed byte).;
- `contract_get_rotation_complaints()` = 0x5d5a40 (game.cpp, thiscall): The contract's rotation complaints byte (+0x3e).;
- `contract_get_status_flags()` = 0x5d5a50 (game.cpp, thiscall): The contract's grievance and transfer bits (+0x45, the whole dword).;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (3):** 3 caught.
- **Real game comparing to 2002-01-01:** 0 divergences (4f2c4c8a).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 cccd8d2b, original 8f8bcc0e (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 384's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 385`
