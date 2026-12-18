use super::*;

/// The season turnover of the African World Cup qualifying: last campaign's tables, entrant list and stages freed, the
/// season archived, the next campaign's year, the entrants again, as many stages as their format needs, the predicted
/// positions, the first round, the round table and the tie tree.
///
/// `qualifying_cup_free_tables`, the stage vector (`cup::STAGES`) freed (not zeroed) and `cup::CURRENT_STAGE` = −1; the
/// season archived (`exe::comp_stats_archive_season_and_reset`, +8, thiscall, ret 4); the year up by four until it
/// reaches the game's (`advance_qualifying_campaign`); `cup::CURRENT_ROUND` = 0, `cup::SEASON_SET_UP` = 1 and
/// `cup::RUN_BY_STAGES` = 0. Then, each with its own box (wc_african_cup.cpp): the entrants (WcAfricanCup 0x9106a0,
/// thiscall, ret 0) when 0 (line 0x36a); the stage count by `AFRICAN_FORMAT` (0 or 3 → 5, 1 → 4, other → 7) in a new
/// vector (`exe::crt_malloc`(4 × count)); the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`); the
/// first round (WcAfricanCup 0x910120, thiscall, ret 0; negative: line 0x37f), the round table (virtual
/// `comp_vtable::SET_UP_RULES`; negative: 0x386) and the tie tree (virtual `cup_vtable::MAP_FIXTURE_TREE`; negative:
/// 0x38d), whose eax it returns. After a box the copy returns 0 (the original the box's eax).
/// Original: `WcAfricanCup::start_new_season` (0x910410, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_start_new_season(this: usize) -> u32 {
    use wc_cup_turnover_consts as wt;
    let cup = Cup(this);
    qualifying_cup_free_tables(cup);
    exe::crt_free(cup.stages());
    cup.set_current_stage(usize::MAX);
    let stats = read_usize(this + 8);
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    advance_qualifying_campaign(this + cup::YEAR);
    covered!("mwg_13 african qualifying rollover");
    cup.set_current_round(0);
    cup.set_season_set_up(1);
    cup.set_run_by_stages(0);
    if call_section_routine(wt::FN_WC_AFRICAN_CUP_COLLECT_ENTRANTS, this) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x36a);
        return 0;
    }
    let stages: usize = match read_u8(this + wt::AFRICAN_FORMAT) {
        0 | 3 => 5,
        1 => 4,
        _ => 7,
    };
    cup.set_stage_count(stages);
    cup.set_stages(exe::crt_malloc((stages as u32) << 2));
    call_cup_virtual(cup, comp_vtable::SET_PREDICTED_POSITIONS);
    if call_section_routine(wt::FN_WC_AFRICAN_CUP_SET_UP_FIRST_ROUND, this) < 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x37f);
        return 0;
    }
    if call_cup_virtual(cup, comp_vtable::SET_UP_RULES) < 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x386);
        return 0;
    }
    let r = call_cup_virtual(cup, cup_vtable::MAP_FIXTURE_TREE);
    if r < 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x38d);
        return 0;
    }
    r as u32
}

/// Comparer for `wc_african_cup_start_new_season` (original only, then the plan).
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WC_AFRICAN_CUP_START_NEW_SEASON);
    compare_qualifying_turnover("wc_african_cup_start_new_season", League(this), || o(this))
}

/// A World Cup qualifying section's next campaign: the year goes up in steps of four until it is no longer before the
/// game's year (the section's year a signed word, the game's [`G_CURRENT_DATE_YEAR`] an unsigned one, read again on
/// each step).
pub(crate) unsafe fn advance_qualifying_campaign(year_at: usize) {
    while (read_i16(year_at) as i32) < read_u16(G_CURRENT_DATE_YEAR) as i32 {
        write_i16(year_at, read_i16(year_at).wrapping_add(4));
    }
}

/// The plan of a qualifying turnover (only the original runs: it frees and rebuilds): the year went up by a multiple
/// of four and is no longer before the game's year, and the season is open.
pub(crate) unsafe fn compare_qualifying_turnover(name: &str, this: League, original: impl FnOnce() -> u32) -> u32 {
    let before = this.year() as i32;
    let r = original();
    let after = this.year() as i32;
    let ok = after >= before && (after - before) % 4 == 0 && after >= read_u16(G_CURRENT_DATE_YEAR) as i32 && this.season_closed() == 0;
    SCOREBOARD.record(ok, || format!("{}({:#x}): year {} -> {}, +0x4c {}", name, this.addr(), before, after, this.season_closed()));
    r
}

/// The common first half of the African and CONCACAF qualifying turnovers (Cup objects): the team, round and tie tables
/// freed and zeroed (as the cup turnover template), the entrant list (`CUP_ENTRANT_LIST`) freed (not zeroed; the
/// African one even when null: `free(0)` does nothing) and the stages destroyed (`destroy_comp_stages`).
pub(crate) unsafe fn qualifying_cup_free_tables(cup: Cup) {
    cup.set_season_closed(0);
    if cup.team_table() != 0 {
        exe::crt_free(cup.team_table());
        cup.set_team_table(0);
    }
    if cup.round_table() != 0 {
        exe::crt_free(cup.round_table());
        cup.set_round_table(0);
    }
    if cup.tie_tables() != 0 {
        let mut i = 0i32;
        while i < cup.round_count() as i32 {
            let p = read_usize(cup.tie_tables() + i as usize * 4);
            if p != 0 {
                exe::crt_free(p);
                write_usize(cup.tie_tables() + i as usize * 4, 0);
            }
            i += 1;
        }
        exe::crt_free(cup.tie_tables());
        cup.set_tie_tables(0);
    }
    let list = read_usize(cup.addr() + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    if list != 0 {
        exe::crt_free(list);
    }
    destroy_comp_stages(League(cup.addr()));
}

/// rule: the African qualifying fate news: in the groups (stage codes 0x407 to 0x40b and the final group 0x472), the
/// shared group sentence, or, in short, "qualify for Final" (fate 6) and "qualify for the World Cup" (fate 7); in the
/// first round (stage −1) and in the ties (code 0), the shared tie sentence, or, in short, "qualify for 2nd round" or
/// "knocked out in 1st round" in the first round and "qualify for" or "knocked out of" the World Cup in the ties
///
/// `this.build_fate_news_text(club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, text)` (virtual +0x48; the
/// club in [`G_CLUB_TABLE`] by index, the fate byte, the stage byte (signed), the stage code (a signed word), four
/// values passed on, `full_sentence` and the Text).
///
/// Stage other than −1 with a code: a code outside 0x407..=0x40b and 0x472 writes nothing. With `full_sentence`, the
/// shared group sentence (`exe::comp_util_write_group_qualify_news`(club_index, code, the competition record
/// `league::COMPETITION`, the fate dword, full_sentence, text), cdecl). Otherwise fate 6: "qualify for Final" with the
/// club's link; fate 7: "qualify for the World Cup" (the World Cup record of [`KEY_CLUB_COMP_FIFA_WORLD_CUP`]: its short
/// gender and short name) with the club's link and the World Cup's; any other fate, the shared group sentence with 0
/// for `full_sentence`.
///
/// Stage −1 or code 0: with `full_sentence`, the shared tie sentence (`exe::comp_util_write_cup_tie_result_news`(
/// club_index, a5, a8, the fate dword, a6, text), cdecl). Otherwise in the first round (stage −1) fate 1 "qualify for
/// 2nd round in qualifiers", any other "knocked out in 1st round qualifier" (the club only); in a tie fate 1 "qualify
/// for", any other "knocked out of" the World Cup (its gender and short name); then the World Cup's link and the
/// club's, in that order.
/// Original: `WcAfricanCup::build_fate_news_text` (0x90fe00, wc_african_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn wc_african_cup_build_fate_news_text(this: usize, club_index: u32, fate: u32, stage: u32, code: u32, a5: u32, a6: u32, a7: u32, a8: u32, full_sentence: u32, text: usize) {
    use wc_african_fate_texts as t;
    let _ = a7;
    let comp = League(this).competition().addr();
    let club = club_of_index(club_index);
    let world_cup = key_comp_record(KEY_CLUB_COMP_FIFA_WORLD_CUP);
    let wc_name = Some((world_cup + competition::SHORT_GENDER_NAME, world_cup + competition::SHORT_NAME));
    let first_round = stage as u8 as i8 == -1;
    let raw_code = code;
    let code = code as u16 as i16;
    // simplification: on the paths without text the original leaves al with a byte of the arguments; the callers do not read it
    if !first_round && code != 0 {
        if !((0x407..=0x40b).contains(&code) || code == 0x472) {
            return;
        }
        covered!("rx11_1 african group fate");
        if full_sentence != 0 {
            return exe::comp_util_write_group_qualify_news(club_index, raw_code, comp, fate as i32, full_sentence, text);
        }
        match fate as u8 {
            6 => {
                qualifying_fate_line(text, t::QUALIFY_FOR_FINAL, club, None);
                link_fate_club(text, club);
            }
            7 => {
                qualifying_fate_line(text, t::GROUP_QUALIFY_FOR_WORLD_CUP, club, wc_name);
                link_fate_club(text, club); // rx11_1: the club's link first in a group
                link_fate_competition(text, world_cup);
            }
            _ => exe::comp_util_write_group_qualify_news(club_index, raw_code, comp, fate as i32, 0, text),
        }
        return;
    }
    covered!("rx11_1 african tie fate");
    if full_sentence != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_index, a5, a8, fate, a6, text);
    }
    let through = fate as u8 == 1;
    if first_round {
        qualifying_fate_line(text, if through { t::QUALIFY_FOR_SECOND_ROUND } else { t::KNOCKED_OUT_IN_FIRST_ROUND }, club, None);
    } else {
        qualifying_fate_line(text, if through { t::TIE_QUALIFY_FOR_WORLD_CUP } else { t::KNOCKED_OUT_OF_WORLD_CUP }, club, wc_name);
    }
    link_fate_competition(text, world_cup); // rx11_1: the World Cup's link first in a tie
    link_fate_club(text, club);
}

/// Comparers of the two fate texts: side by side into two Texts (`compare_text_writer`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_build_fate_news_text(this: usize, club_index: u32, fate: u32, stage: u32, code: u32, a5: u32, a6: u32, a7: u32, a8: u32, full_sentence: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_WC_AFRICAN_CUP_BUILD_FATE_NEWS_TEXT);
    compare_text_writer(text, || o(this, club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, text),
        |t| wc_african_cup_build_fate_news_text(this, club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, t),
        || format!("wc_african_cup_build_fate_news_text(club {}, fate {}, stage {}, code {:#x}, full {})", club_index, fate as u8, stage as u8 as i8, code as u16, full_sentence));
}

/// rule: in the African qualifying, a first round winner gets the qualification for round 0x14 (weight 25) and a loser
/// the knocked-out record (25) and the end of its campaign; in the groups, a group winner who qualifies for the World
/// Cup (7) gets its record (100) and place, a qualifier for the play-off (6) the qualification for round 0x96 (45), and
/// one going out (−2) the failed-to-qualify record (45) and the end of its campaign; in the play-off, a winner gets the
/// World Cup record (55) and place, a loser the knocked-out record (100) and the end of its campaign
///
/// `this.update_staff_records_for_status(club, outcome, stage, out, game, a6)` (virtual +0x44). The group stages by the
/// format byte (`wc_cup_turnover_consts::AFRICAN_FORMAT`): below stage 5 with format 0, below 4 with 1 or 3, below 6
/// with 2; the play-off: stage 6 with format 2, stage 4 with format 3. Stage −1, outcome 1:
/// `european_cup_add_qualified_record`(club, the competition `league::COMPETITION`, 0, 0x14, 0x19); outcome 2:
/// `knock_nation_out`(weight 0x19). A group, outcome 7: `qualify_nation_for_world_cup`(weight 0x64), returns −1;
/// outcome 6: the qualification (0, 0x96, 0x2d); 0xfe: `european_cup_add_failed_to_qualify_record`(0x14, 0x2d) and
/// `clear_national_team_competition`. The play-off, outcome 1: `qualify_nation_for_world_cup`(0x37), −1; outcome 2:
/// `knock_nation_out`(0x64). Anything else, 0.
/// Original: `WcAfricanCup::update_staff_records_for_status` (0x90fbf0, wc_african_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, out: usize, game: usize, _a6: u32) -> u32 {
    let comp = League(this).competition().addr();
    let game = Fixture(game);
    let (outcome, stage) = (outcome as u8, stage as u8 as i8);
    if stage == -1 {
        covered!("rx11_2 african first round records");
        match outcome {
            1 => european_cup_add_qualified_record(club, comp, 0, 0x14, 0x19),
            2 => knock_nation_out(club, comp, game, 0x19),
            _ => {}
        }
        return 0;
    }
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    if stage < african_groups_end(format) {
        covered!("rx11_2 african group records");
        match outcome {
            7 => {
                qualify_nation_for_world_cup(club, out, 0x64);
                return u32::MAX;
            }
            6 => european_cup_add_qualified_record(club, comp, 0, 0x96, 0x2d),
            0xfe => {
                european_cup_add_failed_to_qualify_record(club, comp, 0x14, 0x2d);
                clear_national_team_competition(Club(club)); // rx11_2: the African group's eliminated nation ends its campaign
            }
            _ => {}
        }
        return 0;
    }
    if (format == 2 && stage == 6) || (format == 3 && stage == 4) {
        covered!("rx11_2 african play-off records");
        match outcome {
            1 => {
                qualify_nation_for_world_cup(club, out, 0x37); // rx11_2: the African play-off winner to the World Cup
                return u32::MAX;
            }
            2 => knock_nation_out(club, comp, game, 0x64),
            _ => {}
        }
    }
    0
}

/// rule: when a World Cup qualifying section closes its season, every national team entered in it leaves it
///
/// NationalTeams::clear_competition_for_comp_clubs(the competition record `league::COMPETITION`) on
/// [`G_NATIONAL_TEAMS`] (`world_cup_knockout_consts::FN_NATIONALTEAMS_CLEAR_COMPETITION_FOR_COMP_CLUBS`, thiscall, ret
/// 4), whose eax it returns. Shared by the African, Asian, CONCACAF, European and Oceania sections (virtual +0x30) and
/// one more class (vtable 0x96a0d4).
/// Original: `WcAfricanCup::record_season_honours` (0x90fbe0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_qualifying_record_season_honours(this: usize) -> u32 {
    covered!("rx11_2 qualifying season honours");
    let clear: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(world_cup_knockout_consts::FN_NATIONALTEAMS_CLEAR_COMPETITION_FOR_COMP_CLUBS);
    clear(read_usize(G_NATIONAL_TEAMS), League(this).competition().addr())
}

pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, out: usize, game: usize, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, usize, u32) -> u32>(IDX_WC_AFRICAN_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS);
    let plan = african_staff_records_plan(read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), stage as u8 as i8, outcome as u8);
    compare_qualifying_staff_records("wc_african_cup_update_staff_records_for_status", club, outcome, stage, out, plan, || o(this, club, outcome, stage, out, game, a6))
}

/// Comparer for `wc_qualifying_record_season_honours`: the national teams leave the competition, which does not run
/// twice (and the original's club list is not freed: a second run would leak another), so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_wc_qualifying_record_season_honours(this: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WC_QUALIFYING_RECORD_SEASON_HONOURS)(this)
}

/// rule: the African qualifying moves on one stage at a time: from the first round to stage 0 it builds all the
/// groups, and the play-off comes at stage 6 with format 2 or at stage 4 with format 3; past the last stage it is an
/// error
///
/// At or past the last stage (`cup::STAGE_COUNT` − 1, signed), the error box of line 0x417. Otherwise
/// `cup::CURRENT_STAGE` + 1 and, by the new stage: 0, WcAfricanCup::create_group_stages; 6 with format 2
/// (`wc_cup_turnover_consts::AFRICAN_FORMAT`) or 4 with format 3, WcAfricanCup::create_playoff_stage (thiscall, ret 0,
/// called directly).
/// Original: `WcAfricanCup::advance_stage` (0x910920, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_advance_stage(this: usize) {
    let cup = Cup(this);
    let current = cup.current_stage() as i32;
    if current >= (cup.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x417);
    }
    let next = current + 1;
    cup.set_current_stage(next as usize);
    covered!("rx11_3 african next stage");
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    if next == 0 {
        call_section_routine(FN_WC_AFRICAN_CUP_CREATE_GROUP_STAGES, this);
    } else if (next == 6 && format == 2) || (next == 4 && format == 3) {
        call_section_routine(FN_WC_AFRICAN_CUP_CREATE_PLAYOFF_STAGE, this);
    }
}

/// rule: the African groups are drawn by pots: the first round winners join the seeded entrants, the list is ordered by
/// reputation and group g takes entrants g, g + groups, g + 2 × groups...; each group is a round robin league stage
/// (3 points a win, 1 a draw), with its draw news
///
/// The group layout of `african_group_layout`; a team array (`exe::crt_malloc` of 4 × size; null, the error box of line
/// 0x45e). The first round winners into the list (`place_first_round_winners`), then the list sorted (`exe::crt_qsort`
/// with the reputation comparison 0x4b07d0). For each group g: the round table (virtual
/// `comp_vtable::CREATE_SCHEDULE`(g, &rounds, &label, 0)); the teams; the stage (operator new of 0xee and
/// League_Stage::League_Stage `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the section, size, the teams, 2, the
/// record, the round table, rounds, 3, 1, 0xa, the tie-breaks {1, 2, 3, 0}, the places {1, 0, 0, 0}, the year, g, the
/// label, 0xf, 4, 0, the code 0x24 (format below 2) or 0x28, −1, 0, 2; the original pushes the words with garbage in
/// the high bytes, which the constructor does not read: the copy passes clean values) into `cup::STAGES`[g]; without a
/// stage, the error box of line 0x48b and the routine ends (the team array and the round table are not freed); with
/// it, `cup::CURRENT_STAGE` g, the round table freed and the group draw news (`exe::league_send_group_draw_news`). Last
/// the team array freed. The SEH frame covers only the stage's new.
/// Original: `WcAfricanCup::create_group_stages` (0x9109e0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_create_group_stages(this: usize) {
    let cpp = wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP;
    let cup = Cup(this);
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let Some((groups, size)) = african_group_layout(format) else {
        return; // the original goes on with stack leftovers: no format of the game reaches here
    };
    let code: u32 = if (format as i8) < 2 { 0x24 } else { 0x28 };
    let teams = exe::crt_malloc((size * 4) as u32);
    if teams == 0 {
        return show_error_at(cpp, 0x45e);
    }
    covered!("rx11_3 african groups");
    place_first_round_winners(this);
    let list = read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    exe::crt_qsort(list, read_u32(this + wc_cup_turnover_consts::AFRICAN_PLACES), 4, 0x4b07d0);
    let tiebreaks: [u8; 4] = [1, 2, 3, 0];
    let places: [u8; 4] = [1, 0, 0, 0];
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let create_schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    for g in 0..groups {
        let (mut rounds, mut label) = (0i16, 0i16);
        let table = create_schedule(this, g as u32, &mut rounds, &mut label, 0);
        for k in 0..size {
            write_usize(teams + k * 4, read_usize(list + (g + k * groups) * 4)); // rx11_3: the pots dealt across the groups
        }
        let p = exe::crt_operator_new(0xee);
        let stage = if p != 0 {
            construct(p, this, size as u32, teams, 2, League(this).competition().addr(), table, rounds as u16 as u32, 3, 1, 0xa, tiebreaks.as_ptr() as usize,
                places.as_ptr() as usize, cup.year() as u16 as u32, g as u32, label as u16 as u32, 0xf, 4, 0, code, -1, 0, 2)
        } else {
            0
        };
        write_usize(cup.stages() + g * 4, stage);
        if read_usize(cup.stages() + g * 4) == 0 {
            return show_error_at(cpp, 0x48b);
        }
        cup.set_current_stage(g);
        exe::crt_free(table);
        exe::league_send_group_draw_news(read_usize(cup.stages() + g * 4));
    }
    exe::crt_free(teams);
}

/// rule: the African play-off is a knockout cup stage between the group winners (four, or six with format 2), built as
/// the stage of its own index
///
/// n = `african_playoff_size`; a team array (`exe::crt_malloc` of 4n; null, the error box of line 0x4b3) with the
/// winner of each group k < n (row 0 of `cup::STAGES`[k]'s `league::TABLE`); the round table (virtual
/// `comp_vtable::CREATE_SCHEDULE`(n, &rounds, &label, 0); the original pushes n from a stack dword whose high bytes are
/// not set, read as the stage byte); the stage (operator new of 0xb2 and Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`,
/// thiscall, ret 0x3c: the section, n, the teams, rounds, the record, the round table, the year, n, 1, the label, 0x14,
/// 0, 0, 0, 0; the words clean) into `cup::STAGES`[n]; the array and the round table freed (`exe::crt_free`); without a
/// stage, the error box of line 0x4ca; with it, its first round set up (`exe::cup_set_up_round`(stage, 0)). The current
/// stage is not touched (advance_stage set it). The SEH frame covers only the stage's new.
/// Original: `WcAfricanCup::create_playoff_stage` (0x910d20, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_create_playoff_stage(this: usize) {
    let cpp = wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP;
    let cup = Cup(this);
    let n = african_playoff_size(read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT));
    let teams = exe::crt_malloc((n * 4) as u32);
    if teams == 0 {
        return show_error_at(cpp, 0x4b3);
    }
    covered!("rx11_3 african play-off");
    for k in 0..n {
        let group = League(read_usize(cup.stages() + k * 4));
        write_usize(teams + k * 4, read_usize(group.table())); // rx11_3: each group's winner
    }
    let create_schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut label) = (0i16, 0i16);
    let table = create_schedule(this, n as u32, &mut rounds, &mut label, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, n as u32, teams, rounds as u16 as u32, League(this).competition().addr(), table, cup.year() as u16 as u32, n as u32, 1, label as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(cup.stages() + n * 4, stage);
    exe::crt_free(teams);
    exe::crt_free(table);
    let stage = read_usize(cup.stages() + n * 4);
    if stage == 0 {
        return show_error_at(cpp, 0x4ca);
    }
    exe::cup_set_up_round(stage, 0);
}

/// Comparer for `wc_african_cup_advance_stage`: it builds stages, so only the original runs; the stage stays (at the
/// last one) or moves on by one, except that building the groups leaves it at the last group.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_advance_stage(this: usize) {
    let before = Cup(this).current_stage() as i32;
    let last_group = african_group_layout(read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT)).map_or(0, |(groups, _)| groups as i32 - 1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_AFRICAN_CUP_ADVANCE_STAGE)(this);
    let after = Cup(this).current_stage() as i32;
    let ok = after == before || if before == -1 { after == 0 || after == last_group } else { after == before + 1 };
    SCOREBOARD.record(ok, || format!("wc_african_cup_advance_stage({:#x}): stage {} -> {}", this, before, after));
}

/// Comparer for `wc_african_cup_create_group_stages`: it builds stages, so only the original runs; then the plan: the
/// current stage is the last group, and each group's table holds the entrants g, g + groups... of the sorted list.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_create_group_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_AFRICAN_CUP_CREATE_GROUP_STAGES);
    let layout = african_group_layout(read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT));
    let cup = Cup(this);
    let Some((groups, size)) = layout.filter(|_| cup.stages() != 0 && read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST) != 0) else {
        return o(this);
    };
    o(this);
    let list = read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    let mut ok = cup.current_stage() == groups - 1;
    for g in 0..groups {
        let stage = League(read_usize(cup.stages() + g * 4));
        let mut plan: Vec<usize> = (0..size).map(|k| read_usize(list + (g + k * groups) * 4)).collect();
        plan.sort_unstable();
        ok &= !stage.is_null() && league_stage_clubs(stage) == plan;
    }
    SCOREBOARD.record(ok, || format!("wc_african_cup_create_group_stages({:#x}): stage {} of {} groups of {}", this, cup.current_stage() as i32, groups, size));
}

/// Comparer for `wc_african_cup_create_playoff_stage`: it builds a stage, so only the original runs; then the plan: the
/// stage at the play-off index with the group winners (read before) in its team table, in order.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_create_playoff_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_AFRICAN_CUP_CREATE_PLAYOFF_STAGE);
    let cup = Cup(this);
    let n = african_playoff_size(read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT));
    if cup.stages() == 0 || (0..n).any(|k| read_usize(cup.stages() + k * 4) == 0) {
        return o(this);
    }
    let plan: Vec<usize> = (0..n).map(|k| read_usize(League(read_usize(cup.stages() + k * 4)).table())).collect();
    o(this);
    let stage = read_usize(cup.stages() + n * 4);
    let t = if stage != 0 { Cup(stage).team_table() } else { 0 };
    let read: Vec<usize> = if t != 0 { (0..n).map(|k| read_usize(t + k * 6)).collect() } else { Vec::new() };
    SCOREBOARD.record(read == plan, || format!("wc_african_cup_create_playoff_stage({:#x}): {:x?} plan {:x?}", this, read, plan));
}

/// rule: the African qualifying progress of a nation: in the first round the winner is 1 at best and 21 (19 with six
/// groups) now, the loser 25; in the groups the places map to bands of the final position (five groups: 1, 6, 11, 16,
/// 21; four groups: 1, 5, 9, 13, 17, 21, the winners 3 now with format 3; six groups: 1, 7, 13, 19, the winners 4 at
/// worst); in the play-off the winner 1 and the loser 3 (4 with six groups)
///
/// The codes of `african_progress_codes` into the nation's statistics entry (`exe::comp_stats_find_club_entry`, not
/// checked for null; `write_progress_codes`).
/// Original: `WcAfricanCup::set_club_progress` (0x9115a0, wc_african_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let this = League(this);
    covered!("rx11_4 african progress");
    let e = exe::comp_stats_find_club_entry(this.comp_stats(), club);
    let format = read_u8(this.addr() + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let (c, b, w) = african_progress_codes(format, stage as i8, current as u8, best as u8, worst as u8);
    write_progress_codes(e, c, b, w);
}

/// rule: a nation's status in the African, Asian, CONCACAF and Oceania qualifying is qualified (−2) while its progress
/// code (stat 0x12) is 1, and not (−3) otherwise
///
/// `qualifying_stat_byte`(club, 0x12) = 1: −2, otherwise −3 (a dword in eax). Shared by four vtables (+0x70).
/// Original: `WcAfricanCup::get_qualification_status` (0x911b80, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_get_qualification_status(this: usize, club: usize) -> i32 {
    covered!("rx11_4 qualification status");
    if qualifying_stat_byte(this, club, 0x12) == 1 { -2 } else { -3 } // rx11_4: qualified at code 1
}

/// rule: in the African qualifying a nation's status changes down (−1) whenever its progress code (stat 0x12) is 1, up
/// (1) when it left 1 (stat 0x13, the previous code, was 1), otherwise 0
///
/// `qualifying_stat_byte` of 0x13 and 0x12: 0x12 at 1, −1 when 0x13 is not 1, else 0 (the original gave −1 whatever
/// 0x13 was; fixed to the Oceania rule); otherwise 1 when 0x13 was 1, else 0. The byte in al.
/// Original: `WcAfricanCup::get_qualification_status_change` (0x911ba0, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_get_qualification_status_change(this: usize, club: usize) -> i8 {
    covered!("rx11_4 african status change");
    let before = qualifying_stat_byte(this, club, 0x13);
    let now = qualifying_stat_byte(this, club, 0x12);
    // fix (DEFEITOS_DO_ORIGINAL 0x911bcb, approved): the original gave −1 whenever stat 0x12 (the predicted place) was
    // 1, before reading the final place (0x13): a favourite that qualified was judged a failure and its manager could be
    // sacked. Now the Oceania rule (0x920260): −1 only when the favourite did not finish first
    if now == 1 && before == 1 {
        fixed!("0x911bcb", "African favourite that qualified: verdict 0 (the original would give -1)");
    }
    if now == 1 {
        -((before != 1) as i8)
    } else {
        (before == 1) as i8 // rx11_4: left code 1
    }
}

pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_WC_AFRICAN_CUP_SET_CLUB_PROGRESS);
    compare_progress_codes("wc_african_cup_set_club_progress", this, club, stage, (current, best, worst), || o(this, club, stage, current, best, worst),
        || wc_african_cup_set_club_progress(this, club, stage, current, best, worst))
}

/// Comparers of the two status readers: they only read the statistics; side by side on the result.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_get_qualification_status(this: usize, club: usize) -> i32 {
    let a = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> i32>(IDX_WC_AFRICAN_CUP_GET_QUALIFICATION_STATUS)(this, club);
    let b = wc_african_cup_get_qualification_status(this, club);
    SCOREBOARD.record(a == b, || format!("wc_african_cup_get_qualification_status({:#x}, {:#x}) original={} rust={}", this, club, a, b));
    a
}

pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_get_qualification_status_change(this: usize, club: usize) -> i8 {
    let a = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> i8>(IDX_WC_AFRICAN_CUP_GET_QUALIFICATION_STATUS_CHANGE)(this, club);
    let b = wc_african_cup_get_qualification_status_change(this, club);
    SCOREBOARD.record(a == b, || format!("wc_african_cup_get_qualification_status_change({:#x}, {:#x}) original={} rust={}", this, club, a, b));
    a
}

/// Side-by-side comparer of a progress writer: the three codes of the nation's statistics entry (only the original when
/// there is no entry or no statistics).
pub(crate) unsafe fn compare_progress_codes(name: &str, this: usize, club: usize, stage: u32, codes: (u32, u32, u32), o: impl FnOnce(), c: impl FnOnce()) {
    let this = League(this);
    let stats = this.comp_stats();
    let e = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if e == 0 {
        return o();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e + comp_stats_club::CURRENT_POSITION, 3)], o, c);
    SCOREBOARD.record(same, || format!("{}({:#x}, {:#x}, stage {}, {:?}) original={:x?} rust={:x?}", name, this.addr(), club, stage as u8 as i8, codes, mo, mr));
}

/// A nation's competition stat `stat` in a qualifying section's statistics (Comp_Stats::get_club_stat
/// `exe::comp_stats_get_club_stat`(`league::COMP_STATS`, club, stat): push stat; push club; mov ecx -> thiscall, ret 8,
/// a float), truncated (`ftol`), its low byte signed.
pub(crate) unsafe fn qualifying_stat_byte(this: usize, club: usize, stat: u32) -> i8 {
    let this = League(this);
    ftol(exe::comp_stats_get_club_stat(this.comp_stats(), club, stat)) as u8 as i8
}

/// The club of a club index in [`G_CLUB_TABLE`] (`club::SIZE` bytes each).
pub(crate) unsafe fn club_of_index(index: u32) -> Club {
    Club(read_usize(G_CLUB_TABLE).wrapping_add((index as usize).wrapping_mul(club::SIZE)))
}

/// One line of a qualifying fate news: `template` (`FN_LANGLIB_SPRINTF`, cdecl, into `NEWS_TEXT_BUFFER`) with the
/// club's short gender twice and, with `other` (a gender byte's address and a name), that gender twice, then the club's
/// short name and the other name; set as the text (`exe::text_set_string`). The caller adds the links.
pub(crate) unsafe fn qualifying_fate_line(text: usize, template: usize, club: Club, other: Option<(usize, usize)>) {
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let g = club.short_gender_name() as i8 as i32;
    let name = club.addr() + club::SHORT_NAME;
    match other {
        Some((gender_at, other_name)) => {
            let og = read_u8(gender_at) as i8 as i32;
            sprintf(NEWS_TEXT_BUFFER, template, g, g, og, og, name, other_name);
        }
        None => {
            sprintf(NEWS_TEXT_BUFFER, template, g, g, name);
        }
    }
    exe::text_set_string(text, NEWS_TEXT_BUFFER as *const u8);
}

/// A competition record's link in a fate news (its short name, kind 0x7d0).
pub(crate) unsafe fn link_fate_competition(text: usize, record: usize) {
    exe::text_add_link(text, (record + competition::SHORT_NAME) as *const u8, 0x7d0, record);
}

/// The World Cup's records for a nation that qualifies: the qualification record (`european_cup_add_qualified_record`
/// with the World Cup record of [`KEY_CLUB_COMP_FIFA_WORLD_CUP`], stage 0, round 0 and `weight`), the place in the World
/// Cup (`exe::worldcup_add_qualified_team` on the World Cup object), `*out` = 4 and the national teams' list of
/// qualified nations (NationalTeams::add_qualified_nation(club, record) on [`G_NATIONAL_TEAMS`], thiscall, ret 8). The
/// African play-off writes `*out` after the list, the groups before it: the copy writes it first (nothing reads it in
/// between).
pub(crate) unsafe fn qualify_nation_for_world_cup(club: usize, out: usize, weight: u32) {
    let record = key_comp_record(KEY_CLUB_COMP_FIFA_WORLD_CUP);
    european_cup_add_qualified_record(club, record, 0, 0, weight);
    exe::worldcup_add_qualified_team(comp_object_of_key(KEY_CLUB_COMP_FIFA_WORLD_CUP), club);
    write_u8(out, 4);
    let add: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_NATIONALTEAMS_ADD_QUALIFIED_NATION); // NationalTeams::add_qualified_nation
    add(read_usize(G_NATIONAL_TEAMS), club, record);
}

/// A nation knocked out of a qualifying tie: the knocked-out record (`european_cup_add_knocked_out_record` with the
/// fixture's `round_prefix` and `round_name`, words, and `weight`) and the end of its campaign
/// (`clear_national_team_competition`).
pub(crate) unsafe fn knock_nation_out(club: usize, comp: usize, game: Fixture, weight: u32) {
    // simplification: the two words go in registers with garbage in the high 16 bits; 0x86c000 only uses the words
    european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
    clear_national_team_competition(Club(club));
}

/// The plan of a qualifying staff records writer (only the original runs: the records go to the managers' histories
/// and the World Cup place and the end of a campaign do not run twice): the return value and, for a nation that
/// qualifies for the World Cup, `*out` = 4 and the World Cup's entrant count one more when it had room.
pub(crate) unsafe fn compare_qualifying_staff_records(name: &str, club: usize, outcome: u32, stage: u32, out: usize, planned: (u32, bool), original: impl FnOnce() -> u32) -> u32 {
    let (ret, to_world_cup) = planned;
    let world_cup = League(comp_object_of_key(KEY_CLUB_COMP_FIFA_WORLD_CUP));
    let watch = to_world_cup && out != 0 && !world_cup.is_null();
    let n = if watch { world_cup.entrant_count() } else { 0 };
    let room = watch && n < world_cup.entrant_capacity();
    let r = original();
    let same = r == ret && (!watch || (read_u8(out) == 4 && world_cup.entrant_count() == if room { n + 1 } else { n }));
    SCOREBOARD.record(same, || format!("{}({:#x}, outcome {}, stage {}) returned {:#x} plan {:#x}, list {}", name, club, outcome as u8, stage as u8 as i8, r, ret, n));
    r
}

/// The stage where the African groups end by the format byte (`wc_cup_turnover_consts::AFRICAN_FORMAT`): 5 for format
/// 0, 4 for 1 and 3, 6 for 2; any other format has no group stage.
pub(crate) fn african_groups_end(format: u8) -> i8 {
    match format {
        0 => 5,
        1 | 3 => 4,
        2 => 6,
        _ => i8::MIN,
    }
}

/// The planned return of the African records (and whether the nation enters the World Cup).
pub(crate) fn african_staff_records_plan(format: u8, stage: i8, outcome: u8) -> (u32, bool) {
    let group = stage != -1 && stage < african_groups_end(format);
    let play_off = matches!((format, stage), (2, 6) | (3, 4));
    if (group && outcome == 7) || (play_off && outcome == 1) { (u32::MAX, true) } else { (0, false) }
}

/// The African groups by the format byte (`wc_cup_turnover_consts::AFRICAN_FORMAT`): (groups, nations per group) =
/// (5, 5) for format 0, (4, 6) for 1 and 3, (6, 4) for 2. Any other format leaves both counts uninitialised in the
/// original (stack leftovers; see DEFEITOS_DO_ORIGINAL): None.
pub(crate) fn african_group_layout(format: u8) -> Option<(usize, usize)> {
    match format {
        0 => Some((5, 5)),
        1 | 3 => Some((4, 6)), // rx11_3: four groups of six
        2 => Some((6, 4)),
        _ => None,
    }
}

/// The African play-off's size and stage index by the format byte: 6 for format 2, 4 otherwise.
pub(crate) fn african_playoff_size(format: u8) -> usize {
    if format == 2 { 6 } else { 4 }
}

/// The first round winners (the cup's team table rows with status 1, in order) placed in the empty slots of the entrant
/// list (`wc_cup_turnover_consts::CUP_ENTRANT_LIST`, +0xb6 slots), each in the first empty slot from the one after the
/// last placed; once the slots run out the rest are dropped.
pub(crate) unsafe fn place_first_round_winners(this: usize) {
    let cup = Cup(this);
    let list = read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    let places = read_i32(this + wc_cup_turnover_consts::AFRICAN_PLACES); // the entrant list's slot count
    let mut k = 0i32;
    for i in 0..cup.team_count().max(0) as usize {
        let row = cup.team_table() + i * 6;
        if read_u8(row + 5) != 1 || k >= places {
            continue;
        }
        while k < places && read_usize(list + k as usize * 4) != 0 {
            k += 1;
        }
        if k < places {
            write_usize(list + k as usize * 4, read_usize(row)); // rx11_3: a first round winner into the first free slot
            k += 1;
        }
    }
}

/// The African progress codes (current, best, worst) of a nation at `stage` (signed byte) by the format byte
/// (`wc_cup_turnover_consts::AFRICAN_FORMAT`). The first round (stage −1; with format 2 its own bands): winner 1 at
/// best, the rest 25; the current and worst 21 (19 with format 2) for 1 and 25 for 2. A group stage (below 5 with
/// format 0, below 4 with 1 or 3 and others, below 5 with 2): the band tables below by position. The play-off with
/// format 2 (stage 5 and on) and with the other formats at stage 4: 1 stays 1 and 2 becomes 4 (format 2) or 3. Any
/// other stage, as they came.
pub(crate) fn african_progress_codes(format: u8, stage: i8, current: u8, best: u8, worst: u8) -> (u8, u8, u8) {
    let first_round = |one: u8| -> (u8, u8, u8) {
        let two = |v: u8, a: u8| match v {
            1 => a,
            2 => 0x19,
            _ => v,
        };
        (two(current, one), two(best, 1), two(worst, one))
    };
    let all = |c: &[u8], b: &[u8], w: &[u8]| (african_band(current, c), african_band(best, b), african_band(worst, w));
    let pair = |two: u8| {
        let f = |v: u8| match v {
            1 => 1,
            2 => two,
            _ => v,
        };
        (f(current), f(best), f(worst))
    };
    match format {
        0 => match stage {
            -1 => first_round(0x15),
            s if s < 5 => {
                let b = [1, 6, 0xb, 0x10, 0x15];
                all(&b, &b, &b) // rx11_4: five groups of five
            }
            _ => (current, best, worst),
        },
        1 => match stage {
            -1 => first_round(0x15),
            s if s < 4 => {
                let b = [1, 5, 9, 0xd, 0x11, 0x15];
                all(&b, &b, &b)
            }
            _ => (current, best, worst),
        },
        2 => match stage {
            -1 => first_round(0x13),
            s if s < 5 => all(&[1, 7, 0xd, 0x13], &[1, 7, 0xd, 0x13], &[4, 7, 0xd, 0x13]),
            _ => pair(4),
        },
        _ => match stage {
            -1 => first_round(0x15),
            s if s < 4 => {
                let others = [3, 5, 9, 0xd, 0x11, 0x15];
                all(&others, &[1, 5, 9, 0xd, 0x11, 0x15], &others)
            }
            4 => pair(3),
            _ => (current, best, worst),
        },
    }
}

/// A progress code through a band table: code k (1-based) becomes `bands[k − 1]`; a code outside the table stays.
pub(crate) fn african_band(code: u8, bands: &[u8]) -> u8 {
    match code {
        1..=6 if (code as usize) <= bands.len() => bands[code as usize - 1],
        _ => code,
    }
}

/// WcAfricanCup routines that build stages (thiscall, ret 0), called directly by advance_stage.
pub(crate) const FN_WC_AFRICAN_CUP_CREATE_GROUP_STAGES: usize = 0x9109e0;

pub(crate) const FN_WC_AFRICAN_CUP_CREATE_PLAYOFF_STAGE: usize = 0x910d20;

/// Reads the African section's own data from the saved game stream `file` (`exe::crt_fread`, cdecl): the exempt count
/// (1 byte; short: the error box of line 0x4e3 and 0), the places (4 bytes; the box of line 0x4eb), a new 52-entry list
/// (`exe::crt_malloc(0xd0)`, the old one not freed; out of memory, the box of line 0x4f3), the places' worth of ids
/// (short: the box of line 0x4fb) turned into club records (`qualifier_list_from_ids`). Returns 1.
/// Original: `WcAfricanCup::load_extra_data` (0x910f00, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let q = &AFRICAN_QUALIFIER_LIST;
    if exe::crt_fread(this + q.exempt, 1, 1, file) != 1 {
        show_error_at(q.file, 0x4e3);
        return 0;
    }
    if exe::crt_fread(this + q.count, 4, 1, file) != 1 {
        show_error_at(q.file, 0x4eb);
        return 0;
    }
    let list = exe::crt_malloc(0xd0);
    write_usize(this + q.list, list);
    if list == 0 {
        show_error_at(q.file, 0x4f3);
        return 0;
    }
    if exe::crt_fread(list, 4, read_u32(this + q.count), file) != read_u32(this + q.count) {
        show_error_at(q.file, 0x4fb);
        return 0;
    }
    covered!("cx15_12 african qualifiers loaded");
    qualifier_list_from_ids(this, q);
    1
}

/// Writes the African section's own data (`save_qualifier_list` with `AFRICAN_QUALIFIER_LIST`).
/// Original: `WcAfricanCup::save_extra_data` (0x911110, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx15_12 african qualifiers saved");
    save_qualifier_list(this, &AFRICAN_QUALIFIER_LIST, file)
}

/// Comparer for `wc_african_cup_load_extra_data`: it reads the saved game (it cannot run twice), so only the original
/// runs; then the plan: 1 and a list of club records.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_AFRICAN_CUP_LOAD_EXTRA_DATA)(this, file);
    let ok = r == 1 && qualifier_list_is_clubs(this, &AFRICAN_QUALIFIER_LIST);
    SCOREBOARD.record(ok, || format!("wc_african_cup_load_extra_data({:#x}) returned {} with {} entries", this, r, read_i32(this + AFRICAN_QUALIFIER_LIST.count)));
    r
}

/// Comparer for `wc_african_cup_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; then the plan: the list is back as it was (the ids turned into records again).
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_save_extra_data(this: usize, file: usize) -> u32 {
    let q = &AFRICAN_QUALIFIER_LIST;
    let list = read_usize(this + q.list);
    let n = read_i32(this + q.count).clamp(0, 0x34) as usize;
    let before: Vec<usize> = (0..if list == 0 { 0 } else { n }).map(|k| read_usize(list + 4 * k)).collect();
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_AFRICAN_CUP_SAVE_EXTRA_DATA)(this, file);
    let after: Vec<usize> = (0..before.len()).map(|k| read_usize(list + 4 * k)).collect();
    SCOREBOARD.record(before == after, || format!("wc_african_cup_save_extra_data({:#x}): the list changed", this));
    r
}

/// The national team list read from the file turned back into club records: an id other than −1 is the club of that
/// index in the club table (`club_at`), −1 gives null; `count` entries (re-read on each pass, signed).
pub(crate) unsafe fn qualifier_list_from_ids(this: usize, q: &QualifierList) {
    let mut k = 0i32;
    while k < read_i32(this + q.count) {
        let at = read_usize(this + q.list) + 4 * k as usize;
        let id = read_i32(at);
        write_usize(at, if id != -1 { club_at(id as isize).addr() } else { 0 });
        k += 1;
    }
}

/// Writes a qualifying section's own data to the saved game stream `file` (`exe::crt_fwrite`, cdecl, results not
/// checked): the exempt count (1 byte), the entry count (4 bytes) and the list as club ids (each record's id, −1 for
/// none, written in place over the pointers and turned back with `qualifier_list_from_ids` afterwards). Returns the
/// entry count, as the original's eax.
pub(crate) unsafe fn save_qualifier_list(this: usize, q: &QualifierList, file: usize) -> u32 {
    exe::crt_fwrite(this + q.exempt, 1, 1, file);
    exe::crt_fwrite(this + q.count, 4, 1, file);
    let mut k = 0i32;
    while k < read_i32(this + q.count) {
        let at = read_usize(this + q.list) + 4 * k as usize;
        let team = read_usize(at);
        write_u32(at, if team != 0 { read_u32(team) } else { u32::MAX });
        k += 1;
    }
    exe::crt_fwrite(read_usize(this + q.list), 4, read_u32(this + q.count), file);
    qualifier_list_from_ids(this, q);
    read_u32(this + q.count)
}

/// The plan of a loaded qualifier list: every entry null or a club record of the club table.
pub(crate) unsafe fn qualifier_list_is_clubs(this: usize, q: &QualifierList) -> bool {
    let (table, n) = (read_usize(G_CLUB_TABLE), read_i32(G_CLUB_COUNT).max(0) as usize);
    let list = read_usize(this + q.list);
    (0..read_i32(this + q.count).max(0) as usize).all(|k| {
        let c = read_usize(list + 4 * k);
        c == 0 || (c >= table && c < table + n * club::SIZE && (c - table) % club::SIZE == 0)
    })
}

/// Destroys the African World Cup qualifiers: the vtable 0x970ad0 back, the team table and the round table freed, each
/// round's tie array (`cup::TIE_TABLES`, `cup::ROUND_COUNT` of them) and the array freed (all left as they are); every
/// stage up to the current one destroyed (virtual slot 0 with 1) and the stage vector freed and cleared; the statistics
/// destroyed; the entrant list (`wc_cup_turnover_consts::CUP_ENTRANT_LIST`) freed without a test; then the Cup base
/// (`exe::drop_cup`). The same body as `drop_european_cup` up to the statistics.
/// Original: `WcAfricanCup::~WcAfricanCup` (0x90f4f0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_wc_african_cup(this: usize) {
    let cup = Cup(this);
    write_usize(this, 0x970ad0); // the African qualifiers vtable
    for table in [cup.team_table(), cup.round_table()] {
        if table != 0 {
            exe::crt_free(table);
        }
    }
    let ties = cup.tie_tables();
    if ties != 0 {
        let mut r = 0i32;
        while r < cup.round_count() as i32 {
            let round = read_usize(ties + 4 * r as usize);
            if round != 0 {
                exe::crt_free(round);
            }
            r += 1;
        }
        exe::crt_free(cup.tie_tables());
    }
    destroy_owned_stages(League(this));
    delete_comp_stats(League(this).comp_stats());
    exe::crt_free(read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST));
    exe::drop_cup(this);
}

/// The scalar deleting destructor of the African World Cup qualifiers (`delete_through`).
/// Original: `WcAfricanCup::scalar_deleting_destructor` (0x90f4d0, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_wc_african_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x90f4f0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_wc_african_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_WC_AFRICAN_CUP)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_wc_african_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_WC_AFRICAN_CUP)(this, flags)
}

/// rule: a nation's African qualifying progress reads "Qualified For World Cup" or "Final" in the final group,
/// "Qualified For World Cup", "Qualified For Final" or "Second Round" in the groups, and "First Round" in the first
/// round
///
/// Into `buf` (`qualifying_progress_sprintf`): a buffer under 30 bytes shows the wc_african_cup.cpp box (line 0x307) and
/// writes nothing. By the stage label `stage` (a signed word): 0x96 (the final group) "Qualified For World Cup" (with
/// the competition's gender byte) with status 1, else "Final"; 0x407 to 0x40b and 0x472 (the groups) "Qualified For
/// World Cup" with status 7, "Qualified For Final" with 6, else "Second Round"; otherwise, with the round code `round`
/// 10, "First Round", else nothing. Returns the writer's result (0 when nothing is written; the original leaves garbage
/// in eax). `this` is not read.
/// Original: `WcAfricanCup::write_progress_text` (0x910260, wc_african_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_write_progress_text(_this: usize, buf: usize, size: i32, stage: u32, round: u32, status: u32, comp: usize) -> i32 {
    if size < 0x1e {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x307);
        return 0;
    }
    covered!("rx11_11 african progress text");
    let (stage, status) = (stage as u16 as i16, status as u8);
    if stage == 0x96 {
        // "Qualified For World Cup" / "Final"
        return if status == 1 { qualifying_progress_sprintf(buf, 0xad4658, Some(comp)) } else { qualifying_progress_sprintf(buf, 0x9a757c, None) };
    }
    if (0x407..=0x40b).contains(&stage) || stage == 0x472 {
        return match status {
            7 => qualifying_progress_sprintf(buf, 0xad4658, Some(comp)), // "Qualified For World Cup"
            6 => qualifying_progress_sprintf(buf, 0xad4634, Some(comp)), // rx11_11: "Qualified For Final"
            _ => qualifying_progress_sprintf(buf, 0x9a7b94, None),       // "Second Round"
        };
    }
    if round as u16 == 0xa {
        return qualifying_progress_sprintf(buf, 0x9a7c04, None); // "First Round"
    }
    0
}

pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_write_progress_text(this: usize, buf: usize, size: i32, stage: u32, round: u32, status: u32, comp: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32, u32, u32, usize) -> i32>(IDX_WC_AFRICAN_CUP_WRITE_PROGRESS_TEXT);
    compare_qualifying_progress_text("wc_african_cup_write_progress_text", buf, size, stage, round, status, || o(this, buf, size, stage, round, status, comp),
        |b, n| wc_african_cup_write_progress_text(this, b, n, stage, round, status, comp))
}

/// Every stage up to the current one destroyed (`destroy_comp_stages`), then the stage vector freed and cleared when
/// there is one: the stage part of `drop_stats_league`.
pub(crate) unsafe fn destroy_owned_stages(l: League) {
    destroy_comp_stages(l);
    if l.stages() != 0 {
        exe::crt_free(l.stages());
        l.set_stages(0);
    }
}

/// A World Cup qualifying progress text into `buf` (`FN_LANGLIB_SPRINTF`, cdecl, translated): the format alone or, for
/// a "Qualified ..." one (`comp` given), with the competition's gender byte (`competition::GENDER_NAME`, signed) and the
/// empty string 0xad9c64. Returns what the writer returned.
pub(crate) unsafe fn qualifying_progress_sprintf(buf: usize, format: usize, comp: Option<usize>) -> i32 {
    let f: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    match comp {
        Some(c) => f(buf, format, read_u8(c + competition::GENDER_NAME) as i8 as i32, 0xad9c64usize),
        None => f(buf, format),
    }
}

/// Side-by-side comparer of a progress text writer: the original into the caller's buffer, the copy into a local one
/// of the same size (up to 4 KB) that starts as the caller's did; the texts must match. Below 30 bytes (the box) only
/// the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_qualifying_progress_text(name: &str, buf: usize, size: i32, stage: u32, round: u32, status: u32, o: impl FnOnce() -> i32, c: impl FnOnce(usize, i32) -> i32) -> i32 {
    if size < 0x1e || buf == 0 {
        return o();
    }
    let n = (size as usize).min(0x1000);
    let mut local = core::slice::from_raw_parts(buf as *const u8, n).to_vec(); // the paths that write nothing leave it as it was
    let r = o();
    c(local.as_mut_ptr() as usize, n as i32);
    let text = |p: *const u8| core::ffi::CStr::from_ptr(p as *const core::ffi::c_char).to_bytes().to_vec();
    let (mo, mr) = (text(buf as *const u8), if local.contains(&0) { text(local.as_ptr()) } else { local.clone() });
    SCOREBOARD.record(mo == mr, || format!("{}(stage {:#x}, round {:#x}, status {}): original {:?} rust {:?}", name, stage as u16, round as u16, status as u8, String::from_utf8_lossy(&mo), String::from_utf8_lossy(&mr)));
    r
}

/// The African World Cup qualifying entrants: 50 places minus the African nations exempt (the hosts of the next World
/// Cup and the last winner when African), filled with the other African national teams in database order and sorted by
/// strength.
///
/// The exempt count (`wc_cup_turnover_consts::AFRICAN_FORMAT`, a byte) = 0. Without [`G_HOST_COUNTRY`]: the error box of
/// line 0x3b7 and no hosts; otherwise the hosts of the World Cup two years later (`exe::hostcountry_find_hosts`: 5
/// pushes; mov ecx -> thiscall, ret 0x14; the year with garbage in the high 16 bits, read as a word); for each (k signed
/// byte below the count) up to the first −1, an African one adds one. The last World Cup winner
/// (`exe::comp_util_get_latest_placed_club`(World Cup record, 0)): its nation, with a continent, African and neither
/// host, adds one. `AFRICAN_PLACES` = 50 − exempt (signed byte) and the list (`exe::crt_malloc(0xd0)`, 52 entries
/// whatever the places; out of memory, the box of line 0x3e6 and 0). Over the nations (i word signed), each African one
/// while the list holds fewer than 52: its national team (`exe::database_get_national_team`), when the nation is neither
/// host and the team is not the winner, goes into the list. Short of the places it returns 0 (unsorted); otherwise the
/// list sorted by strength (`exe::crt_qsort`(list, n, 4, 0x4b07d0)) and 1. The same body as the Asian
/// `wc_asia_league_build_entrant_list`, with a fixed list and no cap.
/// Original: `WcAfricanCup::collect_entrants` (0x9106a0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_collect_entrants(this: usize) -> u32 {
    let cup = Cup(this);
    let exempt = this + wc_cup_turnover_consts::AFRICAN_FORMAT;
    write_u8(exempt, 0);
    let mut hosts = [-1i32; 2];
    if read_usize(G_HOST_COUNTRY) == 0 {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x3b7);
    } else {
        let (a, b) = hosts.split_at_mut(1);
        let n = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(KEY_CLUB_COMP_FIFA_WORLD_CUP), (cup.year() as u16).wrapping_add(2) as u32, &mut a[0], &mut b[0], 1) as i8;
        let mut k = 0i8;
        // simplification: the original reads the host slot k of its two locals for any k below the count; find_hosts gives at most two
        while k < n && (k as usize) < hosts.len() {
            let id = hosts[k as usize];
            if id == -1 {
                break;
            }
            if is_african(Nation(read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE)))) {
                covered!("cx15_10 african host exempt");
                write_u8(exempt, read_u8(exempt).wrapping_add(1));
            }
            k += 1;
        }
    }
    let world_cup = read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(KEY_CLUB_COMP_FIFA_WORLD_CUP).wrapping_mul(0x6b));
    let winner = exe::comp_util_get_latest_placed_club(world_cup, 0);
    if winner != 0 {
        let nation = Club(winner).nation();
        if !nation.is_null() && is_african(nation) {
            let id = read_usize(nation.addr()) as i32;
            if id != hosts[0] && id != hosts[1] {
                write_u8(exempt, read_u8(exempt).wrapping_add(1));
            }
        }
    }
    let places = 0x32 - read_u8(exempt) as i8 as i32;
    write_u32(this + AFRICAN_PLACES, places as u32);
    let list = exe::crt_malloc(0xd0);
    write_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST, list);
    if list == 0 {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x3e6);
        return 0;
    }
    let mut count = 0i32;
    let mut i = 0i16;
    while (i as i32) < read_i32(G_NATION_COUNT) {
        let nation = Nation(read_usize(G_NATION_TABLE).wrapping_add((i as isize as usize).wrapping_mul(nation::SIZE)));
        if is_african(nation) && count < 0x34 {
            let team = exe::database_get_national_team(nation);
            let id = read_usize(nation.addr()) as i32;
            if id != hosts[0] && id != hosts[1] && team != winner {
                write_usize(list + count as usize * 4, team);
                count += 1;
            }
        }
        i = i.wrapping_add(1);
    }
    if count < read_i32(this + AFRICAN_PLACES) {
        return 0;
    }
    covered!("cx15_10 african entrants sorted");
    exe::crt_qsort(list, count as u32, 4, 0x4b07d0);
    1
}

/// The African first round entries: the entry count (`cup::TEAM_COUNT`) by the exempt count
/// (`wc_cup_turnover_consts::AFRICAN_FORMAT`, signed byte): 0 gives 50, below 3 gives 48, otherwise 46. The team table
/// (`cup.team_table()`, 6-byte entries) is allocated for them (`exe::crt_malloc`; out of memory, the error box of line
/// 0x2c5 and −1). Entry k takes the entrant from the end of the sorted list (index `AFRICAN_PLACES` − 1 − k, the
/// weakest first), which is cleared in the list; its +4 byte is 1 for the first half (k below the count / 2, truncated)
/// and 2 for the rest, its +5 byte 0. Returns 1.
/// Original: `WcAfricanCup::build_first_round_entries` (0x910120, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_build_first_round_entries(this: usize) -> i32 {
    let cup = Cup(this);
    let exempt = read_i8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let entries: i16 = if exempt == 0 { 0x32 } else if exempt < 3 { 0x30 } else { 0x2e };
    cup.set_team_count(entries);
    let table = exe::crt_malloc((entries as i32 * 6) as u32);
    cup.set_team_table(table);
    if table == 0 {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x2c5);
        return -1;
    }
    covered!("cx15_10 african first round entries");
    let list = this + wc_cup_turnover_consts::CUP_ENTRANT_LIST;
    let mut from = read_i32(this + AFRICAN_PLACES) - 1;
    let mut k = 0i32;
    while k < cup.team_count() as i32 {
        let e = cup.team_table() + 6 * k as usize;
        write_u8(e + 4, if k < cup.team_count() as i32 / 2 { 1 } else { 2 }); // the round the entrant starts in
        let slot = read_usize(list) + 4 * from as usize;
        write_usize(e, read_usize(slot));
        write_u8(e + 5, 0);
        write_usize(slot, 0);
        from -= 1;
        k += 1;
    }
    1
}

/// Comparer for `wc_african_cup_collect_entrants`, side by side by hand: the original first (its list stays), then,
/// with a host object (without one the copy would show the box again), the copy with the same fields, which allocates
/// its own list; the result, the exempt count, the places and the filled part of the lists must be equal; the copy's
/// list is freed and the original's put back.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_collect_entrants(this: usize) -> u32 {
    // 0x4afd80 re-sorts the competition history (unstable qsort): the copy starts from the original's input
    let history = crate::comparison::MemorySnapshot::read(&[comp_history_region()]);
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WC_AFRICAN_CUP_COLLECT_ENTRANTS)(this);
    let list_at = this + wc_cup_turnover_consts::CUP_ENTRANT_LIST;
    let original = (read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), read_u32(this + AFRICAN_PLACES), read_usize(list_at));
    if read_usize(G_HOST_COUNTRY) == 0 || original.2 == 0 {
        return r;
    }
    let history_after = crate::comparison::MemorySnapshot::read(&[comp_history_region()]);
    history.write_back();
    let c = wc_african_cup_collect_entrants(this);
    history_after.write_back();
    let copy = (read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), read_u32(this + AFRICAN_PLACES), read_usize(list_at));
    let n = if r == 1 { original.1 as usize } else { 0 };
    let same_list = copy.2 != 0 && (0..n.min(0x34)).all(|k| read_usize(original.2 + 4 * k) == read_usize(copy.2 + 4 * k));
    if copy.2 != 0 {
        exe::crt_free(copy.2);
    }
    write_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT, original.0);
    write_u32(this + AFRICAN_PLACES, original.1);
    write_usize(list_at, original.2);
    SCOREBOARD.record(r == c && original.0 == copy.0 && original.1 == copy.1 && same_list, || format!("wc_african_cup_collect_entrants({:#x}): original {} exempt {} places {}, rust {} exempt {} places {}, list {}",
        this, r, original.0, original.1, c, copy.0, copy.1, same_list));
    r
}

/// Comparer for `wc_african_cup_build_first_round_entries`, side by side by hand: the entrant list (which the routine
/// clears) and the entry count saved; the original first (its table stays); the list and the count put back; the copy,
/// which allocates its own table; the result, the count, the tables and the lists after must be equal; the copy's table
/// is freed and the original's state put back.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_build_first_round_entries(this: usize) -> i32 {
    let cup = Cup(this);
    let list = read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    let places = read_i32(this + AFRICAN_PLACES).clamp(0, 0x34) as usize;
    let snapshot = |p: usize, n: usize| -> Vec<u8> { if p == 0 { Vec::new() } else { core::slice::from_raw_parts(p as *const u8, n).to_vec() } };
    let list_before = snapshot(list, 4 * places);
    let count_before = cup.team_count();
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_WC_AFRICAN_CUP_BUILD_FIRST_ROUND_ENTRIES)(this);
    let (table_o, count_o) = (cup.team_table(), cup.team_count());
    if r != 1 || list == 0 || table_o == 0 {
        return r;
    }
    let (rows_o, list_o) = (snapshot(table_o, 6 * count_o.max(0) as usize), snapshot(list, 4 * places));
    core::ptr::copy_nonoverlapping(list_before.as_ptr(), list as *mut u8, list_before.len());
    cup.set_team_count(count_before);
    let c = wc_african_cup_build_first_round_entries(this);
    let (table_c, count_c) = (cup.team_table(), cup.team_count());
    let same = c == r && count_c == count_o && table_c != 0 && snapshot(table_c, 6 * count_c.max(0) as usize) == rows_o && snapshot(list, 4 * places) == list_o;
    if table_c != 0 {
        exe::crt_free(table_c);
    }
    core::ptr::copy_nonoverlapping(list_o.as_ptr(), list as *mut u8, list_o.len());
    cup.set_team_table(table_o);
    cup.set_team_count(count_o);
    SCOREBOARD.record(same, || format!("wc_african_cup_build_first_round_entries({:#x}): original {} with {} entries, rust {} with {}", this, r, count_o, c, count_c));
    r
}

/// Whether a nation record is in Africa (`continent()` with the id of `KEY_CONTINENT_AFRICA`).
pub(crate) unsafe fn is_african(nation: Nation) -> bool {
    let c = nation.continent();
    c != 0 && read_usize(c) == read_usize(KEY_CONTINENT_AFRICA)
}

/// The African qualifiers' fields beyond the Cup body: the exempt count (`wc_cup_turnover_consts::AFRICAN_FORMAT`, the
/// hosts and the holder that are African), the entrant list (`wc_cup_turnover_consts::CUP_ENTRANT_LIST`, 52 national
/// team pointers) and the number of places in it (+0xb6, a dword).
pub(crate) const AFRICAN_PLACES: usize = 0xb6;

/// The African World Cup qualifying at career creation.
///
/// Cup::Cup (`exe::new_cup`), the record (`league::COMPETITION`), the vtable, the year `year` (word), `cup::CURRENT_ROUND`
/// 0, the main stage, no current stage (−1), `cup::CLUB_SIDES` 4, the South American section above and the European one
/// below (the competition ids of [`KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT`] and
/// [`KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION`]), 7 substitutes named and 3 allowed, discipline 0 and importance
/// bias 0xa; the campaign year (`qualifying_campaign_year`). If the saved state loads (Cup::load_from_disk
/// `exe::cup_load_from_disk`(this, 1)), returns this.
///
/// Otherwise the entrants (WcAfricanCup::collect_entrants 0x9106a0; 0: the error box of line 0x55 and this); the stage
/// count by the format byte (`african_stage_count`); the statistics (operator new of 0x5ce and Comp_Stats::Comp_Stats into
/// `league::COMP_STATS`; null: the box of line 0x65 and this); the stage vector (`exe::crt_malloc` of 4 × count, or none);
/// `cup::RUN_BY_STAGES` 0 and `cup::STAGE_LABEL` 0; the predicted positions (WcAfricanCup::rank_teams 0x9111d0) and the
/// first round entries (WcAfricanCup::build_first_round_entries 0x910120; only 0 is an error: the box of line 0x7b and
/// this; its own −1 out of memory goes on), all thiscall, ret 0, called directly; the round table of stage −1 (virtual
/// `comp_vtable::CREATE_SCHEDULE`(−1, &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, 0)) into `cup::ROUND_TABLE`. A campaign
/// that started before the game's year (`cup::YEAR` below `year`, signed words) stays dormant (`cup::SEASON_SET_UP` 0, a
/// dword). Last the tie tree (Cup::map_fixture_tree `exe::cup_map_fixture_tree`; 0: the box of line 0x90). Returns this.
/// The SEH frame covers only the statistics' new.
/// Original: `WcAfricanCup::WcAfricanCup` (0x90f210, wc_african_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_wc_african_cup(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    use wc_cup_turnover_consts as wt;
    let cup = Cup(this.addr());
    exe::new_cup(cup);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), WC_AFRICAN_CUP_VTABLE);
    cup.set_year(year as i16);
    cup.set_current_round(0);
    cup.set_stage_index(stage_index::MAIN);
    cup.set_current_stage(usize::MAX);
    cup.set_club_sides(4);
    this.set_upper_division_id((read_u32(KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT)) as i32);
    this.set_lower_division_id((read_u32(KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION)) as usize);
    cup.set_substitutes_named(7);
    cup.set_substitutions_allowed(3);
    cup.set_discipline_index(0);
    cup.set_importance_bias(0xa);
    cup.set_year(qualifying_campaign_year(cup.year())); // sbG_2: the campaign of the four-year cycle
    if exe::cup_load_from_disk(cup, 1) != 0 {
        return this.addr();
    }
    covered!("sbG_2 african qualifying");
    if call_section_routine(wt::FN_WC_AFRICAN_CUP_COLLECT_ENTRANTS, this.addr()) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x55);
        return this.addr();
    }
    cup.set_stage_count(african_stage_count(read_u8(this.addr() + wt::AFRICAN_FORMAT)));
    let p = exe::crt_operator_new(0x5ce);
    let stats = if p != 0 { exe::new_comp_stats(p, cup) } else { 0 };
    this.set_comp_stats(stats);
    if stats == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x65);
        return this.addr();
    }
    let n = cup.stage_count() as i32;
    cup.set_stages(if n > 0 { exe::crt_malloc((n as u32) << 2) } else { 0 });
    cup.set_run_by_stages(0);
    write_u16(this.addr() + cup::STAGE_LABEL, 0);
    call_section_routine(FN_WC_AFRICAN_CUP_RANK_TEAMS, this.addr());
    if call_section_routine(wt::FN_WC_AFRICAN_CUP_SET_UP_FIRST_ROUND, this.addr()) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x7b);
        return this.addr();
    }
    let create_schedule: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    cup.set_round_table(create_schedule(this.addr(), u32::MAX, this.addr() + cup::ROUND_COUNT, this.addr() + cup::STAGE_LABEL, 0));
    if cup.year() < year as i16 {
        cup.set_season_set_up(0); // sbG_2: a campaign begun before the game stays dormant
    }
    if exe::cup_map_fixture_tree(cup) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x90);
    }
    this.addr()
}

/// Comparer for `construct_wc_african_cup`: it allocates, reads the save and builds the stages, so only the original
/// runs; then the plan: this returned, the vtable, the record, the campaign year, the sections above and below, the stage
/// count of the format and, for a new campaign begun before the game's year, a dormant cup (`cup::SEASON_SET_UP` 0).
pub(crate) unsafe extern "thiscall" fn compare_construct_wc_african_cup(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_WC_AFRICAN_CUP);
    let loaded = league_will_load_saved_state(record);
    let r = o(this.addr(), year, record);
    let cup = Cup(this.addr());
    let expected = qualifying_campaign_year(year as i16);
    let dormant = loaded || expected >= year as i16 || cup.season_set_up() == 0;
    let stages = loaded || cup.stage_count() == african_stage_count(read_u8(this.addr() + wc_cup_turnover_consts::AFRICAN_FORMAT));
    let ok = r == this.addr() && read_usize(this.addr()) == WC_AFRICAN_CUP_VTABLE && this.competition().addr() == record
        && built_year_ok(cup.year() as u16, expected as u16) && (this.upper_division_id() as u32) == read_u32(KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT)
        && (this.lower_division_id() as u32) == read_u32(KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION) && stages && dormant;
    SCOREBOARD.record(ok, || format!("construct_wc_african_cup({:#x}, {}, {:#x}): returned {:#x}, year {} expected {}, vtable {:#x}, stages {}, +0x45 {}", this.addr(), year as i16, record, r,
        cup.year(), expected, read_usize(this.addr()), cup.stage_count(), cup.season_set_up()));
    r
}

/// rule: the African World Cup qualifying opens with a two-legged first round (drawn 18 January, played from 8 April;
/// 50, 48 or 46 teams by the exempt nations), then group stages of ten rounds (June to July of the next year) or six
/// with format 2, and with formats 2 and 3 a final two-legged play-off (drawn 29 September, played 20 October of the next
/// year)
///
/// The stage plan of `wc_african_cup_stage_plan` with the fields of `wc_african_cup_stage_fields`
/// (`build_phase_table_with_fields`): each date is a call of the original (league_round_set_date 0x68a160,
/// league_round_set_match_slot 0x68a1c0, cup_set_round_draw_date 0x521e60, cup_set_round_match_date 0x521eb0: pushes;
/// add esp -> cdecl) in the original's order (months from 0 = January); the outputs (`rounds` and `extra` always written,
/// `league` only when not null), the table size and the error-box line when out of memory per stage. The original pushes
/// the year as a word with garbage in the high bytes to 0x68a160, and the last group round's index with the caller's ebx
/// in the high bytes; 0x68a160 reads both words.
/// Original: `WcAfricanCup::create_round_table` (0x90f600, wc_african_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let plan = wc_african_cup_stage_plan(stage, format);
    build_phase_table_with_fields(League(this), plan, &wc_african_cup_stage_fields(stage, format), rounds, extra, league, wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP)
}

/// Comparer for `wc_african_cup_create_round_table`: side by side (`compare_phase_table_with_fields`).
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_WC_AFRICAN_CUP_CREATE_ROUND_TABLE);
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let plan = wc_african_cup_stage_plan(stage, format);
    let fields = wc_african_cup_stage_fields(stage, format);
    compare_phase_table_with_fields("wc_african_cup_create_round_table", stage, plan, &fields, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| wc_african_cup_create_round_table(this, stage, r, e, l))
}

/// rule: the African qualifying predicts the places by reputation in bands that depend on how many nations are exempt;
/// every entrant's national team becomes busy with this competition
///
/// Without statistics (`league::COMP_STATS`), the error box of line 0x556; a copy of the entrant list
/// (`wc_cup_turnover_consts::CUP_ENTRANT_LIST`, the count +0xb6 dword; `exe::crt_malloc` of 4 × count, cdecl; out of
/// memory, the box of line 0x55e) sorted by reputation (`predicted_by_reputation_sort`: qsort with 0x4b07d0). The African
/// national teams are released (`exe::nationalteams_release_competitions_of_continent`([`G_NATIONAL_TEAMS`], the continent
/// of [`KEY_CONTINENT_AFRICA`] in [`G_CONTINENT_TABLE`], 0xc6 bytes each, 0)); then, for each k (a signed word) below the
/// count, the places of `african_predicted_places`(k, the format byte read again each time) go to entrant k
/// (`exe::comp_stats_set_club_final_position`) and its national team becomes busy with the record
/// (`exe::nationalteams_set_current_competition`, the nation `club::NATION` of the entrant, neither checked). The copy is
/// freed (`exe::crt_free`).
/// Original: `WcAfricanCup::rank_teams` (0x9111d0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_rank_teams(this: usize) {
    let this = League(this);
    use wc_cup_turnover_consts as wt;
    let stats = this.comp_stats();
    if stats == 0 {
        return show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x556);
    }
    let n = read_u32(this.addr() + league::NEXT_DRAW_DAY); // the entrant count
    let v = exe::crt_malloc(n << 2);
    if v == 0 {
        return show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x55e);
    }
    core::ptr::copy_nonoverlapping(read_usize(this.addr() + wt::CUP_ENTRANT_LIST) as *const u8, v as *mut u8, (n << 2) as usize);
    predicted_by_reputation_sort(v, n);
    let national_teams = read_usize(G_NATIONAL_TEAMS);
    exe::nationalteams_release_competitions_of_continent(national_teams, read_usize(G_CONTINENT_TABLE).wrapping_add(read_usize(KEY_CONTINENT_AFRICA).wrapping_mul(0xc6)), 0);
    covered!("sbG_2 african predicted positions");
    let mut k = 0i16;
    while (k as i32) < read_i32(this.addr() + league::NEXT_DRAW_DAY) {
        let team = Club(read_usize(v + k as usize * 4));
        for &place in african_predicted_places(k, read_u8(this.addr() + wt::AFRICAN_FORMAT)) {
            exe::comp_stats_set_club_final_position(stats, team, place);
        }
        exe::nationalteams_set_current_competition(national_teams, team.nation().addr(), this.competition().addr());
        k = k.wrapping_add(1);
    }
    exe::crt_free(v);
}

/// Comparer for `wc_african_cup_rank_teams`: the original runs, then the copy again on the state it left (the places
/// and the busy marks are written again the same way); each entrant's place and its national team's competition
/// (`concacaf_entrant_marks`, the same fields) must not change.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_rank_teams(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_AFRICAN_CUP_RANK_TEAMS)(this);
    let a = concacaf_entrant_marks(this);
    if a.is_empty() {
        return;
    }
    wc_african_cup_rank_teams(this);
    let b = concacaf_entrant_marks(this);
    SCOREBOARD.record(a == b, || format!("wc_african_cup_rank_teams({:#x}, format {}): original {:x?} rust {:x?}", this, read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), a, b));
}

/// Builds a qualifying round table whose plan has fields that depend on the competition: the stage plan by
/// `build_phase_table` (outputs, table, the dates in order), then `fields` (only `Cqp12B`/`Cqp12W`/`Cqp12X`) written
/// into the table. The calls of each round touch only that round's bytes and the original writes every field after
/// the calls of its round, so the bytes end the same.
pub(crate) unsafe fn build_phase_table_with_fields(this: League, plan: Option<GoldcupStagePlan>, fields: &[GoldcupScheduleOp], rounds: *mut i16, extra: *mut i16, league: *mut i32, file: usize) -> usize {
    let t = build_phase_table(this, plan, rounds, extra, league, file);
    if t != 0 {
        for op in fields {
            match *op {
                Cqp12B(o, v) => write_u8(t + o, v),
                Cqp12W(o, v) => write_u16(t + o, v),
                Cqp12X(o, v) => write_u32(t + o, v),
                _ => {}
            }
        }
    }
    t
}

/// Side-by-side comparer of `build_phase_table_with_fields`: as `compare_phase_table`, with the bytes of the plan's
/// operations and of `fields` in both tables.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_phase_table_with_fields(name: &str, stage: u32, plan: Option<GoldcupStagePlan>, fields: &[GoldcupScheduleOp], rounds: *mut i16, extra: *mut i16, league: *mut i32,
    o: impl FnOnce() -> usize, c: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let Some(p) = plan else {
        let a = o();
        SCOREBOARD.record(a == 0, || format!("{}(stage {}) returned {:#x}", name, stage as u8 as i8, a));
        return a;
    };
    let (mut r2, mut e2, mut l2) = (*rounds, *extra, if league.is_null() { 0 } else { *league });
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], o, || c(&mut r2, &mut e2, if league.is_null() { core::ptr::null_mut() } else { &mut l2 }));
    let outs = *rounds == r2 && *extra == e2 && (league.is_null() || *league == l2);
    let table = if a != 0 && b != 0 { phase_table_written_bytes(p.ops, fields, a) == phase_table_written_bytes(p.ops, fields, b) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("{}(stage {}): outs {} ({} x {}, {} x {}) table {}", name, stage as u8 as i8, outs, *rounds, r2, *extra, e2, table));
    a
}

/// The stage count of the African qualifying by its format byte (`wc_cup_turnover_consts::AFRICAN_FORMAT`): 0 or 3 give 5,
/// 1 gives 4, any other 7 (the same choice as the turnover's).
pub(crate) fn african_stage_count(format: u8) -> usize {
    match format {
        0 | 3 => 5,
        1 => 4,
        _ => 7,
    }
}

/// The African qualifying stage plan of `stage` (signed byte) by the format byte `format`: −1 the first round (one
/// two-legged cup round); the group stages (format 0 below 5, 1 below 4, 2 below 6, 3 below 4; label 0x407 + stage, or
/// 0x472 for stage 5) a league of 10 rounds over two years, or 6 with format 2; the final play-off (format 2 stage 6,
/// format 3 stage 4) one cup round; any other, none.
pub(crate) fn wc_african_cup_stage_plan(stage: u32, format: u8) -> Option<GoldcupStagePlan> {
    let name = "sbG_2 african qualifying round table";
    let s = stage as u8 as i8;
    if s == -1 {
        return Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0xde, ops: &WC_AFRICAN_FIRST_ROUND_OPS, ops2: &[], name });
    }
    let group = (format == 0 && s < 5) || (format == 1 && s < 4) || (format == 2 && s < 6) || (format == 3 && s < 4);
    if group {
        let (rounds, ops): (i16, &'static [GoldcupScheduleOp]) = if format == 2 { (6, &WC_AFRICAN_GROUP_SIX_OPS) } else { (0xa, &WC_AFRICAN_GROUP_TEN_OPS) };
        let extra = if s == 5 { 0x472 } else { (s as i16).wrapping_add(0x407) };
        return Some(GoldcupStagePlan { league: 1, rounds, extra, extra_check: false, size: rounds as u32 * league_round_date::SIZE as u32, row: 0x126, ops, ops2: &[], name });
    }
    if (format == 2 && s == 6) || (format == 3 && s == 4) {
        return Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0x171, ops: &WC_AFRICAN_PLAY_OFF_OPS, ops2: &[], name });
    }
    None
}

/// The fields of an African cup round that depend on the format byte: the first round (stage −1) takes 50 teams in 25
/// ties (format 0), 48 in 24 (formats 1 and 2) or 46 in 23 (any other), all of them new; the final play-off 6 teams in 3
/// ties (format 2) or 4 in 2. The group stages have none.
pub(crate) fn wc_african_cup_stage_fields(stage: u32, format: u8) -> Vec<GoldcupScheduleOp> {
    let s = stage as u8 as i8;
    let (teams, ties) = if s == -1 {
        match format {
            0 => (0x32, 0x19), // sbG_2: 50 teams in the first round
            1 | 2 => (0x30, 0x18),
            _ => (0x2e, 0x17),
        }
    } else if (format == 2 && s == 6) || (format == 3 && s == 4) {
        if format == 2 { (6, 3) } else { (4, 2) }
    } else {
        return Vec::new();
    };
    vec![Cqp12W(cup_round::TIES, ties), Cqp12W(cup_round::TEAMS, teams), Cqp12W(cup_round::NEW_TEAMS, teams)]
}

/// The places an African entrant at sorted index `k` gets by the format byte, in the order the original writes them:
/// format 0 bands of five (1, 6, 11, 16, 21, then 26), format 1 bands of four (1, 5, 9, 13, 17, 21, then 25), format 2
/// bands 3/3/6/6/6 (1, 4, 7, 13, 19, then 25), format 3 bands of four (3, 5, 9, 13, 17, 21, then 25; the first two get 1
/// and then 3: a defect of the original, the best two end with 3), any other format none.
pub(crate) fn african_predicted_places(k: i16, format: u8) -> &'static [u32] {
    let band = |limits: &[i16]| limits.iter().position(|&l| k < l).unwrap_or(limits.len());
    const FORMAT_0: [&[u32]; 6] = [&[1], &[6], &[0xb], &[0x10], &[0x15], &[0x1a]];
    const FORMAT_1: [&[u32]; 7] = [&[1], &[5], &[9], &[0xd], &[0x11], &[0x15], &[0x19]];
    const FORMAT_2: [&[u32]; 6] = [&[1], &[4], &[7], &[0xd], &[0x13], &[0x19]];
    const FORMAT_3: [&[u32]; 8] = [&[1, 3], &[3], &[5], &[9], &[0xd], &[0x11], &[0x15], &[0x19]];
    match format {
        0 => FORMAT_0[band(&[5, 10, 15, 20, 25])], // sbG_2: bands of five
        1 => FORMAT_1[band(&[4, 8, 12, 16, 20, 24])],
        2 => FORMAT_2[band(&[3, 6, 12, 18, 24])],
        3 => FORMAT_3[band(&[2, 4, 8, 12, 16, 20, 24])],
        _ => &[],
    }
}

/// The African section's vtable (WcAfricanCup).
pub(crate) const WC_AFRICAN_CUP_VTABLE: usize = 0x970ad0;

/// WcAfricanCup::rank_teams (thiscall, ret 0), called by the constructor.
pub(crate) const FN_WC_AFRICAN_CUP_RANK_TEAMS: usize = 0x9111d0;

/// The African first round (stage −1): drawn 18 January, first legs 8 April, two legs 14 days apart, rule 0x400.
pub(crate) const WC_AFRICAN_FIRST_ROUND_OPS: [GoldcupScheduleOp; 15] = [
    Cqp12S(0, 0x12, 0, 0, 4), Cqp12J(0, 8, 3, 0, 5, 1, 0), Cqp12W(7, 0xa), Cqp12W(9, 0), Cqp12W(0xb, 0), Cqp12W(0xd, 0x400), Cqp12B(0x17, 0xa),
    Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0), Cqp12B(0x21, 2), Cqp12B(0x22, 0xe), Cqp12X(0x5c, 0), Cqp12X(0x60, 0), Cqp12X(0x64, 0),
];

/// The African group rounds with ten rounds (formats other than 2): from 17 June to 17 July of the next year.
pub(crate) const WC_AFRICAN_GROUP_TEN_OPS: [GoldcupScheduleOp; 20] = [
    Cqp12D(0, 0x11, 5, 0, 5, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 8, 6, 0, 6, 1, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 0x1b, 0, 1, 5, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0x18, 1, 1, 5, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 0xa, 2, 1, 5, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0x15, 3, 1, 5, 1, 0), Cqp12L(5, 0, -1, -1, -1, 0),
    Cqp12D(6, 5, 4, 1, 5, 1, 0), Cqp12L(6, 0, -1, -1, -1, 0), Cqp12D(7, 0x1e, 5, 1, 5, 1, 0), Cqp12L(7, 0, -1, -1, -1, 0),
    Cqp12D(8, 0xe, 6, 1, 5, 1, 0), Cqp12L(8, 0, -1, -1, -1, 0), Cqp12D(9, 0x11, 6, 1, 2, 2, 0), Cqp12L(9, 0, -1, -1, -1, 0),
];

/// The African group rounds with six rounds (format 2): the ten-round dates without the first, the fourth, the eighth
/// and the last.
pub(crate) const WC_AFRICAN_GROUP_SIX_OPS: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 8, 6, 0, 6, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 0x1b, 0, 1, 5, 1, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 0xa, 2, 1, 5, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0x15, 3, 1, 5, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 5, 4, 1, 5, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0xe, 6, 1, 5, 1, 0), Cqp12L(5, 0, -1, -1, -1, 0),
];

/// The African final play-off (format 2 stage 6, format 3 stage 4): drawn 29 September, first legs 20 October of the
/// next year, round code 0x96.
pub(crate) const WC_AFRICAN_PLAY_OFF_OPS: [GoldcupScheduleOp; 15] = [
    Cqp12S(0, 0x1d, 8, 1, 0), Cqp12J(0, 0x14, 9, 1, 5, 1, 0), Cqp12W(7, 0x96), Cqp12W(9, 0), Cqp12W(0xb, 0), Cqp12W(0xd, 0), Cqp12B(0x17, 0xa),
    Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0), Cqp12B(0x21, 2), Cqp12B(0x22, 0xe), Cqp12X(0x5c, 0), Cqp12X(0x60, 0), Cqp12X(0x64, 0),
];
