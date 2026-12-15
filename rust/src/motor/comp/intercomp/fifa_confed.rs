use super::*;

/// rule: the Confederations Cup has two groups (stages −1 and 0, ids 0x3e8 and 0x3e9) of three rounds on 29 July, 1 and
/// 4 August, with fixed matches; the knockout (stage 1) in single matches: semi-final on 6/8, third place on 8/8 and
/// final on 9/8 (venue 4); category 10; tie-break 0x383 in the semi-final and 0x83 after
/// Original: `FifaConfed::create_schedule` (0x58b560, fifa_confed.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fifa_confed_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    build_phase_table(League(this), confed_cup_phase(stage), rounds, extra, league, 0x9c7474)
}

/// Rule: opening the Football Association meeting screen of a club: parameter 0 = the club's index, 1 and 2 cleared.
///
/// `open_screen` (builder 0x58ad30, handler 0x58b0f0, single instance, leave 0x5a8f60 (the shared empty routine), no
/// exit); when it opens, parameter 0 = the club record's id (+0), parameters 1 and 2 = 0.
/// Original: `fa_meeting_open_screen` (0x58acd0, fifa_confed.cpp, cdecl).
pub(crate) unsafe extern "C" fn fa_meeting_open_screen(club: usize) {
    if exe::screenmanager_open_screen(G_SCREEN_MANAGER, 0x58ad30usize, 0x58b0f0usize, 1, 0x5a8f60usize, 0) != 0 {
        covered!("tel34_5 open fa meeting");
        set_screen_param(0, read_usize(club));
        set_screen_param(1, 0);
        set_screen_param(2, 0);
    }
}

/// Rule: the Football Association meeting screen: the club's manager in the title, the explanation, the two requests
/// to choose from (the chosen one highlighted) and Cancel and Confirm.
///
/// A local `Text` (`Text::Text`, 0); the club = parameter 0 in the club table; no manager (`club::MANAGER`): the Text
/// destroyed and nothing else. The chosen request = parameter 1 (byte); parameter 2 read and not used. The club's
/// background (`background_set_club_picture`, 0, 0); the title: the manager's name (500 bytes) in the club's kit
/// colours; the subtitle "Meet with the Football Association"; the rows = 0x195 / font 3's height (signed, a byte);
/// a 7-column area (weights 2,20,2,10,2,4,3) from (0x6e,0x8c) to (0x30c,0x221) where the explanation ("Specify the
/// details of requests from the Football Association:", translated) is wrapped (`Text::set_string`,
/// `Text::draw_wrapped`, font 3, from line 0); then a 2-column area (weights 2,17) over the same rectangle and, from the
/// line after the explanation + 2, the requests 1 and 2 (`get_fa_request_option_text` 0x6a9e20, 2000 bytes) as buttons
/// in column 1 (id 100, value the request), in the highlight colour [0xaebdec] when chosen, otherwise [0xae317e];
/// the first button's item goes to parameter 2. The menu bar (4, 0); a 2-column area (weights 3/1) in the kit's second
/// colour with "Cancel" (id 4) and "Confirm" (id 5); the Text destroyed.
/// Original: `fa_meeting_screen_draw` (0x58ad30, fifa_confed.cpp, cdecl).
pub(crate) unsafe extern "C" fn fa_meeting_screen_draw() {
    type DrawWrapped = unsafe extern "thiscall" fn(*mut usize, u32, u32, u32, *mut i32, u32, u32, u32, u32) -> u32;
    type RequestText = unsafe extern "thiscall" fn(usize, u32, usize, u32);
    let weights_explanation: [u8; 7] = [2, 0x14, 2, 0xa, 2, 4, 3];
    let weights_requests: [u8; 2] = [2, 0x11];
    let weights_buttons: [u8; 2] = [3, 1];
    let mut text = [0usize; 8];
    let mut name = [0u8; 500];
    // the wrapped text's line counter (zeroed again by the original just before the wrap)
    let mut line: i32 = 0;
    exe::new_text(text.as_mut_ptr(), 0usize);
    let club = club_at(get_screen_param(0) as i32 as isize);
    let manager = club.manager().addr();
    if manager == 0 {
        exe::drop_text(text.as_mut_ptr());
        return;
    }
    covered!("tel34_5 fa meeting");
    let chosen = get_screen_param(1) as u8;
    get_screen_param(2);
    exe::background_set_club_picture(club, 0, 0);
    let (mut fore, mut back) = (0u32, 0u32);
    exe::database_get_club_kit_colours(club, 1, &mut fore, &mut back);
    exe::database_format_staff_name(manager, name.as_mut_ptr() as usize, 0x1f4, 1);
    exe::screenmanager_add_screen_title(G_SCREEN_MANAGER, back, fore, name.as_ptr() as usize);
    tel34_lang_text(0x9c7450); // "Meet with the Football Association"
    exe::screenmanager_add_screen_subtitle(G_SCREEN_MANAGER, JOB_TEXT, 1);
    let rows = 0x195i32.wrapping_div(exe::font_get_height(3)) as u8 as u32;
    let explanation = tel26_add_area(current_human_display(), [0x6e, 0x8c, 0x30c, 0x221, 7, weights_explanation.as_ptr() as u32, rows, 0, 2, 0, u32::MAX]);
    tel34_lang_text(0x9c740c); // "  Specify the details of requests from the Football Association:"
    exe::text_set_string(text.as_mut_ptr() as usize, JOB_TEXT as *const u8);
    let wrap: DrawWrapped = core::mem::transmute(FN_TEXT_DRAW_WRAPPED);
    wrap(text.as_mut_ptr(), explanation, 0x6e, 0x30c, &mut line, 3, job_colour(JOB_COLOUR_3184), 0, 0);
    let requests = tel26_add_area(current_human_display(), [0x6e, 0x8c, 0x30c, 0x221, 2, weights_requests.as_ptr() as u32, rows, 0, 1, 0, u32::MAX]);
    line = line.wrapping_add(2);
    let request_text: RequestText = core::mem::transmute(FN_GET_FA_REQUEST_OPTION_TEXT);
    for request in 1u8..=2 {
        request_text(read_usize(0xb67a44), request as u32, JOB_TEXT, 0x7d0);
        let colour = if chosen == request { job_colour(JOB_COLOUR_BDEC) } else { job_colour(JOB_COLOUR_317E) };
        let item = tel26_area_button([requests, 1, line as u32, 1, 0, 1, 3, colour, JOB_TEXT as u32, 0x64, request as i8 as i32 as u32]);
        if request == 1 {
            set_screen_param(2, item as u16 as i16 as isize as usize);
        }
        line = line.wrapping_add(1);
    }
    exe::menubar_build(4, 0);
    let buttons = tel26_add_area(current_human_display(), [0x64, 0x22b, 0x316, 0x24e, 2, weights_buttons.as_ptr() as u32, 1, 0, 1, back, u32::MAX]);
    tel34_lang_text(0x98a1a0); // "Cancel"
    tel26_area_button([buttons, 0, 0, 0x30, job_colour(JOB_COLOUR_317E), 0xc, 3, job_colour(JOB_COLOUR_3184), JOB_TEXT as u32, 4, 0]);
    tel34_lang_text(0x98a198); // "Confirm"
    tel26_area_button([buttons, 1, 0, 0x30, job_colour(JOB_COLOUR_317E), 0xc, 3, job_colour(JOB_COLOUR_3184), JOB_TEXT as u32, 5, 0]);
    exe::drop_text(text.as_mut_ptr());
}

/// Rule: on the FA meeting screen a request button picks that request (the two buttons recoloured, the screen
/// redrawn); Confirm sends the chosen request to the FA and closes; Cancel closes; other widgets go to the menu bar.
///
/// The club = parameter 0 in the club table, the chosen request = parameter 1 (parameter 2 read and not used). With
/// the dialog flag (0xb77c84) set: the pending command argument cleared and -9. Id 100: the button's value (0 for -1),
/// parameter 2 = the first button's item; value 1: the first button in the highlight colour [0xaebdec] and the second in
/// [0xae317e]; value 2: the other way round (`ScreenManager::set_widget_text_colour`); any value: parameter 1 = it,
/// `ScreenManager::redraw_screen` (0, 0), 0. Id 5: with a chosen request, `MANAGER_MANAGER::handle_fa_request`
/// (0x6a9e60, club, request); -9. Id 4: -9.
/// Original: `fa_meeting_screen_handle_event` (0x58b0f0, fifa_confed.cpp, cdecl).
pub(crate) unsafe extern "C" fn fa_meeting_screen_handle_event(raw: u32) -> i32 {
    let club = club_at(get_screen_param(0) as i32 as isize);
    let chosen = get_screen_param(1);
    get_screen_param(2);
    if read_u32(TEL34_SCREEN_DIALOG_FLAG) != 0 {
        write_u32(G_PENDING_COMMAND_ARG, 0);
        return -9;
    }
    let item = raw as i16;
    match tel26_item_id(item) {
        100 => {
            covered!("tel34_5 fa meeting pick");
            let value = tel26_item_value(item);
            let first = get_screen_param(2) as u32;
            let colour = |widget: u32, c: usize| exe::screenmanager_set_widget_text_colour(G_SCREEN_MANAGER, widget, job_colour(c));
            match value {
                1 => {
                    colour(first, JOB_COLOUR_BDEC);
                    colour(first.wrapping_add(1), JOB_COLOUR_317E);
                }
                2 => {
                    colour(first, JOB_COLOUR_317E);
                    colour(first.wrapping_add(1), JOB_COLOUR_BDEC);
                }
                _ => {}
            }
            set_screen_param(1, value as usize);
            exe::screenmanager_redraw_screen(G_SCREEN_MANAGER, 0, 0);
            0
        }
        5 => {
            if chosen != 0 {
                covered!("tel34_5 fa meeting confirm");
                exe::manager_manager_handle_fa_request(read_usize(0xb67a44), club, chosen as u32);
            }
            -9
        }
        4 => -9,
        _ => {
            let r = exe::menubar_handle_command(raw);
            if r != 0 { r } else { exe::menubar_handle_object_link(raw) }
        }
    }
}

/// Comparer for `fa_meeting_open_screen`.
pub(crate) unsafe extern "C" fn compare_fa_meeting_open_screen(club: usize) {
    // simplification: opening a screen does not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(usize)>(IDX_FA_MEETING_OPEN_SCREEN)(club)
}

/// Comparer for `fa_meeting_screen_draw`: the FA meeting screen side by side over the display list.
pub(crate) unsafe extern "C" fn compare_fa_meeting_screen_draw() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_FA_MEETING_SCREEN_DRAW);
    compare_by_display_list_with("FA meeting screen (fa_meeting_screen_draw)", &[], || o(), || fa_meeting_screen_draw());
}

/// Comparer for `fa_meeting_screen_handle_event`.
pub(crate) unsafe extern "C" fn compare_fa_meeting_screen_handle_event(raw: u32) -> i32 {
    // simplification: the redraw (network), the FA request and the menu bar commands do not run twice; proven in Rust
    // mode
    original_fn::<unsafe extern "C" fn(u32) -> i32>(IDX_FA_MEETING_SCREEN_HANDLE_EVENT)(raw)
}

/// rule: the Confederations Cup groups are single round robin, 3/1 points, tiebreak codes 4, 1 and 2, two qualifiers per
/// group, national teams, category 10, 7 substitutes and 3 changes; the draw date is 20 February of the cup year
/// (weekday 5).
///
/// Writes `FIFA_CONFED_RULE_FIELDS` (the win at `+0xc2`; `.league_flags()` = 0x28), then, unlike its sisters, the
/// stage −1 round table first (virtual +0x3c: push 0; push &+0x3a; push &+0xa9; push −1 -> thiscall, ret 0x10) into
/// `.round_dates()`, and after it Date::Date(0x14, 1, year, 5) (0x549f70) into `.next_draw_day()` with
/// `.next_draw_year_offset()` 0. Returns 1. No SEH frame.
/// Original: `FifaConfed::set_up_rules` (0x58bdb0, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fifa_confed_set_up_rules(this: usize) -> u32 {
    let this = League(this);
    let league = this;
    covered!("cqz_2 confederations cup rules");
    let win = 3; // cqz2: the win in the Confederations Cup groups
    goldcup_write_rule_fields(this.addr(), &FIFA_CONFED_RULE_FIELDS, win);
    let table: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let t = table(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0);
    league.set_round_dates(t);
    let day = 0x14; // cqz2: the day of the Confederations Cup draw date
    let word = competition_date_word(league, day, 1, 0, 5);
    league.set_next_draw_year_offset(0);
    league.set_next_draw_day(word as i16);
    1
}

/// Comparer for `fifa_confed_set_up_rules` (original only, then the plan).
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIFA_CONFED_SET_UP_RULES);
    check_set_up_rules("fifa_confed_set_up_rules", this, &FIFA_CONFED_RULE_FIELDS, (0x14, 1, 0, 5), 0, || o(this))
}

/// The Confederations Cup at career creation.
///
/// League::League (`exe::new_league`, mov ecx -> thiscall, ret 0); vtable 0x96a270, the record (`league::COMPETITION`),
/// `club_sides` 4, no upper or lower division (−1), the edition (`confed_cup_edition` of the game's year), discipline
/// rule 0 and importance 0xf. If the saved state loads (`exe::league_load_from_temp_file(this, 1)`: push 1; mov ecx ->
/// thiscall, ret 4; nonzero), returns this.
///
/// Otherwise: inactive, the main stage (0xff), `current_stage` −1, 2 stages and the stage vector (`exe::crt_malloc(8)`:
/// push; add esp -> cdecl, unchecked); then, unlike its sisters, the statistics before the rules: operator new
/// (`exe::crt_operator_new(0x5ce)`) and Comp_Stats::Comp_Stats (`exe::new_comp_stats(new, this)`: push this; mov ecx,
/// new -> thiscall, ret 4) into `comp_stats`; null: the error box of line 0x53 of fifa_confed.cpp and no rules;
/// otherwise the rules FifaConfed::set_up_rules (0x58bdb0, thiscall, ret 0; its return value is not read). The rules set
/// `league_flags` (0x28). Returns this.
/// Original: `FifaConfed::FifaConfed` (0x58b310, fifa_confed.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fifa_confed(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let league = this;
    exe::new_league(league);
    write_u32(this.addr(), 0x96a270);
    write_u32(this.addr() + league::COMPETITION, record as u32);
    league.set_club_sides(4);
    this.set_upper_division_id(-1);
    this.set_lower_division_id((0xffff_ffff) as usize);
    let edition = confed_cup_edition(year as i16); // cqz3: the Confederations Cup in an odd year after 2001
    league.set_year(edition);
    league.set_discipline_rule(0);
    league.set_importance(0xf);
    if exe::league_load_from_temp_file(league, 1) != 0 {
        return this.addr();
    }
    covered!("cqz_3 confederations cup");
    this.set_active((0) as usize);
    league.set_stage_index(stage_index::MAIN);
    this.set_current_stage((0xffff_ffff) as usize);
    this.set_stage_count((2) as usize);
    this.set_stages((exe::crt_malloc(8) as u32) as usize);
    let p = exe::crt_operator_new(0x5ce);
    let e = if p != 0 { exe::new_comp_stats(p, league) } else { 0 };
    this.set_comp_stats((e as u32) as usize);
    if e == 0 {
        show_error_at(0x9c7474, 0x53);
    } else {
        let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_FIFACONFED_SET_UP_RULES);
        set_up_rules(this.addr());
    }
    this.addr()
}

/// Comparer for `construct_fifa_confed` (original only, then the plan).
pub(crate) unsafe extern "thiscall" fn compare_construct_fifa_confed(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_FIFA_CONFED);
    compare_nations_tournament_ctor("construct_fifa_confed", League(this), record, 0x96a270, confed_cup_edition(year as i16), || o(this, year, record))
}

/// rule: on the draw day of the Confederations Cup (20 February of the cup year: day 0x14 of month 1) the nations are selected and drawn
/// into two groups, the first gets its table and fixtures and the second its stage (`nations_tournament_day`)
/// Original: `FifaConfed::update_for_date` (0x58c4b0, fifa_confed.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn fifa_confed_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    covered!("cqz_5 confederations cup day");
    nations_tournament_day(League(this), today, full, &FIFA_CONFED_DAY)
}

/// Comparer for `fifa_confed_update_for_date` (original only, then the plan on the draw day).
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_FIFA_CONFED_UPDATE_FOR_DATE);
    compare_nations_tournament_day("fifa_confed_update_for_date", League(this), today, full, &FIFA_CONFED_DAY, || o(this, today, full))
}

/// The Confederations Cup edition: from `start`, one year more while the year is even or is 2001 (an odd year other
/// than 2001: in a 2001 game, 2003).
pub(crate) fn confed_cup_edition(start: i16) -> i16 {
    let mut year = start;
    while (year as i32) % 2 == 0 || year == 0x7d1 {
        year = year.wrapping_add(1);
    }
    year
}

/// The screen manager's flag at +0x3834 (0xb77c84) that the dialog handlers check first: set, the handler clears the
/// pending command argument [`G_PENDING_COMMAND_ARG`] and closes (a network game's answer) [inference].
pub(crate) const TEL34_SCREEN_DIALOG_FLAG: usize = 0xb77c84;

/// The rule fields of the Confederations Cup (offset, width, value), in the original's write order: like the European
/// Championship without the stage id, and `.league_flags()` 0x28.
pub(crate) const FIFA_CONFED_RULE_FIELDS: [(usize, u8, u32); 15] = [(0xc2, 1, 3), (0x4a, 1, 3), (0x43, 1, 2), (0xc7, 1, 2), (0xbe, 1, 2), (0x3c, 2, 1), (0xc3, 1, 1),
    (0xc4, 1, 0xa), (0xc5, 1, 4), (0xc6, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 0), (0x49, 1, 7), (0xd9, 2, 0x28)];

/// The Confederations Cup day: like the Olympic one (the date test even without `full`, the draw only without it); the
/// selection of the nations (FifaConfed::select_teams 0x58c6b0), the first group's table (FifaConfed::create_group_table
/// 0x58bcb0) and the second group's stage (FifaConfed::create_group_stage 0x58c100, no argument); the boxes of lines
/// 0x32b, 0x332 and 0x339 of fifa_confed.cpp; the count +0xf2 zeroed as a dword.
pub(crate) const FIFA_CONFED_DAY: NationsDayPlan = NationsDayPlan { light_day_first: false, draw_needs_light_day: true, draw: 0x58c6b0, group_table: 0x58bcb0,
    file: 0x9c7474, rows: [0x32b, 0x332, 0x339], group_stage: 0x58c100, group_stages: None, count_as_dword: true };

/// Destroys the Confederations Cup: the national tournaments' body (`drop_stats_league` with the vtable 0x96a270: the
/// table, the round dates, every stage up to the current one and the stage vector, the statistics, then
/// League::~League).
/// Original: `FifaConfed::~FifaConfed` (0x58b4a0, fifa_confed.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fifa_confed(this: usize) {
    covered!("cx06_1 confederations cup destroyed");
    drop_stats_league(this, 0x96a270); // the Confederations Cup vtable
}

/// The scalar deleting destructor of the Confederations Cup: `FifaConfed::~FifaConfed` and, with bit 0 of `flags`, the
/// object (`delete_through`).
/// Original: `FifaConfed::scalar_deleting_destructor` (0x58b480, fifa_confed.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fifa_confed(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x58b4a0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fifa_confed(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FIFA_CONFED)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fifa_confed(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FIFA_CONFED)(this, flags)
}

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
    let this = League(this);
    let l = this;
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(0x9c7474, 0x2b3); // fifa_confed.cpp
        return 0;
    }
    for k in 0..4 {
        write_usize(teams + 4 * k, read_usize(read_usize(this.addr() + 0xee) + 4 * (2 * k + 1)));
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = schedule(this.addr(), 0, &mut rounds, &mut id, 0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        covered!("cx06_7 confed group b");
        construct(p, this.addr(), 4, teams, 1, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, 0, id as u16 as u32,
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
        let create_knockout_stage: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_FIFACONFED_CREATE_KNOCKOUT_STAGE); // FifaConfed::create_knockout_stage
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

/// A random club (`exe::utils_random` over the clubs that are not national teams, `G_CLUB_COUNT` − 2 ×
/// `G_NATION_COUNT`), the stand-in when a Confederations Cup place has no team.
pub(crate) unsafe fn confed_random_club() -> usize {
    club_at(exe::utils_random(read_i32(G_CLUB_COUNT).wrapping_sub(read_i32(G_NATION_COUNT).wrapping_mul(2))) as isize).addr()
}

/// Runs the original and the copy from the same random generator state (the copy without counting its draws) and tells
/// whether the generator ends in the same state; the generator is left as the original left it.
pub(crate) unsafe fn confed_side_by_side_rng<R>(original: impl FnOnce() -> R, copy: impl FnOnce() -> R) -> (R, R, bool) {
    let before = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    // 0x4afd80 re-sorts the competition history (unstable qsort): the copy starts from the original's input
    let history = crate::comparison::MemorySnapshot::read(&[comp_history_region()]);
    let r = original();
    let after = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let history_after = crate::comparison::MemorySnapshot::read(&[comp_history_region()]);
    before.write_back();
    history.write_back();
    let c = crate::rng::pause_trace(|| crate::rng::without_counting(copy));
    let same = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS) == after;
    after.write_back();
    history_after.write_back();
    (r, c, same)
}

/// The 4 semi-finalists of the Confederations Cup, crossed: A runner-up, B winner, A winner, B runner-up (A is the
/// cup's own table, B the table of `.stages()`[0]).
pub(crate) unsafe fn confed_semi_finalists(this: League) -> [usize; 4] {
    let a = |row: usize| read_usize(this.table() + row * league_table_row::SIZE);
    let b = |row: usize| read_usize(League(read_usize(this.stages())).table() + row * league_table_row::SIZE);
    [a(1), b(0), a(0), b(1)]
}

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

/// The big nations a continental place falls back on, in order: Brazil, Italy, Spain, Argentina, the United States,
/// Australia, France and Germany.
pub(crate) const CONFED_FALLBACK_NATIONS: [usize; 8] = [KEY_NATION_BRAZIL, KEY_NATION_ITALY, KEY_NATION_SPAIN, KEY_NATION_ARGENTINA,
    KEY_NATION_UNITED_STATES, KEY_NATION_AUSTRALIA, KEY_NATION_FRANCE, KEY_NATION_GERMANY];

/// The CONCACAF nations the North American place is drawn from: the United States, Canada, Mexico and Jamaica.
pub(crate) const CONFED_CONCACAF_NATIONS: [usize; 4] = [KEY_NATION_UNITED_STATES, KEY_NATION_CANADA, KEY_NATION_MEXICO, KEY_NATION_JAMAICA];

/// The predicted final positions of the 8 Confederations Cup nations, by reputation.
pub(crate) const CONFED_PREDICTED_POSITIONS: [u32; 8] = [1, 2, 3, 4, 5, 5, 5, 5];
