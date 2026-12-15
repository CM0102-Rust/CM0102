use super::*;

/// The European Championship finals at career creation.
///
/// League::League (`exe::new_league`, mov ecx -> thiscall, ret 0); the record (`league::COMPETITION`), vtable 0x96a020,
/// `club_sides` 4, no upper or lower division (−1), `league::ENTRANTS_ARE_QUALIFIERS` 1, discipline rule 0, the edition
/// (`euro_champ_edition` of the year after the game's: in a 2001 game, 2004), `league_flags` 0x28 and importance 0xf.
/// If the saved state loads (`exe::league_load_from_temp_file(this, 1)`: push 1; mov ecx -> thiscall, ret 4;
/// nonzero), returns this.
///
/// Otherwise: the main stage (0xff), `current_stage` −1, 4 stages and the stage vector (`exe::crt_malloc(0x10)`: push;
/// add esp -> cdecl, unchecked); the nation list (EuroChamp::set_up_team_list 0x57bd80, thiscall, ret 0; its return
/// value is not read); the exe::eurochamp_set_up_rules(EuroChamp::set_up_rules 0x57b630; 0: the error box of line 0x5f of euro_champ.cpp and
/// returns this); the statistics (operator new `exe::crt_operator_new(0x5ce)` and Comp_Stats::Comp_Stats
/// `exe::new_comp_stats(new, this)`: push this; mov ecx, new -> thiscall, ret 4) into `comp_stats`, null: the box of
/// line 0x66 (and it goes on). Then, when the edition is less than a year after the game's year (signed words), the
/// entrant count (`league::ENTRANT_COUNT`) = 16, else `league::ACTIVE` = 0 (with the edition in the same year the
/// active flag is left as it was); `league::CLUB_COUNT` = 0 and `league::TABLE` = null. Returns this.
/// Original: `EuroChamp::EuroChamp` (0x57a890, euro_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_euro_champ(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let league = this;
    exe::new_league(league);
    write_u32(this.addr() + league::COMPETITION, record as u32);
    write_u32(this.addr(), 0x96a020);
    league.set_club_sides(4);
    this.set_upper_division_id(-1);
    this.set_lower_division_id((0xffff_ffff) as usize);
    this.set_entrants_are_qualifiers(1);
    league.set_discipline_rule(0);
    let edition = euro_champ_edition((year as u16).wrapping_add(1) as i16); // cqz10: the next European Championship
    league.set_year(edition);
    league.set_league_flags(0x28);
    league.set_importance(0xf);
    if exe::league_load_from_temp_file(league, 1) != 0 {
        return this.addr();
    }
    covered!("cqz_10 euro finals");
    league.set_stage_index(stage_index::MAIN);
    this.set_current_stage((0xffff_ffff) as usize);
    this.set_stage_count((4) as usize);
    this.set_stages((exe::crt_malloc(0x10) as u32) as usize);
    exe::eurochamp_set_up_team_list(this);
    if exe::eurochamp_set_up_rules(this) == 0 {
        show_error_at(0x9c4638, 0x5f);
        return this.addr();
    }
    let p = exe::crt_operator_new(0x5ce);
    let e = if p != 0 { exe::new_comp_stats(p, league) } else { 0 };
    this.set_comp_stats((e as u32) as usize);
    if e == 0 {
        show_error_at(0x9c4638, 0x66);
    }
    if (league.year() as i32) - (year as u16 as i16 as i32) < 1 { // cqz10: the finals of this year already have their 16
        this.set_entrant_count(0x10u16 as i16);
    } else {
        this.set_active((0) as usize);
    }
    this.set_club_count(0u16 as i16);
    this.set_table((0) as usize);
    this.addr()
}

/// Comparer for `construct_euro_champ`: only the original runs (it allocates the stages, the entrant book and the
/// statistics), then the plan (`compare_nations_tournament_ctor`: this, vtable, record, edition year and importance).
pub(crate) unsafe extern "thiscall" fn compare_construct_euro_champ(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_EURO_CHAMP);
    compare_nations_tournament_ctor("construct_euro_champ", League(this), record, 0x96a020, euro_champ_edition((year as u16).wrapping_add(1) as i16), || o(this, year, record))
}

/// rule: the European Championship field before qualifying: sixteen places, the hosts first (marked as qualified) and
/// then a fixed list of fourteen nations (Italy, Finland, Spain, Scotland, Romania, Germany, France, Wales, England,
/// Denmark, Austria, Croatia, Bulgaria and Norway) in slots 2 to 15
///
/// `league::ENTRANT_COUNT` = 0, `league::ENTRANT_CAPACITY` = 16 and the entrant book (`exe::crt_calloc(16, 6)`: 2
/// pushes; add esp -> cdecl) into `league::ENTRANT_BOOK`; without it, the error box of line 0x32d and 0. The hosts of
/// the finals year (HostCountry::find_hosts on [`G_HOST_COUNTRY`]: 5 pushes; mov ecx -> thiscall, ret 0x14; the year
/// pushed with garbage in the high 16 bits, read as a word): with one or more, the entry at the count gets status 1
/// (+4) and the first host's national team and the count goes up; with two or more, the same for the second; with none,
/// the box of line 0x345 (and it goes on). Then slots 2 to 15 (+0xc to +0x5a, 6 bytes each) get the national teams of
/// `EURO_CHAMP_DEFAULT_FIELD` (status left 0, count unchanged). Returns 1.
/// Original: `EuroChamp::set_up_team_list` (0x57bd80, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_set_up_team_list(this: usize) -> u32 {
    let this = League(this);
    let league = this;
    this.set_entrant_count(0u16 as i16);
    this.set_entrant_capacity(0x10u16 as i16);
    let book = exe::crt_calloc(0x10, 6);
    this.set_entrant_book((book as u32) as usize);
    if book == 0 {
        show_error_at(0x9c4638, 0x32d);
        return 0;
    }
    let mut hosts = [-1i32; 2];
    let (a, b) = hosts.split_at_mut(1);
    let n = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP), league.year() as u16 as u32, &mut a[0], &mut b[0], 1) as i8;
    if n > 0 {
        covered!("cqz_10 euro hosts");
        for &h in hosts.iter().take(if n > 1 { 2 } else { 1 }) {
            let slot = this.entrant_book() + this.entrant_count() as isize as usize * 6;
            write_u8(slot + 4, 1);
            let team = national_team_of_id(h as usize);
            let slot = this.entrant_book() + this.entrant_count() as isize as usize * 6;
            write_usize(slot, team);
            this.set_entrant_count(((this.entrant_count() as u16).wrapping_add(1)) as i16);
        }
    } else {
        show_error_at(0x9c4638, 0x345);
    }
    covered!("cqz_10 euro field");
    for (k, &key) in EURO_CHAMP_DEFAULT_FIELD.iter().enumerate() {
        let team = national_team_of_id(read_usize(key));
        write_usize(this.entrant_book() + (k + 2) * 6, team); // cqz10: the default field in slots 2 to 15
    }
    1
}

pub(crate) unsafe extern "thiscall" fn compare_euro_champ_set_up_team_list(this: usize) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_SET_UP_TEAM_LIST);
    let r = o(this.addr());
    let book = this.entrant_book();
    let ok = r == 0 || (book != 0 && (this.entrant_capacity() as u16) == 0x10 && (this.entrant_count() as u16) <= 2
        && EURO_CHAMP_DEFAULT_FIELD.iter().enumerate().all(|(k, &key)| read_usize(book + (k + 2) * 6) == national_team_of_id(read_usize(key))));
    SCOREBOARD.record(ok, || format!("euro_champ_set_up_team_list({:#x}) returned {}, {} entrants", this.addr(), r, (this.entrant_count() as u16)));
    r
}

/// rule: the European Championship day: on the seeding date (10 January of the finals year) the nations are seeded
/// into pots, and on the draw date (10 February) the groups are drawn, if the table does not exist yet; then the league
/// day
///
/// Without `full`, only the league day (`League::update_for_date`(this, today, 0): 2 pushes; mov ecx -> thiscall, ret
/// 8). With it: when today's day (signed word) equals `EURO_CHAMP_SEEDING_DAY` (unsigned word) and today's year
/// (unsigned word) equals `EURO_CHAMP_SEEDING_YEAR_OFFSET` (unsigned) + `.year()` (signed), the seeding
/// (EuroChamp::seed_teams 0x57c710, thiscall, ret 0). Then the draw date (0x549ef0 on `.next_draw_day()` and
/// `.next_draw_year_offset()` + `.year()`): when today is that day (the two words) and `league::TABLE` is null, the
/// draw (EuroChamp::run_group_draw 0x57c1d0, thiscall, ret 0). Then the league day with `full`, whose return value (al)
/// it passes on.
/// Original: `EuroChamp::update_for_date` (0x57c620, euro_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn euro_champ_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let league = League(this);
    // the full eax is passed on (the exe:: wrapper reads only the byte)
    if full == 0 {
        return exe::league_update_for_date(this, today, 0) as u32;
    }
    covered!("cqz_10 euro day");
    let seeding_day = read_u16(this + euro_champ::SEEDING_DAY) as i32 == read_i16(today) as i32;
    let seeding_year = (read_u16(this + euro_champ::SEEDING_YEAR_OFFSET) as i32).wrapping_add(league.year() as i32) == read_u16(today + 2) as i32;
    if seeding_day && seeding_year { // cqz10: the seeding day
        exe::eurochamp_seed_teams(this);
    }
    let (day, year) = oceania_nations_draw_date(league);
    if read_u16(today + 2) == year && read_u16(today) == day && league.table() == 0 {
        let draw: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMP_RUN_GROUP_DRAW);
        draw(this);
    }
    exe::league_update_for_date(this, today, full) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_euro_champ_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_EURO_CHAMP_UPDATE_FOR_DATE);
    let league = League(this);
    let draws = full != 0 && league.table() == 0 && {
        let (day, year) = oceania_nations_draw_date(league);
        read_u16(today) == day && read_u16(today + 2) == year
    };
    let r = o(this, today, full);
    if draws {
        SCOREBOARD.record(league.table() != 0, || format!("euro_champ_update_for_date({:#x}): the draw did not build the table", this));
    }
    r
}

/// rule: the European Championship groups are single round robin, 3/1 points, tiebreak codes 4, 1 and 2, two qualifiers
/// per group, national teams, category 10, 7 substitutes and 3 changes; the seeding date is 10 January and the draw
/// date 10 February of the finals year (weekday 5).
///
/// Writes `EURO_CHAMP_RULE_FIELDS` (the win at `+0xc2`; the stage id `+0x3a` = 0x3e8 before the round table rewrites
/// it), Date::Date(0xa, 0, year, 5) (0x549f70: lea ecx, local; 4 pushes -> thiscall, ret 0x10; the year with garbage
/// in the high 16 bits, read as a word) into `EURO_CHAMP_SEEDING_DAY` and 0 into `EURO_CHAMP_SEEDING_YEAR_OFFSET`, then
/// Date::Date(0xa, 1, year, 5) into `.next_draw_day()`, `.next_draw_year_offset()` 0 and the stage −1 round table
/// (virtual +0x3c: push 0; push &+0x3a; push &+0xa9; push −1 -> thiscall, ret 0x10) into `.round_dates()`. Returns 1.
/// Original: `EuroChamp::set_up_rules` (0x57b630, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_set_up_rules(this: usize) -> u32 {
    covered!("cqz_2 euro rules");
    let win = 3; // cqz2: the win in the European Championship groups
    goldcup_write_rule_fields(this, &EURO_CHAMP_RULE_FIELDS, win);
    let seeding = 0; // cqz2: the seeding month of the European Championship (January)
    let word = competition_date_word(League(this), 0xa, seeding, 0, 5);
    write_u16(this + EURO_CHAMP_SEEDING_DAY, word);
    write_u16(this + EURO_CHAMP_SEEDING_YEAR_OFFSET, 0);
    let word = competition_date_word(League(this), 0xa, 1, 0, 5);
    finish_rules_setup(League(this), word, 0)
}

/// Comparer for `euro_champ_set_up_rules`: original only (virtual +0x3c allocates the round table), then the fields, both
/// dates and the return value.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_SET_UP_RULES);
    let r = check_set_up_rules("euro_champ_set_up_rules", this, &EURO_CHAMP_RULE_FIELDS.iter().copied().filter(|f| f.0 != 0x3a).collect::<Vec<_>>(), (0xa, 1, 0, 5), 0, || o(this));
    let word = competition_date_word(League(this), 0xa, 0, 0, 5);
    let (day, offset) = (read_u16(this + EURO_CHAMP_SEEDING_DAY), read_u16(this + EURO_CHAMP_SEEDING_YEAR_OFFSET));
    SCOREBOARD.record(day == word && offset == 0, || format!("euro_champ_set_up_rules({:#x}): seeding date {:#x} expected {:#x}, offset {}", this, day, word, offset));
    r
}

/// rule: the European Championship has four groups (stages −1 to 2, ids 0x3e8 to 0x3eb) of three rounds on 9, 15 and
/// 19 June; the knockout (stage 3) in single matches: quarter-finals on 22/6, semi-finals on 26/6 and final on 30/6
/// (no third place); stages from 4 on have no table.
///
/// Built from the original with the round-table machine of the Copa América (`GoldcupScheduleOp`, `build_phase_table`):
/// each operation is a call of the original (league_round_set_date 0x68a160, league_round_set_match_slot 0x68a1c0,
/// cup_set_round_draw_date 0x521e60, cup_set_round_match_date 0x521eb0, cup_set_round_match_day 0x521f10: pushes; add esp
/// -> cdecl) or a byte/word/dword written into the table, in the original's order (months from 0 = January); the outputs
/// (`rounds`, `extra` always written, `league` only when not null), the size of the table and the error-box line when
/// out of memory are per stage (signed byte), every stage −128..127 checked against the original by emulation.
/// Original: `EuroChamp::create_schedule` (0x57ab90, euro_champ.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn euro_champ_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    build_phase_table(League(this), euro_champ_phase(stage), rounds, extra, league, 0x9c4638)
}

/// Comparer for `euro_champ_create_schedule`: side by side (`compare_phase_table`: the outputs and the bytes written to the two tables).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_EURO_CHAMP_CREATE_SCHEDULE);
    compare_phase_table("euro_champ_create_schedule", stage, euro_champ_phase(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| euro_champ_create_schedule(this, stage, r, e, l))
}

/// The European Championship edition: from `start`, up one year at a time while the remainder of (year − 1992) by 4 is
/// not 0 (signed, as the original's `and 0x80000003` with its sign adjustment).
pub(crate) fn euro_champ_edition(start: i16) -> i16 {
    let mut year = start;
    while (year as i32 - 0x7c8) % 4 != 0 {
        year = year.wrapping_add(1);
    }
    year
}

/// The national team of the nation with id `id` (`exe::database_get_national_team` on `G_NATION_TABLE` + `nation::SIZE`
/// × id: push; add esp, 4 -> cdecl).
pub(crate) unsafe fn national_team_of_id(id: usize) -> usize {
    exe::database_get_national_team(read_usize(G_NATION_TABLE).wrapping_add(id.wrapping_mul(nation::SIZE)))
}

/// The round table of stage `stage` (signed byte) of cqz_7 euro round table, or none.
pub(crate) fn euro_champ_phase(stage: u32) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    match f {
        -128..=-2 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: (f as i16).wrapping_add(0x3e9), extra_check: false, size: 0xc3, row: 0xb4,
            ops: &EURO_CHAMP_OPS_1, ops2: &[], name: "cqz_7 euro round table" }),
        -1 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3e8, extra_check: false, size: 0xc3, row: 0xb4,
            ops: &EURO_CHAMP_OPS_2, ops2: &[], name: "cqz_7 euro round table" }),
        0 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3e9, extra_check: false, size: 0xc3, row: 0xb4,
            ops: &EURO_CHAMP_OPS_3, ops2: &[], name: "cqz_7 euro round table" }),
        1 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3ea, extra_check: false, size: 0xc3, row: 0xb4,
            ops: &EURO_CHAMP_OPS_4, ops2: &[], name: "cqz_7 euro round table" }),
        2 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3eb, extra_check: false, size: 0xc3, row: 0xb4,
            ops: &EURO_CHAMP_OPS_5, ops2: &[], name: "cqz_7 euro round table" }),
        3 => Some(GoldcupStagePlan { league: 0, rounds: 3, extra: 0, extra_check: false, size: 0x138, row: 0xf6,
            ops: &EURO_CHAMP_OPS_6, ops2: &[], name: "cqz_7 euro round table" }),
        4..=127 => None,
    }
}

/// The nations of the default European Championship field after the hosts, in entrant-book slots 2 to 15 (the keys of
/// their nations): Italy, Finland, Spain, Scotland, Romania, Germany, France, Wales, England, Denmark, Austria, Croatia,
/// Bulgaria and Norway.
pub(crate) const EURO_CHAMP_DEFAULT_FIELD: [usize; 14] = [KEY_NATION_ITALY, KEY_NATION_FINLAND, KEY_NATION_SPAIN, KEY_NATION_SCOTLAND, KEY_NATION_ROMANIA,
    KEY_NATION_GERMANY, KEY_NATION_FRANCE, KEY_NATION_WALES, KEY_NATION_ENGLAND, KEY_NATION_DENMARK, KEY_NATION_AUSTRIA, KEY_NATION_CROATIA,
    KEY_NATION_BULGARIA, KEY_NATION_NORWAY];

/// Day of year of the European Championship seeding date (the first word of the date), read by its daily update.
pub(crate) const EURO_CHAMP_SEEDING_DAY: usize = 0x13e;

/// Year of the European Championship seeding date relative to the finals year (+0x40).
pub(crate) const EURO_CHAMP_SEEDING_YEAR_OFFSET: usize = 0x140;

/// The rule fields of the European Championship finals (offset, width, value), in the original's write order: national
/// teams, 2 qualifiers per group, single round robin, 3/1 points, category 10, tiebreak codes 4, 1 and 2, the stage id
/// 0x3e8 and 7 substitutes.
pub(crate) const EURO_CHAMP_RULE_FIELDS: [(usize, u8, u32); 15] = [(0x43, 1, 2), (0xc7, 1, 2), (0xbe, 1, 2), (0xc2, 1, 3), (0x4a, 1, 3), (0x3c, 2, 1), (0xc3, 1, 1),
    (0xc4, 1, 0xa), (0xc5, 1, 4), (0xc6, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 0), (0x3a, 2, 0x3e8), (0x49, 1, 7)];

/// cqz_7 euro round table, the operations of round table 1 (from the original, in order).
pub(crate) const EURO_CHAMP_OPS_1: [GoldcupScheduleOp; 6] = [
    Cqp12D(0, 9, 5, 0, 6, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0xf, 5, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 5, 0, 2, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
];

/// cqz_7 euro round table, the operations of round table 2 (from the original, in order).
pub(crate) const EURO_CHAMP_OPS_2: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 9, 5, 0, 6, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0xf, 5, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 5, 0, 2, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 5, 2, 3, 4), Cqp12L(0, 1, 0, 2, 3, 0x80), Cqp12L(1, 0, 3, 2, 3, 4), Cqp12L(1, 1, 5, 1, 3, 0x80),
    Cqp12L(2, 0, 1, 1, 3, 4), Cqp12L(2, 1, 1, 1, 3, 0x80),
];

/// cqz_7 euro round table, the operations of round table 3 (from the original, in order).
pub(crate) const EURO_CHAMP_OPS_3: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 9, 5, 0, 6, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0xf, 5, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 5, 0, 2, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 6, 1, 3, 0x40), Cqp12L(0, 1, 0, 1, 3, 0x1000), Cqp12L(1, 0, 3, 1, 3, 0x40),
    Cqp12L(1, 1, 5, 2, 3, 0x1000), Cqp12L(2, 0, 1, 2, 3, 0x1000), Cqp12L(2, 1, 1, 2, 3, 0x40),
];

/// cqz_7 euro round table, the operations of round table 4 (from the original, in order).
pub(crate) const EURO_CHAMP_OPS_4: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 9, 5, 0, 6, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0xf, 5, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 5, 0, 2, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 6, 2, 3, 0x100), Cqp12L(0, 1, 1, 1, 3, 0x400), Cqp12L(1, 0, 4, 1, 3, 0x100),
    Cqp12L(1, 1, 6, 1, 3, 0x400), Cqp12L(2, 0, 2, 2, 3, 0x400), Cqp12L(2, 1, 2, 2, 3, 0x100),
];

/// cqz_7 euro round table, the operations of round table 5 (from the original, in order).
pub(crate) const EURO_CHAMP_OPS_5: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 9, 5, 0, 6, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0xf, 5, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 5, 0, 2, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 6, 1, 3, 0x200), Cqp12L(0, 1, 1, 2, 3, 0x800), Cqp12L(1, 0, 4, 2, 3, 0x200),
    Cqp12L(1, 1, 6, 2, 3, 0x800), Cqp12L(2, 0, 2, 1, 3, 0x200), Cqp12L(2, 1, 2, 1, 3, 0x800),
];

/// cqz_7 euro round table, the operations of round table 6 (from the original, in order).
pub(crate) const EURO_CHAMP_OPS_6: [GoldcupScheduleOp; 62] = [
    Cqp12S(0, 0x14, 5, 0, 3), Cqp12J(0, 0x16, 5, 0, 5, 1, 1), Cqp12E(0, 0, 5, 1, 3, 0x40), Cqp12E(0, 1, 5, 2, 3, 4),
    Cqp12E(0, 2, 6, 2, 3, 0x80), Cqp12E(0, 3, 6, 1, 3, 0x100), Cqp12E(0, 4, -1, -1, -1, 0), Cqp12W(0x7, 0x78),
    Cqp12W(0x9, 0x0), Cqp12W(0xb, 0x0), Cqp12W(0xd, 0x383), Cqp12B(0x17, 0xa), Cqp12W(0x18, 0x8), Cqp12W(0x1a, 0x4),
    Cqp12W(0x1c, 0x8), Cqp12W(0xf, 0x0), Cqp12W(0x1e, 0x0), Cqp12B(0x20, 0x0), Cqp12B(0x21, 0x1), Cqp12B(0x22, 0x0),
    Cqp12X(0x5c, 0x0), Cqp12X(0x60, 0x0), Cqp12X(0x64, 0x0), Cqp12S(1, 0x18, 5, 0, 0), Cqp12J(1, 0x1a, 5, 0, 2, 1, 1),
    Cqp12E(1, 0, 2, 2, 3, 0x40), Cqp12E(1, 1, 2, 1, 3, 0x80), Cqp12E(1, 2, -1, -1, -1, 0), Cqp12W(0x6f, 0x82),
    Cqp12W(0x71, 0x1), Cqp12W(0x73, 0x0), Cqp12W(0x75, 0x383), Cqp12B(0x7f, 0xa), Cqp12W(0x80, 0x4),
    Cqp12W(0x82, 0x2), Cqp12W(0x84, 0x0), Cqp12W(0x77, 0x0), Cqp12W(0x86, 0x0), Cqp12B(0x88, 0x0), Cqp12B(0x89, 0x1),
    Cqp12B(0x8a, 0x0), Cqp12X(0xc4, 0x0), Cqp12X(0xc8, 0x0), Cqp12X(0xcc, 0x0), Cqp12S(2, 0x1b, 5, 0, 3),
    Cqp12J(2, 0x1e, 5, 0, 6, 1, 4), Cqp12W(0xd7, 0x96), Cqp12W(0xd9, 0x2), Cqp12W(0xdb, 0x0), Cqp12W(0xdd, 0x283),
    Cqp12B(0xe7, 0xa), Cqp12W(0xe8, 0x2), Cqp12W(0xea, 0x1), Cqp12W(0xec, 0x0), Cqp12W(0xdf, 0x0), Cqp12W(0xee, 0x0),
    Cqp12B(0xf0, 0x0), Cqp12B(0xf1, 0x1), Cqp12B(0xf2, 0x0), Cqp12X(0x12c, 0x0), Cqp12X(0x130, 0x0),
    Cqp12X(0x134, 0x0),
];

/// Writes the European Championship's own data into its temporary file: the seeded list (`exe::crt_fwrite` of 16
/// entries of 5 bytes), then the seeding day and the seeding year offset (2 bytes each), in the order the load reads
/// them. Returns the last fwrite's result (the original leaves it in eax).
/// Original: `EuroChamp::save_extra_data` (0x57c5d0, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 euro saved");
    exe::crt_fwrite(this + EURO_CHAMP_SEEDED_LIST, 5, 0x10, file);
    exe::crt_fwrite(this + EURO_CHAMP_SEEDING_DAY, 2, 1, file); // cx05_14: the seeding day
    exe::crt_fwrite(this + EURO_CHAMP_SEEDING_YEAR_OFFSET, 2, 1, file)
}

/// Comparers of the writers: they write the saved game (they cannot run twice), so only the original runs; the copy
/// is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_SAVE_EXTRA_DATA)(this, file)
}

/// Reads the European Championship's own data from its temporary file: the seeded list (`exe::crt_fread` of 16
/// entries of 5 bytes at +0xee; short: the box at line 0x404 and 0), the seeding day (2 bytes; short: line 0x40c and
/// 0) and the seeding year offset (2 bytes; short: line 0x413 and 0). Returns 1.
/// Original: `EuroChamp::load_extra_data` (0x57c480, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + euro_champ::SEEDED_LIST, 5, 0x10, file) != 0x10 { // cx05_15: the 16 seeded nations
        show_error_at(0x9c4638, 0x404);
        return 0;
    }
    if exe::crt_fread(this + EURO_CHAMP_SEEDING_DAY, 2, 1, file) != 1 {
        show_error_at(0x9c4638, 0x40c);
        return 0;
    }
    if exe::crt_fread(this + EURO_CHAMP_SEEDING_YEAR_OFFSET, 2, 1, file) != 1 {
        show_error_at(0x9c4638, 0x413);
        return 0;
    }
    covered!("cx05_15 euro loaded");
    1
}

/// Comparers of the readers: side by side with the file put back at its position (the same bytes read twice), the
/// fields, the result and the final position (`compare_cup_extra_data_load` of cx02_13).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("euro_champ_load_extra_data", this, file, &[(0xee, 0x54)], || o(this, file), || euro_champ_load_extra_data(this, file))
}

/// The European Championship's seeded list (16 entries of 5 bytes) and its seeding date (`EURO_CHAMP_SEEDING_DAY`,
/// `EURO_CHAMP_SEEDING_YEAR_OFFSET`).
pub(crate) const EURO_CHAMP_SEEDED_LIST: usize = 0xee;

/// Destroys the European Championship (`drop_nations_tournament` with its vtable).
/// Original: `EuroChamp::~EuroChamp` (0x57aad0, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_euro_champ(this: usize) {
    covered!("cx05_1 european championship destroyed");
    drop_nations_tournament(League(this), EURO_CHAMP_VTABLE);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_euro_champ(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_EURO_CHAMP)(this)
}

/// The scalar deleting destructor of the European Championship: `EuroChamp::~EuroChamp` (0x57aad0),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `EuroChamp::scalar_deleting_destructor` (0x57aab0, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_euro_champ(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x57aad0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_euro_champ(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_EURO_CHAMP)(this, flags)
}

pub(crate) const EURO_CHAMP_VTABLE: usize = 0x96a020;

/// Writes the news text of a nation's fate in the European Championship.
///
/// In the group stages (stage below 3, signed): the shared group news for any outcome
/// (`exe::comp_util_write_group_qualify_news`(club, a4, competition, outcome, news, text), cdecl). In the knockout
/// (stage 3): with `news` the tie result news (`exe::comp_util_write_cup_tie_result_news`(club, fixture, a8, outcome,
/// a6, text), cdecl), without it `euro_champ_fate_template` with the nation's short name and the European
/// Championship's (the competition record of [`KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`], not the cup's own) and
/// their links (`european_cup_fate_text`). From stage 4 on, nothing.
/// Original: `EuroChamp::build_fate_news_text` (0x57b330, euro_champ.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn euro_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let s = stage as u8 as i8;
    let knockout = 3i8; // cx05_10: the European Championship knockout stage
    if s < knockout {
        return exe::comp_util_write_group_qualify_news(club_id, a4, League(this).competition().addr(), outcome as i32, news, text);
    }
    if s != knockout {
        return;
    }
    if news != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
    }
    covered!("cx05_10 euro knockout fate");
    let comp = comp_record_of_key(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP);
    european_cup_fate_text(text, club_id, euro_champ_fate_template(outcome as u8), read_u8(comp + competition::SHORT_GENDER_NAME), comp + competition::SHORT_NAME, comp);
}

/// Comparer for `euro_champ_build_fate_news_text`: the knockout text without `news` side by side into two Texts
/// (`compare_text_writer`); the group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_EURO_CHAMP_BUILD_FATE_NEWS_TEXT);
    if text == 0 || news != 0 || stage as u8 as i8 != 3 {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| euro_champ_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("euro_champ_build_fate_news_text(club {}, outcome {})", club_id, outcome as u8));
}

/// Writes the staff records of a nation's European Championship result; returns 0.
///
/// In the group stages (below 3, signed): through (6) the qualification record (`european_cup_add_qualified_record`:
/// stage 0, round 0x78, weight 0x19); out (0xfe) the failed-to-qualify record (0x41c, weight 0x19) and the national
/// team leaves the competition (`clear_national_team_competition`). In the knockout (stage 3): through (0) the
/// qualification record with stage 0, the code of the next round of the knockout's round table (`.stages()`[3], round
/// table +0x6f of round r = the fixture's `.round_number()`) and the weight `scale_by_round`(0x28, 0x64, r, 3); out
/// (0xff) the knocked-out record (stage 0, the fixture's `.round_name()`, the same weight) and the team leaves; winner
/// (1) the cup winners record, the team leaves and `*a4` = 3; runner-up (2) the runners-up record and the team
/// leaves. Any other outcome, nothing.
/// Original: `EuroChamp::update_staff_records_for_status` (0x57b1d0, euro_champ.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn euro_champ_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: usize, game: usize, a6: u32) -> u32 {
    let league = League(this);
    let (s, d) = (stage as u8 as i8, outcome as u8);
    let comp = league.competition().addr();
    let game = Fixture(game);
    if s < 3 {
        if d == 6 {
            european_cup_add_qualified_record(club, comp, 0, 0x78, 0x19);
        } else if d == 0xfe {
            covered!("cx05_10 euro out in the groups");
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x19);
            clear_national_team_competition(Club(club));
        }
        return 0;
    }
    if s != 3 {
        return 0;
    }
    match d {
        0 => {
            let r = game.round_number();
            let weight = scale_by_round(0x28, 0x64, r, 3);
            let knockout = Cup(read_usize(league.stages() + 0xc));
            let next_round = read_u16(knockout.round_table() + (r as isize + 1) as usize * cup_round::SIZE + cup_round::ROUND_CODE);
            european_cup_add_qualified_record(club, comp, 0, next_round as u32, weight);
        }
        0xff => {
            let weight = scale_by_round(0x28, 0x64, game.round_number(), 3);
            // simplification: the round name goes in a register with garbage in the high 16 bits; 0x86c000 uses the word
            european_cup_add_knocked_out_record(club, comp, 0, game.round_name() as u16 as u32, weight);
            clear_national_team_competition(Club(club));
        }
        1 => {
            covered!("cx05_10 euro winner");
            african_nations_record_final_result(0x86a800, club, game.addr(), a6);
            clear_national_team_competition(Club(club));
            write_u8(a4, 3); // cx05_10: the winner's fate code
        }
        2 => {
            african_nations_record_final_result(0x86b0b0, club, game.addr(), a6);
            clear_national_team_competition(Club(club));
        }
        _ => {}
    }
    0
}

/// Comparer for `euro_champ_update_staff_records_for_status`: the records go to the managers' history and the national
/// teams change competition (they cannot run twice); only the original, checking the return of 0.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: usize, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, usize, u32) -> u32>(IDX_EURO_CHAMP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, a6);
    SCOREBOARD.record(r == 0, || format!("euro_champ_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Stores a nation's progress in the European Championship statistics (`group_championship_progress` of cx04_5): in
/// the group stages (below 3) current 1→5, 2→9, 3→9, 4→13; best 1, 2→1, 3→9, 4→13; worst 1→5, 2, 3→9, 4→13 (the
/// African Nations Cup's codes); afterwards as they come.
/// Original: `EuroChamp::set_club_progress` (0x57cc30, euro_champ.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn euro_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx05_10 euro progress");
    group_championship_progress(this, club, stage, current, best, worst, 3, [[5, 9, 9, 0xd], [1, 1, 9, 0xd], [5, 9, 9, 0xd]]); // cx05_10: the European Championship codes
}

/// Comparer for `euro_champ_set_club_progress`: side by side on the 3 bytes of the nation's entry
/// (`compare_group_championship_progress` of cx04_5).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_EURO_CHAMP_SET_CLUB_PROGRESS);
    compare_group_championship_progress("euro_champ_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || euro_champ_set_club_progress(this, club, stage, current, best, worst));
}

/// A nation's qualification status in the European Championship, from its current position code (statistic 0x12):
/// 1 (the winner) −1, 2 (the runner-up) 150, below 5 (the semi-finalists) 130, 5 to 8 (the quarter-finalists) 120,
/// from 9 (out in the groups) −4.
/// Original: `EuroChamp::get_qualification_status` (0x57cd30, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_get_qualification_status(this: usize, club: usize) -> i16 {
    let p = euro_champ_position_band(this, club, 0x12);
    if p == 1 {
        -1
    } else if p == 2 {
        0x96
    } else if p < 5 {
        0x82
    } else if p >= 9 { // cx05_11: out in the groups
        -4
    } else {
        0x78
    }
}

/// Comparer for `euro_champ_get_qualification_status`: both run (they only read the statistics) and return the same.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_get_qualification_status(this: usize, club: usize) -> i16 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> i16>(IDX_EURO_CHAMP_GET_QUALIFICATION_STATUS)(this, club);
    let n = euro_champ_get_qualification_status(this, club);
    SCOREBOARD.record(r == n, || format!("euro_champ_get_qualification_status({:#x}) original={} rust={}", club, r, n));
    r
}

/// The change of a nation's qualification band in the European Championship, from its previous (statistic 0x13) and
/// current (0x12) position codes, both banded as below 5, 5 to 8 and from 9: current below 3 against a previous below 5
/// 0, 5 to 8 −1, from 9 −2; current 3 to 8 against a previous below 5 2, 5 to 8 0, from 9 −1; current from 9 against a
/// previous below 5 3, 5 to 8 2, from 9 0 (signed bytes).
/// Original: `EuroChamp::get_qualification_status_change` (0x57cd80, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_get_qualification_status_change(this: usize, club: usize) -> u8 {
    let previous = euro_champ_position_band(this, club, 0x13);
    let current = euro_champ_position_band(this, club, 0x12);
    let band = |p: i8| if p < 5 { 0 } else if p < 9 { 1 } else { 2 };
    let change: i8 = if current < 3 {
        [0, -1, -2][band(previous)]
    } else if current < 9 {
        [2, 0, -1][band(previous)] // cx05_11: the change from a middle band
    } else {
        [3, 2, 0][band(previous)]
    };
    change as u8
}

/// Comparer for `euro_champ_get_qualification_status_change`: both run (they only read the statistics) and return the
/// same byte.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_get_qualification_status_change(this: usize, club: usize) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_EURO_CHAMP_GET_QUALIFICATION_STATUS_CHANGE)(this, club);
    let n = euro_champ_get_qualification_status_change(this, club);
    SCOREBOARD.record(r == n, || format!("euro_champ_get_qualification_status_change({:#x}) original={} rust={}", club, r as i8, n as i8));
    r
}

/// Adds a qualified nation to the European Championship entrant book: with the book full (`.entrant_count()` not below
/// `.entrant_capacity()`, signed words) the box at line 0x365 and nothing more; otherwise the next entry gets the team
/// and the status byte 6 (+4) and the count goes up.
/// Original: `EuroChamp::add_qualified_team` (0x57c120, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_add_qualified_team(this: usize, team: usize) {
    let league = League(this);
    if league.entrant_count() >= league.entrant_capacity() {
        return show_error_at(0x9c4638, 0x365);
    }
    covered!("cx05_11 euro qualified team");
    let entry = league.entrant_book() + league.entrant_count() as isize as usize * 6;
    write_u8(entry + 4, 6); // cx05_11: the qualified status
    write_usize(entry, team);
    league.set_entrant_count(league.entrant_count().wrapping_add(1));
}

/// Comparer for `euro_champ_add_qualified_team`: side by side on the count and the entry it writes (nothing is
/// allocated).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_add_qualified_team(this: usize, team: usize) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_EURO_CHAMP_ADD_QUALIFIED_TEAM);
    let league = this;
    if league.entrant_book() == 0 || league.entrant_count() >= league.entrant_capacity() {
        return o(this.addr(), team);
    }
    let entry = league.entrant_book() + league.entrant_count() as isize as usize * 6;
    let regions = [(this.addr() + league::ENTRANT_COUNT, 2), (entry, 6)];
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(this.addr(), team), || euro_champ_add_qualified_team(this.addr(), team));
    SCOREBOARD.record(same, || format!("euro_champ_add_qualified_team({:#x}) original={:x?} rust={:x?}", team, mo, mr));
}

/// rule: the European Championship is every four years: when it ends its qualifying competition starts its own new
/// edition, the finals' table, round table and stages are undone, the season goes to the statistics history, the year
/// goes up 4, the entrant list is rebuilt (the hosts and the default field) and the rules are set up again
///
/// `.set_season_closed(0)`; the qualifying competition's turnover (the competition object of
/// [`KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING`] in [`G_COMP_OBJECT_TABLE`], virtual
/// `comp_vtable::START_NEW_SEASON`); the table freed (`exe::league_free_table`(this, 0)), `.club_count()` 0 and
/// `.set_active(0)`; the round table freed and zeroed; the season archived (`exe::comp_stats_archive_season_and_reset`(
/// stats, 1)); stages 0..=`.current_stage()` destroyed; the year up 4, `.stage_index()` `stage_index::MAIN` and
/// `.current_stage()` −1; the entrant book freed and zeroed and built again (`exe::eurochamp_set_up_team_list`); the
/// rules again (0: the box at line 0x283 and nothing more); then `.table()` null.
/// Original: `EuroChamp::start_new_season` (0x57b750, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_start_new_season(this: usize) {
    let league = League(this);
    league.set_season_closed(0);
    let qualifying = read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING) * 4);
    let turnover: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(qualifying) + comp_vtable::START_NEW_SEASON));
    turnover(qualifying);
    exe::league_free_table(league, 0);
    league.set_club_count(0);
    league.set_active(0);
    if league.round_dates() != 0 {
        exe::crt_free(league.round_dates());
        league.set_round_dates(0);
    }
    if league.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(league.comp_stats(), 1);
    }
    destroy_current_stages(league);
    covered!("cx05_5 european championship new edition");
    league.set_year(league.year().wrapping_add(4)); // cx05_5: the European Championship every four years
    league.set_stage_index(stage_index::MAIN);
    league.set_current_stage(usize::MAX);
    exe::crt_free(league.entrant_book());
    league.set_entrant_book(0);
    exe::eurochamp_set_up_team_list(league);
    if set_up_rules_again(league) == 0 {
        return show_error_at(0x9c4638, 0x283);
    }
    league.set_table(0);
}

/// Comparer for `euro_champ_start_new_season`: only the original, then the plan of the turnover, the entrant book
/// built again with 16 places and, when the rules were set up, no table.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_start_new_season(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_START_NEW_SEASON);
    let league = League(this);
    compare_nations_new_season("euro_champ_start_new_season", league, 4, || o(this));
    let ok = league.entrant_book() != 0 && league.entrant_capacity() == 0x10 && league.stage_index() == stage_index::MAIN && league.club_count() == 0;
    SCOREBOARD.record(ok, || format!("euro_champ_start_new_season({:#x}): entrant book {:#x}, {} places", this, league.entrant_book(), league.entrant_capacity()));
}

/// Seeds the European Championship's entrants into four pots of four.
///
/// A copy of the entrant book (`exe::crt_malloc`(6 × `.entrant_count()`); out of memory: the box at line 0x462 and
/// nothing more) sorted by reputation (qsort with 0x4b07b0, 6-byte entries). The hosts of the finals year
/// (HostCountry::find_hosts on [`G_HOST_COUNTRY`], default 1) and the holder (`exe::comp_util_get_latest_placed_club`
/// of the competition record, 0): over the 16 entries of the copy, the first host is swapped into entry 0 (at least 2
/// fixed seeds), the second host into entry 1 (at least 3) and the holder into entry 2 (at least 1). Then 2 fixed
/// seeds when the second host is the first host or the holder, and 1 when the first host is the holder; the entries
/// after the fixed ones are sorted again by reputation. Each entry k goes to the seeded list (`EURO_CHAMP_SEEDED` + 5k:
/// the team's id, then pot k / 4); the copy is freed.
/// Original: `EuroChamp::seed_teams` (0x57c710, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_seed_teams(this: usize) {
    let league = League(this);
    let count = league.entrant_count() as i32;
    let copy = exe::crt_malloc((count * 6) as u32);
    if copy == 0 {
        return show_error_at(EURO_CHAMP_FILE, 0x462);
    }
    core::ptr::copy_nonoverlapping(league.entrant_book() as *const u8, copy as *mut u8, (count * 6) as usize);
    exe::crt_qsort(copy, count as u32, 6, 0x4b07b0); // compare_clubs_by_reputation_desc
    // simplification: the original leaves the two host indexes uninitialised (find_hosts writes both when it finds the
    // edition); the copy starts them at −1 (no host)
    let mut hosts = [-1i32; 2];
    let (a, b) = hosts.split_at_mut(1);
    exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP), league.year() as u16 as u32, &mut a[0], &mut b[0], 1);
    let (first_host, second_host) = (host_national_team(hosts[0]), host_national_team(hosts[1]));
    let holder = exe::comp_util_get_latest_placed_club(comp_record_of_key(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP), 0);
    covered!("cx05_7 euro seeding");
    let mut fixed = 0i8;
    for k in 0..16usize {
        let e = copy + k * 6;
        if read_usize(e) == first_host {
            swap_entrants(e, copy);
            fixed = fixed.max(2);
        }
        if read_usize(e) == second_host {
            swap_entrants(e, copy + 6);
            fixed = fixed.max(3);
        }
        if read_usize(e) == holder {
            swap_entrants(e, copy + 0xc); // cx05_7: the holder in the third seed
            fixed = fixed.max(1);
        }
    }
    if second_host == first_host || second_host == holder {
        fixed = 2;
    }
    if first_host == holder {
        fixed = 1;
    }
    exe::crt_qsort(copy + fixed as usize * 6, (count - fixed as i32) as u32, 6, 0x4b07b0);
    let mut k = 0i16;
    while k < league.entrant_count() {
        let seeded = this + EURO_CHAMP_SEEDED + k as usize * 5;
        write_u32(seeded, read_u32(read_usize(copy + k as usize * 6))); // the team's id
        write_u8(seeded + 4, (k / 4) as u8); // cx05_7: the pot of four
        k += 1;
    }
    exe::crt_free(copy);
}

/// Comparer for `euro_champ_seed_teams`: side by side on the seeded list (nothing is drawn at random; the copy and the
/// sorts are the same).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_seed_teams(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_SEED_TEAMS);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(this + EURO_CHAMP_SEEDED, 0x50), comp_history_region()],|| o(this), || euro_champ_seed_teams(this));
    SCOREBOARD.record(same, || format!("euro_champ_seed_teams({:#x}) original={:x?} rust={:x?}", this, mo, mr));
}

/// Draws the European Championship groups: a list of 16 entries of 5 bytes (`exe::crt_calloc`(16, 5); out of memory:
/// the box at line 0x3be and null): the four top seeds (seeded entries 0 to 3) in groups 1 to 4, then each of the
/// other twelve seeded entries k, in order, in a random group (`exe::utils_random`(4) until the group holds fewer than
/// k / 4 + 1 teams). Returns the list.
/// Original: `EuroChamp::draw_groups` (0x57c320, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_draw_groups(this: usize) -> usize {
    let mut counts = [1i8; 4];
    let list = exe::crt_calloc(0x10, 5);
    if list == 0 {
        show_error_at(EURO_CHAMP_FILE, 0x3be);
        return 0;
    }
    for k in 0..4usize {
        write_u32(list + k * 5, read_u32(this + EURO_CHAMP_SEEDED + k * 5));
        write_u8(list + k * 5 + 4, k as u8 + 1);
    }
    covered!("cx05_7 euro group draw");
    for k in 4..16usize {
        let level = (k / 4) as i8 + 1; // cx05_7: the pot fills one team per group
        let mut group = exe::utils_random(4) as i16;
        while counts[group as usize] >= level {
            group = exe::utils_random(4) as i16;
        }
        write_u32(list + k * 5, read_u32(this + EURO_CHAMP_SEEDED + k * 5));
        write_u8(list + k * 5 + 4, (group as u8).wrapping_add(1));
        counts[group as usize] += 1;
    }
    list
}

/// Comparer for `euro_champ_draw_groups`: it draws at random, so only the original runs; then the plan: the four top
/// seeds in groups 1 to 4 and four teams in each group.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_draw_groups(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_EURO_CHAMP_DRAW_GROUPS);
    let list = o(this);
    if list != 0 {
        let mut per_group = [0u8; 5];
        for k in 0..16usize {
            per_group[(read_u8(list + k * 5 + 4) as usize).min(4)] += 1;
        }
        let seeds = (0..4usize).all(|k| read_u8(list + k * 5 + 4) == k as u8 + 1 && read_u32(list + k * 5) == read_u32(this + EURO_CHAMP_SEEDED + k * 5));
        let ok = seeds && per_group[1..].iter().all(|&n| n == 4);
        SCOREBOARD.record(ok, || format!("euro_champ_draw_groups({:#x}): teams per group {:?}, seeds {}", this, &per_group[1..], seeds));
    }
    list
}

/// The European Championship group draw (on the draw date, from the day): the draw list (`EuroChamp::draw_groups`),
/// group 1 in the cup's own table (`EuroChamp::create_group_table`(list); 0: the box at line 0x37a and nothing more),
/// the fixtures (`exe::league_create_fixtures`; 0: the box at line 0x380), `.set_active(1)`, the sorted table
/// (`exe::league_sort_table`(this, 0); 0: the box at line 0x39b), groups 2 to 4 as stages (`EuroChamp::
/// create_group_stage`(g, list), g = 0 to 2), the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`),
/// the round table `.round_dates()` freed (not zeroed: the rules write it again), the list freed and the rules set up
/// again (virtual `comp_vtable::SET_UP_RULES`, the result not read). On the early returns the list stays allocated.
/// Original: `EuroChamp::run_group_draw` (0x57c1d0, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_run_group_draw(this: usize) {
    let league = League(this);
    let draw: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(FN_EUROCHAMP_DRAW_GROUPS);
    let group_table: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_EUROCHAMP_CREATE_GROUP_TABLE);
    let group_stage: unsafe extern "thiscall" fn(usize, i32, usize) -> u32 = core::mem::transmute(FN_EUROCHAMP_CREATE_GROUP_STAGE);
    let list = draw(this);
    if group_table(this, list) == 0 {
        return show_error_at(EURO_CHAMP_FILE, 0x37a);
    }
    if exe::league_create_fixtures(league) == 0 {
        return show_error_at(EURO_CHAMP_FILE, 0x380);
    }
    league.set_active(1);
    if exe::league_sort_table(league, 0) == 0 {
        return show_error_at(EURO_CHAMP_FILE, 0x39b);
    }
    covered!("cx05_7 euro groups built");
    for g in 0..3i32 { // cx05_7: the three groups after the first
        group_stage(this, g, list);
    }
    let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(this);
    exe::crt_free(league.round_dates());
    exe::crt_free(list);
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_UP_RULES));
    rules(this);
}

/// Comparer for `euro_champ_run_group_draw`: only the original (it draws, allocates and sends the news); then the
/// plan: active, the group 1 table and the three group stages.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_run_group_draw(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_RUN_GROUP_DRAW);
    o(this);
    let league = League(this);
    let ok = league.active() == 1 && league.table() != 0 && league.stages() != 0 && (0..3).all(|g| read_usize(league.stages() + g * 4) != 0);
    SCOREBOARD.record(ok, || format!("euro_champ_run_group_draw({:#x}): +0x45 {}, table {:#x}", this, league.active(), league.table()));
}

/// Group 1 of the European Championship in the cup's own table: 4 teams (`.set_club_count()`), the table
/// (`exe::crt_malloc`(0xec); out of memory: the box at line 0x208 and 0) and, over the 16 entries of the draw list
/// `list` while fewer than 4 rows are filled, each entry of group 1 in the next row (`exe::league_init_table_row`(this,
/// row, team, 0, 0)); the group draw news (`exe::league_send_group_draw_news`) and 1.
/// Original: `EuroChamp::create_group_table` (0x57b530, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_create_group_table(this: usize, list: usize) -> u32 {
    let league = League(this);
    league.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    league.set_table(t);
    if t == 0 {
        show_error_at(0x9c4638, 0x208);
        return 0;
    }
    covered!("cx05_8 euro group 1");
    let mut row = 0i16;
    let mut k = 0i16;
    while row < 4 {
        let entry = list + k as usize * 5;
        if read_u8(entry + 4) == 1 { // cx05_8: the entries of group 1
            // simplification: the row goes in a dword whose high bytes are register leftovers; 0x687430 reads only the byte
            exe::league_init_table_row(league, row as u8 as u32, drawn_entry_team(entry), 0, 0);
            row += 1;
        }
        k += 1;
        if k >= 0x10 {
            break;
        }
    }
    exe::league_send_group_draw_news(league);
    1
}

/// Comparer for `euro_champ_create_group_table`: only the original (the table and the rows allocate, the news goes
/// out); then the plan: 1, four teams and, in order, the entries of group 1 in rows 0 to 3.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_create_group_table(this: usize, list: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_CREATE_GROUP_TABLE);
    if list == 0 {
        return o(this, list);
    }
    let expected: Vec<usize> = (0..16usize).map(|k| list + k * 5).filter(|&e| read_u8(e + 4) == 1).take(4).map(|e| drawn_entry_team(e)).collect();
    let r = o(this, list);
    let league = League(this);
    let t = league.table();
    let read: Vec<usize> = if t != 0 { (0..expected.len()).map(|i| read_usize(t + i * league_table_row::SIZE)).collect() } else { Vec::new() };
    let same = r == 1 && league.club_count() == 4 && read == expected;
    SCOREBOARD.record(same, || format!("euro_champ_create_group_table({:#x}) returned {} rows {:x?} expected {:x?}", this, r, read, expected));
    r
}

/// Group g + 2 (g = 0 to 2: groups 2 to 4) of the European Championship as a League_Stage: a vector of `.club_count()`
/// (`exe::crt_malloc`; out of memory: the box at line 0x2b8 and 0) with the entries of the draw list `list` whose group
/// is g + 2 (over the 16 entries while fewer than 4 are found), then `nations_group_stage` of cx05_3 with
/// `.club_count()` teams (no stage: the box at line 0x2d2).
/// Original: `EuroChamp::create_group_stage` (0x57b910, euro_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn euro_champ_create_group_stage(this: usize, g: i32, list: usize) -> u32 {
    let league = League(this);
    let teams = exe::crt_malloc(((league.club_count() as i32) << 2) as u32);
    if teams == 0 {
        show_error_at(0x9c4638, 0x2b8);
        return 0;
    }
    covered!("cx05_8 euro group stage");
    let group = g + 2; // cx05_8: the stage's group in the draw list
    let mut filled = 0i16;
    let mut k = 0i16;
    while filled < 4 {
        let entry = list + k as usize * 5;
        if read_u8(entry + 4) as i8 as i32 == group {
            write_usize(teams + filled as usize * 4, drawn_entry_team(entry));
            filled += 1;
        }
        k += 1;
        if k >= 0x10 {
            break;
        }
    }
    nations_group_stage(league, g, league.club_count() as u16 as u32, teams, 0x9c4638, 0x2d2)
}

/// Comparer for `euro_champ_create_group_stage`: only the original (the stage allocates, the news goes out); then,
/// when it returns 1, the plan: the stage at [+0xc][g], +0x30 = g, four teams, the cup's year and the entries of group
/// g + 2 in its table (in any order: the constructor sorts the table).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_create_group_stage(this: usize, g: i32, list: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32, usize) -> u32>(IDX_EURO_CHAMP_CREATE_GROUP_STAGE);
    if list == 0 || !(0..3).contains(&g) {
        return o(this, g, list);
    }
    let mut plan: Vec<usize> = (0..16usize).map(|k| list + k * 5).filter(|&e| read_u8(e + 4) as i8 as i32 == g + 2).take(4).map(|e| drawn_entry_team(e)).collect();
    let r = o(this, g, list);
    if r == 1 {
        let league = League(this);
        let f = League(read_usize(league.stages() + g as usize * 4));
        let t = if !f.is_null() { f.table() } else { 0 };
        let mut read: Vec<usize> = if t != 0 { (0..plan.len()).map(|k| read_usize(t + k * league_table_row::SIZE)).collect() } else { Vec::new() };
        read.sort_unstable();
        plan.sort_unstable();
        let ok = !f.is_null() && league.current_stage() as i32 == g && f.year() == league.year() && read == plan;
        SCOREBOARD.record(ok, || format!("euro_champ_create_group_stage({}): the stage does not match the plan ({:x?} read {:x?})", g, plan, read));
    }
    r
}

/// The predicted positions of the European Championship: without statistics the box at line 0x4e7; a vector of the
/// entrants (`exe::crt_malloc`(4 × `.entrant_count()`); out of memory: the box at line 0x4ef); the European national
/// teams released from their competitions (`exe::nationalteams_release_competitions_of_continent`(national teams, the
/// continent record of [`KEY_CONTINENT_EUROPE`], 1)); the entrants (the teams of the entrant book) sorted by reputation
/// (`predicted_by_reputation_sort`) get 1, 2, two 3rds, four 5ths, four 9ths and four 13ths
/// (`predicted_by_reputation_write`); each entrant's nation gets the European Championship as its current competition
/// (`exe::nationalteams_set_current_competition`(national teams, nation, the competition record)); the vector is freed.
/// Original: `EuroChamp::set_predicted_positions` (0x57c9f0, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_set_predicted_positions(this: usize) {
    let league = League(this);
    if league.comp_stats() == 0 {
        return show_error_at(0x9c4638, 0x4e7);
    }
    let v = exe::crt_malloc(((league.entrant_count() as i32) << 2) as u32);
    if v == 0 {
        return show_error_at(0x9c4638, 0x4ef);
    }
    let europe = read_usize(G_CONTINENT_TABLE).wrapping_add(read_usize(KEY_CONTINENT_EUROPE).wrapping_mul(0xc6));
    exe::nationalteams_release_competitions_of_continent(read_usize(G_NATIONAL_TEAMS), europe, 1);
    let mut k = 0i16;
    while k < league.entrant_count() {
        write_usize(v + k as usize * 4, read_usize(league.entrant_book() + k as usize * 6));
        k += 1;
    }
    predicted_by_reputation_sort(v, league.entrant_count() as i32 as u32);
    covered!("cx05_8 euro predicted");
    predicted_by_reputation_write(this, v, &EURO_CHAMP_POSITIONS);
    let mut k = 0i16;
    while k < league.entrant_count() {
        let team = Club(read_usize(v + k as usize * 4));
        exe::nationalteams_set_current_competition(read_usize(G_NATIONAL_TEAMS), team.nation().addr(), league.competition().addr()); // cx05_8: the finalists' current competition
        k += 1;
    }
    exe::crt_free(v);
}

/// Comparer for `euro_champ_set_predicted_positions`: only the original (the statistics add the entries, the national
/// teams change competition), then each entrant's position in the statistics by reputation
/// (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_SET_PREDICTED_POSITIONS);
    let league = League(this);
    let (book, n) = (league.entrant_book(), league.entrant_count());
    let teams: Vec<usize> = if book != 0 && (0..=64).contains(&n) { (0..n as usize).map(|k| read_usize(book + k * 6)).collect() } else { Vec::new() };
    o(this);
    predicted_by_reputation_check("euro_champ_set_predicted_positions", this, &teams, &EURO_CHAMP_POSITIONS);
}

/// The European Championship quarter-finals (stage 3): the ruling body of the competition's discipline rule clears its
/// bookings (`exe::rulingbody_reset_bookings_for_club`(ruling body, 0); the ruling bodies of [`G_DISCIPLINE`] by
/// `.discipline_rule()`, signed); a vector of 8 (`exe::crt_malloc`(0x20); out of memory: the box at line 0x2f2 and
/// nothing more): the winner of group 2, the runner-up of group 1, the winner of group 3, the runner-up of group 4, the
/// winner of group 1, the runner-up of group 2, the winner of group 4 and the runner-up of group 3 (group 1 is the
/// cup's own table, groups 2 to 4 the stages 0 to 2; `exe::league_get_table_row`); then `nations_knockout_stage` of
/// cx05_3 (stage 3, seeded). No knockout: the box at line 0x30e. Otherwise the first round is set up
/// (`exe::cup_set_up_round`(knockout, 0)) and `.set_current_stage(3)`.
/// Original: `EuroChamp::create_knockout_stage` (0x57bb40, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_create_knockout_stage(this: usize) {
    let league = League(this);
    let rule = league.discipline_rule() as i8 as isize as usize;
    let ruling_body = read_usize(read_usize(read_usize(G_DISCIPLINE)) + rule.wrapping_mul(4));
    exe::rulingbody_reset_bookings_for_club(ruling_body, 0);
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(0x9c4638, 0x2f2);
    }
    let group = |g: usize| if g == 0 { this } else { read_usize(league.stages() + (g - 1) * 4) };
    let club = |g: usize, row: i32| read_usize(exe::league_get_table_row(group(g), row) + league_table_row::CLUB);
    // the original reads the rows in this order (the row reads have no side effects)
    write_usize(teams, club(1, 0)); // cx05_9: group 2's winner opens the draw
    write_usize(teams + 4, club(0, 1));
    write_usize(teams + 8, club(2, 0));
    write_usize(teams + 0xc, club(3, 1));
    write_usize(teams + 0x10, club(0, 0));
    write_usize(teams + 0x14, club(1, 1));
    write_usize(teams + 0x18, club(3, 0));
    write_usize(teams + 0x1c, club(2, 1));
    let knockout = nations_knockout_stage(league, 3, teams, 1);
    if knockout == 0 {
        return show_error_at(0x9c4638, 0x30e);
    }
    covered!("cx05_9 euro quarter finals");
    exe::cup_set_up_round(knockout, 0);
    league.set_current_stage(3);
}

/// Comparer for `euro_champ_create_knockout_stage`: only the original (the stage allocates, the first round is
/// drawn); then the plan: the knockout at [+0xc][3] and +0x30 = 3.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_CREATE_KNOCKOUT_STAGE);
    o(this);
    let league = League(this);
    let ok = league.stages() != 0 && read_usize(league.stages() + 0xc) != 0 && league.current_stage() as i32 == 3;
    SCOREBOARD.record(ok, || format!("euro_champ_create_knockout_stage({:#x}): stage {}", this, league.current_stage() as i32));
}

/// rule: the European Championship moves on one stage when the current one ends; on reaching stage 3 (after the four
/// groups) it builds the quarter-finals; going past the last stage is an error (the box at line 0x297)
/// Original: `EuroChamp::advance_stage` (0x57b880, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_advance_stage(this: usize) {
    let knockout_at = 3; // cx05_9: the quarter-finals after the four groups
    con_merc_cup_advance_stage_cqs11_next_stage(League(this), 0x9c4638, 0x297, knockout_at, 0x57bb40, "cx05_9 euro next stage");
}

/// Comparer for `euro_champ_advance_stage`: only the original (the knockout allocates and draws), then +0x30 one up
/// (unchanged on the last stage).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_ADVANCE_STAGE);
    con_merc_cup_compare_advance_stage("euro_champ_advance_stage", League(this), || o(this))
}

/// rule: the season honours of the European Championship (winner, runner-up) are those of its knockout, the fourth
/// stage; then the finalists' national teams leave the competition
///
/// The knockout `.stages()`[3] records its honours (its virtual `comp_vtable::RECORD_SEASON_HONOURS`, thiscall, ret 0),
/// then NationalTeams::clear_competition_for_comp_clubs on [`G_NATIONAL_TEAMS`] with the competition record.
/// Original: `EuroChamp::record_season_honours` (0x57b730, euro_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_record_season_honours(this: usize) {
    let league = League(this);
    covered!("cx05_9 euro honours");
    let knockout = read_usize(league.stages() + 0xc); // cx05_9: the knockout is the fourth stage
    let honours: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(knockout) + comp_vtable::RECORD_SEASON_HONOURS));
    honours(knockout);
    // `NationalTeams::clear_competition_for_comp_clubs(comp)` (thiscall, ret 4)
    let clear: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(world_cup_knockout_consts::FN_NATIONALTEAMS_CLEAR_COMPETITION_FOR_COMP_CLUBS);
    clear(read_usize(G_NATIONAL_TEAMS), league.competition().addr());
}

/// Comparer for `euro_champ_record_season_honours`: the history and the national teams' competitions do not run
/// twice; only the original.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_record_season_honours(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_RECORD_SEASON_HONOURS)(this)
}

/// The European Championship fate templates of the knockout (stage 3), by fate byte: 1 win, 2 runners-up, 0xff knocked
/// out; any other, "through to next round" (0x987198).
pub(crate) fn euro_champ_fate_template(fate: u8) -> usize {
    match fate {
        1 => 0x98732c, // cx05_10: "win"
        2 => 0x9872c8,
        0xff => 0x98713c,
        _ => 0x987198,
    }
}

/// The low byte (signed) of a nation's statistic `stat` in the European Championship statistics
/// (`exe::comp_stats_get_club_stat` on `league::COMP_STATS`, a float, truncated as the original's _ftol).
pub(crate) unsafe fn euro_champ_position_band(this: usize, club: usize, stat: u32) -> i8 {
    let this = League(this);
    ftol(exe::comp_stats_get_club_stat(this.comp_stats(), club, stat)) as u8 as i8
}

/// Stages 0..=`.current_stage()` (signed) destroyed through their virtual 0 with 1 (the destructor that frees); the
/// slots are left as they are.
pub(crate) unsafe fn destroy_current_stages(this: League) {
    let mut i = 0i32;
    while i <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + i as usize * 4);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        i += 1;
    }
}

/// The rules of the competition again (virtual `comp_vtable::SET_UP_RULES`, thiscall, ret 0).
pub(crate) unsafe fn set_up_rules_again(this: League) -> u32 {
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_UP_RULES));
    rules(this.addr())
}

/// Swaps the two 6-byte entrant entries `a` and `b` (the team pointer and the status word), as the original's moves.
pub(crate) unsafe fn swap_entrants(a: usize, b: usize) {
    let (team, word) = (read_u32(a), read_u16(a + 4));
    write_u32(a, read_u32(b));
    write_u16(a + 4, read_u16(b + 4));
    write_u32(b, team);
    write_u16(b + 4, word);
}

/// The national team of the nation of index `index` of the nation table, or null for −1 (no host).
pub(crate) unsafe fn host_national_team(index: i32) -> usize {
    if index == -1 {
        return 0;
    }
    exe::database_get_national_team(read_usize(G_NATION_TABLE).wrapping_add((index as usize).wrapping_mul(nation::SIZE)))
}

/// The national team of a draw-list entry (5 bytes: the team's id, then its group from 1): the club record of that id.
pub(crate) unsafe fn drawn_entry_team(entry: usize) -> usize {
    club_at(read_u32(entry) as isize).addr()
}

/// The source file of the European Championship's error boxes.
pub(crate) const EURO_CHAMP_FILE: usize = 0x9c4638;

/// The seeded list of the European Championship: 16 entries of 5 bytes inside the object (the national team's id,
/// then its pot from 0 or, in a drawn copy, its group from 1).
pub(crate) const EURO_CHAMP_SEEDED: usize = 0xee;

/// `EuroChamp::draw_groups` (thiscall, ret 0): the 16-entry draw list, called by the group draw through its detour.
pub(crate) const FN_EUROCHAMP_DRAW_GROUPS: usize = 0x57c320;

/// `EuroChamp::create_group_table(list)` (thiscall, ret 4).
pub(crate) const FN_EUROCHAMP_CREATE_GROUP_TABLE: usize = 0x57b530;

/// `EuroChamp::create_group_stage(g, list)` (thiscall, ret 8).
pub(crate) const FN_EUROCHAMP_CREATE_GROUP_STAGE: usize = 0x57b910;

/// The predicted final places of the 16 European Championship finalists, by reputation.
pub(crate) const EURO_CHAMP_POSITIONS: [u32; 16] = [1, 2, 3, 3, 5, 5, 5, 5, 9, 9, 9, 9, 13, 13, 13, 13];
