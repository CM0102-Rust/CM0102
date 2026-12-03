use super::*;

/// `ItaSerC2a::update_staff_records_for_status(club, status, stage, _a4, game, _a6)` (virtual +0x44, announced by
/// `announce_team_status`): the Serie C2/A staff records. Returns 0. In the league (stage 0xff), by status: 5, the
/// title (Staff_Records::add_league_champions_record `exe::staff_records_add_league_champions_record`:
/// thiscall(records, club, comp `.competition()`), ret 8); 0, promotion (`FN_STAFF_RECORDS_ADD_PROMOTION_RECORD`:
/// thiscall(records, club, comp, 0x64), ret 0xc); 1, the play-off place
/// (`exe::staff_records_add_qualified_for_round_record`: thiscall(records, club, comp, 0xa0, 0x82, 0x28), ret 0x14); 3,
/// relegation (`FN_STAFF_RECORDS_ADD_RELEGATION_RECORD`: thiscall(records, club, comp), ret 8). In the promotion
/// play-off (stage 0), in the club's first row with status 1, 2 or 0xff: 1 (won), promotion with weight 0x32 and
/// `league_table_row::STATUS` = 0; 2 or 0xff (knocked out), the knock-out record
/// (`exe::staff_records_add_knocked_out_record`: thiscall(records, club, comp, game stage `fixture::ROUND_PREFIX`,
/// round `fixture::ROUND_NAME`, weight), ret 0x14; the weight = comp_util_scale_by_round
/// `exe::comp_util_scale_by_round`: cdecl(0x1e, 0x32, game round `fixture::ROUND_NUMBER`, 2)) and
/// `league_table_row::STATUS` = 0xfe. In the play-out (stage 1): 1 (stayed up), `league_table_row::STATUS` = 0xfe; 2 or
/// 0xff, relegation and `league_table_row::STATUS` = 3.
/// Original: `ItaSerC2a::update_staff_records_for_status` (0x654180, ita_ser_c2a.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, game: usize, _a6: u32) -> u32 {
    let game = Fixture(game);
    let this = League(this);
    let s = status as u8;
    let comp = this.competition().addr();
    let f = stage as u8;
    if f == 0xff {
        match s {
            5 => {
                exe::staff_records_add_league_champions_record(eng_second_staff_records(), club, comp);
            }
            0 => {
                let promotion: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(FN_STAFF_RECORDS_ADD_PROMOTION_RECORD);
                promotion(eng_second_staff_records(), club, comp, 0x64);
            }
            1 => {
                covered!("cqk_5 c2a play-off place");
                exe::staff_records_add_qualified_for_round_record(eng_second_staff_records(), club, comp, 0xa0, 0x82, 0x28);
            }
            3 => {
                covered!("cqk_5 relegation in c2a");
                let cair: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_STAFF_RECORDS_ADD_RELEGATION_RECORD);
                cair(eng_second_staff_records(), club, comp); // cqk5: relegation by the C2/A table
            }
            _ => {}
        }
        return 0;
    }
    if f > 1 {
        return 0;
    }
    let n = this.club_count() as i32;
    let mut i: i32 = 0;
    while i < n {
        let row = this.table() + (i as usize) * league_table_row::SIZE;
        if read_usize(row) == club {
            if f == 0 {
                match s {
                    1 => {
                        let promotion: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(FN_STAFF_RECORDS_ADD_PROMOTION_RECORD);
                        promotion(eng_second_staff_records(), club, comp, 0x32);
                        write_u8(this.table() + (i as usize) * league_table_row::SIZE + league_table_row::STATUS, 0);
                        return 0;
                    }
                    2 | 0xff => {
                        let weight = exe::comp_util_scale_by_round(0x1e, 0x32, game.round_number() as u16 as u32, 2) as u32;
                        // simplification: the original pushes the match’s stage (+0x32) and round (+0x30) as words in
                        // registers with garbage in the high 16 bits; 0x86c000 only reads the words.
                        exe::staff_records_add_knocked_out_record(eng_second_staff_records(), club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
                        write_u8(this.table() + (i as usize) * league_table_row::SIZE + league_table_row::STATUS, 0xfe);
                        return 0;
                    }
                    _ => {}
                }
            } else {
                match s {
                    1 => {
                        write_u8(this.table() + (i as usize) * league_table_row::SIZE + league_table_row::STATUS, 0xfe);
                        return 0;
                    }
                    2 | 0xff => {
                        let cair: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_STAFF_RECORDS_ADD_RELEGATION_RECORD);
                        cair(eng_second_staff_records(), club, comp);
                        write_u8(this.table() + (i as usize) * league_table_row::SIZE + league_table_row::STATUS, 3);
                        return 0;
                    }
                    _ => {}
                }
            }
        }
        i += 1;
    }
    0
}

/// Writes the news text of a club's fate in a Serie C1 or C2 group (the five groups share it at virtual +0x48).
///
/// With a news body (`news`), the base text (`exe::comp_build_fate_news_text`) with a7 = 0. Without one: outcome 1 in
/// stage 0 (the promotion play-off won), "{club} win promotion"; outcome 0xff in stage 1 (the relegation play-out lost),
/// "{club} relegated"; both with the club's short name and gender byte (`group_qualify_text`: the shared buffer, the
/// Text and the club's link 0x7d5). Any other outcome or stage: the base text with a7 = 0 and no news. The outcome and
/// the stage are compared as bytes; the base text gets them as the caller passed them.
/// Original: `ItaSerC2a::build_fate_news_text` (0x654390, ita_ser_c2a.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn ita_ser_c_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, news, text);
    }
    covered!("cx11_10 serie c own fate text");
    match (outcome as u8, stage as u8) {
        (1, 0) => group_qualify_text(club_id, WIN_PROMOTION_TEXT, text), // cx11_10: the play-off winner goes up
        (0xff, 1) => group_qualify_text(club_id, RELEGATED_TEXT, text),
        _ => exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, 0, text),
    }
}

/// Comparer for `ita_ser_c_build_fate_news_text`: the two text-only paths side by side (`compare_text_writer`; with the
/// CM_TEXTO_NOTICIAS mode); the base text only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ITA_SER_C_BUILD_FATE_NEWS_TEXT);
    let own = matches!((outcome as u8, stage as u8), (1, 0) | (0xff, 1));
    if news != 0 || text == 0 || !own {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| ita_ser_c_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("ita_ser_c_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

/// The fate text of a club that goes through its group (`format`: "{club} qualify for the semi final/final"), with the
/// club's short name (gender byte +0x52) and link (0x7d5).
pub(crate) unsafe fn group_qualify_text(club_id: u32, format: usize, text: usize) {
    covered!("cx04_5 group qualify text");
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
}

/// "{club} win promotion" (langlib template with the club's short name and gender).
pub(crate) const WIN_PROMOTION_TEXT: usize = 0x989c18;

/// "{club} relegated".
pub(crate) const RELEGATED_TEXT: usize = 0x987564;

/// Destroys the Italian Serie C2/A (`drop_stage_league_unchecked` with the vtable 0x96c69c): the table, the round
/// table, the stages up to the current one, the stage vector (not tested nor cleared) and the statistics, then the
/// league base.
/// Original: `ItaSerC2a::~ItaSerC2a` (0x6530e0, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_c2a(this: usize) {
    covered!("cx11_1 serie c2 destroyed");
    drop_stage_league_unchecked(League(this), 0x96c69c);
}

/// The scalar deleting destructor of the Italian Serie C2/A (`delete_through`).
/// Original: `ItaSerC2a::scalar_deleting_destructor` (0x6530c0, ita_ser_c2a.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_c2a(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x6530e0)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_c2a(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ITA_SER_C2A)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_c2a(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ITA_SER_C2A)(this, flags)
}

/// Builds the Italian Serie C2/A (`construct_italian_division`): the league base, the database record, the vtable, the
/// year and discipline rule 0x11; with no saved state, stage 0xff, current stage −1, 2 stages (an 8-byte stage vector),
/// the rules, the table, the real 2001/02 calendar by club names, the fixtures, the order, the statistics and the
/// predicted positions. Each step that returns 0 shows its error box (ita_ser_c2a.cpp, lines 0x49, 0x50, 0x5a, 0x63 and
/// 0x6a) and stops. Returns this.
/// Original: `ItaSerC2a::ItaSerC2a` (0x652e90, ita_ser_c2a.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c2a(this: usize, year: u32, record: usize) -> usize {
    covered!("cx11_2 serie c2 built");
    construct_italian_division(League(this), year, record, &SERIE_C2A_DIVISION)
}

/// Comparer for `construct_ita_ser_c2a`: only the original runs (it allocates), checked by `compare_italian_constructor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c2a(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_SER_C2A);
    compare_italian_constructor("construct_ita_ser_c2a", League(this), year, record, &SERIE_C2A_DIVISION, || o(this, year, record))
}

/// Serie C2/A has 18 clubs, those whose division is `KEY_CLUB_COMP_ITALIAN_SERIE_C2_A`, in database order; no prize
/// fund and no TV money (`ita_ser_a_fill_league_table`: out of memory the ita_ser_c2a.cpp box of line 0x1bd). Returns 1
/// when the table filled up, otherwise 0.
/// Original: `ItaSerC2a::create_table` (0x653a90, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_create_table(this: usize) -> u32 {
    covered!("cx11_3 serie c2 a table");
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea654, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A).unwrap_or(false) as u32
}

/// Comparer for `ita_ser_c2a_create_table`: only the original runs (it allocates), against the plan
/// (`ita_ser_a_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2A_CREATE_TABLE);
    ita_ser_a_compare_league_table("ita_ser_c2a_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, None, || o(this))
}

/// Sets up the Serie C2/A rules (`serie_c2_rules`) and builds the main-stage round table through virtual +0x3c into
/// +0xba (`ita_ser_a_apply_league_rules`); returns 1. Above it the id of `KEY_CLUB_COMP_ITALIAN_SERIE_C1_B` and below
/// it the id of `KEY_CLUB_COMP_ITALIAN_SERIE_C2_B`: the Italian divisions are linked as one list (A, B, C1/A, C1/B,
/// C2/A, C2/B, C2/C; `league::LOWER_DIVISION_ID` the next, `league::UPPER_DIVISION_ID` the previous), which
/// `all_stages_complete` walks from the top.
/// Original: `ItaSerC2a::set_up_rules` (0x653b90, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_set_up_rules(this: usize) -> u32 {
    covered!("cx11_3 serie c2 rules");
    ita_ser_a_apply_league_rules(League(this), &serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C1_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B))
}

/// Comparer for `ita_ser_c2a_set_up_rules`: a dry run side by side on the written fields (`ita_ser_a_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2A_SET_UP_RULES);
    let rules = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C1_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B);
    ita_ser_a_compare_league_rules("ita_ser_c2a_set_up_rules", League(this), rules, || o(this), || ita_ser_c2a_set_up_rules(this))
}

/// The Serie C2/A schedule, the same as Serie C1's (`create_c1_schedule`, checked instruction by instruction: only the
/// source file changes; the box lines are C1/A's). By stage: −1, the league (34 rounds from 5 September to 7 May, extra
/// 0); 0, the promotion play-off (2 two-legged rounds, the semi-finals on 21 and 28 May and the final on 4 and 11 June,
/// extra 0xa0); 1, the relegation play-out (1 two-legged round on the semi-final dates, extra 0); any other stage
/// returns 0 and writes nothing. Out of memory: the ita_ser_c2a.cpp box of the stage's line (0xab, 0x155, 0x18f) and 0.
/// Original: `ItaSerC2a::create_schedule` (0x6531a0, ita_ser_c2a.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    covered!("cx11_5 serie c2 schedule");
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea654, rows: [0xab, 0x155, 0x18f] }) // cx11_5: the C2/A schedule
}

/// Comparer for `ita_ser_c2a_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ITA_SER_C2A_CREATE_SCHEDULE);
    compare_c1_schedule("ita_ser_c2a_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c2a_create_schedule(this, stage, r, e, l))
}

/// The season turnover of Serie C2/A: the season archived in the statistics, the table, the round dates and the stages
/// cleared, the year moved on by one and the rules, the table, the fixtures and the order rebuilt; then the predicted
/// positions, the board expectations and the referee renewal.
///
/// Serie C1/A's turnover (`ita_ser_c1a_start_new_season`, checked instruction by instruction: only the table routine
/// and the source file change; the box lines 0x220, 0x227, 0x22d and 0x234 are the same): `league::SEASON_CLOSED` = 0,
/// `rebuild_season` with ItaSerC2a::create_table (0x653a90) and `set_expectations_and_renew_officials`, whose eax it
/// returns. After a box the copy returns 0 (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `ItaSerC2a::start_new_season` (0x653c40, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x653a90, 0x9ea654, [0x220, 0x227, 0x22d, 0x234], 1) { // cx11_6: the turnover of Serie C2 A
        return 0;
    }
    covered!("cx11_6 Serie C2 rollover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_c2a_start_new_season`: only the original runs (it frees and rebuilds the league); the year
/// must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2A_START_NEW_SEASON);
    compare_state_league_new_season("ita_ser_c2a_start_new_season", League(this), || o(this))
}

/// The Serie C2/A stage advance (`ita_ser_c1a_advance_stage_cql5_advance_stage`, Serie C1's body, checked instruction
/// by instruction): at the last stage the ita_ser_c2a.cpp box of line 0x251; otherwise the next stage and, on reaching
/// stage 0 (the league is over), the play-off and the play-out (`ita_ser_c2a_create_play_off_stages`, 0x653e90).
/// Original: `ItaSerC2a::advance_stage` (0x653e00, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_advance_stage(this: usize) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea654, 0x251, 0x653e90)
}

/// The Serie C2/A end-of-league stages (`create_serie_c2_playoff_stages`, ita_ser_c2a.cpp box lines 0x276, 0x28a and
/// 0x2ad): 2nd v 5th and 3rd v 4th play the promotion play-off; 14th v 17th and 15th v 16th play the relegation play-out.
/// Original: `ItaSerC2a::create_play_off_stages` (0x653e90, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_create_play_off_stages(this: usize) {
    create_serie_c2_playoff_stages(League(this), 0x9ea654, [0x276, 0x28a, 0x2ad])
}

/// Comparer for `ita_ser_c2a_advance_stage`: side by side on `league::CURRENT_STAGE` when no stage is created, else
/// only the original (`ita_ser_c1a_compare_advance_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2A_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_c2a_advance_stage", League(this), || o(this), || ita_ser_c2a_advance_stage(this))
}

/// Comparer for `ita_ser_c2a_create_play_off_stages`: only the original (`compare_serie_c2_playoff_stages`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_create_play_off_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2A_CREATE_PLAY_OFF_STAGES);
    compare_serie_c2_playoff_stages("ita_ser_c2a_create_play_off_stages", League(this), || o(this))
}

/// The club's place forecast in Serie C2/A, the same rule as Serie C1's (`set_c1_club_progress`, checked instruction by
/// instruction, jump tables included): in the league, best and worst place become bands (2 to 5, the promotion
/// play-off: best 2, worst 5; 14 to 17, the play-out: best 14, worst 17); in the play-off, the three places + 1; in the
/// play-out, best 1 becomes 14 and 2 becomes 16; written to the club's entry in the competition statistics (current,
/// best, worst).
/// Original: `ItaSerC2a::set_club_progress` (0x6544b0, ita_ser_c2a.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx11_9 serie c2 progress");
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8) // cx11_9: the C2/A progress
}

/// Comparer for `ita_ser_c2a_set_club_progress`: side by side on the 3 bytes of the club's entry
/// (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_SER_C2A_SET_CLUB_PROGRESS);
    compare_c1_club_progress("ita_ser_c2a_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c2a_set_club_progress(this, club, stage, current, best, worst))
}

/// The 2001/02 Serie C2/A: the 306 matches (34 rounds of 9) fixed by club name (`set_up_fixed_fixtures_body`, Serie
/// C1's body, checked instruction by instruction: only the table, the source file and the box line 0x3ce change); with a
/// name missing from the database the list is dropped and the league draws its schedule.
/// Original: `ItaSerC2a::set_up_fixed_fixtures` (0x6545c0, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_set_up_fixed_fixtures(this: usize) {
    covered!("cx11_11 serie c2 fixed calendar");
    set_up_fixed_fixtures_body(League(this), &SERIE_C2A_FIXTURES, 0x9ea654, 0x3ce)
}

/// Comparer for `ita_ser_c2a_set_up_fixed_fixtures`: only the original runs (it allocates); afterwards the list is either dropped or has every
/// fixture with both clubs found (`fra_first_compare_fixed_fixtures`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_set_up_fixed_fixtures(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2A_SET_UP_FIXED_FIXTURES);
    fra_first_compare_fixed_fixtures("ita_ser_c2a_set_up_fixed_fixtures", League(this), || o(this))
}

/// The rule writes of a Serie C2 group (offset, size, value): Serie C1/A's (`serie_c1a_rules`, checked instruction by
/// instruction) with the division above read from `above` and the one below from `below`: the common Italian rules
/// (`italian_common_rules`), 2 legs, 3 points for a win, tie-breaks 1 and 2 (the third code 0 ends the list), 1
/// promoted, 4 in the promotion play-off, 4 in the relegation play-out and 1 relegated.
pub(crate) unsafe fn serie_c2_rules(this: usize, above: usize, below: usize) -> Vec<(usize, u8, u32)> {
    let mut v = italian_common_rules(League(this));
    v.extend_from_slice(&[(league::LEGS, 2, 2), (league::WIN_POINTS, 1, 3)]); // cx11_3: the C2 gives 3 points per win
    v.extend_from_slice(&[(league::TIEBREAKS + 2, 1, 0), (league::PROMOTED_COUNT, 1, 1), (league::PROMOTION_PLAYOFF_COUNT, 1, 4),
                          (league::RELEGATION_PLAYOFF_COUNT, 1, 4), (league::RELEGATED_COUNT, 1, 1)]);
    v.extend_from_slice(&[(league::UPPER_DIVISION_ID, 4, read_usize(above) as u32), (league::LOWER_DIVISION_ID, 4, read_usize(below) as u32)]);
    v
}

/// Builds the two end-of-league stages of a Serie C2 group: the promotion play-off and the relegation play-out, each a
/// Cup_Stage with its first-round draw. Serie C1's `create_end_of_league_stages` without the Super Cup step (the C2
/// champion goes nowhere else), with the lists always freed list first. The body of
/// `ita_ser_c2a_create_play_off_stages` and `ita_ser_c2b_create_playoff_stages`, identical but for the source file and
/// the box lines.
///
/// 1) The 4-club list (`exe::crt_malloc` of 0x10; out of memory the box for line `rows[0]` and return) with the clubs of
/// the play-off rows (`PROMOTION_PLAYOFF_ROWS`: 5th, 2nd, 4th, 3rd, for 2nd v 5th and 3rd v 4th).
///
/// 2) The stage 0 schedule (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra, 0); returns the template;
/// `rounds` and `extra` are words).
///
/// 3) The stage (`exe::crt_operator_new` of 0xb2 and Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`, 15 arguments,
/// thiscall, ret 0x3c: the league, the clubs (`league::PROMOTION_PLAYOFF_COUNT`, signed byte), the list, the rounds,
/// the competition record, the template, the year, 0, 1, the `extra`, 0x14, 0, 0, 0 and the table positions of the 4
/// (local 4-byte record: 4, 1, 3, 2)) goes to stage slot 0; no stage: the box for line `rows[1]` and return; otherwise
/// the first-round draw (`exe::cup_set_up_round`(stage, 0)) and the template freed.
///
/// 4) The same with stage 1 and the play-out clubs (`PLAYOUT_ROWS`: 17th, 14th, 16th, 15th; positions 16, 13, 15, 14
/// and 1, 1 in the two bytes) into stage slot 1; the list and the template freed; no stage: the box for line
/// `rows[2]`; otherwise the first-round draw and `league::CURRENT_STAGE` = 1.
///
/// The high bits of the words the original pushes as dwords (the clubs, the rounds, the year and the `extra`) are
/// garbage from the stack or other registers; the constructor reads only the word, and the copy passes zero there.
pub(crate) unsafe fn create_serie_c2_playoff_stages(this: League, file: usize, rows: [u32; 3]) {
    let new_cup_stage: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut u32, *mut u32, u32) -> usize =
        core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(file, rows[0]);
        return;
    }
    for (k, &i) in PROMOTION_PLAYOFF_ROWS.iter().enumerate() {
        write_usize(list + k * 4, ita_ser_c1a_league_row_club(this, i));
    }
    let clubs = (this.promotion_playoff_count() as i8) as i16 as u16 as u32;
    let year = (this.year() as u16) as u32;
    let record = this.competition().addr();
    let (mut rounds, mut extra) = (0u32, 0u32);
    let template = schedule(this.addr(), 0, &mut rounds, &mut extra, 0);
    let positions: [u8; 4] = [4, 1, 3, 2]; // cx11_7: the play-off positions
    let mut stage = exe::crt_operator_new(0xb2);
    if stage != 0 {
        stage = new_cup_stage(stage, this.addr(), clubs, list, rounds & 0xffff, record, template, year, 0, 1, extra & 0xffff, 0x14, 0, 0, 0, positions.as_ptr());
    }
    write_usize(this.stages(), stage);
    if read_usize(this.stages()) == 0 {
        show_error_at(file, rows[1]);
        return;
    }
    exe::cup_set_up_round(read_usize(this.stages()), 0);
    exe::crt_free(template);
    let (mut rounds, mut extra) = (0u32, 0u32);
    let template = schedule(this.addr(), 1, &mut rounds, &mut extra, 0);
    for (k, &i) in PLAYOUT_ROWS.iter().enumerate() {
        write_usize(list + k * 4, ita_ser_c1a_league_row_club(this, i));
    }
    let positions: [u8; 4] = [0x10, 0xd, 0xf, 0xe]; // cx11_7: the play-out positions
    let mut stage = exe::crt_operator_new(0xb2);
    if stage != 0 {
        stage = new_cup_stage(stage, this.addr(), clubs, list, rounds & 0xffff, record, template, year, 1, 1, extra & 0xffff, 0x14, 0, 0, 0, positions.as_ptr());
    }
    write_usize(this.stages() + 4, stage);
    exe::crt_free(list);
    exe::crt_free(template);
    if read_usize(this.stages() + 4) == 0 {
        show_error_at(file, rows[2]);
        return;
    }
    covered!("cx11_7 serie c2 play-off and play-out");
    exe::cup_set_up_round(read_usize(this.stages() + 4), 0);
    this.set_current_stage(1);
}

/// The comparer of the Serie C2 end-of-league stages: they allocate and draw, so only the original runs; afterwards
/// both stage slots must hold a stage and `league::CURRENT_STAGE` must be 1.
pub(crate) unsafe fn compare_serie_c2_playoff_stages(name: &str, this: League, original: impl FnOnce()) {
    original();
    let stages = this.stages();
    let ok = stages != 0 && read_usize(stages) != 0 && read_usize(stages + 4) != 0 && this.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("{}({:#x}): stages {:#x}, +0x30 = {}", name, this.addr(), stages, this.current_stage() as i32));
}

/// What the Serie C2/A constructor passes to `construct_italian_division`: the vtable, the league and 2 stages (the
/// promotion play-off and the relegation play-out), its rules, table and real 2001/02 calendar, the source file and the
/// box lines (the same as Serie C1/A's).
pub(crate) const SERIE_C2A_DIVISION: ItalianDivision = ItalianDivision {
    vtabela: 0x96c69c,
    series: false,
    stages: 2,
    rules: 0x653b90,
    table: 0x653a90,
    fixed: 0x6545c0, // cx11_2: the real 2001/02 C2/A calendar
    file: 0x9ea654,
    rows: [0x49, 0x50, 0x5a, 0x63, 0x6a],
};

/// The 306 fixed matches of the 2001/02 Serie C2/A (day, month with 0 = January, year, home, away), with the club
/// names in the exe's `.rdata`, in the original routine's order (extracted from the disassembly and checked: the vector
/// positions go in steps of 16; the same extraction gives back `C1A_FIXTURES` exactly).
pub(crate) const SERIE_C2A_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea744, 0x9ea750), // Cremonese × Poggibonsi
    (2, 8, 2001, 0x9ea730, 0x9ea738), // Legnano × Alessandria
    (2, 8, 2001, 0x9ea71c, 0x9ea724), // Meda × Viareggio
    (2, 8, 2001, 0x9ea704, 0x9ea710), // Montevarchi × Castelnuovo
    (2, 8, 2001, 0x9ea6f4, 0x9ea6fc), // Pavia × Prato
    (2, 8, 2001, 0x9ea6dc, 0x9ea6e8), // Pro Sesto × Biellese
    (2, 8, 2001, 0x9ea6bc, 0x9ea6cc), // Pro Vercelli × Sangiovannese
    (2, 8, 2001, 0x9ea6a8, 0x9ea6b4), // Rondinella × Novara
    (2, 8, 2001, 0x9ea690, 0x9ea69c), // Valenzana × Pro Patria
    (9, 8, 2001, 0x9ea738, 0x9ea6bc), // Alessandria × Pro Vercelli
    (9, 8, 2001, 0x9ea6e8, 0x9ea71c), // Biellese × Meda
    (9, 8, 2001, 0x9ea710, 0x9ea6a8), // Castelnuovo × Rondinella
    (9, 8, 2001, 0x9ea6b4, 0x9ea744), // Novara × Cremonese
    (9, 8, 2001, 0x9ea750, 0x9ea730), // Poggibonsi × Legnano
    (9, 8, 2001, 0x9ea6fc, 0x9ea6dc), // Prato × Pro Sesto
    (9, 8, 2001, 0x9ea69c, 0x9ea704), // Pro Patria × Montevarchi
    (9, 8, 2001, 0x9ea6cc, 0x9ea6f4), // Sangiovannese × Pavia
    (9, 8, 2001, 0x9ea724, 0x9ea690), // Viareggio × Valenzana
    (16, 8, 2001, 0x9ea710, 0x9ea69c), // Castelnuovo × Pro Patria
    (16, 8, 2001, 0x9ea744, 0x9ea6dc), // Cremonese × Pro Sesto
    (16, 8, 2001, 0x9ea730, 0x9ea6cc), // Legnano × Sangiovannese
    (16, 8, 2001, 0x9ea71c, 0x9ea738), // Meda × Alessandria
    (16, 8, 2001, 0x9ea704, 0x9ea750), // Montevarchi × Poggibonsi
    (16, 8, 2001, 0x9ea6f4, 0x9ea6e8), // Pavia × Biellese
    (16, 8, 2001, 0x9ea6bc, 0x9ea6fc), // Pro Vercelli × Prato
    (16, 8, 2001, 0x9ea6a8, 0x9ea724), // Rondinella × Viareggio
    (16, 8, 2001, 0x9ea690, 0x9ea6b4), // Valenzana × Novara
    (23, 8, 2001, 0x9ea738, 0x9ea6a8), // Alessandria × Rondinella
    (23, 8, 2001, 0x9ea6e8, 0x9ea690), // Biellese × Valenzana
    (23, 8, 2001, 0x9ea6b4, 0x9ea710), // Novara × Castelnuovo
    (23, 8, 2001, 0x9ea750, 0x9ea6bc), // Poggibonsi × Pro Vercelli
    (23, 8, 2001, 0x9ea6fc, 0x9ea730), // Prato × Legnano
    (23, 8, 2001, 0x9ea69c, 0x9ea71c), // Pro Patria × Meda
    (23, 8, 2001, 0x9ea6dc, 0x9ea6f4), // Pro Sesto × Pavia
    (23, 8, 2001, 0x9ea6cc, 0x9ea744), // Sangiovannese × Cremonese
    (23, 8, 2001, 0x9ea724, 0x9ea704), // Viareggio × Montevarchi
    (30, 8, 2001, 0x9ea710, 0x9ea71c), // Castelnuovo × Meda
    (30, 8, 2001, 0x9ea744, 0x9ea724), // Cremonese × Viareggio
    (30, 8, 2001, 0x9ea730, 0x9ea6e8), // Legnano × Biellese
    (30, 8, 2001, 0x9ea704, 0x9ea6b4), // Montevarchi × Novara
    (30, 8, 2001, 0x9ea6f4, 0x9ea750), // Pavia × Poggibonsi
    (30, 8, 2001, 0x9ea6fc, 0x9ea6cc), // Prato × Sangiovannese
    (30, 8, 2001, 0x9ea6bc, 0x9ea69c), // Pro Vercelli × Pro Patria
    (30, 8, 2001, 0x9ea6a8, 0x9ea6dc), // Rondinella × Pro Sesto
    (30, 8, 2001, 0x9ea690, 0x9ea738), // Valenzana × Alessandria
    (7, 9, 2001, 0x9ea738, 0x9ea710), // Alessandria × Castelnuovo
    (7, 9, 2001, 0x9ea6e8, 0x9ea6a8), // Biellese × Rondinella
    (7, 9, 2001, 0x9ea71c, 0x9ea704), // Meda × Montevarchi
    (7, 9, 2001, 0x9ea6f4, 0x9ea730), // Pavia × Legnano
    (7, 9, 2001, 0x9ea750, 0x9ea6fc), // Poggibonsi × Prato
    (7, 9, 2001, 0x9ea69c, 0x9ea744), // Pro Patria × Cremonese
    (7, 9, 2001, 0x9ea6dc, 0x9ea6bc), // Pro Sesto × Pro Vercelli
    (7, 9, 2001, 0x9ea6cc, 0x9ea690), // Sangiovannese × Valenzana
    (7, 9, 2001, 0x9ea724, 0x9ea6b4), // Viareggio × Novara
    (14, 9, 2001, 0x9ea710, 0x9ea6dc), // Castelnuovo × Pro Sesto
    (14, 9, 2001, 0x9ea744, 0x9ea71c), // Cremonese × Meda
    (14, 9, 2001, 0x9ea730, 0x9ea724), // Legnano × Viareggio
    (14, 9, 2001, 0x9ea704, 0x9ea6a8), // Montevarchi × Rondinella
    (14, 9, 2001, 0x9ea6b4, 0x9ea69c), // Novara × Pro Patria
    (14, 9, 2001, 0x9ea750, 0x9ea6cc), // Poggibonsi × Sangiovannese
    (14, 9, 2001, 0x9ea6fc, 0x9ea738), // Prato × Alessandria
    (14, 9, 2001, 0x9ea6bc, 0x9ea6e8), // Pro Vercelli × Biellese
    (14, 9, 2001, 0x9ea690, 0x9ea6f4), // Valenzana × Pavia
    (21, 9, 2001, 0x9ea6e8, 0x9ea750), // Biellese × Poggibonsi
    (21, 9, 2001, 0x9ea71c, 0x9ea6b4), // Meda × Novara
    (21, 9, 2001, 0x9ea6f4, 0x9ea6bc), // Pavia × Pro Vercelli
    (21, 9, 2001, 0x9ea69c, 0x9ea6fc), // Pro Patria × Prato
    (21, 9, 2001, 0x9ea6dc, 0x9ea738), // Pro Sesto × Alessandria
    (21, 9, 2001, 0x9ea6a8, 0x9ea730), // Rondinella × Legnano
    (21, 9, 2001, 0x9ea6cc, 0x9ea704), // Sangiovannese × Montevarchi
    (21, 9, 2001, 0x9ea690, 0x9ea744), // Valenzana × Cremonese
    (21, 9, 2001, 0x9ea724, 0x9ea710), // Viareggio × Castelnuovo
    (28, 9, 2001, 0x9ea738, 0x9ea6e8), // Alessandria × Biellese
    (28, 9, 2001, 0x9ea710, 0x9ea690), // Castelnuovo × Valenzana
    (28, 9, 2001, 0x9ea744, 0x9ea6a8), // Cremonese × Rondinella
    (28, 9, 2001, 0x9ea730, 0x9ea704), // Legnano × Montevarchi
    (28, 9, 2001, 0x9ea71c, 0x9ea6f4), // Meda × Pavia
    (28, 9, 2001, 0x9ea6b4, 0x9ea6fc), // Novara × Prato
    (28, 9, 2001, 0x9ea750, 0x9ea69c), // Poggibonsi × Pro Patria
    (28, 9, 2001, 0x9ea6cc, 0x9ea6dc), // Sangiovannese × Pro Sesto
    (28, 9, 2001, 0x9ea724, 0x9ea6bc), // Viareggio × Pro Vercelli
    (4, 10, 2001, 0x9ea6e8, 0x9ea6cc), // Biellese × Sangiovannese
    (4, 10, 2001, 0x9ea704, 0x9ea744), // Montevarchi × Cremonese
    (4, 10, 2001, 0x9ea6f4, 0x9ea724), // Pavia × Viareggio
    (4, 10, 2001, 0x9ea6fc, 0x9ea710), // Prato × Castelnuovo
    (4, 10, 2001, 0x9ea69c, 0x9ea738), // Pro Patria × Alessandria
    (4, 10, 2001, 0x9ea6dc, 0x9ea750), // Pro Sesto × Poggibonsi
    (4, 10, 2001, 0x9ea6bc, 0x9ea6b4), // Pro Vercelli × Novara
    (4, 10, 2001, 0x9ea6a8, 0x9ea71c), // Rondinella × Meda
    (4, 10, 2001, 0x9ea690, 0x9ea730), // Valenzana × Legnano
    (11, 10, 2001, 0x9ea738, 0x9ea750), // Alessandria × Poggibonsi
    (11, 10, 2001, 0x9ea710, 0x9ea6cc), // Castelnuovo × Sangiovannese
    (11, 10, 2001, 0x9ea744, 0x9ea6f4), // Cremonese × Pavia
    (11, 10, 2001, 0x9ea730, 0x9ea6bc), // Legnano × Pro Vercelli
    (11, 10, 2001, 0x9ea71c, 0x9ea6fc), // Meda × Prato
    (11, 10, 2001, 0x9ea704, 0x9ea690), // Montevarchi × Valenzana
    (11, 10, 2001, 0x9ea6b4, 0x9ea6dc), // Novara × Pro Sesto
    (11, 10, 2001, 0x9ea6a8, 0x9ea69c), // Rondinella × Pro Patria
    (11, 10, 2001, 0x9ea724, 0x9ea6e8), // Viareggio × Biellese
    (18, 10, 2001, 0x9ea744, 0x9ea710), // Cremonese × Castelnuovo
    (18, 10, 2001, 0x9ea6f4, 0x9ea704), // Pavia × Montevarchi
    (18, 10, 2001, 0x9ea750, 0x9ea6b4), // Poggibonsi × Novara
    (18, 10, 2001, 0x9ea6fc, 0x9ea6e8), // Prato × Biellese
    (18, 10, 2001, 0x9ea69c, 0x9ea724), // Pro Patria × Viareggio
    (18, 10, 2001, 0x9ea6dc, 0x9ea730), // Pro Sesto × Legnano
    (18, 10, 2001, 0x9ea6bc, 0x9ea71c), // Pro Vercelli × Meda
    (18, 10, 2001, 0x9ea6cc, 0x9ea738), // Sangiovannese × Alessandria
    (18, 10, 2001, 0x9ea690, 0x9ea6a8), // Valenzana × Rondinella
    (25, 10, 2001, 0x9ea738, 0x9ea6f4), // Alessandria × Pavia
    (25, 10, 2001, 0x9ea6e8, 0x9ea69c), // Biellese × Pro Patria
    (25, 10, 2001, 0x9ea710, 0x9ea750), // Castelnuovo × Poggibonsi
    (25, 10, 2001, 0x9ea730, 0x9ea744), // Legnano × Cremonese
    (25, 10, 2001, 0x9ea71c, 0x9ea690), // Meda × Valenzana
    (25, 10, 2001, 0x9ea704, 0x9ea6bc), // Montevarchi × Pro Vercelli
    (25, 10, 2001, 0x9ea6b4, 0x9ea6cc), // Novara × Sangiovannese
    (25, 10, 2001, 0x9ea6a8, 0x9ea6fc), // Rondinella × Prato
    (25, 10, 2001, 0x9ea724, 0x9ea6dc), // Viareggio × Pro Sesto
    (2, 11, 2001, 0x9ea738, 0x9ea724), // Alessandria × Viareggio
    (2, 11, 2001, 0x9ea6e8, 0x9ea6b4), // Biellese × Novara
    (2, 11, 2001, 0x9ea730, 0x9ea69c), // Legnano × Pro Patria
    (2, 11, 2001, 0x9ea6f4, 0x9ea710), // Pavia × Castelnuovo
    (2, 11, 2001, 0x9ea750, 0x9ea6a8), // Poggibonsi × Rondinella
    (2, 11, 2001, 0x9ea6fc, 0x9ea704), // Prato × Montevarchi
    (2, 11, 2001, 0x9ea6dc, 0x9ea690), // Pro Sesto × Valenzana
    (2, 11, 2001, 0x9ea6bc, 0x9ea744), // Pro Vercelli × Cremonese
    (2, 11, 2001, 0x9ea6cc, 0x9ea71c), // Sangiovannese × Meda
    (9, 11, 2001, 0x9ea710, 0x9ea730), // Castelnuovo × Legnano
    (9, 11, 2001, 0x9ea744, 0x9ea6e8), // Cremonese × Biellese
    (9, 11, 2001, 0x9ea71c, 0x9ea750), // Meda × Poggibonsi
    (9, 11, 2001, 0x9ea704, 0x9ea6dc), // Montevarchi × Pro Sesto
    (9, 11, 2001, 0x9ea6b4, 0x9ea738), // Novara × Alessandria
    (9, 11, 2001, 0x9ea69c, 0x9ea6f4), // Pro Patria × Pavia
    (9, 11, 2001, 0x9ea6a8, 0x9ea6bc), // Rondinella × Pro Vercelli
    (9, 11, 2001, 0x9ea690, 0x9ea6fc), // Valenzana × Prato
    (9, 11, 2001, 0x9ea724, 0x9ea6cc), // Viareggio × Sangiovannese
    (16, 11, 2001, 0x9ea738, 0x9ea704), // Alessandria × Montevarchi
    (16, 11, 2001, 0x9ea6e8, 0x9ea710), // Biellese × Castelnuovo
    (16, 11, 2001, 0x9ea730, 0x9ea71c), // Legnano × Meda
    (16, 11, 2001, 0x9ea6f4, 0x9ea6b4), // Pavia × Novara
    (16, 11, 2001, 0x9ea750, 0x9ea724), // Poggibonsi × Viareggio
    (16, 11, 2001, 0x9ea6fc, 0x9ea744), // Prato × Cremonese
    (16, 11, 2001, 0x9ea6dc, 0x9ea69c), // Pro Sesto × Pro Patria
    (16, 11, 2001, 0x9ea6bc, 0x9ea690), // Pro Vercelli × Valenzana
    (16, 11, 2001, 0x9ea6cc, 0x9ea6a8), // Sangiovannese × Rondinella
    (23, 11, 2001, 0x9ea710, 0x9ea6bc), // Castelnuovo × Pro Vercelli
    (23, 11, 2001, 0x9ea744, 0x9ea738), // Cremonese × Alessandria
    (23, 11, 2001, 0x9ea71c, 0x9ea6dc), // Meda × Pro Sesto
    (23, 11, 2001, 0x9ea704, 0x9ea6e8), // Montevarchi × Biellese
    (23, 11, 2001, 0x9ea6b4, 0x9ea730), // Novara × Legnano
    (23, 11, 2001, 0x9ea69c, 0x9ea6cc), // Pro Patria × Sangiovannese
    (23, 11, 2001, 0x9ea6a8, 0x9ea6f4), // Rondinella × Pavia
    (23, 11, 2001, 0x9ea690, 0x9ea750), // Valenzana × Poggibonsi
    (23, 11, 2001, 0x9ea724, 0x9ea6fc), // Viareggio × Prato
    (6, 0, 2002, 0x9ea750, 0x9ea744), // Poggibonsi × Cremonese
    (6, 0, 2002, 0x9ea738, 0x9ea730), // Alessandria × Legnano
    (6, 0, 2002, 0x9ea724, 0x9ea71c), // Viareggio × Meda
    (6, 0, 2002, 0x9ea710, 0x9ea704), // Castelnuovo × Montevarchi
    (6, 0, 2002, 0x9ea6fc, 0x9ea6f4), // Prato × Pavia
    (6, 0, 2002, 0x9ea6e8, 0x9ea6dc), // Biellese × Pro Sesto
    (6, 0, 2002, 0x9ea6cc, 0x9ea6bc), // Sangiovannese × Pro Vercelli
    (6, 0, 2002, 0x9ea6b4, 0x9ea6a8), // Novara × Rondinella
    (6, 0, 2002, 0x9ea69c, 0x9ea690), // Pro Patria × Valenzana
    (13, 0, 2002, 0x9ea6bc, 0x9ea738), // Pro Vercelli × Alessandria
    (13, 0, 2002, 0x9ea71c, 0x9ea6e8), // Meda × Biellese
    (13, 0, 2002, 0x9ea6a8, 0x9ea710), // Rondinella × Castelnuovo
    (13, 0, 2002, 0x9ea744, 0x9ea6b4), // Cremonese × Novara
    (13, 0, 2002, 0x9ea730, 0x9ea750), // Legnano × Poggibonsi
    (13, 0, 2002, 0x9ea6dc, 0x9ea6fc), // Pro Sesto × Prato
    (13, 0, 2002, 0x9ea704, 0x9ea69c), // Montevarchi × Pro Patria
    (13, 0, 2002, 0x9ea6f4, 0x9ea6cc), // Pavia × Sangiovannese
    (13, 0, 2002, 0x9ea690, 0x9ea724), // Valenzana × Viareggio
    (20, 0, 2002, 0x9ea69c, 0x9ea710), // Pro Patria × Castelnuovo
    (20, 0, 2002, 0x9ea6dc, 0x9ea744), // Pro Sesto × Cremonese
    (20, 0, 2002, 0x9ea6cc, 0x9ea730), // Sangiovannese × Legnano
    (20, 0, 2002, 0x9ea738, 0x9ea71c), // Alessandria × Meda
    (20, 0, 2002, 0x9ea750, 0x9ea704), // Poggibonsi × Montevarchi
    (20, 0, 2002, 0x9ea6e8, 0x9ea6f4), // Biellese × Pavia
    (20, 0, 2002, 0x9ea6fc, 0x9ea6bc), // Prato × Pro Vercelli
    (20, 0, 2002, 0x9ea724, 0x9ea6a8), // Viareggio × Rondinella
    (20, 0, 2002, 0x9ea6b4, 0x9ea690), // Novara × Valenzana
    (27, 0, 2002, 0x9ea6a8, 0x9ea738), // Rondinella × Alessandria
    (27, 0, 2002, 0x9ea690, 0x9ea6e8), // Valenzana × Biellese
    (27, 0, 2002, 0x9ea710, 0x9ea6b4), // Castelnuovo × Novara
    (27, 0, 2002, 0x9ea6bc, 0x9ea750), // Pro Vercelli × Poggibonsi
    (27, 0, 2002, 0x9ea730, 0x9ea6fc), // Legnano × Prato
    (27, 0, 2002, 0x9ea71c, 0x9ea69c), // Meda × Pro Patria
    (27, 0, 2002, 0x9ea6f4, 0x9ea6dc), // Pavia × Pro Sesto
    (27, 0, 2002, 0x9ea744, 0x9ea6cc), // Cremonese × Sangiovannese
    (27, 0, 2002, 0x9ea704, 0x9ea724), // Montevarchi × Viareggio
    (3, 1, 2002, 0x9ea71c, 0x9ea710), // Meda × Castelnuovo
    (3, 1, 2002, 0x9ea724, 0x9ea744), // Viareggio × Cremonese
    (3, 1, 2002, 0x9ea6e8, 0x9ea730), // Biellese × Legnano
    (3, 1, 2002, 0x9ea6b4, 0x9ea704), // Novara × Montevarchi
    (3, 1, 2002, 0x9ea750, 0x9ea6f4), // Poggibonsi × Pavia
    (3, 1, 2002, 0x9ea6cc, 0x9ea6fc), // Sangiovannese × Prato
    (3, 1, 2002, 0x9ea69c, 0x9ea6bc), // Pro Patria × Pro Vercelli
    (3, 1, 2002, 0x9ea6dc, 0x9ea6a8), // Pro Sesto × Rondinella
    (3, 1, 2002, 0x9ea738, 0x9ea690), // Alessandria × Valenzana
    (10, 1, 2002, 0x9ea710, 0x9ea738), // Castelnuovo × Alessandria
    (10, 1, 2002, 0x9ea6a8, 0x9ea6e8), // Rondinella × Biellese
    (10, 1, 2002, 0x9ea704, 0x9ea71c), // Montevarchi × Meda
    (10, 1, 2002, 0x9ea730, 0x9ea6f4), // Legnano × Pavia
    (10, 1, 2002, 0x9ea6fc, 0x9ea750), // Prato × Poggibonsi
    (10, 1, 2002, 0x9ea744, 0x9ea69c), // Cremonese × Pro Patria
    (10, 1, 2002, 0x9ea6bc, 0x9ea6dc), // Pro Vercelli × Pro Sesto
    (10, 1, 2002, 0x9ea690, 0x9ea6cc), // Valenzana × Sangiovannese
    (10, 1, 2002, 0x9ea6b4, 0x9ea724), // Novara × Viareggio
    (17, 1, 2002, 0x9ea6dc, 0x9ea710), // Pro Sesto × Castelnuovo
    (17, 1, 2002, 0x9ea71c, 0x9ea744), // Meda × Cremonese
    (17, 1, 2002, 0x9ea724, 0x9ea730), // Viareggio × Legnano
    (17, 1, 2002, 0x9ea6a8, 0x9ea704), // Rondinella × Montevarchi
    (17, 1, 2002, 0x9ea69c, 0x9ea6b4), // Pro Patria × Novara
    (17, 1, 2002, 0x9ea6cc, 0x9ea750), // Sangiovannese × Poggibonsi
    (17, 1, 2002, 0x9ea738, 0x9ea6fc), // Alessandria × Prato
    (17, 1, 2002, 0x9ea6e8, 0x9ea6bc), // Biellese × Pro Vercelli
    (17, 1, 2002, 0x9ea6f4, 0x9ea690), // Pavia × Valenzana
    (24, 1, 2002, 0x9ea750, 0x9ea6e8), // Poggibonsi × Biellese
    (24, 1, 2002, 0x9ea6b4, 0x9ea71c), // Novara × Meda
    (24, 1, 2002, 0x9ea6bc, 0x9ea6f4), // Pro Vercelli × Pavia
    (24, 1, 2002, 0x9ea6fc, 0x9ea69c), // Prato × Pro Patria
    (24, 1, 2002, 0x9ea738, 0x9ea6dc), // Alessandria × Pro Sesto
    (24, 1, 2002, 0x9ea730, 0x9ea6a8), // Legnano × Rondinella
    (24, 1, 2002, 0x9ea704, 0x9ea6cc), // Montevarchi × Sangiovannese
    (24, 1, 2002, 0x9ea744, 0x9ea690), // Cremonese × Valenzana
    (24, 1, 2002, 0x9ea710, 0x9ea724), // Castelnuovo × Viareggio
    (3, 2, 2002, 0x9ea6e8, 0x9ea738), // Biellese × Alessandria
    (3, 2, 2002, 0x9ea690, 0x9ea710), // Valenzana × Castelnuovo
    (3, 2, 2002, 0x9ea6a8, 0x9ea744), // Rondinella × Cremonese
    (3, 2, 2002, 0x9ea704, 0x9ea730), // Montevarchi × Legnano
    (3, 2, 2002, 0x9ea6f4, 0x9ea71c), // Pavia × Meda
    (3, 2, 2002, 0x9ea6fc, 0x9ea6b4), // Prato × Novara
    (3, 2, 2002, 0x9ea69c, 0x9ea750), // Pro Patria × Poggibonsi
    (3, 2, 2002, 0x9ea6dc, 0x9ea6cc), // Pro Sesto × Sangiovannese
    (3, 2, 2002, 0x9ea6bc, 0x9ea724), // Pro Vercelli × Viareggio
    (10, 2, 2002, 0x9ea6cc, 0x9ea6e8), // Sangiovannese × Biellese
    (10, 2, 2002, 0x9ea744, 0x9ea704), // Cremonese × Montevarchi
    (10, 2, 2002, 0x9ea724, 0x9ea6f4), // Viareggio × Pavia
    (10, 2, 2002, 0x9ea710, 0x9ea6fc), // Castelnuovo × Prato
    (10, 2, 2002, 0x9ea738, 0x9ea69c), // Alessandria × Pro Patria
    (10, 2, 2002, 0x9ea750, 0x9ea6dc), // Poggibonsi × Pro Sesto
    (10, 2, 2002, 0x9ea6b4, 0x9ea6bc), // Novara × Pro Vercelli
    (10, 2, 2002, 0x9ea71c, 0x9ea6a8), // Meda × Rondinella
    (10, 2, 2002, 0x9ea730, 0x9ea690), // Legnano × Valenzana
    (24, 2, 2002, 0x9ea750, 0x9ea738), // Poggibonsi × Alessandria
    (24, 2, 2002, 0x9ea6cc, 0x9ea710), // Sangiovannese × Castelnuovo
    (24, 2, 2002, 0x9ea6f4, 0x9ea744), // Pavia × Cremonese
    (24, 2, 2002, 0x9ea6bc, 0x9ea730), // Pro Vercelli × Legnano
    (24, 2, 2002, 0x9ea6fc, 0x9ea71c), // Prato × Meda
    (24, 2, 2002, 0x9ea690, 0x9ea704), // Valenzana × Montevarchi
    (24, 2, 2002, 0x9ea6dc, 0x9ea6b4), // Pro Sesto × Novara
    (24, 2, 2002, 0x9ea69c, 0x9ea6a8), // Pro Patria × Rondinella
    (24, 2, 2002, 0x9ea6e8, 0x9ea724), // Biellese × Viareggio
    (30, 2, 2002, 0x9ea710, 0x9ea744), // Castelnuovo × Cremonese
    (30, 2, 2002, 0x9ea704, 0x9ea6f4), // Montevarchi × Pavia
    (30, 2, 2002, 0x9ea6b4, 0x9ea750), // Novara × Poggibonsi
    (30, 2, 2002, 0x9ea6e8, 0x9ea6fc), // Biellese × Prato
    (30, 2, 2002, 0x9ea724, 0x9ea69c), // Viareggio × Pro Patria
    (30, 2, 2002, 0x9ea730, 0x9ea6dc), // Legnano × Pro Sesto
    (30, 2, 2002, 0x9ea71c, 0x9ea6bc), // Meda × Pro Vercelli
    (30, 2, 2002, 0x9ea738, 0x9ea6cc), // Alessandria × Sangiovannese
    (30, 2, 2002, 0x9ea6a8, 0x9ea690), // Rondinella × Valenzana
    (7, 3, 2002, 0x9ea6f4, 0x9ea738), // Pavia × Alessandria
    (7, 3, 2002, 0x9ea69c, 0x9ea6e8), // Pro Patria × Biellese
    (7, 3, 2002, 0x9ea750, 0x9ea710), // Poggibonsi × Castelnuovo
    (7, 3, 2002, 0x9ea744, 0x9ea730), // Cremonese × Legnano
    (7, 3, 2002, 0x9ea690, 0x9ea71c), // Valenzana × Meda
    (7, 3, 2002, 0x9ea6bc, 0x9ea704), // Pro Vercelli × Montevarchi
    (7, 3, 2002, 0x9ea6cc, 0x9ea6b4), // Sangiovannese × Novara
    (7, 3, 2002, 0x9ea6fc, 0x9ea6a8), // Prato × Rondinella
    (7, 3, 2002, 0x9ea6dc, 0x9ea724), // Pro Sesto × Viareggio
    (14, 3, 2002, 0x9ea724, 0x9ea738), // Viareggio × Alessandria
    (14, 3, 2002, 0x9ea6b4, 0x9ea6e8), // Novara × Biellese
    (14, 3, 2002, 0x9ea69c, 0x9ea730), // Pro Patria × Legnano
    (14, 3, 2002, 0x9ea710, 0x9ea6f4), // Castelnuovo × Pavia
    (14, 3, 2002, 0x9ea6a8, 0x9ea750), // Rondinella × Poggibonsi
    (14, 3, 2002, 0x9ea704, 0x9ea6fc), // Montevarchi × Prato
    (14, 3, 2002, 0x9ea690, 0x9ea6dc), // Valenzana × Pro Sesto
    (14, 3, 2002, 0x9ea744, 0x9ea6bc), // Cremonese × Pro Vercelli
    (14, 3, 2002, 0x9ea71c, 0x9ea6cc), // Meda × Sangiovannese
    (21, 3, 2002, 0x9ea730, 0x9ea710), // Legnano × Castelnuovo
    (21, 3, 2002, 0x9ea6e8, 0x9ea744), // Biellese × Cremonese
    (21, 3, 2002, 0x9ea750, 0x9ea71c), // Poggibonsi × Meda
    (21, 3, 2002, 0x9ea6dc, 0x9ea704), // Pro Sesto × Montevarchi
    (21, 3, 2002, 0x9ea738, 0x9ea6b4), // Alessandria × Novara
    (21, 3, 2002, 0x9ea6f4, 0x9ea69c), // Pavia × Pro Patria
    (21, 3, 2002, 0x9ea6bc, 0x9ea6a8), // Pro Vercelli × Rondinella
    (21, 3, 2002, 0x9ea6fc, 0x9ea690), // Prato × Valenzana
    (21, 3, 2002, 0x9ea6cc, 0x9ea724), // Sangiovannese × Viareggio
    (28, 3, 2002, 0x9ea704, 0x9ea738), // Montevarchi × Alessandria
    (28, 3, 2002, 0x9ea710, 0x9ea6e8), // Castelnuovo × Biellese
    (28, 3, 2002, 0x9ea71c, 0x9ea730), // Meda × Legnano
    (28, 3, 2002, 0x9ea6b4, 0x9ea6f4), // Novara × Pavia
    (28, 3, 2002, 0x9ea724, 0x9ea750), // Viareggio × Poggibonsi
    (28, 3, 2002, 0x9ea744, 0x9ea6fc), // Cremonese × Prato
    (28, 3, 2002, 0x9ea69c, 0x9ea6dc), // Pro Patria × Pro Sesto
    (28, 3, 2002, 0x9ea690, 0x9ea6bc), // Valenzana × Pro Vercelli
    (28, 3, 2002, 0x9ea6a8, 0x9ea6cc), // Rondinella × Sangiovannese
    (5, 4, 2002, 0x9ea6bc, 0x9ea710), // Pro Vercelli × Castelnuovo
    (5, 4, 2002, 0x9ea738, 0x9ea744), // Alessandria × Cremonese
    (5, 4, 2002, 0x9ea6dc, 0x9ea71c), // Pro Sesto × Meda
    (5, 4, 2002, 0x9ea6e8, 0x9ea704), // Biellese × Montevarchi
    (5, 4, 2002, 0x9ea730, 0x9ea6b4), // Legnano × Novara
    (5, 4, 2002, 0x9ea6cc, 0x9ea69c), // Sangiovannese × Pro Patria
    (5, 4, 2002, 0x9ea6f4, 0x9ea6a8), // Pavia × Rondinella
    (5, 4, 2002, 0x9ea750, 0x9ea690), // Poggibonsi × Valenzana
    (5, 4, 2002, 0x9ea6fc, 0x9ea724), // Prato × Viareggio
];
