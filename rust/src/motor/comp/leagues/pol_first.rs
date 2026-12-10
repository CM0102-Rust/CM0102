use super::*;

/// Rule: the Polish turnover, led by the First Division: the season reopened; promotion and relegation along the chain;
/// the four best clubs of the lowest Polish division (the best twelve shuffled) up into the Second Division and its
/// bottom clubs down (`pol_first_promote_lower_division_clubs`); the First Division rebuilt for the next year (rules,
/// table, fixtures, order); its second group stage built again; the Second Division turned over; the predicted
/// positions, the board expectations and the officials.
///
/// `top_division_turnover` with, before, virtual `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`(1) (push 1 ->
/// thiscall, ret 4) and `pol_first_promote_lower_division_clubs` (direct, ecx = this); the table PolFirst::create_table
/// (0x7c9450) and the boxes of pol_first.cpp (0xa78598) at 0x1e7, 0x1ee, 0x1f4, 0x1fb; after the order,
/// PolFirst::create_second_group_stage (0x7c9900, thiscall, ret 0, not ported) and the Second Division's start_new_season
/// (virtual `comp_vtable::START_NEW_SEASON` on the object of `KEY_CLUB_COMP_POLISH_SECOND_DIVISION`, called without a
/// null check). The stages are not destroyed and the current stage is not reset (as the original). After a box: 0.
/// Original: `PolFirst::start_new_season` (0x7c9740, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    top_division_turnover(this, || {
        promotion_relegation_chain(this, 1);
        call_on_league(0x7ca030, this);
    }, 0x7c9450, 0xa78598, [0x1e7, 0x1ee, 0x1f4, 0x1fb], || {
        covered!("mwd_29 polish first division turnover");
        call_on_league(0x7c9900, this);
        bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION), comp_vtable::START_NEW_SEASON);
    })
}

/// Rule: at the Polish turnover, the four best Polish clubs of the lowest division (`KEY_CLUB_COMP_POLISH_LOWER_DIVISION`,
/// sorted by strength with the best twelve shuffled) go up to the Second Division, and the Second Division's bottom
/// `league::RELEGATED_COUNT` clubs go down to the lowest division; with fewer than 4 candidates nobody moves.
///
/// A list of `G_CLUB_COUNT` pointers (`exe::crt_malloc`; out of memory: the box of pol_first.cpp at line 0x2f8 and
/// return) with the clubs whose nation (`club::NATION`) is Poland (`KEY_NATION_POLAND`) and whose division
/// (`club::DIVISION`) is the lowest one, in database order (a 16-bit index); each of them also gets
/// `club::LAST_DIVISION` = its division. With at least 4: `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 4)
/// (cdecl), the first four moved to the Second Division (League::move_club_to_division(this, club, the Second
/// Division's record, 1)); then the rows from `club_count − relegated_count` (a word and a signed byte of the Second
/// Division) up to the last one go down (League::get_table_row, then League::relegate_club_to_division(this, club, the
/// lowest division's record, 1)). The list is freed.
/// Original: `pol_first_promote_lower_division_clubs` (0x7ca030, pol_first.cpp, thiscall: ecx = the First Division, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_promote_lower_division_clubs(this: usize) {
    let second = League(comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION));
    let list = exe::crt_malloc((read_usize(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0xa78598, 0x2f8);
        return;
    }
    let mut n: u32 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 {
        let nation = read_usize(club + club::NATION);
        if nation != 0 && read_usize(nation) == read_usize(KEY_NATION_POLAND) {
            let d = read_usize(club + club::DIVISION);
            if d != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_POLISH_LOWER_DIVISION) {
                write_usize(list + (n as u16 as i16 as isize as usize).wrapping_mul(4), club);
                n = n.wrapping_add(1);
                write_usize(club + club::LAST_DIVISION, read_usize(club + club::DIVISION));
            }
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    if (n as u16 as i16) >= 4 {
        covered!("mwd_29 polish lowest division up");
        exe::comp_util_sort_and_shuffle_top_clubs(list, n, 4); // mwd29: the best twelve shuffled
        for k in 0..4 {
            exe::league_move_club_to_division(this, read_usize(list + 4 * k), comp_record_of(KEY_CLUB_COMP_POLISH_SECOND_DIVISION), 1);
        }
        let last = second.club_count() as i32;
        let mut i = last - (second.relegated_count() as i8) as i32;
        while i < last {
            let record = comp_record_of(KEY_CLUB_COMP_POLISH_LOWER_DIVISION);
            let club = read_usize(exe::league_get_table_row(second, i));
            exe::league_relegate_club_to_division(this, club, record, 1); // mwd29: the bottom clubs down
            i += 1;
        }
    }
    exe::crt_free(list);
}

/// Comparer for `pol_first_start_new_season`: only the original runs (it draws and rebuilds); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_FIRST_START_NEW_SEASON);
    compare_state_league_new_season("pol_first_start_new_season", League(this), || o(this))
}

/// Comparer for `pol_first_promote_lower_division_clubs`: only the original runs (it draws); with at least 4
/// candidates, the Second Division's bottom `relegated_count` clubs must end in the lowest division.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_promote_lower_division_clubs(this: usize) {
    let candidates = (0..read_usize(G_CLUB_COUNT)).filter(|&i| {
        let c = read_usize(G_CLUB_TABLE) + i * club::SIZE;
        let (nation, d) = (read_usize(c + club::NATION), read_usize(c + club::DIVISION));
        nation != 0 && read_usize(nation) == read_usize(KEY_NATION_POLAND) && d != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_POLISH_LOWER_DIVISION)
    }).count();
    let l = League(comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION));
    let mut planned: Vec<usize> = Vec::new();
    if candidates >= 4 && l.table() != 0 {
        let last = l.club_count() as i32;
        for i in (last - (l.relegated_count() as i8) as i32).max(0)..last {
            planned.push(read_usize(l.table() + i as usize * league_table_row::SIZE));
        }
    }
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_PROMOTE_LOWER_DIVISION_CLUBS)(this);
    let lower = comp_record_of(KEY_CLUB_COMP_POLISH_LOWER_DIVISION);
    let wrong: Vec<usize> = planned.iter().copied().filter(|&c| read_usize(c + club::DIVISION) != lower).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("pol_first_promote_lower_division_clubs({:#x}): relegated clubs not in the lowest division {:x?}", this, wrong));
}

/// Rule: the next stage of the Polish First Division: past the last stage, the error box; otherwise the current stage
/// goes up by one; leaving stage 0 (reaching 1) the final stage is built.
///
/// At the last stage (`league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1, signed) the box of pol_first.cpp at line
/// 0x24f and nothing else. Otherwise the current stage + 1; when the old one was 0, PolFirst::create_final_stage
/// (0x7c9b60, thiscall, ret 0, not ported).
/// Original: `PolFirst::advance_stage` (0x7c9ad0, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0xa78598, 0x24f);
    }
    l.set_current_stage((stage + 1) as usize);
    covered!("mwd_31 polish first division next stage");
    if stage == 0 {
        call_on_league(0x7c9b60, l);
    }
}

/// Comparer for `pol_first_advance_stage` (`compare_advance_stage_building`: stage 1 builds).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_ADVANCE_STAGE);
    compare_advance_stage_building("pol_first_advance_stage", League(this), |s| s == 1, || o(this), || pol_first_advance_stage(this))
}

/// Rule: the Polish First Division: 16 clubs, 2 legs, 3 points a win and 1 a draw; tie-breaks head to head, goal
/// difference, goals for; 4 in the promotion band, nobody down directly; the Second Division below (`pol_first_rules`).
/// Original: `PolFirst::set_up_rules` (0x7c9690, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_set_up_rules(this: usize) -> u32 {
    covered!("mwd_28 polish first division rules");
    eng_prm_apply_league_rules(League(this), &pol_first_rules())
}

/// Comparer for `pol_first_set_up_rules` (the rehearsal of `eng_prm_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_FIRST_SET_UP_RULES);
    eng_prm_compare_league_rules("pol_first_set_up_rules", League(this), pol_first_rules(), || o(this), || pol_first_set_up_rules(this))
}

/// Side by side on the current stage of a league's advance_stage when it builds nothing (`builds`(new stage) false and
/// not at the last stage); otherwise only the original (a stage is built once).
pub(crate) unsafe fn compare_advance_stage_building(name: &str, this: League, builds: impl Fn(i32) -> bool, original: impl FnOnce(), copy: impl FnOnce()) {
    let stage = this.current_stage() as i32;
    if stage >= (this.stage_count() as i32).wrapping_sub(1) || builds(stage + 1) {
        return original();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(this.addr() + league::CURRENT_STAGE, 4)], original, copy);
    SCOREBOARD.record(same, || format!("{}({:#x}) original={:x?} rust={:x?}", name, this.addr(), mo, mr));
}

/// The rules of the Polish First Division (16 clubs in two groups, then a championship and a relegation group): 2 legs,
/// 3 points a win and 1 a draw, league matches, +0xab = +0xdb = 0, national clubs; tie-breaks 4, 1, 2 (head to head,
/// goal difference, goals for; +0xc8 not written); 4 places in the promotion band (+0xbe), none to the play-offs, none
/// down directly (+0xc1 = 0: the relegation goes through the final stage); nothing above, the Second Division below;
/// +0x52 = 0; 7 substitutes, 3 substitutions; the rule bits +0xd9 = 8 (a word).
pub(crate) unsafe fn pol_first_rules() -> Vec<(usize, u8, u32)> {
    vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0xab, 2, 0), (0xdb, 2, 0), (0x42, 1, 1), (0xc5, 1, 4), (0xc6, 1, 1), (0xc7, 1, 2),
        (0xbe, 1, 4), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 0), (0x1c, 4, 0xffff_ffff), (0x52, 1, 0),
        (0x20, 4, read_usize(KEY_CLUB_COMP_POLISH_SECOND_DIVISION) as u32), (0x49, 1, 7), (0x4a, 1, 3), (0xd9, 2, 8)]
}

/// Updates the staff records by a club's status in the Polish First Division (`pol_first_staff_record`): the title
/// (Staff_Records::add_league_champions_record `exe::staff_records_add_league_champions_record`(records, club, the
/// competition record)), relegation (`exe::staff_records_add_relegation_record`, the same arguments) or the qualified
/// record (`exe::staff_records_add_qualified_for_round_record`(records, club, competition, 0x44b, 0, 0x28)), into the
/// game's staff records (`G_STAFF_RECORDS`). The last three arguments are not read.
/// Original: `PolFirst::update_staff_records_for_status` (0x7ca2a0, pol_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn pol_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    let comp = League(this).competition().addr();
    let records = read_usize(G_STAFF_RECORDS);
    let (record, result) = pol_first_staff_record(status as u8, stage as u8 as i8);
    match record {
        Some(GroupStageRecord::Champions) => exe::staff_records_add_league_champions_record(records, club, comp),
        Some(GroupStageRecord::Relegation) => exe::staff_records_add_relegation_record(records, club, comp),
        Some(GroupStageRecord::Qualified) => {
            covered!("cx13_4 polish championship group record");
            exe::staff_records_add_qualified_for_round_record(records, club, comp, 0x44b, 0, 0x28); // cx13_4: into the championship group
        }
        None => {}
    }
    result
}

/// Comparer for `pol_first_update_staff_records_for_status`: only the original runs (it adds records); its result
/// against the plan (`pol_first_staff_record`).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let (_, plan) = pol_first_staff_record(status as u8, stage as u8 as i8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_POL_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    SCOREBOARD.record(r == plan, || format!("pol_first_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={} rust={}", this, club, status as u8, stage as u8 as i8, r as i32, plan as i32));
    r
}

/// The fate news text of a Polish First Division club: in the group stages (signed `stage` below 1) a club with
/// outcome 1 (into the championship group) gets `championship_group_text`; in the final stage (stage 1) the common
/// text (Comp::build_fate_news_text `exe::comp_build_fate_news_text` with the stage 1 and a7 = 0, the other arguments
/// as they came); any other stage, nothing.
/// Original: `PolFirst::build_fate_news_text` (0x7ca320, pol_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn pol_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let s = stage as u8 as i8;
    if s < 1 && outcome as u8 == 1 {
        covered!("cx13_4 polish championship group text");
        championship_group_text(League(this), club_id, news); // cx13_4: the championship group text
    }
    if s == 1 {
        exe::comp_build_fate_news_text(this, club_id, outcome, 1, a4, a5 as usize, a6, 0, a8, news, text);
    }
}

/// Comparer for `pol_first_build_fate_news_text`: in the group stages, side by side over the shared buffer
/// (`PRAISE_TEXT_BUFFER`, 0x200 bytes); in the final stage only the original (the common text writes the Text object,
/// which takes its text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_pol_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_POL_FIRST_BUILD_FATE_NEWS_TEXT);
    if stage as u8 as i8 == 1 {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(PRAISE_TEXT_BUFFER, 0x200)], || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        || pol_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text));
    SCOREBOARD.record(same, || format!("pol_first_build_fate_news_text(club {}, outcome {}, stage {}, news {}) original={:?} rust={:?}", club_id, outcome as u8, stage as u8 as i8, news, mo, mr));
}

/// The progress codes of a Polish First Division club in its statistics entry (Comp_Stats::find_club_entry
/// `exe::comp_stats_find_club_entry`, not checked for null). In the group stages (signed `stage` below 1) the two groups
/// of eight are folded into one ladder: the best code becomes 1 when it is below 5 (a championship group place within
/// reach) and 9 otherwise, the worst 8 when below 5 and 16 otherwise, and the current one doubles; in the final stage
/// they go as they came.
/// Original: `PolFirst::set_club_progress` (0x7ca3f0, pol_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn pol_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = CompStatsClub(exe::comp_stats_find_club_entry(League(this).comp_stats(), club));
    let (c, b, w) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 1 {
        covered!("cx13_4 polish group progress");
        e.set_best_position(if b < 5 { 1 } else { 9 }); // cx13_4: the championship group band
        e.set_current_position(c.wrapping_shl(1));
        e.set_worst_position(if w < 5 { 8 } else { 0x10 });
        return;
    }
    e.set_current_position(c);
    e.set_best_position(b);
    e.set_worst_position(w);
}

/// Comparer for `pol_first_set_club_progress`: side by side on the three codes of the club's entry
/// (`compare_club_stage_status`).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_POL_FIRST_SET_CLUB_PROGRESS);
    compare_club_stage_status("pol_first_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || pol_first_set_club_progress(this, club, stage, current, best, worst))
}

/// The staff record of a Polish First Division club by its status at the end of a stage (no side effects): in the
/// group stages (signed `stage` below 1) status 1 (into the championship group) is a qualified record; in the final
/// stage (stage 1) status 5 is the title and 3 relegation. Returns the record (`None` for nothing) and the routine's
/// result: 0 when a record is added (and in the final stage for any other status), −1 otherwise.
pub(crate) fn pol_first_staff_record(status: u8, stage: i8) -> (Option<GroupStageRecord>, u32) {
    if stage < 1 {
        if status == 1 {
            return (Some(GroupStageRecord::Qualified), 0);
        }
        return (None, 0xffff_ffff);
    }
    if stage != 1 {
        return (None, 0);
    }
    match status {
        5 => (Some(GroupStageRecord::Champions), 0),
        3 => (Some(GroupStageRecord::Relegation), 0),
        _ => (None, 0xffff_ffff),
    }
}

/// The text of a club that goes into the championship group of a Polish or Scottish league (the shared buffer
/// `PRAISE_TEXT_BUFFER`): with `news`, 0x9b54d0 "{club} have qualified for the championship group stage of the
/// {competition}" (the club's short gender byte twice, the competition's twice, the club's and the competition's short
/// names); without, 0x9b549c "{club} qualify for championship group" (the club's gender byte twice and its short
/// name). The text is only written to the buffer: the Text object is not touched.
pub(crate) unsafe fn championship_group_text(this: League, club_id: u32, news: u32) {
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    if news != 0 {
        let comp = this.competition().addr();
        let cg = read_u8(comp + competition::SHORT_GENDER_NAME) as i8 as i32;
        story_lang!(PRAISE_TEXT_BUFFER, 0x9b54d0, g, g, cg, cg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    } else {
        story_lang!(PRAISE_TEXT_BUFFER, 0x9b549c, g, g, club.addr() + club::SHORT_NAME); // "qualify for championship group"
    }
}

/// A staff record of the end-of-stage statuses of the leagues with a championship group (Poland, Scotland).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum GroupStageRecord {
    Champions,
    Relegation,
    Qualified,
}

/// Destroys the Polish First Division: the vtable 0x96e360 back, the table freed (`exe::league_free_table` with 0), the
/// list of the 16 clubs sorted for the predicted positions (+0xee) freed when there is one (the pointer left as it is),
/// the round dates freed and cleared, the statistics destroyed (left as they are), then League::~League
/// (`exe::drop_league`). The stage vector and the stages are not freed here.
/// Original: `PolFirst::~PolFirst` (0x7c8d50, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_pol_first(this: usize) {
    covered!("cx13_1 polish first destroyed");
    let l = League(this);
    write_usize(this, 0x96e360);
    exe::league_free_table(l, 0);
    let clubs = read_usize(this + pol_first::CLUB_LIST); // the 16 clubs sorted by strength (set_predicted_positions)
    if clubs != 0 {
        exe::crt_free(clubs);
    }
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    delete_comp_stats(l.comp_stats());
    exe::drop_league(l);
}

/// The scalar deleting destructor of the Polish First Division (`delete_through`).
/// Original: `PolFirst::scalar_deleting_destructor` (0x7c8d30, pol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_pol_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7c8d50)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_pol_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_POL_FIRST)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_pol_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_POL_FIRST)(this, flags)
}

/// The predicted positions of the Polish First Division: without statistics, the pol_first.cpp box of line 0x346 and
/// nothing else; otherwise the list of its 16 clubs (+0xee) is sorted by strength (qsort `exe::crt_qsort` with 0x4b07d0,
/// cdecl) and each club's place in it (0 to 15) goes to its statistics entry (Comp_Stats::set_club_final_position
/// `exe::comp_stats_set_club_final_position`).
/// Original: `PolFirst::set_predicted_positions` (0x7ca1e0, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        show_error_at(0xa78598, 0x346); // pol_first.cpp
        return;
    }
    covered!("cx13_5 polish predicted positions");
    exe::crt_qsort(read_usize(this + pol_first::CLUB_LIST), 0x10, 4, 0x4b07d0); // the 16 clubs by strength
    for k in 0..0x10u32 {
        let club = read_usize(read_usize(this + pol_first::CLUB_LIST) + 4 * k as usize);
        exe::comp_stats_set_club_final_position(l.comp_stats(), club, k); // cx13_5: the predicted place
    }
}

/// Comparer for `pol_first_set_predicted_positions`: side by side over the list of the 16 clubs and each one's
/// predicted place in its statistics entry (only the original without statistics, a list or an entry).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_SET_PREDICTED_POSITIONS);
    let (stats, list) = (League(this).comp_stats(), read_usize(this + pol_first::CLUB_LIST));
    if stats == 0 || list == 0 {
        return o(this);
    }
    let mut regions = vec![(list, 0x40)];
    for k in 0..0x10 {
        let e = exe::comp_stats_find_club_entry(stats, read_usize(list + 4 * k));
        if e == 0 {
            return o(this);
        }
        regions.push((e + comp_stats_club::FINAL_POSITION, 1));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(this), || pol_first_set_predicted_positions(this));
    SCOREBOARD.record(same, || format!("pol_first_set_predicted_positions({:#x}) original={:x?} rust={:x?}", this, mo, mr));
}

/// The order of the Polish final stage table: a row whose club is in the championship group comes before one in the
/// relegation group. The final stage marks each club's group in its reserve division (`club::RESERVE_DIVISION`): the
/// championship group with the club competition of [`KEY_CLUB_COMP_IRISH_GROUP_A`] (the key's name comes from its other
/// user; here it only marks the group), the relegation group with the next key. A row ranks 1 with that mark and 2
/// without, and the order is the difference.
/// Original: `pol_first_compare_championship_group_first` (0x7ca450, pol_first.cpp, cdecl).
pub(crate) unsafe extern "C" fn pol_first_compare_championship_group_first(a: *const usize, b: *const usize) -> i32 {
    covered!("cx13_5 polish final order");
    let mark = read_usize(KEY_CLUB_COMP_IRISH_GROUP_A);
    let rank = |row: *const usize| if read_usize(Club(read_usize(row as usize)).reserve_division().addr()) == mark { 1 } else { 2 };
    rank(a) - rank(b) // cx13_5: the championship group first
}

/// The Polish promotion and relegation chain: the final positions (virtual `league_vtable::RECORD_FINAL_POSITIONS`) of
/// the final stage (`league::STAGES`[1], where the championship and relegation groups play as one table) and of the
/// Second Division object ([`KEY_CLUB_COMP_POLISH_SECOND_DIVISION`], not checked for null), then
/// League::promote_and_relegate (`exe::league_promote_and_relegate`(this, final stage, second, 1, 1, −1, −1)), whose
/// result it returns. The argument is not read.
/// Original: `PolFirst::process_promotion_relegation_chain` (0x7ca490, pol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn pol_first_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    covered!("cx13_5 polish chain");
    bra_nat_first_call_virtual_no_args(read_usize(League(this).stages() + 4), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION), league_vtable::RECORD_FINAL_POSITIONS);
    let final_stage = read_usize(League(this).stages() + 4);
    exe::league_promote_and_relegate(this, final_stage, comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION), 1, 1, -1, -1) // cx13_5: the final stage and the Second
}

/// Comparer for `pol_first_process_promotion_relegation_chain`: only the original (it moves clubs between divisions).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_POL_FIRST_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// Rule: the Polish First Division schedule: each group stage (the main stage −1 and stage 0, the two groups of eight)
/// in 14 weekly rounds from 22 July to 4 November; the final stage (stage 1, the championship and relegation groups) in
/// 14 rounds from 17 November to 18 May of the next year, one of them midweek (16 March); no TV slots.
///
/// `PolFirst::create_schedule(stage, &rounds, &extra, &is_league)`, the stage a signed byte: below 1, is_league (if
/// asked) = 1, rounds = 14 and extra = 0x420 + stage (0x41f for −1, 0x420 for 0), the table of 14 × 0x41 bytes
/// (`exe::crt_malloc`; none: the pol_first.cpp (0xa78598) box at line 0xb2 and 0) with the group rounds; at 1, the same
/// with extra = 0, the final rounds and the box at line 0xf1; above 1, 0 with nothing written. The dates and slots by
/// `fra_third_write_league_rounds`.
/// Original: `PolFirst::create_schedule` (0x7c8df0, pol_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let s = stage as u8 as i8;
    if s > 1 {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0xe;
    let (code, row, table): (i16, u32, &[FraThirdLeagueRound]) = if s < 1 {
        (0x420 + s as i16, 0xb2, &POL_FIRST_GROUP_ROUNDS) // sbE_7: the group stages
    } else {
        (0, 0xf1, &POL_FIRST_FINAL_ROUNDS)
    };
    *extra = code;
    let t = exe::crt_malloc(0xe * 0x41);
    if t == 0 {
        show_error_at(0xa78598, row);
        return 0;
    }
    covered!("sbE_7 polish first division schedule");
    fra_third_write_league_rounds(t, (l.year() as u16) as u32, 0, table);
    t
}

/// Comparer for `pol_first_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POL_FIRST_CREATE_SCHEDULE);
    compare_staged_schedule("pol_first_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, lg| pol_first_create_schedule(this, stage, r, e, lg))
}

/// Rule: the Polish First Division at career creation: the Polish discipline rule; a saved league in its final stage
/// gets back its order (the championship group first); a new one gets the rules, the first group's table, the fixtures,
/// the order, the statistics, the second group stage and the predicted positions.
///
/// `open_nation_division` (sbE_2) with `POL_FIRST_DIVISION`, `POL_FIRST_CLUB_LIST` = 0 before the load. Loaded: with
/// `league::CURRENT_STAGE` at 1 or more (signed), the final stage (stage slot 1) gets
/// `pol_first_compare_championship_group_first` (0x7ca450) as its `league::CUSTOM_COMPARE`; done. Otherwise
/// `build_new_nation_division` (sbE_2) and, when it went through, PolFirst::create_second_group_stage (0x7c9900, a direct
/// call) and the inlined PolFirst::set_predicted_positions (`pol_first_set_predicted_positions`, cx13_5: without
/// statistics the box of line 0x346). Returns this.
/// Original: `PolFirst::PolFirst` (0x7c8a80, pol_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_pol_first(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    if open_nation_division(l, year, record, &POL_FIRST_DIVISION, || write_usize(this + POL_FIRST_CLUB_LIST, 0)) {
        if l.current_stage() as i32 >= 1 {
            covered!("sbE_9 polish final stage order restored");
            write_usize(read_usize(l.stages() + 4) + league::CUSTOM_COMPARE, 0x7ca450); // sbE_9: the championship group first
        }
        return this;
    }
    if build_new_nation_division(l, &POL_FIRST_DIVISION) {
        covered!("sbE_9 new polish first division");
        call_on_league(0x7c9900, l);
        pol_first_set_predicted_positions(this);
    }
    this
}

/// Comparer for `construct_pol_first`: only the original runs (`compare_nation_division_ctor`); a saved league in its
/// final stage must have the final stage's order back.
pub(crate) unsafe extern "thiscall" fn compare_construct_pol_first(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POL_FIRST);
    let r = compare_nation_division_ctor("construct_pol_first", League(this), year, record, &POL_FIRST_DIVISION, || o(this, year, record));
    let l = League(this);
    if l.current_stage() as i32 >= 1 && l.stages() != 0 {
        let order = read_usize(read_usize(l.stages() + 4) + league::CUSTOM_COMPARE);
        SCOREBOARD.record(order == 0x7ca450, || format!("construct_pol_first({:#x}): final stage order {:#x}", this, order));
    }
    r
}

/// Rule: the Polish First Division's 16 clubs are seeded by last season's place into two groups of eight (slots 1, 4, 5,
/// 8, 9, 12, 13 and 16 in the first; the promoted clubs take places 13 to 16); the first group is this league's table;
/// TV pays 500,000 to each club.
///
/// `PolFirst::create_table()`: `league::CLUB_COUNT` = 8; the table (`exe::crt_malloc` of 0x1d8; none: the pol_first.cpp
/// (0xa78598) box at line 0x13b and 0); the old club list (`POL_FIRST_CLUB_LIST`) freed and a new one of 16 dwords
/// (`exe::crt_calloc`(16, 4); none: the box of line 0x146 and 0) filled as `polish_first_division_plan`; rows 0 to the
/// club count − 1 with the list's first clubs (League::init_table_row, thiscall(row, club, 0, 0), ret 0x10); the TV
/// money (League::pay_tv_rights, 0x7a120 to every club); 1. No prize fund.
/// Original: `PolFirst::create_table` (0x7c9450, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_create_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(8);
    let t = exe::crt_malloc(0x1d8);
    l.set_table(t);
    if t == 0 {
        show_error_at(0xa78598, 0x13b);
        return 0;
    }
    let old = read_usize(this + POL_FIRST_CLUB_LIST);
    if old != 0 {
        exe::crt_free(old);
    }
    let list = exe::crt_calloc(0x10, 4);
    write_usize(this + POL_FIRST_CLUB_LIST, list);
    if list == 0 {
        show_error_at(0xa78598, 0x146);
        return 0;
    }
    covered!("sbE_10 polish first division table");
    for (k, &c) in polish_first_division_plan(l).iter().enumerate() {
        write_usize(list + 4 * k, c);
    }
    let mut k: i16 = 0;
    while k < l.club_count() {
        exe::league_init_table_row(this, k as u16 as u32, read_usize(list + 4 * k as usize), 0, 0);
        k += 1;
    }
    eng_prm_pay_tv_rights(this, 0x7a120, 0); // sbE_10: the TV money of each club
    1
}

/// Comparer for `pol_first_create_table`: only the original runs (it allocates and pays the clubs), against the plan:
/// the club list and the first group's rows.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_FIRST_CREATE_TABLE);
    let l = League(this);
    let plan = polish_first_division_plan(l);
    let r = o(this);
    let list = read_usize(this + POL_FIRST_CLUB_LIST);
    let ok = r == 1 && list != 0 && (0..16).all(|k| read_usize(list + 4 * k) == plan[k])
        && (0..8).all(|k| read_usize(l.table() + k * league_table_row::SIZE) == plan[k]);
    SCOREBOARD.record(ok, || format!("pol_first_create_table({:#x}) original={} plan={:x?}", this, r, plan));
    r
}

/// Rule: the Polish First Division's second group of eight (the last eight of the seeded list) is stage 0, played home
/// and away with its own round table, and becomes the current stage.
///
/// `PolFirst::create_second_group_stage()`: the round table (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra,
/// 0)); the list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; none: the pol_first.cpp box at line 0x226 and nothing
/// else) with the clubs of `POL_FIRST_CLUB_LIST` from the ninth on; a League_Stage (`exe::crt_operator_new`(0xee);
/// League_Stage::League_Stage 0x68b100, thiscall, ret 0x58: this league, the club count, the list, 2 legs, the
/// competition, the round table and its rounds, the win, draw and category bytes, the tie-breaks, the places (the four
/// counts from `league::PROMOTED_COUNT`), the year, stage 0, the extra as its label, the importance, 1, 0, the rule bits
/// `league::LEAGUE_FLAGS`, −1, 0 and 2) into stage slot 0; none: the box of line 0x238; otherwise the list and the round
/// table freed and `league::CURRENT_STAGE` = 0. On the error paths the round table (and the list) are not freed (leaks
/// of the original).
/// Original: `PolFirst::create_second_group_stage` (0x7c9900, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_create_second_group_stage(this: usize) {
    let this = League(this);
    let l = this;
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), 0, &mut rounds, &mut extra, 0);
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0xa78598, 0x226);
    }
    let mut k = 0i32;
    while k < l.club_count() as i32 {
        write_usize(list + 4 * k as usize, read_usize(read_usize(this.addr() + POL_FIRST_CLUB_LIST) + 0x20 + 4 * k as usize)); // sbE_10: the second eight
        k += 1;
    }
    covered!("sbE_10 polish second group stage");
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), l.club_count() as u16 as u32, list, 2, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, 0, extra as u16 as u32, l.importance() as u32, 1, 0,
            l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages(), s);
    if s == 0 {
        return show_error_at(0xa78598, 0x238);
    }
    exe::crt_free(list);
    exe::crt_free(table);
    l.set_current_stage(0);
}

/// Comparer for `pol_first_create_second_group_stage`: only the original (it builds the stage); afterwards stage slot 0
/// must hold the last eight clubs of the list and be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_second_group_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_CREATE_SECOND_GROUP_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages());
    let list = read_usize(this + POL_FIRST_CLUB_LIST);
    // the stage's table holds the second eight, in the order its constructor gives them (not necessarily the list's:
    // the real game of batch 363 saw another order), so each club of the list is looked for in the table
    let n = l.club_count().max(0) as usize;
    let rows: Vec<usize> = if s == 0 { Vec::new() } else { (0..n).map(|k| read_usize(League(s).table() + k * league_table_row::SIZE)).collect() };
    let ok = s != 0 && League(s).club_count() == l.club_count() && l.current_stage() == 0
        && (0..n).all(|k| rows.iter().filter(|&&c| c == read_usize(list + 0x20 + 4 * k)).count() == 1);
    SCOREBOARD.record(ok, || format!("pol_first_create_second_group_stage({:#x}): stage {:#x}, current {}, clubs {} of {}, rows {:x?}, list {:x?}", this, s,
        l.current_stage() as i32, if s == 0 { -1 } else { League(s).club_count() as i32 }, l.club_count() as i32, rows,
        (0..n).map(|k| read_usize(list + 0x20 + 4 * k)).collect::<Vec<_>>()));
}

/// Rule: the Polish final stage: the top four of each group go to the championship group and the other four of each to
/// the relegation group, all in one table of 16 that carries half their points and their results; the two groups of
/// eight also get their own rounds.
///
/// `PolFirst::create_final_stage()`: the list (`exe::crt_malloc` of 0x40; none: the pol_first.cpp box at line 0x277 and
/// nothing else) with rows 0 to 3 of this league (the first group) and of stage 0 (the second), alternating, then rows 4
/// to 7 the same way; the clubs of rows 0 to 3 get the record of `KEY_CLUB_COMP_IRISH_GROUP_A` (0x9cf814, so named in
/// the keys) and those of rows 4 to 7 that of `KEY_CLUB_COMP_IRISH_GROUP_B` (0x9cf818) in `club::RESERVE_DIVISION`. A
/// League_Stage of 16 (`exe::crt_operator_new`(0xee); 0x68b100: this league, 16 clubs, the list, 2 legs, the competition,
/// no round table and 0 rounds, the win, draw and category bytes, the tie-breaks, the places (0, 0, 2, 2), the year,
/// stage 1, label 0, importance 0x14, 1, 0, rule bits 3, 0xe, the prize fund of the share 0x11170 (League::calc_prize_fund,
/// computed only when the new succeeded) and prize mode 1) into stage slot 1 (unchecked); each of its rows gets the
/// club's row from this league (League::find_club_row(club, 0)) or else from stage 0 carried in (`carry_halved_row`);
/// its `league::CUSTOM_COMPARE` = `pol_first_compare_championship_group_first` (0x7ca450) and its order sorted
/// (League::sort_table(0)); `league::CURRENT_STAGE` = 1; then `polish_final_group_pass` for the first eight (its round
/// table freed) and for the last eight (its round table not freed: a leak of the original).
/// Defects of the original: the group mark overwrites the clubs' reserve division; the list is not freed.
/// Original: `PolFirst::create_final_stage` (0x7c9b60, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_create_final_stage(this: usize) {
    let this = League(this);
    let l = this;
    let list = exe::crt_malloc(0x40);
    if list == 0 {
        return show_error_at(0xa78598, 0x277);
    }
    let second = League(read_usize(l.stages()));
    let mut n = 0usize;
    for (rows, key) in [(0..4usize, KEY_CLUB_COMP_IRISH_GROUP_A), (4..8, KEY_CLUB_COMP_IRISH_GROUP_B)] {
        for k in rows {
            for group in [l, second] {
                let club = read_usize(group.table() + k * league_table_row::SIZE);
                write_usize(list + 4 * n, club);
                n += 1;
            }
            for group in [l, second] {
                write_usize(read_usize(group.table() + k * league_table_row::SIZE) + club::RESERVE_DIVISION, comp_record_of(key)); // sbE_10: the final stage group
            }
        }
    }
    covered!("sbE_10 polish final stage");
    let places: [u8; 4] = [0, 0, 2, 2];
    let p = exe::crt_operator_new(0xee);
    let s = League(if p != 0 {
        let fund = exe::league_calc_prize_fund(this, 0x11170);
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), 0x10, list, 2, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32, l.match_category() as u32,
            this.addr() + league::TIEBREAKS, places.as_ptr() as usize, l.year() as u16 as u32, 1, 0, 0x14, 1, 0, 3, 0xe, fund as u32, 1)
    } else {
        0
    });
    write_usize(l.stages() + 4, s.addr());
    let fin = s;
    let mut k = 0i32;
    while k < fin.club_count() as i32 {
        let to = fin.table() + k as usize * league_table_row::SIZE;
        let club = read_usize(to);
        let mut from = exe::league_find_club_row(this, club, 0);
        if from == 0 {
            from = exe::league_find_club_row(second, club, 0);
        }
        if from != 0 {
            carry_halved_row(to, from);
        }
        k += 1;
    }
    s.set_custom_compare(0x7ca450);
    exe::league_sort_table(s, 0);
    l.set_current_stage(1);
    exe::crt_free(polish_final_group_pass(l, list));
    polish_final_group_pass(l, list + 0x20);
}

/// Comparer for `pol_first_create_final_stage`: only the original (it builds and destroys stages); afterwards stage slot
/// 1 must hold the 16 clubs with the championship-group order, and 1 be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_final_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_CREATE_FINAL_STAGE)(this);
    let l = League(this);
    let s = League(read_usize(l.stages() + 4));
    let ok = !s.is_null() && s.club_count() == 0x10 && s.custom_compare() == 0x7ca450 && l.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("pol_first_create_final_stage({:#x}): stage {:#x}, current {}", this, s.addr(), l.current_stage() as i32));
}

/// The plan of the Polish First Division's club list: the clubs of `KEY_CLUB_COMP_POLISH_FIRST_DIVISION` in database
/// order (16-bit index), each in the first empty slot whose seed (`POL_FIRST_SEEDS`) is its own (`polish_seed`), or
/// else in the first empty slot; with no empty slot left, the club is left out.
pub(crate) unsafe fn polish_first_division_plan(this: League) -> [usize; 16] {
    let mut list = [0usize; 16];
    let mut i: i16 = 0;
    while (i as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(i as isize);
        let d = c.division().addr();
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_POLISH_FIRST_DIVISION) {
            let seed = polish_seed(c, this);
            let slot = (0..16).find(|&k| POL_FIRST_SEEDS[k] == seed && list[k] == 0).or_else(|| (0..16).find(|&k| list[k] == 0));
            if let Some(k) = slot {
                list[k] = c.addr(); // sbE_10: the club's seeding slot
            }
        }
        i = i.wrapping_add(1);
    }
    list
}

/// Carries a group row (`from`) into a final stage row (`to`): the points and the home points halved, rounding up
/// ((x + 1) / 2, toward zero), the away points their difference (16 bits); the won, drawn and lost counts and the goals
/// copied.
pub(crate) unsafe fn carry_halved_row(to: usize, from: usize) {
    let half = |x: i16| ((x as i32 + 1) / 2) as i16;
    let points = half(read_i16(from + league_table_row::POINTS));
    write_i16(to + league_table_row::POINTS, points); // sbE_10: half the points
    let home = half(read_i16(from + league_table_row::HOME_POINTS));
    write_i16(to + league_table_row::HOME_POINTS, home);
    write_i16(to + league_table_row::AWAY_POINTS, read_i16(to + league_table_row::POINTS).wrapping_sub(home));
    for &o in &POLISH_CARRIED_BYTES {
        write_u8(to + o, read_u8(from + o));
    }
    for &o in &POLISH_CARRIED_WORDS {
        write_u16(to + o, read_u16(from + o));
    }
}

/// The League_Stage of an eight-club group of the Polish final stage, built only for what its constructor does and
/// destroyed at once (virtual 0 with 1): the round table of stage 1 (virtual `comp_vtable::CREATE_SCHEDULE`(1, &rounds,
/// &extra, 0)), 8 clubs from `clubs`, 2 legs, the tie-breaks, the places (from `league::PROMOTED_COUNT`), stage 1, the
/// extra as its label, importance 0x14, 1, 0, rule bits 3, −1, 0 and 2. Returns the round table.
pub(crate) unsafe fn polish_final_group_pass(l: League, clubs: usize) -> usize {
    let this = l;
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), 1, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xee);
    if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        let s = ctor(p, this.addr(), 8, clubs, 2, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, 1, extra as u16 as u32, 0x14, 1, 0, 3, -1, 0, 2);
        if s != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(s)));
            destroy(s, 1);
        }
    }
    table
}

/// A Polish First Division club's seed: its last position (`club::LAST_POSITION`) when its last division
/// (`club::LAST_DIVISION`) was this league; a promoted club's position 1 or 2 becomes 15 or 16, 3 becomes 14 and 4
/// becomes 13; any other as it is.
pub(crate) unsafe fn polish_seed(club: Club, this: League) -> u8 {
    let p = club.last_position();
    if club.last_division() == this.competition() {
        return p;
    }
    match p {
        1 | 2 => p + 0xe,
        3 => 0xe,
        4 => 0xd,
        _ => p,
    }
}

/// The Polish First Division group stages (-1 and 0): 14 rounds (date, TV slots).
pub(crate) const POL_FIRST_GROUP_ROUNDS: [FraThirdLeagueRound; 14] = [
    (22, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 22 Jul
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 1: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 5 Aug
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // 3: 12 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 19 Aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 5: 26 Aug
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 9 Sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 16 Sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 8: 23 Sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 9: 30 Sep
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 10: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 12: 28 Oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 13: 4 Nov
];

/// The Polish First Division final stage (1): 14 rounds (date, TV slots).
pub(crate) const POL_FIRST_FINAL_ROUNDS: [FraThirdLeagueRound; 14] = [
    (17, 10, 0, 5, 1, &[(-1, -1, -1)]), // 0: 17 Nov
    (24, 10, 0, 5, 1, &[(-1, -1, -1)]), // 1: 24 Nov
    (2, 2, 1, 5, 1, &[(-1, -1, -1)]), // 2: 2 Mar (+1 year)
    (9, 2, 1, 5, 1, &[(-1, -1, -1)]), // 3: 9 Mar (+1 year)
    (16, 2, 1, 2, 2, &[(-1, -1, -1)]), // 4: 16 Mar (+1 year)
    (23, 2, 1, 5, 1, &[(-1, -1, -1)]), // 5: 23 Mar (+1 year)
    (30, 2, 1, 5, 1, &[(-1, -1, -1)]), // 6: 30 Mar (+1 year)
    (6, 3, 1, 5, 1, &[(-1, -1, -1)]), // 7: 6 Apr (+1 year)
    (13, 3, 1, 5, 1, &[(-1, -1, -1)]), // 8: 13 Apr (+1 year)
    (20, 3, 1, 5, 1, &[(-1, -1, -1)]), // 9: 20 Apr (+1 year)
    (27, 3, 1, 5, 1, &[(-1, -1, -1)]), // 10: 27 Apr (+1 year)
    (4, 4, 1, 5, 1, &[(-1, -1, -1)]), // 11: 4 May (+1 year)
    (11, 4, 1, 5, 1, &[(-1, -1, -1)]), // 12: 11 May (+1 year)
    (18, 4, 1, 5, 1, &[(-1, -1, -1)]), // 13: 18 May (+1 year)
];

/// The Polish First Division's list of its 16 clubs (a pointer to 16 dwords, PolFirst::create_table's calloc; sorted by
/// PolFirst::set_predicted_positions).
pub(crate) const POL_FIRST_CLUB_LIST: usize = 0xee;

/// The Polish First Division as a nation division: no bench written, the Polish discipline rule, two stages (the second
/// group and the final stage); PolFirst::set_up_rules and PolFirst::create_table; pol_first.cpp (0xa78598) with the
/// boxes of the rules, the table, the fixtures, the order and the statistics.
pub(crate) const POL_FIRST_DIVISION: NationDivision = NationDivision {
    vtable: 0x96e360,
    bench: None,
    discipline: discipline_rule::POLAND,
    stages: 2,
    set_up_rules: 0x7c9690,
    create_table: 0x7c9450,
    source_file: 0xa78598,
    box_lines: [0x52, 0x59, 0x60, 0x69, 0x70],
};

/// The seeding slots of the 16 clubs (by last season's place, the promoted clubs after the 12 that stayed): the first
/// eight slots are the first group's table, the other eight the second group's.
pub(crate) const POL_FIRST_SEEDS: [u8; 16] = [1, 4, 5, 8, 9, 12, 13, 16, 2, 3, 6, 7, 10, 11, 14, 15];

/// The row block of a Polish group's results carried into the final stage: the overall, home and away won, drawn and
/// lost counts and goals (the played counts start again; the points are halved, `carry_halved_row`).
pub(crate) const POLISH_CARRIED_BYTES: [usize; 9] = [league_table_row::WON, league_table_row::HOME_WON, league_table_row::AWAY_WON,
    league_table_row::DRAWN, league_table_row::HOME_DRAWN, league_table_row::AWAY_DRAWN, league_table_row::LOST, league_table_row::HOME_LOST, league_table_row::AWAY_LOST];

pub(crate) const POLISH_CARRIED_WORDS: [usize; 6] = [league_table_row::GOALS_FOR, league_table_row::HOME_GOALS_FOR, league_table_row::AWAY_GOALS_FOR,
    league_table_row::GOALS_AGAINST, league_table_row::HOME_GOALS_AGAINST, league_table_row::AWAY_GOALS_AGAINST];
