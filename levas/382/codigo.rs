// ---------- cx03_18: the season turnover of the two Asian club cups (asia_club_champ.cpp, asia_cup_winner.cpp) ----------

/// AsiaClubChamp::select_qualified_clubs (thiscall, ret 0; 0 = failure).
const FN_ASIACLUBCHAMP_SELECT_QUALIFIED_CLUBS: usize = 0x40b950;
/// AsiaClubChamp::build_team_table (thiscall, ret 0; negative = failure).
const FN_ASIACLUBCHAMP_BUILD_TEAM_TABLE: usize = 0x40b620;
/// AsiaClubChamp::create_second_zone_cup_stage (thiscall, ret 0).
const FN_ASIACLUBCHAMP_CREATE_SECOND_ZONE_CUP_STAGE: usize = 0x40bec0;
/// AsiaCupWinner::select_qualified_clubs (thiscall, ret 0; 0 = failure).
const FN_ASIACUPWINNER_SELECT_QUALIFIED_CLUBS: usize = 0x40d830;
/// AsiaCupWinner::create_team_entries (thiscall, ret 0; negative = failure).
const FN_ASIACUPWINNER_CREATE_TEAM_ENTRIES: usize = 0x40d4d0;
/// AsiaCupWinner::create_zone_stage (thiscall, ret 0).
const FN_ASIACUPWINNER_CREATE_ZONE_STAGE: usize = 0x40ddf0;

/// The routines and the boxes that make one Asian club cup's turnover: the club selection, the team entries, the first
/// stage, the source file and the box lines of the four failures.
pub(crate) struct AsianClubCupTurnover {
    pub(crate) select: usize,
    pub(crate) entries: usize,
    pub(crate) first_stage: usize,
    pub(crate) file: usize,
    pub(crate) rows: [u32; 4],
}

/// The Asian Club Championship turnover: lines 0x21c, 0x226, 0x22d and 0x234 of asia_club_champ.cpp.
pub(crate) const ASIAN_CLUB_CHAMPIONSHIP_TURNOVER: AsianClubCupTurnover = AsianClubCupTurnover {
    select: FN_ASIACLUBCHAMP_SELECT_QUALIFIED_CLUBS, entries: FN_ASIACLUBCHAMP_BUILD_TEAM_TABLE,
    first_stage: FN_ASIACLUBCHAMP_CREATE_SECOND_ZONE_CUP_STAGE, file: 0x987a40, rows: [0x21c, 0x226, 0x22d, 0x234],
};

/// The Asian Cup Winners' Cup turnover: lines 0x1d4, 0x1de, 0x1e5 and 0x1ec of asia_cup_winner.cpp.
pub(crate) const ASIAN_CUP_WINNERS_CUP_TURNOVER: AsianClubCupTurnover = AsianClubCupTurnover {
    select: FN_ASIACUPWINNER_SELECT_QUALIFIED_CLUBS, entries: FN_ASIACUPWINNER_CREATE_TEAM_ENTRIES,
    first_stage: FN_ASIACUPWINNER_CREATE_ZONE_STAGE, file: 0x987b60, rows: [0x1d4, 0x1de, 0x1e5, 0x1ec],
};

/// The season turnover of the two Asian club cups (the same body in both, checked instruction by instruction: only the
/// routines, the source file and the box lines change, `AsianClubCupTurnover`).
///
/// `cup::SEASON_CLOSED` = 0; the team table, the round table and the club list +0xb2 freed and cleared; with the tie
/// tables, each round's (`cup::ROUND_COUNT`, a signed word) freed and cleared, then the array freed and cleared; each
/// stage 0..=`cup::CURRENT_STAGE` destroyed (virtual 0 with 1; the slots and the stage vector are left as they are) and
/// `cup::CURRENT_STAGE` = −1; the season archived in the statistics (`exe::comp_stats_archive_season_and_reset`(stats,
/// 1), when there are statistics); the year up by one and `cup::CURRENT_ROUND` = 0. Then, each thiscall, ret 0: the
/// clubs (`select`; 0: the box `rows[0]` and 0), `cup::RUN_BY_STAGES` = 0, the team entries (`entries`; negative: the
/// box `rows[1]` and 0), the rules (virtual `comp_vtable::SET_UP_RULES`; negative: `rows[2]` and 0), the tie tree
/// (virtual `cup_vtable::MAP_FIXTURE_TREE`; negative: `rows[3]` and 0) and the first stage (`first_stage`); the club
/// list freed and cleared again; the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), whose eax it
/// returns. In the boxes the original returns what the box left in eax; the copy returns 0.
pub(crate) unsafe fn asian_club_cup_new_season(this: Cup, t: &AsianClubCupTurnover, branch: &'static str) -> u32 {
    let club_list = this.addr() + 0xb2; // the qualified club list
    this.set_season_closed(0);
    if this.team_table() != 0 {
        exe::crt_free(this.team_table());
        this.set_team_table(0);
    }
    if this.round_table() != 0 {
        exe::crt_free(this.round_table());
        this.set_round_table(0);
    }
    if read_usize(club_list) != 0 {
        exe::crt_free(read_usize(club_list));
        write_usize(club_list, 0);
    }
    if this.tie_tables() != 0 {
        let mut r = 0i32;
        while r < this.round_count() as i32 {
            let slot = this.tie_tables() + r as usize * 4;
            if read_usize(slot) != 0 {
                exe::crt_free(read_usize(slot));
                write_usize(slot, 0);
            }
            r += 1;
        }
        exe::crt_free(this.tie_tables());
        this.set_tie_tables(0);
    }
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + k as usize * 4);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage)));
            destroy(stage, 1);
        }
        k += 1;
    }
    this.set_current_stage(0xffff_ffff);
    let stats = League(this.addr()).comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    this.set_year(this.year().wrapping_add(1)); // the next edition
    this.set_current_round(0);
    let call = |f: usize| -> i32 {
        let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(f);
        f(this.addr())
    };
    if call(t.select) == 0 {
        show_error_at(t.file, t.rows[0]);
        return 0;
    }
    this.set_run_by_stages(0);
    if call(t.entries) < 0 {
        show_error_at(t.file, t.rows[1]);
        return 0;
    }
    if call_cup_virtual(this, comp_vtable::SET_UP_RULES) < 0 {
        show_error_at(t.file, t.rows[2]);
        return 0;
    }
    if call_cup_virtual(this, cup_vtable::MAP_FIXTURE_TREE) < 0 {
        show_error_at(t.file, t.rows[3]);
        return 0;
    }
    covered!(branch);
    call(t.first_stage);
    if read_usize(club_list) != 0 {
        exe::crt_free(read_usize(club_list));
        write_usize(club_list, 0);
    }
    call_cup_virtual(this, comp_vtable::SET_PREDICTED_POSITIONS) as u32
}

/// rule: at the turnover the Asian Club Championship is cleared (teams, rounds, ties, the qualified clubs and its
/// stages), its statistics archived and the year moves on; then the qualified clubs, the team entries, the rules, the
/// tie tree, the second zone's cup stage and the predicted positions again (`asian_club_cup_new_season`).
/// Original: `AsiaClubChamp::start_new_season` (0x40b700, asia_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_club_champ_start_new_season(this: usize) -> u32 {
    asian_club_cup_new_season(Cup(this), &ASIAN_CLUB_CHAMPIONSHIP_TURNOVER, "cx03_18 asian club championship turnover")
}

/// rule: the Asian Cup Winners' Cup turnover, as the Asian Club Championship's, with its own clubs, team entries and zone
/// stage (`asian_club_cup_new_season`).
/// Original: `AsiaCupWinner::start_new_season` (0x40d5b0, asia_cup_winner.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_cup_winner_start_new_season(this: usize) -> u32 {
    asian_club_cup_new_season(Cup(this), &ASIAN_CUP_WINNERS_CUP_TURNOVER, "cx03_18 asian cup winners turnover")
}

/// Comparer for `asia_club_champ_start_new_season`: only the original runs (it frees, allocates and draws); the plan:
/// the year up by one (`compare_cup_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_asia_club_champ_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_CLUB_CHAMP_START_NEW_SEASON);
    compare_cup_new_season("asia_club_champ_start_new_season", Cup(this), || o(this))
}

/// Comparer for `asia_cup_winner_start_new_season` (as above).
pub(crate) unsafe extern "thiscall" fn compare_asia_cup_winner_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_CUP_WINNER_START_NEW_SEASON);
    compare_cup_new_season("asia_cup_winner_start_new_season", Cup(this), || o(this))
}

// ---------- cx04_6: the Club World Championship's fate news text and club progress (world_club_champ.cpp) ----------

/// The Club World Championship's final-stage fate texts: winner, runner-up and third place.
const WORLD_CLUB_CHAMP_FINALS: [(u8, usize); 3] = [(1, 0x98732c), (2, 0x9872c8), (3, 0xad57a8)]; // "win" / "finish runners-up in" / "finish third placed in"

/// Writes the news text of a club's fate in the Club World Championship (`group_championship_fate_text`): through from
/// its group (stages below 2), "{club} qualify for final" (0xad580c); in the final stage (2) the winner, the runner-up
/// and the third-placed club (`WORLD_CLUB_CHAMP_FINALS`).
/// Original: `WorldClubChamp::build_fate_news_text` (0x9298a0, world_club_champ.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn world_club_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    covered!("cx04_6 club world championship fate text");
    group_championship_fate_text(this, club_id, outcome, stage, a4, fixture, a6, a8, news, text, 2, None, 0xad580c, &WORLD_CLUB_CHAMP_FINALS);
}

/// Stores a club's progress in the Club World Championship (`group_championship_progress`): in the group stages (below
/// 2) current 1→1, 2→5, 3→7, 4→0xa; best 1, 2→1, 3→7, 4→0xa; worst 1→4, 2→5, 3→7, 4→0xa.
/// Original: `WorldClubChamp::set_club_progress` (0x92ad50, world_club_champ.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn world_club_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx04_6 club world championship progress");
    group_championship_progress(this, club, stage, current, best, worst, 2, [[1, 5, 7, 0xa], [1, 1, 7, 0xa], [4, 5, 7, 0xa]]);
}

/// Comparer for `world_club_champ_build_fate_news_text`: the text-only paths side by side (`compare_text_writer`); the
/// group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_WORLD_CLUB_CHAMP_BUILD_FATE_NEWS_TEXT);
    if !group_championship_text_only(outcome, stage, news, text, 2) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| world_club_champ_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("world_club_champ_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_WORLD_CLUB_CHAMP_SET_CLUB_PROGRESS);
    compare_group_championship_progress("world_club_champ_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || world_club_champ_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx05_10: the European Championship results: a nation's fate text, the staff records and the progress codes (euro_champ.cpp) ----------

/// The European Championship fate templates of the knockout (stage 3), by fate byte: 1 win, 2 runners-up, 0xff knocked
/// out; any other, "through to next round" (0x987198).
fn euro_champ_fate_template(fate: u8) -> usize {
    match fate {
        1 => 0x98732c, // cx05_10: "win"
        2 => 0x9872c8,
        0xff => 0x98713c,
        _ => 0x987198,
    }
}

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

// ---------- cx05_11: the European Championship qualification status of a nation and the qualified entrants (euro_champ.cpp) ----------

/// The low byte (signed) of a nation's statistic `stat` in the European Championship statistics
/// (`exe::comp_stats_get_club_stat` on `league::COMP_STATS`, a float, truncated as the original's _ftol).
unsafe fn euro_champ_position_band(this: usize, club: usize, stat: u32) -> i8 {
    ftol(exe::comp_stats_get_club_stat(read_usize(this + league::COMP_STATS), club, stat)) as u8 as i8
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
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_EURO_CHAMP_ADD_QUALIFIED_TEAM);
    let league = League(this);
    if league.entrant_book() == 0 || league.entrant_count() >= league.entrant_capacity() {
        return o(this, team);
    }
    let entry = league.entrant_book() + league.entrant_count() as isize as usize * 6;
    let regions = [(this + league::ENTRANT_COUNT, 2), (entry, 6)];
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(this, team), || euro_champ_add_qualified_team(this, team));
    SCOREBOARD.record(same, || format!("euro_champ_add_qualified_team({:#x}) original={:x?} rust={:x?}", team, mo, mr));
}

// ---------- cx05_19: the hosts of the Club World Championship and the Confederations Cup (host_country.cpp) ----------

/// Draws again the hosts of the yearly world competitions: up to 20 nations of league standard 13 or more that are
/// not England, not Spain and not of Oceania (`nation::CONTINENT` the record of [`KEY_CONTINENT_OCEANIA`]); none: the
/// box at line 0x34f and nothing more. Then each entry of the host table: the Club World Championship and the
/// Confederations Cup get a random candidate as their default host (`host_entry::HOST`, the nation's id); the World
/// Cup Oceania section swaps its host between Australia and New Zealand (Australia becomes New Zealand, anything else
/// Australia).
/// Original: `HostCountry::redraw_world_club_and_confed_hosts` (0x5fab70, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn redraw_world_club_and_confed_hosts(this: usize) {
    let mut candidates = [0usize; 20];
    let mut n = 0i8;
    let oceania = read_usize(G_CONTINENT_TABLE).wrapping_add(read_usize(KEY_CONTINENT_OCEANIA).wrapping_mul(0xc6));
    let mut i = 0i32;
    while i < read_i32(G_NATION_COUNT) && n < 0x14 {
        let nation = Nation(read_usize(G_NATION_TABLE) + i as usize * nation::SIZE);
        let id = read_u32(nation.addr());
        if read_i8(nation.addr() + nation::LEAGUE_STANDARD) >= 0xd // cx05_19: the strong leagues
            && id != read_u32(KEY_NATION_ENGLAND) && id != read_u32(KEY_NATION_SPAIN) && nation.continent() != oceania {
            candidates[n as usize] = nation.addr();
            n += 1;
        }
        i += 1;
    }
    if n < 1 {
        return show_error_at(0x9cf0d8, 0x34f);
    }
    covered!("cx05_19 world hosts redrawn");
    let (entries, count) = (read_usize(this), read_i16(this + 4) as i32);
    let mut k = 0i32;
    while k < count {
        let e = entries + k as usize * HOST_ENTRY_SIZE;
        let comp = read_u32(e + host_entry::COMP);
        if comp == read_u32(KEY_CLUB_COMP_FIFA_CLUB_WORLD_CHAMPIONSHIP) || comp == read_u32(KEY_CLUB_COMP_CONFEDERATIONS_CUP) {
            let r = exe::utils_random(n as i32) as usize;
            write_u32(e + host_entry::HOST, read_u32(candidates[r])); // cx05_19: a random strong nation
        } else if comp == read_u32(KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION) {
            let australia = read_u32(KEY_NATION_AUSTRALIA);
            let host = if read_u32(e + host_entry::HOST) == australia { read_u32(KEY_NATION_NEW_ZEALAND) } else { australia };
            write_u32(e + host_entry::HOST, host);
        }
        k += 1;
    }
}

/// Comparer for `redraw_world_club_and_confed_hosts`: it draws at random, so only the original runs; then the plan:
/// the Oceania section's host is Australia or New Zealand.
pub(crate) unsafe extern "thiscall" fn compare_redraw_world_club_and_confed_hosts(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_REDRAW_WORLD_CLUB_AND_CONFED_HOSTS);
    o(this);
    let (entries, count) = (read_usize(this), read_i16(this + 4).max(0) as usize);
    let section = read_u32(KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION);
    let pair = [read_u32(KEY_NATION_AUSTRALIA), read_u32(KEY_NATION_NEW_ZEALAND)];
    let ok = (0..count).map(|k| entries + k * HOST_ENTRY_SIZE).filter(|&e| read_u32(e + host_entry::COMP) == section).all(|e| pair.contains(&read_u32(e + host_entry::HOST)));
    SCOREBOARD.record(ok, || format!("redraw_world_club_and_confed_hosts({:#x}): the Oceania section host is not Australia or New Zealand", this));
}

// ---------- cx05_2: the Asian Cup draw: the twelve finalists, the predicted positions and group A (asia_nations.cpp) ----------

/// The source file of the Asian Cup's error boxes.
const ASIA_NATIONS_FILE: usize = 0x987ba0;

/// The predicted final places of the twelve Asian Cup finalists, by reputation.
pub(crate) const ASIA_NATIONS_POSITIONS: [u32; 12] = [1, 2, 3, 3, 5, 5, 5, 5, 9, 9, 0xb, 0xb];

/// The national team of nation `index` of the nation table (`exe::database_get_national_team`, cdecl).
unsafe fn national_team_of_nation_index(index: i32) -> usize {
    exe::database_get_national_team(read_usize(G_NATION_TABLE).wrapping_add((index as usize).wrapping_mul(nation::SIZE)))
}

/// Picks the twelve Asian Cup finalists and draws them into three groups of four.
///
/// `.drawn_count` (+0xf2, word) = 12 and the list +0xee (`exe::crt_malloc`(0x30); out of memory: the box at line 0x35b
/// and 0). The hosts of the edition first (HostCountry::find_hosts on [`G_HOST_COUNTRY`]: the competition id, the year
/// `.year()` as a word, the two host indexes, default 1; thiscall, ret 0x14), each one's national team in the next slot.
/// Then every Asian nation (`nation::CONTINENT` equal to [`KEY_CONTINENT_ASIA`]) that is not one of the hosts (the host
/// teams' `club::NATION`), up to 100, by its national team; fewer candidates than 12: 0 (the list stays). The
/// candidates are sorted and the best `12 - hosts` shuffled (`exe::comp_util_sort_and_shuffle_top_clubs`, cdecl) and
/// fill the list after the hosts; the list is sorted by reputation (qsort with 0x4b07d0) into four pots of three. A new
/// list (`exe::crt_malloc`(0x30); out of memory: the box at line 0x39a and 0) takes the groups: group g (0 to 2) gets,
/// from each pot in turn, a random team still in it (`exe::utils_random`(3) until the slot is not empty; the slot is
/// then emptied). The old list is freed and the new one goes to +0xee. Returns 1.
/// Original: `AsiaNations::select_and_draw_teams` (0x40fdf0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_select_and_draw_teams(this: usize) -> u32 {
    let league = League(this);
    write_i16(this + 0xf2, 12); // the number of finalists
    let list = exe::crt_malloc(0x30);
    write_usize(this + 0xee, list);
    if list == 0 {
        show_error_at(ASIA_NATIONS_FILE, 0x35b);
        return 0;
    }
    // simplification: the original leaves the two host indexes uninitialised and reads only the ones find_hosts wrote
    let mut hosts = [-1i32; 2];
    let (a, b) = hosts.split_at_mut(1);
    let n = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_u32(league.competition().addr()) as usize, league.year() as u16 as u32, &mut a[0], &mut b[0], 1) as i8;
    let mut filled = 0usize;
    for &h in hosts.iter().take(n.max(0) as usize) {
        write_usize(list + filled * 4, national_team_of_nation_index(h));
        filled += 1;
    }
    let mut candidates = [0usize; 100];
    let mut count = 0i16;
    let asia = read_usize(KEY_CONTINENT_ASIA);
    let mut i = 0i16;
    while (i as i32) < read_i32(G_NATION_COUNT) {
        let nation = read_usize(G_NATION_TABLE).wrapping_add((i as isize as usize).wrapping_mul(nation::SIZE));
        let continent = Nation(nation).continent();
        if continent != 0 && read_usize(continent) == asia && count < 100 {
            let is_host = (0..n.max(0) as usize).any(|k| Club(read_usize(list + k * 4)).nation().addr() == nation);
            if !is_host {
                candidates[count as usize] = exe::database_get_national_team(nation);
                count += 1;
            }
        }
        i = i.wrapping_add(1);
    }
    if count < read_i16(this + 0xf2) {
        return 0;
    }
    covered!("cx05_2 asian cup finalists");
    let places = (read_u8(this + 0xf2).wrapping_sub(n as u8)) as i8 as i16; // cx05_2: the places after the hosts
    exe::comp_util_sort_and_shuffle_top_clubs(candidates.as_mut_ptr() as usize, count as i32 as u32, places as u16 as u32);
    let mut c = 0i16;
    while (c as i32) < read_i16(this + 0xf2) as i32 - n as i32 {
        write_usize(list + filled * 4, candidates[c as usize]);
        filled += 1;
        c += 1;
    }
    exe::crt_qsort(list, filled as u32, 4, 0x4b07d0); // compare_clubs_by_reputation_desc: the four pots of three
    let groups = exe::crt_malloc(0x30);
    if groups == 0 {
        show_error_at(ASIA_NATIONS_FILE, 0x39a);
        return 0;
    }
    for g in 0..3usize {
        for pot in 0..4usize {
            let first = pot * 3; // cx05_2: the pot of the group's slot
            let mut r = exe::utils_random(3) as i8 as i32;
            while read_usize(list + (r as usize + first) * 4) == 0 {
                r = exe::utils_random(3) as i8 as i32;
            }
            let slot = list + (r as usize + first) * 4;
            write_usize(groups + (g * 4 + pot) * 4, read_usize(slot));
            write_usize(slot, 0);
        }
    }
    exe::crt_free(read_usize(this + 0xee));
    write_usize(this + 0xee, groups);
    1
}

/// Comparer for `asia_nations_select_and_draw_teams`: it draws at random, so only the original runs; then, when it
/// returns 1, the plan: 12 finalists, all distinct and none null.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_select_and_draw_teams(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_NATIONS_SELECT_AND_DRAW_TEAMS);
    let r = o(this);
    if r == 1 {
        let list = read_usize(this + 0xee);
        let mut teams: Vec<usize> = (0..12).map(|k| read_usize(list + k * 4)).collect();
        teams.sort_unstable();
        teams.dedup();
        let ok = read_i16(this + 0xf2) == 12 && teams.len() == 12 && teams[0] != 0;
        SCOREBOARD.record(ok, || format!("asia_nations_select_and_draw_teams({:#x}): {} distinct finalists, +0xf2 {}", this, teams.len(), read_i16(this + 0xf2)));
    }
    r
}

/// The predicted positions of the twelve Asian Cup finalists (+0xee, the count at +0xf2 as a word) by reputation
/// (`predicted_by_reputation_of_copy`): 1, 2, 3, 3, four 5ths, two 9ths and two 11ths; the boxes at lines 0x40f (no
/// statistics) and 0x417 (out of memory).
/// Original: `AsiaNations::set_predicted_positions` (0x4103a0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_set_predicted_positions(this: usize) {
    covered!("cx05_2 asian cup predicted");
    predicted_by_reputation_of_copy(this, read_usize(this + 0xee), read_i16(this + 0xf2) as i32, &ASIA_NATIONS_POSITIONS, ASIA_NATIONS_FILE, (0x40f, 0x417))
}

/// Comparer for `asia_nations_set_predicted_positions`: only the original (the statistics add the entries), then each
/// finalist's position in the statistics by reputation (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_SET_PREDICTED_POSITIONS);
    let (list, n) = (read_usize(this + 0xee), read_i16(this + 0xf2));
    let teams: Vec<usize> = if list != 0 && (0..=64).contains(&n) { (0..n as usize).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
    o(this);
    predicted_by_reputation_check("asia_nations_set_predicted_positions", this, &teams, &ASIA_NATIONS_POSITIONS);
}

/// Group A of the Asian Cup in the cup's own table: 4 teams (`.set_club_count()`), the table (`exe::crt_malloc`(0xec):
/// four rows of `league_table_row::SIZE`; out of memory: the box at line 0x1e4 and 0), row i with drawn team i (the
/// list +0xee holds the groups one after the other) (`exe::league_init_table_row`(this, i, team, 0, 0)), the group draw
/// news (`exe::league_send_group_draw_news`) and 1.
/// Original: `AsiaNations::create_group_table` (0x40f3d0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_group_table(this: usize) -> u32 {
    let league = League(this);
    league.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    league.set_table(t);
    if t == 0 {
        show_error_at(ASIA_NATIONS_FILE, 0x1e4);
        return 0;
    }
    covered!("cx05_2 asian cup group a");
    let mut i = 0i8;
    while (i as i16) < league.club_count() {
        // simplification: the index goes in a dword whose 3 high bytes are stack leftovers; 0x687430 reads only the byte (char)
        exe::league_init_table_row(league, i as u8 as u32, read_usize(read_usize(this + 0xee) + i as isize as usize * 4), 0, 0); // cx05_2: group A's team in the row
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(league);
    1
}

/// Comparer for `asia_nations_create_group_table`: only the original (the table and the rows allocate, the news goes
/// out), then the plan: 1, four teams, row i with drawn team i at position i.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_group_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_NATIONS_CREATE_GROUP_TABLE);
    let list = read_usize(this + 0xee);
    if list == 0 {
        return o(this);
    }
    let expected: [usize; 4] = core::array::from_fn(|i| read_usize(list + i * 4));
    let r = o(this);
    let league = League(this);
    let t = league.table();
    let mut read = [(0usize, 0u8); 4];
    if t != 0 {
        for (i, l) in read.iter_mut().enumerate() {
            *l = (read_usize(t + i * league_table_row::SIZE), read_u8(t + i * league_table_row::SIZE + league_table_row::POSITION));
        }
    }
    let same = r == 1 && league.club_count() == 4 && t != 0 && (0..4).all(|i| read[i] == (expected[i], i as u8));
    SCOREBOARD.record(same, || format!("asia_nations_create_group_table({:#x}) returned {} rows {:x?} expected {:x?}", this, r, read, expected));
    r
}

// ---------- cx05_3: the Asian Cup stages: groups B and C, the knockout and the stage advance (asia_nations.cpp) ----------

/// The round table of stage `stage` through the competition's virtual `comp_vtable::CREATE_SCHEDULE` (push 0; push
/// &id; push &rounds; push stage; mov ecx -> thiscall, ret 0x10): (the table, the rounds, the stage id).
unsafe fn nations_stage_schedule(this: League, stage: i32) -> (usize, i16, i16) {
    let create: unsafe extern "thiscall" fn(usize, i32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = create(this.addr(), stage, &mut rounds, &mut id, 0);
    (table, rounds, id)
}

/// The group stage `g` of a national-team tournament, from the `team_count` teams already in the vector `teams`: the
/// round table (`nations_stage_schedule`), the stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage
/// `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the tournament, `team_count`, the vector, 1,
/// `.competition()`, the round table, the rounds, `.win_points()`, `.draw_points()`, `.match_category()`,
/// &`league::TIEBREAKS`, &`league::PROMOTED_COUNT`, `.year()`, g, the stage id, `.importance()`, 4, 0,
/// `.league_flags()`, −1, 0, 2; the original pushes the words and bytes with garbage in the high bytes, which the
/// constructor does not read) into `.stages()`[g]; the vector and the round table freed (`exe::crt_free`). No stage:
/// the box at line `line` of `file` and 0. Otherwise `.set_current_stage(g)`, the group draw news
/// (`exe::league_send_group_draw_news` on the stage) and 1.
pub(crate) unsafe fn nations_group_stage(this: League, g: i32, team_count: u32, teams: usize, file: usize, line: u32) -> u32 {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let (table, rounds, id) = nations_stage_schedule(this, g);
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        construct(p, this.addr(), team_count, teams, 1, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32, this.draw_points() as u32,
            this.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, this.year() as u16 as u32, g as u32, id as u16 as u32,
            this.importance() as u32, 4, 0, this.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(this.stages() + g as usize * 4, stage);
    exe::crt_free(teams);
    exe::crt_free(table);
    let f = read_usize(this.stages() + g as usize * 4);
    if f == 0 {
        show_error_at(file, line);
        return 0;
    }
    this.set_current_stage(g as usize);
    exe::league_send_group_draw_news(f);
    1
}

/// The knockout stage `stage` of a national-team tournament: eight teams in the vector `teams` (freed here), the
/// round table (`nations_stage_schedule`) and the stage (`exe::crt_operator_new`(0xb2); Cup_Stage::Cup_Stage
/// `FN_CUP_STAGE_CUP_STAGE`, thiscall, ret 0x3c: the tournament, 8, the vector, the rounds, `.competition()`, the round
/// table, `.year()`, `stage`, 4, the stage id, 0x14, `seeded`, 0, 0, no seeds) into `.stages()`[stage]; the vector and
/// the round table freed. Returns the stage (0 when the new failed).
pub(crate) unsafe fn nations_knockout_stage(this: League, stage: u32, teams: usize, seeded: u32) -> usize {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let (table, rounds, id) = nations_stage_schedule(this, stage as i32);
    let p = exe::crt_operator_new(0xb2);
    let knockout = if p != 0 {
        construct(p, this.addr(), 8, teams, rounds as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, stage, 4, id as u16 as u32, 0x14, seeded, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(this.stages() + stage as usize * 4, knockout);
    exe::crt_free(teams);
    exe::crt_free(table);
    knockout
}


/// Group g + 1 (g = 0 and 1, groups B and C) of the Asian Cup as a League_Stage: a vector of 4 (`exe::crt_malloc`(0x10);
/// out of memory: the box at line 0x2cf and 0) with drawn teams 4(g + 1) to 4(g + 1) + 3 (the list +0xee holds the
/// groups one after the other), then `nations_group_stage` with 4 teams (no stage: the box at line 0x2e5).
/// Original: `AsiaNations::create_group_stage` (0x40f8a0, asia_nations.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_group_stage(this: usize, g: i32) -> u32 {
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(0x987ba0, 0x2cf);
        return 0;
    }
    covered!("cx05_3 asian cup group stage");
    let first = (g + 1) as usize * 4; // cx05_3: the group's first drawn team
    for k in 0..4usize {
        write_usize(teams + k * 4, read_usize(read_usize(this + 0xee) + (first + k) * 4));
    }
    nations_group_stage(League(this), g, 4, teams, 0x987ba0, 0x2e5)
}

/// Comparer for `asia_nations_create_group_stage`: only the original (the stage allocates, the news goes out); then,
/// when it returns 1, the plan: the stage at [+0xc][g], +0x30 = g, four teams, the cup's year and, in its table, the
/// drawn 4(g + 1) to 4(g + 1) + 3 (in any order: the constructor sorts the table).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_group_stage(this: usize, g: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32) -> u32>(IDX_ASIA_NATIONS_CREATE_GROUP_STAGE);
    let list = read_usize(this + 0xee);
    if list == 0 || !(0..2).contains(&g) {
        return o(this, g);
    }
    let mut plan: Vec<usize> = (0..4).map(|k| read_usize(list + ((g + 1) as usize * 4 + k) * 4)).collect();
    let r = o(this, g);
    if r == 1 {
        let league = League(this);
        let f = League(read_usize(league.stages() + g as usize * 4));
        let t = if !f.is_null() { f.table() } else { 0 };
        let mut read: Vec<usize> = if t != 0 { (0..4).map(|k| read_usize(t + k * league_table_row::SIZE)).collect() } else { Vec::new() };
        read.sort_unstable();
        plan.sort_unstable();
        let ok = !f.is_null() && league.current_stage() as i32 == g && f.club_count() == 4 && f.year() == league.year() && read == plan;
        SCOREBOARD.record(ok, || format!("asia_nations_create_group_stage({}): the stage does not match the plan ({:x?} read {:x?})", g, plan, read));
    }
    r
}

/// The Asian Cup knockout (stage 2): the eight quarter-finalists are the three group winners, the three runners-up and
/// the two best thirds.
///
/// A vector of 8 (`exe::crt_malloc`(0x20); out of memory: the box at line 0x305 and nothing more). The thirds are
/// ranked in a temporary League_Stage of 3 teams (`exe::crt_operator_new`(0xee); League_Stage::League_Stage: the cup,
/// 3, no list, 0, `.competition()`, no table, 0, `.win_points()`, `.draw_points()`, 0, &`league::TIEBREAKS`,
/// &`league::PROMOTED_COUNT`, `.year()`, −2, 0, 0, 1, 0, 2, −1, 0, 2; the original does not check the new): its row k
/// is a copy of row 2 (+0x76) of group k's table (group A is the cup's own table, groups B and C the stages 0 and 1),
/// with the head-to-head and position-history pointers cleared, and the table is sorted (`exe::league_sort_table`(stage,
/// 0)). The vector: A's winner, the best third, B's winner, the second third, C's winner, A's, B's and C's runners-up
/// (`exe::league_get_table_row`). Then `nations_knockout_stage`(2, not seeded) and the temporary stage destroyed
/// (virtual 0 with 1). No knockout: the box at line 0x33b. Otherwise the first round is set up
/// (`exe::cup_set_up_round`(knockout, 0)) and `.set_current_stage(2)`.
/// Original: `AsiaNations::create_knockout_stage` (0x40fa90, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_knockout_stage(this: usize) {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let league = League(this);
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(0x987ba0, 0x305);
    }
    let p = exe::crt_operator_new(0xee);
    let thirds = if p != 0 {
        construct(p, this, 3, 0, 0, league.competition().addr(), 0, 0, league.win_points() as u32, league.draw_points() as u32, 0, this + league::TIEBREAKS,
            this + league::PROMOTED_COUNT, league.year() as u16 as u32, (-2i32) as u32, 0, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    };
    // the original reads the temporary stage's table without checking the new (a null stage faults, as here)
    for k in 0..3usize {
        let group_table = if k == 0 { league.table() } else { League(read_usize(league.stages() + (k - 1) * 4)).table() };
        let row = League(thirds).table() + k * league_table_row::SIZE;
        core::ptr::copy_nonoverlapping((group_table + 2 * league_table_row::SIZE) as *const u8, row as *mut u8, league_table_row::SIZE); // cx05_3: the third of each group
        write_usize(row + league_table_row::POSITION_HISTORY, 0);
        write_usize(row + league_table_row::H2H_ENTRIES, 0);
    }
    exe::league_sort_table(thirds, 0);
    let stage = |k: usize| read_usize(league.stages() + k * 4);
    let thirds_table = League(thirds).table();
    write_usize(teams, table_row_club(this, 0));
    write_usize(teams + 4, read_usize(thirds_table));
    write_usize(teams + 8, table_row_club(stage(0), 0));
    write_usize(teams + 0xc, read_usize(thirds_table + league_table_row::SIZE));
    write_usize(teams + 0x10, table_row_club(stage(1), 0));
    write_usize(teams + 0x14, table_row_club(this, 1));
    write_usize(teams + 0x18, table_row_club(stage(0), 1));
    write_usize(teams + 0x1c, table_row_club(stage(1), 1));
    nations_knockout_stage(league, 2, teams, 0);
    if thirds != 0 {
        let destroy: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(thirds) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
        destroy(thirds, 1);
    }
    let knockout = stage(2);
    if knockout == 0 {
        return show_error_at(0x987ba0, 0x33b);
    }
    covered!("cx05_3 asian cup knockout");
    exe::cup_set_up_round(knockout, 0);
    league.set_current_stage(2);
}

/// Comparer for `asia_nations_create_knockout_stage`: only the original (the stages allocate, the first round is
/// drawn); then the plan: the knockout at [+0xc][2] and +0x30 = 2.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_CREATE_KNOCKOUT_STAGE);
    o(this);
    let league = League(this);
    let ok = league.stages() != 0 && read_usize(league.stages() + 8) != 0 && league.current_stage() as i32 == 2;
    SCOREBOARD.record(ok, || format!("asia_nations_create_knockout_stage({:#x}): stage {}", this, league.current_stage() as i32));
}

/// rule: the Asian Cup moves on one stage when the current one ends; on reaching stage 2 (after the three groups) it
/// builds the knockout; going past the last stage is an error (the box at line 0x2ad)
/// Original: `AsiaNations::advance_stage` (0x40f810, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_advance_stage(this: usize) {
    let knockout_at = 2; // cx05_3: the knockout after the groups
    con_merc_cup_advance_stage_cqs11_next_stage(League(this), 0x987ba0, 0x2ad, knockout_at, 0x40fa90, "cx05_3 asian cup next stage");
}

/// Comparer for `asia_nations_advance_stage`: only the original (the knockout allocates and draws), then +0x30 one up
/// (unchanged on the last stage).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_ADVANCE_STAGE);
    con_merc_cup_compare_advance_stage("asia_nations_advance_stage", League(this), || o(this))
}

// ---------- cx05_4: the Asian Cup results: a nation's fate text, the staff records and the progress codes (asia_nations.cpp) ----------

/// Writes the news text of a nation's fate in the Asian Cup.
///
/// In the group stages (stage below 2, signed): through (outcome 6) with `news` the shared group news
/// (`exe::comp_util_write_group_qualify_news`(club, a4, competition, 6, news, text), cdecl), without it "{nation}
/// qualify for quarter finals" (0x98737c, `group_qualify_text` of cx04_5); out (0xfe) the group news with −2; any other
/// outcome, nothing. In the knockout (stage 2): with `news` the tie result news
/// (`exe::comp_util_write_cup_tie_result_news`(club, fixture, a8, outcome, a6, text), cdecl), without it the Copa
/// América templates (`copa_america_fate_template`: win, runners-up, third, fourth, knocked out, any other "through to
/// next round") with the nation's and the competition's short names and links (`european_cup_fate_text`). From stage 3
/// on, nothing.
/// Original: `AsiaNations::build_fate_news_text` (0x40f130, asia_nations.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn asia_nations_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let (s, d) = (stage as u8 as i8, outcome as u8);
    let comp = League(this).competition().addr();
    let knockout = 2i8; // cx05_4: the Asian Cup knockout stage
    if s < knockout {
        if d == 6 {
            if news != 0 {
                exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
            } else {
                covered!("cx05_4 asian cup quarter finals");
                group_qualify_text(club_id, 0x98737c, text); // "{nation} qualify for quarter finals"
            }
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, a4, comp, -2, news, text); // cx05_4: out in the groups
        }
        return;
    }
    if s != knockout {
        return;
    }
    if news != 0 {
        exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
    } else {
        covered!("cx05_4 asian cup knockout fate");
        european_cup_fate_text(text, club_id, copa_america_fate_template(d), read_u8(comp + competition::SHORT_GENDER_NAME), comp + competition::SHORT_NAME, comp);
    }
}

/// Comparer for `asia_nations_build_fate_news_text`: the text-only paths (through in the groups or any knockout fate,
/// without `news`) side by side into two Texts (`compare_text_writer`); the group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ASIA_NATIONS_BUILD_FATE_NEWS_TEXT);
    let (s, d) = (stage as u8 as i8, outcome as u8);
    if text == 0 || news != 0 || !((s < 2 && d == 6) || s == 2) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| asia_nations_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("asia_nations_build_fate_news_text(club {}, outcome {}, stage {})", club_id, d, s));
}

/// rule: in the two Asian Cup group stages (stage below 2) a nation going through gets the qualification record
/// (weight 25) and one going out the failed-to-qualify record; in the knockout (stage 2) a nation going through gets
/// the qualification by round (weight 40 to 100), one going out the knocked-out record, and the winner, runner-up and
/// third place the final records; the fourth place gets nothing (`national_tournament_staff_records` with the knockout
/// at 2, the Copa América's body)
/// Original: `AsiaNations::update_staff_records_for_status` (0x40f5a0, asia_nations.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn asia_nations_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, a6: u32) -> u32 {
    covered!("cx05_4 asian cup staff records");
    let knockout = 2i8; // cx05_4: the stage of the Asian Cup knockout records
    national_tournament_staff_records(1, League(this), club, outcome, stage, game, a6, knockout)
}

/// Comparer for `asia_nations_update_staff_records_for_status`: the records go to the managers' history (they cannot
/// run twice); only the original, checking the return of 0.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_ASIA_NATIONS_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, a6);
    SCOREBOARD.record(r == 0, || format!("asia_nations_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Stores a nation's progress in the Asian Cup statistics (`group_championship_progress` of cx04_5): in the group
/// stages (below 2) current 1→1, 2→3, 3→5, 4→11; best 1, 2, 3→1, 4→9; worst 1, 2→5, 3→9, 4→11; afterwards as they
/// come.
/// Original: `AsiaNations::set_club_progress` (0x410560, asia_nations.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn asia_nations_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx05_4 asian cup progress");
    group_championship_progress(this, club, stage, current, best, worst, 2, [[1, 3, 5, 0xb], [1, 1, 1, 9], [5, 5, 9, 0xb]]); // cx05_4: the Asian Cup codes
}

/// Comparer for `asia_nations_set_club_progress`: side by side on the 3 bytes of the nation's entry
/// (`compare_group_championship_progress` of cx04_5).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ASIA_NATIONS_SET_CLUB_PROGRESS);
    compare_group_championship_progress("asia_nations_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || asia_nations_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx05_5: the new edition of the African Nations Cup, the Asian Cup and the European Championship ----------

/// The turnover body of the national-team tournaments (virtual `comp_vtable::START_NEW_SEASON`, thiscall, ret 0):
/// `.set_season_closed(0)`, the table freed (`exe::league_free_table`(this, 0)), the round table `.round_dates()` freed
/// and zeroed, the season archived in the statistics (`exe::comp_stats_archive_season_and_reset`(stats, 1)), stages
/// 0..=`.current_stage()` destroyed (virtual 0 with 1), the year `.year()` up `years`, `.current_stage()` −1,
/// `.set_active(0)` and the rules again (virtual `comp_vtable::SET_UP_RULES`; 0: the box at line `line` of `file`).
pub(crate) unsafe fn nations_tournament_new_season(this: League, years: i16, file: usize, line: u32) {
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    if this.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(this.comp_stats(), 1);
    }
    destroy_current_stages(this);
    this.set_year(this.year().wrapping_add(years));
    this.set_current_stage(usize::MAX);
    this.set_active(0);
    if set_up_rules_again(this) == 0 {
        show_error_at(file, line);
    }
}

/// Stages 0..=`.current_stage()` (signed) destroyed through their virtual 0 with 1 (the destructor that frees); the
/// slots are left as they are.
unsafe fn destroy_current_stages(this: League) {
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
unsafe fn set_up_rules_again(this: League) -> u32 {
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_UP_RULES));
    rules(this.addr())
}

/// rule: the African Nations Cup is every two years: when it ends the table and stages are undone, the season goes to
/// the statistics history, the year goes up 2 and the rules are set up again (`nations_tournament_new_season`; the box
/// at line 0x2a8)
/// Original: `AfricanNations::start_new_season` (0x401d20, african_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn african_nations_start_new_season(this: usize) {
    covered!("cx05_5 african nations new edition");
    let years = 2i16; // cx05_5: the African Nations Cup every two years
    nations_tournament_new_season(League(this), years, 0x9870f8, 0x2a8);
}

/// rule: the Asian Cup is every four years: when it ends the table and stages are undone, the season goes to the
/// statistics history, the year goes up 4 and the rules are set up again (`nations_tournament_new_season`; the box at
/// line 0x29b)
/// Original: `AsiaNations::start_new_season` (0x40f720, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_start_new_season(this: usize) {
    covered!("cx05_5 asian cup new edition");
    let years = 4i16; // cx05_5: the Asian Cup every four years
    nations_tournament_new_season(League(this), years, 0x987ba0, 0x29b);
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

/// The plan of the turnovers (they free and destroy: they cannot run twice, only the original runs): the year up
/// `years`, not active, current stage −1 and the season open.
unsafe fn compare_nations_new_season(name: &str, this: League, years: i16, original: impl FnOnce()) {
    let year = this.year();
    original();
    let ok = this.year() == year.wrapping_add(years) && this.active() == 0 && this.current_stage() as i32 == -1 && this.season_closed() == 0;
    SCOREBOARD.record(ok, || format!("{}({:#x}): year {} -> {}, +0x45 {}, +0x30 {}", name, this.addr(), year, this.year(), this.active(), this.current_stage() as i32));
}

pub(crate) unsafe extern "thiscall" fn compare_african_nations_start_new_season(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_AFRICAN_NATIONS_START_NEW_SEASON);
    compare_nations_new_season("african_nations_start_new_season", League(this), 2, || o(this));
}

pub(crate) unsafe extern "thiscall" fn compare_asia_nations_start_new_season(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_START_NEW_SEASON);
    compare_nations_new_season("asia_nations_start_new_season", League(this), 4, || o(this));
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

// ---------- cx05_7: the European Championship seeding and group draw (euro_champ.cpp) ----------

/// The source file of the European Championship's error boxes.
const EURO_CHAMP_FILE: usize = 0x9c4638;

/// The seeded list of the European Championship: 16 entries of 5 bytes inside the object (the national team's id,
/// then its pot from 0 or, in a drawn copy, its group from 1).
const EURO_CHAMP_SEEDED: usize = 0xee;

/// `EuroChamp::draw_groups` (thiscall, ret 0): the 16-entry draw list, called by the group draw through its detour.
const FN_EUROCHAMP_DRAW_GROUPS: usize = 0x57c320;
/// `EuroChamp::create_group_table(list)` (thiscall, ret 4).
const FN_EUROCHAMP_CREATE_GROUP_TABLE: usize = 0x57b530;
/// `EuroChamp::create_group_stage(g, list)` (thiscall, ret 8).
const FN_EUROCHAMP_CREATE_GROUP_STAGE: usize = 0x57b910;

/// Swaps the two 6-byte entrant entries `a` and `b` (the team pointer and the status word), as the original's moves.
unsafe fn swap_entrants(a: usize, b: usize) {
    let (team, word) = (read_u32(a), read_u16(a + 4));
    write_u32(a, read_u32(b));
    write_u16(a + 4, read_u16(b + 4));
    write_u32(b, team);
    write_u16(b + 4, word);
}

/// The national team of the nation of index `index` of the nation table, or null for −1 (no host).
unsafe fn host_national_team(index: i32) -> usize {
    if index == -1 {
        return 0;
    }
    exe::database_get_national_team(read_usize(G_NATION_TABLE).wrapping_add((index as usize).wrapping_mul(nation::SIZE)))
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
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(this + EURO_CHAMP_SEEDED, 0x50)], || o(this), || euro_champ_seed_teams(this));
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

// ---------- cx05_8: the European Championship groups and predicted positions (euro_champ.cpp) ----------

/// The predicted final places of the 16 European Championship finalists, by reputation.
pub(crate) const EURO_CHAMP_POSITIONS: [u32; 16] = [1, 2, 3, 3, 5, 5, 5, 5, 9, 9, 9, 9, 13, 13, 13, 13];

/// The national team of a draw-list entry (5 bytes: the team's id, then its group from 1): the club record of that id.
unsafe fn drawn_entry_team(entry: usize) -> usize {
    club_at(read_u32(entry) as isize).addr()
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

// ---------- cx05_9: the European Championship knockout, the stage advance and the season honours (euro_champ.cpp) ----------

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

// ---------- cx06_10: the European Championship qualifiers' results, positions and nation progress (euro_champ_qual.cpp) ----------

/// Adds a result to the qualifiers: a group stage result (the fixture's `fixture::STAGE_INDEX`, signed, up to the last
/// group stage +0xff) is first kept as a copy in the stored group results (+0x10, `exe::llist_add_tail` of
/// `fixture::SIZE` bytes), for the runners-up table; then League::add_result (`exe::league_add_result`), whose result
/// it returns.
/// Original: `EuroChampQual::add_result` (0x57ffd0, euro_champ_qual.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_add_result(this: usize, fixture: usize, update_stats: u32) -> u32 {
    if read_u8(fixture + fixture::STAGE_INDEX) as i8 <= read_u8(this + 0xff) as i8 { // the last group stage
        covered!("cx06_10 group result kept");
        exe::llist_add_tail(read_usize(this + 0x10), fixture, fixture::SIZE as u32); // the stored group results
    }
    exe::league_add_result(this, fixture, update_stats)
}

/// Updates the qualifiers' positions and statuses (League::update_positions_and_status 0x684cd0) and, while the
/// qualified flag (+0xfb) is clear and the competition is complete (`comp_vtable::CHECK_COMPLETE` with 1, 0), marks the
/// qualified nations (EuroChampQual::mark_qualified_teams 0x580040).
/// Original: `EuroChampQual::update_positions_and_status` (0x580010, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_positions_and_status(this: usize) {
    covered!("cx06_10 qualifiers positions");
    let update: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x684cd0usize); // League::update_positions_and_status
    update(this);
    if read_u32(this + 0xfb) != 0 { // already marked
        return;
    }
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CHECK_COMPLETE));
    if complete(this, 1, 0) != 0 {
        covered!("cx06_10 qualifiers complete");
        let mark_qualified_teams: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x580040usize); // EuroChampQual::mark_qualified_teams
        mark_qualified_teams(this);
    }
}

/// The progress codes of the qualifiers' groups: best 1, 10, 19, 28, 37, 46 for the codes 1 to 6; current and worst 1,
/// 16, 19, 28, 37, 46.
const EURO_QUAL_GROUP_BEST: [u8; 6] = [1, 0xa, 0x13, 0x1c, 0x25, 0x2e];
const EURO_QUAL_GROUP_CURRENT: [u8; 6] = [1, 0x10, 0x13, 0x1c, 0x25, 0x2e];
/// The progress codes of the play-off: 13 and 16 for the codes 1 and 2.
const EURO_QUAL_PLAYOFF_CODES: [u8; 2] = [0xd, 0x10];

/// Stores a nation's progress in the qualifiers in its statistics entry (`exe::comp_stats_find_club_entry`, not checked
/// for null): in a group stage (`stage`, signed, up to +0xff) the codes 1 to 6 of best, current and worst become
/// `EURO_QUAL_GROUP_BEST` and `EURO_QUAL_GROUP_CURRENT` (current and worst); in the play-off stage (+0x101) the codes 1
/// and 2 become 13 and 16; other codes and stages stay. The bytes go to `comp_stats_club::BEST_POSITION`,
/// `CURRENT_POSITION` and `WORST_POSITION`, in that order.
/// Original: `EuroChampQual::set_club_progress` (0x580980, euro_champ_qual.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let stage = stage as u8 as i8;
    let code = |c: u32, table: &[u8]| {
        let c = c as u8;
        if (1..=table.len()).contains(&(c as usize)) { table[c as usize - 1] } else { c }
    };
    let (best, current, worst) = if stage <= read_u8(this + 0xff) as i8 {
        covered!("cx06_10 qualifiers group progress");
        (code(best, &EURO_QUAL_GROUP_BEST), code(current, &EURO_QUAL_GROUP_CURRENT), code(worst, &EURO_QUAL_GROUP_CURRENT))
    } else if stage == read_u8(this + 0x101) as i8 {
        covered!("cx06_10 qualifiers play-off progress");
        (code(best, &EURO_QUAL_PLAYOFF_CODES), code(current, &EURO_QUAL_PLAYOFF_CODES), code(worst, &EURO_QUAL_PLAYOFF_CODES))
    } else {
        (best as u8, current as u8, worst as u8)
    };
    write_u8(e + comp_stats_club::BEST_POSITION, best);
    write_u8(e + comp_stats_club::CURRENT_POSITION, current);
    write_u8(e + comp_stats_club::WORST_POSITION, worst);
}

/// Comparer for `euro_champ_qual_add_result`: the league result cannot be applied twice, so only the original runs; the
/// plan: a group stage result adds one item to the stored results.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_add_result(this: usize, fixture: usize, update_stats: u32) -> u32 {
    let results = read_usize(this + 0x10);
    let kept = results != 0 && read_u8(fixture + fixture::STAGE_INDEX) as i8 <= read_u8(this + 0xff) as i8;
    let before = if results != 0 { read_u16(results + llist::COUNT) } else { 0 };
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_EURO_CHAMP_QUAL_ADD_RESULT)(this, fixture, update_stats);
    if results != 0 {
        let added = read_u16(results + llist::COUNT).wrapping_sub(before);
        SCOREBOARD.record(added == kept as u16, || format!("euro_champ_qual_add_result({:#x}, stage {}): {} results kept", this, read_u8(fixture + fixture::STAGE_INDEX) as i8, added));
    }
    r
}

/// Comparer for `euro_champ_qual_update_positions_and_status`: the statuses are announced (they cannot be set twice),
/// so only the original runs; the plan: the qualified flag (+0xfb), once set, stays set.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_positions_and_status(this: usize) {
    let marked = read_u32(this + 0xfb) != 0;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_UPDATE_POSITIONS_AND_STATUS)(this);
    SCOREBOARD.record(!marked || read_u32(this + 0xfb) != 0, || format!("euro_champ_qual_update_positions_and_status({:#x}): the qualified flag was cleared", this));
}

/// Comparer for `euro_champ_qual_set_club_progress`: side by side on the 3 bytes of the entry; only the original without
/// an entry (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_EURO_CHAMP_QUAL_SET_CLUB_PROGRESS);
    compare_group_championship_progress("euro_champ_qual_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || euro_champ_qual_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx06_11: the European Championship qualifiers' play-off and qualified nations (euro_champ_qual.cpp) ----------

/// The fixed Euro 2000 play-off (the 1998 edition, before the game starts), in pairs: Scotland × England, Israel ×
/// Denmark, Slovenia × Ukraine, Republic of Ireland × Turkey.
pub(crate) const EURO_2000_PLAYOFF: [usize; 8] = [KEY_NATION_SCOTLAND, KEY_NATION_ENGLAND, KEY_NATION_ISRAEL, KEY_NATION_DENMARK, KEY_NATION_SLOVENIA,
    KEY_NATION_UKRAINE, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_TURKEY];

/// The league of group stage `g` of the qualifiers: −1 the qualifiers themselves (group 1), otherwise `.stages()`[g].
unsafe fn euro_qual_group(this: League, g: i32) -> League {
    if g == -1 { this } else { League(read_usize(this.stages() + 4 * g as usize)) }
}

/// A nation that failed to qualify: the failed-to-qualify record (`european_cup_add_failed_to_qualify_record`: round
/// 0x41c, weight 0x64) and its national team's competition ended (`clear_national_team_competition`).
unsafe fn euro_qual_failed(this: League, club: usize) {
    european_cup_add_failed_to_qualify_record(club, this.competition().addr(), 0x41c, 0x64);
    clear_national_team_competition(Club(club));
}

/// Moves the qualifiers to the next stage: past the last one (`.current_stage()` ≥ `.stage_count()` − 1, signed) the
/// euro_champ_qual.cpp box at line 0x38b and nothing else; otherwise `.current_stage()` + 1 and, entering the runners-up
/// stage (+0x100) or the play-off stage (+0x101), the play-off (`euro_champ_qual_create_playoff_stage`).
/// Original: `EuroChampQual::advance_stage` (0x57ec60, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9c4674, 0x38b); // euro_champ_qual.cpp
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    if stage == read_u8(this + 0x100) as i8 as i32 || stage == read_u8(this + 0x101) as i8 as i32 { // the runners-up / play-off stages
        covered!("cx06_11 qualifiers play-off stage");
        euro_champ_qual_create_playoff_stage(this);
    }
}

/// Ends the qualifying groups and creates the play-off.
///
/// Without a runners-up stage (+0x100 = −1): every group row (the qualifiers and `.stages()`[0..=+0xff]) not marked
/// qualified (`league_table_row::STATUS` 7) fails (`euro_qual_failed`), and nothing else.
///
/// Otherwise: the best runners-up (the first 3 rows of the runners-up table with one European host, 1 with two) are
/// found in their groups, marked qualified (status 7, announced through `comp_vtable::ANNOUNCE_TEAM_STATUS` with 7, the
/// runners-up stage index, 0, 0) and their group gets `.promoted_count()` 2 and `.promotion_playoff_count()` 0; the
/// group scan stops when all of them are found. The play-off list (`exe::crt_malloc`; out of memory: the box at line
/// 0x441 and return) takes the last 6 (one host) or 8 (two) rows of the runners-up table; in every group those nations
/// get status 1 and the qualified-for-round record (round 0xa0, weight 0x1e), and the others not marked qualified fail
/// (`euro_qual_failed`). Then the progress 1, 1, 1 at stage −1 (`comp_vtable::SET_CLUB_PROGRESS`) for the first
/// (rows − play-off size) rows of the last group scanned: a defect of the original (the best runners-up of the runners-up
/// table were meant; the last group has 5 rows, fewer than the play-off, so nothing happens).
///
/// The play-off's round table (`comp_vtable::CREATE_SCHEDULE` with the play-off stage index) and its stage
/// (`exe::crt_operator_new`(0xb2) and Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`: the qualifiers, the play-off size,
/// the list, the rounds, `.competition()`, the round table, the year, the stage index, 4, 0, 0x14, the pairing mode, 0,
/// 0, no seeds) into `.stages()`[+0x101]. Before the game start date (`G_GAME_START_DATE` after `G_CURRENT_DATE`: the
/// 1998 edition) the list is the fixed `EURO_2000_PLAYOFF` (8 nations even with a list of 6, a defect of the original),
/// the round's byte +0xe gets bit 2 and the pairs are kept (mode 1); otherwise they are drawn (mode 0). The list and the
/// round table freed; no stage: the box at line 0x4a3 and return; with it, its first round set up (`exe::cup_set_up_round`
/// with 0) and `.current_stage()` the play-off stage index.
/// Original: `EuroChampQual::create_playoff_stage` (0x57ef50, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_playoff_stage(this: usize) {
    let l = League(this);
    let last = read_u8(this + 0xff) as i8 as i32; // the last group stage
    let row = |group: League, r: i32| exe::league_get_table_row(group, r);
    if read_u8(this + 0x100) as i8 == -1 { // no runners-up stage
        let mut g = -1;
        while g <= last {
            let group = euro_qual_group(l, g);
            for r in 0..group.club_count() as i32 {
                let at = group.table() + r as usize * league_table_row::SIZE;
                if read_u8(at + league_table_row::STATUS) != 7 {
                    euro_qual_failed(l, read_usize(at));
                }
            }
            g += 1;
        }
        return;
    }
    let one_host = read_u8(this + euro_champ_qual::GROUP_FORMAT) == 1;
    let best_runners_up: i8 = if one_host { 3 } else { 1 };
    let runners_up = || League(read_usize(l.stages() + 4 * read_u8(this + 0x100) as i8 as isize as usize));
    let mut qualified = 0;
    let mut g = -1;
    while g <= last {
        let group = euro_qual_group(l, g);
        for r in 0..group.club_count() as i32 {
            for k in 0..best_runners_up {
                let candidate = row(runners_up(), k as i32);
                if read_usize(row(group, r)) == read_usize(candidate) {
                    covered!("cx06_11 best runner-up qualified");
                    write_u8(row(group, r) + league_table_row::STATUS, 7);
                    let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::ANNOUNCE_TEAM_STATUS));
                    announce(this, read_usize(row(group, r)), 7, read_u8(this + 0x100) as u32, 0, 0);
                    group.set_promoted_count(2);
                    group.set_promotion_playoff_count(0);
                    qualified += 1;
                    break;
                }
            }
        }
        if qualified == best_runners_up as i32 {
            break;
        }
        g += 1;
    }
    let size: i16 = if one_host { 6 } else { 8 };
    let list = exe::crt_malloc((size as u32) * 4);
    if list == 0 {
        return show_error_at(0x9c4674, 0x441); // euro_champ_qual.cpp
    }
    let table_of = runners_up();
    let mut k = 0;
    for r in (table_of.club_count() as i32 - size as i32)..table_of.club_count() as i32 {
        write_usize(list + 4 * k, read_usize(row(table_of, r)));
        k += 1;
    }
    let mut scanned = table_of;
    let mut g = -1;
    while g <= last {
        let group = euro_qual_group(l, g);
        scanned = group;
        for r in 0..group.club_count() as i32 {
            let at = group.table() + r as usize * league_table_row::SIZE;
            if (0..size as usize).any(|k| read_usize(list + 4 * k) == read_usize(at)) {
                covered!("cx06_11 play-off nation");
                write_u8(at + league_table_row::STATUS, 1);
                european_cup_add_qualified_record(read_usize(group.table() + r as usize * league_table_row::SIZE), l.competition().addr(), 0, 0xa0, 0x1e);
                continue;
            }
            if read_u8(at + league_table_row::STATUS) != 7 {
                euro_qual_failed(l, read_usize(at));
            }
        }
        g += 1;
    }
    let progress: unsafe extern "thiscall" fn(usize, usize, i32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_CLUB_PROGRESS));
    let mut r = 0i32;
    while r < scanned.club_count() as i32 - size as i32 {
        progress(this, read_usize(scanned.table() + r as usize * league_table_row::SIZE), -1, 1, 1, 1);
        r += 1;
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let index = read_u8(this + 0x101); // the play-off stage index
    let table = schedule(this, index as u32, &mut rounds, &mut id, 0);
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    let (day, year) = (read_i16(G_CURRENT_DATE), read_u16(G_CURRENT_DATE_YEAR));
    let historic = start_year > year || (start_year == year && start_day > day);
    if historic {
        covered!("cx06_11 the euro 2000 play-off");
        for (k, &key) in EURO_2000_PLAYOFF.iter().enumerate() {
            write_usize(list + 4 * k, national_team_of_id(read_u32(key) as usize));
        }
        write_u8(table + 0xe, read_u8(table + 0xe) | 2); // the round's fixed-pairs bit
    }
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, size as u16 as u32, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, index as u32, 4, 0, 0x14,
            historic as u32, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(l.stages() + 4 * index as i8 as isize as usize, stage);
    exe::crt_free(list);
    exe::crt_free(table);
    let stage = read_usize(l.stages() + 4 * index as i8 as isize as usize);
    if stage == 0 {
        return show_error_at(0x9c4674, 0x4a3);
    }
    exe::cup_set_up_round(stage, 0);
    l.set_current_stage(index as i8 as isize as usize);
}

/// Marks the nations qualified through the play-off, once (the qualified flag +0xfb set first): in every group (the
/// qualifiers and `.stages()`[0..=+0xff]) the row of each nation flagged as through (+5 = 1) in the play-off's team
/// table (`.stages()`[+0x101], 6-byte entries) gets status 7 (`league_table_row::STATUS`).
/// Original: `EuroChampQual::mark_qualified_teams` (0x580040, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_mark_qualified_teams(this: usize) {
    if read_u32(this + 0xfb) != 0 { // already marked
        return;
    }
    write_u32(this + 0xfb, 1);
    let l = League(this);
    let last = read_u8(this + 0xff) as i8 as i32;
    let playoff = || Cup(read_usize(l.stages() + 4 * read_u8(this + 0x101) as i8 as isize as usize));
    let mut g = -1;
    while g <= last {
        let group = euro_qual_group(l, g);
        let mut i = 0i32;
        while i < playoff().team_count() as i32 {
            let entry = playoff().team_table() + 6 * i as usize;
            if read_u8(entry + 5) == 1 { // through
                for r in 0..group.club_count() as i32 {
                    if read_usize(exe::league_get_table_row(group, r)) == read_usize(entry) {
                        covered!("cx06_11 play-off winner marked");
                        write_u8(exe::league_get_table_row(group, r) + league_table_row::STATUS, 7);
                        break;
                    }
                }
            }
            i += 1;
        }
        g += 1;
    }
}

/// Comparer for `euro_champ_qual_advance_stage`: the play-off allocates and draws (it cannot run twice), so only the
/// original runs; the plan: `.current_stage()` one up (unchanged past the last stage; the play-off sets it again).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    let last = (l.stage_count() as i32).wrapping_sub(1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_ADVANCE_STAGE)(this);
    let now = l.current_stage() as i32;
    let ok = if before >= last { now == before } else { now == before + 1 || now == read_u8(this + 0x101) as i8 as i32 };
    SCOREBOARD.record(ok, || format!("euro_champ_qual_advance_stage({:#x}): stage {} -> {}", this, before, now));
}

/// Comparer for `euro_champ_qual_create_playoff_stage`: it writes records, announces and allocates the play-off (it
/// cannot run twice), so only the original runs; the plan: with a runners-up stage, the play-off stage built with 6 or 8
/// nations and `.current_stage()` its index.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_playoff_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_CREATE_PLAYOFF_STAGE)(this);
    let l = League(this);
    if read_u8(this + 0x100) as i8 == -1 {
        return;
    }
    let index = read_u8(this + 0x101) as i8 as isize as usize;
    let stage = Cup(read_usize(l.stages() + 4 * index));
    let size = if read_u8(this + euro_champ_qual::GROUP_FORMAT) == 1 { 6 } else { 8 };
    let ok = stage.addr() != 0 && stage.team_count() == size && l.current_stage() == index;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_create_playoff_stage({:#x}): stage {:#x}, current stage {}", this, stage.addr(), l.current_stage() as i32));
}

/// Comparer for `euro_champ_qual_mark_qualified_teams`: side by side on the qualified flag and every group table (the
/// statuses).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_mark_qualified_teams(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_MARK_QUALIFIED_TEAMS);
    let l = League(this);
    let mut regions = vec![(this + 0xfb, 4usize)];
    for g in -1..=read_u8(this + 0xff) as i8 as i32 {
        let group = euro_qual_group(l, g);
        if group.addr() == 0 || group.table() == 0 {
            return o(this);
        }
        regions.push((group.table(), group.club_count().clamp(0, 8) as usize * league_table_row::SIZE));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || euro_champ_qual_mark_qualified_teams(this));
    SCOREBOARD.record(same, || format!("euro_champ_qual_mark_qualified_teams({:#x}): {}", this, first_differences(&mo, &mr).join(", ")));
}

// ---------- cx06_12: the European Championship qualifiers' staff records, fate news text and status change (euro_champ_qual.cpp) ----------

/// The European Championship finals' competition record (`comp_record_of_key` with
/// `KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`).
unsafe fn euro_finals_record() -> usize {
    comp_record_of_key(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP)
}

/// A nation qualified for the European Championship finals: the qualified-for-round record for the finals (stage 0,
/// round 0, `weight`; `european_cup_add_qualified_record`) and the nation added to the finals (EuroChamp::add_qualified_team
/// 0x57c120 on the finals' object, `G_COMP_OBJECT_TABLE`[the finals' id]).
unsafe fn euro_qual_qualified(club: usize, weight: u32) {
    european_cup_add_qualified_record(club, euro_finals_record(), 0, 0, weight);
    let finals = read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * read_u32(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP) as usize);
    let add_qualified_team: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(0x57c120usize); // EuroChamp::add_qualified_team
    add_qualified_team(finals, club);
}

/// Writes the staff history records of a nation's fate in the qualifiers (virtual +0x44).
///
/// Before the play-off stage (`stage`, signed, below +0x101): `outcome` 7 (qualified from the groups),
/// `euro_qual_qualified` with weight 0x64, `left` (when not null) gets 3, the nation added to the finals' nations
/// (NationalTeams::add_qualified_nation 0x7779b0 on `G_NATIONAL_TEAMS` with the finals' record), and −1; 1 and 0xfe, −1;
/// others, 0. In the play-off: 1 (through), `euro_qual_qualified` with weight 0x28 and `left` 3 (when not null); 2
/// (out), knocked out (`european_cup_add_knocked_out_record` with the fixture's `round_prefix` and `round_name`, weight
/// 0x28) and the national team's competition ended (`clear_national_team_competition`); returns 0.
/// Original: `EuroChampQual::update_staff_records_for_status` (0x57d5b0, euro_champ_qual.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, left: usize, game: usize, _a6: u32) -> i32 {
    let (outcome, stage) = (outcome as u8, stage as u8 as i8);
    if stage < read_u8(this + 0x101) as i8 { // the play-off stage
        return match outcome {
            7 => {
                covered!("cx06_12 qualified from the groups");
                euro_qual_qualified(club, 0x64);
                if left != 0 {
                    write_u8(left, 3);
                }
                let add_qualified_nation: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(0x7779b0usize); // NationalTeams::add_qualified_nation
                add_qualified_nation(read_usize(G_NATIONAL_TEAMS), club, euro_finals_record());
                -1
            }
            1 | 0xfe => -1,
            _ => 0,
        };
    }
    match outcome {
        1 => {
            covered!("cx06_12 qualified from the play-off");
            euro_qual_qualified(club, 0x28);
            if left != 0 {
                write_u8(left, 3);
            }
        }
        2 => {
            let game = Fixture(game);
            european_cup_add_knocked_out_record(club, League(this).competition().addr(), game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, 0x28);
            clear_national_team_competition(Club(club));
        }
        _ => {}
    }
    0
}

/// The fate texts against the finals: "{nation} qualify for {finals}" / "out of {finals}" with the finals' short name and
/// link (`european_cup_fate_text`).
unsafe fn euro_qual_finals_text(text: usize, club_id: u32, format: usize) {
    let finals = euro_finals_record();
    european_cup_fate_text(text, club_id, format, read_u8(finals + competition::SHORT_GENDER_NAME), finals + competition::SHORT_NAME, finals);
}

/// Writes the news text of a nation's fate in the qualifiers. `group` is the round's stage id.
///
/// In a group (`group` 0x3e8 to 0x3f0): `outcome` 7 with `news` the group news (`exe::comp_util_write_group_qualify_news`
/// with 7), without it "{nation} qualify for {finals}" (0x9c470c, `euro_qual_finals_text`); 0xfe the group news with −2.
/// In the runners-up stage (0x3fc) with 7: with `news` "{nation} have finished as one of the three best second placed
/// teams in the {qualifiers} tournament" (0x9c4800, one European host) or "are the best second placed team" (0x9c4764),
/// with the qualifiers' full name and link (`european_cup_fate_text`); without it the qualify text. Elsewhere, for a
/// play-off fixture (`fixture::ROUND_NAME` 0xa4): with `news` the cup tie news (`exe::comp_util_write_cup_tie_result_news`),
/// otherwise 1 "qualify for" and other outcomes "out of {finals}" (0x9c46b8). Nothing in the other cases.
/// Original: `EuroChampQual::build_fate_news_text` (0x57d700, euro_champ_qual.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_build_fate_news_text(this: usize, club_id: u32, outcome: u32, _stage: u32, group: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let d = outcome as u8;
    let id = group as u16 as i16;
    let comp = read_usize(this + league::COMPETITION);
    if (0x3e8..=0x3f0).contains(&id) {
        if d == 7 {
            if news != 0 {
                exe::comp_util_write_group_qualify_news(club_id, group, comp, 7, news, text);
            } else {
                covered!("cx06_12 group qualify text");
                euro_qual_finals_text(text, club_id, 0x9c470c); // "qualify for"
            }
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, group, comp, -2, news, text);
        }
        return;
    }
    if id == 0x3fc && d == 7 { // the runners-up stage
        if news != 0 {
            covered!("cx06_12 best runner-up text");
            let format = if read_u8(this + euro_champ_qual::GROUP_FORMAT) == 1 { 0x9c4800 } else { 0x9c4764 };
            european_cup_fate_text(text, club_id, format, read_u8(comp + competition::GENDER_NAME), comp + competition::NAME, comp);
        } else {
            euro_qual_finals_text(text, club_id, 0x9c470c);
        }
        return;
    }
    if fixture == 0 || read_i16(fixture + fixture::ROUND_NAME) != 0xa4 { // the play-off round
        return;
    }
    if news != 0 {
        exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
    } else {
        covered!("cx06_12 play-off fate text");
        euro_qual_finals_text(text, club_id, if d == 1 { 0x9c470c } else { 0x9c46b8 }); // "qualify for" / "out of"
    }
}

/// Whether `euro_champ_qual_build_fate_news_text` only writes the text on this call (what its comparer compares side
/// by side).
unsafe fn euro_qual_fate_text_only(outcome: u32, group: u32, fixture: usize, news: u32, text: usize) -> bool {
    let (d, id) = (outcome as u8, group as u16 as i16);
    if text == 0 {
        return false;
    }
    if (0x3e8..=0x3f0).contains(&id) {
        return d == 7 && news == 0;
    }
    if id == 0x3fc && d == 7 {
        return true;
    }
    news == 0 && fixture != 0 && read_i16(fixture + fixture::ROUND_NAME) == 0xa4
}

/// Tells how a nation's qualifying position changed: the previous (`exe::comp_stats_get_club_stat` 0x13) and current
/// (0x12) position codes, truncated (`ftol`), against 14 (the low byte, signed): now below 14, −1 if it was not, else 0;
/// now 14 or more, 1 if it was below, else 0. The original keeps the high bytes of the current code's dword in eax
/// (0 for the codes of the statistics), and so does the copy.
/// Original: `EuroChampQual::get_qualification_status_change` (0x580b80, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_get_qualification_status_change(this: usize, club: usize) -> i32 {
    covered!("cx06_12 status change");
    let stats = League(this).comp_stats();
    let before = ftol(exe::comp_stats_get_club_stat(stats, club, 0x13)) as u8 as i8;
    let now = ftol(exe::comp_stats_get_club_stat(stats, club, 0x12)) as u32;
    let was_in = (before < 0xe) as u32;
    let r = (now & !0xff) | was_in;
    if ((now as u8) as i8) < 0xe { r.wrapping_sub(1) as i32 } else { r as i32 }
}

/// Comparer for `euro_champ_qual_update_staff_records_for_status`: the records go to the managers' histories, the nation
/// to the finals and its call-ups end (they cannot run twice), so only the original runs; the plan: the return value of
/// the outcome and `left` 3 for the qualified.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, left: usize, game: usize, a6: u32) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, usize, u32) -> i32>(IDX_EURO_CHAMP_QUAL_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, left, game, a6);
    let groups = (stage as u8 as i8) < read_u8(this + 0x101) as i8;
    let (d, want) = (outcome as u8, if groups && matches!(outcome as u8, 7 | 1 | 0xfe) { -1 } else { 0 });
    let qualified = (groups && d == 7) || (!groups && d == 1);
    SCOREBOARD.record(r == want && (!qualified || left == 0 || read_u8(left) == 3), || format!("euro_champ_qual_update_staff_records_for_status(outcome {}, stage {}) returned {}", d, stage as u8 as i8, r));
    r
}

/// Comparer for `euro_champ_qual_build_fate_news_text`: the text-only paths side by side (`compare_text_writer`); the
/// group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, group: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_EURO_CHAMP_QUAL_BUILD_FATE_NEWS_TEXT);
    if !euro_qual_fate_text_only(outcome, group, fixture, news, text) {
        return o(this, club_id, outcome, stage, group, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, group, fixture, a6, a7, a8, news, text),
        |t| euro_champ_qual_build_fate_news_text(this, club_id, outcome, stage, group, fixture, a6, a7, a8, news, t),
        || format!("euro_champ_qual_build_fate_news_text(club {}, outcome {}, group {:#x})", club_id, outcome as u8, group as u16));
}

/// Comparer for `euro_champ_qual_get_qualification_status_change`: side by side (it only reads), the values must match.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_get_qualification_status_change(this: usize, club: usize) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> i32>(IDX_EURO_CHAMP_QUAL_GET_QUALIFICATION_STATUS_CHANGE)(this, club);
    let c = euro_champ_qual_get_qualification_status_change(this, club);
    SCOREBOARD.record(r == c, || format!("euro_champ_qual_get_qualification_status_change({:#x}, club {:#x}): original {} rust {}", this, club, r, c));
    r
}

// ---------- cx06_13: the European Championship qualifiers' new season, season stop and finals record (euro_champ_qual.cpp) ----------

/// Starts the qualifiers' next edition: `season_closed` 0, the table freed (`exe::league_free_table` with 0), the round
/// dates freed and cleared, every stage up to the current one destroyed (virtual 0 with 1; the stage vector is kept),
/// `.current_stage()` −1, the stored group results emptied (`exe::llist_clear`), the entrants freed and cleared with
/// their count; the edition `year()` moved on by 4 until it is not before the current year (`G_CURRENT_DATE_YEAR`);
/// `active`, `stopped` and the qualified flag (+0xfb) 0; the statistics archived (`exe::comp_stats_archive_season_and_reset`
/// with 1) and the rules set up again (`comp_vtable::SET_UP_RULES`; 0: the box at line 0x378 and 0). Returns what the
/// rules returned.
/// Original: `EuroChampQual::start_new_season` (0x57eb20, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_start_new_season(this: usize) -> u32 {
    let l = League(this);
    covered!("cx06_13 qualifiers new season");
    l.set_season_closed(0);
    exe::league_free_table(this, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    let mut k = 0i32;
    while k <= l.current_stage() as i32 {
        let stage = read_usize(l.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    l.set_current_stage(0xffff_ffff);
    if read_usize(this + 0x10) != 0 { // the stored group results
        exe::llist_clear(read_usize(this + 0x10));
    }
    if read_usize(this + 0xee) != 0 { // the entrants
        exe::crt_free(read_usize(this + 0xee));
        write_usize(this + 0xee, 0);
        write_u32(this + 0xf2, 0);
    }
    while (l.year() as i32) < read_u16(G_CURRENT_DATE_YEAR) as i32 {
        l.set_year(l.year().wrapping_add(4));
    }
    l.set_active(0);
    l.set_stopped(0);
    write_u32(this + 0xfb, 0); // the qualified flag
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_UP_RULES));
    let r = set_up_rules(this);
    if r == 0 {
        show_error_at(0x9c4674, 0x378); // euro_champ_qual.cpp
    }
    r
}

/// Stops the qualifiers at the season's turn (`stopped` 1) and returns 1, so that the daily pass does not restart the
/// competition while it spans two seasons.
/// Original: `EuroChampQual::skip_season_reset` (0x57eb10, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_skip_season_reset(this: usize) -> u32 {
    covered!("cx06_13 qualifiers season stop");
    League(this).set_stopped(1);
    1
}

/// The competition record of the European Championship finals, the competition the qualifiers feed
/// (`comp_record_of_key` with `KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`; `this` is not read).
/// Original: `EuroChampQual::get_finals_comp` (0x57d060, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_get_finals_comp(_this: usize) -> usize {
    covered!("cx06_13 qualifiers finals record");
    comp_record_of_key(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP)
}

/// Comparer for `euro_champ_qual_start_new_season`: it frees the stages and lists (it cannot run twice), so only the
/// original runs; the plan: the edition not before the current year and on the 4-year step, `.current_stage()` −1, not
/// active and the qualified flag clear.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_start_new_season(this: usize) -> u32 {
    let l = League(this);
    let before = l.year() as i32;
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_QUAL_START_NEW_SEASON)(this);
    let year = l.year() as i32;
    let ok = (year == before || year >= read_u16(G_CURRENT_DATE_YEAR) as i32) && (year - before) % 4 == 0 && l.current_stage() as i32 == -1 && l.active() == 0
        && read_u32(this + 0xfb) == 0;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_start_new_season({:#x}): year {} -> {}", this, before, year));
    r
}

/// Comparer for `euro_champ_qual_skip_season_reset`: side by side on `stopped`; the return values must match.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_skip_season_reset(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_QUAL_SKIP_SEASON_RESET);
    let (r, c, same, _, _) = crate::comparison::side_by_side_light(&[(this + league::STOPPED, 1)], || o(this), || euro_champ_qual_skip_season_reset(this));
    SCOREBOARD.record(same && r == c, || format!("euro_champ_qual_skip_season_reset({:#x}): {} x {}", this, r, c));
    r
}

/// Comparer for `euro_champ_qual_get_finals_comp`: side by side (it only reads); the records must match.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_get_finals_comp(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_EURO_CHAMP_QUAL_GET_FINALS_COMP)(this);
    let c = euro_champ_qual_get_finals_comp(this);
    SCOREBOARD.record(r == c, || format!("euro_champ_qual_get_finals_comp: original {:#x} rust {:#x}", r, c));
    r
}

// ---------- cx06_14: the Confederations Cup's new season (fifa_confed.cpp) ----------

/// Starts the next Confederations Cup: `season_closed` 0, the table freed (`exe::league_free_table` with 0), the round
/// dates freed and cleared, the statistics archived (`exe::comp_stats_archive_season_and_reset` with 1, when there are
/// any), every stage up to the current one destroyed (virtual 0 with 1; the stage vector is kept), the edition `year()`
/// two years on, `.current_stage()` −1, `active` 0 and the rules set up again (`comp_vtable::SET_UP_RULES`), whose
/// result it returns.
/// Original: `FifaConfed::start_new_season` (0x58bff0, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_start_new_season(this: usize) -> u32 {
    let l = League(this);
    covered!("cx06_14 confed new season");
    l.set_season_closed(0);
    exe::league_free_table(this, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    let mut k = 0i32;
    while k <= l.current_stage() as i32 {
        let stage = read_usize(l.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    l.set_year(l.year().wrapping_add(2));
    l.set_current_stage(0xffff_ffff);
    l.set_active(0);
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_UP_RULES));
    set_up_rules(this)
}

/// Comparer for `fifa_confed_start_new_season`: it frees the stages (it cannot run twice), so only the original runs;
/// the plan: the edition two years on, `.current_stage()` −1 and not active.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_start_new_season(this: usize) -> u32 {
    let l = League(this);
    let before = l.year();
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIFA_CONFED_START_NEW_SEASON)(this);
    let ok = l.year() == before.wrapping_add(2) && l.current_stage() as i32 == -1 && l.active() == 0;
    SCOREBOARD.record(ok, || format!("fifa_confed_start_new_season({:#x}): year {} -> {}", this, before, l.year()));
    r
}

// ---------- cx06_6: the Confederations Cup's teams and predicted positions (fifa_confed.cpp) ----------

/// The big nations a continental place falls back on, in order: Brazil, Italy, Spain, Argentina, the United States,
/// Australia, France and Germany.
pub(crate) const CONFED_FALLBACK_NATIONS: [usize; 8] = [KEY_NATION_BRAZIL, KEY_NATION_ITALY, KEY_NATION_SPAIN, KEY_NATION_ARGENTINA,
    KEY_NATION_UNITED_STATES, KEY_NATION_AUSTRALIA, KEY_NATION_FRANCE, KEY_NATION_GERMANY];

/// The CONCACAF nations the North American place is drawn from: the United States, Canada, Mexico and Jamaica.
pub(crate) const CONFED_CONCACAF_NATIONS: [usize; 4] = [KEY_NATION_UNITED_STATES, KEY_NATION_CANADA, KEY_NATION_MEXICO, KEY_NATION_JAMAICA];

/// The predicted final positions of the 8 Confederations Cup nations, by reputation.
pub(crate) const CONFED_PREDICTED_POSITIONS: [u32; 8] = [1, 2, 3, 4, 5, 5, 5, 5];

/// A random club (`exe::utils_random` over the clubs that are not national teams, `G_CLUB_COUNT` − 2 ×
/// `G_NATION_COUNT`), the stand-in when a Confederations Cup place has no team.
unsafe fn confed_random_club() -> usize {
    club_at(exe::utils_random(read_i32(G_CLUB_COUNT).wrapping_sub(read_i32(G_NATION_COUNT).wrapping_mul(2))) as isize).addr()
}

/// Picks the nation of a continental place in the Confederations Cup, one not already in the first `count` of `taken`.
///
/// `comp` −1 is the CONCACAF place: before 2002 (the edition `year()`, signed) Canada when free; otherwise a nation drawn
/// at random (`exe::utils_random`(4)) from `CONFED_CONCACAF_NATIONS`, again until a free one comes. Another `comp` is
/// the competition id of a continental championship (`club_comp_record`): its latest winner
/// (`exe::comp_util_get_latest_placed_club` with 0), when taken its runner-up (1), and when that is taken its third
/// (2, returned even if taken: a defect of the original); with none, the first free national team of
/// `CONFED_FALLBACK_NATIONS`, or null.
/// Original: `FifaConfed::pick_continental_champion` (0x58ccb0, fifa_confed.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn fifa_confed_pick_continental_champion(this: usize, comp: i32, taken: usize, count: u32) -> usize {
    let count = count as u16 as i16;
    let is_taken = |team: usize| (0..count.max(0) as usize).any(|i| read_usize(taken + 4 * i) == team);
    let team_of = |key: usize| national_team_of_id(read_u32(key) as usize);
    if comp == -1 {
        if League(this).year() < 0x7d2 {
            let canada = team_of(KEY_NATION_CANADA);
            if !is_taken(canada) {
                return canada;
            }
        }
        loop {
            covered!("cx06_6 concacaf place drawn");
            let team = team_of(CONFED_CONCACAF_NATIONS[exe::utils_random(4) as usize]);
            if !is_taken(team) {
                return team;
            }
        }
    }
    let record = club_comp_record(comp as usize);
    covered!("cx06_6 continental champion");
    let mut team = exe::comp_util_get_latest_placed_club(record, 0);
    if is_taken(team) {
        team = exe::comp_util_get_latest_placed_club(record, 1);
    }
    if is_taken(team) {
        covered!("cx06_6 continental third");
        team = exe::comp_util_get_latest_placed_club(record, 2);
    }
    let mut k = 0;
    while team == 0 && k < CONFED_FALLBACK_NATIONS.len() {
        covered!("cx06_6 continental fallback");
        let t = team_of(CONFED_FALLBACK_NATIONS[k]);
        team = if is_taken(t) { 0 } else { t };
        k += 1;
    }
    team
}

/// Selects the 8 nations of the Confederations Cup into a new list (+0xee, count +0xf2 = 8; `exe::crt_malloc`(0x20);
/// out of memory: the box at line 0x35f and 0).
///
/// 0: the host's national team (HostCountry::find_hosts `exe::hostcountry_find_hosts` on `G_HOST_COUNTRY` with the
/// competition id, the edition `year()`, the two hosts and 1; no host: the box at line 0x366 and a random nation,
/// `exe::utils_random`(`G_NATION_COUNT`)). 1: the latest winner of this cup (`exe::comp_util_get_latest_placed_club`
/// with 0; none: the box at line 0x371 and `confed_random_club`), and when it is the host its runner-up (1; none: the
/// box at line 0x37c and a random club). 2 to 7: the continental places (`fifa_confed_pick_continental_champion` with
/// the list and 2 to 7 taken): the European Championship, CONCACAF (−1), the Copa América, the African Cup of Nations,
/// the Oceania Nations Cup and the Asian Cup. Returns 1.
/// Original: `FifaConfed::select_teams` (0x58c6b0, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_select_teams(this: usize) -> u32 {
    let l = League(this);
    write_u32(this + 0xf2, 8); // the entrant count
    let list = exe::crt_malloc(0x20);
    write_usize(this + 0xee, list); // the entrants
    if list == 0 {
        show_error_at(0x9c7474, 0x35f); // fifa_confed.cpp
        return 0;
    }
    let comp = l.competition().addr();
    let (mut first, mut second) = (0i32, 0i32);
    let host = if exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(comp), l.year() as u16 as u32, &mut first, &mut second, 1) == 0 {
        show_error_at(0x9c7474, 0x366);
        exe::utils_random(read_i32(G_NATION_COUNT))
    } else {
        first
    };
    write_usize(list, national_team_of_id(host as usize));
    let mut holders = exe::comp_util_get_latest_placed_club(comp, 0);
    if holders == 0 {
        show_error_at(0x9c7474, 0x371);
        holders = confed_random_club();
    }
    write_usize(list + 4, holders);
    if read_usize(list) == read_usize(list + 4) {
        covered!("cx06_6 host holds the cup");
        let mut runner_up = exe::comp_util_get_latest_placed_club(comp, 1);
        if runner_up == 0 {
            show_error_at(0x9c7474, 0x37c);
            runner_up = confed_random_club();
        }
        write_usize(list + 4, runner_up);
    }
    covered!("cx06_6 confederations cup teams");
    let places = [(read_i32(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP), 2u32), (-1, 3), (read_i32(KEY_CLUB_COMP_COPA_AMERICA), 4),
        (read_i32(KEY_CLUB_COMP_AFRICAN_CUP_OF_NATIONS), 5), (read_i32(KEY_CLUB_COMP_OCEANIA_NATIONS_CUP), 6), (read_i32(KEY_CLUB_COMP_ASIAN_CUP), 7)];
    for (comp, slot) in places {
        let team = fifa_confed_pick_continental_champion(this, comp, read_usize(this + 0xee), slot);
        write_usize(read_usize(this + 0xee) + 4 * slot as usize, team);
    }
    1
}

/// Sets the predicted final positions of the Confederations Cup: without statistics, the box at line 0x39c. The 8
/// nations (+0xee, count +0xf2) sorted by reputation (`exe::crt_qsort` with 0x4b07d0), given
/// `CONFED_PREDICTED_POSITIONS` in that order (Comp_Stats set_club_final_position
/// `exe::comp_stats_set_club_final_position`), then shuffled (`exe::comp_util_shuffle_pointer_array` with the count's
/// word).
/// Original: `FifaConfed::set_predicted_positions` (0x58ca40, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        show_error_at(0x9c7474, 0x39c); // fifa_confed.cpp
        return;
    }
    exe::crt_qsort(read_usize(this + 0xee), read_u32(this + 0xf2), 4, 0x4b07d0usize);
    for (k, &position) in CONFED_PREDICTED_POSITIONS.iter().enumerate() {
        exe::comp_stats_set_club_final_position(l.comp_stats(), read_usize(read_usize(this + 0xee) + 4 * k), position);
    }
    covered!("cx06_6 confederations cup predicted");
    exe::comp_util_shuffle_pointer_array(read_usize(this + 0xee), read_u16(this + 0xf2) as u32);
}

/// Runs the original and the copy from the same random generator state (the copy without counting its draws) and tells
/// whether the generator ends in the same state; the generator is left as the original left it.
unsafe fn confed_side_by_side_rng<R>(original: impl FnOnce() -> R, copy: impl FnOnce() -> R) -> (R, R, bool) {
    let before = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let r = original();
    let after = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    before.write_back();
    let c = crate::rng::pause_trace(|| crate::rng::without_counting(copy));
    let same = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS) == after;
    after.write_back();
    (r, c, same)
}

/// Comparer for `fifa_confed_pick_continental_champion`: side by side from the same generator state; the nation and
/// the generator after must match.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_pick_continental_champion(this: usize, comp: i32, taken: usize, count: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32, usize, u32) -> usize>(IDX_FIFA_CONFED_PICK_CONTINENTAL_CHAMPION);
    let (r, c, rng) = confed_side_by_side_rng(|| o(this, comp, taken, count), || fifa_confed_pick_continental_champion(this, comp, taken, count));
    SCOREBOARD.record(r == c && rng, || format!("fifa_confed_pick_continental_champion(comp {}, {} taken): original {:#x} rust {:#x}, generator equal {}", comp, count as u16, r, c, rng));
    r
}

/// Comparer for `fifa_confed_select_teams`: side by side from the same generator state; each side allocates its own
/// list (the copy's is compared with the original's and freed, and the original's put back); the result, the 8
/// nations and the generator after must match.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_select_teams(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIFA_CONFED_SELECT_TEAMS);
    let mut mine = 0usize;
    let (r, c, rng) = confed_side_by_side_rng(|| o(this), || {
        let theirs = read_usize(this + 0xee);
        let c = fifa_confed_select_teams(this);
        mine = read_usize(this + 0xee);
        write_usize(this + 0xee, theirs);
        c
    });
    let list = read_usize(this + 0xee);
    let teams = |l: usize| if l != 0 { (0..8).map(|k| read_usize(l + 4 * k)).collect::<Vec<usize>>() } else { Vec::new() };
    let (to, tr) = (teams(list), teams(mine));
    if mine != 0 && mine != list {
        exe::crt_free(mine);
    }
    SCOREBOARD.record(r == c && to == tr && rng, || format!("fifa_confed_select_teams({:#x}): original {:x?} rust {:x?}, generator equal {}", this, to, tr, rng));
    r
}

/// Comparer for `fifa_confed_set_predicted_positions`: side by side on the list of 8 (sorted and shuffled) from the same
/// generator state (both write the same positions); the list and the generator after must match, and by reputation the
/// positions make `CONFED_PREDICTED_POSITIONS` (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIFA_CONFED_SET_PREDICTED_POSITIONS);
    let list = read_usize(this + 0xee);
    if list == 0 || read_u32(this + 0xf2) != 8 || League(this).comp_stats() == 0 {
        return o(this);
    }
    let clubs: Vec<usize> = (0..8).map(|k| read_usize(list + 4 * k)).collect();
    let regions = [(list, 0x20)];
    let mut snapshots = None;
    let (_, _, rng) = confed_side_by_side_rng(|| o(this), || {
        let after = crate::comparison::MemorySnapshot::read(&regions);
        for (k, &c) in clubs.iter().enumerate() {
            write_usize(list + 4 * k, c);
        }
        fifa_confed_set_predicted_positions(this);
        snapshots = Some((after.clone(), crate::comparison::MemorySnapshot::read(&regions)));
        after.write_back();
    });
    let (mo, mr) = snapshots.unwrap();
    SCOREBOARD.record(mo == mr && rng, || format!("fifa_confed_set_predicted_positions({:#x}): {}, generator equal {}", this, first_differences(&mo, &mr).join(", "), rng));
    predicted_by_reputation_check("fifa_confed_set_predicted_positions", this, &clubs, &CONFED_PREDICTED_POSITIONS);
}

// ---------- cx06_7: the Confederations Cup's groups and semi-finals (fifa_confed.cpp) ----------

/// Builds group A of the Confederations Cup in the cup itself: 4 teams (`.set_club_count()`), the table
/// (`exe::crt_malloc`(0xec), 4 rows of `league_table_row::SIZE`; out of memory: the box at line 0x1c0 and 0); the 8
/// nations (+0xee, count +0xf2) sorted by reputation (`exe::crt_qsort` with 0x4b07d0) and every second one from the first
/// (0, 2, 4, 6) in rows 0 to 3 (`exe::league_init_table_row`(this, row, team, 0, 0)); the group draw news
/// (`exe::league_send_group_draw_news`) and 1.
/// Original: `FifaConfed::create_group_table` (0x58bcb0, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_create_group_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(4);
    let table = exe::crt_malloc(0xec);
    l.set_table(table);
    if table == 0 {
        show_error_at(0x9c7474, 0x1c0); // fifa_confed.cpp
        return 0;
    }
    exe::crt_qsort(read_usize(this + 0xee), read_u32(this + 0xf2), 4, 0x4b07d0usize);
    covered!("cx06_7 confed group a");
    let mut row = 0i8;
    while (row as i16) < l.club_count() {
        let team = read_usize(read_usize(this + 0xee) + 8 * row as usize);
        exe::league_init_table_row(this, row as u8 as u32, team, 0, 0);
        row = row.wrapping_add(1);
    }
    exe::league_send_group_draw_news(this);
    1
}

/// Creates group B of the Confederations Cup as stage 0: the odd nations of the sorted list (1, 3, 5, 7) in a list of 4
/// (`exe::crt_malloc`(0x10); out of memory: the box at line 0x2b3 and 0), the round table of stage 0
/// (`comp_vtable::CREATE_SCHEDULE`: 0, &rounds, &id, 0), the stage (`exe::crt_operator_new`(0xee) and
/// League_Stage::League_Stage `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the cup, 4, the list, 1,
/// `.competition()`, the round table, the rounds, the win, draw and category bytes, &tie-breaks, &promoted, the year, 0,
/// the id, the importance, 2, 0, `.league_flags()`, −1, 0, 2) into `.stages()`[0]; the list and the round table freed;
/// none: the box at line 0x2ca and 0. Then `.current_stage()` 0, the group draw news on the stage and 1.
/// Original: `FifaConfed::create_group_stage` (0x58c100, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_create_group_stage(this: usize) -> u32 {
    let l = League(this);
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(0x9c7474, 0x2b3); // fifa_confed.cpp
        return 0;
    }
    for k in 0..4 {
        write_usize(teams + 4 * k, read_usize(read_usize(this + 0xee) + 4 * (2 * k + 1)));
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = schedule(this, 0, &mut rounds, &mut id, 0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        covered!("cx06_7 confed group b");
        construct(p, this, 4, teams, 1, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, this + league::PROMOTED_COUNT, l.year() as u16 as u32, 0, id as u16 as u32,
            l.importance() as u32, 2, 0, l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages(), stage);
    exe::crt_free(teams);
    exe::crt_free(table);
    if read_usize(l.stages()) == 0 {
        show_error_at(0x9c7474, 0x2ca);
        return 0;
    }
    l.set_current_stage(0);
    exe::league_send_group_draw_news(read_usize(l.stages()));
    1
}

/// The 4 semi-finalists of the Confederations Cup, crossed: A runner-up, B winner, A winner, B runner-up (A is the
/// cup's own table, B the table of `.stages()`[0]).
pub(crate) unsafe fn confed_semi_finalists(this: League) -> [usize; 4] {
    let a = |row: usize| read_usize(this.table() + row * league_table_row::SIZE);
    let b = |row: usize| read_usize(League(read_usize(this.stages())).table() + row * league_table_row::SIZE);
    [a(1), b(0), a(0), b(1)]
}

/// Creates the Confederations Cup semi-finals as stage 1: the list of the 4 (`exe::crt_malloc`(0x10); out of memory: the
/// box at line 0x2e8 and return) crossed (`confed_semi_finalists`); the round table of stage 1
/// (`comp_vtable::CREATE_SCHEDULE`: 1, &rounds, &id, 0); the stage (`exe::crt_operator_new`(0xb2) and
/// Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`, thiscall, ret 0x3c: the cup, 4, the list, the rounds,
/// `.competition()`, the round table, the year, 1, 2, the id, 0x14, 0, 0, 0, no seeds) into `.stages()`[1]; the round
/// table and the list freed; none: the box at line 0x300 and return. With it: its first round set up
/// (`exe::cup_set_up_round` with 0) and `.current_stage()` 1.
/// Original: `FifaConfed::create_knockout_stage` (0x58c2d0, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_create_knockout_stage(this: usize) {
    let l = League(this);
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        return show_error_at(0x9c7474, 0x2e8); // fifa_confed.cpp
    }
    for (k, &team) in confed_semi_finalists(l).iter().enumerate() {
        write_usize(list + 4 * k, team);
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = schedule(this, 1, &mut rounds, &mut id, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        covered!("cx06_7 confed semi-finals");
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 4, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 1, 2, id as u16 as u32, 0x14, 0, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(l.stages() + 4, stage);
    exe::crt_free(table);
    exe::crt_free(list);
    let stage = read_usize(l.stages() + 4);
    if stage == 0 {
        return show_error_at(0x9c7474, 0x300);
    }
    exe::cup_set_up_round(stage, 0);
    l.set_current_stage(1);
}

/// Comparer for `fifa_confed_create_group_table`: it allocates the table and sends the news (it cannot run twice), so
/// only the original runs; the plan: 4 rows with the sorted list's nations 0, 2, 4 and 6.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_create_group_table(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIFA_CONFED_CREATE_GROUP_TABLE)(this);
    let l = League(this);
    if r != 1 {
        return r;
    }
    let list = read_usize(this + 0xee);
    let want: Vec<usize> = (0..4).map(|k| read_usize(list + 8 * k)).collect();
    let got: Vec<usize> = (0..4).map(|k| read_usize(l.table() + k * league_table_row::SIZE)).collect();
    SCOREBOARD.record(l.club_count() == 4 && got == want, || format!("fifa_confed_create_group_table({:#x}): rows {:x?} expected {:x?}", this, got, want));
    r
}

/// Comparer for `fifa_confed_create_group_stage`: it allocates the stage and sends the news (it cannot run twice), so
/// only the original runs; the plan: the stage at `.stages()`[0] with the nations 1, 3, 5 and 7 (as a set: the stage
/// sorts its table) and `.current_stage()` 0.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_create_group_stage(this: usize) -> u32 {
    let list = read_usize(this + 0xee);
    let mut want: Vec<usize> = if list != 0 { (0..4).map(|k| read_usize(list + 4 * (2 * k + 1))).collect() } else { Vec::new() };
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIFA_CONFED_CREATE_GROUP_STAGE)(this);
    if r != 1 {
        return r;
    }
    let l = League(this);
    let stage = League(read_usize(l.stages()));
    let mut got: Vec<usize> = (0..stage.club_count().clamp(0, 4) as usize).map(|k| read_usize(stage.table() + k * league_table_row::SIZE)).collect();
    got.sort_unstable();
    want.sort_unstable();
    SCOREBOARD.record(got == want && l.current_stage() == 0, || format!("fifa_confed_create_group_stage({:#x}): teams {:x?} expected {:x?}", this, got, want));
    r
}

/// Comparer for `fifa_confed_create_knockout_stage`: it allocates the stage and builds its round (it cannot run twice),
/// so only the original runs; the plan: the stage at `.stages()`[1] with the 4 crossed semi-finalists (read before; as
/// a set: the round may reorder them) and `.current_stage()` 1.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_create_knockout_stage(this: usize) {
    let l = League(this);
    let ready = l.table() != 0 && read_usize(l.stages()) != 0 && League(read_usize(l.stages())).table() != 0;
    let mut want: Vec<usize> = if ready { confed_semi_finalists(l).to_vec() } else { Vec::new() };
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIFA_CONFED_CREATE_KNOCKOUT_STAGE)(this);
    let stage = Cup(read_usize(l.stages() + 4));
    if !ready || stage.addr() == 0 {
        return;
    }
    let mut got: Vec<usize> = (0..stage.team_count().clamp(0, 4) as usize).map(|k| read_usize(stage.team_table() + 6 * k)).collect();
    got.sort_unstable();
    want.sort_unstable();
    SCOREBOARD.record(got == want && l.current_stage() == 1, || format!("fifa_confed_create_knockout_stage({:#x}): teams {:x?} expected {:x?}", this, got, want));
}

// ---------- cx06_8: the Confederations Cup's stage advance, staff records and club progress (fifa_confed.cpp) ----------

/// Moves the Confederations Cup to its next stage: past the last one (`.current_stage()` ≥ `.stage_count()` − 1, signed)
/// the fifa_confed.cpp box at line 0x291 and nothing else; otherwise `.current_stage()` + 1 and, entering stage 1, the
/// semi-finals (FifaConfed::create_knockout_stage 0x58c2d0).
/// Original: `FifaConfed::advance_stage` (0x58c070, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9c7474, 0x291); // fifa_confed.cpp
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    if stage == 1 {
        covered!("cx06_8 confed knockout stage");
        let create_knockout_stage: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x58c2d0usize); // FifaConfed::create_knockout_stage
        create_knockout_stage(this);
    }
}

/// Writes the staff history records of a nation's fate in the Confederations Cup (virtual +0x44); returns 0.
///
/// In the groups (`stage`, signed byte, below 1): `outcome` 6 (through), qualified for the round (Staff_Records, the
/// record `european_cup_add_qualified_record`: stage 0, round 0x96, weight 0x19); 0xfe (out), failed to qualify (round
/// 0x41c, weight 0x19). In the knockout (stage 1): 0 (through), qualified with the fixture's `round_prefix`, the round
/// code of its round (`round_number`) in the knockout's round table and the weight `scale_by_round`(0x32, 0x64, round,
/// 2); 0xff (out), knocked out with the fixture's `round_prefix` and `round_name` and `scale_by_round`(0x32, 0x64, round,
/// 5); 1, 2 and 3 the winners, runners-up and third-placed records (`african_nations_record_final_result` with 0x86a800,
/// 0x86b0b0, 0x86b710), and for the winners `left` gets 4 (not checked for null); 4, nothing.
/// Original: `FifaConfed::update_staff_records_for_status` (0x58be70, fifa_confed.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn fifa_confed_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, left: usize, game: usize, a6: u32) -> u32 {
    let l = League(this);
    let (outcome, stage) = (outcome as u8, stage as u8 as i8);
    let comp = l.competition().addr();
    if stage < 1 {
        covered!("cx06_8 confed group records");
        match outcome {
            6 => european_cup_add_qualified_record(club, comp, 0, 0x96, 0x19),
            0xfe => european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x19),
            _ => {}
        }
        return 0;
    }
    if stage != 1 {
        return 0;
    }
    let game = Fixture(game);
    match outcome {
        0 => {
            let round = game.round_number();
            let weight = scale_by_round(0x32, 0x64, round, 2);
            let knockout = Cup(read_usize(l.stages() + 4));
            let code = read_i16(knockout.round_table().wrapping_add((round as isize * cup_round::SIZE as isize) as usize) + cup_round::ROUND_CODE + 0x68) as u16 as u32;
            european_cup_add_qualified_record(club, comp, game.round_prefix() as u16 as u32, code, weight);
        }
        0xff => {
            covered!("cx06_8 confed knocked out");
            let weight = scale_by_round(0x32, 0x64, game.round_number(), 5);
            european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
        }
        1 => {
            covered!("cx06_8 confed winners");
            african_nations_record_final_result(0x86a800, club, game.addr(), a6); // Staff_Records::add_cup_winners_record
            write_u8(left, 4);
        }
        2 => african_nations_record_final_result(0x86b0b0, club, game.addr(), a6), // Staff_Records::add_cup_runners_up_record
        3 => african_nations_record_final_result(0x86b710, club, game.addr(), a6), // Staff_Records::add_cup_third_place_record
        _ => {}
    }
    0
}

/// Stores a nation's progress in the Confederations Cup (`group_championship_progress`): in the groups (stage below 1)
/// current 1→1, 2→3, 3→5, 4→7; best 1→1, 2→3, 3→5, 4→7; worst 1→2, 2→3, 3→5, 4→7.
/// Original: `FifaConfed::set_club_progress` (0x58cba0, fifa_confed.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn fifa_confed_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx06_8 confed club progress");
    group_championship_progress(this, club, stage, current, best, worst, 1, [[1, 3, 5, 7], [1, 3, 5, 7], [2, 3, 5, 7]]);
}

/// Comparer for `fifa_confed_advance_stage`: the semi-finals allocate and draw (they cannot run twice), so only the
/// original runs; the plan: `.current_stage()` one up (unchanged past the last stage).
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    let last = (l.stage_count() as i32).wrapping_sub(1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIFA_CONFED_ADVANCE_STAGE)(this);
    let want = if before >= last { before } else { before + 1 };
    SCOREBOARD.record(l.current_stage() as i32 == want, || format!("fifa_confed_advance_stage({:#x}): stage {} -> {}", this, before, l.current_stage() as i32));
}

/// Comparer for `fifa_confed_update_staff_records_for_status`: the records go to the managers' histories and end the
/// call-ups (they cannot run twice), so only the original runs; the plan: it returns 0 and the winners' `left` is 4.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, left: usize, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, usize, u32) -> u32>(IDX_FIFA_CONFED_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, left, game, a6);
    let winners = stage as u8 == 1 && outcome as u8 == 1;
    SCOREBOARD.record(r == 0 && (!winners || read_u8(left) == 4), || format!("fifa_confed_update_staff_records_for_status(outcome {}, stage {}) returned {}", outcome as u8, stage as u8 as i8, r));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_FIFA_CONFED_SET_CLUB_PROGRESS);
    compare_group_championship_progress("fifa_confed_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || fifa_confed_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx06_9: the Confederations Cup's fate news text (fifa_confed.cpp) ----------

/// The final-stage template of a nation's fate in the Confederations Cup: 1 "{nation} win {cup}", 2 "finish runners-up
/// in", 3 "finish third place in", 4 "finish fourth place in", 0xff "knocked out of", any other "through to next round
/// in".
pub(crate) fn confed_final_format(outcome: u8) -> usize {
    match outcome {
        1 => 0x98732c,
        2 => 0x9872c8,
        3 => 0x987264, // finish third place in
        4 => 0x987200,
        0xff => 0x98713c,
        _ => 0x987198,
    }
}

/// Writes the news text of a nation's fate in the Confederations Cup (`group_championship_fate_text`): in the groups
/// (stage below 1) through, "{nation} qualify for semi-finals" (0x9c74b4) or the group news; out, the group news; in the
/// knockout (stage 1) the cup tie news or, without it, `confed_final_format` with the nation's and the cup's short names
/// and links. Every outcome of the knockout has a template.
/// Original: `FifaConfed::build_fate_news_text` (0x58ba10, fifa_confed.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn fifa_confed_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    covered!("cx06_9 confed fate text");
    let finals = [(outcome as u8, confed_final_format(outcome as u8))];
    group_championship_fate_text(this, club_id, outcome, stage, a4, fixture, a6, a8, news, text, 1, None, 0x9c74b4, &finals);
}

/// Comparer for `fifa_confed_build_fate_news_text`: the text-only paths side by side (`compare_text_writer`); the group
/// and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_FIFA_CONFED_BUILD_FATE_NEWS_TEXT);
    if !group_championship_text_only(outcome, stage, news, text, 1) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| fifa_confed_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("fifa_confed_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

// ---------- cx07_3: the Oceania Nations Cup results: a nation's fate text, the staff records and the progress codes (oceania_nations.cpp) ----------

/// The fate news text of a national-team tournament run in groups and a knockout (the Asian Cup's body, here with
/// the knockout stage and the qualification template as parameters).
///
/// In the group stages (stage below `knockout`, signed): through (outcome 6) with `news` the shared group news
/// (`exe::comp_util_write_group_qualify_news`(club, a4, competition, 6, news, text), cdecl), without it the template
/// `qualify` ("{nation} qualify for ...", `group_qualify_text` of cx04_5); out (0xfe) the group news with −2, whatever
/// `news` is; any other outcome, nothing. At the knockout stage: with `news` the tie result news
/// (`exe::comp_util_write_cup_tie_result_news`(club, fixture, a8, outcome, a6, text), cdecl), without it the Copa
/// América templates (`copa_america_fate_template`: win, runners-up, third, fourth, knocked out, any other "through to
/// next round") with the nation's and the competition's short names and links (`european_cup_fate_text`). After the
/// knockout, nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn nations_tournament_fate_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a8: u32, news: u32, text: usize,
        knockout: i8, qualify: usize) {
    let (s, d) = (stage as u8 as i8, outcome as u8);
    let comp = League(this).competition().addr();
    if s < knockout {
        if d == 6 {
            if news != 0 {
                exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
            } else {
                group_qualify_text(club_id, qualify, text);
            }
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, a4, comp, -2, news, text);
        }
        return;
    }
    if s != knockout {
        return;
    }
    if news != 0 {
        exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
    } else {
        european_cup_fate_text(text, club_id, copa_america_fate_template(d), read_u8(comp + competition::SHORT_GENDER_NAME), comp + competition::SHORT_NAME, comp);
    }
}

/// Whether `nations_tournament_fate_text` only writes the text on this call (what its comparers compare side by
/// side): no `news`, and through in the groups or any outcome at the knockout stage.
pub(crate) fn nations_fate_text_only(outcome: u32, stage: u32, news: u32, text: usize, knockout: i8) -> bool {
    let (s, d) = (stage as u8 as i8, outcome as u8);
    text != 0 && news == 0 && ((s < knockout && d == 6) || s == knockout)
}

/// The staff records of a national-team tournament run in groups and a knockout (virtual
/// `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS`), with the knockout stage, the group qualification round code, the
/// round spread of the knockout weight and the final places that get a record as parameters. Returns 0.
///
/// In the group stages (stage below `knockout`, signed): through (6) the qualification record
/// (`european_cup_add_qualified_record`(club, competition, 0, `group_round`, 0x19)); out (0xfe) the failed-to-qualify
/// record (`european_cup_add_failed_to_qualify_record`(club, competition, 0x41c, 0x19)). At the knockout stage
/// (`.stages()`[knockout]): through (0) the qualification record with the fixture's round prefix and the next round's
/// code in the knockout's round table and the weight `scale_by_round`(0x28, 0x64, round, `spread`); out (0xff) the
/// knocked-out record with the fixture's round prefix and name and the same weight; the places 1, 2, 3 present in
/// `finals` the champion, runner-up and third-place records (Staff_Records 0x86a800, 0x86b0b0, 0x86b710 with the club,
/// the fixture and `a6`); anything else, nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn nations_tournament_staff_records(this: League, club: usize, outcome: u32, stage: u32, game: usize, a6: u32,
        knockout: i8, group_round: u32, spread: u32, finals: &[u8]) -> u32 {
    let game = Fixture(game);
    let (d, s) = (outcome as u8, stage as u8 as i8);
    let comp = this.competition().addr();
    if s < knockout {
        if d == 6 {
            european_cup_add_qualified_record(club, comp, 0, group_round, 0x19);
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x19);
        }
        return 0;
    }
    if s != knockout {
        return 0;
    }
    match d {
        0 => {
            let r = game.round_number();
            let weight = scale_by_round(0x28, 0x64, r, spread);
            let rounds = Cup(read_usize(this.stages() + knockout as usize * 4)).round_table();
            // the next round's code (the original reads +0x6f of round r)
            let code = read_i16(rounds.wrapping_add((r as isize as usize + 1).wrapping_mul(cup_round::SIZE)) + cup_round::ROUND_CODE) as u16 as u32;
            european_cup_add_qualified_record(club, comp, game.round_prefix() as u16 as u32, code, weight);
        }
        0xff => {
            let weight = scale_by_round(0x28, 0x64, game.round_number(), spread);
            // simplification: the round prefix and name go in registers with garbage in the high 16 bits; 0x86c000 reads the words
            european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
        }
        p if finals.contains(&p) => {
            let record = [0x86a800, 0x86b0b0, 0x86b710][p as usize - 1]; // Staff_Records: champion, runner-up, third place
            african_nations_record_final_result(record, club, game.addr(), a6);
        }
        _ => {}
    }
    0
}

/// The Oceania Nations Cup knockout stage (semi-finals, third place and final) after its two groups.
const OCEANIA_NATIONS_KNOCKOUT: i8 = 1;

/// Writes the news text of a nation's fate in the Oceania Nations Cup (`nations_tournament_fate_text`): in the two
/// groups (stage below 1) through "{nation} qualify for semi finals" (0xa6a130) or the group news, out the group news;
/// in the knockout (stage 1) the tie news or the Copa América templates.
/// Original: `OceaniaNations::build_fate_news_text` (0x799300, oceania_nations.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn oceania_nations_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    covered!("cx07_3 oceania nations fate text");
    let knockout = OCEANIA_NATIONS_KNOCKOUT; // cx07_3: the stage of the Oceania knockout texts
    nations_tournament_fate_text(this, club_id, outcome, stage, a4, fixture, a6, a8, news, text, knockout, 0xa6a130);
}

/// Comparer for `oceania_nations_build_fate_news_text`: the text-only paths side by side into two Texts
/// (`compare_text_writer`); the group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_oceania_nations_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_OCEANIA_NATIONS_BUILD_FATE_NEWS_TEXT);
    if !nations_fate_text_only(outcome, stage, news, text, OCEANIA_NATIONS_KNOCKOUT) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| oceania_nations_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("oceania_nations_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

/// rule: in the two Oceania Nations Cup groups (stage below 1) a nation going through gets the qualification record
/// (round code 0x82, weight 25) and one going out the failed-to-qualify record; in the knockout (stage 1) a nation going
/// through gets the qualification by round (weight 40 to 100 over one round), one going out the knocked-out record, and
/// the winner, runner-up and third place the final records; the fourth place gets nothing
/// (`nations_tournament_staff_records`)
/// Original: `OceaniaNations::update_staff_records_for_status` (0x799760, oceania_nations.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn oceania_nations_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, a6: u32) -> u32 {
    covered!("cx07_3 oceania nations staff records");
    let knockout = OCEANIA_NATIONS_KNOCKOUT; // cx07_3: the stage of the Oceania knockout records
    nations_tournament_staff_records(League(this), club, outcome, stage, game, a6, knockout, 0x82, 1, &[1, 2, 3])
}

/// Comparer for `oceania_nations_update_staff_records_for_status`: the records go to the managers' history (they
/// cannot run twice); only the original, checking the return of 0.
pub(crate) unsafe extern "thiscall" fn compare_oceania_nations_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_OCEANIA_NATIONS_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, a6);
    SCOREBOARD.record(r == 0, || format!("oceania_nations_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Stores a nation's progress in the Oceania Nations Cup statistics (`group_championship_progress` of cx04_5): in the
/// groups (stage below 1) current 1→1, 2→3, 3→5; best 1, 2→1, 3→5; worst 1, 2→3, 3→5; a 4 and the knockout codes as
/// they come.
/// Original: `OceaniaNations::set_club_progress` (0x79a490, oceania_nations.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn oceania_nations_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx07_3 oceania nations progress");
    group_championship_progress(this, club, stage, current, best, worst, 1, [[1, 3, 5, 4], [1, 1, 5, 4], [3, 3, 5, 4]]); // cx07_3: the Oceania codes
}

/// Comparer for `oceania_nations_set_club_progress`: side by side on the 3 bytes of the nation's entry
/// (`compare_group_championship_progress` of cx04_5).
pub(crate) unsafe extern "thiscall" fn compare_oceania_nations_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_OCEANIA_NATIONS_SET_CLUB_PROGRESS);
    compare_group_championship_progress("oceania_nations_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || oceania_nations_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx07_4: the Oceania Nations Cup turnover, stage advance and knockout (oceania_nations.cpp) ----------

/// The file name of oceania_nations.cpp for the error boxes.
const OCEANIA_NATIONS_SOURCE: usize = 0xa6a0ec;

/// rule: the Oceania Nations Cup is every two years: when it ends the table and stages are undone, the season goes to
/// the statistics history, the year goes up 2 and the rules are set up again (`nations_tournament_new_season` of
/// cx05_5; the box at line 0x2fd)
/// Original: `OceaniaNations::start_new_season` (0x7998e0, oceania_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn oceania_nations_start_new_season(this: usize) {
    covered!("cx07_4 oceania nations new edition");
    let years = 2i16; // cx07_4: the Oceania Nations Cup every two years
    nations_tournament_new_season(League(this), years, OCEANIA_NATIONS_SOURCE, 0x2fd);
}

/// Comparer for `oceania_nations_start_new_season`: only the original (it frees and destroys), then the plan: the year
/// up 2, `.current_stage()` −1, `.active()` 0 and `.season_closed()` 0.
pub(crate) unsafe extern "thiscall" fn compare_oceania_nations_start_new_season(this: usize) {
    let league = League(this);
    let year = league.year();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OCEANIA_NATIONS_START_NEW_SEASON)(this);
    let ok = league.year() == year.wrapping_add(2) && league.current_stage() == usize::MAX && league.active() == 0 && league.season_closed() == 0;
    SCOREBOARD.record(ok, || format!("oceania_nations_start_new_season({:#x}): year {} -> {}, stage {}", this, year, league.year(), league.current_stage() as i32));
}

/// rule: the Oceania Nations Cup moves on one stage when the current one ends; on reaching stage 1 (after the two
/// groups) it builds the knockout; going past the last stage is an error (the box at line 0x30f)
/// Original: `OceaniaNations::advance_stage` (0x7999d0, oceania_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn oceania_nations_advance_stage(this: usize) {
    let knockout_at = 1; // cx07_4: the Oceania knockout after the groups
    con_merc_cup_advance_stage_cqs11_next_stage(League(this), OCEANIA_NATIONS_SOURCE, 0x30f, knockout_at, 0x799c50, "cx07_4 oceania nations next stage");
}

/// Comparer for `oceania_nations_advance_stage`: only the original (the knockout allocates and draws), then +0x30 one
/// up (unchanged on the last stage).
pub(crate) unsafe extern "thiscall" fn compare_oceania_nations_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OCEANIA_NATIONS_ADVANCE_STAGE);
    con_merc_cup_compare_advance_stage("oceania_nations_advance_stage", League(this), || o(this))
}

/// The Oceania Nations Cup semi-finals (stage 1): group A's winner against group B's runner-up and group A's runner-up
/// against group B's winner.
///
/// A vector of 4 (`exe::crt_malloc`(0x10); out of memory: the box at line 0x366 and nothing more): A's winner, B's
/// runner-up, A's runner-up, B's winner (group A is the cup's own table, group B the stage 0;
/// `exe::league_get_table_row`), then the knockout (`nations_knockout_from` of cx07_2, stage 1, 4 teams; no stage: the
/// box at line 0x37d).
/// Original: `OceaniaNations::create_knockout_stage` (0x799c50, oceania_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn oceania_nations_create_knockout_stage(this: usize) {
    let league = League(this);
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        return show_error_at(OCEANIA_NATIONS_SOURCE, 0x366);
    }
    covered!("cx07_4 oceania nations semi-finals");
    let group_b = read_usize(league.stages());
    let pairs = [(this, 0), (group_b, 1), (this, 1), (group_b, 0)]; // cx07_4: the semi-final pairs
    for (k, &(group, row)) in pairs.iter().enumerate() {
        write_usize(teams + k * 4, table_row_club(group, row));
    }
    nations_knockout_from(league, 1, 4, teams, OCEANIA_NATIONS_SOURCE, 0x37d);
}

/// Comparer for `oceania_nations_create_knockout_stage`: only the original (the stage allocates and the first round is
/// set up), then the plan (`check_nations_knockout`).
pub(crate) unsafe extern "thiscall" fn compare_oceania_nations_create_knockout_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OCEANIA_NATIONS_CREATE_KNOCKOUT_STAGE)(this);
    check_nations_knockout("oceania_nations_create_knockout_stage", League(this), 1);
}

// ---------- cx07_5: the Olympic football results: a nation's fate text, the staff records and the progress codes (olympics.cpp) ----------

/// The Olympic football knockout stage (quarter-finals to final) after its four groups.
const OLYMPICS_KNOCKOUT: i8 = 3;

/// Writes the news text of a nation's fate in the Olympic football (`nations_tournament_fate_text` of cx07_3): in the
/// four groups (stage below 3) through "{nation} qualify for quarter finals" (0x98737c) or the group news, out the
/// group news; in the knockout (stage 3) the tie news or the Copa América templates.
/// Original: `Olympics::build_fate_news_text` (0x79fea0, olympics.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn olympics_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    covered!("cx07_5 olympics fate text");
    let knockout = OLYMPICS_KNOCKOUT; // cx07_5: the stage of the Olympic knockout texts
    nations_tournament_fate_text(this, club_id, outcome, stage, a4, fixture, a6, a8, news, text, knockout, 0x98737c);
}

/// Comparer for `olympics_build_fate_news_text`: the text-only paths side by side into two Texts
/// (`compare_text_writer`); the group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_olympics_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_OLYMPICS_BUILD_FATE_NEWS_TEXT);
    if !nations_fate_text_only(outcome, stage, news, text, OLYMPICS_KNOCKOUT) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| olympics_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("olympics_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

/// rule: in the four Olympic football groups (stage below 3) a nation going through gets the qualification record
/// (weight 25) and one going out the failed-to-qualify record; in the knockout (stage 3) a nation going through gets
/// the qualification by round (weight 40 to 100 over three rounds), one going out the knocked-out record, and the
/// winner and runner-up the final records; third and fourth places get nothing (`nations_tournament_staff_records` of
/// cx07_3)
/// Original: `Olympics::update_staff_records_for_status` (0x7a0300, olympics.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn olympics_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, a6: u32) -> u32 {
    covered!("cx07_5 olympics staff records");
    let knockout = OLYMPICS_KNOCKOUT; // cx07_5: the stage of the Olympic knockout records
    nations_tournament_staff_records(League(this), club, outcome, stage, game, a6, knockout, 0x78, 3, &[1, 2])
}

/// Comparer for `olympics_update_staff_records_for_status`: the records go to the managers' history (they cannot run
/// twice); only the original, checking the return of 0.
pub(crate) unsafe extern "thiscall" fn compare_olympics_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_OLYMPICS_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, a6);
    SCOREBOARD.record(r == 0, || format!("olympics_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Stores a nation's progress in the Olympic football statistics (`group_championship_progress` of cx04_5): in the
/// groups (stage below 3) current 1→5, 2, 3→9, 4→13; best 1, 2→1, 3→9, 4→13; worst as current; afterwards as they
/// come.
/// Original: `Olympics::set_club_progress` (0x7a15d0, olympics.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn olympics_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx07_5 olympics progress");
    group_championship_progress(this, club, stage, current, best, worst, 3, [[5, 9, 9, 0xd], [1, 1, 9, 0xd], [5, 9, 9, 0xd]]); // cx07_5: the Olympic codes
}

/// Comparer for `olympics_set_club_progress`: side by side on the 3 bytes of the nation's entry
/// (`compare_group_championship_progress` of cx04_5).
pub(crate) unsafe extern "thiscall" fn compare_olympics_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_OLYMPICS_SET_CLUB_PROGRESS);
    compare_group_championship_progress("olympics_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || olympics_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx07_6: the Olympic football turnover, stage advance and knockout (olympics.cpp) ----------

/// The file name of olympics.cpp for the error boxes.
const OLYMPICS_SOURCE: usize = 0xa6a360;

/// rule: the Olympic football is every four years: when it ends the table and stages are undone, the season goes to
/// the statistics history, the year goes up 4 and the rules are set up again (`nations_tournament_new_season` of
/// cx05_5; the box at line 0x291)
/// Original: `Olympics::start_new_season` (0x7a0450, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_start_new_season(this: usize) {
    covered!("cx07_6 olympics new edition");
    let years = 4i16; // cx07_6: the Olympic football every four years
    nations_tournament_new_season(League(this), years, OLYMPICS_SOURCE, 0x291);
}

/// Comparer for `olympics_start_new_season`: only the original (it frees and destroys), then the plan: the year up 4,
/// `.current_stage()` −1, `.active()` 0 and `.season_closed()` 0.
pub(crate) unsafe extern "thiscall" fn compare_olympics_start_new_season(this: usize) {
    let league = League(this);
    let year = league.year();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_START_NEW_SEASON)(this);
    let ok = league.year() == year.wrapping_add(4) && league.current_stage() == usize::MAX && league.active() == 0 && league.season_closed() == 0;
    SCOREBOARD.record(ok, || format!("olympics_start_new_season({:#x}): year {} -> {}, stage {}", this, year, league.year(), league.current_stage() as i32));
}

/// rule: the Olympic football moves on one stage when the current one ends; on reaching stage 3 (after the four
/// groups) it builds the knockout; going past the last stage is an error (the box at line 0x2a3)
/// Original: `Olympics::advance_stage` (0x7a0540, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_advance_stage(this: usize) {
    let knockout_at = 3; // cx07_6: the Olympic knockout after the groups
    con_merc_cup_advance_stage_cqs11_next_stage(League(this), OLYMPICS_SOURCE, 0x2a3, knockout_at, 0x7a07c0, "cx07_6 olympics next stage");
}

/// Comparer for `olympics_advance_stage`: only the original (the knockout allocates and draws), then +0x30 one up
/// (unchanged on the last stage).
pub(crate) unsafe extern "thiscall" fn compare_olympics_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_ADVANCE_STAGE);
    con_merc_cup_compare_advance_stage("olympics_advance_stage", League(this), || o(this))
}

/// The Olympic football quarter-finals (stage 3): A1, B2, C1, D2, A2, B1, C2, D1 (group A is the cup's own table,
/// groups B to D the stages 0 to 2), in that order.
///
/// A vector of 8 (`exe::crt_malloc`(0x20); out of memory: the box at line 0x2fb and nothing more) with the clubs read
/// straight from the rows of each group's table, then the knockout (`nations_knockout_from` of cx07_2, stage 3, 8
/// teams; no stage: the box at line 0x316).
/// Original: `Olympics::create_knockout_stage` (0x7a07c0, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_create_knockout_stage(this: usize) {
    let league = League(this);
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(OLYMPICS_SOURCE, 0x2fb);
    }
    covered!("cx07_6 olympics quarter-finals");
    let group_table = |g: usize| if g == 0 { league.table() } else { League(read_usize(league.stages() + (g - 1) * 4)).table() };
    let order = [(0, 0), (1, 1), (2, 0), (3, 1), (0, 1), (1, 0), (2, 1), (3, 0)]; // cx07_6: (group, row) of each quarter-finalist
    for (k, &(g, row)) in order.iter().enumerate() {
        write_usize(teams + k * 4, read_usize(group_table(g) + row * league_table_row::SIZE + league_table_row::CLUB));
    }
    nations_knockout_from(league, 3, 8, teams, OLYMPICS_SOURCE, 0x316);
}

/// Comparer for `olympics_create_knockout_stage`: only the original (the stage allocates and the first round is set
/// up), then the plan (`check_nations_knockout`).
pub(crate) unsafe extern "thiscall" fn compare_olympics_create_knockout_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_CREATE_KNOCKOUT_STAGE)(this);
    check_nations_knockout("olympics_create_knockout_stage", League(this), 3);
}

// ---------- cx07_7: the Olympic football group A table, the group stages and the predicted positions (olympics.cpp) ----------

/// The Olympic football finalists drawn: a list of 16 club pointers (the groups one after the other, four each).
const OLYMPICS_DRAWN_CLUBS: usize = 0xee;
/// The count of the drawn list (dword).
const OLYMPICS_DRAWN_COUNT: usize = 0xf2;

/// The predicted positions of the 16 Olympic finalists, by reputation.
const OLYMPICS_POSITIONS: [u32; 16] = [1, 2, 3, 3, 5, 5, 5, 5, 9, 9, 9, 9, 13, 13, 13, 13];

/// Rule: group A of the Olympic football has 4 nations, drawn entries 0 to 3 (the list holds the groups one after the
/// other), each in the row of its order; human managers get the group draw news.
///
/// 4 teams (`.set_club_count()`), the table `.set_table()` (`exe::crt_malloc`(0xec): 4 rows of 0x3b bytes; out of
/// memory, the error box at line 0x1e3 and returns 0), each row i with drawn entry i (`exe::league_init_table_row`:
/// push 0; push 0; push national team; push i; mov ecx, this -> thiscall, ret 0x10; the index a dword whose high bytes
/// are stack leftovers, read as a byte), the group draw news (`exe::league_send_group_draw_news`) and returns 1.
/// Original: `Olympics::init_group_a_table` (0x7a0140, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_init_group_a_table(this: usize) -> u32 {
    let league = League(this);
    league.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    league.set_table(t);
    if t == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x1e3);
        return 0;
    }
    let mut i = 0i8;
    while (i as i16) < league.club_count() {
        covered!("cx07_7 olympics group a row");
        let drawn = read_usize(read_usize(this + OLYMPICS_DRAWN_CLUBS) + i as usize * 4); // cx07_7: drawn entry i in row i
        exe::league_init_table_row(league, i as u8 as u32, drawn, 0, 0);
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(league);
    1
}

/// Comparer for `olympics_init_group_a_table`: only the original (the table and each row's history allocate, the news
/// goes out); then the plan: returns 1, 4 teams and in row i the drawn entry i.
pub(crate) unsafe extern "thiscall" fn compare_olympics_init_group_a_table(this: usize) -> u32 {
    let list = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_OLYMPICS_INIT_GROUP_A_TABLE);
    if list == 0 {
        return o(this);
    }
    let plan: [usize; 4] = core::array::from_fn(|i| read_usize(list + i * 4));
    let r = o(this);
    let league = League(this);
    let t = league.table();
    let read: [usize; 4] = core::array::from_fn(|i| if t != 0 { read_usize(t + i * league_table_row::SIZE) } else { 0 });
    SCOREBOARD.record(r == 1 && league.club_count() == 4 && read == plan, || format!("olympics_init_group_a_table({:#x}): returned {}, rows {:x?} plan {:x?}", this, r, read, plan));
    r
}

/// Group g + 1 (g = 0 to 2, groups B to D) of the Olympic football as a League_Stage: a vector of 4
/// (`exe::crt_malloc`(0x10); out of memory: the box at line 0x2c5 and 0) with drawn entries 4(g + 1) to 4(g + 1) + 3,
/// then `nations_group_stage` of cx05_3 with 4 teams (no stage: the box at line 0x2dc).
/// Original: `Olympics::create_group_stage` (0x7a05d0, olympics.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn olympics_create_group_stage(this: usize, g: i32) -> u32 {
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x2c5);
        return 0;
    }
    covered!("cx07_7 olympics group stage");
    let first = (g + 1) as usize * 4; // cx07_7: the group's first drawn entry
    for k in 0..4usize {
        write_usize(teams + k * 4, read_usize(read_usize(this + OLYMPICS_DRAWN_CLUBS) + (first + k) * 4));
    }
    nations_group_stage(League(this), g, 4, teams, OLYMPICS_SOURCE, 0x2dc)
}

/// Comparer for `olympics_create_group_stage`: only the original (the stage allocates, the news goes out); then, when
/// it returns 1, the plan: the stage at [+0xc][g], +0x30 = g, four teams, the cup's year and, in its table, the drawn
/// 4(g + 1) to 4(g + 1) + 3 (in any order: the constructor sorts the table).
pub(crate) unsafe extern "thiscall" fn compare_olympics_create_group_stage(this: usize, g: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32) -> u32>(IDX_OLYMPICS_CREATE_GROUP_STAGE);
    let list = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    if list == 0 || !(0..3).contains(&g) {
        return o(this, g);
    }
    let mut plan: Vec<usize> = (0..4).map(|k| read_usize(list + ((g + 1) as usize * 4 + k) * 4)).collect();
    let r = o(this, g);
    if r == 1 {
        let league = League(this);
        let f = League(read_usize(league.stages() + g as usize * 4));
        let t = if !f.is_null() { f.table() } else { 0 };
        let mut read: Vec<usize> = if t != 0 { (0..4).map(|k| read_usize(t + k * league_table_row::SIZE)).collect() } else { Vec::new() };
        read.sort_unstable();
        plan.sort_unstable();
        let ok = !f.is_null() && league.current_stage() as i32 == g && f.club_count() == 4 && f.year() == league.year() && read == plan;
        SCOREBOARD.record(ok, || format!("olympics_create_group_stage({}): the stage does not match the plan ({:x?} read {:x?})", g, plan, read));
    }
    r
}

/// The predicted positions of the Olympic football: the 16 finalists (`OLYMPICS_DRAWN_CLUBS`, count
/// `OLYMPICS_DRAWN_COUNT` dword) by reputation (`predicted_by_reputation_of_copy`): 1, 2, two 3s, four 5s, four 9s and
/// four 13s (boxes at lines 0x44d and 0x455).
/// Original: `Olympics::set_predicted_positions` (0x7a13e0, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_set_predicted_positions(this: usize) {
    covered!("cx07_7 olympics predicted positions");
    predicted_by_reputation_of_copy(this, read_usize(this + OLYMPICS_DRAWN_CLUBS), read_i32(this + OLYMPICS_DRAWN_COUNT), &OLYMPICS_POSITIONS, OLYMPICS_SOURCE, (0x44d, 0x455));
}

/// Comparer for `olympics_set_predicted_positions`: only the original (the statistics entries are created), then the
/// positions read back against the plan (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_olympics_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_SET_PREDICTED_POSITIONS);
    let (list, n) = (read_usize(this + OLYMPICS_DRAWN_CLUBS), read_i32(this + OLYMPICS_DRAWN_COUNT));
    let clubs: Vec<usize> = if list != 0 && (0..=64).contains(&n) { (0..n as usize).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
    o(this);
    predicted_by_reputation_check("olympics_set_predicted_positions", this, &clubs, &OLYMPICS_POSITIONS);
}
