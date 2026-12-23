use super::*;

/// Opens the coach report request screen for `player` from `coach`'s profile (the coach's club, `staff::CLUB_JOB`).
///
/// Nothing without a player, a coach or his club. The screen opens (`ScreenManager::open_screen` with
/// `FN_COACH_REPORT_REQUEST_DRAW` and `FN_COACH_REPORT_REQUEST_HANDLE_ACTION`, single instance, the empty 0x5a8f60
/// as the leave function); with no candidate (`coach_report_candidates`) nothing more. Parameter 0 = the player's
/// id, 1 = the bit of the coach among the candidates (the last match; 0 when he is not one), 2 = the id of the club
/// or, for a B team (`club_get_linked_b_team` without the senior flag), of its senior side.
/// Original: `coach_open_report_request_screen` (0x48bc00, coach.cpp, cdecl).
pub(crate) unsafe extern "C" fn coach_open_report_request_screen(player: usize, coach: usize) {
    let coach = Staff(coach);
    if player == 0 || coach.is_null() {
        return;
    }
    let mut club = coach.club_job().addr();
    if club == 0 {
        return;
    }
    if exe::screenmanager_open_screen(G_SCREEN_MANAGER, FN_COACH_REPORT_REQUEST_DRAW, FN_COACH_REPORT_REQUEST_HANDLE_ACTION, 1, FN_SHARED_NOOP_RET0_5A8F60, 0) == 0 {
        return;
    }
    let (n, list) = coach_report_candidates(club, player);
    if n == 0 {
        return;
    }
    covered!("tel30_9 coach report screen opened");
    let mut mask: u32 = 0;
    for (k, &c) in list.iter().take(n as usize).enumerate() {
        if c == coach.addr() {
            mask = 1 << k;
        }
    }
    exe::screenmanager_set_screen_param(G_SCREEN_MANAGER, 0, read_usize(player), 0);
    exe::screenmanager_set_screen_param(G_SCREEN_MANAGER, 1, mask as usize, 0);
    let mut senior = 0u32;
    let linked = exe::club_get_linked_b_team(club, &mut senior, 1);
    if linked != 0 && senior == 0 {
        club = linked;
    }
    exe::screenmanager_set_screen_param(G_SCREEN_MANAGER, 2, read_usize(club), 0);
}

/// Builds the coach report request screen.
///
/// Parameter 1 holds the chosen coaches' bits. The training picture (`background_set_section_picture(6, 0)`); the
/// title is the player's name (`database_format_staff_name`, style 1) in the club's kit colours (kit 1, background
/// then foreground); the subtitle "Request Coach Report"; a "Select All" button (0x2a3, 0x82)-(0x30c, 0x96), id 4.
/// With a single candidate (`coach_report_candidates`) a text area (0x6e, 0x8c)-(0x30c, 0x221) asks "Ask <coach> to
/// file a report on <player> ?" (0x186 / font_get_height(3) rows, pale grey); otherwise an area
/// (0x6e, 0x9b)-(0x30c, 0x221) (columns [2, 0x14, 2, 0xa, 2, 4, 3]) takes the wrapped question with a link on the
/// player's name (0x7d7), and a second one (columns [2, 0x11, 0xa]) from two rows below it one row per candidate: his
/// name (column 1) and his club job (`database_get_job_name(job, 0, 1, 0)`, column 2), buttons with id 1 and his bit
/// as value, yellow when chosen, grey otherwise. Then the menu bar (`menubar_build(4, 0)`) and an area
/// (0x64, 0x22b)-(0x316, 0x24e) (columns [3, 1], one row, the kit background): "Cancel" (id 2) and "Confirm" (id 3, a
/// plain text with no coach chosen). The colour words are passed zero-extended.
/// Original: `coach_report_request_draw` (0x48bd20, coach.cpp, cdecl).
pub(crate) unsafe extern "C" fn coach_report_request_draw() {
    let mut text = [0usize; 2];
    exe::new_text(text.as_mut_ptr(), 0usize);
    let mut row: i32 = 0;
    let player = coach_report_player();
    let chosen = get_screen_param(1) as u32;
    let club = coach_report_club();
    let (n, list) = coach_report_candidates(club, player);
    background_set_section_picture(6, 0);
    let (mut foreground, mut background) = (0u32, 0u32);
    exe::database_get_club_kit_colours(club, 1, &mut foreground, &mut background);
    let mut name = [0u8; 500];
    exe::database_format_staff_name(player, name.as_mut_ptr() as usize, 0x1f4, 1);
    exe::screenmanager_add_screen_title(G_SCREEN_MANAGER, background & 0xffff, foreground & 0xffff, name.as_ptr() as usize);
    let langlib: unsafe extern "C" fn(usize, usize, ...) -> usize = core::mem::transmute(FN_LANGLIB_SPRINTF);
    langlib(JOB_TEXT, COACH_REPORT_TITLE);
    exe::screenmanager_add_screen_subtitle(G_SCREEN_MANAGER, JOB_TEXT, 1);
    langlib(JOB_TEXT, COACH_REPORT_SELECT_ALL);
    let (grey, pale, yellow) = (read_u16(G_GUI_COLOUR_GREY) as u32, read_u16(G_GUI_COLOUR_PALE_GREY) as u32, read_u16(G_GUI_COLOUR_YELLOW) as u32);
    tel26_add_button([0x2a3, 0x82, 0x30c, 0x96, 0x30, grey, 0xc, 1, pale, JOB_TEXT as u32, COACH_REPORT_ITEM_SELECT_ALL as u32, 0]);
    let rows = (0x186 / exe::font_get_height(3)) as u8;
    if n == 1 {
        covered!("tel30_9 coach report: a single coach");
        let mut coach_name = [0u8; 0x96];
        exe::database_format_staff_name(list[0], coach_name.as_mut_ptr() as usize, 0x96, 1);
        exe::database_format_staff_name(player, name.as_mut_ptr() as usize, 0x96, 1);
        langlib(JOB_TEXT, COACH_REPORT_ASK_ONE, coach_name.as_ptr(), name.as_ptr());
        tel26_text_area([0x6e, 0x8c, 0x30c, 0x221, 2, 0, rows as i8 as i32 as u32, 3, pale, JOB_TEXT as u32, 0]);
    } else {
        let question: [u8; 7] = [2, 0x14, 2, 0xa, 2, 4, 3];
        let coaches: [u8; 3] = [2, 0x11, 0xa];
        let intro = tel26_add_area(current_human_display(), [0x6e, 0x9b, 0x30c, 0x221, 7, question.as_ptr() as u32, rows as u32, 0, 2, 0, 0xffff_ffff]);
        langlib(JOB_TEXT, COACH_REPORT_ASK_WHICH, name.as_ptr());
        exe::text_set_string(text.as_mut_ptr() as usize, JOB_TEXT as *const u8);
        exe::text_add_link(text.as_mut_ptr() as usize, name.as_ptr(), 0x7d7, player);
        exe::text_draw_wrapped(text.as_mut_ptr() as usize, intro, 0x6e, 0x30c, &mut row, 3, pale, 0, 0);
        let area = tel26_add_area(current_human_display(), [0x6e, 0x9b, 0x30c, 0x221, 3, coaches.as_ptr() as u32, rows as u32, 0, 1, 0, 0xffff_ffff]);
        row += 2;
        let mut bit: u32 = 1;
        for &c in list.iter().take(n.max(0) as usize) {
            // the original writes each coach's name over the player's, in the same buffer
            exe::database_format_staff_name(c, name.as_mut_ptr() as usize, 0x96, 1);
            let colour = if bit & chosen != 0 { yellow } else { grey };
            tel26_area_button([area, 1, row as u32, 1, 0, 1, 3, colour, name.as_ptr() as u32, COACH_REPORT_ITEM_COACH as u32, bit]);
            let job = exe::database_get_job_name(read_u8(c + staff::JOB_FOR_CLUB) as u32, 0, 1, core::ptr::null_mut());
            tel26_area_button([area, 2, row as u32, 1, 0, 1, 3, colour, job as u32, COACH_REPORT_ITEM_COACH as u32, bit]);
            row += 1;
            bit <<= 1;
        }
    }
    exe::menubar_build(4, 0);
    let footer: [u8; 2] = [3, 1];
    let bar = tel26_add_area(current_human_display(), [0x64, 0x22b, 0x316, 0x24e, 2, footer.as_ptr() as u32, 1, 0, 1, background, 0xffff_ffff]);
    langlib(JOB_TEXT, COACH_REPORT_CANCEL);
    tel26_area_button([bar, 0, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, COACH_REPORT_ITEM_CANCEL as u32, 0]);
    langlib(JOB_TEXT, COACH_REPORT_CONFIRM);
    if chosen != 0 {
        tel26_area_button([bar, 1, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, COACH_REPORT_ITEM_CONFIRM as u32, 0]);
    } else {
        tel26_area_text([bar, 1, 0, 0x30, grey, 0x2c, 3, pale, JOB_TEXT as u32]);
    }
    exe::drop_text(text.as_mut_ptr());
}

/// Answers a click on the coach report request screen.
///
/// Parameters 0 (the player), 1 (the chosen coaches' bits) and 2 (the club) are read. In a network game the pending
/// command argument is cleared and -9 returned. A coach (id 1) flips its bit (the item's value) in parameter 1 and
/// "Select All" (id 4) sets the bits of all the candidates (`coach_report_candidates`), both returning -11 (redraw);
/// Confirm (id 3) asks each chosen candidate for the report (`coach_post_report_news(coach, player)` on 0xadadf4) and
/// returns -9, Cancel (id 2) -9; any other item goes to the menu bar (`menubar_handle_command`, then
/// `menubar_handle_object_link` when it returns 0).
/// Original: `coach_report_request_handle_action` (0x48c290, coach.cpp, cdecl).
pub(crate) unsafe extern "C" fn coach_report_request_handle_action(item: u32) -> i32 {
    let player = coach_report_player();
    let chosen = get_screen_param(1) as u32;
    let club = coach_report_club();
    if read_u32(COACH_REPORT_NETWORK_GAME) != 0 {
        write_u32(G_PENDING_COMMAND_ARG, 0);
        return -9;
    }
    let id = tel26_item_id(item as i16);
    if id == COACH_REPORT_ITEM_COACH {
        set_screen_param(1, (tel26_item_value(item as i16) ^ chosen) as usize);
        return -11;
    }
    if id == COACH_REPORT_ITEM_SELECT_ALL {
        let (n, _) = coach_report_candidates(club, player);
        let mut all: u32 = 0;
        for k in 0..n.max(0) {
            all |= 1 << k;
        }
        set_screen_param(1, all as usize);
        return -11;
    }
    if id == COACH_REPORT_ITEM_CONFIRM {
        covered!("tel30_9 coach reports requested");
        let (n, list) = coach_report_candidates(club, player);
        let mut bit: u32 = 1;
        for &c in list.iter().take(n.max(0) as usize) {
            if chosen & bit != 0 {
                exe::coach_post_report_news(COACH_REPORTS, c, player);
            }
            bit <<= 1;
        }
        return -9;
    }
    if id == COACH_REPORT_ITEM_CANCEL {
        return -9;
    }
    let r = exe::menubar_handle_command(item);
    if r != 0 {
        return r;
    }
    exe::menubar_handle_object_link(item)
}

/// Comparer for `coach_open_report_request_screen`.
pub(crate) unsafe extern "C" fn compare_coach_open_report_request_screen(player: usize, coach: usize) {
    let coach = Staff(coach);
    original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_COACH_OPEN_REPORT_REQUEST_SCREEN)(player, coach.addr());
    let node = current_screen_node(G_SCREEN_MANAGER);
    if player == 0 || coach.is_null() || node == 0 || read_usize(node) != FN_COACH_REPORT_REQUEST_DRAW || get_screen_param(0) != read_usize(player) {
        return;
    }
    let club = coach.club_job().addr();
    let (n, list) = coach_report_candidates(club, player);
    let mut mask: usize = 0;
    for (k, &c) in list.iter().take(n.max(0) as usize).enumerate() {
        if c == coach.addr() {
            mask = 1 << k;
        }
    }
    let got = get_screen_param(1);
    SCOREBOARD.record(got == mask, || format!("coach_open_report_request_screen (Request Coach Report): coach bits original={:#x} rust={:#x}", got, mask));
}

/// Comparer for `coach_report_request_draw`: through the display list (`compare_by_display_list_with`), plus the
/// screen's picture path.
pub(crate) unsafe extern "C" fn compare_coach_report_request_draw() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_COACH_REPORT_REQUEST_DRAW);
    let mut extra = Vec::new();
    let node = current_screen_node(G_SCREEN_MANAGER);
    if node != 0 {
        extra.push((node + screen_node_fields::PICTURE, screen_node_fields::PICTURE_SIZE));
    }
    compare_by_display_list_with("coach_report_request_draw (Request Coach Report)", &extra, || o(), || coach_report_request_draw());
}

/// Comparer for `coach_report_request_handle_action`: a coach, Select All and Cancel side by side over the parameters
/// and the answer (`compare_resposta`); Confirm (the reports go out as news), the menu bar and a network game the
/// original only.
pub(crate) unsafe extern "C" fn compare_coach_report_request_handle_action(item: u32) -> i32 {
    let id = tel26_item_id(item as i16);
    let stays = read_u32(COACH_REPORT_NETWORK_GAME) == 0
        && (id == COACH_REPORT_ITEM_COACH || id == COACH_REPORT_ITEM_SELECT_ALL || id == COACH_REPORT_ITEM_CANCEL);
    compare_resposta("coach_report_request_handle_action (Request Coach Report)", item, original_fn(IDX_COACH_REPORT_REQUEST_HANDLE_ACTION), coach_report_request_handle_action, !stays)
}

/// The coaches a club can ask for a report on `player`: its manager (+0xd3) and its five coaches (+0x19f), each when
/// present, with a non-player record (`staff::NON_PLAYER`) and not the player himself; returns the count and the list.
pub(crate) unsafe fn coach_report_candidates(club: usize, player: usize) -> (i8, [usize; 6]) {
    let club = Club(club);
    let (mut n, mut list) = (0i8, [0usize; 6]);
    for at in core::iter::once(club.addr() + club::ASSISTANT_MANAGER).chain((0..5).map(|k| club.addr() + club::COACHES + k * 4)) {
        let c = Staff(read_usize(at));
        if !c.is_null() && c.non_player().addr() != 0 && c.addr() != player {
            list[n as usize] = c.addr();
            n += 1;
        }
    }
    (n, list)
}

/// The player (parameter 0, a staff id) and the club (parameter 2, a club id) of the screen.
pub(crate) unsafe fn coach_report_player() -> usize {
    read_usize(G_STAFF_TABLE).wrapping_add(get_screen_param(0).wrapping_mul(staff::SIZE))
}

pub(crate) unsafe fn coach_report_club() -> usize {
    read_usize(G_CLUB_TABLE).wrapping_add(get_screen_param(2).wrapping_mul(club::SIZE))
}

/// The screen's build and input functions (passed to `ScreenManager::open_screen`) and the coach report owner
/// (0xadadf4, ecx of `coach_post_report_news`).
pub(crate) const FN_COACH_REPORT_REQUEST_DRAW: usize = 0x48bd20;

pub(crate) const FN_COACH_REPORT_REQUEST_HANDLE_ACTION: usize = 0x48c290;

pub(crate) const COACH_REPORTS: usize = 0xadadf4;

/// The texts "Request Coach Report", "Select All", "  Ask <%s - Coach Name...> to file a report on <%s - Player
/// name...> ?" and "  Specify the coach you want to file a report on <%s - Player name...>:".
pub(crate) const COACH_REPORT_TITLE: usize = 0x99b4d4;

pub(crate) const COACH_REPORT_SELECT_ALL: usize = 0x99b4c8;

pub(crate) const COACH_REPORT_ASK_ONE: usize = 0x99b460;

pub(crate) const COACH_REPORT_ASK_WHICH: usize = 0x99b408;

/// The item ids: a coach (its value is its bit), Cancel, Confirm, Select All.
pub(crate) const COACH_REPORT_ITEM_COACH: u16 = 1;

pub(crate) const COACH_REPORT_ITEM_CANCEL: u16 = 2;

pub(crate) const COACH_REPORT_ITEM_CONFIRM: u16 = 3;

pub(crate) const COACH_REPORT_ITEM_SELECT_ALL: u16 = 4;

/// "Cancel" and "Confirm" (0x98a1a0, 0x98a198).
pub(crate) const COACH_REPORT_CANCEL: usize = 0x98a1a0;

pub(crate) const COACH_REPORT_CONFIRM: usize = 0x98a198;

/// u32: the game is a network game.
pub(crate) const COACH_REPORT_NETWORK_GAME: usize = 0xb77c84;

/// rule: a player's career stage for a coach's report: 4 (veteran) past 115% of his position's age limit (33 for a
/// goalkeeper, 31 for a defender or defensive midfielder, 29 for a midfielder or attacking midfielder, 28 otherwise) or
/// past 34; 1 under 18; 2 under 24; 16 (established) with international caps or a reputation above 6000; 8 otherwise
///
/// `this.get_player_career_stage(player)`: no player or no player sheet (`staff::PLAYER`): 0. The age (`staff::AGE`,
/// signed byte) against the limit × 1.15 (`rdata::F64_1_15`; the limit by the sheet's 20s: `player_sheet::GOALKEEPER`,
/// then `DEFENDER` or `DEFENSIVE_MIDFIELDER`, then `MIDFIELDER` or `ATTACKING_MIDFIELDER`), then the bands; the caps are
/// `staff::INT_APPS`, the reputation `player_sheet::CURRENT_REPUTATION` (signed). Only `al`; `this` is not read.
/// Original: `coach_get_player_career_stage` (0x48af30, coach.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn coach_get_player_career_stage(_this: usize, player: usize) -> u8 {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() {
        return 0;
    }
    covered!("rx08b_1 career stage");
    let sheet = player.player();
    let best = |k: usize| read_i8(sheet.addr() + k) == 20;
    let limit: i32 = if best(player_sheet::GOALKEEPER) {
        0x21
    } else if best(player_sheet::DEFENDER) || best(player_sheet::DEFENSIVE_MIDFIELDER) {
        0x1f
    } else if best(player_sheet::MIDFIELDER) || best(player_sheet::ATTACKING_MIDFIELDER) {
        0x1d
    } else {
        0x1c
    };
    let age = (player.age() as i8) as i32;
    if limit as f64 * read_f64(rdata::F64_1_15) < age as f64 || age > 0x22 {
        4
    } else if age < 0x12 {
        1
    } else if age < 0x18 {
        2
    } else if player.int_apps() != 0 || sheet.current_reputation() > 0x1770 {
        0x10
    } else {
        8
    }
}

/// rule: how many days a coach needs with a player at the club to judge him: none for a star (current ability above
/// 160, or potential above 160 with current above 100); a player on loan at a club, 5, 10 or 15 by the coach's ability
/// (above 140, above 80, the rest); a youth player (contract type 5), 0 to 9 days; otherwise 30 plus 0 to 34 plus that
/// base
///
/// `this.get_assessment_days(coach, player)`: no coach or no non-player sheet (`staff::NON_PLAYER`): the coach.cpp box
/// of line 0xabc and 180; no player or no player sheet: the box of line 0xac1 and 180. The base by the coach's
/// `non_player::CURRENT_ABILITY` (signed word). On loan (`exe::contract_manager_get_loan_contract`) with a contract at a
/// club (`database_club_of_contract`): the base. Otherwise the "random" part is (coach id + player id) mod 10 for a
/// youth contract (`exe::contract_manager_get_contract`, kept in `G_CONTRACT_LOOKUP_RESULT`, its type & 0x3f = 5) and
/// mod 35 otherwise (signed). `this` is not read.
/// Original: `coach_get_assessment_days` (0x48ba10, coach.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn coach_get_assessment_days(_this: usize, coach: usize, player: usize) -> i32 {
    let (coach, player) = (Staff(coach), Staff(player));
    if coach.is_null() || coach.non_player().is_null() {
        show_error_at(COACH_CPP, 0xabc);
        return 0xb4;
    }
    if player.is_null() || player.player().is_null() {
        show_error_at(COACH_CPP, 0xac1);
        return 0xb4;
    }
    covered!("rx08b_1 assessment days");
    let sheet = player.player();
    let ability = sheet.current_ability();
    if ability > 0xa0 || (sheet.potential_ability() > 0xa0 && ability > 0x64) {
        return 0;
    }
    let coach_ability = read_i16(coach.non_player().addr() + non_player::CURRENT_ABILITY);
    let base = if coach_ability > 0x8c { 5 } else if coach_ability <= 0x50 { 0xf } else { 10 }; // rx08b_1: the base by the coach's ability
    let manager = read_usize(G_CONTRACT_MANAGER);
    if exe::contract_manager_get_loan_contract(manager, player) != 0 && database_club_of_contract(player) != 0 {
        return base;
    }
    let ids = read_i32(coach.addr()).wrapping_add(read_i32(player.addr()));
    let contract = Contract(exe::contract_manager_get_contract(manager, player));
    write_usize(G_CONTRACT_LOOKUP_RESULT, contract.addr());
    if !contract.is_null() && contract.contract_type() & 0x3f == 5 {
        return ids.wrapping_rem(10);
    }
    ids.wrapping_rem(0x23) + base + 0x1e
}

/// rule: a coach's verdict on a player, two flag words: the current one by his score in his role (8 a star for the
/// club, 4 good enough, 0x200 nearly, 2 squad player, 1 not good enough) and the potential one for players up to 24
/// (8, 4, 0x100, 2 or 1 by the time at the club and the age; 0x10 past 24); then softened for a reserve player with a
/// resilient coach, a player left out, a player in form, a small squad; with marks for not knowing him yet (0x10 and
/// 0x20), transfer listed (0x40), not a player at the club (0x80), on loan or youth (0x40) and versatile (0x80)
///
/// `this.assess_player(coach, player, verdict, potential)`: both words zero. Days needed (`coach_get_assessment_days`)
/// against the days since the player joined (`exe::date_days_since` from `G_CURRENT_DATE`): fewer, verdict | 0x10 and
/// potential | 0x20. The coach's club (`staff::CLUB_JOB`); none: the coach.cpp box of line 0x8bd. The player's contract
/// with his club (`database_club_of_contract`, `exe::contract_manager_get_contract_for_club`); none: nothing more. The
/// target lies between `player_search_get_club_target_rating` of the coach's club, at least 1750, and the same with the
/// club's target reputation (`update_club_target_reputation` on the shortlist manager), the nearer to the second the more
/// ambitious the coach (ambition / 40 + 0.25 of it; truncated). The current score: two draws of 500 apart plus
/// `lineup_slot_score` in `COACH_ROLE_NOW`; the potential (`coach_potential_score`, under 24; 0 otherwise);
/// `coach_squad_status_bars`;
/// `coach_standing_cuts`. Verdict: `coach_band` with 0x200, else 2 above 0.8 × target and 1 below. Potential: past 24
/// the word is 0x10 (it drops the 0x20); otherwise `coach_band` with 0x100, else above 0.8 × target 2 when he has been
/// 710 days or more at the club or is 20 or older and 0x100 otherwise, and below it 2 for under 1050 days under 20 or
/// under 710 days under 23, 1 otherwise. Then the softening (`coach_soften_verdicts`).
/// Original: `coach_assess_player` (0x48aff0, coach.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn coach_assess_player(this: usize, coach: usize, player: usize, verdict: usize, potential: usize) {
    let (coach, player) = (Staff(coach), Staff(player));
    write_u16(verdict, 0);
    write_u16(potential, 0);
    let needed = coach_get_assessment_days(this, coach.addr(), player.addr());
    let days = exe::date_days_since(G_CURRENT_DATE, player.date_joined_club() as u32 , player.date_joined_club_leap_year() as u32);
    if days < needed {
        write_u8(verdict, read_u8(verdict) | 0x10);
        write_u8(potential, read_u8(potential) | 0x20);
    }
    let club = coach.club_job().addr();
    if club == 0 {
        show_error_at(COACH_CPP, 0x8bd);
        return;
    }
    let at_club = database_club_of_contract(player);
    let sheet = player.player().addr();
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, at_club));
    if contract.is_null() {
        return;
    }
    covered!("rx08b_1 player assessed");
    let byte = |k: usize| read_u8(sheet + k);
    let age = player.age() as i8;
    let build = [player_sheet::WORK_RATE, player_sheet::TEAMWORK, player_sheet::STRENGTH, player_sheet::STAMINA, player_sheet::JUMPING]
        .iter().fold(0u8, |s, &k| s.wrapping_add(byte(k))) as i8;
    let pace = byte(player_sheet::PLAYER_PACE).wrapping_add(byte(player_sheet::ACCELERATION)) as i8;
    let least = player_search_get_club_target_rating(club, core::ptr::null_mut(), core::ptr::null()).max(0x6d6);
    let shortlists = read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER);
    let forced = update_club_target_reputation(shortlists, club);
    let hoped = player_search_get_club_target_rating(club, core::ptr::null_mut(), &forced as *const i32 as *const i16);
    let share = coach.ambition() as f64 * read_f64(rdata::F64_0_025) + read_f64(rdata::F64_0_25);
    let target = ftol(hoped as f64 * share + (read_f64(rdata::F64_1) - share) * least as f64);
    let draw = random(500) - random(500);
    let mut now = draw + lineup_slot_score(player.addr(), sheet, 0, 0, COACH_ROLE_NOW, 0, 0, coach.addr(), -1, 0, 0, 0, 0, 0, 0);
    let mut potential_score = if age < 0x18 { coach_potential_score(coach, player, sheet, now, (age, pace, build)) } else { 0 };
    let status = (contract.squad_status() >> 4) as i8;
    coach_squad_status_bars(status, target, &mut now, &mut potential_score);
    if sheet != 0 {
        coach_standing_cuts(coach, player, sheet, target, &mut now);
    }
    let t = target as f64;
    let current = coach_band(now, t, 0x200).unwrap_or(if now as f64 > t * read_f64(rdata::F64_0_8) { 2 } else { 1 }); // rx08b_1: the current verdict
    write_u8(verdict, read_u8(verdict) | current as u8);
    write_u8(verdict + 1, read_u8(verdict + 1) | (current >> 8) as u8);
    if age > 0x18 {
        write_u16(potential, 0x10);
    } else {
        let joined = days;
        let bit = coach_band(potential_score, t, 0x100).unwrap_or_else(|| {
            if potential_score as f64 > t * read_f64(rdata::F64_0_8) {
                if joined >= 0x2c6 || age >= 0x14 { 2 } else { 0x100 }
            } else if (joined < 0x41a && age < 0x14) || (joined < 0x2c6 && age < 0x17) {
                2
            } else {
                1
            }
        });
        write_u8(potential, read_u8(potential) | bit as u8);
        write_u8(potential + 1, read_u8(potential + 1) | (bit >> 8) as u8);
    }
    coach_soften_verdicts(coach, player, sheet, contract, club, (verdict, potential));
}

/// rule: a coach's report on a player goes to the coach's club as a news item: who, how settled the player is (1
/// after 1000 days with loyalty above 10, 4 after (21 − adaptability) × 5 + 90 days, 2 before), his career stage, the
/// two verdicts, his traits, strengths and weaknesses, positions, age, his club's reputation and whether he has a
/// future transfer, is absent without leave or has a staff role
///
/// `this.post_report_news(coach, player)`: nothing without the coach, his club (`staff::CLUB_JOB`), the player or the
/// player's club. The days since the player joined (`exe::date_days_since` from `G_CURRENT_DATE`), his
/// `staff::LOYALTY` and `staff::ADAPTABILITY` (signed); `coach_get_player_career_stage`; `coach_assess_player` (the two
/// words); `exe::player_search_assess_player_traits(player, coach, ..)` (two words). A news item 0x1391
/// (`exe::new_newsitem`) with the slots (`exe::newsitem_set_slot`): 0 the coach's id, 1..3 the ids (+0x33) of his
/// name records, 4 the player's id, 5..7 his name records, 8 how settled, 9 the stage, 10 and 11 the verdict words,
/// 12 and 13 the trait words (all signed), 14 and 15 the strengths and weaknesses for the coach's club
/// (`staff_get_player_strength_flags`, `staff_get_player_weakness_flags`), 16 the position mask
/// (`exe::formation_get_position_mask`, signed word), 17 the age, 18 the player's club's reputation (signed word), 19
/// the coach's club's id, 20 a future transfer (`exe::transfer_manager_get_future_transfer`), 21 absent without leave
/// (`exe::awol_is_player_awol`, its `al`), 22 a non-player sheet; sent to the coach's club's manager
/// (`exe::news_send_to_club_manager`).
/// Original: `coach_post_report_news` (0x487c70, coach.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn coach_post_report_news(this: usize, coach: usize, player: usize) {
    let (coach, player) = (Staff(coach), Staff(player));
    if coach.is_null() || coach.club_job().is_null() || player.is_null() || player.club_job().is_null() {
        return;
    }
    covered!("rx08b_1 coach report posted");
    let days = exe::date_days_since(G_CURRENT_DATE, player.date_joined_club() as u32 , player.date_joined_club_leap_year() as u32);
    let settle_days = (0x15 - player.adaptability() as i32) * 5 + 0x5a;
    let settled: i8 = if days > 0x3e8 && player.loyalty() > 10 { 1 } else if days >= settle_days { 4 } else { 2 }; // rx08b_1: how settled
    let stage = coach_get_player_career_stage(this, player.addr()) as i8;
    let (mut verdict, mut potential, mut traits) = (0u16, 0u16, [0i16; 2]);
    coach_assess_player(this, coach.addr(), player.addr(), &mut verdict as *mut u16 as usize, &mut potential as *mut u16 as usize);
    exe::player_search_assess_player_traits(player, coach, traits.as_mut_ptr(), traits.as_mut_ptr().add(1));
    let mut news = [0u32; 0x3a]; // the local news item (0xe0 bytes in the original)
    let n = news.as_mut_ptr() as usize;
    exe::new_newsitem(n, COACH_REPORT_NEWS, 0);
    let name_id = |s: Staff, field: usize| read_u32(read_usize(s.addr() + field) + names::ID); // the name record's id
    let club = coach.club_job().addr();
    let sheet = player.player().addr();
    let slots = [read_u32(coach.addr()), name_id(coach, staff::FIRST_NAME), name_id(coach, staff::SECOND_NAME), name_id(coach, staff::COMMON_NAME),
        read_u32(player.addr()), name_id(player, staff::FIRST_NAME), name_id(player, staff::SECOND_NAME), name_id(player, staff::COMMON_NAME),
        settled as i32 as u32, stage as i32 as u32, verdict as i16 as i32 as u32, potential as i16 as i32 as u32, traits[0] as i32 as u32, traits[1] as i32 as u32,
        staff_get_player_strength_flags(player.addr(), club),
        staff_get_player_weakness_flags(player.addr(), club),
        exe::formation_get_position_mask(sheet) as i16 as i32 as u32,
        (player.age() as i8) as i32 as u32,
        read_i16(player.club_job().addr() + club::REPUTATION) as i32 as u32,
        read_u32(club),
        (exe::transfer_manager_get_future_transfer(read_usize(G_TRANSFER_MANAGER), player, 0) != 0) as u32,
        (exe::awol_is_player_awol(read_usize(G_AWOL), player, 0) != 0) as u32,
        !player.non_player().is_null() as u32];
    for (k, v) in slots.into_iter().enumerate() {
        exe::newsitem_set_slot(n, k as i8, v);
    }
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// Comparer for `coach_get_player_career_stage`: side by side on the answer (`al`).
pub(crate) unsafe extern "thiscall" fn compare_coach_get_player_career_stage(this: usize, player: usize) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_COACH_GET_PLAYER_CAREER_STAGE)(this, player);
    let r = coach_get_player_career_stage(this, player);
    SCOREBOARD.record(o == r, || format!("coach_get_player_career_stage (coach report): original {} rust {}", o, r));
    o
}

/// Comparer for `coach_get_assessment_days`: side by side on the answer and on the contract lookup it leaves; a
/// missing coach or player runs only the original (the box).
pub(crate) unsafe extern "thiscall" fn compare_coach_get_assessment_days(this: usize, coach: usize, player: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> i32>(IDX_COACH_GET_ASSESSMENT_DAYS);
    if coach == 0 || player == 0 || Staff(coach).non_player().is_null() || Staff(player).player().is_null() {
        return o(this, coach, player);
    }
    let (a, b, same, mo, mr) = crate::comparison::side_by_side(&[(G_CONTRACT_LOOKUP_RESULT, 4)], || o(this, coach, player), || coach_get_assessment_days(this, coach, player));
    SCOREBOARD.record(same && a == b, || format!("coach_get_assessment_days (coach report): original {} rust {} {:?}", a, b, first_differences(&mo, &mr)));
    a
}

/// Comparer for `coach_assess_player`: side by side on the two verdict words, the contract lookup and the random
/// generator (the copy's draws not counted).
pub(crate) unsafe extern "thiscall" fn compare_coach_assess_player(this: usize, coach: usize, player: usize, verdict: usize, potential: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize)>(IDX_COACH_ASSESS_PLAYER);
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    regions.extend([(verdict, 2), (potential, 2), (G_CONTRACT_LOOKUP_RESULT, 4)]);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, coach, player, verdict, potential),
        || crate::rng::without_counting(|| coach_assess_player(this, coach, player, verdict, potential)));
    SCOREBOARD.record(same, || format!("coach_assess_player (coach report, player {}): {:?}", read_i32(player), first_differences(&mo, &mr)));
}

/// Comparer for `coach_post_report_news`: it sends a news item (it cannot run twice), so only the original runs; its
/// parts are compared by their own comparers and the item by playing comparing.
pub(crate) unsafe extern "thiscall" fn compare_coach_post_report_news(this: usize, coach: usize, player: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_COACH_POST_REPORT_NEWS)(this, coach, player);
}

/// Writes the headline or the body of a coach's report on a player (news item 0x1391, `coach_post_report_news`).
///
/// `this.write_coach_report_news_text(news, body, out)` (`this` = `COACH_REPORTS`, not read) reads the slots
/// (`CoachReport`); the player's position name (`exe::write_position_name` of slot 16) is overwritten by his
/// description (`exe::write_player_description`, with the strengths of slot 14 and that gender), whose gender the
/// sentences use; the coach's and the player's names, full and short (0xc8 bytes each).
/// - Headline (`write_coach_report_headline`): "<coach> files his report on <player>".
/// - Body: the traits paragraph (`player_search_write_traits_report_text`, 0x7bdee0: the noticed strengths, the
///   noticed weaknesses only for a regen, the club's reputation, the age, the short names). Then the sentence into the
///   game's text buffer: outside language 9 a developer's in-joke (`developer_joke`); otherwise, absent without leave,
///   "<coach> reminds you that <player> is not reporting for training" (language 0 through the C runtime's sprintf);
///   otherwise the verdict sentence (`CoachReport::report_sentence`). The text is the sentence, followed after a
///   blank line by the traits paragraph when there is one and it fits (`CoachReport::traits_fit`). Links: the player
///   (0x7d7, full then short) and the coach (0x7d7) when their names still match, then the coach's club (0x7d5) always.
///
/// The original leaves the last call's answer in eax; its only caller (`NewsItem::write_text`) ignores it: 1.
/// Defects of the original: the alternative wordings by `CoachReport::variant` reach only the players with ids 0 and 1;
/// two sentences are written and then overwritten at once; one test (`settled_in_young`) is always true; a settled-in
/// player with no career stage gets no sentence and the body repeats what the text buffer held.
/// Original: `write_coach_report_news_text` (0x487f60, coach.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_coach_report_news_text(_this: usize, news: usize, body: u32, out: usize) -> u32 {
    let r = CoachReport::read(news);
    let mut t = CoachReportTexts { coach: [0; 0xc8], player: [0; 0xc8], coach_short: [0; 0xc8], player_short: [0; 0xc8], position: [0; 0xc8],
        position_gender: 0, club: r.club };
    let g = exe::write_position_name(r.positions, t.position.as_mut_ptr() as usize, 0xc8, 1);
    let g = exe::write_player_description(r.player, r.positions, r.strengths, t.position.as_mut_ptr() as usize, 0xc8, g as u32, 1);
    t.position_gender = g as i8 as i32;
    CoachReport::format_name(&r.coach_names, r.coach, &mut t.coach, 1);
    CoachReport::format_name(&r.player_names, r.player, &mut t.player, 1);
    CoachReport::format_name(&r.coach_names, r.coach, &mut t.coach_short, 5);
    CoachReport::format_name(&r.player_names, r.player, &mut t.player_short, 5);
    if body == 0 {
        covered!("r7_04_1 report headline");
        write_coach_report_headline(&r, out);
        return 1;
    }
    covered!("r7_04_1 report body");
    let mut traits = [0u8; 0x3e8];
    let weaknesses = if r.player_is_regen() { r.noticed_weaknesses } else { 0 };
    // player_search_write_traits_report_text (0x7bdee0)
    exe::player_search_write_traits_report_text(r.noticed_strengths, weaknesses, r.reputation, r.age as u32, traits.as_mut_ptr() as usize, t.coach_short.as_ptr() as usize, t.player_short.as_ptr() as usize);
    if exe::langlib_get_language() == 9 || !t.developer_joke(r.player) {
        if r.awol {
            covered!("r7_04_1 absent without leave");
            if exe::langlib_get_language() == 0 {
                story_crt!(NEWS_TEXT_BUFFER, 0x99a7e0, t.coach.as_ptr(), t.player.as_ptr()); // "%s reminds you that %s is not reporting ..."
            } else {
                t.names_line(0x99a6f4); // "<coach> reminds you that <player> is not reporting for training ..."
            }
        } else {
            r.report_sentence(&t);
        }
    }
    let mut text = [0u8; 0x1388];
    if traits[0] != 0 && r.traits_fit() {
        covered!("r7_04_1 traits paragraph");
        story_crt!(text.as_mut_ptr(), 0x991948, NEWS_TEXT_BUFFER, traits.as_ptr()); // "%s\n\n%s"
    } else {
        story_crt!(text.as_mut_ptr(), 0x991944, NEWS_TEXT_BUFFER); // "%s"
    }
    exe::text_set_string(out, text.as_ptr());
    if let Some(p) = CoachReport::still_named(&r.player_names, r.player) {
        exe::text_add_link(out, t.player.as_ptr(), 0x7d7, p);
        exe::text_add_link(out, t.player_short.as_ptr(), 0x7d7, p);
    }
    if let Some(p) = CoachReport::still_named(&r.coach_names, r.coach) {
        exe::text_add_link(out, t.coach.as_ptr(), 0x7d7, p); // r7_04_1: the coach's links
        exe::text_add_link(out, t.coach_short.as_ptr(), 0x7d7, p);
    }
    exe::text_add_link(out, r.club.name_addr() as *const u8, 0x7d5, r.club);
    1
}

/// Comparer for `write_coach_report_news_text` (`compare_text_writer`: the text, the links and the generator).
pub(crate) unsafe extern "thiscall" fn compare_write_coach_report_news_text(this: usize, news: usize, body: u32, out: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize) -> u32>(IDX_WRITE_COACH_REPORT_NEWS_TEXT);
    let mut ro = 0;
    compare_text_writer(out, || ro = o(this, news, body, out), |t| {
        write_coach_report_news_text(this, news, body, t);
    }, || format!("write_coach_report_news_text(body {}, player {})", body, exe::newsitem_get_slot(news, 4) as i32));
    ro
}

/// The young player's potential score (under 24): a fresh score in his potential role (`COACH_ROLE_POTENTIAL`) with
/// its own two draws, cut for a weak current score (below 3250: × 0.9; below 5000 past 19: × 0.95), scaled by pace and
/// acceleration below 24 (× (sum / 48 + 0.5)) and by the build below 50 (× (build / 100 + 0.5)), then raised for the
/// strongest builds (above 75 with pace above 30: × 1.2; above 65 or 50 with pace above 24: × 1.1 or × 1.05); each
/// step truncated.
pub(crate) unsafe fn coach_potential_score(coach: Staff, player: Staff, sheet: usize, now: i32, (age, pace, build): (i8, i8, i8)) -> i32 {
    let draw = random(500) - random(500);
    let mut potential = draw + lineup_slot_score(player.addr(), sheet, 0, 0, COACH_ROLE_POTENTIAL, 0, 0, coach.addr(), -1, 0, 0, 0, 0, 0, 0);
    let scale = |v: i32, k: f64| ftol(v as f64 * k);
    if now < 0xcb2 {
        potential = scale(potential, read_f64(rdata::F64_0_9));
    } else if now < 0x1388 && age > 0x13 {
        potential = scale(potential, read_f64(rdata::F64_0_95));
    }
    if pace < 0x18 {
        potential = scale(potential, pace as f64 * read_f64(COACH_PACE_WEIGHT) + read_f64(rdata::F64_0_5));
    }
    if build < 0x32 {
        potential = scale(potential, build as f64 * read_f64(rdata::F64_0_01) + read_f64(rdata::F64_0_5));
    }
    if build > 0x4b && pace > 0x1e {
        potential = scale(potential, read_f64(rdata::F64_1_2));
    } else if build > 0x41 && pace > 0x18 {
        potential = scale(potential, read_f64(rdata::F64_1_1));
    } else if build > 0x32 && pace > 0x18 {
        potential = scale(potential, read_f64(rdata::F64_1_05));
    }
    potential
}

/// The scores against the level the coach's club looks for (`target`), by the player's squad status at the club
/// (high nibble of `contract::SQUAD_STATUS`): 1 measures against 1.2 × target, 2 and 3 against the target, 4 and 5 the
/// current score against 0.8 × target and the potential against the target; a score below its bar is raised by 10%
/// (truncated). Other statuses leave them.
pub(crate) unsafe fn coach_squad_status_bars(status: i8, target: i32, now: &mut i32, potential: &mut i32) {
    let t = target as f64;
    let (bar_now, bar_potential) = match status {
        1 => (t * read_f64(rdata::F64_1_2), t * read_f64(rdata::F64_1_2)),
        2 | 3 => (t, t),
        4 | 5 => (t * read_f64(rdata::F64_0_8), t),
        _ => return,
    };
    if (*now as f64) < bar_now {
        *now = ftol(*now as f64 * read_f64(rdata::F64_1_1));
    }
    if (*potential as f64) < bar_potential {
        *potential = ftol(*potential as f64 * read_f64(rdata::F64_1_1));
    }
}

/// The current score's cuts for the player's standing: a reputation above 6250 needs 1.2 × target (× 1.05 below
/// it); a coach better than the player (ability above (player id mod 40) + 80) judges a current ability above 145
/// below 0.9 × target with × 1.15, and otherwise one above 125 below 0.8 × target with × 1.1 (truncated).
pub(crate) unsafe fn coach_standing_cuts(coach: Staff, player: Staff, sheet: usize, target: i32, now: &mut i32) {
    let sheet = PlayerSheet(sheet);
    let t = target as f64;
    if sheet.current_reputation() > 0x186a && (*now as f64) < t * read_f64(rdata::F64_1_2) {
        *now = ftol(*now as f64 * read_f64(rdata::F64_1_05));
    }
    let ability = sheet.current_ability();
    let better_coach = || {
        let np = coach.non_player().addr();
        np != 0 && read_i16(np + non_player::CURRENT_ABILITY) as i32 > read_i32(player.addr()).wrapping_rem(0x28) + 0x50
    };
    if ability > 0x91 && better_coach() && (*now as f64) < t * read_f64(rdata::F64_0_9) {
        *now = ftol(*now as f64 * read_f64(rdata::F64_1_15));
        return;
    }
    if ability > 0x7d && better_coach() && (*now as f64) < t * read_f64(rdata::F64_0_8) {
        *now = ftol(*now as f64 * read_f64(rdata::F64_1_1));
    }
}

/// The verdict bit of a score against the target: 8 above 1.2 × target, 4 above it, `close` above 0.9 × target, and
/// for the rest `None` (the callers split it).
pub(crate) unsafe fn coach_band(score: i32, target: f64, close: u16) -> Option<u16> {
    let s = score as f64;
    if s > target * read_f64(rdata::F64_1_2) {
        Some(8)
    } else if s > target {
        Some(4)
    } else if s > target * read_f64(rdata::F64_0_9) {
        Some(close)
    } else {
        None
    }
}

/// The verdicts softened after the bands, in the original's order:
/// - squad status 3 with a coach of pressure or determination below 10, or status 1 or 2: a "1" verdict becomes 2
///   (status 1 and 2: the current one also gets 0x100 with a coach of determination and pressure above 10), and a "1"
///   potential becomes 2 (status 3 only under that coach);
/// - left out of more than one match (`contract::MATCHES_LEFT_OUT`): both "1" become 2;
/// - in form: the player's average rating over his last appearances (`exe::playerstats_get_stat` of `G_PLAYER_STATS`,
///   kind 6, 0x11, 6.5) against the league's (the stats' +0x10 / +0x18, 6.8 when there are none), with more than two
///   appearances (kind 6, 1, kept as an f32): more than 0.5 above, verdict 1 → 0x200 or 2 → 4, potential 1 → 0x100 or
///   2 → 4; more than 0.25 above, both "1" become 2;
/// - with more than five appearances and the contract's +0x3e below 3, or left out of more than two matches: a
///   rating above 7 turns a "1" or "2" verdict into 0x20; otherwise a "1" verdict becomes 0x102 with a coach of
///   determination above 10 and pressure above 15, 0x20 with determination and pressure below 10 and 6, 2 otherwise;
/// - transfer listed (`staff_is_transfer_listed`): verdict | 0x40; not a player at the club (`staff::JOB_FOR_CLUB` other
///   than 11): verdict | 0x80;
/// - on loan, or a youth contract (`exe::contract_manager_get_contract` type & 0x3f = 5, kept in
///   `G_CONTRACT_LOOKUP_RESULT`): potential | 0x40; the eleven position ratings (goalkeeper to free role, not wing back)
///   summing above 95: potential | 0x80;
/// - a squad of fewer than 15 (`database_count_club_squad` of the coach's club): both "1" become 2.
pub(crate) unsafe fn coach_soften_verdicts(coach: Staff, player: Staff, sheet: usize, contract: Contract, club: usize, (verdict, potential): (usize, usize)) {
    let pressure = coach.pressure();
    let determination = coach.determination();
    match (contract.squad_status() >> 4) as i8 {
        3 => {
            if pressure < 10 || determination < 10 {
                coach_demote(verdict, 1, 2);
                coach_demote(potential, 1, 2);
            }
        }
        1 | 2 => {
            if read_u16(verdict) & 1 != 0 {
                coach_demote(verdict, 1, 2);
                if determination > 10 && pressure > 10 {
                    write_u16(verdict, read_u16(verdict) | 0x100);
                }
            }
            coach_demote(potential, 1, 2);
        }
        _ => {}
    }
    if (contract.matches_left_out() as i8) > 1 {
        coach_demote(verdict, 1, 2);
        coach_demote(potential, 1, 2);
    }
    let stats = read_usize(G_PLAYER_STATS);
    let appearances = exe::playerstats_get_stat(stats, sheet, 6, 1, 6.5) as f32;
    let rating = exe::playerstats_get_stat(stats, sheet, 6, 0x11, 6.5);
    if appearances > read_f32(rdata::F32_2) {
        let norm = || {
            let games = read_f64(stats + player_stats_fields::RATED_COUNT); // the league's rated appearances
            if games != read_f64(rdata::F64_0) { read_f64(stats + player_stats_fields::RATING_SUM) / games } else { read_f64(rdata::F64_6_8) }
        };
        if norm() + read_f64(rdata::F64_0_5) < rating {
            covered!("rx08b_1 player in form");
            if read_u16(verdict) & 1 != 0 {
                coach_demote(verdict, 1, 0x200);
            } else {
                coach_demote(verdict, 2, 4);
            }
            if read_u16(potential) & 1 != 0 {
                coach_demote(potential, 1, 0x100);
            } else {
                coach_demote(potential, 2, 4);
            }
        } else if norm() + read_f64(rdata::F64_0_25) < rating {
            coach_demote(verdict, 1, 2);
            coach_demote(potential, 1, 2);
        }
    }
    let grumbles = contract.unhappy_flag(); // the contract's +0x3e (unhappiness) [inference]
    if (appearances > read_f32(rdata::F32_5) && grumbles < 3) || (contract.matches_left_out() as i8) > 2 {
        if rating > read_f64(rdata::F64_7) {
            if read_u16(verdict) & 1 != 0 {
                coach_demote(verdict, 1, 0x20);
            } else {
                coach_demote(verdict, 2, 0x20);
            }
        } else if determination > 10 && pressure > 0xf {
            coach_demote(verdict, 1, 0x102);
        } else if determination < 10 && pressure < 6 {
            coach_demote(verdict, 1, 0x20);
        } else {
            coach_demote(verdict, 1, 2);
        }
    }
    if staff_is_transfer_listed(player.addr(), 0) != 0 {
        write_u8(verdict, read_u8(verdict) | 0x40);
    }
    if player.job_for_club() != 0xb {
        write_u8(verdict, read_u8(verdict) | 0x80);
    }
    let manager = read_usize(G_CONTRACT_MANAGER);
    let loan_or_youth = exe::contract_manager_get_loan_contract(manager, player) != 0 || {
        let c = Contract(exe::contract_manager_get_contract(manager, player));
        write_usize(G_CONTRACT_LOOKUP_RESULT, c.addr());
        !c.is_null() && c.contract_type() & 0x3f == 5
    };
    if loan_or_youth {
        write_u8(potential, read_u8(potential) | 0x40);
    }
    let positions = (player_sheet::GOALKEEPER..=player_sheet::FREE_ROLE).filter(|&k| k != player_sheet::WING_BACK)
        .map(|k| read_i8(sheet + k) as i32).sum::<i32>();
    if positions > 0x5f {
        write_u8(potential, read_u8(potential) | 0x80);
    }
    if (database_count_club_squad(club, 0, 0) as i8) < 0xf {
        coach_demote(verdict, 1, 2);
        coach_demote(potential, 1, 2);
    }
}

/// The headline: "<coach> files his report on <player>" (both short names, in 0x190-byte buffers) through the game's
/// text buffer; the player's and then the coach's name link to them (0x7d7) when the names still match.
pub(crate) unsafe fn write_coach_report_headline(r: &CoachReport, out: usize) {
    let (mut coach, mut player) = ([0u8; 0x190], [0u8; 0x190]);
    CoachReport::format_name(&r.coach_names, r.coach, &mut coach, 5);
    CoachReport::format_name(&r.player_names, r.player, &mut player, 5);
    story_lang!(NEWS_TEXT_BUFFER, 0x9918e4, coach.as_ptr(), player.as_ptr()); // "<coach> files his report on <player>"
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if let Some(p) = CoachReport::still_named(&r.player_names, r.player) {
        exe::text_add_link(out, player.as_ptr(), 0x7d7, p);
    }
    if let Some(p) = CoachReport::still_named(&r.coach_names, r.coach) {
        exe::text_add_link(out, coach.as_ptr(), 0x7d7, p);
    }
}

/// When the verdict word has the bit `from`, takes it off and puts `to` on.
pub(crate) unsafe fn coach_demote(word: usize, from: u16, to: u16) {
    let v = read_u16(word);
    if v & from != 0 {
        write_u16(word, (v ^ from) | to);
    }
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\coach.cpp" (the error boxes).
pub(crate) const COACH_CPP: usize = 0x99b3e0;

/// The coach report news item.
pub(crate) const COACH_REPORT_NEWS: u32 = 0x1391;

/// The player's position roles scored for the report: as he plays now and as he could become.
pub(crate) const COACH_ROLE_NOW: u32 = 0x1e82;

pub(crate) const COACH_ROLE_POTENTIAL: u32 = 0x1f02;

/// f64 = 1/48 (no name in `rdata`): the weight of pace and acceleration in a young player's potential.
pub(crate) const COACH_PACE_WEIGHT: usize = 0x9689c8;

/// The slots of a coach report news item (0x1391), as `coach_post_report_news` writes them.
pub(crate) struct CoachReport {
    /// slots 0..3 and 4..7: the coach's and the player's ids and name ids (first, second, common).
    pub(crate) coach: i32,
    pub(crate) coach_names: [u32; 3],
    pub(crate) player: i32,
    pub(crate) player_names: [u32; 3],
    /// slots 8..11: `COACH_SETTLED_*`, `COACH_STAGE_*`, `COACH_VERDICT_*`, `COACH_POTENTIAL_*`.
    pub(crate) settled: u32,
    pub(crate) stage: u32,
    pub(crate) verdict: u32,
    pub(crate) potential: u32,
    /// slots 12 and 13: the strengths and weaknesses the coach noticed (`player_search_assess_player_traits`).
    pub(crate) noticed_strengths: u32,
    pub(crate) noticed_weaknesses: u32,
    /// slot 14: the player's strengths for the coach's club (`exe::write_player_description`); 15 is not read.
    pub(crate) strengths: u32,
    /// slot 16: the position mask; 17: the age (byte); 18: his club's reputation.
    pub(crate) positions: u32,
    pub(crate) age: u8,
    pub(crate) reputation: u32,
    /// slot 19 (signed word): the coach's club.
    pub(crate) club: Club,
    /// slots 20 and 21 (bytes): a future transfer is agreed; absent without leave. 22 is not read.
    pub(crate) future_transfer: bool,
    pub(crate) awol: bool,
}

impl CoachReport {
    pub(crate) unsafe fn read(news: usize) -> Self {
        let slot = |k: u32| exe::newsitem_get_slot(news, k);
        let names = |k: u32| [slot(k), slot(k + 1), slot(k + 2)];
        CoachReport { coach: slot(0) as i32, coach_names: names(1), player: slot(4) as i32, player_names: names(5), settled: slot(8),
            stage: slot(9), verdict: slot(10), potential: slot(11), noticed_strengths: slot(12), noticed_weaknesses: slot(13), strengths: slot(14),
            positions: slot(16), age: slot(17) as u8, reputation: slot(18), club: club_at(slot(19) as i16 as isize),
            future_transfer: slot(20) as u8 != 0, awol: slot(21) as u8 != 0 }
    }

    pub(crate) fn has_verdict(&self, bits: u32) -> bool {
        self.verdict & bits != 0
    }

    pub(crate) fn has_potential(&self, bits: u32) -> bool {
        self.potential & bits != 0
    }

    pub(crate) fn is_stage(&self, bits: u32) -> bool {
        self.stage & bits != 0
    }

    pub(crate) fn is_settled(&self, bits: u32) -> bool {
        self.settled & bits != 0
    }

    /// The original's choice among alternative wordings: `id % n + id` on the player's id, so the player with id 0
    /// gets the first wording, the one with id 1 the third, every other player the last, and the second is never
    /// chosen (DEFEITOS_DO_ORIGINAL).
    pub(crate) fn variant(&self, n: i32) -> i32 {
        (self.player % n).wrapping_add(self.player)
    }

    /// A name (`form` 1 full, 5 short) from three name ids into `buf`.
    pub(crate) unsafe fn format_name(names: &[u32; 3], id: i32, buf: &mut [u8], form: u32) {
        exe::database_format_name_from_ids(names[0], names[1], names[2], buf.as_mut_ptr(), buf.len() as u32, form, id as u32);
    }

    /// The person `id` still has these names (`exe::database_staff_matches_names`, no date).
    pub(crate) unsafe fn still_named(names: &[u32; 3], id: i32) -> Option<Staff> {
        let person = staff_at(id as isize);
        (exe::database_staff_matches_names(person, names[0], names[1], names[2], 0usize) != 0).then_some(person)
    }

    /// The player is a regen (`staff_state_status_flags::REGEN_MARK` of his 79-byte row).
    pub(crate) unsafe fn player_is_regen(&self) -> bool {
        let row = read_usize(G_STAFF_STATE_TABLE).wrapping_add((self.player as usize).wrapping_mul(staff_state::SIZE));
        read_u8(row + staff_state::STATUS_FLAGS) & staff_state_status_flags::REGEN_MARK != 0
    }

    /// The traits paragraph follows the sentence: neither verdict is "too soon", and the potential is good or great or
    /// the player good enough or a star.
    pub(crate) fn traits_fit(&self) -> bool {
        !self.has_potential(COACH_POTENTIAL_TOO_SOON)
            && !self.has_verdict(COACH_VERDICT_TOO_SOON) // r7_04_1: not too soon
            && (self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) || self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR))
    }
}

/// The verdict sentences, by the slots (into `NEWS_TEXT_BUFFER`; see `write_coach_report_news_text`).
impl CoachReport {
    /// The verdict sentence: a player on loan or on a youth contract first; otherwise by how settled he is (long
    /// serving, settling, settled in); with none of the three the original's fallback, the alien scout sentence.
    pub(crate) unsafe fn report_sentence(&self, t: &CoachReportTexts) {
        if self.has_potential(COACH_POTENTIAL_LOAN_OR_YOUTH) {
            self.loan_or_youth(t);
        } else if self.is_settled(COACH_SETTLED_LONG_SERVING) {
            self.long_serving(t);
        } else if self.is_settled(COACH_SETTLED_SETTLING) {
            self.settling(t);
        } else if self.is_settled(COACH_SETTLED_SETTLED) {
            self.settled_in(t);
        } else {
            t.names_line(0x991950); // "<coach> reckons <player> is an alien scout attempting to determine ..."
        }
    }

    /// A player on loan or on a youth contract: a low potential; under 24, "still a lot to learn" when not good enough
    /// and "very talented" otherwise; older, "no better than ours" when not good enough or a squad player, "talented" otherwise.
    pub(crate) unsafe fn loan_or_youth(&self, t: &CoachReportTexts) {
        if self.has_potential(COACH_POTENTIAL_LOW) {
            t.position_line(0x99a604); // "<coach> feels that <position> <player> lacks the quality to ..."
        } else if self.is_stage(COACH_STAGE_YOUTH | COACH_STAGE_YOUNG) {
            if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
                t.position_line(0x99a4e8); // "<coach> feels that <position> <player> still has a lot to learn, ..."
            } else {
                t.position_line(0x99a3f0); // "<coach> feels that <position> <player> is a very talented ..."
            }
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH | COACH_VERDICT_SQUAD_PLAYER) {
            t.position_line(0x99a304); // "<coach> feels that <position> <player> is no better than our ..."
        } else {
            t.position_line(0x99a21c); // "<coach> feels that <position> <player> is a talented individual ..."
        }
    }

    /// A player long at the club (over 1000 days, loyal), by his career stage.
    pub(crate) unsafe fn long_serving(&self, t: &CoachReportTexts) {
        if self.is_stage(COACH_STAGE_YOUTH) {
            self.long_serving_youth(t);
        } else if self.is_stage(COACH_STAGE_YOUNG) {
            self.long_serving_young(t);
        } else if self.is_stage(COACH_STAGE_VETERAN) {
            self.long_serving_veteran(t);
        } else if self.is_stage(COACH_STAGE_ESTABLISHED) {
            self.long_serving_established(t);
        } else {
            self.long_serving_other(t);
        }
    }

    /// Long serving, under 18: a low potential (transfer listed: by a future transfer; otherwise one of four wordings by
    /// `variant(4)`); squad player or better (overrated or not, by a future transfer); a great potential (a future
    /// transfer, or one of three by `variant(3)`); a future transfer; otherwise "will develop", after the "showing signs"
    /// sentence when `variant(2)` is 0 (written, then overwritten: the original's).
    pub(crate) unsafe fn long_serving_youth(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                if self.future_transfer {
                    t.position_line(0x99a114); // "<coach> does not believe that <position> <player> is good enough ..."
                } else {
                    t.position_line(0x99a00c); // "<coach> does not believe that <position> <player> is good enough ..."
                }
            } else {
                match self.variant(4) {
                    0 => t.position_line(0x999b48), // "In his report <coach> indicated that he does not believe that ..."
                    1 => t.position_line(0x999c8c), // "<coach> has indicated in his report that young <position> <player> ..."
                    2 => {
                        // "<coach> believes that young <position> <player> has had enough time to prove himself, and that ..."
                        let words = [PositionGender, PositionGender, ClubShortGender, ClubShortGender, CoachName, PositionText, PlayerName,
                            ClubShortName];
                        t.say(0x999de8, &words);
                    }
                    _ => t.position_line(0x999f58), // r7_04_1: "<coach> is of the opinion that <position> <player> lacks the ..."
                }
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER | COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            if self.has_verdict(COACH_VERDICT_OVERRATED) {
                if self.future_transfer {
                    t.position_line(0x999a7c); // "<coach> feels that <position> <player> is a player of great ..."
                } else {
                    // "<coach> feels that <position> <player> is a player of great potential. However he warns that ..."
                    t.say(0x999944, &[PositionGender, PositionGender, CoachName, PositionText, PlayerName, PlayerShortName]);
                }
            } else if self.future_transfer {
                t.position_line(0x999870); // "<coach> feels that <position> <player> is a player with great ..."
            } else {
                t.position_line(0x9997b4); // "<coach> feels that <position> <player> is already showing his ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_GREAT) {
            if self.future_transfer {
                t.position_line(0x9996c8); // "<coach> reckons young <position> <player> could have turned out to ..."
            } else {
                match self.variant(3) {
                    0 => t.position_line(0x999460), // "<coach> reckons young <position> <player> could turn out to be a ..."
                    1 => t.position_line(0x999520), // "<coach> is a great admirer of <position> <player> who he feels ..."
                    _ => t.position_line(0x9995e8), // "In his report, <coach> indicates that <position> <player> is a ..."
                }
            }
        } else if self.future_transfer {
            t.position_line(0x999368); // "In his report, <coach> indicates that <position> <player> was ..."
        } else {
            if self.variant(2) == 0 {
                // written and overwritten at once by the next sentence (the original's)
                t.position_line(0x9992a0); // "In his report, <coach> indicates that <position> <player> is ..."
            }
            // "<coach>'s report states that <position> <player> will develop into a quality player given time."
            t.say(0x9991e8, &[Gender100, PositionGender, PositionGender, CoachName, PositionText, PlayerName]);
        }
    }

    /// Long serving, under 24: too soon to judge; good enough or a star; a low potential (future transfer, transfer
    /// listed, otherwise naming him short too); some potential; overrated; a future transfer; a good or great potential;
    /// otherwise "showing signs".
    pub(crate) unsafe fn long_serving_young(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            t.position_line(0x99911c); // "<coach> has indicated that he requires more working with ..."
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            t.position_line(0x999038); // "<coach> feels that <position> <player> has firmly established his ..."
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                t.position_line(0x998f18); // "<coach> does not believe that <position> <player> is developing ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.position_line(0x998df8); // "<coach> does not believe that <position> <player> is developing ..."
            } else {
                // "<coach> does not believe that <position> <player> is developing into the player we had hoped ..."
                t.say(0x998cac, &[PositionGender, PositionGender, CoachName, PositionText, PlayerName, PlayerShortName]);
            }
        } else if self.has_potential(COACH_POTENTIAL_SOME) {
            if self.future_transfer {
                t.position_line(0x998b98); // "<coach> does not believe that <position> <player> would develop ..."
            } else if self.has_verdict(COACH_VERDICT_FIRST_TEAM | COACH_VERDICT_OVERRATED) {
                t.position_line(0x998a90); // "<coach> feels that <position> <player> doesn't deserve his place ..."
            } else {
                t.position_line(0x9989c4); // "<coach> does not believe that <position> <player> will develop ..."
            }
        } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
            if self.future_transfer {
                t.position_line(0x998b98); // "<coach> does not believe that <position> <player> would develop ..."
            } else {
                t.position_line(0x9988b4); // "<coach> feels that <position> <player> has been put into the first ..."
            }
        } else if self.future_transfer {
            t.position_line(0x9987a4); // "<coach> feels that <position> <player> is one to watch in the ..."
        } else if self.has_potential(COACH_POTENTIAL_GOOD) {
            t.position_line(0x9986c4); // "<coach> feels that <position> <player> is one to watch in the ..."
        } else if self.has_potential(COACH_POTENTIAL_GREAT) {
            t.position_line(0x9985dc); // "<coach> feels that <position> <player> is an outstanding prospect ..."
        } else {
            t.position_line(0x9992a0); // "In his report, <coach> indicates that <position> <player> is ..."
        }
    }

    /// Long serving veteran: too soon; not good enough (future transfer, not a player, otherwise); a squad player
    /// (future transfer, "showing his age" when the potential is too soon to judge or he is overrated, transfer
    /// listed); good enough or a star; a low potential; otherwise "a useful member".
    pub(crate) unsafe fn long_serving_veteran(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            // "<coach> reckons that he needs more time to assess <player>'s qualities."
            t.say(0x998558, &[Gender100, CoachName, PlayerName]);
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.names_line(0x998490); // "<coach> feels that <player> is increasingly looking like a bit ..."
            } else if self.has_verdict(COACH_VERDICT_NOT_A_PLAYER) {
                // "Despite being part of the side for a long time, <coach> believes that <player> is no longer a ..."
                t.say(0x998368, &[Gender100, Gender100, Gender100, CoachName, PlayerName, PlayerShortName]);
            } else {
                // "Despite being part of the side for a long time, <coach> believes that <player> is no longer a ..."
                t.say(0x9981fc, &[Gender100, Gender100, Gender100, CoachName, PlayerName, PlayerShortName]);
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) {
            if self.future_transfer {
                t.names_line(0x998490); // "<coach> feels that <player> is increasingly looking like a bit ..."
            } else if self.has_potential(COACH_POTENTIAL_TOO_SOON) {
                t.names_line(0x997f88); // "<coach> feels that <player> is starting to show his age. It may be ..."
            } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
                t.names_line(0x997f88); // "<coach> feels that <player> is starting to show his age. It may be ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x998120); // "<coach> feels that <player> is increasingly looking like a bit ..."
            } else {
                t.names_line(0x998048); // "<coach> feels that <player> is increasingly looking like a bit ..."
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            if self.future_transfer {
                t.names_line(0x997ec8); // "<coach> feels that <player> is still an essential member of the ..."
            } else {
                t.names_line(0x997dd0); // "<coach> feels that <player> is a essential member of the first ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                t.names_line(0x997d08); // "<coach> feels that <player> is still an essential member of the ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x997c10); // "<coach> feels that veteran <player> is a essential member of the ..."
            } else {
                t.names_line(0x997b00); // "<coach> feels that the experienced <player> is a essential member ..."
            }
        } else if self.future_transfer {
            t.names_line(0x997a3c); // "<coach> feels that <player> is still an useful member of the first ..."
        } else {
            t.names_line(0x997990); // "In his report, <coach> indicates that <player> is a useful member ..."
        }
    }

    /// Long serving and established: not good enough (future transfer, transfer listed); a star; good enough; a
    /// squad player ("doesn't think", written first under a future transfer and then overwritten: the original's;
    /// then overrated or not); otherwise "adds" by a future transfer.
    pub(crate) unsafe fn long_serving_established(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.names_line(0x997898); // "<coach> feels that <player> is an average player who does not add ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x99779c); // "<coach> feels that <player> is an average player who does not add ..."
            } else {
                t.names_line(0x9976ac); // "<coach> feels that <player> isn't of a good enough standard to ..."
            }
        } else if self.has_verdict(COACH_VERDICT_STAR) {
            if self.future_transfer {
                // "In his report on <player>, <coach> feels that the <position> has his best years ahead of him. ..."
                t.say(0x9975b0, &[Gender100, Gender100, PositionGender, PositionGender, PlayerName, CoachName, PositionText]);
            } else {
                // "In his report on <player>, <coach> feels that the <position> has his best years ahead of him ..."
                t.say(0x9974cc, &[Gender100, Gender100, PositionGender, PositionGender, PlayerName, CoachName, PositionText]);
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.position_line(0x9973d0); // "<coach> has reported that <position> <player> has firmly ..."
            } else {
                t.position_line(0x9972cc); // "<coach> has reported that <position> <player> has firmly ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) {
            if self.future_transfer {
                t.names_line(0x9971b0); // "<coach> indicates in his report that although <player> is an ..."
                if self.has_verdict(COACH_VERDICT_OVERRATED) {
                    t.names_line(0x9970ec); // "<coach> indicates in his report that he believes <player> is ..."
                } else {
                    t.names_line(0x997014); // "<coach> indicates in his report that although <player> is an ..."
                }
            } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
                t.names_line(0x9970ec); // "<coach> indicates in his report that he believes <player> is ..."
            } else {
                t.names_line(0x997014); // "<coach> indicates in his report that although <player> is an ..."
            }
        } else if self.future_transfer {
            t.position_line(0x996ef8); // "In his report <coach> indicates that <position> <player> is an ..."
        } else {
            t.position_line(0x996e28); // "In his report <coach> indicates that <position> <player> is an ..."
        }
    }

    /// Long serving journeyman (or with no stage): as the established player, with a sentence of its own for too soon
    /// and for the rest.
    pub(crate) unsafe fn long_serving_other(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            t.names_line(0x996d88); // "<coach> thinks that <player> has not been around long enough for ..."
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.names_line(0x997898); // "<coach> feels that <player> is an average player who does not add ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x99779c); // "<coach> feels that <player> is an average player who does not add ..."
            } else {
                t.names_line(0x9976ac); // "<coach> feels that <player> isn't of a good enough standard to ..."
            }
        } else if self.has_verdict(COACH_VERDICT_STAR) {
            if self.future_transfer {
                // "In his report on <player>, <coach> feels that the <position> has the best years ahead of him. ..."
                t.say(0x996ca4, &[PositionGender, PositionGender, PlayerName, CoachName, PositionText]);
            } else {
                // "In his report on <player>, <coach> feels that the <position> has the best years ahead of him ..."
                t.say(0x996bc4, &[PositionGender, PositionGender, PlayerName, CoachName, PositionText]);
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.position_line(0x996abc); // "<coach> has reported that <position> <player> has firmly ..."
            } else {
                t.position_line(0x9972cc); // "<coach> has reported that <position> <player> has firmly ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) {
            if self.has_verdict(COACH_VERDICT_OVERRATED) {
                t.names_line(0x9969e4); // "<coach> indicates in his report that he believes <player> is an ..."
            } else {
                t.names_line(0x996914); // "<coach> indicates in his report that although <player> is a useful ..."
            }
        } else {
            t.position_line(0x996844); // "In his report <coach> indicates that <position> <player> is a ..."
        }
    }

    /// A player still settling in, by his career stage.
    pub(crate) unsafe fn settling(&self, t: &CoachReportTexts) {
        if self.is_stage(COACH_STAGE_YOUTH) {
            self.settling_youth(t);
        } else if self.is_stage(COACH_STAGE_YOUNG) {
            self.settling_young(t);
        } else if self.is_stage(COACH_STAGE_VETERAN) {
            self.settling_veteran(t);
        } else if self.is_stage(COACH_STAGE_ESTABLISHED) {
            self.settling_established(t);
        } else {
            self.settling_other(t);
        }
    }

    /// Settling, under 18: too soon; good enough or a star (by a future transfer); a low potential (future transfer,
    /// transfer listed); a good potential past 24; a great potential; otherwise "a decent member".
    pub(crate) unsafe fn settling_youth(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            // "Young <position> <player> is a recent signing and <coach> feels that he is not in a position ..."
            t.say(0x996764, &[PositionGender, PositionGender, PositionText, PlayerName, CoachName]);
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            if self.future_transfer {
                t.position_line(0x996690); // "<coach> is sad to see <position> <player> leaving the club, he ..."
            } else {
                t.position_line(0x9965c8); // "<coach> urges you to keep hold of young <position> <player> as he ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x9964d0, &[Gender100, CoachName, PlayerName]);
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x9963dc, &[Gender100, CoachName, PlayerName]);
            } else {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x993950, &[Gender100, CoachName, PlayerName]);
            }
        } else if self.has_potential(COACH_POTENTIAL_GOOD) && self.has_potential(COACH_POTENTIAL_PAST_IT) {
            t.position_line(0x99631c); // "<coach> feels that <position> <player> is showing all the ..."
        } else if self.has_potential(COACH_POTENTIAL_GREAT) {
            if self.future_transfer {
                t.position_line(0x996244); // "<coach> insists that <position> <player> is a player of great ..."
            } else {
                t.position_line(0x99614c); // "<coach> insists that <position> <player> is a player of immense ..."
            }
        } else {
            t.position_line(0x9960b0); // "<coach> reckons <position> <player> is a decent member of our squad."
        }
    }

    /// Settling, under 24: too soon; good enough or a star; some potential (overrated or not); a low potential; a good
    /// or great potential; otherwise "an average member".
    pub(crate) unsafe fn settling_young(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            // "<player> has only recently joined the club and <coach> is unable to file a comprehensive ..."
            t.say(0x995ffc, &[PlayerName, CoachName]);
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            // "<coach> thinks we have a talented youngster in <player>. He considers the <position> to be a ..."
            t.say(0x995f28, &[PositionGender, PositionGender, CoachName, PlayerName, PositionText]);
        } else if self.has_potential(COACH_POTENTIAL_SOME) {
            if self.has_verdict(COACH_VERDICT_OVERRATED) {
                t.position_line(0x995e40); // "<coach> feels that <position> <player> is over-rated and will ..."
            } else {
                t.names_line(0x995d80); // "<coach> believes that recent signing <player> will never be able ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x9964d0, &[Gender100, CoachName, PlayerName]);
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x9963dc, &[Gender100, CoachName, PlayerName]);
            } else {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x993950, &[Gender100, CoachName, PlayerName]);
            }
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) {
            t.names_line(0x995cec); // "<coach> feels <player> is showing all the qualities required of a ..."
        } else {
            t.position_line(0x995c50); // "<coach> reckons <position> <player> is an average member of our squad."
        }
    }

    /// Settling veteran: too soon; not good enough; a squad player; good enough or a star; a low potential; a good
    /// or great potential past 24; otherwise "an experienced and useful squad player".
    pub(crate) unsafe fn settling_veteran(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            // "Veteran <player> has only recently joined the club and <coach> is feels it would be unfair to ..."
            t.say(0x995b88, &[PlayerName, CoachName]);
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.names_line(0x995aa0); // "<coach> feels experienced <player> does not have enough quality to ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x9959c4); // "<coach> feels experienced <player> does not have enough quality to ..."
            } else {
                t.names_line(0x995920); // "<coach> feels experienced <player> does not have enough quality to ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) {
            if self.future_transfer {
                t.names_line(0x99582c); // "<coach> believes veteran <player> will struggle to hold down a ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x995738); // "<coach> believes veteran <player> will struggle to hold down a ..."
            } else {
                t.names_line(0x995688); // "<coach> believes veteran <player> will struggle to hold down a ..."
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            t.names_line(0x9955d4); // "<coach> thinks we have an experienced player in <player> whose ..."
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                t.names_line(0x995504); // "<coach> is of the opinion that <player> is now showing signs of ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x995434); // "<coach> is of the opinion that <player> is now showing signs of ..."
            } else {
                t.names_line(0x995364); // "<coach> is of the opinion that <player> is now showing signs of ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) && self.has_potential(COACH_POTENTIAL_PAST_IT) {
            t.names_line(0x9952d4); // "<coach> feels <player> still has a lot to offer at such a late ..."
        } else {
            t.names_line(0x99524c); // "<coach> reckons veteran <player> is an experienced and useful ..."
        }
    }

    /// Settling and established: a low potential (the club's name in the sentence); a good or great potential
    /// past 24 as a squad player; not good enough; a squad player (transfer listed: two wordings by `variant(3)`);
    /// good enough or a star; otherwise "a useful squad player".
    pub(crate) unsafe fn settling_established(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                // "<coach> is of the opinion that <player> is not good enough to play for <club>. He feels that ..."
                t.say(0x99514c, &[ClubGender, ClubGender, CoachName, PlayerName, ClubName]);
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                // "<coach> is of the opinion that <player> is not good enough to play for <club>. He feels that ..."
                t.say(0x99504c, &[ClubGender, ClubGender, CoachName, PlayerName, ClubName]);
            } else {
                // "<coach> is of the opinion that <player> is not good enough to play for <club>."
                t.say(0x994fa8, &[ClubGender, ClubGender, CoachName, PlayerName, ClubName]);
            }
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT)
            && self.has_potential(COACH_POTENTIAL_PAST_IT)
            && self.has_verdict(COACH_VERDICT_SQUAD_PLAYER)
        {
            t.names_line(0x994f1c); // "<coach> feels <player> still has a lot to offer at this late stage ..."
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.names_line(0x994e44); // "<coach> feels <player> lacks the quality to hold down a regular ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x994d78); // "<coach> feels <player> lacks the quality to hold down a regular ..."
            } else {
                t.names_line(0x994cec); // "<coach> feels <player> lacks the quality to hold down a regular ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) {
            if self.future_transfer {
                t.names_line(0x994c10); // "<coach> does not believe <player> is good enough to hold down a ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                if self.variant(3) != 0 {
                    t.names_line(0x994b34); // "<coach> does not believe <player> is good enough to hold down a ..."
                } else {
                    t.names_line(0x994a4c); // "<coach> feels <player> lacks enough quality to hold down a regular ..."
                }
            } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
                t.names_line(0x9949ac); // "<coach> believes <player> is over-rated and should not be holding ..."
            } else {
                t.names_line(0x994924); // "<coach> believes <player> will struggle to hold a regular place in ..."
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            t.names_line(0x9948a8); // "<coach> is happy that <player> has a positive effect on the team."
        } else {
            t.names_line(0x993dbc); // "<coach> sees <player> as a useful squad player."
        }
    }

    /// Settling journeyman (or with no stage): too soon; not good enough; a squad player (transfer listed: by
    /// `variant(3)`); good enough or a star; a low potential; a good or great potential (past 24 or not); otherwise
    /// "a useful squad player".
    pub(crate) unsafe fn settling_other(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            // "<player> has only recently joined the club and <coach> is feels it would be unfair to comment ..."
            t.say(0x9947e8, &[PlayerName, CoachName]);
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.future_transfer {
                t.names_line(0x994704); // "<coach> feels <player> does not have enough quality to hold down a ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x99462c); // "<coach> feels <player> does not have enough quality to hold down a ..."
            } else {
                t.names_line(0x994594); // "<coach> feels <player> does not have enough quality to hold down a ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) {
            if self.future_transfer {
                t.names_line(0x9944b8); // "<coach> feels <player> does not have enough quality to hold down a ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                if self.variant(3) != 0 {
                    t.names_line(0x9943d8); // "<coach> feels <player> does not have enough quality to hold down a ..."
                } else {
                    t.names_line(0x9942e8); // "<coach> feels <player> does not have enough quality to hold down a ..."
                }
            } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
                // "<coach> believes <player> is over-rated and will struggle to hold down a place in the side."
                t.say(0x994250, &[Gender100, CoachName, PlayerName]);
            } else {
                t.names_line(0x9941cc); // "<coach> believes <player> will struggle to hold down a place in ..."
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            t.names_line(0x994150); // "<coach> thinks <player> is having a positive effect on the team."
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.future_transfer {
                t.names_line(0x994064); // "<coach> is of the opinion that <player> is not good enough to be a ..."
            } else if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x993f78); // "<coach> is of the opinion that <player> is not good enough to be a ..."
            } else {
                t.names_line(0x993ee8); // "<coach> is of the opinion that <player> is not good enough to be a ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) && self.has_potential(COACH_POTENTIAL_PAST_IT) {
            t.names_line(0x9952d4); // "<coach> feels <player> still has a lot to offer at such a late ..."
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) {
            t.position_line(0x993e28); // "<coach> believes <position> <player> has all the attributes ..."
        } else {
            t.names_line(0x993dbc); // "<coach> sees <player> as a useful squad player."
        }
    }

    /// A player settled in at the club, by his career stage.
    pub(crate) unsafe fn settled_in(&self, t: &CoachReportTexts) {
        if self.is_stage(COACH_STAGE_YOUTH) {
            self.settled_in_youth(t);
        } else if self.is_stage(COACH_STAGE_YOUNG) {
            self.settled_in_young(t);
        } else if self.is_stage(COACH_STAGE_VETERAN) {
            self.settled_in_veteran(t);
        } else if self.is_stage(COACH_STAGE_JOURNEYMAN | COACH_STAGE_ESTABLISHED) {
            self.settled_in_experienced(t);
        } else {
            self.settled_in_other(t);
        }
    }

    /// Settled in, under 18: too soon; a squad player with a good or great potential; good enough or a star; a low
    /// potential; a good potential or past 24; a great potential; overrated; not good enough; otherwise "a decent
    /// member".
    pub(crate) unsafe fn settled_in_youth(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            t.names_line(0x993d28); // "<coach> feels that <player> has not been at the club long enough ..."
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) && self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) {
            if self.has_potential(COACH_POTENTIAL_GOOD) {
                t.position_line(0x993c80); // "<coach> believes that <position> <player> is showing a great deal ..."
            } else {
                t.names_line(0x993bc0); // "<coach> believes that although <player> has not featured heavily ..."
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            t.position_line(0x993aec); // "<coach> urges you to keep hold of young <position> <player> as he ..."
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x9939f8); // "<coach> feels young <player> is not showing enough potential to be ..."
            } else {
                // "<coach> feels young <player> is not showing enough potential to be considered a sound long ..."
                t.say(0x993950, &[Gender100, CoachName, PlayerName]);
            }
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_PAST_IT) {
            t.position_line(0x993e28); // "<coach> believes <position> <player> has all the attributes ..."
        } else if self.has_potential(COACH_POTENTIAL_GREAT) {
            t.position_line(0x993878); // "<coach> insists <position> <player> is a player of immense quality ..."
        } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
            t.names_line(0x9937e0); // "<coach> reckons <player> is over-rated and will never be a ..."
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x9936b8); // "Having been with the club for a reasonable amount of time, <coach> ..."
            } else {
                t.names_line(0x99358c); // "Having been with the club for a reasonable amount of time, <coach> ..."
            }
        } else {
            t.position_line(0x9960b0); // "<coach> reckons <position> <player> is a decent member of our squad."
        }
    }

    /// Settled in, under 24: too soon; a squad player with a good, great or promising potential; good enough or a
    /// star; a low potential; promising; a good potential or past 24; great; not good enough; overrated; versatile;
    /// otherwise "a useful member".
    pub(crate) unsafe fn settled_in_young(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            t.names_line(0x9934e0); // "At this present time, <coach> feels that <player> has not been at ..."
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER)
            && self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT | COACH_POTENTIAL_PROMISING)
        {
            if self.has_verdict(COACH_VERDICT_OVERRATED) {
                // "<coach> is a keen admirer of <player> whom he regards as one to watch for the future. However ..."
                t.say(0x9933c4, &[PositionGender, PositionGender, CoachName, PlayerName, PositionText]);
            } else {
                // The original tests (potential & GOOD) | 0x100, never zero: its "player of huge potential" sentence
                // (0x9931b8) is never reached (DEFEITOS_DO_ORIGINAL).
                // "<coach> believes that <player> has shown a great deal of potential. He recommends that the ..."
                t.say(0x9932b4, &[PositionGender, PositionGender, CoachName, PlayerName, PositionText]);
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            // "<coach> is a keen admirer of <player>'s abilities. He sees the <position> as a key member of ..."
            t.say(0x9930f0, &[Gender100, PositionGender, PositionGender, CoachName, PlayerName, PositionText]);
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.position_line(0x992ff0); // "<coach> does not feel that young <position> <player> is good ..."
            } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
                t.position_line(0x992f24); // "<coach> feels you are over-rating young <position> <player> and ..."
            } else {
                t.position_line(0x992e70); // "<coach> does not believe that young <position> <player> is good ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_PROMISING) {
            t.position_line(0x992d84); // "<coach> feels that with a combination of hard-work and good luck, ..."
        } else if self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_PAST_IT) {
            t.position_line(0x992cd8); // "<coach> feels <position> <player> is capable of becoming a class ..."
        } else if self.has_potential(COACH_POTENTIAL_GREAT) {
            t.position_line(0x992c08); // "<coach> wants you to keep a firm eye on <position> <player> who is ..."
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x992afc); // "<coach> is concerned that young <player> has not progressed in the ..."
            } else {
                t.names_line(0x992a00); // "<coach> is concerned that young <player> has not progressed in the ..."
            }
        } else if self.has_verdict(COACH_VERDICT_OVERRATED) {
            t.names_line(0x992964); // "<coach> thinks that <player> is over-rated and will never be a ..."
        } else if self.has_potential(COACH_POTENTIAL_VERSATILE) {
            t.names_line(0x991a0c); // "<coach> reckons <player> is a versatile member of our squad."
        } else {
            t.names_line(0x9928f0); // "<coach> reckons <player> is a useful member of our squad."
        }
    }

    /// Settled-in veteran: too soon; not good enough (transfer listed, not a player); a squad player with a good or
    /// great potential (too active in the first team or not); good enough or a star; otherwise "a useful member".
    pub(crate) unsafe fn settled_in_veteran(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) {
            t.names_line(0x99283c); // "Presently, <coach> feels that veteran <player> has not been with ..."
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x992774); // "In his report, <coach> feels that <player> is no longer of any ..."
            } else if self.has_verdict(COACH_VERDICT_NOT_A_PLAYER) {
                // "In his report, <coach> feels that <player> is no longer of any use as a player. He feels that ..."
                t.say(0x992678, &[CoachName, PlayerName, PlayerShortName]);
            } else {
                t.names_line(0x9925d4); // "In his report, <coach> feels that <player> is no longer of any use ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) && self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) {
            if self.has_verdict(COACH_VERDICT_FIRST_TEAM) {
                if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                    t.names_line(0x9924d0); // "<coach> believes that ageing <player> has seen better days and ..."
                } else {
                    t.names_line(0x99242c); // "<coach> believes that ageing <player> has seen better days and ..."
                }
            } else {
                t.names_line(0x992388); // "<coach> believes that ageing <player> has a lot more to offer the ..."
            }
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH | COACH_VERDICT_STAR) {
            t.names_line(0x9922f4); // "<coach> is a big fan of veteran <player> who despite his age still ..."
        } else {
            t.names_line(0x992254); // "<coach> reckons <player> is a useful member of our squad, whose ..."
        }
    }

    /// Settled-in journeyman or established player: too soon, unless established (then judged as the rest); not
    /// good enough; a squad player with a good or great potential; a star; good enough (versatile or not); a low
    /// potential; a great potential; versatile; otherwise "a useful member".
    pub(crate) unsafe fn settled_in_experienced(&self, t: &CoachReportTexts) {
        use CoachWord::*;
        if self.has_verdict(COACH_VERDICT_TOO_SOON) && !self.is_stage(COACH_STAGE_ESTABLISHED) {
            t.names_line(0x9921c8); // "<coach> is unable to file a report on <player> until he been with ..."
        } else if self.has_verdict(COACH_VERDICT_NOT_GOOD_ENOUGH) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x9920ac); // "<coach> is concerned that <player> has been a part of the club for ..."
            } else {
                t.names_line(0x991fac); // "<coach> is concerned that <player> has been a part of the club for ..."
            }
        } else if self.has_verdict(COACH_VERDICT_SQUAD_PLAYER) && self.has_potential(COACH_POTENTIAL_GOOD | COACH_POTENTIAL_GREAT) {
            t.position_line(0x991ef4); // "<coach> believes that <position> <player> is capable of fighting ..."
        } else if self.has_verdict(COACH_VERDICT_STAR) {
            // "<coach> is a keen admirer of <player>. He is confident that the <position>'s presence in the ..."
            t.say(0x991e14, &[PositionGender, PositionGender, CoachName, PlayerName, PositionText]);
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH) && self.has_potential(COACH_POTENTIAL_VERSATILE) {
            // "<coach> believes that <position> <player>'s versatility is an invaluable asset for the club."
            t.say(0x991d60, &[PositionGender, PositionGender, Gender100, CoachName, PositionText, PlayerName]);
        } else if self.has_verdict(COACH_VERDICT_GOOD_ENOUGH) {
            t.position_line(0x991cb4); // "<coach> believes that <position> <player> is playing an important ..."
        } else if self.has_potential(COACH_POTENTIAL_LOW) {
            if self.has_verdict(COACH_VERDICT_TRANSFER_LISTED) {
                t.names_line(0x991be4); // "<coach> feels <player> has developed as far as possible and can ..."
            } else {
                t.names_line(0x991b5c); // "<coach> feels <player> has developed as far as possible and can ..."
            }
        } else if self.has_potential(COACH_POTENTIAL_GREAT) {
            t.position_line(0x991a84); // "<coach> reckons <position> <player> must start to fulfil his ..."
        } else if self.has_potential(COACH_POTENTIAL_VERSATILE) {
            t.names_line(0x991a0c); // "<coach> reckons <player> is a versatile member of our squad."
        } else {
            t.names_line(0x9928f0); // "<coach> reckons <player> is a useful member of our squad."
        }
    }

    /// Settled in with no career stage (no player sheet): no sentence at all, so the text buffer keeps what the
    /// previous text left in it (DEFEITOS_DO_ORIGINAL).
    pub(crate) unsafe fn settled_in_other(&self, _t: &CoachReportTexts) {
        // no sentence: the text buffer keeps what it held
    }
}

/// How settled the player is (slot 8 of the coach report, `coach_post_report_news`).
/// Over 1000 days at the club with loyalty above 10.
pub(crate) const COACH_SETTLED_LONG_SERVING: u32 = 1;

/// Fewer days than (21 - adaptability) x 5 + 90.
pub(crate) const COACH_SETTLED_SETTLING: u32 = 2;

/// Settled in: those days or more.
pub(crate) const COACH_SETTLED_SETTLED: u32 = 4;

/// The player's career stage (slot 9, `coach_get_player_career_stage`): under 18, under 24, veteran, journeyman and
/// established (caps or a reputation above 6000).
pub(crate) const COACH_STAGE_YOUTH: u32 = 1;

pub(crate) const COACH_STAGE_YOUNG: u32 = 2;

pub(crate) const COACH_STAGE_VETERAN: u32 = 4;

pub(crate) const COACH_STAGE_JOURNEYMAN: u32 = 8;

pub(crate) const COACH_STAGE_ESTABLISHED: u32 = 0x10;

/// The coach's verdict on the player now (slot 10, `coach_assess_player`): his band against the club's target (not
/// good enough, squad player, good enough, a star), then the marks.
pub(crate) const COACH_VERDICT_NOT_GOOD_ENOUGH: u32 = 1;

pub(crate) const COACH_VERDICT_SQUAD_PLAYER: u32 = 2;

pub(crate) const COACH_VERDICT_GOOD_ENOUGH: u32 = 4;

pub(crate) const COACH_VERDICT_STAR: u32 = 8;

/// The coach has not had the days he needs with the player.
pub(crate) const COACH_VERDICT_TOO_SOON: u32 = 0x10;

/// Set by the softening for a player often in the side; the reports read it as "too active in the first team"
/// [inference].
pub(crate) const COACH_VERDICT_FIRST_TEAM: u32 = 0x20;

pub(crate) const COACH_VERDICT_TRANSFER_LISTED: u32 = 0x40;

/// His job at the club is not "player".
pub(crate) const COACH_VERDICT_NOT_A_PLAYER: u32 = 0x80;

/// The coach thinks the club over-rates him (a "not good enough" in a key squad status).
pub(crate) const COACH_VERDICT_OVERRATED: u32 = 0x100;

/// The coach's verdict on the player's potential (slot 11, `coach_assess_player`).
pub(crate) const COACH_POTENTIAL_LOW: u32 = 1;

pub(crate) const COACH_POTENTIAL_SOME: u32 = 2;

pub(crate) const COACH_POTENTIAL_GOOD: u32 = 4;

pub(crate) const COACH_POTENTIAL_GREAT: u32 = 8;

/// Past 24: the potential is no longer judged.
pub(crate) const COACH_POTENTIAL_PAST_IT: u32 = 0x10;

pub(crate) const COACH_POTENTIAL_TOO_SOON: u32 = 0x20;

pub(crate) const COACH_POTENTIAL_LOAN_OR_YOUTH: u32 = 0x40;

pub(crate) const COACH_POTENTIAL_VERSATILE: u32 = 0x80;

/// Above 0.8 x target but still young and new at the club.
pub(crate) const COACH_POTENTIAL_PROMISING: u32 = 0x100;

/// The texts of a report body.
pub(crate) struct CoachReportTexts {
    /// the coach's and the player's names, full (form 1) and short (form 5).
    pub(crate) coach: [u8; 0xc8],
    pub(crate) player: [u8; 0xc8],
    pub(crate) coach_short: [u8; 0xc8],
    pub(crate) player_short: [u8; 0xc8],
    /// the player's position name, overwritten by his description; and its gender.
    pub(crate) position: [u8; 0xc8],
    pub(crate) position_gender: i32,
    pub(crate) club: Club,
}

impl CoachReportTexts {
    pub(crate) unsafe fn word(&self, w: CoachWord) -> usize {
        let club = self.club.addr();
        match w {
            CoachWord::CoachName => self.coach.as_ptr() as usize,
            CoachWord::PlayerName => self.player.as_ptr() as usize,
            CoachWord::PlayerShortName => self.player_short.as_ptr() as usize,
            CoachWord::PositionText => self.position.as_ptr() as usize,
            CoachWord::PositionGender => self.position_gender as usize,
            CoachWord::Gender100 => 0x64,
            CoachWord::ClubName => self.club.name_addr(),
            CoachWord::ClubGender => self.club.gender_name() as usize,
            CoachWord::ClubShortName => club + club::SHORT_NAME,
            CoachWord::ClubShortGender => read_i8(club + club::SHORT_GENDER_NAME) as usize,
        }
    }

    /// The sentence `template` with `words` into the game's text buffer (`NEWS_TEXT_BUFFER`).
    pub(crate) unsafe fn say(&self, template: u32, words: &[CoachWord]) {
        let mut a = [0usize; 8];
        for (k, &w) in words.iter().enumerate() {
            a[k] = self.word(w);
        }
        story_lang!(NEWS_TEXT_BUFFER, template, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    }

    /// The commonest sentence: "<coach> ... <position> <player> ...".
    pub(crate) unsafe fn position_line(&self, template: u32) {
        use CoachWord::*;
        self.say(template, &[PositionGender, PositionGender, CoachName, PositionText, PlayerName]);
    }

    /// "<coach> ... <player> ...".
    pub(crate) unsafe fn names_line(&self, template: u32) {
        use CoachWord::*;
        self.say(template, &[CoachName, PlayerName]);
    }

    /// The developers' in-joke for the player, when he has one of their names and was born before 11/11/1977
    /// (`COACH_REPORT_JOKES`; the year compared unsigned, then the day signed); true when it was written.
    pub(crate) unsafe fn developer_joke(&self, player: i32) -> bool {
        let person = staff_at(player as isize);
        for &(name, template) in COACH_REPORT_JOKES.iter() {
            if exe::staff_name_equals(person, name) == 0 {
                continue;
            }
            let mut cutoff = [0u16; 4];
            exe::date_date_549f70(&mut cutoff, 11, 11, 1977, u32::MAX);
            let older = match cutoff[1].cmp(&person.date_of_birth_year()) {
                core::cmp::Ordering::Greater => true,
                core::cmp::Ordering::Less => false,
                core::cmp::Ordering::Equal => cutoff[0] as i16 > person.date_of_birth(),
            };
            if !older {
                continue;
            }
            covered!("r7_04_1 developer joke");
            let odd_day = read_i16(G_CURRENT_DATE) % 2 != 0;
            let template = if template == COACH_REPORT_JOKES[0].1 && odd_day { COACH_JOKE_PAUL_NORMAN_ODD_DAY } else { template };
            story_lang!(NEWS_TEXT_BUFFER, template, self.coach.as_ptr());
            return true;
        }
        false
    }
}

/// The developers' in-jokes: a player with one of these names, born before 11/11/1977, gets this sentence instead of
/// the report (the coach's name its only argument). "Paul Norman" has a second sentence on odd days
/// (`COACH_JOKE_PAUL_NORMAN_ODD_DAY`).
pub(crate) const COACH_REPORT_JOKES: [(usize, u32); 13] = [
    (0x99b3d4, 0x99b250), // "Paul Norman": "... is an alien scout ..."
    (0x99b240, 0x99b180), // "Oliver Collyer"
    (0x99b170, 0x99b084), // "Paul Collyer"
    (0x99b074, 0x99af94), // "Kevin Turner"
    (0x99af88, 0x99aecc), // "Marc Duffy"
    (0x99aebc, 0x99ae00), // "Mark Woodger"
    (0x99adf0, 0x99ad68), // "Marc Vaughan"
    (0x99ad58, 0x99accc), // "Pete Sottrel"
    (0x99acbc, 0x99ac18), // "Svein Kvernoey"
    (0x99ac08, 0x99ab38), // "Miles Dineen"
    (0x99ab28, 0x99aa40), // "Keith Flannery"
    (0x99aa30, 0x99a970), // "Marlon Davidson"
    (0x99a960, 0x99a88c), // "Grant Appleyard"
];

/// The words a report sentence takes, in the order its template wants them.
#[derive(Clone, Copy)]
pub(crate) enum CoachWord {
    CoachName,
    PlayerName,
    PlayerShortName,
    /// The player description (`exe::write_player_description`) and its gender.
    PositionText,
    PositionGender,
    /// The fixed gender code 100 the original passes for some "{}" and "{s}" marks.
    Gender100,
    /// The coach's club: its name and short name, with their genders.
    ClubName,
    ClubGender,
    ClubShortName,
    ClubShortGender,
}

/// "<coach> is amazed that Paul Norman has left his computer bank ...": the first joke on an odd day of the year.
pub(crate) const COACH_JOKE_PAUL_NORMAN_ODD_DAY: u32 = 0x99b2f4;
