use super::*;

/// Writes the mini league's own data into its temporary file: the start date (8 bytes). Returns the fwrite's result.
/// Original: `MiniLeague::save_extra_data` (0x766d90, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_league_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 mini league saved");
    exe::crt_fwrite(this + 0xee, 8, 1, file) // cx05_14: the mini league's start date
}

pub(crate) unsafe extern "thiscall" fn compare_mini_league_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_LEAGUE_SAVE_EXTRA_DATA)(this, file)
}

/// Reads the mini league's own data from its temporary file: the start date (8 bytes at +0xee); short: the box at line
/// 0x116 and 0. Returns 1.
/// Original: `MiniLeague::load_extra_data` (0x766cf0, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_league_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + 0xee, 8, 1, file) != 1 { // cx05_15: the mini league's start date
        show_error_at(0xa5ab3c, 0x116);
        return 0;
    }
    covered!("cx05_15 mini league loaded");
    1
}

pub(crate) unsafe extern "thiscall" fn compare_mini_league_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_LEAGUE_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("mini_league_load_extra_data", this, file, &[(0xee, 8)], || o(this, file), || mini_league_load_extra_data(this, file))
}

/// Builds a mini league from the saved game: League::League (`exe::new_league`), the start date (+0xee) constructed,
/// the mini league's vtable 0x96d94c, 4 clubs, 3 rounds, the competition record and the league's state read from its
/// temporary file (`exe::league_load_from_temp_file`(this, 1); 0: the box at line 0x85). Returns this.
/// Original: `MiniLeague::MiniLeague` (0x766800, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_mini_league(this: usize, record: usize) -> usize {
    let this = League(this);
    exe::new_league(this);
    exe::date_date_54a110(this.addr() + 0xee); // the start date
    write_usize(this.addr(), 0x96d94c); // cx05_16: the mini league's vtable
    this.set_club_count(4u16 as i16);
    this.set_round_count(3u16 as i16);
    write_usize(this.addr() + league::COMPETITION, record);
    if exe::league_load_from_temp_file(this, 1) == 0 {
        show_error_at(0xa5ab3c, 0x85);
    }
    covered!("cx05_16 mini league loaded");
    this.addr()
}

pub(crate) unsafe extern "thiscall" fn compare_load_mini_league(this: usize, record: usize) -> usize {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_LOAD_MINI_LEAGUE)(this.addr(), record);
    let ok = r == this.addr() && read_usize(this.addr()) == 0x96d94c && this.competition().addr() == record;
    SCOREBOARD.record(ok, || format!("load_mini_league({:#x}): vtable {:#x}", this.addr(), read_usize(this.addr())));
    r
}

/// Destroys a friendly mini league: its vtable back, the table freed (`exe::league_free_table`(this, 0)), the round
/// table `.round_dates()` freed but not zeroed, the statistics destroyed, then `League::~League`. A mini league has
/// no stages.
/// Original: `MiniLeague::~MiniLeague` (0x7668f0, mini_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_mini_league(this: usize) {
    covered!("cx05_1 mini league destroyed");
    let league = League(this);
    write_usize(this, MINI_LEAGUE_VTABLE);
    exe::league_free_table(league, 0);
    if league.round_dates() != 0 {
        exe::crt_free(league.round_dates());
    }
    delete_stats_if_any(league.comp_stats());
    exe::drop_league(league);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_mini_league(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_MINI_LEAGUE)(this)
}

/// The scalar deleting destructor of the pre-season mini league: `MiniLeague::~MiniLeague` (0x7668f0) and, with bit 0 of `flags`, the object
/// (`delete_through`). Returns the object.
/// Original: `MiniLeague::scalar_deleting_destructor` (0x7667e0, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_mini_league(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7668f0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_mini_league(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_MINI_LEAGUE)(this, flags)
}

/// Destroys the statistics object when there is one (`Comp_Stats::~Comp_Stats` and the operator delete); the pointer
/// is left as it is.
pub(crate) unsafe fn delete_stats_if_any(stats: usize) {
    if stats != 0 {
        cup_load_delete_comp_stats(stats);
    }
}

pub(crate) const MINI_LEAGUE_VTABLE: usize = 0x96d94c;
