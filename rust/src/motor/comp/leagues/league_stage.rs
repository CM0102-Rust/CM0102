use super::*;

/// A round-robin stage inside a competition (the state league and J1 halves, the third division groups, the MLS
/// conferences, the cup and qualifier groups...): `League_Stage::League_Stage(parent, club_count, clubs, legs, record,
/// round_dates, round_count, win_points, draw_points, category, tiebreaks, places, year, stage_index, stage_id,
/// importance, club_sides, match_rules, league_flags, games_per_club, prize_fund, prize_mode)`. League::League
/// (`exe::new_league`); the vtable 0x96d0f0; the 22 arguments into the fields, in the original's order:
/// `league::CLUB_COUNT` (word), `league::LEGS` (word), `league::COMPETITION`, `league::ROUND_COUNT` (word),
/// `league::WIN_POINTS` / `league::DRAW_POINTS` / `league::MATCH_CATEGORY` (bytes), the 4 tie-breaks copied into
/// `league::TIEBREAKS`, the 4 places copied into `league::PROMOTED_COUNT`.. `league::RELEGATED_COUNT`, `league::YEAR`
/// (word), `league::STAGE_INDEX` (byte), `league::STAGE_ID` (word), `league::IMPORTANCE` (byte), `league::CLUB_SIDES`
/// (byte), `league::MATCH_RULES`, `league::LEAGUE_FLAGS`, `league::GAMES_PER_CLUB` (words), `league::PRIZE_FUND`
/// (dword), `league::PRIZE_MODE` (byte); `league::CURRENT_STAGE` = `league::STAGE_COUNT` =
/// `league::LOWER_DIVISION_ID` = `league::UPPER_DIVISION_ID` = −1, `league::COMP_TYPE` = 2,
/// `league::SUBSTITUTES_NAMED` and `league::SUBSTITUTIONS_ALLOWED` = the parent competition's. With the round dates
/// given: a copy of them (`exe::crt_malloc` of `league_round_date::SIZE` × rounds; out of memory, the error box of
/// line 0x60 and the end) in `league::ROUND_DATES`; otherwise `league::ROUND_DATES` = 0. The table:
/// `exe::crt_malloc` of `league_table_row::SIZE` × clubs in `league::TABLE` (out of memory, the error box 0x6f and the
/// end); each row i (`exe::league_init_table_row`(this, i, club or 0, 0, 0), thiscall, ret 0x10; the original pushes a
/// dword with i in the low byte and stack garbage above it; the routine reads only the byte). With rounds: the
/// fixtures (`exe::league_create_fixtures`; 0: the error box 0x7f and the end); without them: a single round
/// (`exe::crt_malloc` of 0x41 in `league::ROUND_DATES`; out of memory, the error box 0x8a and the end) with today's
/// date ([`G_CURRENT_DATE`] in the day word, [`G_CURRENT_DATE_YEAR`] − the stage year in the year-offset word, 0 in
/// the time-slice byte) and `league::ROUND_COUNT` = 1. Finally the sort (`exe::league_sort_table`(this, 0)). Returns
/// this. (The original's SEH frame has no destructor on the normal path.)
/// Original: `League_Stage::League_Stage` (0x68b100, league_stage.cpp, thiscall, ret 0x58).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn construct_league_stage(this: usize, parent: usize, club_count: u32, clubs: usize, legs: u32, record: u32, round_dates: usize,
                                                 round_count: u32, win_points: u32, draw_points: u32, category: u32, tiebreaks: usize, places: usize, year: u32, stage_index: u32,
                                                 stage_id: u32, importance: u32, club_sides: u32, match_rules: u32, league_flags: u32, games_per_club: u32, prize_fund: u32, prize_mode: u32) -> usize {
    let this = League(this);
    let parent = League(parent);
    exe::new_league(this);
    covered!("cqv_4 league stage");
    let w = |o: usize, v: u32| write_u16(this.addr() + o, v as u16);
    let b = |o: usize, v: u32| write_u8(this.addr() + o, v as u8);
    let x = |o: usize, v: u32| write_u32(this.addr() + o, v);
    w(league::CLUB_COUNT, club_count);
    w(league::LEGS, legs);
    w(league::ROUND_COUNT, round_count);
    b(league::WIN_POINTS, win_points); // cqv4: the stage's points for a win
    x(league::COMPETITION, record);
    b(league::MATCH_CATEGORY, category);
    b(league::IMPORTANCE, importance);
    x(0, LEAGUE_STAGE_VTABLE as u32);
    b(league::DRAW_POINTS, draw_points); // cqv4: the stage's points for a draw
    for i in 0..4 {
        b(league::TIEBREAKS + i, read_u8(tiebreaks + i) as u32);
    }
    for i in 0..4 {
        b(league::PROMOTED_COUNT + i, read_u8(places + i) as u32);
    }
    w(league::YEAR, year);
    x(league::CURRENT_STAGE, 0xffff_ffff);
    x(league::STAGE_COUNT, 0xffff_ffff);
    x(league::LOWER_DIVISION_ID, 0xffff_ffff);
    x(league::UPPER_DIVISION_ID, 0xffff_ffff);
    b(league::STAGE_INDEX, stage_index);
    w(league::STAGE_ID, stage_id);
    b(league::CLUB_SIDES, club_sides);
    w(league::GAMES_PER_CLUB, games_per_club);
    b(league::COMP_TYPE, 2);
    w(league::MATCH_RULES, match_rules);
    w(league::LEAGUE_FLAGS, league_flags);
    b(league::SUBSTITUTES_NAMED, parent.substitutes_named() as u32);
    b(league::SUBSTITUTIONS_ALLOWED, parent.substitutions_allowed() as u32);
    x(league::PRIZE_FUND, prize_fund);
    b(league::PRIZE_MODE, prize_mode);
    if round_dates != 0 {
        let size = (this.round_count() as i32 * league_round_date::SIZE as i32) as u32;
        let copy = exe::crt_malloc(size);
        x(league::ROUND_DATES, copy as u32);
        if copy == 0 {
            show_error_at(0x9f1630, 0x60);
            return this.addr();
        }
        core::ptr::copy_nonoverlapping(round_dates as *const u8, copy as *mut u8, size as usize);
    } else {
        x(league::ROUND_DATES, 0);
    }
    let table = exe::crt_malloc((this.club_count() as i32 * league_table_row::SIZE as i32) as u32);
    x(league::TABLE, table as u32);
    if table == 0 {
        show_error_at(0x9f1630, 0x6f);
        return this.addr();
    }
    let total = this.club_count() as i32;
    let mut i: i8 = 0;
    while (i as i32) < total {
        let c = if clubs != 0 { read_usize(clubs + 4 * i as usize) } else { 0 };
        exe::league_init_table_row(this, i as u8 as u32, c, 0, 0);
        i = i.wrapping_add(1);
    }
    if this.round_dates() != 0 {
        if exe::league_create_fixtures(this) == 0 {
            show_error_at(0x9f1630, 0x7f);
            return this.addr();
        }
    } else {
        let r = exe::crt_malloc(0x41);
        x(league::ROUND_DATES, r as u32);
        if r == 0 {
            show_error_at(0x9f1630, 0x8a);
            return this.addr();
        }
        covered!("cqv_4 single round stage");
        write_u16(r + league_round_date::DAY, read_u16(G_CURRENT_DATE));
        write_i16(r + league_round_date::YEAR_OFFSET, read_i16(G_CURRENT_DATE_YEAR).wrapping_sub(this.year()));
        write_u8(r + league_round_date::TIME_SLICE, 0);
        w(league::ROUND_COUNT, 1);
    }
    exe::league_sort_table(this, 0usize);
    this.addr()
}

/// The stage comparer: runs only the original (it allocates the table and the rounds and draws the fixtures),
/// checking what it writes and no routine inside rewrites: the return value, the vtable, the record, the clubs, the
/// legs, the year, the stage index, the importance, the points, the category, the copied tie-breaks and places,
/// `league::COMP_TYPE` = 2, the parent's substitutes, the prize fund and mode, the allocated table and rounds and the
/// table's clubs (as a set: the sort reorders them) equal to the given list.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_construct_league_stage(this: usize, parent: usize, club_count: u32, clubs: usize, legs: u32, record: u32, round_dates: usize,
                                                          round_count: u32, win_points: u32, draw_points: u32, category: u32, tiebreaks: usize, places: usize, year: u32, stage_index: u32,
                                                          stage_id: u32, importance: u32, club_sides: u32, match_rules: u32, league_flags: u32, games_per_club: u32, prize_fund: u32, prize_mode: u32) -> usize {
    let this = League(this);
    let parent = League(parent);
    let mut list: Vec<usize> = if clubs != 0 { (0..(club_count as u16 as i16).max(0) as usize).map(|i| read_usize(clubs + 4 * i)).collect() } else { Vec::new() };
    list.sort_unstable();
    let tiebreak_codes: [u8; 4] = core::array::from_fn(|i| read_u8(tiebreaks + i));
    let place_counts: [u8; 4] = core::array::from_fn(|i| read_u8(places + i));
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, u32, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_LEAGUE_STAGE)(
        this.addr(), parent.addr(), club_count, clubs, legs, record, round_dates, round_count, win_points, draw_points, category, tiebreaks, places, year, stage_index, stage_id, importance, club_sides, match_rules, league_flags, games_per_club, prize_fund, prize_mode);
    let mut ok = r == this.addr() && read_usize(this.addr()) == LEAGUE_STAGE_VTABLE && this.competition().addr() == record as usize && this.club_count() == club_count as i16
        && this.legs() == legs as i16 && this.year() == year as i16 && this.stage_index() == stage_index as u8
        && this.importance() == importance as u8 && this.win_points() == win_points as u8 && this.draw_points() == draw_points as u8
        && this.match_category() == category as u8
        && (0..4).all(|i| read_u8(this.addr() + league::TIEBREAKS + i) == tiebreak_codes[i] && read_u8(this.addr() + league::PROMOTED_COUNT + i) == place_counts[i]) && this.comp_type() == 2
        && this.substitutes_named() == parent.substitutes_named() && this.substitutions_allowed() == parent.substitutions_allowed()
        && (this.prize_fund() as usize) == prize_fund as usize
        && this.prize_mode() == prize_mode as u8 && this.table() != 0 && this.round_dates() != 0;
    if ok && clubs != 0 {
        ok = league_stage_table_clubs(this.addr()) == list;
    }
    SCOREBOARD.record(ok, || format!("construct_league_stage({:#x}): returned {:#x}, vtable {:#x}, clubs {}, win points {}, table {:#x}, rounds {:#x}", this.addr(), r, read_usize(this.addr()), this.club_count(), this.win_points(), this.table(), this.round_dates()));
    r
}

/// The end of a round-robin stage (at the season turnover): the vtable 0x96d0f0, the table freed
/// (`exe::league_free_table`(this, 0)), the round dates (`league::ROUND_DATES`) freed (`exe::crt_free`, not zeroed),
/// the array at +0x18 freed and zeroed, and the League destructor (`exe::drop_league`). (The original's SEH frame has
/// no destructor on the normal path.)
/// Original: `League_Stage::~League_Stage` (0x68b6a0, league_stage.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn destroy_league_stage(this: usize) {
    let this = League(this);
    write_usize(this.addr(), LEAGUE_STAGE_VTABLE);
    exe::league_free_table(this, 0usize);
    let r = this.round_dates();
    if r != 0 {
        exe::crt_free(r);
    }
    let v = read_usize(this.addr() + league::AVERAGE_POINTS);
    if v != 0 {
        exe::crt_free(v);
        write_usize(this.addr() + league::AVERAGE_POINTS, 0);
    }
    exe::drop_league(this);
}

/// The destructor comparer: runs only the original (it frees; it cannot run twice), checking the +0x18 array zeroed.
pub(crate) unsafe extern "thiscall" fn compare_destroy_league_stage(this: usize) {
    let this = League(this);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DESTROY_LEAGUE_STAGE)(this.addr());
    SCOREBOARD.record(read_usize(this.addr() + league::AVERAGE_POINTS) == 0, || format!("destroy_league_stage({:#x}): +0x18 = {:#x}", this.addr(), read_usize(this.addr() + league::AVERAGE_POINTS)));
}

/// The clubs of the `league::CLUB_COUNT` rows of the table (`league::TABLE`, `league_table_row::SIZE` bytes each),
/// sorted (to compare them as a set).
pub(crate) unsafe fn league_stage_table_clubs(this: usize) -> Vec<usize> {
    let this = League(this);
    let mut v: Vec<usize> = (0..this.club_count().max(0) as usize).map(|i| read_usize(this.table() + league_table_row::SIZE * i)).collect();
    v.sort_unstable();
    v
}

pub(crate) const LEAGUE_STAGE_VTABLE: usize = 0x96d0f0;

/// The scalar deleting destructor of the league stage: `League_Stage::~League_Stage` (already ported, through its
/// detour) and, with bit 0
/// of `flags`, the object (`delete_through`).
/// Original: `League_Stage::scalar_deleting_destructor` (0x68b4d0, league_stage.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_league_stage(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x68b6a0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_league_stage(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_LEAGUE_STAGE)(this, flags)
}

/// The empty league stage the loader reads into (thiscall(club count, round count), ret 8): League::League
/// (`exe::new_league`), the vtable 0x96d0f0 and the table (`exe::crt_malloc` of 0x3b a club, the word argument; none:
/// the box at line 0xa6 and the end). With rounds, their dates (0x41 each; none: the box at line 0xaf); without, one
/// round dated today ([`G_CURRENT_DATE`] in the day word, [`G_CURRENT_DATE_YEAR`] − the year in the year offset word,
/// 0 in the time slice byte; none: the box at line 0xba). Returns this. (The original's SEH frame has no destructor on
/// the normal path.)
/// Original: `League_Stage::League_Stage` (0x68b4f0, league_stage.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_league_stage_for_load(this: usize, club_count: u32, round_count: u32) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this, 0x96d0f0);
    let t = exe::crt_malloc((club_count as i16 as i32 * league_table_row::SIZE as i32) as u32);
    l.set_table(t);
    if t == 0 {
        show_error_at(LEAGUE_STAGE_SOURCE, 0xa6);
        return this;
    }
    covered!("rx09_21 league stage for loading");
    let rounds = round_count as i16;
    if rounds > 0 {
        let d = exe::crt_malloc((rounds as i32 * 0x41) as u32);
        l.set_round_dates(d);
        if d == 0 {
            show_error_at(LEAGUE_STAGE_SOURCE, 0xaf);
        }
        return this;
    }
    let d = exe::crt_malloc(0x41);
    l.set_round_dates(d);
    if d == 0 {
        show_error_at(LEAGUE_STAGE_SOURCE, 0xba);
        return this;
    }
    write_u16(d, read_u16(G_CURRENT_DATE));
    write_u16(d + 2, read_u16(G_CURRENT_DATE_YEAR).wrapping_sub(l.year() as u16)); // rx09_21: today's round, as an offset from the year
    write_u8(d + 4, 0);
    this
}

/// Comparer for `construct_league_stage_for_load`: only the original runs (it allocates); the vtable, the table and the
/// round dates made, and for a stage without rounds today's date in its single round.
pub(crate) unsafe extern "thiscall" fn compare_construct_league_stage_for_load(this: usize, club_count: u32, round_count: u32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32) -> usize>(IDX_CONSTRUCT_LEAGUE_STAGE_FOR_LOAD)(this, club_count, round_count);
    let l = League(this);
    let d = l.round_dates();
    let today_ok = round_count as i16 > 0 || d == 0
        || (read_u16(d) == read_u16(G_CURRENT_DATE) && read_u16(d + 2) == read_u16(G_CURRENT_DATE_YEAR).wrapping_sub(l.year() as u16) && read_u8(d + 4) == 0);
    SCOREBOARD.record(r == this && read_usize(this) == 0x96d0f0 && l.table() != 0 && d != 0 && today_ok, || format!("construct_league_stage_for_load({:#x}, {}, {}): vtable {:#x} table {:#x} dates {:#x}",
        this, club_count as i16, round_count as i16, read_usize(this), l.table(), d));
    r
}

/// Reads a league stage from the open temporary file (thiscall(file), ret 4), field by field
/// (`LEAGUE_STAGE_SAVED_HEAD`, the competition id turned into its record in [`G_CLUB_COMP_TABLE`] (−1: none; short:
/// line 0x151), `LEAGUE_STAGE_SAVED_RULES`); a short read of a checked field shows its box and stops the game
/// (`fatal_error_at`). Then the round dates (0x41 bytes a round into the array the constructor made; short: line 0x1b4,
/// fatal); the 0x13-byte records at +0x18 with their count at +0x34 (both unchecked; when both are there, a new array
/// of the count's records, not checked, read unchecked). With no clubs, 1. Otherwise the table rows (short: line 0x1cc,
/// fatal), the head-to-head flag (short: 0x1d4, fatal): for each row, without it the row's
/// `league_table_row::H2H_ENTRIES` cleared, with it a new array of 0xe bytes per opponent (n − 1; none: the box at line
/// 0x1e2 and 0) read (short: the box at 0x1eb and 0). The position history flag (short: the box at 0x1f7 and 0); a
/// `league::GAMES_PER_CLUB` of −1 becomes (n − 1) × `league::LEGS` (16 bits); with the flag each row gets a new array of
/// that many bytes (none: 0x20c and 0) read as one block (short: 0x215 and 0), without it each row's
/// `league_table_row::POSITION_HISTORY` is cleared. Last, each row's club and (when the FIRST row has head-to-head
/// entries) its opponents' clubs are rebuilt from their ids (`league_load_club_from_id`). Returns 1.
/// Original: `League_Stage::load_from_file` (0x68b720, league_stage.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn league_stage_load_from_file(this: usize, file: usize) -> u32 {
    let this = League(this);
    let l = this;
    let read = |p: usize, size: u32, n: u32| exe::crt_fread(p, size, n, file);
    let read_or_die = |p: usize, size: u32, line: u32| {
        if read(p, size, 1) != 1 && line != 0 {
            fatal_error_at(LEAGUE_STAGE_SOURCE, line);
        }
    };
    for &(o, size, line) in &LEAGUE_STAGE_SAVED_HEAD {
        read_or_die(this.addr() + o, size, line);
    }
    let mut comp_id = 0i32;
    read_or_die(&mut comp_id as *mut i32 as usize, 4, 0x151);
    write_usize(this.addr() + league::COMPETITION, if comp_id == -1 { 0 } else { read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp_id as usize).wrapping_mul(0x6b)) }); // rx09_21: the competition record
    for &(o, size, line) in &LEAGUE_STAGE_SAVED_RULES {
        read_or_die(this.addr() + o, size, line);
    }
    let rounds = l.round_count() as i32;
    if read(l.round_dates(), 0x41, rounds as u32) as i32 != rounds {
        fatal_error_at(LEAGUE_STAGE_SOURCE, 0x1b4);
    }
    read(this.addr() + league::AVERAGE_POINTS, 4, 1); // +0x18: the 0x13-byte records of the competition base
    read(this.addr() + league::AVERAGE_POINTS_COUNT, 2, 1); // +0x34: their count (word)
    if read_usize(this.addr() + league::AVERAGE_POINTS) != 0 && read_u16(this.addr() + league::AVERAGE_POINTS_COUNT) != 0 {
        let n = read_i16(this.addr() + league::AVERAGE_POINTS_COUNT) as i32;
        let p = exe::crt_malloc((n * 0x13) as u32);
        write_usize(this.addr() + league::AVERAGE_POINTS, p);
        read(p, 0x13, n as u32);
    }
    if l.club_count() == 0 {
        return 1;
    }
    covered!("rx09_21 league stage rows loaded");
    let clubs = || l.club_count() as i32;
    let row = |k: i32| l.table() + league_table_row::SIZE * k as usize;
    if read(l.table(), league_table_row::SIZE as u32, clubs() as u32) as i32 != clubs() {
        fatal_error_at(LEAGUE_STAGE_SOURCE, 0x1cc);
    }
    let mut has_h2h = 0u32;
    read_or_die(&mut has_h2h as *mut u32 as usize, 4, 0x1d4);
    let mut k = 0;
    while k < clubs() {
        if has_h2h == 0 {
            write_usize(row(k) + league_table_row::H2H_ENTRIES, 0);
        } else {
            let a = exe::crt_malloc((clubs() * 0xe - 0xe) as u32);
            write_usize(row(k) + league_table_row::H2H_ENTRIES, a);
            if a == 0 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x1e2);
                return 0;
            }
            if read(a, 0xe, (clubs() - 1) as u32) as i32 != clubs() - 1 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x1eb);
                return 0;
            }
        }
        k += 1;
    }
    let mut has_history = 0u32;
    if read(&mut has_history as *mut u32 as usize, 4, 1) != 1 {
        show_error_at(LEAGUE_STAGE_SOURCE, 0x1f7);
        return 0;
    }
    if l.games_per_club() == -1 {
        l.set_games_per_club(l.club_count().wrapping_sub(1).wrapping_mul(l.legs())); // rx09_21: the games per club worked out
    }
    let mut k = 0;
    while k < clubs() {
        if has_history == 0 {
            write_usize(row(k) + league_table_row::POSITION_HISTORY, 0);
        } else {
            let a = exe::crt_malloc(l.games_per_club() as i32 as u32);
            write_usize(row(k) + league_table_row::POSITION_HISTORY, a);
            if a == 0 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x20c);
                return 0;
            }
            if read(a, l.games_per_club() as i32 as u32, 1) != 1 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x215);
                return 0;
            }
        }
        k += 1;
    }
    let mut k = 0;
    while k < clubs() {
        league_load_club_from_id(row(k) + league_table_row::CLUB);
        if read_usize(row(0) + league_table_row::H2H_ENTRIES) != 0 {
            let mut j = 0;
            while j < clubs() - 1 {
                league_load_club_from_id(read_usize(row(k) + league_table_row::H2H_ENTRIES) + 0xe * j as usize);
                j += 1;
            }
        }
        k += 1;
    }
    1
}

/// Comparer for `league_stage_load_from_file`: it reads the file and allocates, so only the original runs (the copy is
/// proven by the save proof, loading with and without it); the result must be 1 and the competition one of the
/// database's (or none).
pub(crate) unsafe extern "thiscall" fn compare_league_stage_load_from_file(this: usize, file: usize) -> u32 {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_LEAGUE_STAGE_LOAD_FROM_FILE)(this.addr(), file);
    let comp = this.competition().addr();
    let base = read_usize(G_CLUB_COMP_TABLE);
    let comp_ok = comp == 0 || (comp >= base && (comp - base) % 0x6b == 0);
    SCOREBOARD.record(r == 1 && comp_ok, || format!("league_stage_load_from_file({:#x}) returned {} competition {:#x}", this.addr(), r, comp));
    r
}

/// Writes a league stage to the open temporary file (thiscall(file), ret 4; every write unchecked). Without round dates
/// or a table: the box at line 0x259 and nothing written. Otherwise the fields in the loader's order
/// (`LEAGUE_STAGE_SAVED_HEAD`), the competition's id (the first dword of its record; none: the box at line 0x276 and −1),
/// `LEAGUE_STAGE_SAVED_RULES`, the round dates (0x41 bytes a round), the dword at +0x18 and the word at +0x34, and the
/// 0x13-byte records at +0x18 (their count, when there are records). With clubs: each row's club pointer becomes the
/// club's id (−1 for none) and, when the FIRST row has head-to-head entries, each row's opponents too; the rows; the
/// head-to-head flag (1 when the first row has entries) and each row's n − 1 entries of 0xe bytes; the position history
/// flag (1 when the first row has a history: a `league::GAMES_PER_CLUB` of −1 becomes (n − 1) × `league::LEGS` first)
/// with each row's history of that many bytes; then the ids back to club pointers (`league_load_club_from_id`) for the
/// rows and (with the first row's entries) the opponents.
/// Original: `League_Stage::save_to_file` (0x68ca40, league_stage.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn league_stage_save_to_file(this: usize, file: usize) {
    let this = League(this);
    let l = this;
    if l.round_dates() == 0 || l.table() == 0 {
        return show_error_at(LEAGUE_STAGE_SOURCE, 0x259);
    }
    covered!("rx09_22 league stage saved");
    let write = |p: usize, size: u32, n: u32| {
        exe::crt_fwrite(p, size, n, file);
    };
    for &(o, size, _) in &LEAGUE_STAGE_SAVED_HEAD {
        write(this.addr() + o, size, 1);
    }
    let comp = this.competition().addr();
    if comp != 0 {
        write(comp, 4, 1);
    } else {
        show_error_at(LEAGUE_STAGE_SOURCE, 0x276);
        let none = -1i32;
        write(&none as *const i32 as usize, 4, 1);
    }
    for &(o, size, _) in &LEAGUE_STAGE_SAVED_RULES {
        write(this.addr() + o, size, 1);
    }
    write(l.round_dates(), 0x41, l.round_count() as i32 as u32); // rx09_22: every round's date
    write(this.addr() + league::AVERAGE_POINTS, 4, 1); // +0x18: the 0x13-byte records of the competition base
    write(this.addr() + league::AVERAGE_POINTS_COUNT, 2, 1); // +0x34: their count (word)
    let records = read_usize(this.addr() + league::AVERAGE_POINTS);
    if records != 0 {
        write(records, 0x13, read_i16(this.addr() + league::AVERAGE_POINTS_COUNT) as i32 as u32);
    }
    let clubs = || l.club_count() as i32;
    if clubs() <= 0 {
        return;
    }
    let row = |k: i32| l.table() + league_table_row::SIZE * k as usize;
    let to_id = |p: usize| {
        let club = read_usize(p);
        write_i32(p, if club != 0 { read_i32(club) } else { -1 });
    };
    let mut has_h2h = 0u32;
    let mut k = 0;
    while k < clubs() {
        to_id(row(k) + league_table_row::CLUB);
        if read_usize(row(0) + league_table_row::H2H_ENTRIES) != 0 {
            has_h2h = 1;
            let mut j = 0;
            while j < clubs() - 1 {
                to_id(read_usize(row(k) + league_table_row::H2H_ENTRIES) + 0xe * j as usize);
                j += 1;
            }
        }
        k += 1;
    }
    write(l.table(), league_table_row::SIZE as u32, clubs() as u32);
    write(&has_h2h as *const u32 as usize, 4, 1);
    if has_h2h != 0 {
        let mut k = 0;
        while k < clubs() {
            write(read_usize(row(k) + league_table_row::H2H_ENTRIES), 0xe, (clubs() - 1) as u32);
            k += 1;
        }
    }
    let mut has_history = 0u32;
    if read_usize(row(0) + league_table_row::POSITION_HISTORY) != 0 {
        if l.games_per_club() == -1 {
            l.set_games_per_club(l.club_count().wrapping_sub(1).wrapping_mul(l.legs()));
        }
        has_history = 1;
        write(&has_history as *const u32 as usize, 4, 1);
        let mut k = 0;
        while k < clubs() {
            write(read_usize(row(k) + league_table_row::POSITION_HISTORY), l.games_per_club() as i32 as u32, 1);
            k += 1;
        }
    } else {
        write(&has_history as *const u32 as usize, 4, 1);
    }
    let mut k = 0;
    while k < clubs() {
        league_load_club_from_id(row(k) + league_table_row::CLUB);
        if read_usize(row(0) + league_table_row::H2H_ENTRIES) != 0 {
            let mut j = 0;
            while j < clubs() - 1 {
                league_load_club_from_id(read_usize(row(k) + league_table_row::H2H_ENTRIES) + 0xe * j as usize);
                j += 1;
            }
        }
        k += 1;
    }
}

/// Comparer for `league_stage_save_to_file`: it writes the saved game (it cannot run twice), so only the original runs;
/// the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_league_stage_save_to_file(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_LEAGUE_STAGE_SAVE_TO_FILE)(this, file)
}

/// The source file of the league stages (league_stage.cpp), for the error boxes.
pub(crate) const LEAGUE_STAGE_SOURCE: usize = 0x9f1630;

/// The fields of a league stage in the saved game, in the original's order up to the round draw rules: (offset, size,
/// line of the fatal box when short; 0 for the stage id, whose read is not checked). The competition (an id, −1 for
/// none) comes after the stage id and is read apart.
pub(crate) const LEAGUE_STAGE_SAVED_HEAD: [(usize, u32, u32); 13] = [
    (league::PRIZE_MODE, 1, 0xff), (league::PRIZE_FUND, 4, 0x105), (league::COMPLETE, 4, 0x10b), (league::GAMES_PER_CLUB, 2, 0x111),
    (league::IMPORTANCE, 1, 0x117), (league::SUBSTITUTES_NAMED, 1, 0x11d), (league::SUBSTITUTIONS_ALLOWED, 1, 0x123), (league::LEGS, 2, 0x129),
    (league::CLUB_COUNT, 2, 0x12f), (league::YEAR, 2, 0x135), (league::COMP_TYPE, 1, 0x13c), (league::CLUB_SIDES, 1, 0x143), (league::STAGE_ID, 2, 0),
];

/// The fields after the competition, in the original's order (offset, size, line of the fatal box).
pub(crate) const LEAGUE_STAGE_SAVED_RULES: [(usize, u32, u32); 12] = [
    (league::ROUND_COUNT, 2, 0x160), (league::WIN_POINTS, 1, 0x167), (league::DRAW_POINTS, 1, 0x16e), (league::MATCH_CATEGORY, 1, 0x175),
    (league::TIEBREAKS, 4, 0x17c), (league::PROMOTED_COUNT, 4, 0x183), (league::LEAGUE_FLAGS, 2, 0x18a), (league::ROUND_DRAW_RULES, 2, 0x191),
    (league::MATCH_RULES, 2, 0x198), (league::UPPER_DIVISION_ID, 4, 0x19f), (league::LOWER_DIVISION_ID, 4, 0x1a6), (league::STAGE_INDEX, 1, 0x1ad),
];
