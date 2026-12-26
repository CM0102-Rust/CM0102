use super::*;

/// Rule: the Belgian Third Division turnover (called by the First Division's, after the Third Division was regrouped):
/// the season reopened, last season's stages destroyed, the next year; the rules, the table, the order and the
/// fixtures rebuilt; the group B stage built again; the predicted positions and the officials (no board expectations).
///
/// `league::SEASON_CLOSED` = 0; League::free_table (`exe::league_free_table`(0)); the round dates freed and cleared;
/// with statistics, `exe::comp_stats_archive_season_and_reset`(1); with a current stage ≥ 0, the stages 0..=current
/// (re-read on each step) destroyed by their virtual 0 with 1; the year + 1 and the current stage −1. Then, each with
/// the box of bel_third.cpp (0x989d04) at its line and 0 returned when it returns 0, in this order (the order and the
/// fixtures swapped against the other leagues): the rules (virtual `comp_vtable::SET_UP_RULES`, 0x29e),
/// BelThird::fill_league_table (0x4224e0, thiscall, ret 0; 0x2a5), League::sort_table (`exe::league_sort_table`(0),
/// 0x2ac) and League::create_fixtures (0x2b2). Then BelThird::create_group_b_stage (0x422970, thiscall, ret 0), the
/// predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`) and OfficialsManager::renew_officials on
/// `G_OFFICIALS_MANAGER` with the record, whose eax is returned.
/// Original: `BelThird::start_new_season` (0x4227b0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    let l = this.round_dates();
    if l != 0 {
        exe::crt_free(l);
        this.set_round_dates(0);
    }
    let stats = this.comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    if (this.current_stage() as i32) >= 0 {
        let mut i = 0i32;
        loop {
            let f = read_usize(this.stages() + 4 * i as usize);
            if f != 0 {
                let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f)));
                destroy(f, 1);
            }
            i += 1;
            if i > this.current_stage() as i32 {
                break;
            }
        }
    }
    this.set_year(this.year().wrapping_add(1));
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    let file = 0x989d04;
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(file, 0x29e);
        return 0;
    }
    if exe::belthird_fill_league_table(this) == 0 {
        show_error_at(file, 0x2a5);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(file, 0x2ac);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(file, 0x2b2);
        return 0;
    }
    covered!("mwc_19 belgian third division turnover");
    exe::belthird_create_group_b_stage(this);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    exe::officialsmanager_renew_officials(read_usize(G_OFFICIALS_MANAGER), this.competition().addr()) as u32
}

/// Comparer for `bel_third_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_THIRD_START_NEW_SEASON);
    compare_state_league_new_season("bel_third_start_new_season", League(this), || o(this))
}

/// The schedule of the Belgian Third Division (`create_schedule(stage, &rounds, &extra, &is_league)`):
/// - stages below 1 (the two groups, −1 and 0): is_league (if asked) = 1, 30 rounds, extra 0x41f for stage −1 and
///   0x420 otherwise; the table (`exe::crt_malloc` of 30 × 0x41; out of memory, the box at line 0xb8 and 0) with
///   `BEL_THIRD_LEAGUE_ROUNDS` (the year as the word +0x40);
/// - stages 7, 8 and 9 (the final and the two promotion play-offs): is_league = 0, the round count, the extra id (0,
///   0x458, 0x452); the table of 0x68-byte rounds (out of memory, the box at line 0x14a, 0x172 or 0x1c0 and 0) with the
///   cup rounds (`eng_cc_cup_write_cup_round`, the year sign-extended);
/// - other stages: 0, nothing written.
/// Original: `BelThird::create_schedule` (0x421a00, bel_third.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn bel_third_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let stage = stage as u8 as i8;
    let file = 0x989d04; // bel_third.cpp
    if stage < 1 {
        if !league.is_null() {
            *league = 1;
        }
        *rounds = 30;
        *extra = 0x41f + (stage != -1) as i16;
        let t = exe::crt_malloc(30 * 0x41);
        if t == 0 {
            show_error_at(file, 0xb8);
            return 0;
        }
        covered!("sbD_5 belgian third division league schedule");
        spa_second_set_league_rounds(t, (this.year() as u16) as u32, 0, &BEL_THIRD_LEAGUE_ROUNDS);
        return t;
    }
    let Some((table, id, row)) = bel_third_play_off_stage(stage) else {
        return 0;
    };
    if !league.is_null() {
        *league = 0;
    }
    *rounds = table.len() as i16;
    *extra = id;
    let t = exe::crt_malloc(table.len() as u32 * 0x68);
    if t == 0 {
        show_error_at(file, row);
        return 0;
    }
    covered!("sbD_5 belgian third division play-off schedule");
    let year = this.year() as i32 as u32;
    for (i, r) in table.iter().enumerate() {
        eng_cc_cup_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// Comparer for `bel_third_create_schedule`: side by side from the same [0xb67a34], the outputs and the written bytes
/// of both tables (`compare_stage_schedule`: the league rounds or the cup rounds by the stage); the copy's table freed.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_BEL_THIRD_CREATE_SCHEDULE);
    let f = stage as u8 as i8;
    let plan = if f < 1 {
        BraChampCupStagePlan::Grupos(&[], 0, 0, "")
    } else if let Some((table, ..)) = bel_third_play_off_stage(f) {
        BraChampCupStagePlan::Mata(table, &[], 0, "")
    } else {
        BraChampCupStagePlan::Nada
    };
    compare_stage_schedule("bel_third_create_schedule", stage, plan, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| bel_third_create_schedule(this, stage, r, e, l))
}

/// Adds a Belgian Third Division result: always to the league table (League::add_result `exe::league_add_result`,
/// called directly); a group game (`fixture::STAGE_INDEX` 0xff for group A, 0 for group B) also counts in the table of
/// its group's period: the period of its round (`bel_third_round_period`), the stage found or created by
/// BelThird::find_or_create_period_stage (0x422cf0, through its detour) with the fixture's round prefix, the fixture's
/// stage index set to it meanwhile, and the result added there through the stage's virtual `comp_vtable::ADD_RESULT`
/// with the statistics (`league::COMP_STATS`) set aside, so the period tables write no statistics. Returns 1.
/// Original: `BelThird::add_result` (0x422c50, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_third_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let l = League(this);
    let f = Fixture(fixture);
    exe::league_add_result(this, fixture, arg);
    let stage = f.stage_index();
    if stage != 0xff && stage != 0 {
        return 1;
    }
    covered!("cx09_8 belgian third division period result");
    let period = bel_third_round_period(f.round_number());
    f.set_stage_index(exe::belthird_find_or_create_period_stage(this, period as u32, f.round_prefix() as u16 as u32, 1) as u8);
    let stats = l.comp_stats();
    l.set_comp_stats(0);
    let s = read_usize(l.stages() + 4 * (f.stage_index() as i8 as isize as usize));
    let add: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(s) + comp_vtable::ADD_RESULT));
    add(s, fixture, arg);
    l.set_comp_stats(stats);
    f.set_stage_index(stage);
    1
}

/// Returns the stage index of a group's period table (`bel_third_period_label` of the round prefix and the period),
/// searched among stages 1 to the current one; when missing, -2 unless `create`. To create it: a list of
/// `league::CLUB_COUNT` club pointers (malloc; none: the bel_third.cpp box of line 0x378 and -2) with the clubs of the
/// group's table in row order (group A: this league's table; group B: stage 0's), `league::CURRENT_STAGE` + 1, and a
/// League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100: this league, this league's club
/// count, the list, 1 leg, the competition, no round table and 0 rounds, the win, draw and category bytes, the
/// tie-breaks, the places (0, 1, 0, 0), the year, the new current stage, the label, importance 0, 1, 0, rule bits 2, 10,
/// prize fund 0 and prize mode 2) into that slot (0 without memory); the list freed; stages 1 to the current one sorted
/// by group and period (qsort with BelThird's stage order 0x424380) and each one's `league::STAGE_INDEX` set to its
/// slot; then the search again (without creating).
/// Original: `BelThird::find_or_create_period_stage` (0x422cf0, bel_third.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn bel_third_find_or_create_period_stage(this: usize, period: u32, prefix: u32, create: u32) -> i8 {
    let this = League(this);
    let l = this;
    let label = bel_third_period_label(prefix as u16, period as u8);
    if let Some(i) = bel_third_period_stage(l, label) {
        return i;
    }
    if create == 0 {
        return BEL_THIRD_NO_STAGE;
    }
    let clubs = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if clubs == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x378);
        return BEL_THIRD_NO_STAGE;
    }
    covered!("cx09_8 belgian third division period stage");
    let group = if prefix as u16 == BEL_THIRD_GROUP_A_PREFIX { l } else { League(read_usize(l.stages())) };
    let mut k: i16 = 0;
    while k < group.club_count() {
        write_usize(clubs + 4 * k as usize, LeagueTableRow(group.table() + k as usize * league_table_row::SIZE).club() as usize);
        k += 1;
    }
    l.set_current_stage((l.current_stage() as i32 + 1) as usize);
    let places: [u8; 4] = [0, 1, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), l.club_count() as u16 as u32, clubs, 1, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, l.year() as u16 as u32, l.current_stage() as u8 as u32,
            label as u32, 0, 1, 0, 2, 0xa, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * l.current_stage(), s);
    exe::crt_free(clubs);
    exe::crt_qsort(l.stages() + 4, l.current_stage() as u32, 4, 0x424380usize);
    let mut i: i16 = 1;
    while (i as i32) <= l.current_stage() as i32 {
        League(read_usize(l.stages() + 4 * i as usize)).set_stage_index(i as u8);
        i += 1;
    }
    bel_third_find_or_create_period_stage(this.addr(), period, prefix, 0)
}

/// The qsort order of the Belgian Third Division's period stages: by group (0x41f before 0x420), then by period; both
/// differences signed. A stage that is not a period stage takes the second argument's pointer value as its key
/// (a defect of the original, harmless: only period stages are sorted).
/// Original: `bel_third_compare_period_stages` (0x424380, bel_third.cpp, cdecl).
pub(crate) unsafe extern "C" fn bel_third_compare_period_stages(a: *const usize, b: *const usize) -> i32 {
    let (ga, pa) = bel_third_stage_order_key(League(*a).stage_id() as u16, b as u32);
    let (gb, pb) = bel_third_stage_order_key(League(*b).stage_id() as u16, b as u32);
    if ga != gb {
        return ga as i16 as i32 - gb as i16 as i32;
    }
    pa as i32 - pb as i32
}

/// Comparer for `bel_third_add_result`: only the original (it adds the result to the tables); afterwards it must return
/// 1 with the fixture's stage index and the statistics as they were.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let (l, f) = (League(this), Fixture(fixture));
    let (stage, stats) = (f.stage_index(), l.comp_stats());
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_BEL_THIRD_ADD_RESULT)(this, fixture, arg);
    SCOREBOARD.record(r == 1 && f.stage_index() == stage && l.comp_stats() == stats, || format!("bel_third_add_result({:#x}, {:#x}): returned {}, stage {:#x} -> {:#x}, stats {:#x} -> {:#x}", this, fixture, r, stage, f.stage_index(), stats, l.comp_stats()));
    r
}

/// Comparer for `bel_third_find_or_create_period_stage`: only the original (it may create the stage); the answer must
/// be what the copy's search finds afterwards (with `create`, a stage must exist).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_find_or_create_period_stage(this: usize, period: u32, prefix: u32, create: u32) -> i8 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32) -> i8>(IDX_BEL_THIRD_FIND_OR_CREATE_PERIOD_STAGE)(this, period, prefix, create);
    let found = bel_third_period_stage(League(this), bel_third_period_label(prefix as u16, period as u8)).unwrap_or(BEL_THIRD_NO_STAGE);
    SCOREBOARD.record(r == found && (create == 0 || r != BEL_THIRD_NO_STAGE), || format!("bel_third_find_or_create_period_stage({:#x}, {}, {:#x}, {}): original {} copy {}", this, period as u8, prefix as u16, create, r, found));
    r
}

/// Updates the Belgian Third Division tables (League::update_positions_and_status 0x684cd0, through its detour), then
/// for group A (this league) and group B (stage 0): the next period still open (the group's first flag of
/// `BEL_THIRD_PERIOD_WON` at 0; all three set: nothing more for either group, a defect of the original: group B is not
/// looked at once group A has its three winners); its stage (BelThird::find_or_create_period_stage 0x422cf0 with the
/// group's `league::STAGE_ID`, without creating; none: the next group); when that period table's first row has status
/// 1 (decided), its club: each row of the group table with that club and status 0xff gets status 1, the period winner
/// news (BelThird::add_period_winner_news 0x4242e0) and its progress (virtual `comp_vtable::SET_CLUB_PROGRESS` with the
/// league's `league::STAGE_INDEX`, 2, 2 and 7); then the group's first open flag becomes 1.
/// Original: `BelThird::update_positions_and_status` (0x422f70, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_update_positions_and_status(this: usize) {
    let l = League(this);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_LEAGUE_UPDATE_POSITIONS_AND_STATUS); // League::update_positions_and_status
    base(this);
    let news: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(FN_BELTHIRD_ADD_PERIOD_WINNER_NEWS);
    for g in 0..2usize {
        let group = if g == 0 { l } else { League(read_usize(l.stages())) };
        let Some(period) = BEL_THIRD_PERIOD_WON.iter().position(|&f| read_u8(this + f + g) == 0) else {
            return;
        };
        let period = period as u32 + 1;
        let i = exe::belthird_find_or_create_period_stage(this, period, group.stage_id() as u16 as u32, 0);
        if i == -2 {
            continue;
        }
        let table = League(read_usize(l.stages() + 4 * i as isize as usize)).table();
        if LeagueTableRow(table).status() != 1 {
            continue;
        }
        let leader = LeagueTableRow(table).club() as usize;
        let mut k: i32 = 0;
        while k < group.club_count() as i32 {
            let row = LeagueTableRow(group.table() + k as usize * league_table_row::SIZE);
            if row.club() as usize == leader && row.status() == 0xff {
                covered!("cx09_9 belgian third division period winner");
                row.set_status(1);
                news(this, row.club() as usize, period);
                let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_CLUB_PROGRESS));
                progress(this, row.club() as usize, l.stage_index() as u32, 2, 2, 7);
            }
            k += 1;
        }
        let open = BEL_THIRD_PERIOD_WON.iter().position(|&f| read_u8(this + f + g) == 0).unwrap_or(2);
        write_u8(this + BEL_THIRD_PERIOD_WON[open] + g, 1);
    }
}

/// Sends the news of a Belgian Third Division period winner: a local NewsItem (`exe::new_newsitem`(0x11, 0)) with the
/// club's id (slot 0), the period (slot 1, its signed byte) and the competition's id (slot 2), sent to the managers of
/// the division (`exe::news_send_to_division_managers` on `G_NEWS`, with the competition record). The same body as
/// BelSecond's period winner news.
/// Original: `BelThird::add_period_winner_news` (0x4242e0, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_third_add_period_winner_news(this: usize, club: usize, period: u32) {
    let comp = League(this).competition().addr();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x11, 0);
    exe::newsitem_set_slot(n, 0, read_u32(club));
    exe::newsitem_set_slot(n, 1, period as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 2, read_u32(comp));
    covered!("cx09_9 belgian third division period news");
    exe::news_send_to_division_managers(read_usize(G_NEWS), n, comp);
}

/// Stores a club's three progress codes in its Comp_Stats entry (`exe::comp_stats_find_club_entry`, unchecked): in the
/// league and group stages (the stage as a signed byte below 2, the league's 0xff included) each code becomes
/// 3 × code − 2 (byte arithmetic), elsewhere as they come; into `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION`
/// and `WORST_POSITION`.
/// Original: `BelThird::set_club_progress` (0x4241b0, bel_third.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn bel_third_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 2 {
        covered!("cx09_9 belgian third division league progress");
        (c, b, w) = (c.wrapping_mul(3).wrapping_sub(2), b.wrapping_mul(3).wrapping_sub(2), w.wrapping_mul(3).wrapping_sub(2));
    }
    write_progress_codes(e, c, b, w);
}

/// Comparer for `bel_third_update_positions_and_status`: only the original (it updates the tables and sends news).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_update_positions_and_status(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_UPDATE_POSITIONS_AND_STATUS)(this)
}

/// Comparer for `bel_third_add_period_winner_news`: only the original (it sends the news).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_add_period_winner_news(this: usize, club: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_BEL_THIRD_ADD_PERIOD_WINNER_NEWS)(this, club, period)
}

/// Comparer for `bel_third_set_club_progress`: side by side on the 3 bytes (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_BEL_THIRD_SET_CLUB_PROGRESS);
    compare_group_championship_progress("bel_third_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || bel_third_set_club_progress(this, club, stage, current, best, worst));
}

/// Updates the staff records by a club's outcome in the Belgian Third Division (`bel_third_status_plan`): the row
/// status first, then the record on the Staff_Records object (`G_STAFF_RECORDS`, with this competition): promotion
/// weighs 0x64; the qualified record is (0, 0x458, 0x2d). Returns the plan's value.
/// Original: `BelThird::update_staff_records_for_status` (0x4230d0, bel_third.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn bel_third_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> i32 {
    let l = League(this);
    let p = bel_third_status_plan(l, club, status as u8, stage as u8);
    if let Some(s) = p.status {
        LeagueTableRow(p.row).set_status(s);
    }
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match p.record {
        BelThirdRecord::None => {}
        BelThirdRecord::Promotion => {
            covered!("cx09_10 belgian third division promotion record");
            exe::staff_records_add_promotion_record(records, club, comp, 0x64);
        }
        BelThirdRecord::Qualified => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0, 0x458, 0x2d),
        // (in the promotion play-off it is a Second Division club that goes down: the original names this league, 0x4231ea)
        BelThirdRecord::Relegation => exe::staff_records_add_relegation_record(records, club, Club(club).division().addr()),
        BelThirdRecord::Champions => {
            covered!("cx09_10 belgian third division title decider");
            exe::staff_records_add_league_champions_record(records, club, comp);
        }
    }
    p.result
}

/// Moves the Belgian Third Division to its next stage: past the last stage (`league::CURRENT_STAGE` at or past
/// `league::STAGE_COUNT` − 1) the bel_third.cpp box of line 0x567; otherwise once the Second Division (the object of
/// [`KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION`]) is complete (its virtual `comp_vtable::CHECK_COMPLETE` with 0 and 1, the
/// low byte) the current stage goes up by one, and on reaching 7 the title decider (0x423710), the promotion play-off
/// (0x423880) and the relegation play-off (0x423ba0) are built, through their detours.
/// Original: `BelThird::advance_stage` (0x423640, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_advance_stage(this: usize) {
    let l = League(this);
    if l.current_stage() as i32 >= l.stage_count() as i32 - 1 {
        return show_error_at(BEL_THIRD_SOURCE, 0x567);
    }
    let second = comp_object_of_key(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION);
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(second) + comp_vtable::CHECK_COMPLETE));
    if complete(second, 0, 1) == 0 {
        return;
    }
    l.set_current_stage((l.current_stage() as i32 + 1) as usize);
    if l.current_stage() as i32 == 7 {
        covered!("cx09_10 belgian third division play-offs");
        for build in [0x423710usize, 0x423880, 0x423ba0] {
            let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(build);
            f(this);
        }
    }
}

/// Builds the Belgian Third Division title decider: the leaders of group A (this league's first table row) and group B
/// (stage 0's), the round table through virtual `comp_vtable::CREATE_SCHEDULE` (7, &rounds, &extra, 0) and a Cup_Stage
/// (`exe::crt_operator_new`(0xb2); Cup_Stage::Cup_Stage 0x522e00: this league, 2 clubs, the pair, the rounds (word),
/// the competition, the table, the year, stage 7, 1, the extra (word), 0x14, 1, 0, 0, 0) into stage slot 7. Without a
/// stage: the box of line 0x59a and nothing else (the round table is not freed: a leak of the original). With one:
/// Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)), the round table freed and `league::CURRENT_STAGE` = 7.
/// Original: `BelThird::create_title_decider_stage` (0x423710, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_title_decider_stage(this: usize) {
    let l = League(this);
    let pair = [LeagueTableRow(l.table()).club() as usize, LeagueTableRow(League(read_usize(l.stages())).table()).club() as usize];
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 7, &mut rounds, &mut extra, 0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        construct(p, this, 2, pair.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 7, 1,
                  extra as u16 as u32, 0x14, 1, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 7, stage);
    if stage == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x59a);
    }
    covered!("cx09_10 belgian third division title decider stage");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(7);
}

/// Comparer for `bel_third_update_staff_records_for_status`: only the original (it adds the records); the copy's plan,
/// made before, must give the same return and the same row status.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> i32 {
    let p = bel_third_status_plan(League(this), club, status as u8, stage as u8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> i32>(IDX_BEL_THIRD_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    let row_ok = p.status.map_or(true, |s| LeagueTableRow(p.row).status() == s);
    SCOREBOARD.record(r == p.result && row_ok, || format!("bel_third_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} {:?} row {:#x} status {:?}", this, club, status as u8, stage as u8, r, p.result, p.record, p.row, p.status));
    r
}

/// Comparer for `bel_third_advance_stage`: only the original (it builds the play-offs).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_advance_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_ADVANCE_STAGE)(this)
}

/// Comparer for `bel_third_create_title_decider_stage`: only the original (it builds the stage); afterwards stage 7
/// must exist and be the current one, with the two group leaders.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_title_decider_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_TITLE_DECIDER_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 7);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 7, || format!("bel_third_create_title_decider_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Builds the Belgian Third Division promotion play-off: each group topped up to three play-off clubs
/// (`bel_third_top_up_playoff_clubs`, group A then group B); a list of seven: group A's first three clubs with status
/// 1 (table order) in slots 0, 2 and 4, group B's in slots 5, 3 and 1, and in slot 6 the club in 16th place of the
/// division above (the object of `league::UPPER_DIVISION_ID`; its table row 15); the round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (8, &rounds, &extra, 0) and a Cup_Stage (`exe::crt_operator_new`(0xb2); 0x522e00:
/// this league, 7 clubs, the list, the rounds, the competition, the table, the year, stage 8, 1, the extra, 0x14, 1, 0,
/// 0, no seeds) into stage slot 8. Without a stage: the bel_third.cpp box of line 0x611 (the table is not freed). With
/// one: Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)), the table freed and `league::CURRENT_STAGE` = 8. A
/// group with fewer than three marked clubs leaves its slots as the original's stack had them (here 0).
/// Original: `BelThird::create_promotion_playoff_stage` (0x423880, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_promotion_playoff_stage(this: usize) {
    let l = League(this);
    let b = League(read_usize(l.stages()));
    bel_third_top_up_playoff_clubs(l, l);
    bel_third_top_up_playoff_clubs(l, b);
    let mut list = [0usize; 7];
    let mut s: i16 = 0;
    let mut k: i16 = 0;
    while k < l.club_count() && s < 6 {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.status() == 1 {
            list[s as usize] = row.club() as usize;
            s += 2;
        }
        k += 1;
    }
    let (mut s, mut k): (i16, i16) = (5, 0);
    while k < b.club_count() && s > 0 {
        let row = LeagueTableRow(b.table() + k as usize * league_table_row::SIZE);
        if row.status() == 1 {
            list[s as usize] = row.club() as usize;
            s -= 2;
        }
        k += 1;
    }
    let upper = League(read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * l.upper_division_id() as usize));
    list[6] = LeagueTableRow(upper.table() + 15 * league_table_row::SIZE).club() as usize; // the 16th of the division above
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 8, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: BelThirdCupStageCtor = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 7, list.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 8, 1,
                  extra as u16 as u32, 0x14, 1, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 8, stage);
    if stage == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x611);
    }
    covered!("cx09_11 belgian third division promotion play-off");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(8);
}

/// Builds the Belgian Third Division relegation play-off: the clubs of the Fourth Divisions A to D (club index 0 to
/// `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`, a signed word; with a nation and a `club::DIVISION` whose id is one of the
/// four keys) into a list of up to 100 (stops at 100); fewer than 16 (or no club to scan): the bel_third.cpp box of line
/// 0x64a and nothing else. The list ordered by `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 16) (cdecl); the
/// ids of the first four go to the four stored clubs (+0xee, +0xf2, +0xf6, +0xfa: promoted directly); the next twelve
/// and the last clubs with status 2 of group A and of group B (both tables scanned over this league's club count) make
/// the fourteen; either group without one: the box of line 0x66a. The round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (9, &rounds, &extra, 0) and a Cup_Stage (0x522e00: this league, 14 clubs, the list,
/// the rounds, the competition, the table, the year, stage 9, 1, the extra, 0x14, 0, 0, 0, the seeds: 2 for the twelve
/// Fourth Division clubs and 1 for the two Third Division clubs) into stage slot 9. Without a stage: the box of line
/// 0x678 (the table is not freed). With one: Cup::set_up_round(0), the table freed and `league::CURRENT_STAGE` = 9.
/// Original: `BelThird::create_relegation_playoff_stage` (0x423ba0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_relegation_playoff_stage(this: usize) {
    let l = League(this);
    let b = League(read_usize(l.stages()));
    let mut pool = [0usize; 100];
    let mut n: i16 = 0;
    let count = read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT);
    let mut i: i16 = 0;
    while (i as i32) < count {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if (club.nation().addr() as u32) != 0 && division != 0 && BEL_FOURTH_DIVISIONS.iter().any(|&k| read_u32(division) == read_u32(k)) {
            pool[n as usize] = club.addr();
            n += 1;
            if n == 100 {
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    if n < 16 {
        return show_error_at(BEL_THIRD_SOURCE, 0x64a);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(pool.as_mut_ptr() as usize, n as u32, 0x10);
    for k in 0..4 {
        write_u32(this + BEL_THIRD_PROMOTED_FOURTH + 4 * k, read_u32(pool[k]));
    }
    let mut list = [0usize; 14];
    list[..12].copy_from_slice(&pool[4..16]);
    let mut k: i32 = 0;
    while k < l.club_count() as i32 {
        let ra = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if ra.status() == 2 {
            list[12] = ra.club() as usize;
        }
        let rb = LeagueTableRow(b.table() + k as usize * league_table_row::SIZE);
        if rb.status() == 2 {
            list[13] = rb.club() as usize;
        }
        k += 1;
    }
    if list[12] == 0 || list[13] == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x66a);
    }
    let seeds: [u8; 14] = [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1];
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 9, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: BelThirdCupStageCtor = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 0xe, list.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 9, 1,
                  extra as u16 as u32, 0x14, 0, 0, 0, seeds.as_ptr() as usize)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 9, stage);
    if stage == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x678);
    }
    covered!("cx09_11 belgian third division relegation play-off");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(9);
}

/// Comparer for `bel_third_create_promotion_playoff_stage`: only the original (it builds the stage); afterwards stage 8
/// must exist and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_promotion_playoff_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_PROMOTION_PLAYOFF_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 8);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 8, || format!("bel_third_create_promotion_playoff_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Comparer for `bel_third_create_relegation_playoff_stage`: only the original (it shuffles and builds the stage);
/// afterwards stage 9 must exist and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_relegation_playoff_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_RELEGATION_PLAYOFF_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 9);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 9, || format!("bel_third_create_relegation_playoff_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Fills the Belgian Third Division group A table: `league::CLUB_COUNT` = 16. In the 2001 season (`league::YEAR` =
/// 2001) Third Divisions A and B become one: every club whose `club::DIVISION` is A or B keeps it in
/// `club::RESERVE_DIVISION` and gets this competition as its division. The table (`exe::crt_malloc` of 16 × 0x3b into
/// `league::TABLE`; none: the bel_third.cpp box of line 0x22e and 0) takes, in club order, the clubs of group A
/// (`bel_third_in_group_a`) through League::init_table_row (`exe::league_init_table_row`(row, club, 0, 0)); a 17th
/// club shows the box of line 0x23f and loses its division (`club::DIVISION` = 0, a defect of the original). Returns 1
/// when the table is full.
/// Original: `BelThird::fill_league_table` (0x4224e0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_fill_league_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(BEL_THIRD_GROUP_SIZE);
    if l.year() as u16 == 0x7d1 {
        let mut i = 0i32;
        while i < bel_third_club_scan_count() {
            let club = club_at(i as isize);
            let division = club.division().addr();
            if division != 0 && (read_u32(division) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A) || read_u32(division) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_B)) {
                covered!("cx09_12 belgian third division merged");
                club.set_reserve_division(club.division());
                club.set_division(l.competition());
            }
            i += 1;
        }
    }
    let table = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(league_table_row::SIZE as u32));
    l.set_table(table);
    if table == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x22e);
        return 0;
    }
    let mut row: u8 = 0;
    let mut i = 0i32;
    while i < bel_third_club_scan_count() {
        let club = club_at(i as isize);
        if bel_third_in_group_a(club) {
            if row as i8 as i16 >= l.club_count() {
                show_error_at(BEL_THIRD_SOURCE, 0x23f);
                write_usize(club.addr() + club::DIVISION, 0);
                break;
            }
            exe::league_init_table_row(this, row as u32, club, 0, 0);
            row = row.wrapping_add(1);
        }
        i += 1;
    }
    (row as i8 as i16 == l.club_count()) as u32
}

/// Sets up the Belgian Third Division rules (`bel_third_rules`), then builds the main-stage round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (−1, &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0) into `league::ROUND_DATES`
/// (`fra_first_apply_league_rules`). Returns 1.
/// Original: `BelThird::set_up_rules` (0x4226f0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_set_up_rules(this: usize) -> u32 {
    covered!("cx09_12 belgian third division rules");
    fra_first_apply_league_rules(League(this), &bel_third_rules())
}

/// Gives the Belgian Third Division clubs their predicted positions (`two_group_predicted_positions`: the league's
/// club count for both groups, 3k + 1), stored through
/// Comp_Stats::set_club_final_position (`exe::comp_stats_set_club_final_position`). Without statistics
/// (`league::COMP_STATS`): the bel_third.cpp box of line 0x6bf; without memory for the list (malloc of the club count ×
/// 4): the box of line 0x6c7. The list is freed.
/// Original: `BelThird::set_predicted_positions` (0x424030, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x6bf);
    }
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x6c7);
    }
    covered!("cx09_12 belgian third division predicted positions");
    two_group_predicted_positions(l, list, false, 3, |club, position| {
        exe::comp_stats_set_club_final_position(l.comp_stats(), club, position as u32);
    });
    exe::crt_free(list);
}

/// Comparer for `bel_third_fill_league_table`: only the original (it may merge the divisions); afterwards the table
/// must hold, in order, the clubs of group A as the copy picks them, and the return must match.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_fill_league_table(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_THIRD_FILL_LEAGUE_TABLE)(this);
    let l = League(this);
    if l.table() == 0 {
        return r;
    }
    let picked: Vec<usize> = (0..bel_third_club_scan_count()).map(|i| club_at(i as isize)).filter(|&c| bel_third_in_group_a(c)).map(|c| c.addr()).take(l.club_count() as usize).collect();
    let rows: Vec<usize> = (0..picked.len()).map(|k| LeagueTableRow(l.table() + k * league_table_row::SIZE).club() as usize).collect();
    let full = (picked.len() == l.club_count() as usize) as u32;
    SCOREBOARD.record(rows == picked && r == full, || format!("bel_third_fill_league_table({:#x}): returned {} copy {}, table {:x?} copy {:x?}", this, r, full, rows, picked));
    r
}

/// Comparer for `bel_third_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_THIRD_SET_UP_RULES);
    compare_nation_league_rules("bel_third_set_up_rules", League(this), bel_third_rules(), || o(this), || bel_third_set_up_rules(this))
}

/// Comparer for `bel_third_set_predicted_positions`: only the original (it writes the statistics); afterwards each club's
/// `comp_stats_club::FINAL_POSITION` must be the copy's (its sort on a local list).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_set_predicted_positions(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_SET_PREDICTED_POSITIONS)(this);
    let l = League(this);
    if l.comp_stats() == 0 || l.club_count() <= 0 {
        return;
    }
    let mut list = vec![0usize; l.club_count() as usize];
    let mut plan = Vec::new();
    two_group_predicted_positions(l, list.as_mut_ptr() as usize, false, 3, |c, p| plan.push((c, p)));
    let wrong: Vec<(usize, u8, u8)> = plan.iter().filter_map(|&(c, p)| {
        let e = exe::comp_stats_find_club_entry(l.comp_stats(), c);
        let got = if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 };
        (got != p).then_some((c, p, got))
    }).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("bel_third_set_predicted_positions({:#x}): (club, copy, original) {:x?}", this, wrong));
}

/// Builds the Belgian Third Division group B (`create_second_group_stage`): the clubs that came from Third Division B,
/// home and away (2 legs), with the bel_third.cpp boxes of lines 0x2d8, 0x2e9, 0x2f6 and 0x301.
/// Original: `BelThird::create_group_b_stage` (0x422970, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_group_b_stage(this: usize) {
    if create_second_group_stage(League(this), KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_B, 2, BEL_THIRD_SOURCE, [0x2d8, 0x2e9, 0x2f6, 0x301]) {
        covered!("cx09_13 belgian third division group b");
    }
}

/// Builds the Belgian Third Division: League::League (`exe::new_league`), the competition record, the vtable, the
/// year and the Belgian discipline rule; then the saved state (`exe::league_load_from_temp_file`(1)): loaded, done.
/// Otherwise a new league: stage index 0xff, current stage −1, 10 stages and their vector (malloc of 0x28, unchecked);
/// then, each failure showing the bel_third.cpp box of its line and ending: the rules (BelThird::set_up_rules 0x4226f0,
/// line 0x4a), the table (BelThird::fill_league_table 0x4224e0, 0x51), the order (`exe::league_sort_table`(0), 0x58:
/// before the fixtures, unlike the other divisions), the statistics (operator new of 0x5ce and
/// `exe::new_comp_stats` into `league::COMP_STATS`, 0x60) and the fixtures (`exe::league_create_fixtures`, 0x67); then
/// the group B stage (0x422970) and the predicted positions (0x424030), all called directly (through their detours).
/// Returns the object.
/// Original: `BelThird::BelThird` (0x4216f0, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_bel_third(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let l = this;
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), BEL_THIRD_VTABLE);
    l.set_year(year as u16 as i16);
    l.set_discipline_rule(discipline_rule::BELGIUM_LEAGUE);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("cx09_13 new belgian third division");
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(10);
    l.set_stages(exe::crt_malloc(0x28));
    let call = |f: usize| {
        let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
        f(this.addr())
    };
    if call(0x4226f0) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x4a);
        return this.addr();
    }
    if call(0x4224e0) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x51);
        return this.addr();
    }
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x58);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x60);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x67);
        return this.addr();
    }
    for f in [0x422970usize, 0x424030] {
        let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(f);
        f(this.addr());
    }
    this.addr()
}

/// Comparer for `bel_third_create_group_b_stage`: only the original (it builds the stage); afterwards stage 0 must exist
/// and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_group_b_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_GROUP_B_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages());
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 0, || format!("bel_third_create_group_b_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Comparer for `construct_bel_third`: only the original (it allocates and loads files), checked by
/// `compare_nation_division_ctor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_bel_third(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_BEL_THIRD);
    compare_nation_division_ctor("construct_bel_third", League(this), year, record, &BEL_THIRD_DIVISION, || o(this, year, record))
}

/// The play-off rounds, extra id and box line of a cup stage of the Belgian Third Division (7, 8 and 9).
pub(crate) fn bel_third_play_off_stage(stage: i8) -> Option<(&'static [EngCcCupCupRound], i16, u32)> {
    match stage {
        7 => Some((&BEL_THIRD_FINAL_ROUNDS, 0, 0x14a)),
        8 => Some((&BEL_THIRD_PROMOTION_PLAY_OFF_ROUNDS, 0x458, 0x172)),
        9 => Some((&BEL_THIRD_SECOND_PLAY_OFF_ROUNDS, 0x452, 0x1c0)),
        _ => None,
    }
}

/// The label of a group's period stage: group A (prefix 0x41f) 0x45d.., any other prefix 0x460..; period 1, 2, and
/// any other period counts as the third.
pub(crate) fn bel_third_period_label(prefix: u16, period: u8) -> u16 {
    let k = match period {
        1 => 0,
        2 => 1,
        _ => 2,
    };
    BEL_THIRD_PERIOD_LABELS[if prefix == BEL_THIRD_GROUP_A_PREFIX { k } else { 3 + k }]
}

/// The period of a league round: rounds below 10 the first, below 20 the second, the rest the third.
pub(crate) fn bel_third_round_period(round: i16) -> u8 {
    if round < 10 {
        1
    } else if round < 20 {
        2
    } else {
        3
    }
}

/// The index of the period stage labelled `label` among stages 1 to `league::CURRENT_STAGE`, if any.
pub(crate) unsafe fn bel_third_period_stage(l: League, label: u16) -> Option<i8> {
    let last = l.current_stage() as i32;
    let mut i: i8 = 1;
    while (i as i32) <= last {
        if League(read_usize(l.stages() + 4 * i as usize)).stage_id() as u16 == label {
            return Some(i);
        }
        i = i.wrapping_add(1);
    }
    None
}

/// The group and period of a period stage by its label (`BEL_THIRD_PERIOD_LABELS`); any other stage gets the
/// `fallback` dword as its group and its low byte as its period (the original reads its own second argument there).
pub(crate) fn bel_third_stage_order_key(label: u16, fallback: u32) -> (u16, i8) {
    match BEL_THIRD_PERIOD_LABELS.iter().position(|&x| x == label) {
        Some(k) => (if k < 3 { 0x41f } else { 0x420 }, (k % 3 + 1) as i8),
        None => (fallback as u16, fallback as u8 as i8),
    }
}

/// The plan of the Belgian Third Division status update (no side effects; League::find_club_row
/// `exe::league_find_club_row`(league, club, 0) only looks). In the league and group stages (stage 0xff or 0): status
/// 0 promotion, 1 the qualified record, 3 relegation, all returning 0. Stages 1 to 6 (and any other negative byte): −1.
/// Stage 7, the title decider, on the club's group row (none: −1): status 1 → row status 5 and the champions record, 0;
/// otherwise −1. Stage 8, the promotion play-off: a club of this division (`club::DIVISION` = this competition) is
/// looked up in its group, any other club in the Second Division (the object of
/// [`KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION`]); no row: −1; status 1: our club row 0 and promotion, the Second Division
/// club row 0xfe; status 2 or 0xff: our club row 0xfe, the Second Division club row 3 and relegation; all returning the
/// id of the club's division. Stage 9, the relegation play-off, only for clubs of this division (else −1), on the group
/// row (none: −1): status 1 → 0xfe; 2 or 0xff → 3 and relegation; 0. Stages above 9: 0.
pub(crate) unsafe fn bel_third_status_plan(this: League, club: usize, status: u8, stage: u8) -> BelThirdStatusPlan {
    let plan = |row: usize, status: Option<u8>, record: BelThirdRecord, result: i32| BelThirdStatusPlan { row, status, record, result };
    let none = plan(0, None, BelThirdRecord::None, -1);
    let own = Club(club).division().addr() == this.competition().addr();
    match stage {
        0xff | 0 => match status {
            0 => plan(0, None, BelThirdRecord::Promotion, 0),
            1 => plan(0, None, BelThirdRecord::Qualified, 0),
            3 => plan(0, None, BelThirdRecord::Relegation, 0),
            _ => plan(0, None, BelThirdRecord::None, 0),
        },
        s if (s as i8) < 7 => none,
        7 => {
            let row = exe::league_find_club_row(bel_third_group_of(this, club), club, 0);
            if row == 0 || status != 1 {
                return none;
            }
            plan(row, Some(5), BelThirdRecord::Champions, 0)
        }
        8 => {
            let league = if own { bel_third_group_of(this, club) } else { comp_object_of_key(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION) };
            let row = exe::league_find_club_row(league, club, 0);
            if row == 0 {
                return none;
            }
            let id = read_i32(Club(club).division().addr());
            match status {
                1 if own => plan(row, Some(0), BelThirdRecord::Promotion, id),
                1 => plan(row, Some(0xfe), BelThirdRecord::None, id),
                2 | 0xff if own => plan(row, Some(0xfe), BelThirdRecord::None, id),
                2 | 0xff => plan(row, Some(3), BelThirdRecord::Relegation, id),
                _ => plan(row, None, BelThirdRecord::None, id),
            }
        }
        9 => {
            if !own {
                return none;
            }
            let row = exe::league_find_club_row(bel_third_group_of(this, club), club, 0);
            if row == 0 {
                return none;
            }
            match status {
                1 => plan(row, Some(0xfe), BelThirdRecord::None, 0),
                2 | 0xff => plan(row, Some(3), BelThirdRecord::Relegation, 0),
                _ => plan(row, None, BelThirdRecord::None, 0),
            }
        }
        _ => plan(0, None, BelThirdRecord::None, 0),
    }
}

/// Tops up a group's play-off places to three: counting the rows of `group`'s table with `league_table_row::STATUS` 1,
/// then while fewer than three, each row still undecided (0xff), in table order, gets status 1, the announcement
/// (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS` of this league with (club, 1, `league::STAGE_INDEX`, 0, 0)) and its
/// progress (virtual `comp_vtable::SET_CLUB_PROGRESS` with (club, `league::STAGE_INDEX`, 2, 2, 7)).
pub(crate) unsafe fn bel_third_top_up_playoff_clubs(this: League, group: League) {
    let row_at = |k: i32| LeagueTableRow(group.table() + k as usize * league_table_row::SIZE);
    let mut n = (0..group.club_count() as i32).filter(|&k| row_at(k).status() == 1).count();
    let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_CLUB_PROGRESS));
    let mut k: i16 = 0;
    while k < group.club_count() && n < 3 {
        let row = row_at(k as i32);
        if row.status() == 0xff {
            covered!("cx09_11 belgian third division play-off place");
            row.set_status(1);
            n += 1;
            announce(this.addr(), row.club() as usize, 1, this.stage_index() as u32, 0, 0);
            progress(this.addr(), row.club() as usize, this.stage_index() as u32, 2, 2, 7);
        }
        k += 1;
    }
}

/// Whether a club belongs in the Belgian Third Division group A table: its `club::DIVISION` is the Third Division
/// ([`KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION`]) and its `club::RESERVE_DIVISION` is Third Division A.
pub(crate) unsafe fn bel_third_in_group_a(club: Club) -> bool {
    let (division, reserve) = (club.division().addr(), club.reserve_division().addr());
    division != 0 && reserve != 0 && read_u32(reserve) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A)
        && read_u32(division) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION)
}

/// The number of club records scanned by the Belgian Third Division: `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`, read
/// again at each step as the original does.
pub(crate) unsafe fn bel_third_club_scan_count() -> i32 {
    read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT)
}

/// The rule writes of the Belgian Third Division (offset, size, value): two legs; 3 points for a win, 1 for a draw,
/// match category 2; club sides; tie-breakers 3, 1, 2, 0; places 1, 0, 1, 2; the six period flags cleared; the Second
/// Division above and no division below; 4 substitutes named and 3 substitutions; rule bits 0x43.
pub(crate) unsafe fn bel_third_rules() -> Vec<(usize, u8, u32)> {
    vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 3), (0xc6, 1, 1), (0xc7, 1, 2), (0xc8, 1, 0),
         (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 1), (0xc1, 1, 2), (0x102, 1, 0), (0x100, 1, 0), (0xfe, 1, 0), (0x103, 1, 0), (0x101, 1, 0),
         (0xff, 1, 0), (0x1c, 4, read_u32(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION)), (0x4a, 1, 3), (0x20, 4, 0xffff_ffff), (0x49, 1, 4),
         (0xd9, 2, 0x43)]
}

/// The predicted positions of a league played in two groups, given to `emit` as (club, position): for group A (this
/// league's table) and then group B (stage 0's), the clubs in row order (the league's `league::CLUB_COUNT` of them, or
/// each group's own with `own_count`), sorted by qsort with the strength order 0x4b07d0, the k-th getting
/// `step` x k + 1 (a byte), each group emitted right after its sort. `list` is the scratch list.
pub(crate) unsafe fn two_group_predicted_positions(l: League, list: usize, own_count: bool, step: u8, mut emit: impl FnMut(usize, u8)) {
    for g in [-1i8, 0] {
        let group = if g == -1 { l } else { League(read_usize(l.stages() + 4 * g as usize)) };
        let n = if own_count { group.club_count() } else { l.club_count() };
        let mut k: i16 = 0;
        while k < n {
            write_usize(list + 4 * k as usize, LeagueTableRow(group.table() + k as usize * league_table_row::SIZE).club() as usize);
            k += 1;
        }
        exe::crt_qsort(list, n as i32 as u32, 4, 0x4b07d0usize);
        let mut k: i16 = 0;
        while k < n {
            emit(read_usize(list + 4 * k as usize), (k as u8).wrapping_mul(step).wrapping_add(1));
            k += 1;
        }
    }
}

/// Builds the second group of a league played in two groups (stage 0): the round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (0, &rounds, &extra, 0); a list of `league::CLUB_COUNT` clubs (malloc; none: the box
/// of `lines[0]`) with, in club order (index 0 to `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`, read again at each step), the
/// clubs whose `club::RESERVE_DIVISION` id is the group's `key` and whose `club::DIVISION` is this competition; one past
/// the count shows the box of `lines[1]` and loses its division (`club::DIVISION` = 0, a defect of the original), and
/// the scan goes on. Short of the count: the box of `lines[2]`. Then a League_Stage (`exe::crt_operator_new`(0xee);
/// 0x68b100: this league, the club count, the list, `legs`, the competition, the round table, the rounds, the win, draw
/// and category bytes, the tie-breaks, the places (+0xbe), the year, stage 0, the extra as its label, the importance,
/// 1, 0, the rule bits `league::LEAGUE_FLAGS`, −1, 0, 2) into stage slot 0; none: the box of `lines[3]`; otherwise the
/// list and the round table freed and `league::CURRENT_STAGE` = 0. On the error paths the round table (and the list)
/// are not freed (leaks of the original). Returns whether the stage was built.
pub(crate) unsafe fn create_second_group_stage(l: League, key: usize, legs: u32, file: usize, lines: [u32; 4]) -> bool {
    let this = l;
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), 0, &mut rounds, &mut extra, 0);
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(file, lines[0]);
        return false;
    }
    let mut n: i16 = 0;
    let mut i = 0i32;
    while i < bel_third_club_scan_count() {
        let club = club_at(i as isize);
        let (division, reserve) = (club.division().addr(), club.reserve_division().addr());
        if division != 0 && reserve != 0 && read_u32(reserve) == read_u32(key) && division == l.competition().addr() {
            if n >= l.club_count() {
                show_error_at(file, lines[1]);
                write_usize(club.addr() + club::DIVISION, 0);
            } else {
                write_usize(list + 4 * n as usize, club.addr());
                n += 1;
            }
        }
        i += 1;
    }
    if n < l.club_count() {
        show_error_at(file, lines[2]);
        return false;
    }
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), l.club_count() as u16 as u32, list, legs, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, 0, extra as u16 as u32, l.importance() as u32, 1, 0,
            l.league_flags() as u16 as u32, -1, 0, 2) // +0xbe: the places
    } else {
        0
    };
    write_usize(l.stages(), s);
    if s == 0 {
        show_error_at(file, lines[3]);
        return false;
    }
    exe::crt_free(list);
    exe::crt_free(table);
    l.set_current_stage(0);
    true
}

/// The group table of a Belgian Third Division club: this league when the club's `club::RESERVE_DIVISION` is Third
/// Division A ([`KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A`]), otherwise stage 0 (group B).
pub(crate) unsafe fn bel_third_group_of(this: League, club: usize) -> usize {
    if read_u32(Club(club).reserve_division().addr()) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A) {
        this.addr()
    } else {
        read_usize(this.stages())
    }
}

/// The Belgian Third Division league rounds (stages −1 and 0): thirty rounds on weekday 6 [inference: Saturday], code 1, one empty
/// TV slot each, from 3 September to 17 December and from 7 January to 6 May of the next year (no round on 5 November
/// nor on 11 February and 11 March, nor on 1 April).
pub(crate) const BEL_THIRD_LEAGUE_ROUNDS: [SpaSecondScheduleRound; 30] = [
    (3, 8, 0, 6, 1, &[(-1, -1, -1)]),   // 0: 3 Sep
    (10, 8, 0, 6, 1, &[(-1, -1, -1)]),  // 1: 10 Sep
    (17, 8, 0, 6, 1, &[(-1, -1, -1)]),  // 2: 17 Sep
    (24, 8, 0, 6, 1, &[(-1, -1, -1)]),  // 3: 24 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]),   // 4: 1 Oct
    (8, 9, 0, 6, 1, &[(-1, -1, -1)]),   // 5: 8 Oct
    (15, 9, 0, 6, 1, &[(-1, -1, -1)]),  // 6: 15 Oct
    (22, 9, 0, 6, 1, &[(-1, -1, -1)]),  // 7: 22 Oct
    (29, 9, 0, 6, 1, &[(-1, -1, -1)]),  // 8: 29 Oct
    (12, 10, 0, 6, 1, &[(-1, -1, -1)]), // 9: 12 Nov
    (19, 10, 0, 6, 1, &[(-1, -1, -1)]), // 10: 19 Nov
    (26, 10, 0, 6, 1, &[(-1, -1, -1)]), // 11: 26 Nov
    (3, 11, 0, 6, 1, &[(-1, -1, -1)]),  // 12: 3 Dec
    (10, 11, 0, 6, 1, &[(-1, -1, -1)]), // 13: 10 Dec
    (17, 11, 0, 6, 1, &[(-1, -1, -1)]), // 14: 17 Dec
    (7, 0, 1, 6, 1, &[(-1, -1, -1)]),   // 15: 7 Jan +1
    (14, 0, 1, 6, 1, &[(-1, -1, -1)]),  // 16: 14 Jan +1
    (21, 0, 1, 6, 1, &[(-1, -1, -1)]),  // 17: 21 Jan +1
    (28, 0, 1, 6, 1, &[(-1, -1, -1)]),  // 18: 28 Jan +1
    (4, 1, 1, 6, 1, &[(-1, -1, -1)]),   // 19: 4 Feb +1
    (18, 1, 1, 6, 1, &[(-1, -1, -1)]),  // 20: 18 Feb +1
    (25, 1, 1, 6, 1, &[(-1, -1, -1)]),  // 21: 25 Feb +1
    (4, 2, 1, 6, 1, &[(-1, -1, -1)]),   // 22: 4 Mar +1
    (18, 2, 1, 6, 1, &[(-1, -1, -1)]),  // 23: 18 Mar +1
    (25, 2, 1, 6, 1, &[(-1, -1, -1)]),  // 24: 25 Mar +1
    (8, 3, 1, 6, 1, &[(-1, -1, -1)]),   // 25: 8 Apr +1
    (15, 3, 1, 6, 1, &[(-1, -1, -1)]),  // 26: 15 Apr +1
    (22, 3, 1, 6, 1, &[(-1, -1, -1)]),  // 27: 22 Apr +1
    (29, 3, 1, 6, 1, &[(-1, -1, -1)]),  // 28: 29 Apr +1
    (6, 4, 1, 6, 1, &[(-1, -1, -1)]),   // 29: 6 May +1
];

/// Stage 7: a single two-legged round [inference: the final between the two group winners], drawn on 7 May and
/// played on 13 May of the next year, legs 4 days apart; code 0x96, two-leg tie-break 3, category 5.
pub(crate) const BEL_THIRD_FINAL_ROUNDS: [EngCcCupCupRound; 1] = [
    cql10r((7, 4, 1, 0), (0xd, 4, 1, 6, 2, 0), 0x96, (0, 0, 3), 5, (2, 1, 2, 0), (0, 2, 4), (0, 0, 0)),
];

/// Stage 8: the first promotion play-off, three rounds in May of the next year: two two-legged rounds (six new clubs;
/// then four, the six already in counted), then a single match on 31 May with 0x28 as the match value; category 5,
/// two-leg tie-break 3 (the last round: single-match tie-break 3).
pub(crate) const BEL_THIRD_PROMOTION_PLAY_OFF_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((7, 4, 1, 0), (0xd, 4, 1, 6, 2, 0), 0x78, (0, 0, 3), 5, (6, 3, 6, 0), (0, 2, 4), (0, 0, 0)),
    cql10r((0xe, 4, 1, 0), (0x14, 4, 1, 6, 2, 0), 0x82, (0, 0, 3), 5, (4, 2, 1, 6), (0, 2, 4), (0, 0, 0)),
    cql10r((0x15, 4, 1, 0), (0x1f, 4, 1, 2, 2, 0x28), 0x96, (0, 3, 0), 5, (2, 1, 0, 0), (0, 1, 0), (0, 0, 0)),
];

/// Stage 9: the second promotion play-off, three single-match rounds in May of the next year (twelve clubs, then
/// eight with two new and twelve already in, then four); category 5, single-match tie-breaks 3 and 0x403.
pub(crate) const BEL_THIRD_SECOND_PLAY_OFF_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((7, 4, 1, 0), (0xd, 4, 1, 6, 2, 0), 0xa, (0, 3, 0), 5, (0xc, 6, 0xc, 0), (0, 1, 0), (0, 0, 0)),
    cql10r((0xe, 4, 1, 0), (0x14, 4, 1, 6, 2, 0), 0x78, (0, 0x403, 0), 5, (8, 4, 2, 0xc), (0, 1, 0), (0, 0, 0)),
    cql10r((0x15, 4, 1, 0), (0x1b, 4, 1, 6, 2, 0), 0x82, (0, 0x403, 0), 5, (4, 2, 0, 0), (0, 1, 0), (0, 0, 0)),
];

/// The fixture round prefix of the group A games (the group B games carry 0x420).
pub(crate) const BEL_THIRD_GROUP_A_PREFIX: u16 = 0x41f;

/// The period stage labels: group A periods 1 to 3, then group B periods 1 to 3.
pub(crate) const BEL_THIRD_PERIOD_LABELS: [u16; 6] = [0x45d, 0x45e, 0x45f, 0x460, 0x461, 0x462];

/// Find_or_create_period_stage's answer when there is no such stage (or no memory).
pub(crate) const BEL_THIRD_NO_STAGE: i8 = -2;

/// The Belgian Third Division's period flags: three pairs (+0xfe, +0x100, +0x102), one byte per group (A, then B);
/// 1 once that group's period has its winner.
pub(crate) const BEL_THIRD_PERIOD_WON: [usize; 3] = [0xfe, 0x100, 0x102];

/// What `bel_third_update_staff_records_for_status` does for an outcome: the club's table row and the status written
/// on it (if any), the staff record and the value returned.
pub(crate) struct BelThirdStatusPlan {
    pub(crate) row: usize,
    pub(crate) status: Option<u8>,
    pub(crate) record: BelThirdRecord,
    pub(crate) result: i32,
}

/// The Cup_Stage constructor (0x522e00, thiscall, ret 0x3c): the parent league, the club count, the club list, the
/// rounds, the competition, the round table, the year, the stage, 1, the extra, 0x14, three words and the seed list.
pub(crate) type BelThirdCupStageCtor = unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize;

/// The Belgian Fourth Division keys (A to D).
pub(crate) const BEL_FOURTH_DIVISIONS: [usize; 4] = [KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_A, KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_B,
    KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_C, KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_D];

/// The Belgian Third Division's four stored club ids: the Fourth Division clubs promoted directly.
pub(crate) const BEL_THIRD_PROMOTED_FOURTH: usize = 0xee;

/// The Belgian Third Division group size.
pub(crate) const BEL_THIRD_GROUP_SIZE: i16 = 0x10;

/// The Belgian Third Division as a nation division, for the constructor's comparer (`compare_nation_division_ctor`):
/// no bench written, the Belgian discipline rule, 10 stages (group B, the six period tables, the title decider and the
/// two play-offs) and the error box lines of the rules, the table, the fixtures, the order and the statistics.
pub(crate) const BEL_THIRD_DIVISION: NationDivision = NationDivision {
    vtable: BEL_THIRD_VTABLE,
    bench: None,
    discipline: discipline_rule::BELGIUM_LEAGUE,
    stages: 10,
    set_up_rules: 0x4226f0,
    create_table: 0x4224e0,
    source_file: BEL_THIRD_SOURCE,
    box_lines: [0x4a, 0x51, 0x67, 0x58, 0x60],
};

/// The bel_third.cpp source path, for the error boxes.
pub(crate) const BEL_THIRD_SOURCE: usize = 0x989d04;

/// The staff record an outcome of the Belgian Third Division adds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum BelThirdRecord {
    None,
    Promotion,
    Qualified,
    Relegation,
    Champions,
}

/// The Belgian Third Division vtable.
pub(crate) const BEL_THIRD_VTABLE: usize = 0x967b48;

/// Reads the Belgian Third Division's own data from the saved game (`exe::crt_fread`, unchecked): the three period
/// flag pairs (two 1-byte items each) and the four stored club ids (four 4-byte items). Returns 1.
/// Original: `BelThird::load_extra_data` (0x424220, bel_third.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_third_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_6 belgian third division data loaded");
    for flags in BEL_THIRD_PERIOD_FLAGS {
        exe::crt_fread(this + flags, 1, 2, file);
    }
    exe::crt_fread(this + BEL_THIRD_STORED_CLUBS, 4, 4, file);
    1
}

/// Writes the Belgian Third Division's own data to the saved game (`exe::crt_fwrite`, unchecked), in the order the
/// load reads it: the three period flag pairs and the four stored club ids. Returns the last write's count.
/// Original: `BelThird::save_extra_data` (0x424280, bel_third.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_third_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_6 belgian third division data saved");
    for flags in BEL_THIRD_PERIOD_FLAGS {
        exe::crt_fwrite(this + flags, 1, 2, file);
    }
    exe::crt_fwrite(this + BEL_THIRD_STORED_CLUBS, 4, 4, file)
}

pub(crate) unsafe extern "thiscall" fn compare_bel_third_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_THIRD_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("bel_third_load_extra_data", this, file, &[(BEL_THIRD_STORED_CLUBS, 0x16)], || o(this, file), || bel_third_load_extra_data(this, file))
}

/// Comparer for `bel_third_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_THIRD_SAVE_EXTRA_DATA)(this, file)
}

/// The Belgian Third Division's three period flag pairs (2 bytes each, read and written one byte at a time) and its
/// four stored club ids (the Fourth Division clubs kept for promotion, 4 bytes each).
pub(crate) const BEL_THIRD_PERIOD_FLAGS: [usize; 3] = [0xfe, 0x100, 0x102];

pub(crate) const BEL_THIRD_STORED_CLUBS: usize = 0xee;

/// Destroys the Belgian Third Division (`drop_group_cup` without an entrant list).
/// Original: `BelThird::~BelThird` (0x421940, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_bel_third(this: usize) {
    drop_group_cup(this, 0x967b48, false);
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_bel_third(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_BEL_THIRD)(this)
}

/// The scalar deleting destructor of the Belgian Third Division: `BelThird::~BelThird` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `BelThird::scalar_deleting_destructor` (0x421920, bel_third.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_bel_third(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x421940)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_bel_third(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_BEL_THIRD)(this, flags)
}

/// rule: the Belgian Third Division fate news: the title decider (stage 7) "win" the competition; the promotion
/// play-off (stage 8) "win promotion" or "miss out on promotion", or, when the play-off is against a Second Division
/// club, "avoid relegation" or "relegated"; the relegation play-off (stage 9) "avoid relegation", "relegated" or the
/// shared win-or-defeat sentence; the league stages (below 7) go to the Comp base
///
/// `this.build_fate_news_text(club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, text)` (virtual +0x48; the
/// club in [`G_CLUB_TABLE`] by index, the fate byte, the stage byte (signed), four values passed on, `full_sentence` and
/// the Text; `a7` is the id of the other club's competition [inference: from the play-off's caller]).
///
/// Stage below 7: the base (`exe::comp_build_fate_news_text` with every argument). Stages 7, 8 and 9 with
/// `full_sentence`: the shared tie sentence (`exe::comp_util_write_cup_tie_result_news`(club_index, a5, a8, the fate
/// dword, a6, text)). Otherwise stage 7: "win" the competition (its short gender and short name), the club's link and
/// the competition's; stage 8: fate 1 "avoid relegation" when `a7` is the Belgian Second Division's id, else "win
/// promotion"; any other fate "relegated" or "miss out on promotion" in the same way; stage 9: fate 1 "avoid
/// relegation", fate 2 or 0xff "relegated", any other fate the shared win-or-defeat sentence
/// (`exe::comp_util_write_cup_win_or_defeat_news`(club_index, a5, the fate dword, text)); each line with the club's
/// link. Any other stage, nothing.
/// Original: `BelThird::build_fate_news_text` (0x423310, bel_third.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bel_third_build_fate_news_text(this: usize, club_index: u32, fate: u32, stage: u32, code: u32, a5: u32, a6: u32, a7: u32, a8: u32, full_sentence: u32, text: usize) {
    use bel_third_fate_texts as t;
    let s = stage as u8 as i8;
    if s < 7 {
        covered!("rx12_18 belgian third league fate");
        return exe::comp_build_fate_news_text(this, club_index, fate, stage as i32, code, a5 as usize, a6, a7, a8, full_sentence, text);
    }
    if s > 9 {
        return;
    }
    // simplification: on the paths without text the original leaves al with a byte of the arguments; the callers do not read it
    covered!("rx12_18 belgian third play-off fate");
    if full_sentence != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_index, a5, a8, fate, a6, text);
    }
    let club = club_of_index(club_index);
    let through = fate as u8 == 1;
    let template = match s {
        7 => {
            let comp = League(this).competition().addr();
            qualifying_fate_line(text, t::WIN_COMPETITION, club, Some((comp + competition::SHORT_GENDER_NAME, comp + competition::SHORT_NAME)));
            link_fate_club(text, club);
            return link_fate_competition(text, comp);
        }
        8 => {
            let against_second = a7 == read_u32(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION); // rx12_18: a play-off with a Second Division club
            match (through, against_second) {
                (true, true) => t::AVOID_RELEGATION,
                (true, false) => t::WIN_PROMOTION,
                (false, true) => t::RELEGATED_FROM_PLAYOFF,
                (false, false) => t::MISS_OUT_ON_PROMOTION,
            }
        }
        _ => match fate as u8 {
            1 => t::AVOID_RELEGATION,
            2 | 0xff => t::RELEGATED,
            _ => return exe::comp_util_write_cup_win_or_defeat_news(club_index, a5, fate, text),
        },
    };
    qualifying_fate_line(text, template, club, None);
    link_fate_club(text, club);
}

/// Comparer for `bel_third_build_fate_news_text`: side by side into two Texts (`compare_text_writer`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bel_third_build_fate_news_text(this: usize, club_index: u32, fate: u32, stage: u32, code: u32, a5: u32, a6: u32, a7: u32, a8: u32, full_sentence: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BEL_THIRD_BUILD_FATE_NEWS_TEXT);
    compare_text_writer(text, || o(this, club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, text),
        |t| bel_third_build_fate_news_text(this, club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, t),
        || format!("bel_third_build_fate_news_text(club {}, fate {}, stage {}, a7 {:#x}, full {})", club_index, fate as u8, stage as u8 as i8, a7, full_sentence));
}

/// A new array of the Belgian Third Division's clubs and its count: the count is 32 whatever the groups hold; the array
/// of 0x80 bytes (`exe::crt_malloc`; out of memory, the box of bel_third.cpp line 0x69b and the count 0) holds group A's
/// clubs and then group B's (`bel_third_clubs`; group B is walked with group A's count, the same 16 in the game).
/// Original: `BelThird::get_club_array` (0x423f00, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_third_get_club_array(this: usize, out: *mut usize, n: *mut i16) {
    let this = League(this);
    *n = 0x20; // rx12_18: the count of the two groups
    let p = exe::crt_malloc(0x80);
    *out = p;
    if p == 0 {
        show_error_at(0x989d04, 0x69b);
        *n = 0;
        return;
    }
    covered!("rx12_18 belgian third clubs");
    for (k, club) in bel_third_clubs(this) {
        write_usize(p + 4 * k, club);
    }
}

/// Comparer for `bel_third_get_club_array`: only the original runs (it allocates the list the caller frees); the count
/// must be 32 and the list hold `bel_third_clubs`.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_get_club_array(this: usize, out: *mut usize, n: *mut i16) {
    original_fn::<unsafe extern "thiscall" fn(usize, *mut usize, *mut i16)>(IDX_BEL_THIRD_GET_CLUB_ARRAY)(this, out, n);
    if *out == 0 {
        return;
    }
    let plan = bel_third_clubs(League(this));
    let got: Vec<(usize, usize)> = plan.iter().map(|&(k, _)| (k, read_usize(*out + 4 * k))).collect();
    SCOREBOARD.record(*n == 0x20 && got == plan, || format!("bel_third_get_club_array({:#x}) count {}: original {:x?} plan {:x?}", this, *n, got, plan));
}

/// The 32 clubs of the Belgian Third Division's two groups in table order: group A's (the league's own table) at 0 to
/// its `club_count` − 1, then group B's (the table of `stages()`[0]) from there.
pub(crate) unsafe fn bel_third_clubs(this: League) -> Vec<(usize, usize)> {
    let n = this.club_count();
    let group_b = League(read_usize(this.stages()));
    let mut v = Vec::new();
    for i in 0..n.max(0) as usize {
        v.push((i, read_usize(this.table() + i * league_table_row::SIZE)));
    }
    // the original walks group B with group A's count too (both have 16 clubs)
    for j in 0..n.max(0) as usize {
        v.push((n as usize + j, read_usize(group_b.table() + j * league_table_row::SIZE)));
    }
    v
}
