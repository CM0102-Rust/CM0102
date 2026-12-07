// ---------- sbE_11: the Regionalliga steps of the German turnover (ger_first.cpp) ----------

/// The German clubs that may go up into the Regionalliga: the clubs (index up to `injury_club_count_without_nations`,
/// read again at each step) of `KEY_NATION_GERMANY` (`club::NATION`) with no division or in the lower division
/// (`KEY_CLUB_COMP_A_LOWER_DIVISION`), except those with a partner (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl)
/// and the flag 0 whose division is missing, the Regionalliga's or the lower division's; at most 200.
unsafe fn german_lower_division_candidates() -> Vec<usize> {
    let mut v = Vec::new();
    let mut flag: u32 = 0;
    let mut i = 0i32;
    while i < injury_club_count_without_nations() {
        let c = club_at(i as isize);
        let nation = read_usize(c.addr() + club::NATION);
        let d = c.division().addr();
        if nation != 0 && read_u32(nation) == read_u32(KEY_NATION_GERMANY) && (d == 0 || read_u32(d) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION)) {
            let partner = exe::club_get_linked_b_team(c, &mut flag, 1);
            let pd = if partner != 0 { read_usize(partner + club::DIVISION) } else { 0 };
            let kept_out = partner != 0 && flag == 0
                && (pd == 0 || read_u32(pd) == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL) || read_u32(pd) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION));
            if !kept_out {
                v.push(c.addr());
                if v.len() == 200 {
                    break;
                }
            }
        }
        i += 1;
    }
    v
}

/// Rule: at the German turnover with the Regionalliga loaded, the relegated clubs of both its sections go down to the
/// lower division, and as many German lower division clubs (one fewer when the Regionalliga has 19 clubs), sorted by
/// strength with the best ones shuffled, go up into the Regionalliga; with too few candidates, the box and nothing goes
/// up.
///
/// `german_lower_division_candidates`; then for the Regionalliga (`KEY_CLUB_COMP_GERMAN_REGIONAL`) and its stage 0, each
/// row with `league_table_row::STATUS` 3 goes down (League::relegate_club_to_division
/// `exe::league_relegate_club_to_division`(this, club, the lower division's record, 1)), one more counted, and its
/// club's `club::RESERVE_DIVISION` = 0. A Regionalliga of 19 clubs counts one fewer. Fewer candidates than the count
/// (16-bit): the ger_first.cpp (0x9cd414) box at line 0x3d8 and return. Otherwise
/// `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, count) and the first candidates move up
/// (League::move_club_to_division(this, club, the Regionalliga's record, 1)) while the count lasts.
/// Original: `ger_first_exchange_regional_lower_division_clubs` (0x5db980, ger_first.cpp, thiscall: ecx = the
/// Bundesliga, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_exchange_regional_lower_division_clubs(this: usize) {
    let mut list = german_lower_division_candidates();
    let mut down: i16 = 0;
    for group in [-1i8, 0] {
        let regional = League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL));
        let g = if group == -1 { regional } else { League(read_usize(regional.stages() + 4 * group as usize)) };
        let mut k: i16 = 0;
        while k < g.club_count() {
            let row = LeagueTableRow(g.table() + k as usize * league_table_row::SIZE);
            if row.status() == 3 {
                exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_of(KEY_CLUB_COMP_A_LOWER_DIVISION), 1);
                down += 1;
                write_usize(row.club() as usize + club::RESERVE_DIVISION, 0); // sbE_11: out of its section
            }
            k += 1;
        }
    }
    if League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL)).club_count() == 0x13 {
        down -= 1;
    }
    let n = list.len() as i16;
    if n < down {
        return show_error_at(0x9cd414, 0x3d8);
    }
    covered!("sbE_11 german lower division up");
    exe::comp_util_sort_and_shuffle_top_clubs(list.as_mut_ptr() as usize, n as u32, down as u16 as u32);
    for &club in list.iter() {
        if down == 0 {
            break;
        }
        exe::league_move_club_to_division(this, club, comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL), 1);
        down -= 1;
    }
}

/// Comparer for `ger_first_exchange_regional_lower_division_clubs`: only the original runs (it draws and moves clubs);
/// the Regionalliga's relegated rows must end in the lower division.
pub(crate) unsafe extern "thiscall" fn compare_ger_first_exchange_regional_lower_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_GER_FIRST_EXCHANGE_REGIONAL_LOWER_DIVISION_CLUBS)(this);
    let regional = League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL));
    let wrong: Vec<usize> = (0..regional.club_count().max(0) as usize).map(|k| regional.table() + k * league_table_row::SIZE)
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) != comp_record_of(KEY_CLUB_COMP_A_LOWER_DIVISION))
        .map(|row| read_usize(row)).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("ger_first_exchange_regional_lower_division_clubs({:#x}) relegated clubs not in the lower division: {:x?}", this, wrong));
}

/// Rule: a Regionalliga B team whose senior club goes down from the 2. Bundesliga is marked relegated too (a B team may
/// not play in the same division as its senior club), with the override news.
///
/// For each row k of the 2. Bundesliga (`KEY_CLUB_COMP_GERMAN_SECOND_DIVISION`, 16-bit index, the count read again):
/// with a partner (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl) and the flag not 0 whose division is the
/// Regionalliga, its row in the section of its `club::RESERVE_DIVISION` (read without a null check): the Regionalliga's
/// table for `KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH`, its stage 0 for `_SOUTH` (League::find_club_row(partner,
/// 0)); for any other section the row of the previous turn is kept (at first the stage 0 object itself: a defect of the
/// original). No row: the ger_first.cpp box at line 0x4d2. When the senior club's row has `league_table_row::STATUS` 3
/// and the partner's row not, the partner's row gets 3 and the Regionalliga sends the override news
/// (Comp::send_promotion_relegation_override_news `exe::comp_send_promotion_relegation_override_news`(the Regionalliga;
/// the 2. Bundesliga's competition, the partner, the club, 1)). The object it is called on is not read.
/// Original: `ger_first_relegate_b_teams_of_relegated_clubs` (0x5dbf50, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_relegate_b_teams_of_relegated_clubs(_this: usize) {
    let second = League(comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION));
    let regional = League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL));
    let south = read_usize(regional.stages());
    let mut found = south;
    let mut flag: u32 = 0;
    let mut k: i16 = 0;
    while k < second.club_count() {
        let row = second.table() + k as usize * league_table_row::SIZE;
        let club = read_usize(row);
        let partner = exe::club_get_linked_b_team(club, &mut flag, 1);
        let pd = if partner != 0 && flag != 0 { read_usize(partner + club::DIVISION) } else { 0 };
        if pd != 0 && read_u32(pd) == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL) {
            let section = read_u32(read_usize(partner + club::RESERVE_DIVISION));
            if section == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH) {
                found = exe::league_find_club_row(regional, partner, 0);
            } else if section == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH) {
                found = exe::league_find_club_row(south, partner, 0);
            }
            if found == 0 {
                show_error_at(0x9cd414, 0x4d2);
            } else if read_u8(row + league_table_row::STATUS) == 3 && read_u8(found + league_table_row::STATUS) != 3 {
                covered!("sbE_11 german b team relegated");
                write_u8(found + league_table_row::STATUS, 3); // sbE_11: the B team goes down with its senior club
                exe::comp_send_promotion_relegation_override_news(regional, second.competition(), partner, club, 1);
            }
        }
        k += 1;
    }
}

/// Comparer for `ger_first_relegate_b_teams_of_relegated_clubs`: only the original runs (it marks rows and sends news).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_relegate_b_teams_of_relegated_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_GER_FIRST_RELEGATE_B_TEAMS_OF_RELEGATED_CLUBS)(this)
}

// ---------- rx10_4: the leagues divided into sections (shared) and the German Regionalliga constructor, rules and table (ger_regional.cpp) ----------

/// What changes between the two leagues whose main table holds one section and whose other sections are League_Stage
/// objects in the stage slots (the Regionalliga and the Portuguese Segunda B).
pub(crate) struct DividedLeague {
    /// The vtable of the derived class.
    pub(crate) vtable: usize,
    /// The discipline rule (`league::DISCIPLINE_RULE`).
    pub(crate) discipline: u8,
    /// How many section stages (`league::STAGE_COUNT`; the slot vector is 4 bytes each).
    pub(crate) sections: u8,
    /// The class's set_up_rules, create_table, section stage (thiscall(k), ret 4) and set_predicted_positions.
    pub(crate) set_up_rules: usize,
    pub(crate) create_table: usize,
    pub(crate) section_stage: usize,
    pub(crate) predicted: usize,
    /// The source file and the constructor's box lines (rules, table, order, statistics, fixtures).
    pub(crate) file: usize,
    pub(crate) lines: [u32; 5],
}

/// The constructor of a league divided into sections (the same body in GerRegional and PorSecondB, checked
/// instruction by instruction).
///
/// League::League (`exe::new_league`), the competition record, the vtable, the year (word) and the discipline rule;
/// the saved state (`exe::league_load_from_temp_file`(this, 1)) ends it. Otherwise the main stage index,
/// `league::CURRENT_STAGE` = −1, `league::STAGE_COUNT` = the sections and the slot vector (`exe::crt_malloc` of 4 × the
/// sections, unchecked); then the rules, the table, the order (`exe::league_sort_table`(this, 0)), the statistics
/// (`exe::crt_operator_new`(0x5ce), `exe::new_comp_stats`) and the fixtures (`exe::league_create_fixtures`), each with
/// its box when it fails (and the constructor returns); then each section stage k (from 0) and the predicted
/// positions, both called directly. The original pushes the section index with the high bytes of a stack slot (the
/// statistics pointer); the section routine reads its byte.
pub(crate) unsafe fn construct_divided_league(this: usize, year: u32, record: usize, p: &DividedLeague) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this + league::COMPETITION, record);
    write_usize(this, p.vtable);
    l.set_year(year as u16 as i16);
    l.set_discipline_rule(p.discipline);
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this;
    }
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(p.sections as usize);
    l.set_stages(exe::crt_malloc(4 * p.sections as u32));
    let call = |f: usize| -> u32 {
        let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
        f(this)
    };
    if call(p.set_up_rules) == 0 {
        show_error_at(p.file, p.lines[0]);
        return this;
    }
    if call(p.create_table) == 0 {
        show_error_at(p.file, p.lines[1]);
        return this;
    }
    if exe::league_sort_table(l, 0) == 0 {
        show_error_at(p.file, p.lines[2]);
        return this;
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, l) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(p.file, p.lines[3]);
        return this;
    }
    if exe::league_create_fixtures(l) == 0 {
        show_error_at(p.file, p.lines[4]);
        return this;
    }
    let section: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(p.section_stage);
    for k in 0..p.sections {
        section(this, k as u32);
    }
    call(p.predicted);
    this
}

/// The constructor comparer of a divided league: only the original (it allocates and loads), then the plan: the
/// vtable, the year, the record and the discipline rule; when it was built (not loaded), the section count, the slot
/// vector, the statistics and every section stage made.
pub(crate) unsafe fn compare_divided_league_ctor(name: &str, this: usize, year: u32, record: usize, p: &DividedLeague, original: impl FnOnce() -> usize) -> usize {
    let l = League(this);
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this && read_usize(this) == p.vtable && built_year_ok(l.year() as u16, year as u16) && l.competition().addr() == record
        && l.discipline_rule() == p.discipline;
    if !loaded && l.comp_stats() != 0 {
        ok = ok && l.stage_count() == p.sections as usize && l.stages() != 0 && (0..p.sections as usize).all(|k| read_usize(l.stages() + 4 * k) != 0);
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}): returned {:#x}, vtable {:#x}, year {}, discipline {}, sections {}, stages {:#x}, statistics {:#x}", name, this, r, read_usize(this),
        l.year(), l.discipline_rule(), l.stage_count(), l.stages(), l.comp_stats()));
    r
}

/// Fills the main table of a divided league with one section's clubs (the same body in GerRegional and PorSecondB).
///
/// `league::CLUB_COUNT` is already written. The table (`exe::crt_malloc` of `league_table_row::SIZE` × the count; none:
/// the box at `lines[0]` and 0); the clubs of the database before the national teams (index below the club count
/// minus twice the nation count) whose division (`club::DIVISION`) is the league of `division` and whose reserve
/// division (`club::RESERVE_DIVISION`, the section) is that of `section`, compared by the record's id, each in the
/// next row (`exe::league_init_table_row`(this, row, club, 0, 0)); a club past the count: the box at `lines[1]`, its
/// division zeroed and the scan stops. With `mark_b_teams`, a row whose club is a B team (`exe::club_get_linked_b_team`
/// (club, &flag, 1) not 0) with flag 0 gets `league_table_row::STATUS` = 0xfc (it cannot go up). Returns 1 when the
/// table is full.
pub(crate) unsafe fn fill_section_table(this: League, division: usize, section: usize, mark_b_teams: bool, file: usize, lines: [u32; 2]) -> u32 {
    let n = this.club_count();
    let t = exe::crt_malloc((n as i32 as u32).wrapping_mul(league_table_row::SIZE as u32));
    this.set_table(t);
    if t == 0 {
        show_error_at(file, lines[0]);
        return 0;
    }
    let mut row: i8 = 0;
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 - 2 * read_usize(G_NATION_COUNT) as i32 {
        let club = Club(read_usize(G_CLUB_TABLE) + i as usize * club::SIZE);
        let d = club.division().addr();
        let s = club.reserve_division().addr();
        if d != 0 && s != 0 && read_usize(s) == read_usize(section) && read_usize(d) == read_usize(division) {
            if row as i16 >= this.club_count() {
                show_error_at(file, lines[1]);
                write_usize(club.addr() + club::DIVISION, 0); // the original drops the club that does not fit
                break;
            }
            exe::league_init_table_row(this, row as u8 as u32, club, 0, 0);
            if mark_b_teams {
                let mut flag = 0u32;
                if exe::club_get_linked_b_team(club, &mut flag, 1) != 0 && flag == 0 {
                    write_u8(this.table() + (row as isize as usize).wrapping_mul(league_table_row::SIZE) + league_table_row::STATUS, 0xfc);
                }
            }
            row = row.wrapping_add(1);
        }
        i += 1;
    }
    (row as i16 == this.club_count()) as u32
}

/// The table comparer of a divided league: only the original (it allocates and may move clubs), then the plan: the
/// result is 1 exactly when the count is reached, and every row holds a club of the league's division and the section.
pub(crate) unsafe fn compare_section_table(name: &str, this: usize, division: usize, section: usize, original: impl FnOnce() -> u32) -> u32 {
    let l = League(this);
    let r = original();
    let t = l.table();
    let n = l.club_count().max(0) as usize;
    let rows: Vec<usize> = if t != 0 && r == 1 { (0..n).map(|k| read_usize(t + k * league_table_row::SIZE)).collect() } else { Vec::new() };
    let ok = rows.iter().all(|&c| {
        let club = Club(c);
        c != 0 && club.division().addr() != 0 && club.reserve_division().addr() != 0 && read_usize(club.division().addr()) == read_usize(division)
            && read_usize(club.reserve_division().addr()) == read_usize(section)
    });
    SCOREBOARD.record(ok && (t != 0 || r == 0), || format!("{}({:#x}): returned {}, table {:#x}, clubs {:x?}", name, this, r, t, rows));
    r
}

/// The section stage of a divided league (GerRegional's South, PorSecondB's two extra zones).
pub(crate) struct SectionStage {
    /// The section's club count (the League_Stage's, and the bound of the list).
    pub(crate) count: i16,
    /// The division test: `Some(g)`, the club's division id equals the id of global g; `None`, the club's division
    /// record is this league's own record (`league::COMPETITION`, compared as a pointer).
    pub(crate) division: Option<usize>,
    /// The places of the stage (promoted, play-off, relegation play-off, relegated): a fixed set, or `None` for this
    /// league's (`league::PROMOTED_COUNT`).
    pub(crate) places: Option<[u8; 4]>,
    /// Mark the B teams (`league_table_row::STATUS` = 0xfc) in the new stage's table.
    pub(crate) mark_b_teams: bool,
    /// The source file and the box lines (no list, a club too many, too few clubs, no stage).
    pub(crate) file: usize,
    pub(crate) lines: [u32; 4],
}

/// Builds section stage k of a divided league (the same body in GerRegional::create_south_stage and
/// PorSecondB::create_zone_stage, checked instruction by instruction).
///
/// The round table (virtual `comp_vtable::CREATE_SCHEDULE`(k, &rounds, &extra, 0)); the list (`exe::crt_malloc` of 4 ×
/// the count; none: the box at `lines[0]` and nothing else); the clubs before the national teams with a division and a
/// reserve division, the reserve division's id that of `section` and the division as in `SectionStage::division`, in
/// database order; a club past the count: the box at `lines[1]` and its division zeroed (the scan goes on). Fewer than
/// the count: the box at `lines[2]` and nothing else. Otherwise a League_Stage (`exe::crt_operator_new`(0xee);
/// League_Stage::League_Stage: this league, the count, the list, 2 legs, the competition, the round table and its
/// rounds, the win, draw and category bytes, the tie-breaks, the places, the year, stage k, the extra as its label, the
/// importance, 1, 0, the rule bits `league::LEAGUE_FLAGS`, −1, 0 and 2) into slot k; none: the box at `lines[3]`;
/// otherwise the list and the round table freed, the B teams marked (`SectionStage::mark_b_teams`: the rows whose club
/// is a B team, `exe::club_get_linked_b_team`(club, &flag, 1) not 0 with flag 0, get `league_table_row::STATUS` =
/// 0xfc) and `league::CURRENT_STAGE` = k. On the error paths the round table (and the list) are not freed (leaks of the
/// original).
pub(crate) unsafe fn divided_league_section_stage(this: usize, k: u8, section: usize, p: &SectionStage) {
    let l = League(this);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, k as u32, &mut rounds, &mut extra, 0);
    let list = exe::crt_malloc(4 * p.count as u32);
    if list == 0 {
        return show_error_at(p.file, p.lines[0]);
    }
    let mut n: i16 = 0;
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 - 2 * read_usize(G_NATION_COUNT) as i32 {
        let club = Club(read_usize(G_CLUB_TABLE) + i as usize * club::SIZE);
        let d = club.division().addr();
        let s = club.reserve_division().addr();
        let same_division = match p.division {
            Some(g) => d != 0 && read_usize(d) == read_usize(g),
            None => d == l.competition().addr(),
        };
        if d != 0 && s != 0 && read_usize(s) == read_usize(section) && same_division {
            if n >= p.count {
                show_error_at(p.file, p.lines[1]);
                write_usize(club.addr() + club::DIVISION, 0); // the original drops the club that does not fit
            } else {
                write_usize(list + 4 * n as usize, club.addr()); // rx10_4: the next club of the section
                n += 1;
            }
        }
        i += 1;
    }
    if n < p.count {
        return show_error_at(p.file, p.lines[2]);
    }
    let places_local: [u8; 4] = p.places.unwrap_or([0; 4]);
    let places = if p.places.is_some() { places_local.as_ptr() as usize } else { this + league::PROMOTED_COUNT };
    let e = exe::crt_operator_new(0xee);
    let s = if e != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(e, this, p.count as u16 as u32, list, 2, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, places, l.year() as u16 as u32, k as u32, extra as u16 as u32, l.importance() as u32, 1, 0,
            l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * k as usize, s);
    if s == 0 {
        return show_error_at(p.file, p.lines[3]);
    }
    exe::crt_free(list);
    exe::crt_free(table);
    if p.mark_b_teams {
        let stage = League(s);
        for row in 0..p.count as usize {
            let club = read_usize(stage.table() + row * league_table_row::SIZE);
            let mut flag = 0u32;
            if exe::club_get_linked_b_team(club, &mut flag, 1) != 0 && flag == 0 {
                write_u8(stage.table() + row * league_table_row::SIZE + league_table_row::STATUS, 0xfc);
            }
        }
    }
    l.set_current_stage(k as usize);
}

/// The section stage comparer: only the original (it builds the stage), then the plan: slot k holds a stage of the
/// count's clubs, all of the section, and it is the current stage.
pub(crate) unsafe fn compare_section_stage(name: &str, this: usize, k: u8, section: usize, p: &SectionStage, original: impl FnOnce()) {
    let l = League(this);
    original();
    let s = read_usize(l.stages() + 4 * k as usize);
    let ok = s != 0 && League(s).club_count() == p.count && l.current_stage() as i32 == k as i32
        && (0..p.count as usize).all(|r| {
            let c = Club(read_usize(League(s).table() + r * league_table_row::SIZE));
            c.reserve_division().addr() != 0 && read_usize(c.reserve_division().addr()) == read_usize(section)
        });
    SCOREBOARD.record(ok, || format!("{}({:#x}, {}): stage {:#x}, current {}", name, this, k, s, l.current_stage() as i32));
}

/// The season turnover of a divided league (the same body in GerRegional and PorSecondB, checked instruction by
/// instruction).
///
/// `league::SEASON_CLOSED` = 0; the table freed (`exe::league_free_table`(this, 0)); `league::ROUND_DATES` freed and
/// zeroed; with statistics, `exe::comp_stats_archive_season_and_reset`(stats, 1); with a current stage ≥ 0, the stages
/// 0..=current destroyed (virtual 0 with 1; the slot vector is kept); the year up by one and `league::CURRENT_STAGE` =
/// −1. Then the rules (virtual `comp_vtable::SET_UP_RULES`), the table, the order (`exe::league_sort_table`(this, 0))
/// and the fixtures (`exe::league_create_fixtures`), each with its box (`lines`) when it returns 0 (the copy returns 0;
/// the original the box's eax, which the caller does not read); then each section stage k, the predicted positions
/// (virtual `comp_vtable::SET_PREDICTED_POSITIONS`) and the referee renewal (`exe::officialsmanager_renew_officials`
/// ([`G_OFFICIALS_MANAGER`], the competition)), whose al it returns. Unlike the English and Brazilian turnovers, no board
/// expectations.
pub(crate) unsafe fn divided_league_turnover(this: usize, p: &DividedLeague, lines: [u32; 4]) -> u32 {
    let l = League(this);
    l.set_season_closed(0);
    exe::league_free_table(l, 0);
    let dates = l.round_dates();
    if dates != 0 {
        exe::crt_free(dates);
        l.set_round_dates(0);
    }
    let stats = l.comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    if (l.current_stage() as i32) >= 0 {
        let mut i = 0i32;
        loop {
            let f = read_usize(l.stages() + 4 * i as usize);
            if f != 0 {
                let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
                destroy(f, 1);
            }
            i += 1;
            if i > l.current_stage() as i32 {
                break;
            }
        }
    }
    l.set_year(l.year().wrapping_add(1));
    l.set_current_stage(0xffff_ffff);
    if bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(p.file, lines[0]);
        return 0;
    }
    let table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.create_table);
    if table(this) == 0 {
        show_error_at(p.file, lines[1]);
        return 0;
    }
    if exe::league_sort_table(l, 0) == 0 {
        show_error_at(p.file, lines[2]);
        return 0;
    }
    if exe::league_create_fixtures(l) == 0 {
        show_error_at(p.file, lines[3]);
        return 0;
    }
    let section: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(p.section_stage);
    for k in 0..p.sections {
        section(this, k as u32);
    }
    bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_PREDICTED_POSITIONS);
    exe::officialsmanager_renew_officials(read_usize(G_OFFICIALS_MANAGER), l.competition().addr()) as u32
}

/// The club array of a divided league (the same body in GerRegional and PorSecondB).
///
/// `*count` = `total` before the array (`exe::crt_malloc` of 4 × total; none: the box at `line`, `*count` = 0 and
/// nothing else); the main table's clubs first, then each of the `sections` stages' from index `league::CLUB_COUNT` (this
/// league's) + row. The rows of a section run to the stage's own count (`bound_by_stage`) or to this league's count.
/// With more than one section every stage starts at the same index (see PorSecondB::get_club_array: a defect of the
/// original).
pub(crate) unsafe fn divided_league_club_array(this: usize, out: *mut usize, count: *mut i16, total: i16, sections: usize, bound_by_stage: bool, file: usize, line: u32) {
    let l = League(this);
    *count = total;
    let a = exe::crt_malloc(4 * total as i32 as u32);
    *out = a;
    if a == 0 {
        show_error_at(file, line);
        *count = 0;
        return;
    }
    let mut i = 0i16;
    while i < l.club_count() {
        write_usize(a + 4 * i as usize, read_usize(l.table() + i as usize * league_table_row::SIZE));
        i += 1;
    }
    for k in 0..sections {
        let stage = League(read_usize(l.stages() + 4 * k));
        let mut r = 0i16;
        while r < if bound_by_stage { stage.club_count() } else { l.club_count() } {
            write_usize(a + 4 * (l.club_count() as i32 + r as i32) as usize, read_usize(stage.table() + r as usize * league_table_row::SIZE));
            r += 1;
        }
    }
}

/// The club array comparer: side by side (the copy into its own array, freed after): the count and every index the
/// routine writes must be equal.
pub(crate) unsafe fn compare_divided_league_club_array(name: &str, this: usize, out: *mut usize, count: *mut i16, written: usize, original: impl FnOnce(), copy: impl FnOnce(*mut usize, *mut i16)) {
    original();
    let (mut a, mut n) = (0usize, 0i16);
    copy(&mut a, &mut n);
    let ok = n == *count && (a == 0) == (*out == 0)
        && (a == 0 || (0..written.min(n.max(0) as usize)).all(|k| read_usize(a + 4 * k) == read_usize(*out + 4 * k)));
    if a != 0 {
        exe::crt_free(a);
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}): count original {} copy {}", name, this, *count, n));
}

/// The predicted positions of a divided league (the same body in GerRegional and PorSecondB).
///
/// No statistics (`league::COMP_STATS`): the box at `lines[0]`. The list (`exe::crt_malloc`(0x50), room for 20; none:
/// the box at `lines[1]`); for the main table and then each section stage: its clubs into the list, sorted by
/// reputation (`exe::crt_qsort` with 0x4b07d0), and row r's predicted position (Comp_Stats::set_club_final_position
/// `exe::comp_stats_set_club_final_position`(stats, club, place)) is r × `step` + 1 (a byte). Every section gets the
/// same places (1, 1 + step, ...), not interleaved ones (a defect of the original). The list is freed.
pub(crate) unsafe fn section_predicted_positions(this: usize, sections: i8, step: u8, file: usize, lines: [u32; 2]) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(file, lines[0]);
    }
    let list = exe::crt_malloc(0x50);
    if list == 0 {
        return show_error_at(file, lines[1]);
    }
    let mut k: i8 = -1;
    while k < sections {
        let s = if k == -1 { l } else { League(read_usize(l.stages() + 4 * k as usize)) };
        let mut r = 0i16;
        while r < s.club_count() {
            write_usize(list + 4 * r as usize, read_usize(s.table() + r as usize * league_table_row::SIZE));
            r += 1;
        }
        exe::crt_qsort(list, s.club_count() as i32 as u32, 4, 0x4b07d0usize);
        let mut r = 0i16;
        while r < s.club_count() {
            // simplification: the original pushes the place with stale high bytes; Comp_Stats reads the byte
            exe::comp_stats_set_club_final_position(l.comp_stats(), read_usize(list + 4 * r as usize), (r as u8).wrapping_mul(step).wrapping_add(1) as u32);
            r += 1;
        }
        k += 1;
    }
    exe::crt_free(list);
}

/// The predicted positions comparer: the original, then the copy over the same statistics; each club's place must
/// come out the same.
pub(crate) unsafe fn compare_section_predicted(name: &str, this: usize, sections: i8, original: impl FnOnce(), copy: impl FnOnce()) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return original();
    }
    let mut clubs: Vec<usize> = Vec::new();
    for k in -1..sections {
        let s = if k == -1 { l } else { League(read_usize(l.stages() + 4 * k as usize)) };
        clubs.extend((0..s.club_count().max(0) as usize).map(|r| read_usize(s.table() + r * league_table_row::SIZE)));
    }
    original();
    let a = state_league_positions(l.comp_stats(), &clubs);
    copy();
    let b = state_league_positions(l.comp_stats(), &clubs);
    SCOREBOARD.record(a == b, || format!("{}({:#x}): original {:?} copy {:?}", name, this, a, b));
}

/// The German Regionalliga: vtable 0x96b250, the German league discipline rules, one section stage (the South), its
/// set_up_rules 0x5dd9f0, create_table 0x5dd7f0, create_south_stage 0x5ddc50 and set_predicted_positions 0x5de130,
/// the boxes of ger_regional.cpp at lines 0x4a, 0x51, 0x58, 0x60 and 0x67.
pub(crate) const GER_REGIONAL: DividedLeague = DividedLeague { vtable: 0x96b250, discipline: discipline_rule::GERMANY_LEAGUE, sections: 1, set_up_rules: 0x5dd9f0,
    create_table: 0x5dd7f0, section_stage: 0x5ddc50, predicted: 0x5de130, file: 0x9cd488, lines: [0x4a, 0x51, 0x58, 0x60, 0x67] };

/// Rule: the German Regionalliga is a league of the game's year under the German league discipline rules, in two
/// sections (North in its own table, South as a stage); with nothing saved, its rules, North table, order,
/// statistics, fixtures, South stage and predicted positions are made.
///
/// `construct_divided_league` with `GER_REGIONAL`.
/// Original: `GerRegional::GerRegional` (0x5dcbd0, ger_regional.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ger_regional(this: usize, year: u32, record: usize) -> usize {
    covered!("rx10_4 new regionalliga");
    construct_divided_league(this, year, record, &GER_REGIONAL)
}

/// Comparer for `construct_ger_regional` (`compare_divided_league_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_ger_regional(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_GER_REGIONAL);
    compare_divided_league_ctor("construct_ger_regional", this, year, record, &GER_REGIONAL, || o(this, year, record))
}

/// The rule writes of the German Regionalliga (offset, size, value) for the year.
///
/// Two legs, 3 points a win and 1 a draw, category 2, national clubs, tie-breaks 1, 2 and 0, 2 promoted to the 2.
/// Bundesliga (`KEY_CLUB_COMP_GERMAN_SECOND_DIVISION` in `league::UPPER_DIVISION_ID`), no play-off, 4 relegated (5 in
/// 2000) with no league below (−1) and the rule bits `league::LEAGUE_FLAGS` = 0x42.
pub(crate) unsafe fn ger_regional_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 1), (0xc6, 1, 2), (0xc7, 1, 0), (0xbe, 1, 2), (0xbf, 1, 0), (0xc0, 1, 0)];
    v.push((0xc1, 1, if League(this).year() == 0x7d0 { 5 } else { 4 })); // rx10_4: four go down from each section (five in 2000)
    v.extend_from_slice(&[(0x1c, 4, read_usize(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION) as u32), (0x20, 4, 0xffff_ffff), (0xd9, 2, 0x42)]);
    v
}

/// Rule: the Regionalliga is played home and away, 3 points a win and 1 a draw; two go up from each section to the 2.
/// Bundesliga and four go down (five in 2000), with no league below.
///
/// The fields of `ger_regional_rules`, then the round table (virtual `comp_vtable::CREATE_SCHEDULE`(−1,
/// &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0)) in `league::ROUND_DATES` (`eng_prm_apply_league_rules`). Returns 1.
/// Original: `GerRegional::set_up_rules` (0x5dd9f0, ger_regional.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_regional_set_up_rules(this: usize) -> u32 {
    covered!("rx10_4 regionalliga rules");
    eng_prm_apply_league_rules(League(this), &ger_regional_rules(this))
}

/// Comparer for `ger_regional_set_up_rules`, as a dry run (`eng_prm_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_GER_REGIONAL_SET_UP_RULES);
    eng_prm_compare_league_rules("ger_regional_set_up_rules", League(this), ger_regional_rules(this), || o(this), || ger_regional_set_up_rules(this))
}

/// Rule: the Regionalliga North has 18 clubs (19 in 2000): the Regionalliga clubs of the North section, in database
/// order; a B team whose senior club is above cannot go up.
///
/// `league::CLUB_COUNT` = 18 (19 in 2000), `league::GAMES_PER_CLUB` = −1, then `fill_section_table` with the
/// Regionalliga (`KEY_CLUB_COMP_GERMAN_REGIONAL`) and the North section (0x9cf55c) in the reserve division, the B teams
/// marked, the boxes at lines 0x13b and 0x14c. No prize fund. Returns 1 when full.
/// Original: `GerRegional::create_table` (0x5dd7f0, ger_regional.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_regional_create_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(if l.year() == 0x7d0 { 0x13 } else { 0x12 }); // rx10_4: 18 in the North (19 in 2000)
    l.set_games_per_club(-1);
    covered!("rx10_4 regionalliga north table");
    fill_section_table(l, KEY_CLUB_COMP_GERMAN_REGIONAL, 0x9cf55c, true, 0x9cd488, [0x13b, 0x14c])
}

/// Comparer for `ger_regional_create_table`: only the original, with the plan (`compare_section_table`).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_GER_REGIONAL_CREATE_TABLE);
    compare_section_table("ger_regional_create_table", this, KEY_CLUB_COMP_GERMAN_REGIONAL, 0x9cf55c, || o(this))
}

// ---------- rx10_5: the German Regionalliga schedule, South stage and club array (ger_regional.cpp) ----------

/// Rule: the Regionalliga schedule: the North (stage −1) has 34 rounds from 30 July to 20 May, 38 in 2000 (four more
/// rounds, three of them midweek); the South (stage 0) has 34 rounds over the same season, with rounds 21 and 22 both
/// on 25 February (a defect of the original: two rounds on one day).
///
/// `GerRegional::create_schedule(stage, &rounds, &extra, &league)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage 1 or
/// above (signed byte): 0 with nothing written. Otherwise the round count is 38 for stage −1 in 2000 and 34 else;
/// league = 1 (if asked); the table (`exe::crt_malloc` of 0x41 × the count; none: the box at line 0xb1 and 0, with no
/// count nor extra written); stage −1: extra 0x453 and the dates of `REGIONAL_NORTH_ROUNDS` (the marked ones only in
/// the 38-round year), any other stage: extra 0x456 and the dates of `REGIONAL_SOUTH_ROUNDS`
/// (`exe::league_round_set_date`(t, i, day, month, years, weekday, code, year, 0), cdecl; the year a word); then the
/// count and, for every round, one empty match slot (`exe::league_round_set_match_slot`(t, i, 0, −1, −1, −1, 0)).
/// Returns the table. (One of the 2000 rounds, 10 June, sits between 4 and 11 February: [inference] a typo for 10
/// February; the year never comes back in a career.)
/// Original: `GerRegional::create_schedule` (0x5dcef0, ger_regional.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ger_regional_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    if stage as u8 as i8 >= 1 {
        return 0;
    }
    let main = stage as u8 == 0xff;
    let n: i16 = if l.year() == 0x7d0 && main { 0x26 } else { 0x22 };
    if !league.is_null() {
        *league = 1;
    }
    let t = exe::crt_malloc((n as i32 as u32).wrapping_mul(0x41));
    if t == 0 {
        show_error_at(0x9cd488, 0xb1);
        return 0;
    }
    let year = l.year() as u16 as u32;
    let mut i = 0i32;
    let mut date = |r: (i8, i8, i8, i8, i8)| {
        exe::league_round_set_date(t, i, r.0 as i32, r.1 as i32, r.2 as i32, r.3 as i32, r.4 as i32, year, 0);
        i += 1;
    };
    if main {
        *extra = 0x453;
        covered!("rx10_5 regionalliga north calendar");
        for &(d, m, y, w, c, only_38) in REGIONAL_NORTH_ROUNDS.iter() {
            if !only_38 || n == 0x26 {
                date((d, m, y, w, c));
            }
        }
    } else {
        *extra = 0x456;
        covered!("rx10_5 regionalliga south calendar");
        for &r in REGIONAL_SOUTH_ROUNDS.iter() {
            date(r);
        }
    }
    *rounds = n;
    for k in 0..n as i32 {
        exe::league_round_set_match_slot(t, k, 0, -1, -1, -1, 0);
    }
    t
}

/// The schedule comparer of a league whose every stage is a league table: side by side (the original, then the copy
/// into its own outputs and table, freed after): the outputs, the error flag and the bytes each round writes must be
/// equal.
pub(crate) unsafe fn compare_section_schedule(name: &str, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32,
                       original: impl FnOnce() -> usize, copy: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let (mut r2, mut e2, mut l2) = (0i16, 0i16, 0i32);
    let reg = [(0xb67a34usize, 4usize)];
    let pl2 = if league.is_null() { core::ptr::null_mut() } else { &mut l2 as *mut i32 };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&reg, original, || copy(&mut r2, &mut e2, pl2));
    let outs = (a == 0 && b == 0) || (*rounds == r2 && *extra == e2 && (league.is_null() || *league == l2));
    let table = if a != 0 && b != 0 {
        let n = *rounds as usize;
        written_league_round_bytes(a, a, n) == written_league_round_bytes(b, a, n)
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("{}(stage {}): outs {} table {}", name, stage as u8 as i8, outs, table));
    a
}

/// Comparer for `ger_regional_create_schedule` (`compare_section_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_GER_REGIONAL_CREATE_SCHEDULE);
    compare_section_schedule("ger_regional_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ger_regional_create_schedule(this, stage, r, e, l))
}

/// The Regionalliga South stage: 18 clubs whose division is this league, fixed places (2 up, 0, 0, 4 down), the B
/// teams marked, the boxes of ger_regional.cpp at lines 0x1f2, 0x203, 0x210 and 0x21b.
pub(crate) const REGIONAL_SOUTH: SectionStage = SectionStage { count: 0x12, division: None, places: Some([2, 0, 0, 4]), mark_b_teams: true, file: 0x9cd488,
    lines: [0x1f2, 0x203, 0x210, 0x21b] };

/// Rule: the Regionalliga South is a stage of its own: the 18 Regionalliga clubs of the South section, home and away,
/// two going up and four down; a B team whose senior club is above cannot go up.
///
/// `divided_league_section_stage` with `REGIONAL_SOUTH` and the South section (0x9cf560): the division compared with this
/// league's record as a pointer, the places from a local [2, 0, 0, 4] (not `league::PROMOTED_COUNT`).
/// Original: `GerRegional::create_south_stage` (0x5ddc50, ger_regional.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ger_regional_create_south_stage(this: usize, k: u32) {
    covered!("rx10_5 regionalliga south stage");
    divided_league_section_stage(this, k as u8, 0x9cf560, &REGIONAL_SOUTH)
}

/// Comparer for `ger_regional_create_south_stage`: only the original, with the plan (`compare_section_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_create_south_stage(this: usize, k: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_GER_REGIONAL_CREATE_SOUTH_STAGE);
    compare_section_stage("ger_regional_create_south_stage", this, k as u8, 0x9cf560, &REGIONAL_SOUTH, || o(this, k))
}

/// Rule: the Regionalliga's clubs are the North table's followed by the South stage's: 36 (37 in 2000).
///
/// `divided_league_club_array` with 36 + (the year is 2000), one section bounded by the stage's own count and the box
/// at line 0x24e.
/// Original: `GerRegional::get_club_array` (0x5ddff0, ger_regional.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn ger_regional_get_club_array(this: usize, out: *mut usize, count: *mut i16) {
    covered!("rx10_5 regionalliga clubs");
    divided_league_club_array(this, out, count, 0x24 + (League(this).year() == 0x7d0) as i16, 1, true, 0x9cd488, 0x24e)
}

/// Comparer for `ger_regional_get_club_array`: side by side (`compare_divided_league_club_array`, all the entries).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_get_club_array(this: usize, out: *mut usize, count: *mut i16) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut usize, *mut i16)>(IDX_GER_REGIONAL_GET_CLUB_ARRAY);
    compare_divided_league_club_array("ger_regional_get_club_array", this, out, count, 0x25, || o(this, out, count), |a, n| ger_regional_get_club_array(this, a, n))
}

/// The Regionalliga North (stage −1): the 38 rounds of 2000; those marked true are left out in the other years (34 rounds).
pub(crate) const REGIONAL_NORTH_ROUNDS: [(i8, i8, i8, i8, i8, bool); 38] = [
    (30, 6, 0, 6, 1, false), // 0: 30 Jul
    (6, 7, 0, 6, 1, false), // 1: 6 Aug
    (13, 7, 0, 6, 1, false), // 2: 13 Aug
    (20, 7, 0, 6, 1, false), // 3: 20 Aug
    (23, 7, 0, 2, 2, true), // 4: 23 Aug
    (3, 8, 0, 6, 1, false), // 5: 3 Sep
    (10, 8, 0, 6, 1, false), // 6: 10 Sep
    (17, 8, 0, 6, 1, false), // 7: 17 Sep
    (24, 8, 0, 6, 1, false), // 8: 24 Sep
    (1, 9, 0, 6, 1, false), // 9: 1 Oct
    (8, 9, 0, 6, 1, false), // 10: 8 Oct
    (15, 9, 0, 6, 1, false), // 11: 15 Oct
    (18, 9, 0, 2, 2, false), // 12: 18 Oct
    (22, 9, 0, 6, 1, false), // 13: 22 Oct
    (29, 9, 0, 6, 1, false), // 14: 29 Oct
    (5, 10, 0, 6, 1, false), // 15: 5 Nov
    (12, 10, 0, 6, 1, false), // 16: 12 Nov
    (19, 10, 0, 6, 1, false), // 17: 19 Nov
    (26, 10, 0, 6, 1, false), // 18: 26 Nov
    (3, 11, 0, 6, 1, false), // 19: 3 Dec
    (10, 11, 0, 6, 1, false), // 20: 10 Dec
    (28, 0, 1, 6, 1, false), // 21: 28 Jan (+1 year)
    (4, 1, 1, 6, 1, false), // 22: 4 Feb (+1 year)
    (10, 5, 1, 6, 1, true), // 23: 10 Jun (+1 year)
    (11, 1, 1, 6, 1, false), // 24: 11 Feb (+1 year)
    (14, 1, 1, 2, 2, false), // 25: 14 Feb (+1 year)
    (18, 1, 1, 6, 1, false), // 26: 18 Feb (+1 year)
    (25, 1, 1, 6, 1, false), // 27: 25 Feb (+1 year)
    (4, 2, 1, 6, 1, true), // 28: 4 Mar (+1 year)
    (11, 2, 1, 6, 1, false), // 29: 11 Mar (+1 year)
    (18, 2, 1, 6, 1, false), // 30: 18 Mar (+1 year)
    (1, 3, 1, 6, 1, false), // 31: 1 Apr (+1 year)
    (8, 3, 1, 6, 1, false), // 32: 8 Apr (+1 year)
    (16, 3, 1, 0, 2, true), // 33: 16 Apr (+1 year)
    (22, 3, 1, 6, 1, false), // 34: 22 Apr (+1 year)
    (6, 4, 1, 6, 1, false), // 35: 6 May (+1 year)
    (13, 4, 1, 6, 1, false), // 36: 13 May (+1 year)
    (20, 4, 1, 6, 1, false), // 37: 20 May (+1 year)
];

/// The Regionalliga South (stage 0 and any other below 1): 34 rounds.
pub(crate) const REGIONAL_SOUTH_ROUNDS: [(i8, i8, i8, i8, i8); 34] = [
    (30, 6, 0, 6, 1), // 0: 30 Jul
    (6, 7, 0, 6, 1), // 1: 6 Aug
    (13, 7, 0, 6, 1), // 2: 13 Aug
    (20, 7, 0, 6, 1), // 3: 20 Aug
    (27, 7, 0, 6, 1), // 4: 27 Aug
    (3, 8, 0, 6, 1), // 5: 3 Sep
    (10, 8, 0, 6, 1), // 6: 10 Sep
    (17, 8, 0, 6, 1), // 7: 17 Sep
    (24, 8, 0, 6, 1), // 8: 24 Sep
    (1, 9, 0, 6, 1), // 9: 1 Oct
    (8, 9, 0, 6, 1), // 10: 8 Oct
    (15, 9, 0, 6, 1), // 11: 15 Oct
    (22, 9, 0, 6, 1), // 12: 22 Oct
    (25, 9, 0, 6, 1), // 13: 25 Oct
    (29, 9, 0, 6, 1), // 14: 29 Oct
    (5, 10, 0, 6, 1), // 15: 5 Nov
    (12, 10, 0, 6, 1), // 16: 12 Nov
    (19, 10, 0, 6, 1), // 17: 19 Nov
    (26, 10, 0, 6, 1), // 18: 26 Nov
    (3, 11, 0, 6, 1), // 19: 3 Dec
    (10, 11, 0, 6, 1), // 20: 10 Dec
    (25, 1, 1, 6, 1), // 21: 25 Feb (+1 year)
    (25, 1, 1, 6, 1), // 22: 25 Feb (+1 year)
    (4, 2, 1, 6, 1), // 23: 4 Mar (+1 year)
    (11, 2, 1, 6, 1), // 24: 11 Mar (+1 year)
    (18, 2, 1, 6, 1), // 25: 18 Mar (+1 year)
    (1, 3, 1, 6, 1), // 26: 1 Apr (+1 year)
    (8, 3, 1, 6, 1), // 27: 8 Apr (+1 year)
    (15, 3, 1, 6, 1), // 28: 15 Apr (+1 year)
    (22, 3, 1, 6, 1), // 29: 22 Apr (+1 year)
    (29, 3, 1, 6, 1), // 30: 29 Apr (+1 year)
    (6, 4, 1, 6, 1), // 31: 6 May (+1 year)
    (13, 4, 1, 6, 1), // 32: 13 May (+1 year)
    (20, 4, 1, 6, 1), // 33: 20 May (+1 year)
];

// ---------- rx10_6: the German Regionalliga predicted positions and season turnover (ger_regional.cpp) ----------

/// Rule: the Regionalliga's predicted positions: each section's clubs by reputation, the best first, placed 1, 3, 5,
/// ... (both sections get the same odd places).
///
/// `section_predicted_positions` with one section stage, step 2 and the boxes of ger_regional.cpp at lines 0x275 (no
/// statistics) and 0x27d (no memory).
/// Original: `GerRegional::set_predicted_positions` (0x5de130, ger_regional.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_regional_set_predicted_positions(this: usize) {
    covered!("rx10_6 regionalliga predicted");
    section_predicted_positions(this, 1, 2, 0x9cd488, [0x275, 0x27d]) // rx10_6: the odd places
}

/// Comparer for `ger_regional_set_predicted_positions`: the original, then the copy (`compare_section_predicted`).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_GER_REGIONAL_SET_PREDICTED_POSITIONS);
    compare_section_predicted("ger_regional_set_predicted_positions", this, 1, || o(this), || ger_regional_set_predicted_positions(this))
}

/// Rule: at the season turn the Regionalliga archives the season, clears the North table, the dates and the South
/// stage, moves the year on and rebuilds the rules, the North table, the order, the fixtures and the South stage;
/// then the predicted positions and the referee renewal.
///
/// `divided_league_turnover` with `GER_REGIONAL` and the boxes of ger_regional.cpp at lines 0x1b2, 0x1b9, 0x1c0 and
/// 0x1c6.
/// Original: `GerRegional::start_new_season` (0x5dda90, ger_regional.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_regional_start_new_season(this: usize) -> u32 {
    covered!("rx10_6 regionalliga turnover");
    divided_league_turnover(this, &GER_REGIONAL, [0x1b2, 0x1b9, 0x1c0, 0x1c6])
}

/// Comparer for `ger_regional_start_new_season`: only the original (it frees and rebuilds the league); the year must
/// go up by one (`compare_state_league_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_ger_regional_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_GER_REGIONAL_START_NEW_SEASON);
    compare_state_league_new_season("ger_regional_start_new_season", League(this), || o(this))
}
