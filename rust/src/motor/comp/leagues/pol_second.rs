use super::*;

/// Rule: the Polish Second Division turnover (called by the First Division's): the season reopened, last season's
/// stages destroyed and the league rebuilt for the next year (`rebuild_season` with PolSecond::create_table at 0x7cbdf0
/// and the boxes of pol_second.cpp at lines 0x204, 0x20b, 0x211, 0x218; the predicted positions), then the board
/// expectations and the officials (`set_expectations_and_renew_officials`), whose eax is returned. After a box: 0.
/// Original: `PolSecond::start_new_season` (0x7cc000, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x7cbdf0, 0xa7860c, [0x204, 0x20b, 0x211, 0x218], 1) {
        return 0;
    }
    covered!("mwd_29 polish second division turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `pol_second_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_pol_second_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_SECOND_START_NEW_SEASON);
    compare_state_league_new_season("pol_second_start_new_season", League(this), || o(this))
}

/// Rule: the Polish Second Division: 2 up directly and 2 to the promotion play-off, 6 down in 2001 and 4 afterwards
/// (`pol_second_rules`).
/// Original: `PolSecond::set_up_rules` (0x7cbf40, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_set_up_rules(this: usize) -> u32 {
    covered!("mwd_28 polish second division rules");
    eng_prm_apply_league_rules(League(this), &pol_second_rules(this))
}

/// Comparer for `pol_second_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_pol_second_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_SECOND_SET_UP_RULES);
    eng_prm_compare_league_rules("pol_second_set_up_rules", League(this), pol_second_rules(this), || o(this), || pol_second_set_up_rules(this))
}

/// Rule: the Polish Second Division has 20 clubs in 2001 and 18 afterwards, those of the division
/// (`KEY_CLUB_COMP_POLISH_SECOND_DIVISION`) in database order; when full, the prize fund (20,000 a share); no TV money.
///
/// `club_count` = 20, games per club not computed (`league::GAMES_PER_CLUB` = −1), `club_count` = 18 unless the year is
/// 2001; then `eng_prm_fill_league_table` (the box at line 0x199; League::calc_prize_fund push 20000, `prize_mode` 1)
/// with no TV payment.
/// Original: `PolSecond::create_table` (0x7cbdf0, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_create_table(this: usize) -> u32 {
    let this = League(this);
    let l = this;
    l.set_club_count(0x14);
    this.set_games_per_club(0xffffu16 as i16);
    if l.year() != 0x7d1 {
        l.set_club_count(0x12);
    }
    let n = l.club_count();
    eng_prm_fill_league_table(l, n, 0xa7860c, 0x199, KEY_CLUB_COMP_POLISH_SECOND_DIVISION, 0x4e20, || { covered!("mwd_16 polish second division table"); }) // mwd16: the Polish prize share
}

/// Comparer for `pol_second_create_table` (only the original runs; the planned clubs and the prize fund checked).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_create_table(this: usize) -> u32 {
    let n = if League(this).year() == 0x7d1 { 0x14 } else { 0x12 };
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_SECOND_CREATE_TABLE);
    eng_prm_compare_league_table("pol_second_create_table", League(this), n, KEY_CLUB_COMP_POLISH_SECOND_DIVISION, 0x4e20, || o(this))
}

/// The rules of the Polish Second Division: as the First Division's, with 2 up directly (+0xbe) and 2 to the
/// promotion play-off (+0xbf), 6 down in 2001 (20 clubs) and 4 afterwards (+0xc1); the First Division above, nothing
/// below; +0xd9 = 3.
pub(crate) unsafe fn pol_second_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let down = if League(this).year() == 0x7d1 { 6 } else { 4 }; // mwd28: six down in 2001
    vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0xab, 2, 0), (0xdb, 2, 0), (0x42, 1, 1), (0xc5, 1, 4), (0xc6, 1, 1), (0xc7, 1, 2),
        (0xbe, 1, 2), (0xbf, 1, 2), (0xc0, 1, 0), (0xc1, 1, down), (0x52, 1, 0), (0x1c, 4, read_usize(KEY_CLUB_COMP_POLISH_FIRST_DIVISION) as u32),
        (0x4a, 1, 3), (0xd9, 2, 3), (0x20, 4, 0xffff_ffff), (0x49, 1, 7)]
}

/// Updates the staff records by a club's status in the Polish Second Division and its promotion play-off against the
/// First Division's final stage (`play_off_update_staff_records` with `POLISH_SECOND_PLAY_OFF`: the season's play-off
/// place with 0, 0xa0, 0x28, the play-off winner's status 1). The last three arguments are not read.
/// Original: `PolSecond::update_staff_records_for_status` (0x7cc490, pol_second.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn pol_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    play_off_update_staff_records(this, club, status, stage, &POLISH_SECOND_PLAY_OFF)
}

/// Comparer for `pol_second_update_staff_records_for_status` (`compare_play_off_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_POL_SECOND_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_play_off_staff_records("pol_second_update_staff_records_for_status", this, club, status, stage, &POLISH_SECOND_PLAY_OFF, || o(this, club, status, stage, a4, a5, a6))
}

/// The fate news text of a Polish Second Division club. With a news item (`news`) the common text first
/// (Comp::build_fate_news_text `exe::comp_build_fate_news_text`, a7 = 0, the rest as they came), and then, without
/// returning, the play-off text below. Outcome 1 in the play-off (stage 0): a First Division club (`a7`, its division,
/// is [`KEY_CLUB_COMP_POLISH_FIRST_DIVISION`]) gets 0x987594 "{club} avoid relegation", a Second Division one 0x989c18
/// "{club} win promotion" (`play_off_club_text`). Otherwise a First Division club gets 0x989d78 "{club} relegated",
/// and any other club the common text (again, when there was a news item).
/// Original: `PolSecond::build_fate_news_text` (0x7cc680, pol_second.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn pol_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
    }
    let first = a7 == read_u32(KEY_CLUB_COMP_POLISH_FIRST_DIVISION);
    if outcome as u8 == 1 && stage as u8 == 0 {
        covered!("cx13_6 polish play-off text");
        return play_off_club_text(club_id, if first { 0x987594 } else { 0x989c18 }, text); // cx13_6: avoid relegation / win promotion
    }
    if first {
        return play_off_club_text(club_id, 0x989d78, text); // "relegated"
    }
    exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
}

/// Comparer for `pol_second_build_fate_news_text`: without a news item, on the play-off texts, side by side with
/// `compare_text_writer` (the original into the caller's Text, the copy into a local one); on the paths through the
/// common text only the original (it writes the news object and the Text, which takes its text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_pol_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_POL_SECOND_BUILD_FATE_NEWS_TEXT);
    let play_off = outcome as u8 == 1 && stage as u8 == 0;
    if news == 0 && text != 0 && (play_off || a7 == read_u32(KEY_CLUB_COMP_POLISH_FIRST_DIVISION)) {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| pol_second_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("pol_second_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

/// The progress codes of a Polish Second Division club, into its statistics entry (`exe::comp_stats_find_club_entry`,
/// not checked for null). In the season (stage 0xff): a best of 3 or 4 becomes 2 and a worst of 3 becomes 5. In the
/// play-off (stage 0): a First Division club's codes go into the First Division's own entry with 1 → 12 and 2 → 16; a
/// Second Division club's are doubled. Any other stage, as they came. The bytes go in the order best, current, worst.
/// Defect of the original: the worst of 4 should also become 5, but the second test reads the best already mapped
/// (never 4), so a worst of 4 stays 4 [inference].
/// Original: `PolSecond::set_club_progress` (0x7cc800, pol_second.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn pol_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let club = Club(club);
    let mut e = CompStatsClub(exe::comp_stats_find_club_entry(League(this).comp_stats(), club));
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            covered!("cx13_6 polish season progress");
            if b == 3 || b == 4 {
                b = 2; // cx13_6: the play-off band
            }
            if w == 3 || b == 4 {
                w = 5;
            }
        }
        0 => {
            covered!("cx13_6 polish play-off progress");
            if read_usize(club.division().addr()) == read_usize(KEY_CLUB_COMP_POLISH_FIRST_DIVISION) {
                e = CompStatsClub(exe::comp_stats_find_club_entry(League(comp_by_global(KEY_CLUB_COMP_POLISH_FIRST_DIVISION)).comp_stats(), club));
                b = polish_play_off_code(b);
                w = polish_play_off_code(w);
                c = polish_play_off_code(c);
            } else {
                b = b.wrapping_shl(1);
                w = w.wrapping_shl(1);
                c = c.wrapping_shl(1);
            }
        }
        _ => {}
    }
    e.set_best_position(b);
    e.set_current_position(c);
    e.set_worst_position(w);
}

/// Comparer for `pol_second_set_club_progress`: side by side on the three codes of the entry written (the First
/// Division's for one of its clubs in the play-off; only the original without an entry).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_POL_SECOND_SET_CLUB_PROGRESS);
    let c = Club(club);
    let first = stage as u8 == 0 && c.division().addr() != 0 && read_usize(c.division().addr()) == read_usize(KEY_CLUB_COMP_POLISH_FIRST_DIVISION);
    let stats = if first { League(comp_by_global(KEY_CLUB_COMP_POLISH_FIRST_DIVISION)).comp_stats() } else { League(this).comp_stats() };
    let e = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if e == 0 || League(this).comp_stats() == 0 || c.division().addr() == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e + comp_stats_club::CURRENT_POSITION, 3)], || o(this, club, stage, current, best, worst), || pol_second_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("pol_second_set_club_progress({:#x}, {:#x}, stage {}, {} {} {}) original={:x?} rust={:x?}", this, club, stage as u8 as i8, current as u8, best as u8, worst as u8, mo, mr));
}

/// Carries out a play-off division's staff records plan into the game's staff records (`G_STAFF_RECORDS`): the title
/// (`exe::staff_records_add_league_champions_record`), promotion (`exe::staff_records_add_promotion_record` with the
/// weight), the play-off place (`exe::staff_records_add_qualified_for_round_record` with `d.qualified`) or relegation
/// (`exe::staff_records_add_relegation_record`); then the row's status (`league_table_row::STATUS`). Returns the result.
pub(crate) unsafe fn play_off_update_staff_records(this: usize, club: usize, status: u32, stage: u32, d: &PlayOffDivision) -> u32 {
    let plan = play_off_record_plan(League(this), Club(club), status as u8, stage as u8, d);
    let records = read_usize(G_STAFF_RECORDS);
    if let Some((record, comp)) = plan.record {
        match record {
            PlayOffRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
            PlayOffRecord::Promotion(weight) => exe::staff_records_add_promotion_record(records, club, comp, weight),
            PlayOffRecord::Qualified => exe::staff_records_add_qualified_for_round_record(records, club, comp, d.qualified.0, d.qualified.1, d.qualified.2),
            PlayOffRecord::Relegation => exe::staff_records_add_relegation_record(records, club, comp),
        }
    }
    if let Some((row, s)) = plan.row {
        covered!("cx13_6 play-off status");
        write_u8(row + league_table_row::STATUS, s);
    }
    plan.result
}

/// Comparer of a play-off division's staff records routine: only the original runs (it adds records); its result and
/// the status of the planned row against the plan.
pub(crate) unsafe fn compare_play_off_staff_records(name: &str, this: usize, club: usize, status: u32, stage: u32, d: &PlayOffDivision, original: impl FnOnce() -> u32) -> u32 {
    let plan = play_off_record_plan(League(this), Club(club), status as u8, stage as u8, d);
    let r = original();
    let row_ok = plan.row.map_or(true, |(row, s)| read_u8(row + league_table_row::STATUS) == s);
    SCOREBOARD.record(r == plan.result && row_ok, || format!("{}({:#x}, {:#x}, status {}, stage {}) original={:#x} rust={:#x} row {:?}", name, this, club, status as u8, stage as u8, r, plan.result, plan.row));
    r
}

/// The play-off text of a Polish club (or of a Scottish one, `format`): the club's short gender byte twice and its
/// short name into the shared buffer (`PRAISE_TEXT_BUFFER`), the buffer set in `text` (`exe::text_set_string`) with the
/// club's link (`exe::text_add_link`, 0x7d5).
pub(crate) unsafe fn play_off_club_text(club_id: u32, format: usize, text: usize) {
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
}

/// The Polish play-off progress code of a First Division club: 1 becomes 12 and 2 becomes 16; any other as it is.
pub(crate) fn polish_play_off_code(v: u8) -> u8 {
    match v {
        1 => 0xc,
        2 => 0x10,
        _ => v,
    }
}

/// The plan of the staff records routine of a play-off division `d`. In the season (stage 0xff), by status: 5 the
/// title, 0 promotion (weight 0x64), 1 the play-off place (the qualified record with `d.qualified`), 3 relegation, all in
/// the division's own competition; the result 0. In the play-off (any other stage), for a club of the division (its
/// division is `d.own_key`) found in its table: the winner (`d.winner`), promotion with weight 0x32 and the row's
/// status 0; otherwise the status 0xfe. For a club of the division above found in the upper table (`d.upper_stage` of
/// the upper division, or its own table): the winner, the status 0xfe (stays up); otherwise relegation from the upper
/// division's competition and the status 3. The play-off result is the value of the club's own key (`own_key` or
/// `upper_key`); a club not found gives 0 and nothing else.
pub(crate) unsafe fn play_off_record_plan(this: League, club: Club, status: u8, stage: u8, d: &PlayOffDivision) -> PlayOffRecordPlan {
    let comp = this.competition().addr();
    let none = PlayOffRecordPlan { record: None, row: None, result: 0 };
    if stage == 0xff {
        let record = match status {
            5 => PlayOffRecord::Champions,
            0 => PlayOffRecord::Promotion(0x64),
            1 => PlayOffRecord::Qualified,
            3 => PlayOffRecord::Relegation,
            _ => return none,
        };
        return PlayOffRecordPlan { record: Some((record, comp)), ..none };
    }
    let upper = League(comp_by_global(d.upper_key));
    let upper = match d.upper_stage {
        Some(k) => League(read_usize(upper.stages() + 4 * k)),
        None => upper,
    };
    if read_usize(club.division().addr()) == read_usize(d.own_key) {
        let Some(row) = table_row_of_club(this.table(), this.club_count() as i16, club.addr()) else { return none };
        let result = read_u32(d.own_key);
        if status == d.winner {
            return PlayOffRecordPlan { record: Some((PlayOffRecord::Promotion(0x32), comp)), row: Some((row, 0)), result };
        }
        return PlayOffRecordPlan { record: None, row: Some((row, 0xfe)), result };
    }
    let Some(row) = table_row_of_club(upper.table(), upper.club_count() as i16, club.addr()) else { return none };
    let result = read_u32(d.upper_key);
    if status == d.winner {
        return PlayOffRecordPlan { record: None, row: Some((row, 0xfe)), result }; // cx13_6: the upper division club stays up
    }
    PlayOffRecordPlan { record: Some((PlayOffRecord::Relegation, club_competition_of_key(d.upper_key))), row: Some((row, 3)), result }
}

/// The club competition record of the competition whose index is at `key` (`G_CLUB_COMP_TABLE`, 0x6b bytes each).
pub(crate) unsafe fn club_competition_of_key(key: usize) -> usize {
    read_usize(G_CLUB_COMP_TABLE).wrapping_add((read_i32(key) as usize).wrapping_mul(0x6b))
}

/// The row of `club` in a table of `n` rows (signed word), or None.
pub(crate) unsafe fn table_row_of_club(table: usize, n: i16, club: usize) -> Option<usize> {
    (0..n.max(0) as usize).map(|k| table + k * league_table_row::SIZE).find(|&row| read_usize(row) == club)
}

/// The Polish Second Division and its play-off against the First Division's final stage.
pub(crate) const POLISH_SECOND_PLAY_OFF: PlayOffDivision = PlayOffDivision {
    own_key: KEY_CLUB_COMP_POLISH_SECOND_DIVISION,
    upper_key: KEY_CLUB_COMP_POLISH_FIRST_DIVISION,
    upper_stage: Some(1),
    winner: 1,
    qualified: (0, 0xa0, 0x28),
};

/// What the staff records routine of a play-off division does (no side effects): the record and the competition
/// record it names, the row whose status it writes with the status, and the result.
pub(crate) struct PlayOffRecordPlan {
    pub(crate) record: Option<(PlayOffRecord, usize)>,
    pub(crate) row: Option<(usize, u8)>,
    pub(crate) result: u32,
}

/// A lower division whose clubs play a promotion play-off against clubs of the division above (the Polish Second
/// Division against the First, the Scottish First against the Premier).
pub(crate) struct PlayOffDivision {
    /// the key of the lower division (its own clubs)
    pub(crate) own_key: usize,
    /// the key of the division above
    pub(crate) upper_key: usize,
    /// the stage of the division above whose table holds its play-off clubs (None: its own table)
    pub(crate) upper_stage: Option<usize>,
    /// the status of a play-off winner
    pub(crate) winner: u8,
    /// the last three arguments of the season's play-off place record (Staff_Records::add_qualified_for_round_record)
    pub(crate) qualified: (u32, u32, u32),
}

/// A staff record of a play-off division's statuses.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum PlayOffRecord {
    Champions,
    Promotion(u32),
    Qualified,
    Relegation,
}

/// Destroys the Polish Second Division (`drop_plain_league` with the vtable 0x96e4b4).
/// Original: `PolSecond::~PolSecond` (0x7cb410, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_pol_second(this: usize) {
    drop_plain_league((League(this)).addr(), 0x96e4b4);
}

/// The scalar deleting destructor of the Polish Second Division (`delete_through`).
/// Original: `PolSecond::scalar_deleting_destructor` (0x7cb3f0, pol_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_pol_second(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7cb410)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_pol_second(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_POL_SECOND)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_pol_second(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_POL_SECOND)(this, flags)
}

/// The next stage of the Polish Second Division: past the last stage, the pol_second.cpp box of line 0x234 and nothing
/// else. Otherwise it waits for the First Division ([`KEY_CLUB_COMP_POLISH_FIRST_DIVISION`]): while that one is not
/// complete (virtual `comp_vtable::CHECK_COMPLETE` with 0, 1) nothing happens; once it is, the First Division's final
/// stage (`league::STAGES`[1]) updates its positions and statuses (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`), the current stage goes up by one and, on reaching 0, the promotion
/// play-off is built (`pol_second_create_play_off_stage`, through its address).
/// Original: `PolSecond::advance_stage` (0x7cc1c0, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_advance_stage(this: usize) {
    let l = League(this);
    if l.current_stage() as i32 >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0xa7860c, 0x234); // pol_second.cpp
    }
    let first = comp_by_global(KEY_CLUB_COMP_POLISH_FIRST_DIVISION);
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(first) + comp_vtable::CHECK_COMPLETE));
    if complete(first, 0, 1) == 0 {
        return;
    }
    covered!("cx13_7 polish second next stage");
    bra_nat_first_call_virtual_no_args(read_usize(League(first).stages() + 4), league_vtable::UPDATE_POSITIONS_AND_STATUS);
    let stage = (l.current_stage() as i32).wrapping_add(1);
    l.set_current_stage(stage as usize);
    if stage == 0 {
        call_on_league(0x7cc290, l); // cx13_7: the promotion play-off
    }
}

/// Comparer for `pol_second_advance_stage`: only the original (it updates the First Division's final stage and may
/// build the play-off); the current stage stays (at the last stage, or with the First Division still playing) or goes
/// up by one.
pub(crate) unsafe extern "thiscall" fn compare_pol_second_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    let last = before >= (l.stage_count() as i32).wrapping_sub(1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_SECOND_ADVANCE_STAGE)(this);
    let after = l.current_stage() as i32;
    SCOREBOARD.record(after == before || (!last && after == before + 1), || format!("pol_second_advance_stage({:#x}) before={} after={}", this, before, after));
}

/// The Polish promotion play-off: the list of its four clubs (calloc `exe::crt_calloc`(4, 4); out of memory, the box of
/// line 0x260 and nothing else) filled by `polish_play_off_clubs`; the round table of stage 0 (virtual
/// `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra, null)); the stage (operator new `exe::crt_operator_new` of 0xb2;
/// Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`(this, 4, the list, the rounds, the competition record, the round table,
/// the year, 0, 1, the extra, 0x14, 0, 0, 0, 0)) into the first stage slot; the list and the round table freed. Without
/// a stage, the box of line 0x28b; otherwise the round is set up (Cup::set_up_round `exe::cup_set_up_round` with 0).
/// The original pushes the rounds, the extra and the year as dwords whose high halves are not set (the schedule writes
/// words); the copy passes them zero-extended (the constructor reads words).
/// Original: `PolSecond::create_play_off_stage` (0x7cc290, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_create_play_off_stage(this: usize) {
    let l = League(this);
    let list = exe::crt_calloc(4, 4);
    if list == 0 {
        return show_error_at(0xa7860c, 0x260);
    }
    covered!("cx13_7 polish play-off");
    for (k, club) in polish_play_off_clubs(l).iter().enumerate() {
        if *club != 0 {
            write_usize(list + 4 * k, *club);
        }
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 0, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 4, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 0, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages(), stage);
    exe::crt_free(list);
    exe::crt_free(table);
    let stage = read_usize(l.stages());
    if stage == 0 {
        return show_error_at(0xa7860c, 0x28b);
    }
    exe::cup_set_up_round(stage, 0);
}

/// Comparer for `pol_second_create_play_off_stage`: only the original (it allocates the stage and draws the round);
/// the stage in the first slot with 4 clubs, the competition record and the planned clubs (as a set: the draw may
/// reorder the ties).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_create_play_off_stage(this: usize) {
    let l = League(this);
    let plan = polish_play_off_clubs(l);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_SECOND_CREATE_PLAY_OFF_STAGE)(this);
    let stage = Cup(read_usize(l.stages()));
    if stage.is_null() {
        SCOREBOARD.record(false, || format!("pol_second_create_play_off_stage({:#x}) without stage", this));
        return;
    }
    let mut found = [0usize; 4];
    for (k, a) in found.iter_mut().enumerate() {
        *a = read_usize(stage.team_table() + 6 * k);
    }
    let (mut x, mut y) = (plan, found);
    x.sort_unstable();
    y.sort_unstable();
    let same = x == y && stage.team_count() == 4 && read_usize(stage.addr() + 4) == l.competition().addr();
    SCOREBOARD.record(same, || format!("pol_second_create_play_off_stage({:#x}) plan={:x?} stage={:#x} list={:x?} count={}", this, plan, stage.addr(), found, stage.team_count()));
}

/// Rule: the Polish Second Division schedule: the season (the main stage) in 34 rounds from 29 July to 27 May of the
/// next year, two of them midweek, or 38 in 2001 (four more midweek rounds); the promotion play-off (stage 0) a single
/// two-legged cup round at the start of June.
///
/// `PolSecond::create_schedule(stage, &rounds, &extra, &is_league)`: at −1, n = 38 when `league::YEAR` is 2001 and 34
/// otherwise; is_league (if asked) = 1, rounds = n, extra = 0, the table of n × 0x41 bytes (`exe::crt_malloc`; none:
/// the pol_second.cpp (0xa7860c) box at line 0xa8 and 0) with the season's rounds (`fra_third_write_league_rounds`; the
/// original's box of line 0x153 for a round count other than n is never reached). At 0: is_league = 0, rounds = 1,
/// extra = 0, the table of 0x68 bytes (the box at line 0x165) with `POL_SECOND_PLAY_OFF_ROUND`
/// (`write_play_off_round`). Any other stage: 0, nothing written.
/// Original: `PolSecond::create_schedule` (0x7cb4a0, pol_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pol_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    match stage as u8 {
        0xff => {
            let table: &[FraThirdLeagueRound] = if l.year() == 0x7d1 { &POL_SECOND_ROUNDS_2001 } else { &POL_SECOND_ROUNDS }; // sbE_7: 38 rounds in 2001
            if !league.is_null() {
                *league = 1;
            }
            *rounds = table.len() as i16;
            *extra = 0;
            let t = exe::crt_malloc(table.len() as u32 * 0x41);
            if t == 0 {
                show_error_at(0xa7860c, 0xa8);
                return 0;
            }
            covered!("sbE_7 polish second division schedule");
            fra_third_write_league_rounds(t, (l.year() as u16) as u32, 0, table);
            t
        }
        0 => {
            if !league.is_null() {
                *league = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa7860c, 0x165);
                return 0;
            }
            covered!("sbE_7 polish play-off round");
            write_play_off_round(l, t, 0, &POL_SECOND_PLAY_OFF_ROUND);
            t
        }
        _ => 0,
    }
}

/// Comparer for `pol_second_create_schedule`: side by side (`compare_staged_schedule`; league rounds, the play-off as
/// cup rounds).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POL_SECOND_CREATE_SCHEDULE);
    let kind = if stage as u8 == 0 { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("pol_second_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, lg| pol_second_create_schedule(this, stage, r, e, lg))
}

/// Rule: the Polish Second Division at career creation: the Polish discipline rule, one stage besides the league (the
/// promotion play-off); with no saved state, the rules, the table, the fixtures, the order, the statistics and the
/// predicted positions (`construct_nation_division`).
/// Original: `PolSecond::PolSecond` (0x7cb1d0, pol_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_pol_second(this: usize, year: u32, record: usize) -> usize {
    covered!("sbE_9 polish second division");
    construct_nation_division(League(this), year, record, &POL_SECOND_DIVISION, || {})
}

/// Comparer for `construct_pol_second`: only the original runs (`compare_nation_division_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_pol_second(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POL_SECOND);
    compare_nation_division_ctor("construct_pol_second", League(this), year, record, &POL_SECOND_DIVISION, || o(this, year, record))
}

/// The four clubs of the Polish promotion play-off, in the list's order: the Second Division rows with status 1 go to
/// slots 0 and 2, the First Division final stage rows with status 2 to slots 1 and 3 (the first found in each to the
/// lower slot, any later one to the upper slot, the last found winning it). Ties 0 × 1 and 2 × 3.
pub(crate) unsafe fn polish_play_off_clubs(this: League) -> [usize; 4] {
    let mut v = [0usize; 4];
    for k in 0..(this.club_count() as i16).max(0) as usize {
        let row = this.table() + k * league_table_row::SIZE;
        if read_u8(row + league_table_row::STATUS) == 1 {
            let slot = if v[0] == 0 { 0 } else { 2 }; // cx13_7: the Second Division's play-off places
            v[slot] = read_usize(row);
        }
    }
    let final_stage = League(read_usize(League(comp_by_global(KEY_CLUB_COMP_POLISH_FIRST_DIVISION)).stages() + 4));
    for k in 0..(final_stage.club_count() as i16).max(0) as i32 {
        if read_u8(exe::league_get_table_row(final_stage, k) + league_table_row::STATUS) == 2 {
            let slot = if v[1] == 0 { 1 } else { 3 };
            v[slot] = read_usize(exe::league_get_table_row(final_stage, k));
        }
    }
    v
}

/// The Polish promotion play-off (stage 0 of the Second Division): one two-legged round of 4 clubs (2 ties) drawn on 28
/// May and played from 3 June of the next year.
pub(crate) const POL_SECOND_PLAY_OFF_ROUND: EngCcCupCupRound = cql10r((0x1c, 4, 1, 6), (3, 5, 1, 5, 1, 0), 0xa0, (0, 0x200, 3), 5, (4, 2, 4, 0), (0, 2, 4), (0, 0, 0));

/// The Polish Second Division in 2001: 38 rounds (date, TV slots).
pub(crate) const POL_SECOND_ROUNDS_2001: [FraThirdLeagueRound; 38] = [
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 1: 5 Aug
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 12 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 3: 19 Aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 26 Aug
    (2, 8, 0, 5, 1, &[(-1, -1, -1)]), // 5: 2 Sep
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 9 Sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 16 Sep
    (20, 8, 0, 2, 2, &[(-1, -1, -1)]), // 8: 20 Sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 9: 30 Sep
    (4, 9, 0, 2, 2, &[(-1, -1, -1)]), // 10: 4 Oct
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 14 Oct
    (18, 9, 0, 2, 2, &[(-1, -1, -1)]), // 12: 18 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 13: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 14: 28 Oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 15: 4 Nov
    (11, 10, 0, 5, 1, &[(-1, -1, -1)]), // 16: 11 Nov
    (18, 10, 0, 5, 1, &[(-1, -1, -1)]), // 17: 18 Nov
    (25, 10, 0, 5, 1, &[(-1, -1, -1)]), // 18: 25 Nov
    (19, 1, 1, 5, 1, &[(-1, -1, -1)]), // 19: 19 Feb (+1 year)
    (23, 1, 1, 2, 2, &[(-1, -1, -1)]), // 20: 23 Feb (+1 year)
    (26, 1, 1, 5, 1, &[(-1, -1, -1)]), // 21: 26 Feb (+1 year)
    (1, 2, 1, 2, 2, &[(-1, -1, -1)]), // 22: 1 Mar (+1 year)
    (4, 2, 1, 5, 1, &[(-1, -1, -1)]), // 23: 4 Mar (+1 year)
    (11, 2, 1, 5, 1, &[(-1, -1, -1)]), // 24: 11 Mar (+1 year)
    (15, 2, 1, 2, 2, &[(-1, -1, -1)]), // 25: 15 Mar (+1 year)
    (18, 2, 1, 5, 1, &[(-1, -1, -1)]), // 26: 18 Mar (+1 year)
    (25, 2, 1, 5, 1, &[(-1, -1, -1)]), // 27: 25 Mar (+1 year)
    (1, 3, 1, 5, 1, &[(-1, -1, -1)]), // 28: 1 Apr (+1 year)
    (8, 3, 1, 5, 1, &[(-1, -1, -1)]), // 29: 8 Apr (+1 year)
    (15, 3, 1, 5, 1, &[(-1, -1, -1)]), // 30: 15 Apr (+1 year)
    (22, 3, 1, 5, 1, &[(-1, -1, -1)]), // 31: 22 Apr (+1 year)
    (29, 3, 1, 5, 1, &[(-1, -1, -1)]), // 32: 29 Apr (+1 year)
    (6, 4, 1, 5, 1, &[(-1, -1, -1)]), // 33: 6 May (+1 year)
    (13, 4, 1, 5, 1, &[(-1, -1, -1)]), // 34: 13 May (+1 year)
    (20, 4, 1, 5, 1, &[(-1, -1, -1)]), // 35: 20 May (+1 year)
    (24, 4, 1, 2, 2, &[(-1, -1, -1)]), // 36: 24 May (+1 year)
    (27, 4, 1, 5, 1, &[(-1, -1, -1)]), // 37: 27 May (+1 year)
];

/// The Polish Second Division from 2002: 34 rounds (date, TV slots).
pub(crate) const POL_SECOND_ROUNDS: [FraThirdLeagueRound; 34] = [
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 1: 5 Aug
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 12 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 3: 19 Aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 26 Aug
    (2, 8, 0, 5, 1, &[(-1, -1, -1)]), // 5: 2 Sep
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 9 Sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 16 Sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 8: 30 Sep
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 9: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 10: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 28 Oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 12: 4 Nov
    (11, 10, 0, 5, 1, &[(-1, -1, -1)]), // 13: 11 Nov
    (18, 10, 0, 5, 1, &[(-1, -1, -1)]), // 14: 18 Nov
    (25, 10, 0, 5, 1, &[(-1, -1, -1)]), // 15: 25 Nov
    (19, 1, 1, 5, 1, &[(-1, -1, -1)]), // 16: 19 Feb (+1 year)
    (26, 1, 1, 5, 1, &[(-1, -1, -1)]), // 17: 26 Feb (+1 year)
    (1, 2, 1, 2, 2, &[(-1, -1, -1)]), // 18: 1 Mar (+1 year)
    (4, 2, 1, 5, 1, &[(-1, -1, -1)]), // 19: 4 Mar (+1 year)
    (11, 2, 1, 5, 1, &[(-1, -1, -1)]), // 20: 11 Mar (+1 year)
    (15, 2, 1, 2, 2, &[(-1, -1, -1)]), // 21: 15 Mar (+1 year)
    (18, 2, 1, 5, 1, &[(-1, -1, -1)]), // 22: 18 Mar (+1 year)
    (25, 2, 1, 5, 1, &[(-1, -1, -1)]), // 23: 25 Mar (+1 year)
    (1, 3, 1, 5, 1, &[(-1, -1, -1)]), // 24: 1 Apr (+1 year)
    (8, 3, 1, 5, 1, &[(-1, -1, -1)]), // 25: 8 Apr (+1 year)
    (15, 3, 1, 5, 1, &[(-1, -1, -1)]), // 26: 15 Apr (+1 year)
    (22, 3, 1, 5, 1, &[(-1, -1, -1)]), // 27: 22 Apr (+1 year)
    (29, 3, 1, 5, 1, &[(-1, -1, -1)]), // 28: 29 Apr (+1 year)
    (6, 4, 1, 5, 1, &[(-1, -1, -1)]), // 29: 6 May (+1 year)
    (13, 4, 1, 5, 1, &[(-1, -1, -1)]), // 30: 13 May (+1 year)
    (20, 4, 1, 5, 1, &[(-1, -1, -1)]), // 31: 20 May (+1 year)
    (24, 4, 1, 2, 2, &[(-1, -1, -1)]), // 32: 24 May (+1 year)
    (27, 4, 1, 5, 1, &[(-1, -1, -1)]), // 33: 27 May (+1 year)
];

/// The Polish Second Division as a nation division: no bench written, the Polish discipline rule, one stage (the
/// promotion play-off); PolSecond::set_up_rules and PolSecond::create_table; pol_second.cpp (0xa7860c).
pub(crate) const POL_SECOND_DIVISION: NationDivision = NationDivision {
    vtable: 0x96e4b4,
    bench: None,
    discipline: discipline_rule::POLAND,
    stages: 1,
    set_up_rules: 0x7cbf40,
    create_table: 0x7cbdf0,
    source_file: 0xa7860c,
    box_lines: [0x48, 0x4f, 0x56, 0x5f, 0x66],
};
