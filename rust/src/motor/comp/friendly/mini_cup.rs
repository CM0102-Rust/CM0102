use super::*;

/// Writes the mini cup's own data into its temporary file: the start date (8 bytes) and the tie rules word (2 bytes).
/// Returns the last fwrite's result.
/// Original: `MiniCup::save_extra_data` (0x7664c0, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 mini cup saved");
    exe::crt_fwrite(this + mini_cup::START_DATE, 8, 1, file); // cx05_14: the mini cup's start date
    exe::crt_fwrite(this + mini_cup::TIE_RULES, 2, 1, file) // the tie rules word
}

pub(crate) unsafe extern "thiscall" fn compare_mini_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_SAVE_EXTRA_DATA)(this, file)
}

/// Reads the mini cup's own data from its temporary file: the start date (8 bytes at +0xb2) and the tie rules word (2
/// bytes at +0xba); a short read shows the box (lines 0x13b and 0x143) and ends the game (`fatal_error_at`). Returns 1.
/// Original: `MiniCup::load_extra_data` (0x766380, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + mini_cup::START_DATE, 8, 1, file) != 1 { // cx05_15: the mini cup's start date
        fatal_error_at(0xa5ab00, 0x13b);
    }
    if exe::crt_fread(this + mini_cup::TIE_RULES, 2, 1, file) != 1 {
        fatal_error_at(0xa5ab00, 0x143);
    }
    covered!("cx05_15 mini cup loaded");
    1
}

pub(crate) unsafe extern "thiscall" fn compare_mini_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("mini_cup_load_extra_data", this, file, &[(0xb2, 0xa)], || o(this, file), || mini_cup_load_extra_data(this, file))
}

/// Builds a mini cup from the saved game: Cup::Cup (`exe::new_cup`), the start date (+0xb2) constructed
/// (`exe::date_date_54a110`), the mini cup's vtable 0x96d8ac, the competition record and the cup's state read from its
/// temporary file (`exe::cup_load_from_disk`(this, 1); the result is not read). Returns this.
/// Original: `MiniCup::MiniCup` (0x765e30, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_mini_cup(this: usize, record: usize) -> usize {
    let this = League(this);
    exe::new_cup(this);
    exe::date_date_54a110(this.addr() + mini_cup::START_DATE); // the start date
    write_usize(this.addr(), 0x96d8ac); // the mini cup's vtable
    write_usize(this.addr() + league::COMPETITION, record); // cx05_16: the mini cup's competition record
    covered!("cx05_16 mini cup loaded");
    exe::cup_load_from_disk(this, 1);
    this.addr()
}

/// Comparers of the two loaders: they read the temporary file and allocate (they cannot run twice); only the original
/// runs, then the plan: this, the vtable and the record.
pub(crate) unsafe extern "thiscall" fn compare_load_mini_cup(this: usize, record: usize) -> usize {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_LOAD_MINI_CUP)(this.addr(), record);
    let ok = r == this.addr() && read_usize(this.addr()) == 0x96d8ac && this.competition().addr() == record;
    SCOREBOARD.record(ok, || format!("load_mini_cup({:#x}): vtable {:#x}", this.addr(), read_usize(this.addr())));
    r
}

/// Destroys a friendly mini cup: the national cups' mould (`drop_national_cup` of cx01_14: the team table, the round
/// table, each round's tie array and the array freed, the statistics destroyed, then `Cup::~Cup`) with the mini cup's
/// vtable.
/// Original: `MiniCup::~MiniCup` (0x765ea0, mini_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_mini_cup(this: usize) {
    covered!("cx05_1 mini cup destroyed");
    drop_national_cup(this, MINI_CUP_VTABLE);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_mini_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_MINI_CUP)(this)
}

/// The scalar deleting destructor of the pre-season mini cup: `MiniCup::~MiniCup` (0x765ea0) and, with bit 0 of `flags`, the object
/// (`delete_through`). Returns the object.
/// Original: `MiniCup::scalar_deleting_destructor` (0x765e10, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_mini_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x765ea0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_mini_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_MINI_CUP)(this, flags)
}

pub(crate) const MINI_CUP_VTABLE: usize = 0x96d8ac;

/// Builds a four-club friendly mini cup.
///
/// Cup::Cup (`exe::new_cup`), the start date constructed (`exe::date_date_54a110`); the year (word), the competition
/// record, the vtable, `cup::CURRENT_STAGE` −1, `cup::STAGE_COUNT` 0, `cup::STAGE_INDEX` 0xff, `cup::COMP_TYPE` 1 (cup),
/// `cup::RUN_BY_STAGES` 0, `cup::CURRENT_ROUND` 0, `cup::CLUB_SIDES` = `club_sides`, `cup::STAGE_LABEL` 0xffff; the
/// start date copied from `start` (Date::operator= `exe::date_operator_3d`); the tie rules word, 9 substitutes named and
/// 9 allowed, `cup::NEXT_DRAW_ROUND` 0; the venue `cup::VENUE_STADIUM_ID` from the first club (`venue_of_club`). Then
/// the clubs (`MiniCup::set_up_clubs`; 0: the box at line 0x3c and this), the statistics (`exe::crt_operator_new`
/// (0x5ce), Comp_Stats::Comp_Stats; null: the box at line 0x44 and this), the round table of stage −1 (virtual
/// `comp_vtable::CREATE_SCHEDULE`(−1, &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, 0)) into `cup::ROUND_TABLE` and the
/// fixture tree (`exe::cup_map_fixture_tree`; negative: the box at line 0x4e). Returns this.
/// Original: `MiniCup::MiniCup` (0x765bf0, mini_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn construct_mini_cup(this: usize, clubs: usize, record: usize, start: usize, year: u32, club_sides: u32, tie_rules: u32) -> usize {
    let this = League(this);
    exe::new_cup(this);
    exe::date_date_54a110(this.addr() + MINI_CUP_START_DATE);
    write_u16(this.addr() + cup::YEAR, year as u16);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), MINI_CUP_VTABLE_12);
    write_i32(this.addr() + cup::CURRENT_STAGE, -1);
    write_u32(this.addr() + cup::STAGE_COUNT, 0);
    write_u8(this.addr() + cup::STAGE_INDEX, 0xff);
    write_u8(this.addr() + cup::COMP_TYPE, 1);
    write_u8(this.addr() + cup::RUN_BY_STAGES, 0);
    write_u8(this.addr() + cup::CURRENT_ROUND, 0);
    write_u8(this.addr() + cup::CLUB_SIDES, club_sides as u8);
    write_u16(this.addr() + cup::STAGE_LABEL, 0xffff);
    let mut copy = [0u32; 2];
    exe::date_operator_3d(this.addr() + MINI_CUP_START_DATE, copy.as_mut_ptr() as usize, start);
    write_u16(this.addr() + MINI_CUP_TIE_RULES, tie_rules as u16);
    write_u8(this.addr() + cup::SUBSTITUTES_NAMED, 9); // cx05_12: the friendly bench
    write_u8(this.addr() + cup::SUBSTITUTIONS_ALLOWED, 9);
    write_u8(this.addr() + cup::NEXT_DRAW_ROUND, 0);
    write_i32(this.addr() + cup::VENUE_STADIUM_ID, venue_of_club(read_usize(clubs))); // cx05_12: the host's ground
    let set_up_clubs: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_MINICUP_SET_UP_CLUBS);
    if set_up_clubs(this.addr(), clubs) == 0 {
        show_error_at(MINI_CUP_FILE, 0x3c);
        return this.addr();
    }
    let p = exe::crt_operator_new(0x5ce);
    let stats = if p != 0 { exe::new_comp_stats(p, this) } else { 0 };
    this.set_comp_stats(stats);
    if stats == 0 {
        show_error_at(MINI_CUP_FILE, 0x44);
        return this.addr();
    }
    let create: unsafe extern "thiscall" fn(usize, i32, usize, usize, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    write_usize(this.addr() + cup::ROUND_TABLE, create(this.addr(), -1, this.addr() + cup::ROUND_COUNT, this.addr() + cup::STAGE_LABEL, 0));
    covered!("cx05_12 mini cup built");
    if exe::cup_map_fixture_tree(this) < 0 {
        show_error_at(MINI_CUP_FILE, 0x4e);
    }
    this.addr()
}

/// Comparer for `construct_mini_cup`: only the original (it allocates the tables, the statistics and the fixture
/// tree); then the plan: this, the vtable, the record, the year, four teams and the three rounds.
pub(crate) unsafe extern "thiscall" fn compare_construct_mini_cup(this: usize, clubs: usize, record: usize, start: usize, year: u32, club_sides: u32, tie_rules: u32) -> usize {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, u32) -> usize>(IDX_CONSTRUCT_MINI_CUP);
    let r = o(this.addr(), clubs, record, start, year, club_sides, tie_rules);
    let ok = r == this.addr() && read_usize(this.addr()) == MINI_CUP_VTABLE_12 && this.competition().addr() == record && read_u16(this.addr() + cup::YEAR) == year as u16
        && read_i16(this.addr() + cup::TEAM_COUNT) == 4 && read_i16(this.addr() + cup::ROUND_COUNT) == 3 && read_u16(this.addr() + MINI_CUP_TIE_RULES) == tie_rules as u16;
    SCOREBOARD.record(ok, || format!("construct_mini_cup({:#x}): teams {}, rounds {}", this.addr(), read_i16(this.addr() + cup::TEAM_COUNT), read_i16(this.addr() + cup::ROUND_COUNT)));
    r
}

/// The round table of the mini cup, for the whole cup only (stage 0xff; any other: 0 without writing).
///
/// `*league` 0 (when given), `*rounds` 3 and `*extra` 0; the table of three rounds (`exe::crt_malloc`(0x138); out of
/// memory: the box at line 0xa1 and 0). From the start date (`MINI_CUP_START_DATE`): the semi-finals (code 0x82, round
/// 0, the cup's tie rules with 0x100, 4 teams, 2 ties, 4 new) on the start day, with the two semi-final days on the
/// start date's weekday (`exe::cup_set_round_match_day`(t, 0, slot, weekday, time, 3, 0x10): slot 0 at time 2, slot 1
/// at time 1, slot 2 none); the final (code 0x96, round 1, 2 teams, 1 tie, none new) and the third place (code 0x8c,
/// round 2, the same) the next day (Date::add_days), both drawn on the start day.
/// Original: `MiniCup::create_round_table` (0x765f70, mini_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn mini_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    let mut date = [read_u32(this + MINI_CUP_START_DATE), read_u32(this + MINI_CUP_START_DATE + 4)];
    let d = date.as_mut_ptr() as usize;
    if !league.is_null() {
        *league = 0;
    }
    *rounds = 3;
    *extra = 0;
    let t = exe::crt_malloc(0x138);
    if t == 0 {
        show_error_at(MINI_CUP_FILE, 0xa1);
        return 0;
    }
    covered!("cx05_12 mini cup rounds");
    let start = (read_u16(d), 0u8);
    let rules = read_u16(this + MINI_CUP_TIE_RULES);
    // the semi-finals: the draw and the date at the start, the fixtures by weekday
    write_u16(t, start.0);
    write_u8(t + 2, 0);
    write_u8(t + cup_round::TIME_SLICE, 1);
    write_u16(t + cup_round::DAY, start.0);
    write_u8(t + cup_round::YEAR_OFFSET, 0);
    write_u32(t + cup_round::VENUE_VALUE, 1);
    exe::cup_set_round_match_day(t, 0, 0, exe::date_get_weekday(d), 2, 3, 0x10);
    exe::cup_set_round_match_day(t, 0, 1, exe::date_get_weekday(d), 1, 3, 0x10);
    exe::cup_set_round_match_day(t, 0, 2, -1, -1, -1, 0);
    mini_cup_round(t, start, start, 1, 0x82, 0, rules | 0x100, 1, 4, 2, 4); // cx05_12: the semi-finals
    // the final and the third place: the next day
    let mut next = [0u32; 2];
    let n = exe::date_add_days(d, next.as_mut_ptr() as usize, 1); // cx05_12: the final the next day
    let mut copy = [0u32; 2];
    exe::date_operator_3d(d, copy.as_mut_ptr() as usize, n);
    let day = read_u16(d);
    let offset = read_u8(d + 2).wrapping_sub(read_u8(this + cup::YEAR));
    let semi = (read_u16(t + cup_round::DAY), read_u8(t + cup_round::YEAR_OFFSET));
    mini_cup_round(t + cup_round::SIZE, semi, (day, offset), 2, 0x96, 1, rules, 0x10, 2, 1, 0);
    mini_cup_round(t + 2 * cup_round::SIZE, semi, (day, offset), 1, 0x8c, 2, rules, 0x10, 2, 1, 0);
    t
}

/// Comparer for `mini_cup_create_round_table`: only the original (it allocates the table; the unwritten bytes are the
/// allocator's), then the plan: 3 rounds, extra 0, the round codes 0x82, 0x96 and 0x8c and the semi-finals on the start
/// day.
pub(crate) unsafe extern "thiscall" fn compare_mini_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_MINI_CUP_CREATE_ROUND_TABLE);
    let t = o(this, stage, rounds, extra, league);
    if t != 0 {
        let codes = [0usize, 1, 2].map(|k| read_u16(t + k * cup_round::SIZE + cup_round::ROUND_CODE));
        let ok = *rounds == 3 && *extra == 0 && codes == [0x82, 0x96, 0x8c] && read_u16(t + cup_round::DAY) == read_u16(this + MINI_CUP_START_DATE);
        SCOREBOARD.record(ok, || format!("mini_cup_create_round_table({:#x}): codes {:x?}, rounds {}", this, codes, *rounds));
    }
    t
}

/// The mini cup's four clubs: `cup::TEAM_COUNT` 4 and the team table (`exe::crt_malloc`(0x18): six bytes per team; out
/// of memory: the box at line 0x105 and 0) with each club of `clubs` and its +4 and +5 bytes cleared. Returns 1.
/// Original: `MiniCup::set_up_clubs` (0x766290, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_set_up_clubs(this: usize, clubs: usize) -> u32 {
    write_i16(this + cup::TEAM_COUNT, 4); // cx05_12: the four clubs of a mini cup
    let table = exe::crt_malloc(0x18);
    write_usize(this + cup::TEAM_TABLE, table);
    if table == 0 {
        show_error_at(MINI_CUP_FILE, 0x105);
        return 0;
    }
    let mut k = 0i32;
    while k < read_i16(this + cup::TEAM_COUNT) as i32 {
        let entry = table + k as usize * 6;
        write_usize(entry, read_usize(clubs + k as usize * 4));
        write_u8(entry + 5, 0);
        write_u8(entry + 4, 0);
        k += 1;
    }
    1
}

/// Comparer for `mini_cup_set_up_clubs`: only the original (it allocates the table), then the plan: four teams, the
/// clubs in order with their two bytes cleared.
pub(crate) unsafe extern "thiscall" fn compare_mini_cup_set_up_clubs(this: usize, clubs: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_SET_UP_CLUBS);
    let r = o(this, clubs);
    if r == 1 {
        let table = read_usize(this + cup::TEAM_TABLE);
        let ok = read_i16(this + cup::TEAM_COUNT) == 4 && (0..4usize).all(|k| read_usize(table + k * 6) == read_usize(clubs + k * 4) && read_u16(table + k * 6 + 4) == 0);
        SCOREBOARD.record(ok, || format!("mini_cup_set_up_clubs({:#x}): the team table does not match the clubs", this));
    }
    r
}

/// A club's stadium id for the competition's fixed venue: the id (+0) of the stadium record at +0x69, or −1 without
/// one [inference: +0x69 is the club's stadium pointer].
pub(crate) unsafe fn venue_of_club(club: usize) -> i32 {
    let club = Club(club);
    let stadium = club.stadium().addr(); // the club's stadium record
    if stadium != 0 { read_i32(stadium) } else { -1 }
}

/// One knockout round of the mini cup in the round table (records of `cup_round::SIZE`): the round's date (day and
/// year offset from `cup::YEAR`) at +3/+5 after the draw date at +0/+2, the time +6, the round code and number, the
/// tie rules (the cup's word, `extra_tie_rules` added), +0x13 0x10 or 1, the teams, the ties, the new teams, one leg.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn mini_cup_round(t: usize, draw: (u16, u8), date: (u16, u8), time: u8, code: u16, number: u16, tie_rules: u16, b13: u32, teams: u16, ties: u16, new_teams: u16) {
    write_u16(t, draw.0);
    write_u8(t + 2, draw.1);
    write_u16(t + cup_round::DAY, date.0);
    write_u8(t + cup_round::YEAR_OFFSET, date.1);
    write_u8(t + cup_round::TIME_SLICE, time);
    write_u16(t + cup_round::ROUND_CODE, code);
    write_u16(t + cup_round::ROUND_NUMBER, number);
    write_u16(t + cup_round::DRAW_RULES, 0);
    write_u16(t + cup_round::TIE_RULES, tie_rules);
    write_u16(t + cup_round::TWO_LEG_TIE_RULES, 0);
    write_u32(t + cup_round::VENUE_VALUE, b13);
    write_u8(t + cup_round::MATCH_CATEGORY, 1);
    write_u16(t + cup_round::TEAMS, teams);
    write_u16(t + cup_round::TIES, ties);
    write_u16(t + cup_round::NEW_TEAMS, new_teams);
    write_u16(t + cup_round::FIRST_NEW_TEAM, 0);
    write_u8(t + cup_round::SINGLE_LEG_FLAG, 0);
    write_u8(t + cup_round::LEGS, 1); // one leg
    write_u8(t + cup_round::LEG_GAP_DAYS, 0);
    write_u32(t + cup_round::ROUND_REACHED_PRIZE, 0);
    write_u32(t + cup_round::WINNER_PRIZE, 0);
    write_u32(t + cup_round::LOSER_PRIZE, 0);
}

/// The mini cup's vtable.
pub(crate) const MINI_CUP_VTABLE_12: usize = 0x96d8ac;

/// The source file of the mini cup's error boxes.
pub(crate) const MINI_CUP_FILE: usize = 0xa5ab00;

/// The mini cup's start date (8 bytes: day of the year, year, leap-year dword) [inference: the tournament's start].
pub(crate) const MINI_CUP_START_DATE: usize = 0xb2;

/// The mini cup's tie rules word, copied into each round's `cup_round::TIE_RULES`.
pub(crate) const MINI_CUP_TIE_RULES: usize = 0xba;

/// `MiniCup::set_up_clubs(clubs)` (thiscall, ret 4), called by the constructor through its detour.
pub(crate) const FN_MINICUP_SET_UP_CLUBS: usize = 0x766290;
