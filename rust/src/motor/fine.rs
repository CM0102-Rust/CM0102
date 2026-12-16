use super::*;

/// Writes value v into news item slot k (NEWSITEM set_slot).
pub(crate) unsafe fn set_news_slot(n: usize, k: i8, v: u32) {
    exe::newsitem_set_slot(n, k, v);
}

/// Writes the person's id and the +0x33 keys of +4, +8, +0xc into news slots k..k+3.
pub(crate) unsafe fn set_news_person_slots(n: usize, k: i8, p: Staff) {
    set_news_slot(n, k, read_u32(p.addr()));
    set_news_slot(n, k + 1, read_u32(p.first_name() + names::ID));
    set_news_slot(n, k + 2, read_u32(p.second_name() + names::ID));
    set_news_slot(n, k + 3, read_u32(p.common_name() + names::ID));
}

/// The rehearsal of the news items: the copy stops at the point where it would build the news item (which draws at
/// random and goes to the managers' inboxes).
pub(crate) static FINE_NEWS_DRY_RUN: AtomicBool = AtomicBool::new(false);
pub(crate) static FINE_NEWS_WOULD_BUILD: AtomicBool = AtomicBool::new(false);

/// Posts the news of a fined player's reaction: for a player under contract at a human club, news 0xbc6 with reason,
/// reaction, random(2), personality, period, contract type, future transfer and effects. SEH frame for the local news
/// item, no destructor. `post_fine_reaction_news(player, reason, reaction, deadline, efeitos)`, called from the fine
/// (0x5a5980, five calls). No player, no contract (`exe::contract_manager_get_contract`, on
/// `G_CONTRACT_LOOKUP_RESULT`), no club of his or no club contract (`exe::contract_manager_get_contract_for_club`):
/// nothing; player of a club (`club_job()`) without a human (`club_has_human_manager`): nothing. News 0xbc6 to the
/// contract's club: the player (id and keys), reason, reaction, random(2), the personality (`temperament()` +
/// `professionalism()` below 12, `loyalty()` below 6 and reputation `current_reputation()` above 5250), period 1, the
/// type 7 contract (`squad_status()`), the future transfer (`exe::transfer_manager_get_future_transfer`), the effects
/// and the game by the type (`squad_status()` 1 with more than 23 years, or 2).
/// Original: `post_fine_reaction_news` (0x5a74b0, Fine.cpp, stdcall, ret 0x14).
pub(crate) unsafe extern "stdcall" fn post_fine_reaction_news(player: usize, reason: u32, reaction: u32, deadline: u32, efeitos: u32) {
    let player = Staff(player);
    if player.is_null() {
        return;
    }
    let k = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player));
    write_usize(G_CONTRACT_LOOKUP_RESULT, k.addr());
    if k.is_null() {
        return;
    }
    let club = read_usize(G_CLUB_TABLE).wrapping_add(k.club().wrapping_mul(club::SIZE));
    if club == 0 {
        return;
    }
    let c = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if c.is_null() {
        return;
    }
    let current = player.club_job();
    if !current.is_null() && !club_has_human_manager(current.addr()) {
        return;
    }
    covered!("cpz_9 news of the reaction to the fine");
    if FINE_NEWS_DRY_RUN.load(Relaxed) {
        FINE_NEWS_WOULD_BUILD.store(true, Relaxed);
        return;
    }
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let nt = local.as_mut_ptr() as usize;
    exe::new_newsitem(nt, 0xbc6, 0);
    set_news_person_slots(nt, 0, player);
    set_news_slot(nt, 4, reason as i8 as u32);
    set_news_slot(nt, 5, reaction as i8 as u32);
    let r = friendly_random(2);
    set_news_slot(nt, 6, r as u32);
    let p = (player.temperament() as i32) + (player.professionalism() as i32) < 0xc
        && (player.loyalty() as i32) < 6
        && player.player().current_reputation() > 0x1482;
    set_news_slot(nt, 7, p as u32);
    set_news_slot(nt, 8, (deadline as u8 == 1) as u32);
    let kind = c.squad_status() & 0xf0;
    set_news_slot(nt, 9, (kind == 0x70) as u32);
    set_news_slot(nt, 0xa, (exe::transfer_manager_get_future_transfer(read_usize(G_TRANSFER_MANAGER), player, (0) as u32) != 0) as u32);
    set_news_slot(nt, 0xb, efeitos as i8 as u32);
    let game = (((player.age() as i8) as i32) > 0x17 && kind == 0x10) || kind == 0x20;
    set_news_slot(nt, 0xc, game as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), nt, club);
}

/// Posts the coach's feedback on a fine: with player and coach both having a record and a nation, and the player having
/// a club, news 0x1394 with the outcome and random(5). SEH frame for the local news item, no destructor.
/// `post_coach_fine_feedback_news(player, coach, outcome)`, called from the fines' daily pass (0x5a5820: the feedback
/// marked as due, more than 30 days at the club and no serious injury; the original leaves the Fine in ecx). Both with
/// a record (`player()`) and a nation (`nation()`), the player with a club (`club_job()`): news 0x1394 (the player and
/// the coach, id and keys; the outcome; random(5)) to the player's club.
/// Original: `post_coach_fine_feedback_news` (0x5a7f20, Fine.cpp, stdcall, ret 0xc).
pub(crate) unsafe extern "stdcall" fn post_coach_fine_feedback_news(player: usize, coach: usize, outcome: u32) {
    let coach = Staff(coach);
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || player.nation().is_null() || player.club_job().is_null() {
        return;
    }
    if coach.is_null() || coach.player().is_null() || coach.nation().is_null() {
        return;
    }
    covered!("cpz_9 news of the coach return");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let nt = local.as_mut_ptr() as usize;
    exe::new_newsitem(nt, 0x1394, 0);
    set_news_person_slots(nt, 0, player);
    set_news_person_slots(nt, 4, coach);
    set_news_slot(nt, 8, outcome as i8 as u32);
    let r = friendly_random(5);
    set_news_slot(nt, 9, r as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), nt, player.club_job());
}

// simplification: the news rolls and goes to the managers’ inboxes (allocates): original only, with the copy taking the branch; without
// news item, both do nothing.

/// Rule: the Discipline Player screen opens for a person with the fine period at 1 (an official warning) and the reason
/// at 0.
///
/// `open_discipline_player_screen(&person)`: `open_screen` with the builder 0x5a83e0, the handler 0x5a8990, single
/// instance, the no-op leave routine 0x5a8f60 and 0; when it opens, parameter 0 = the person's id (the first dword of
/// the record the argument points to), 1 = 1 (the period) and 3 = 0 (the reason).
/// Original: `open_discipline_player_screen` (0x5a8380, Fine.cpp, cdecl).
pub(crate) unsafe extern "C" fn open_discipline_player_screen(person: usize) {
    covered!("tel35_1 open discipline");
    if exe::screenmanager_open_screen(G_SCREEN_MANAGER, 0x5a83e0usize, 0x5a8990usize, 1, 0x5a8f60usize, 0) == 0 {
        return;
    }
    set_screen_param(0, read_u32(person) as usize);
    set_screen_param(1, 1);
    set_screen_param(3, 0);
}

/// Rule: the Discipline Player screen shows the person's name in his club's colours, the sentence with a link to the
/// person, the period chooser ("-", the period, "+"; "-" greyed at a warning, "+" greyed at two weeks), the five
/// reasons (the chosen one in yellow) and Cancel / Confirm.
///
/// `draw_discipline_player_screen()`: the person of parameter 0 (`staff::SIZE` × id into the staff table); with no club
/// (`staff::CLUB_JOB`) nothing is built. Otherwise the period (parameter 1) and, as the reason, the low byte of
/// parameter 2 (the original reads 2, where this routine keeps the "-" widget, not 3 where the handler keeps the
/// reason: a defect kept). The person's background picture (`background_set_staff_picture`, 0, 0); the title: his name
/// (`database_format_staff_name`, 500 bytes, style 1) in the club's kit colours (kit 1); the subtitle "Discipline
/// Player". Area 1 (0x6e, 0x8c)-(0x30c, 0x221), seven columns (2, 20, 2, 10, 2, 4, 3), rows = 0x195 / the height of
/// font 3, kind 2: the sentence with the person's name (a Text with the link 0x7d7 to the person) drawn wrapped from
/// row 0 (font 3, pale grey); two rows below, "Disciplinary action:" (column 1), "-" in column 2 (a grey text at period
/// ≤ 1, otherwise a button id 2), its widget kept in parameter 2, the period's text in column 3 ("Official Warning", or
/// "<n> Week Fine"; in language 10 a fixed text for period 2 and a plain "%d" one otherwise), "+" in column 4 (a grey
/// text at period ≥ 3, otherwise a button id 1); two rows below "Reason For Disciplinary Action:". Area 2, the same
/// rectangle, two columns (2, 17), kind 1: from two rows below, the five reasons (`Fine::reason_text` k, 2000 bytes)
/// as buttons id 3 with data k, the chosen one yellow and the others grey. The menu bar (4, 0) and the button area
/// (0x64, 0x22b)-(0x316, 0x24e) (columns 3, 1; the club's background colour) with "Cancel" (id 4) and "Confirm" (id 5).
/// Original: `draw_discipline_player_screen` (0x5a83e0, Fine.cpp, cdecl).
pub(crate) unsafe extern "C" fn draw_discipline_player_screen() {
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let columns: [u8; 7] = [2, 0x14, 2, 0xa, 2, 4, 3];
    let buttons: [u8; 4] = [3, 1, 2, 0x11];
    let mut tx = [0u32; 8];
    let t = tx.as_mut_ptr() as usize;
    exe::new_text(tx.as_mut_ptr() as *mut usize, 0usize);
    let person = Staff(discipline_person());
    let club = person.club_job().addr();
    if club == 0 {
        exe::drop_text(tx.as_mut_ptr() as *mut usize);
        return;
    }
    covered!("tel35_1 draw discipline");
    let period = get_screen_param(1) as u8 as i8 as i32;
    let reason = get_screen_param(2) as u8;
    exe::background_set_staff_picture(person, 0, 0);
    let (mut fore, mut back) = (0u32, 0u32);
    exe::database_get_club_kit_colours(club, 1, &mut fore, &mut back);
    let mut name = [0u8; 500];
    exe::database_format_staff_name(person, name.as_mut_ptr() as usize, 0x1f4, 1);
    exe::screenmanager_add_screen_title(G_SCREEN_MANAGER, back & 0xffff, fore & 0xffff, name.as_ptr() as usize);
    text(JOB_TEXT, DISCIPLINE_TITLE);
    exe::screenmanager_add_screen_subtitle(G_SCREEN_MANAGER, JOB_TEXT, 1);
    let rows = (0x195 / exe::font_get_height(3)) as u8 as u32;
    let d = current_human_display();
    let area = tel26_add_area(d, [0x6e, 0x8c, 0x30c, 0x221, 7, columns.as_ptr() as u32, rows, 0, 2, 0, u32::MAX]);
    text(JOB_TEXT, 0x9cc08c, 0x64, name.as_ptr());
    exe::text_set_string(t, JOB_TEXT as *const u8);
    exe::text_add_link(t, name.as_ptr(), 0x7d7, person);
    let mut line = 0i32;
    tel35_text_draw_wrapped(t, area, 0x6e, 0x30c, &mut line, 3, tel35_colour(G_GUI_COLOUR_PALE_GREY), 0, 0);
    let mut row = line + 2;
    let pale = tel35_colour(G_GUI_COLOUR_PALE_GREY);
    let grey = tel35_colour(G_GUI_COLOUR_GREY);
    let blue = tel35_colour(G_GUI_COLOUR_DARK_BLUE);
    text(JOB_TEXT, 0x9cc074);
    tel26_area_button([area, 1, row as u32, 1, 0, 1, 3, pale, JOB_TEXT as u32, 0, 0]);
    let minus = if period <= 1 {
        tel26_area_text([area, 2, row as u32, 0x30, blue, 0xc, 3, grey, 0x98ba0c])
    } else {
        tel26_area_button([area, 2, row as u32, 0x30, blue, 0xc, 3, pale, 0x98ba0c, 2, 0])
    };
    set_screen_param(2, minus as i16 as isize as usize);
    if period == 1 {
        text(JOB_TEXT, DISCIPLINE_WARNING);
    } else if exe::langlib_get_language() == 0xa {
        if period == 2 {
            tel26_copy_text(JOB_TEXT as *mut u8, DISCIPLINE_ONE_WEEK_L10 as *const u8);
        } else {
            format(JOB_TEXT, DISCIPLINE_WEEK_FINE_L10, period - 1);
        }
    } else {
        text(JOB_TEXT, DISCIPLINE_WEEK_FINE, period - 1);
    }
    tel26_area_text([area, 3, row as u32, 1, tel35_colour(G_GUI_COLOUR_BLACK), 0xc, 3, pale, JOB_TEXT as u32]);
    if period >= 3 {
        tel26_area_text([area, 4, row as u32, 0x30, blue, 0xc, 3, grey, 0x9afe7c]);
    } else {
        tel26_area_button([area, 4, row as u32, 0x30, blue, 0xc, 3, pale, 0x9afe7c, 1, 0]);
    }
    row += 2;
    text(JOB_TEXT, 0x9cbffc);
    tel26_area_button([area, 1, row as u32, 1, 0, 1, 3, pale, JOB_TEXT as u32, 0, 0]);
    row += 2;
    let reasons = tel26_add_area(d, [0x6e, 0x8c, 0x30c, 0x221, 2, buttons.as_ptr().wrapping_add(2) as u32, rows, 0, 1, 0, u32::MAX]);
    for k in 0..5u8 {
        exe::fine_reason_text(read_usize(G_FINE), k as u32, JOB_TEXT, 0x7d0, 0);
        let colour = if reason != k { grey } else { tel35_colour(G_GUI_COLOUR_YELLOW) };
        tel26_area_button([reasons, 1, row as u32, 1, 0, 1, 3, colour, JOB_TEXT as u32, 3, k as u32]);
        row += 1;
    }
    exe::menubar_build(4, 0);
    let d = current_human_display();
    let bar = tel26_add_area(d, [0x64, 0x22b, 0x316, 0x24e, 2, buttons.as_ptr() as u32, 1, 0, 1, back & 0xffff, u32::MAX]);
    text(JOB_TEXT, 0x98a1a0);
    tel26_area_button([bar, 0, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, 4, 0]);
    text(JOB_TEXT, 0x98a198);
    tel26_area_button([bar, 1, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, 5, 0]);
    exe::drop_text(tx.as_mut_ptr() as *mut usize);
}

/// Rule: on the Discipline Player screen "-" and "+" move the period between a warning and a two-week fine (greying
/// the button at the end), a reason click colours it yellow, Confirm fines the person and closes, Cancel closes.
///
/// `discipline_player_screen_input(item)`: in a network game (`[0xb77c84]`) the pending command argument is cleared and
/// -9 comes back. The widget's id (`tel26_item_id`): 2 ("-"): the period (parameter 1) goes down while above 1 and is
/// written back; the "-" widget (parameter 2) gets flags 6, grey and data 0 when the period reaches 1; the period text
/// (the next widget) is rewritten; "+" (the one after) gets flags 2, pale grey and id 1; redraw, 0. 1 ("+"): the period
/// goes up while below 3; "-" gets flags 2, pale grey and id 2; the text; "+" gets flags 6, grey and data 0 when it
/// reaches 3; redraw, 0. 3 (a reason): the widget's data k; the five reason widgets (parameter 2 + 4 ...) recoloured,
/// yellow the chosen one (k above 3 selects the fifth) and grey the others; parameter 3 = k; redraw, 0. 5 (Confirm):
/// `Fine::fine_player(person, period, reason)`, -9. 4 (Cancel): -9. Otherwise the menu bar's command, then its object
/// link.
/// Original: `discipline_player_screen_input` (0x5a8990, Fine.cpp, cdecl).
pub(crate) unsafe extern "C" fn discipline_player_screen_input(raw: u32) -> i32 {
    let person = discipline_person();
    let mut period = get_screen_param(1) as i32;
    let reason = get_screen_param(3);
    if read_u32(TEL35_NETWORK_FLAG) != 0 {
        write_u32(G_PENDING_COMMAND_ARG, 0);
        return -9;
    }
    let item = raw as i16;
    let sm = G_SCREEN_MANAGER;
    match tel26_item_id(item) {
        2 => {
            covered!("tel35_1 discipline minus");
            if period > 1 {
                period -= 1;
            }
            set_screen_param(1, period as usize);
            let mut w = get_screen_param(2) as u32;
            if period <= 1 {
                exe::screenmanager_set_widget_flags(sm, w as usize, 6);
                exe::screenmanager_set_widget_text_colour(sm, w, tel35_colour(G_GUI_COLOUR_GREY));
                exe::screenmanager_set_widget_data(sm, w, 0usize);
            }
            w = w.wrapping_add(1);
            discipline_period_text(period);
            exe::screenmanager_set_widget_text(sm, w, JOB_TEXT);
            w = w.wrapping_add(1);
            exe::screenmanager_set_widget_flags(sm, w as usize, 2);
            exe::screenmanager_set_widget_text_colour(sm, w, tel35_colour(G_GUI_COLOUR_PALE_GREY));
            exe::screenmanager_set_widget_id(sm, w, 1);
        }
        1 => {
            covered!("tel35_1 discipline plus");
            if period < 3 {
                period += 1;
            }
            set_screen_param(1, period as usize);
            let mut w = get_screen_param(2) as u32;
            exe::screenmanager_set_widget_flags(sm, w as usize, 2);
            exe::screenmanager_set_widget_text_colour(sm, w, tel35_colour(G_GUI_COLOUR_PALE_GREY));
            exe::screenmanager_set_widget_id(sm, w, 2);
            w = w.wrapping_add(1);
            discipline_period_text(period);
            exe::screenmanager_set_widget_text(sm, w, JOB_TEXT);
            w = w.wrapping_add(1);
            if period >= 3 {
                exe::screenmanager_set_widget_flags(sm, w as usize, 6);
                exe::screenmanager_set_widget_text_colour(sm, w, tel35_colour(G_GUI_COLOUR_GREY));
                exe::screenmanager_set_widget_data(sm, w, 0usize);
            }
        }
        3 => {
            covered!("tel35_1 discipline reason");
            let k = tel26_item_value(item);
            let chosen = k.min(4);
            let first = (get_screen_param(2) as u32).wrapping_add(4);
            for j in 0..5u32 {
                let colour = if j == chosen { G_GUI_COLOUR_YELLOW } else { G_GUI_COLOUR_GREY };
                exe::screenmanager_set_widget_text_colour(sm, first.wrapping_add(j), tel35_colour(colour));
            }
            set_screen_param(3, k as usize);
        }
        5 => {
            covered!("tel35_1 discipline confirm");
            exe::fine_fine_player(read_usize(G_FINE), person, period as u32, reason as u32);
            return -9;
        }
        4 => return -9,
        _ => return manager_menu_bar(raw),
    }
    exe::screenmanager_redraw_screen(sm, 0, 0);
    0
}

/// Comparer for `open_discipline_player_screen`.
pub(crate) unsafe extern "C" fn compare_open_discipline_player_screen(person: usize) {
    // simplification: opening a screen does not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(usize)>(IDX_OPEN_DISCIPLINE_PLAYER_SCREEN)(person)
}

/// Comparer for `draw_discipline_player_screen`: the screen side by side over the display list.
pub(crate) unsafe extern "C" fn compare_draw_discipline_player_screen() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_DRAW_DISCIPLINE_PLAYER_SCREEN);
    compare_by_display_list_with("Discipline Player screen (draw_discipline_player_screen)", &[], || o(), || draw_discipline_player_screen());
}

/// Comparer for `discipline_player_screen_input`.
pub(crate) unsafe extern "C" fn compare_discipline_player_screen_input(item: u32) -> i32 {
    // simplification: the fine, the redraw and the menu bar commands do not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(u32) -> i32>(IDX_DISCIPLINE_PLAYER_SCREEN_INPUT)(item)
}

/// `Text::draw_wrapped(slot, left, right, &line, font, colour, style, flags)` (0x4aeaf0, thiscall, ret 0x20): lays a
/// Text's words out as area rows from `line` on, advancing it.
pub(crate) unsafe fn tel35_text_draw_wrapped(text: usize, area: u32, left: i32, right: i32, line: *mut i32, font: u32, colour: u32, style: u32, flags: u32) -> i32 {
    exe::text_draw_wrapped(text, area, left, right, line, font, colour, style, flags)
}

/// The person of screen parameter 0 (a staff id): the staff table entry.
pub(crate) unsafe fn discipline_person() -> usize {
    read_usize(G_STAFF_TABLE).wrapping_add((get_screen_param(0) as u32).wrapping_mul(staff::SIZE as u32) as usize)
}

/// The fine period's text into the screens' text buffer: 1 "Official Warning", otherwise "<n> Week Fine" with
/// n = period − 1 (langlib).
pub(crate) unsafe fn discipline_period_text(period: i32) {
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if period == 1 {
        text(JOB_TEXT, DISCIPLINE_WARNING);
    } else {
        text(JOB_TEXT, DISCIPLINE_WEEK_FINE, period - 1);
    }
}

/// Fine.cpp's discipline texts: "Discipline Player", "Official Warning", "<%d - Fine period> Week Fine" and the
/// language-10 variants (a plain "%d" week text and a fixed one-week text).
pub(crate) const DISCIPLINE_TITLE: usize = 0x9cc0e8;

pub(crate) const DISCIPLINE_WARNING: usize = 0x9cc060;

pub(crate) const DISCIPLINE_WEEK_FINE: usize = 0x9cc01c;

pub(crate) const DISCIPLINE_WEEK_FINE_L10: usize = 0x9cc03c;

pub(crate) const DISCIPLINE_ONE_WEEK_L10: usize = 0x9cc050;

/// Reads the Fine manager from the save's "fine.dat": without a save or the item, 0. The fine count (dword), a new list
/// (`operator new(0xe)` and `LLIST::LLIST`, null when the allocation fails) in +0 with that many 14-byte fines; the
/// length of the per-club fine count table (dword), the table (`malloc`, not checked) in +8 and its bytes; a second new
/// list in +4 with the coach feedback count (dword) of 17-byte records. The item closed, 1. A short read closes the
/// item and answers 0 (what was built stays: the constructor destroys the lists and builds new ones).
/// Original: `Fine::load` (0x5a5180, Fine.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fine_load(this: usize, save: usize) -> u8 {
    if save == 0 {
        return 0;
    }
    let mut z = exe::zopen(save, FINE_DAT, 0, 0x16, 4);
    if z == 0 {
        return 0;
    }
    covered!("sx09c_2 load fine.dat");
    let mut count = 0i32;
    if exe::zread(&mut count as *mut i32 as usize, 4, 1, z) != 1 {
        exe::zclose(&mut z);
        return 0;
    }
    write_usize(this, club_history_new_list());
    if !fine_read_records(z, read_usize(this), count, 0xe) {
        exe::zclose(&mut z);
        return 0;
    }
    let mut length = 0u32;
    if exe::zread(&mut length as *mut u32 as usize, 4, 1, z) != 1 {
        exe::zclose(&mut z);
        return 0;
    }
    let counts = exe::crt_malloc(length);
    write_usize(this + 8, counts); // sx09c_2: the per-club fine counts
    if exe::zread(counts, 1, length, z) != length {
        exe::zclose(&mut z);
        return 0;
    }
    write_usize(this + 4, club_history_new_list());
    let mut reports = 0i32;
    if exe::zread(&mut reports as *mut i32 as usize, 4, 1, z) != 1 || !fine_read_records(z, read_usize(this + 4), reports, 0x11) {
        exe::zclose(&mut z);
        return 0;
    }
    exe::zclose(&mut z);
    1
}

/// Comparer for `fine_load`: it reads the save item and allocates, so it cannot run twice; only the original runs.
/// The copy is proven by loading the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_fine_load(this: usize, save: usize) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_FINE_LOAD)(this, save)
}

/// Writes the Fine manager to the save's "fine.dat": the fine count (the list's i16 as a dword), the 14-byte fines,
/// the club count (`G_CLUB_COUNT`, the global itself), the per-club fine count table (that many bytes), the coach
/// feedback count and its 17-byte records; the item closed, 1. Without a save (line 0x109) or the item (0x111): the
/// Fine.cpp "Error" box and 0. A short write or a missing node: the box (lines 0x119, 0x123, 0x129, 0x132, 0x13a,
/// 0x143, 0x14d, 0x153), the item closed and 0.
/// Original: `Fine::save` (0x5a53d0, Fine.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fine_save(this: usize, save: usize) -> u8 {
    if save == 0 {
        show_error_box(FINE_CPP_PATH, 0x109);
        return 0;
    }
    let mut z = exe::zopen(save, FINE_DAT, 1, 0x16, 4);
    if z == 0 {
        show_error_box(FINE_CPP_PATH, 0x111);
        return 0;
    }
    covered!("sx09c_2 save fine.dat");
    let write = |z: usize| -> Result<(), u32> {
        let fines = Llist(read_usize(this));
        let n = fines.count() as i32;
        if exe::zwrite(&n as *const i32 as usize, 4, 1, z) != 1 {
            return Err(0x119);
        }
        fine_write_records(z, fines, 0xe, 0x123, 0x129)?;
        if exe::zwrite(G_CLUB_COUNT, 4, 1, z) != 1 {
            return Err(0x132);
        }
        if exe::zwrite(read_usize(this + 8), 1, read_u32(G_CLUB_COUNT), z) != read_u32(G_CLUB_COUNT) { // sx09c_2: the fine counts
            return Err(0x13a);
        }
        let feedback = Llist(read_usize(this + 4));
        let n = feedback.count() as i32;
        if exe::zwrite(&n as *const i32 as usize, 4, 1, z) != 1 {
            return Err(0x143);
        }
        fine_write_records(z, feedback, 0x11, 0x14d, 0x153)
    };
    let r = write(z);
    if let Err(row) = r {
        show_error_box(FINE_CPP_PATH, row);
    }
    exe::zclose(&mut z);
    r.is_ok() as u8
}

/// Comparer for `fine_save`: it writes into the save container, so it cannot run twice; only the original runs. The
/// copy is proven by the save proof (the .qst written with and without the batch, item by item).
pub(crate) unsafe extern "thiscall" fn compare_fine_save(this: usize, save: usize) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_FINE_SAVE)(this, save)
}

/// Reads `count` records of `size` bytes from the open save item into the list `list` (`LLIST::add_tail` each); false at
/// the first short read (the records read so far stay in the list).
pub(crate) unsafe fn fine_read_records(z: usize, list: usize, count: i32, size: u32) -> bool {
    let mut record = [0u8; 0x11];
    for _ in 0..count.max(0) {
        if exe::zread(record.as_mut_ptr() as usize, size, 1, z) != 1 {
            return false;
        }
        exe::llist_add_tail(list, record.as_ptr() as usize, size);
    }
    true
}

/// Writes the records of `list` (from its head, `count` re-read each step) to the open save item, `size` bytes each;
/// the line of the "Error" box when a node is missing (`missing`) or a write is short (`short`).
pub(crate) unsafe fn fine_write_records(z: usize, list: Llist, size: u32, missing: u32, short: u32) -> Result<(), u32> {
    list.set_cursor(list.head());
    let mut k = 0i32;
    while k < list.count() as i32 {
        let record = exe::llist_get_next(list);
        if record == 0 {
            return Err(missing);
        }
        if exe::zwrite(record, size, 1, z) != 1 {
            return Err(short);
        }
        k += 1;
    }
    Ok(())
}

/// The save item "fine.dat".
pub(crate) const FINE_DAT: usize = 0x9ca1d4;

/// The source path of Fine.cpp in the "Error" box ("E:\dev\CM3\cm3 00-01\cm3\code\Fine.cpp").
pub(crate) const FINE_CPP_PATH: usize = 0x9ca1e0;

/// Halves the club's count of player fines (at the new season): the signed byte × 0.5 (`rdata::F64_0_5`), truncated
/// (`ftol`). A null club: nothing.
/// Original: `Fine::halve_club_fine_count` (0x5a5930, Fine.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn halve_club_fine_count(this: usize, club: usize) {
    if club == 0 {
        return;
    }
    let e = club_fine_count(this, club);
    write_u8(e, ftol(read_i8(e) as f64 * read_f64(rdata::F64_0_5)) as u8);
}

/// Clears the club's count of player fines (when its manager leaves). A null club: nothing.
/// Original: `Fine::clear_club_fine_count` (0x5a5960, Fine.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn clear_club_fine_count(this: usize, club: usize) {
    if club == 0 {
        return;
    }
    write_u8(club_fine_count(this, club), 0);
}

/// Comparer for `halve_club_fine_count`: side by side over the club's byte.
pub(crate) unsafe extern "thiscall" fn compare_halve_club_fine_count(this: usize, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_HALVE_CLUB_FINE_COUNT);
    if club == 0 {
        return o(this, club);
    }
    let e = club_fine_count(this, club);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e, 1)], || o(this, club), || halve_club_fine_count(this, club));
    SCOREBOARD.record(same, || format!("halve_club_fine_count(club {:#x}) original={:x?} rust={:x?}", club, mo, mr));
}

/// Comparer for `clear_club_fine_count`: side by side over the club's byte.
pub(crate) unsafe extern "thiscall" fn compare_clear_club_fine_count(this: usize, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CLEAR_CLUB_FINE_COUNT);
    if club == 0 {
        return o(this, club);
    }
    let e = club_fine_count(this, club);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e, 1)], || o(this, club), || clear_club_fine_count(this, club));
    SCOREBOARD.record(same, || format!("clear_club_fine_count(club {:#x}) original={:x?} rust={:x?}", club, mo, mr));
}

/// Writes the headline or the body of news item 6020 (0x1784): the board's warning about a manager who fines his
/// players too often.
///
/// `write_board_fine_warning_news_text(news, full, out)`: the headline "The board make concerns known" (0x9cba54); the
/// body by the news item's slot 0 (`exe::newsitem_get_slot`): set, the first warning ("The board are concerned that
/// your frequent fining of players will damage the squads morale...", 0x9cbb3c), clear, the last one ("...we may be
/// forced to look for a new manager", 0x9cba74). Formatted into `NEWS_TEXT_BUFFER` and set as the text of `out`
/// (`exe::text_set_string`).
/// Original: `write_board_fine_warning_news_text` (0x5a7ed0, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_board_fine_warning_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let template = if full == 0 {
        0x9cba54 // "The board make concerns known"
    } else if exe::newsitem_get_slot(news, 0) != 0 { // sx09b_8: the first warning
        covered!("sx09b_8 board fine warning, the first");
        0x9cbb3c
    } else {
        covered!("sx09b_8 board fine warning, the last");
        0x9cba74
    };
    story_lang!(NEWS_TEXT_BUFFER, template);
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
}

/// Comparer for `write_board_fine_warning_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_board_fine_warning_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_BOARD_FINE_WARNING_NEWS_TEXT);
    let what = || format!("write_board_fine_warning_news_text(news {:#x}, full {})", news, full);
    compare_text_writer(out, || o(this, news, full, out), |t| write_board_fine_warning_news_text(this, news, full, t), what);
}

/// The club's fine count: the byte of the club (by its id) in the Fine object's per-club table (the pointer at +8).
pub(crate) unsafe fn club_fine_count(this: usize, club: usize) -> usize {
    read_usize(this + 8).wrapping_add(read_usize(club)) // +8: the per-club fine count table
}

/// Drops the first expired fine and, when a coach feedback is due, posts it.
///
/// `Fine::daily_update()`: the fine list (the 14-byte records at `[this]`) from its head: the first of the first
/// `count` records whose date (+6) today is past (`exe::date_operator_3e` on `G_CURRENT_DATE`) leaves the list
/// (`exe::llist_remove`); a record walk that runs out of nodes ends the whole pass. Then the coach feedback list (the
/// 17-byte records at `[this + 4]`) from its head: the first of the first `count` records whose date (+9) today is
/// past: when the person of +0 (the club's assistant manager when the fine was recorded) joined his club more than 30
/// days ago (`exe::date_days_since` on `date_joined_club()`) and his injury status (`exe::injury_get_player_injury_status`
/// on `G_INJURY`) is not 2, `post_coach_fine_feedback_news(+0, the player of +4, the outcome byte +8)`; then the
/// feedback list removes the node whose data equals, byte for byte, the original's stale stack slot (see below), and
/// the pass ends.
///
/// Defect of the original: the removal of the feedback record passes a stack slot that still holds the last fine the
/// first walk looked at (freed already when it was the expired one), or the Fine object itself when the fine list was
/// empty, instead of the feedback record. `LLIST::remove` compares node data byte for byte, so the feedback record
/// stays and its news is posted again every day while the conditions hold. The copy passes the same slot.
/// Original: `Fine::daily_update` (0x5a5820, Fine.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn fine_daily_update(this: usize) {
    let fines = Llist(read_usize(this));
    fines.set_cursor(fines.head());
    let mut last_fine = this; // the original's stack slot: `push ecx` (this), then each fine the walk reads
    if fines.count() > 0 {
        let mut k = 0i32;
        loop {
            let fine = exe::llist_get_next(fines);
            last_fine = fine;
            if fine == 0 {
                return;
            }
            if exe::date_operator_3e(G_CURRENT_DATE, read_u32(fine + 6), read_u32(fine + fine_record::END_DATE_LEAP_YEAR)) != 0 { // +6: the fine's end date
                covered!("sx09c_1 expired fine dropped");
                exe::llist_remove(fines, fine);
                break;
            }
            k += 1;
            if k >= fines.count() as i32 {
                break;
            }
        }
    }
    let feedback = Llist(read_usize(this + 4));
    feedback.set_cursor(feedback.head());
    if feedback.count() <= 0 {
        return;
    }
    let mut k = 0i32;
    loop {
        let entry = exe::llist_get_next(feedback);
        if entry == 0 {
            return;
        }
        if exe::date_operator_3e(G_CURRENT_DATE, read_u32(entry + 9), read_u32(entry + coach_fine_feedback::REPORT_DATE_LEAP_YEAR)) != 0 { // +9: the report date
            let first = staff_at(read_i32(entry) as isize); // +0: the club's assistant manager at the fine
            let player = staff_at(read_i32(entry + 4) as isize); // +4: the fined player
            if exe::date_days_since(G_CURRENT_DATE, first.date_joined_club() as u32, first.date_joined_club_leap_year() as u32) > 0x1e
                && exe::injury_get_player_injury_status(read_usize(G_INJURY), first) != 2 { // sx09c_1: the report is posted
                covered!("sx09c_1 coach feedback posted");
                post_coach_fine_feedback_news(first.addr(), player.addr(), read_u8(entry + 8) as u32);
            }
            exe::llist_remove(feedback, last_fine); // the original's defect: the stale slot, not `entry`
            return;
        }
        k += 1;
        if k >= feedback.count() as i32 {
            return;
        }
    }
}

/// Comparer for `fine_daily_update`: it frees list nodes and posts news, so only the original runs; the plan is
/// checked afterwards: the fine list loses one node exactly when the walk finds an expired fine (counted before), and
/// the feedback list keeps its nodes when none is due.
pub(crate) unsafe extern "thiscall" fn compare_fine_daily_update(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FINE_DAILY_UPDATE);
    let due = |list: Llist, date: usize| {
        let mut node = list.head();
        let mut k = 0i32;
        while node != 0 && k < list.count() as i32 {
            let d = read_usize(node + llist_node::DATA);
            if exe::date_operator_3e(G_CURRENT_DATE, read_u32(d + date), read_u32(d + date + 4)) != 0 {
                return true;
            }
            node = read_usize(node + llist_node::NEXT);
            k += 1;
        }
        false
    };
    let (fines, feedback) = (Llist(read_usize(this)), Llist(read_usize(this + 4)));
    let (n1, n2) = (fines.count(), feedback.count());
    let (expired, report) = (due(fines, 6), due(feedback, 9));
    o(this);
    let ok = fines.count() == n1 - expired as i16 && (report || feedback.count() == n2);
    SCOREBOARD.record(ok, || format!("fine_daily_update: fines {} -> {} (expired {}), feedback {} -> {} (due {})",
        n1, fines.count(), expired, n2, feedback.count(), report));
}

/// Builds the Fine manager: the fine list and the coach feedback list, from the save's fine.dat (`Fine::load`) or new
/// and empty, and the per-club fine count table.
///
/// `Fine::Fine(save)`: both list pointers null; with a save, `Fine::load` (`FN_FINE_LOAD`); when it answers, nothing else (it built the
/// lists and the table). Otherwise (no save, or the load failed): with a save, the lists the load may have left are
/// destroyed (`LLIST::~LLIST` and `operator delete`, the pointers kept), and in both cases two new empty lists
/// (`operator new(0xe)` and `LLIST::LLIST`, null when the allocation fails) and the fine count table: one zeroed byte
/// per club (`calloc(G_CLUB_COUNT, 1)`) in +8. Returns the object.
/// Original: `Fine::Fine` (0x5a4fc0, Fine.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_fine(this: usize, save: usize) -> usize {
    write_usize(this, 0);
    write_usize(this + 4, 0);
    if save != 0 {
        let load: unsafe extern "thiscall" fn(usize, usize) -> u8 = core::mem::transmute(FN_FINE_LOAD);
        if load(this, save) != 0 {
            return this;
        }
        covered!("sx09c_1 fine.dat not loaded");
        for field in [0usize, 4] {
            let list = read_usize(this + field);
            if list != 0 {
                exe::drop_llist(list);
                exe::crt_operator_delete(list);
            }
        }
    }
    write_usize(this, club_history_new_list()); // the fine list
    write_usize(this + 4, club_history_new_list()); // the coach feedback list
    write_usize(this + 8, exe::crt_calloc(read_u32(G_CLUB_COUNT), 1)); // sx09c_1: the per-club fine counts
    this
}

/// Comparer for `new_fine`: it allocates (and, with a save, reads the save item), so it cannot run twice; only the
/// original runs. The copy is proven by the new career (Rust mode).
pub(crate) unsafe extern "thiscall" fn compare_new_fine(this: usize, save: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_FINE)(this, save)
}

/// Frees the Fine manager's data: each list present (`LLIST::~LLIST` and `operator delete`) and the fine count table
/// (`free`), each pointer set to null.
/// Original: `Fine::free_data` (0x5a5120, Fine.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn fine_free_data(this: usize) {
    for field in [0usize, 4] {
        let list = read_usize(this + field);
        if list != 0 {
            exe::drop_llist(list);
            exe::crt_operator_delete(list);
            write_usize(this + field, 0);
        }
    }
    let counts = read_usize(this + 8);
    if counts != 0 {
        exe::crt_free(counts);
        write_usize(this + 8, 0);
    }
}

/// Comparer for `fine_free_data`: it frees, so it cannot run twice; only the original runs, and the three pointers must
/// end null.
pub(crate) unsafe extern "thiscall" fn compare_fine_free_data(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FINE_FREE_DATA)(this);
    SCOREBOARD.record(read_usize(this) == 0 && read_usize(this + 4) == 0 && read_usize(this + 8) == 0,
        || format!("fine_free_data({:#x}): pointers left {:#x} {:#x} {:#x}", this, read_usize(this), read_usize(this + 4), read_usize(this + 8)));
}

/// `Fine::load` (0x5a5180, Fine.cpp; thiscall(fine, save), ret 4, the answer in al): reads fine.dat (sx09c_2).
pub(crate) const FN_FINE_LOAD: usize = 0x5a5180;

/// Whether the fined player accepts the fine as fair (1) or contests it (0).
///
/// `Fine::is_fine_justified(player, period, reason)`, from `fine_player` only. Without a club or a contract: 1. A fine
/// still running for the same player (`[this]` list, the date at +6 after today): one he did not accept (+5 = 0) makes
/// this one unfair (0); one he accepted, unfair when random(professionalism) is 0. Then by reason:
/// - 1 and 5: a press story, AWOL, missed training (reason up to 3), a fitness incident (1, 2) or a sulking star
///   (contract morale below −25, work rate and professionalism below 10, reputation over his club's + 250): fair. Else
///   the last match in 8 weeks: a booking for an offence 1, 2, 4, 5, 6 or 8 (reason 1), a violent sending-off
///   (0xb, 0xc), two bookings (up to reason 2) or a straight red (up to reason 3): fair; a match of other clubs:
///   unfair. Then reason 1 with temperament + pressure above random(50): fair; finally random(100) = 0: fair.
/// - 2: the last match's violent sending-off or straight red: fair; otherwise unfair.
/// - 3: the last match's violent sending-off: fair; otherwise unfair.
/// - 4: the last match rating (`fine_rating_justified`).
/// - other: unfair.
///
/// The two team blocks of the local match record are built and destroyed as the original does
/// (`exe::crt_vector_constructor_iterator`), and the local fixture list emptied (`exe::drop_llist`).
/// Defects of the original: the fixture search gets today's year in a dword whose upper word is the contract pointer's
/// (kept), and the start day and year in registers with leftover upper words (the copy passes the words; the search
/// reads only them); the match record is read without checking the result.
/// Original: `Fine::is_fine_justified` (0x5a69b0, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn is_fine_justified(this: usize, player: usize, period: u32, reason: u32) -> u8 {
    let _ = period;
    let player = Staff(player);
    let reason = reason as u8 as i8;
    let mut record = [0u32; 0x360]; // the 0xd7a-byte match record
    let record = MatchRecord(record.as_mut_ptr() as usize);
    let sides = record.addr() + match_record::HOME_TEAM;
    exe::crt_vector_constructor_iterator(sides, FINE_MATCH_TEAM_SIZE as u32, 2, 0x453c30usize, 0x453c10usize);
    let mut list = [0u8; 14];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    let verdict = fine_verdict(this, player, reason, l, record);
    exe::drop_llist(l);
    exe::crt_vector_destructor_iterator(sides, FINE_MATCH_TEAM_SIZE as u32, 2, 0x453c10usize);
    verdict as u8
}

/// Comparer for `is_fine_justified`: side by side (the random generator restored between the two, the copy's draws not
/// counted); the answer and the generator's state must match.
pub(crate) unsafe extern "thiscall" fn compare_is_fine_justified(this: usize, player: usize, period: u32, reason: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32) -> u8>(IDX_IS_FINE_JUSTIFIED);
    let (r, n, same, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, player, period, reason),
        || crate::rng::without_counting(|| is_fine_justified(this, player, period, reason)));
    SCOREBOARD.record(same && r == n, || format!("is_fine_justified(reason {}) original {} rust {} rng equal {}", reason as u8 as i8, r, n, same));
    r
}

/// Fines a player of a club for `period` weeks for `reason`, from the AI manager's discipline (AWOL) and the
/// Discipline screen.
///
/// `Fine::fine_player(player, period, reason)`: a player with a sheet, a valid id, a contract
/// (`exe::contract_manager_get_contract`, on `G_CONTRACT_LOOKUP_RESULT`) and a club contract
/// (`exe::contract_manager_get_contract_for_club`); reason 0 or 1 for a player absent without leave
/// (`exe::awol_is_player_awol`) becomes 5 (its low byte). Whether he finds it fair (`Fine::is_fine_justified`):
/// - fair: `fine_fair`;
/// - unfair: the board (`fine_unfair_board`; when it acts the fine stops there) and the player (`fine_unfair_player`).
/// Finally a 14-byte record in the list at `this`: the player, the reason, the verdict and today + `period` weeks.
///
/// Defects of the original: the effects byte goes to the news in a dword whose upper bytes are never set (the news
/// reads the byte); with no manager manager the original reads address 0 (never happens).
/// Original: `Fine::fine_player` (0x5a5980, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn fine_player(this: usize, player: usize, period: u32, reason: u32) {
    let mut date: RawDate = [0; 8];
    date_default(&mut date);
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || read_i32(player.addr()) >= read_i32(G_STAFF_COUNT) {
        return;
    }
    let cm = read_usize(G_CONTRACT_MANAGER);
    let k = exe::contract_manager_get_contract(cm, player);
    write_usize(G_CONTRACT_LOOKUP_RESULT, k);
    if k == 0 {
        return;
    }
    let club = club_at(Contract(k).club() as isize);
    if club.is_null() {
        return;
    }
    let k = exe::contract_manager_get_contract(cm, player); // looked up again, as the original
    write_usize(G_CONTRACT_LOOKUP_RESULT, k);
    let club_id = read_u32(club_at(Contract(k).club() as isize).addr());
    let contract = Contract(exe::contract_manager_get_contract_for_club(cm, player, club));
    if contract.is_null() {
        return;
    }
    let mut reason = reason;
    if reason as u8 <= 1 && exe::awol_is_player_awol(read_usize(G_AWOL), player, 0) != 0 {
        reason = (reason & !0xff) | 5; // sx09c_7: absent without leave
    }
    let justified: unsafe extern "thiscall" fn(usize, usize, u32, u32) -> u8 = core::mem::transmute(FN_FINE_IS_FINE_JUSTIFIED);
    let fair = justified(this, player.addr(), period, reason);
    covered!("sx09c_7 fine");
    if fair != 0 {
        fine_fair(this, player, club, contract, period, reason);
    } else if !fine_unfair_board(club, club_id, period, reason, read_usize(this + 8)) || !fine_unfair_player(player, club, period, reason) {
        return;
    }
    let mut t = [0u8; 8];
    let d = exe::date_add_weeks(G_CURRENT_DATE, &mut t, period);
    date_assign(&mut date, d);
    let mut rec = [0u8; 0xe];
    rec[..4].copy_from_slice(&read_u32(player.addr()).to_le_bytes());
    rec[4] = reason as u8;
    rec[5] = fair;
    rec[6..].copy_from_slice(&date);
    exe::llist_add_tail(read_usize(this), rec.as_ptr() as usize, 0xe); // sx09c_7: the fine recorded
}

/// Comparer for `fine_player`: only the original runs (the fine moves the squad, the board, the news and the
/// disputes); its list at `this` must grow by at most one record.
pub(crate) unsafe extern "thiscall" fn compare_fine_player(this: usize, player: usize, period: u32, reason: u32) {
    let fines = read_usize(this);
    let before = read_i16(fines + llist::COUNT);
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_FINE_PLAYER)(this, player, period, reason);
    let after = read_i16(fines + llist::COUNT);
    SCOREBOARD.record(after == before || after == before.wrapping_add(1), || format!("fine_player: fines {} -> {}", before, after));
}

/// Reason 4: the last match rating (`player_stats_entry::LAST_RATING` & 0xf of the player's stats row): none, not
/// justified; below 4, justified; 4 with up to reason 2 and 5 with up to reason 1, justified; otherwise not.
pub(crate) unsafe fn fine_rating_justified(player: Staff, reason: i8) -> bool {
    let sheet = player.player();
    if sheet.is_null() {
        return false;
    }
    let stats = read_usize(read_usize(G_PLAYER_STATS) + player_stats_fields::PLAYER_ENTRIES).wrapping_add((read_u32(sheet.addr()) as usize).wrapping_mul(0x27)); // the stats rows
    if stats == 0 {
        return false;
    }
    let rating = read_u8(stats + player_stats_entry::LAST_RATING) & 0xf;
    if rating == 0 {
        return false;
    }
    rating < 4 || (rating == 4 && reason <= 2) || (rating == 5 && reason <= 1) // sx09c_8: a poor rating
}

/// The body of `is_fine_justified` between the construction and the destruction of its locals.
pub(crate) unsafe fn fine_verdict(this: usize, player: Staff, reason: i8, list: usize, record: MatchRecord) -> bool {
    if player.club_job().is_null() {
        return true;
    }
    let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    if contract == 0 {
        return true;
    }
    covered!("sx09c_8 fine verdict");
    let fines = read_usize(this);
    list_rewind(fines);
    let mut k = 0i32;
    while k < read_i16(fines + llist::COUNT) as i32 {
        let e = exe::llist_get_next(fines);
        if e == 0 {
            break;
        }
        if read_u32(e) == read_u32(player.addr()) {
            let (day, year) = (read_i16(e + 6), read_u16(e + 8));
            let today_year = read_u16(G_CURRENT_DATE_YEAR);
            if year > today_year || (year == today_year && day > read_i16(G_CURRENT_DATE)) {
                if read_u8(e + 5) == 0 {
                    return false; // sx09c_8: a running fine he contested
                }
                if exe::utils_random(player.professionalism() as i32) == 0 {
                    return false;
                }
            }
        }
        k += 1;
    }
    match reason {
        1 | 5 => {
            if let Some(v) = fine_conduct_justified(player, contract, reason, list, record) {
                return v;
            }
            if reason == 1 && player.temperament() as i32 + player.pressure() as i32 > exe::utils_random(0x32) {
                return true;
            }
            exe::utils_random(100) == 0
        }
        2 | 3 => fine_cards_justified(player, contract, reason, list, record),
        4 => fine_rating_justified(player, reason),
        _ => false,
    }
}

/// A fair fine: the players of the squad lose contract flag 2 (random(professionalism) ≠ 0); unless the player's
/// professionalism and the reason make it certain (above 2 with reason 2 or 3, above 4 with reason 1) and
/// random(professionalism) = 0, he shrugs it off (`fine_shrugged_off`); otherwise the effects (`fine_effects`), the news
/// (reaction 2, the effects) and, after a training-state change at a human club with an assistant whose rating
/// random() beats random(6) + 5, a 17-byte record in the list at `this` + 4: the assistant, the player, the change and
/// today + random(5) + 2 days.
pub(crate) unsafe fn fine_fair(this: usize, player: Staff, club: Club, contract: Contract, period: u32, reason: u32) {
    let cm = read_usize(G_CONTRACT_MANAGER);
    for k in 0..50 {
        let q = club.squad(k);
        if q != 0 && q != player.addr() {
            let qc = exe::contract_manager_get_contract_for_club(cm, q, club);
            if qc != 0 && exe::staff_contract_get_flags(qc) & 2 != 0 && exe::utils_random(player.professionalism() as i32) != 0 {
                exe::staff_contract_clear_flags(qc, 2);
            }
        }
    }
    let prof = player.professionalism();
    let r = reason as u8;
    let certain = (prof > 2 && r == 2) || (prof > 4 && r == 1) || (prof > 2 && r == 3);
    if !certain && exe::utils_random(prof as i32) == 0 {
        fine_shrugged_off(player, club, contract, period, reason);
        return;
    }
    covered!("sx09c_7 fair fine effects");
    let (effects, change) = fine_effects(player, club, contract, period as u8 as i8 as i32, r);
    fine_reaction_news(player, reason, 2, period, effects as u32);
    if change == 0 || exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
        return;
    }
    let assistant = club.assistant_manager();
    if assistant == 0 {
        return;
    }
    let np = Staff(assistant).non_player();
    if np.is_null() {
        return;
    }
    let r = exe::utils_random(exe::non_player_attribute_rating(np, np.man_handling() as i8) as i32);
    if r <= exe::utils_random(6) + 5 {
        return;
    }
    let mut rec = [0u8; 0x11];
    let p = rec.as_mut_ptr() as usize;
    let mut date: RawDate = [0; 8];
    date_default(&mut date);
    write_u32(p, read_u32(assistant));
    write_u32(p + 4, read_u32(player.addr()));
    write_u8(p + 8, change);
    let mut t = [0u8; 8];
    let d = exe::date_add_days(G_CURRENT_DATE, t.as_mut_ptr() as usize, (exe::utils_random(5) + 2) as u32);
    date_assign(&mut date, d);
    rec[9..].copy_from_slice(&date);
    exe::llist_add_tail(read_usize(this + 4), p, 0x11);
}

/// An unfair fine, the board's side: the club's fine count (byte per club in the array at `this` + 8, up to 100, never
/// negative) goes up; at a human club with random(3) ≠ 0 the manager's loyalty drops by random(period + 1) (at least 1).
/// With the board's confidence below 4250: above the chairman's threshold (patience / 4 + 5, or 8) the board acts and
/// the fine stops here (false): with a chairman, for reason 0 one fine over the threshold queues the departure record
/// (6 bytes: 1, 8, the club, in the list at manager manager + 4, flag 2 on the board row) and posts the news (0);
/// otherwise confidence −100 × the chairman's discipline (no chairman: −500), staff and fourth confidence −250 and the
/// news (0). At the threshold: −100 on the two and the news (1). Below it (or with confidence 4250 or more): −50.
pub(crate) unsafe fn fine_unfair_board(club: Club, club_id: u32, period: u32, reason: u32, counts: usize) -> bool {
    let chairman = club.chairman();
    let threshold: i8 = if !chairman.is_null() && !chairman.non_player().is_null() {
        (chairman.non_player().patience() as i8 >> 2).wrapping_add(5)
    } else {
        8
    };
    let count = counts + club_id as usize;
    if read_i8(count) < 100 {
        write_u8(count, read_u8(count).wrapping_add(1));
    }
    if read_i8(count) < 0 {
        write_u8(count, 0);
    }
    if exe::human_manager_is_human_club(club, 0, 1, 0, 0) != 0 && exe::utils_random(3) != 0 {
        let manager = club.manager();
        let r = exe::utils_random(period as u8 as i8 as i32 + 1);
        manager.set_loyalty(manager.loyalty().wrapping_sub(r as i8));
        if club.manager().loyalty() < 1 {
            club.manager().set_loyalty(1);
        }
    }
    let mm = read_usize(G_MANAGER_MANAGER);
    let board = || read_usize(mm).wrapping_add((read_u32(club.addr()) as usize).wrapping_mul(0x49)); // the board rows
    let confidence = read_i16(board() + board_record::CONFIDENCE);
    let n = read_i8(count);
    if mm != 0 && confidence < 0x109a && n > threshold {
        let np = if chairman.is_null() { NonPlayer(0) } else { chairman.non_player() };
        if !np.is_null() {
            if reason as u8 == 0 && n as i32 == threshold as i32 + 1 {
                covered!("sx09c_7 board departure queued");
                let mut rec = [0u8; 6];
                rec[0] = 1;
                rec[1] = 8;
                rec[2..].copy_from_slice(&club_id.to_le_bytes());
                let list = read_usize(mm + 4);
                if list != 0 {
                    exe::llist_add_tail(list, rec.as_ptr() as usize, 6);
                    let row = read_usize(mm).wrapping_add((club_id as usize).wrapping_mul(0x49));
                    write_u8(row + board_record::FLAGS, read_u8(row + board_record::FLAGS) | 2);
                }
                fine_board_news(club, 0);
                return false;
            }
            fine_move_confidence(board() + board_record::CONFIDENCE, (np.discipline() as i8 as i16).wrapping_mul(-100));
        } else {
            fine_move_confidence(board() + board_record::CONFIDENCE, -500);
        }
        fine_move_confidence(board() + board_record::STAFF_CONFIDENCE, -250); // sx09c_7: the staff lose confidence
        fine_move_confidence(board() + board_record::CONFIDENCE_4, -250);
        fine_board_news(club, 0);
        return false;
    }
    if mm != 0 && confidence < 0x109a && n == threshold {
        fine_move_confidence(board() + board_record::STAFF_CONFIDENCE, -100);
        fine_move_confidence(board() + board_record::CONFIDENCE_4, -100);
        fine_board_news(club, 1);
        return true;
    }
    fine_move_confidence(board() + board_record::STAFF_CONFIDENCE, -50);
    fine_move_confidence(board() + board_record::CONFIDENCE_4, -50);
    true
}

/// An unfair fine, the player's side. Returns false when the fine stops before its record (a one-week fine that the
/// player lets go: random(professionalism) ≠ 0 or random(2) ≠ 0).
pub(crate) unsafe fn fine_unfair_player(player: Staff, club: Club, period: u32, reason: u32) -> bool {
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if contract.is_null() {
        return true;
    }
    let p = period as u8;
    let sheet = player.player();
    if contract.grievances() == 0 && (sheet.is_null() || sheet.current_reputation() as i16 <= player.club_job().reputation()) {
        // he takes it: morale −15 or −5 per week
        fine_reaction_news(player, reason, 0, period, 0);
        exe::staff_contract_apply_event_flags(contract, 0x200, 0);
        let per = if exe::utils_random(player.loyalty() as i32) == 0 { 0xf1u8 } else { 0xfb };
        fine_move_morale(contract, p.wrapping_mul(per) as i8);
    } else {
        fine_move_morale(contract, p.wrapping_mul(0xec) as i8); // sx09c_7: morale −20 per week
        if exe::utils_random(player.loyalty() as i32) == 0 {
            covered!("sx09c_7 player resents the fine");
            exe::staff_contract_apply_event_flags(contract, 0x200, 0);
            if exe::utils_random(player.professionalism() as i32 / 2) == 0 {
                exe::staff_add_disliked_club(player, club, 1);
            }
            if exe::utils_random(player.professionalism() as i32 / 2) == 0 {
                exe::staff_add_disliked_staff(player, club.manager(), 1);
            }
            let chairman = club.chairman();
            if !chairman.is_null() && exe::utils_random(chairman.temperament() as i32) == 0 {
                exe::staff_add_disliked_staff(chairman, player, 1);
            }
            if p == 1 && (exe::utils_random(player.professionalism() as i32) != 0 || exe::utils_random(2) != 0) {
                return false;
            }
            fine_squad_reaction(player, club, period, reason);
        } else {
            fine_reaction_news(player, reason, 0, period, 0);
            exe::staff_contract_apply_event_flags(contract, 0x200, 0);
            let per = if exe::utils_random(player.loyalty() as i32) == 0 { 0xf1u8 } else { 0xfb };
            fine_move_morale(contract, p.wrapping_mul(per) as i8);
        }
        if contract.grievances() & 0x20 != 0 && exe::utils_random(player.pressure() as i32) == 0 && player.loyalty() < 10 {
            exe::awol_start_absence(read_usize(G_AWOL), player, 0usize, 0);
        }
    }
    if fine_star_profile(player, 0xcb2) && player.ambition() > 10 && player.professionalism() < 10 && player.loyalty() < 10
        && player.temperament() < 10 && fine_unsettled(contract)
        && (reason as u8 == 0 || exe::utils_random(player.loyalty() as i32) == 0) {
        covered!("sx09c_7 unfair fine complaint");
        fine_complaint(player, club, 3, 1);
    }
    true
}

/// Reason 1 (and 5): misconduct on and off the pitch. Some(justified) when decided, None to go on to the draws.
pub(crate) unsafe fn fine_conduct_justified(player: Staff, contract: usize, reason: i8, list: usize, record: MatchRecord) -> Option<bool> {
    let story: unsafe extern "thiscall" fn(usize, usize) -> u16 = core::mem::transmute(FN_MEDIA_GET_FINABLE_STORY_KIND);
    if story(read_usize(G_MEDIA), player.addr()) != 0 {
        return Some(true); // a story in the press
    }
    let awol = read_usize(G_AWOL);
    if exe::awol_is_player_awol(awol, player, 0) != 0 {
        return Some(true); // sx09c_8: absent without leave
    }
    if exe::awol_has_missed_training(awol, player) != 0 && reason <= 3 {
        return Some(true);
    }
    let incident: unsafe extern "thiscall" fn(usize, usize) -> u8 = core::mem::transmute(FN_AWOL_HAS_FITNESS_INCIDENT);
    if incident(awol, player.addr()) != 0 && (reason == 1 || reason == 2) {
        return Some(true);
    }
    let sheet = player.player();
    if !sheet.is_null() && Contract(contract).morale() < -25 && sheet.work_rate() < 10 && player.professionalism() < 10
        && sheet.current_reputation() as i32 > player.club_job().reputation() as i32 + 250 {
        return Some(true); // a star sulking
    }
    let team = fine_last_match_team(player.club_job(), contract, list, record)?;
    if team == 0 {
        return Some(false);
    }
    for row in fine_card_rows(team, player) {
        let yellow = row.yellow_cards();
        if yellow == 1 {
            if matches!(row.first_card_offence(), 1 | 2 | 4 | 5 | 6 | 8) && reason == 1 {
                return Some(true);
            }
            continue;
        }
        if fine_violent_offence(row.first_card_offence()) || fine_violent_offence(row.second_card_offence()) {
            return Some(true);
        }
        if yellow == 2 {
            if reason <= 2 {
                return Some(true); // sx09c_8: two bookings
            }
        } else if row.red_card() == 1 && yellow < 2 && reason <= 3 {
            return Some(true);
        }
    }
    None
}

/// Reasons 2 and 3: the last match's cards (2: also a straight red with up to reason 2; a second booking only counts
/// for reason 1, which never reaches here).
pub(crate) unsafe fn fine_cards_justified(player: Staff, contract: usize, reason: i8, list: usize, record: MatchRecord) -> bool {
    let Some(team) = fine_last_match_team(player.club_job(), contract, list, record) else { return false };
    if team == 0 {
        return false;
    }
    for row in fine_card_rows(team, player) {
        if fine_violent_offence(row.first_card_offence()) || fine_violent_offence(row.second_card_offence()) {
            return true; // sx09c_8: a violent sending-off
        }
        if reason != 2 {
            continue; // reason 3: only the violent ones
        }
        let yellow = row.yellow_cards();
        if yellow == 2 {
            if reason == 1 {
                return true;
            }
        } else if row.red_card() == 1 && yellow < 2 && reason <= 2 {
            return true;
        }
    }
    false
}

/// The news of the player's reaction to the fine, through the exe address (the hook routes it).
pub(crate) unsafe fn fine_reaction_news(player: Staff, reason: u32, reaction: u32, period: u32, effects: u32) {
    let post: unsafe extern "stdcall" fn(usize, u32, u32, u32, u32) = core::mem::transmute(FN_POST_FINE_REACTION_NEWS);
    post(player.addr(), reason, reaction, period, effects);
}

/// The player complains to the Player Status Committee (`DISPUTE::file_complaint` on `G_DISPUTE`).
pub(crate) unsafe fn fine_complaint(player: Staff, club: Club, a: u32, b: u32) {
    let file: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32) = core::mem::transmute(FN_DISPUTE_FILE_COMPLAINT);
    file(read_usize(G_DISPUTE), player.addr(), club.addr(), a, b);
}

/// The contract's morale moved by `delta` (signed byte sums), kept within −100..100.
pub(crate) unsafe fn fine_move_morale(contract: Contract, delta: i8) {
    let sum = contract.morale() as i32 + delta as i32;
    contract.set_morale(if sum > 100 { 100 } else if sum < -100 { -100 } else { contract.morale().wrapping_add(delta) });
}

/// A board confidence word moved by `delta` (16-bit sum), kept within 1..10000.
pub(crate) unsafe fn fine_move_confidence(at: usize, delta: i16) {
    let v = read_i16(at).wrapping_add(delta);
    write_i16(at, if v < 1 { 1 } else if v > 10000 { 10000 } else { v });
}

/// The board's fine news (0x1784, slot 0 = `slot0`) to the club's manager, from a local news item.
pub(crate) unsafe fn fine_board_news(club: Club, slot0: u32) {
    let mut item = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = item.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x1784, 0);
    exe::newsitem_set_slot(n, 0, slot0);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// Whether the player's profile can take the fine to the committee: a player sheet with current reputation above
/// 6750, world reputation above `world` and ability above 120, aged 20..33.
pub(crate) unsafe fn fine_star_profile(player: Staff, world: i16) -> bool {
    let sheet = player.player();
    !sheet.is_null() && sheet.current_reputation() as i16 > 0x1a5e && sheet.world_reputation() > world && sheet.current_ability() > 0x78
        && (player.age() as i8) > 0x13 && (player.age() as i8) < 0x22
}

/// Whether an unsettled contract (flags or grievances, morale below −25, wanting to leave) backs a complaint.
pub(crate) unsafe fn fine_unsettled(contract: Contract) -> bool {
    (exe::staff_contract_get_flags(contract) != 0 || contract.grievances() != 0) && contract.morale() < -25
        && exe::staff_contract_wants_to_leave(contract) != 0
}

/// A fair fine with no effect: the news (reaction 0), event flag 0x200 on the contract; a star with the profile
/// (`fine_star_profile`, world reputation above 3750), ambition above 15, professionalism, loyalty and temperament below
/// 6, unsettled and random(loyalty + 2) = 0 complains (4, 0); otherwise grievance 0x20 with random(pressure) = 0,
/// loyalty below 5 and random(temperament × (temperament + 5)) = 0 goes absent (`exe::awol_start_absence`).
pub(crate) unsafe fn fine_shrugged_off(player: Staff, club: Club, contract: Contract, period: u32, reason: u32) {
    fine_reaction_news(player, reason, 0, period, 0);
    exe::staff_contract_apply_event_flags(contract, 0x200, 0);
    if fine_star_profile(player, 0xea6) {
        if player.ambition() > 15 && player.professionalism() < 6 && player.loyalty() < 6 && player.temperament() < 6
            && fine_unsettled(contract) && exe::utils_random(player.loyalty() as i32 + 2) == 0 {
            covered!("sx09c_7 shrugged off complaint");
            fine_complaint(player, club, 4, 0);
        }
    } else if contract.grievances() & 0x20 != 0 && exe::utils_random(player.pressure() as i32) == 0 && player.loyalty() < 5 {
        let t = player.temperament() as i32;
        if exe::utils_random((t + 5) * t) == 0 {
            exe::awol_start_absence(read_usize(G_AWOL), player, 0usize, 0);
        }
    }
}

/// The effect of a fair fine, by reason (`period` the signed byte): returns (effects bits, the training-state change).
/// 1: professionalism +1 (bit 1) below period + 8 when random(professionalism) ≠ 0, and a sulking star (contract morale
/// below −25, work rate and professionalism below 10, reputation over the club's + 250) works harder (bit 2, morale 0)
/// when random(professionalism) ≠ 0 or bit 1 was set. 2: temperament +1 (bit 4) below period + 8 when
/// random(temperament) = 0. 3: aggression −1 (bit 8) above 14 − period when random(aggression) > random(21), then
/// temperament as in 2 below period + 10. 4: determination +1 (0x10) and work rate +1 (bit 2) below period + 14 by
/// draws, then byte +0xa of the player's training state row halved (above 12, when pressure > random(30): change 1)
/// or raised by random(10) + 1 (below 30, when pressure < random(10): change 2).
pub(crate) unsafe fn fine_effects(player: Staff, club: Club, contract: Contract, period: i32, reason: u8) -> (u8, u8) {
    let sheet = player.player();
    let mut effects = 0u8;
    let mut change = 0u8;
    match reason {
        1 => {
            if (player.professionalism() as i32) < period + 8 && exe::utils_random(player.professionalism() as i32) != 0 {
                effects = 1;
                player.set_professionalism(player.professionalism().wrapping_add(1)); // sx09c_7: professionalism up
            }
            if !sheet.is_null() && contract.morale() < -25 && sheet.work_rate() < 10 && player.professionalism() < 10
                && sheet.current_reputation() as i16 as i32 > club.reputation() as i32 + 250
                && (exe::utils_random(player.professionalism() as i32) != 0 || effects != 0) {
                sheet.set_work_rate(sheet.work_rate().wrapping_add(1));
                effects |= 2;
                contract.set_morale(0);
            }
        }
        2 => {
            if (player.temperament() as i32) < period + 8 && exe::utils_random(player.temperament() as i32) == 0 {
                effects = 4;
                player.set_temperament(player.temperament().wrapping_add(1));
            }
        }
        3 => {
            if !sheet.is_null() && sheet.aggression() as i32 > 0xe - period {
                let r = exe::utils_random(sheet.aggression() as i32);
                if r > exe::utils_random(0x15) {
                    effects = 8;
                    sheet.set_aggression(sheet.aggression().wrapping_sub(1));
                }
            }
            if (player.temperament() as i32) < period + 10 && exe::utils_random(player.temperament() as i32) == 0 {
                player.set_temperament(player.temperament().wrapping_add(1));
                effects |= 4;
            }
        }
        4 => {
            let limit = period + 0xe;
            if (player.determination() as i32) < limit {
                let r = exe::utils_random(player.determination() as i32);
                if r < exe::utils_random(0x15) {
                    let r = exe::utils_random(player.professionalism() as i32);
                    if r > exe::utils_random(10) {
                        effects = 0x10;
                        player.set_determination(player.determination().wrapping_add(1));
                    }
                }
            }
            if !sheet.is_null() && (sheet.work_rate() as i32) < limit && (sheet.work_rate() as i32) < exe::utils_random(0x15) {
                let r = exe::utils_random(player.professionalism() as i32);
                if r > exe::utils_random(10) {
                    sheet.set_work_rate(sheet.work_rate().wrapping_add(1));
                    effects |= 2;
                }
            }
            let row = read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_u32(player.addr()) as usize).wrapping_mul(staff_state::SIZE)) + staff_state::UNREST_LEVEL;
            let r = exe::utils_random(0x1e);
            if player.pressure() as i32 > r && read_u8(row) > 0xc {
                write_u8(row, ftol(read_u8(row) as f64 * read_f64(rdata::F64_0_5)) as u8);
                change = 1;
            } else if (player.pressure() as i32) < exe::utils_random(10) && read_u8(row) < 0x1e {
                let r = exe::utils_random(10);
                write_u8(row, read_u8(row).wrapping_add((r as u8).wrapping_add(1)));
                change = 2;
            }
        }
        _ => {}
    }
    (effects, change)
}

/// The squad's reaction to an unfair fine: each team-mate with a sheet (not the player) whose loyalty, lowered for a
/// player far above him (reputation + 1250 below the player's) and for a star (over 3250 and over the club's),
/// and lowered again (or left above 15) when the player is favoured by him (`exe::staff_is_favoured_by`), is 0 or
/// wins random(loyalty) = 0, takes his side: contract event flag 0x400, the first one posts the news (reaction 1), and
/// with random(professionalism) = 0 he dislikes the manager.
pub(crate) unsafe fn fine_squad_reaction(player: Staff, club: Club, period: u32, reason: u32) {
    let cm = read_usize(G_CONTRACT_MANAGER);
    let mut first = true;
    for k in 0..50 {
        let q = Staff(club.squad(k));
        if q.is_null() || q.player().is_null() || q == player {
            continue;
        }
        let mut l = q.loyalty();
        let own = player.player().current_reputation() as i16;
        if (q.player().current_reputation() as i16 as i32) + 0x4e2 < own as i32 {
            l = if l > 5 { l.wrapping_sub(2) } else { l.wrapping_sub(1) };
        }
        if own > 0xcb2 && own > club.reputation() {
            l = if l > 5 { l - 2 } else if l != 0 { l.wrapping_sub(1) } else { l };
        }
        let mut sides = false;
        if exe::staff_is_favoured_by(player, q) != 0 {
            if l > 15 {
                sides = true;
            } else if l > 5 {
                l -= 2;
            } else if l == 0 {
                sides = true;
            } else {
                l = l.wrapping_sub(1);
            }
        }
        if !sides && l != 0 && exe::utils_random(l as i32) != 0 {
            continue;
        }
        covered!("sx09c_7 team-mate takes sides");
        let qc = exe::contract_manager_get_contract_for_club(cm, q, club);
        if qc != 0 {
            exe::staff_contract_apply_event_flags(qc, 0x400, 0);
        }
        if first {
            fine_reaction_news(player, reason, 1, period, 0);
            first = false;
        }
        if exe::utils_random(q.professionalism() as i32) == 0 {
            exe::staff_add_disliked_staff(q, club.manager(), 1);
        }
    }
}

/// The player's last match in the 8 weeks up to today: the club's fixtures from 8 weeks ago (`exe::date_sub_weeks`,
/// called twice as the original does: the year of the first, the day of the second) to today
/// (`exe::fixture_manager_find_fixtures` into `list`), walked back from the newest to the first played one
/// (`fixture` +0x43 not negative), its match record read (`exe::match_stats_read_match_record`) into `record`, and the
/// team block of the player's club (home or away). None when no match was played or the club played neither side.
pub(crate) unsafe fn fine_last_match_team(club: Club, contract: usize, list: usize, record: MatchRecord) -> Option<usize> {
    let (mut a, mut b) = ([0u8; 8], [0u8; 8]);
    let year_from = read_u16(exe::date_sub_weeks(G_CURRENT_DATE, &mut a, 8) + 2) as u32;
    let day_from = read_u16(exe::date_sub_weeks(G_CURRENT_DATE, &mut b, 8)) as u32;
    // the original pushes today's year in a dword whose upper word is the contract pointer's
    let year_to = (contract as u32 & 0xffff_0000) | read_u16(G_CURRENT_DATE_YEAR) as u32;
    exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), day_from, year_from, read_u16(G_CURRENT_DATE) as u32, year_to,
        read_u32(club.addr()), list, u32::MAX, u32::MAX, u32::MAX);
    if read_u16(list + llist::COUNT) == 0 {
        return None;
    }
    write_u32(list + llist::CURSOR, read_u32(list + llist::TAIL));
    let mut fixture = exe::llist_get_prev(list);
    while fixture != 0 && read_i8(fixture + fixture::HOME_GOALS) <= -1 {
        // +0x43: negative until the match is played
        fixture = exe::llist_get_prev(list);
    }
    if fixture == 0 {
        return None;
    }
    covered!("sx09c_8 last match read");
    exe::match_stats_read_match_record(read_usize(G_MATCH_STATS), read_u32(fixture + 8), record);
    let id = read_u32(club.addr());
    let side = if read_u32(record.addr() + match_record::HOME_CLUB_ID) == id {
        0
    } else if read_u32(record.addr() + match_record::AWAY_CLUB_ID) == id {
        1
    } else {
        return Some(0);
    };
    Some(record.addr() + match_record::HOME_TEAM + side * FINE_MATCH_TEAM_SIZE)
}

/// The row of `player` among the 20 of a team block, if any (the first that matches each time `rows` is walked).
pub(crate) unsafe fn fine_card_rows(team: usize, player: Staff) -> impl Iterator<Item = MatchRecordRow> {
    let id = read_u32(player.addr());
    (0..20usize).map(move |k| MatchRecordRow(team + match_record_team::ROWS + k * match_record_row::SIZE))
        .filter(move |r| read_u32(r.addr()) == id)
}

/// Whether an offence code is a sending-off for violence (0xb, 0xc).
pub(crate) fn fine_violent_offence(code: i8) -> bool {
    code == 0xb || code == 0xc
}

/// `Media::get_finable_story_kind(player)` (thiscall on `G_MEDIA`, ret 4 -> ax).
pub(crate) const FN_MEDIA_GET_FINABLE_STORY_KIND: usize = 0x7357c0;

/// `AWOL::has_fitness_incident(player)` (thiscall on `G_AWOL`, ret 4 -> al).
pub(crate) const FN_AWOL_HAS_FITNESS_INCIDENT: usize = 0x419070;

/// The size of a team block of the match record (`match_record::HOME_TEAM`, the away one right after it).
pub(crate) const FINE_MATCH_TEAM_SIZE: usize = 0x625;

/// `Fine::is_fine_justified(player, period, reason)` (thiscall, ret 0xc -> al).
pub(crate) const FN_FINE_IS_FINE_JUSTIFIED: usize = 0x5a69b0;

/// `post_fine_reaction_news(player, reason, reaction, period, effects)` (stdcall, ret 0x14).
pub(crate) const FN_POST_FINE_REACTION_NEWS: usize = 0x5a74b0;

/// `DISPUTE::file_complaint(person, club, a, b)` (thiscall on `G_DISPUTE`, ret 0x10).
pub(crate) const FN_DISPUTE_FILE_COMPLAINT: usize = 0x56a100;

/// Writes the reason of a fine: 1 "Unprofessional Behaviour", 2 "Dismissal in prior match", 3 "Violent Behaviour", 4
/// "Poor performance", any other "No Reason"; in lower case with `lower` set.
///
/// `fine_reason_text(reason, out, size, lower)`: no output: nothing; a `size` (signed word) below 50 only ends the
/// output (an empty string).
/// Original: `fine_reason_text` (0x5a73a0, Fine.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fine_reason_text(_this: usize, reason: u32, out: usize, size: u32, lower: u32) {
    if out == 0 {
        return;
    }
    if (size as u16 as i16) < 0x32 {
        covered!("sx09b_7 fine reason in a short buffer");
        write_u8(out, 0);
        return;
    }
    let text = if lower as u8 == 0 {
        covered!("sx09b_7 fine reason in capitals");
        match reason as u8 as i8 {
            1 => 0x9c3480, // "Unprofessional Behaviour"
            2 => 0x9ca2a8, // "Dismissal in prior match"
            3 => 0x9ca294, // sx09b_7: "Violent Behaviour"
            4 => 0x9ca280, // "Poor performance"
            _ => 0x9ca274, // "No Reason"
        }
    } else {
        covered!("sx09b_7 fine reason in lower case");
        match reason as u8 as i8 {
            1 => 0x9ca258, // "unprofessional behaviour"
            2 => 0x9ca23c, // "dismissal in prior match"
            3 => 0x9ca228, // "violent behaviour"
            4 => 0x9ca214, // "poor performance"
            _ => 0x9ca208, // "no reason"
        }
    };
    story_lang!(out, text);
}

/// Comparer for `fine_reason_text`: side by side over the output buffer.
pub(crate) unsafe extern "thiscall" fn compare_fine_reason_text(this: usize, reason: u32, out: usize, size: u32, lower: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, u32, u32)>(IDX_FINE_REASON_TEXT);
    if out == 0 {
        return o(this, reason, out, size, lower);
    }
    let len = (size as u16 as i16).max(1) as usize;
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(out, len)], || o(this, reason, out, size, lower), || fine_reason_text(this, reason, out, size, lower));
    SCOREBOARD.record(same, || format!("discipline screen: fine_reason_text(reason {}, lower {}) {:?}", reason as u8 as i8, lower as u8, first_differences(&mo, &mr)));
}

/// Writes the headline or the body of the fine reaction news (0xbc6, `post_fine_reaction_news`).
///
/// `write_fine_reaction_news_text(news, full, out)`: the player of slots 0..3 (named with mode 5 in the headline, 1 in
/// the body); the reaction of slot 5 (0 objects, 1 the squad protests, 2 accepts); a warning when slot 8 is set.
/// Headline: warning: 0 "feels warning was harsh" (0x9ca388), 1 "Players protest over ...{s} warning" (0x9ca3c8, with
/// 0x64 first), other "accepts his warning" (0x9ca410); fine: 0x9ca2c4, 0x9ca304 (0x64 first), 0x9ca34c. Body: the reason
/// of slot 4 as text (`fine_reason_text`, 100 bytes, lower case); objects: by the future transfer (slot 10), the type 7
/// contract (slot 9) and the personality (slot 7), else the plain one (warning 0x9cb03c, 0x9caf64, 0x9cae94, 0x9cae0c;
/// fine 0x9ca6d8, 0x9ca5ec, 0x9ca4cc, 0x9ca44c) with the name and the reason; squad protest: with slot 6 set, "Several
/// team members..." (0x9cb1dc / 0x9ca8a0, 0x64 first), otherwise 0x9cb120 / 0x9ca7e8, with the name and the reason;
/// accepts: `fine_accepted_template`; any other reaction: "has accepted his warning/fine without comment". Formatted
/// into `NEWS_TEXT_BUFFER` and set as the text of `out`; the player linked (0x7da) when his keys match.
/// Original: `write_fine_reaction_news_text` (0x5a76e0, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_fine_reaction_news_text(this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let b = NEWS_TEXT_BUFFER;
    let mut name = [0u8; 0x190];
    let np = name.as_ptr() as usize;
    if full == 0 {
        let (id, k1, k2, k3) = (slot(0), slot(1), slot(2), slot(3));
        slot(4);
        let reaction = slot(5);
        let warning = slot(8) != 0;
        news_slot_person_name([k1, k2, k3], id, 5, &mut name);
        match (warning, reaction) {
            (true, 0) => fmt(b, 0x9ca388, np),
            (true, 1) => fmt(b, 0x9ca3c8, 0x64u32, np),
            (true, _) => fmt(b, 0x9ca410, np),
            (false, 0) => fmt(b, 0x9ca2c4, np),
            (false, 1) => fmt(b, 0x9ca304, 0x64u32, np),
            (false, _) => fmt(b, 0x9ca34c, np),
        };
        exe::text_set_string(out, b as *const u8);
        news_link_person(out, &name, id, [k1, k2, k3]);
        return;
    }
    covered!("sx09c_10 fine reaction body");
    let s: [u32; 13] = core::array::from_fn(|k| slot(k as u32));
    let (id, keys, reason, reaction) = (s[0], [s[1], s[2], s[3]], s[4], s[5]);
    let (rolled, personality, warning, contract7, transfer, effects, game) = (s[6] != 0, s[7] != 0, s[8] != 0, s[9] != 0, s[10] != 0, s[11] != 0, s[12] != 0);
    news_slot_person_name(keys, id, 1, &mut name);
    let mut why = [0u8; 0x64];
    let wp = why.as_mut_ptr() as usize;
    exe::fine_reason_text(this, reason, wp, 0x64, 1);
    match reaction {
        0 => {
            let tmpl = match (warning, transfer, contract7, personality) {
                (true, true, _, _) => 0x9cb03c,
                (true, _, true, _) => 0x9caf64,
                (true, _, _, true) => 0x9cae94,
                (true, ..) => 0x9cae0c,
                (false, true, _, _) => 0x9ca6d8,
                (false, _, true, _) => 0x9ca5ec,
                (false, _, _, true) => 0x9ca4cc,
                (false, ..) => 0x9ca44c,
            };
            fmt(b, tmpl, np, wp)
        }
        1 if rolled => fmt(b, if warning { 0x9cb1dc } else { 0x9ca8a0 }, 0x64u32, np, wp),
        1 => fmt(b, if warning { 0x9cb120 } else { 0x9ca7e8 }, np, wp),
        2 => fmt(b, fine_accepted_template(!warning, reason, effects, personality, game), np), // sx09c_10: accepted
        _ => fmt(b, if warning { 0x9cba00 } else { 0x9cadbc }, np),
    };
    exe::text_set_string(out, b as *const u8);
    news_link_person(out, &name, id, keys);
}

/// Comparer for `write_fine_reaction_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_fine_reaction_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FINE_REACTION_NEWS_TEXT);
    let what = || format!("write_fine_reaction_news_text(news {:#x}, full {})", news, full);
    compare_text_writer(out, || o(this, news, full, out), |t| write_fine_reaction_news_text(this, news, full, t), what);
}

/// Writes the headline or the body of the coach's report on a fine (0x1394, `post_coach_fine_feedback_news`).
///
/// `write_coach_fine_feedback_news_text(news, full, out)`: the coach of slots 0..3 and the player of slots 4..7 (the
/// body; the headline names the second person by the keys of slots 11..13 with the coach's id), the outcome of slot 8
/// and the variant of slot 9 (body) or 14 (headline). Headline: variant 1 "<coach> pleased by <player>{s} reaction"
/// (0x9cbc44, with 0x64 first), otherwise "<coach> thinks <player> can't handle the pressure" (0x9cbbe4). Body: outcome
/// 1 by the variant: 0 "helped to motivate" (0x9cbd54), 1 "had the right effect" (0x9cbdf8), other "helped to focus"
/// (0x9cbedc); other outcomes "is having trouble handling the pressure" (0x9cbc9c). Formatted into a local buffer and
/// set as the text of `out`; the coach linked (0x7da) when his keys match.
/// Original: `write_coach_fine_feedback_news_text` (0x5a8090, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_coach_fine_feedback_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (mut coach, mut player) = ([0u8; 0x190], [0u8; 0x190]);
    let mut text = [0u8; 0x1378];
    let (cp, pp, tp) = (coach.as_ptr() as usize, player.as_ptr() as usize, text.as_mut_ptr() as usize);
    let (id, keys);
    if full != 0 {
        covered!("sx09c_10 coach feedback body");
        let s: [u32; 10] = core::array::from_fn(|k| slot(k as u32));
        (id, keys) = (s[0], [s[1], s[2], s[3]]);
        news_slot_person_name(keys, id, 1, &mut coach);
        news_slot_person_name([s[5], s[6], s[7]], s[4], 1, &mut player);
        let tmpl = if s[8] == 1 {
            match s[9] { 0 => 0x9cbd54, 1 => 0x9cbdf8, _ => 0x9cbedc }
        } else {
            0x9cbc9c
        };
        fmt(tp, tmpl, cp, pp);
    } else {
        let s: [u32; 4] = core::array::from_fn(|k| slot(k as u32));
        (id, keys) = (s[0], [s[1], s[2], s[3]]);
        let t: [u32; 5] = core::array::from_fn(|k| slot(10 + k as u32));
        news_slot_person_name(keys, id, 5, &mut coach);
        news_slot_person_name([t[1], t[2], t[3]], id, 5, &mut player); // the original passes the coach's id
        if t[4] == 1 {
            fmt(tp, 0x9cbc44, 0x64u32, cp, pp);
        } else {
            fmt(tp, 0x9cbbe4, cp, pp);
        }
    }
    exe::text_set_string(out, tp as *const u8);
    news_link_person(out, &coach, id, keys);
}

/// Comparer for `write_coach_fine_feedback_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_coach_fine_feedback_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_COACH_FINE_FEEDBACK_NEWS_TEXT);
    let what = || format!("write_coach_fine_feedback_news_text(news {:#x}, full {})", news, full);
    compare_text_writer(out, || o(this, news, full, out), |t| write_coach_fine_feedback_news_text(this, news, full, t), what);
}

/// A person of the news slots (the first, second and common name keys) formatted into `name` with
/// `database_format_name_from_ids` (`mode` 5 in a headline, 1 in a body), the id given separately as the original does.
pub(crate) unsafe fn news_slot_person_name(keys: [u32; 3], id: u32, mode: u32, name: &mut [u8; 0x190]) {
    exe::database_format_name_from_ids(keys[0], keys[1], keys[2], name.as_mut_ptr(), 0x190, mode, id);
}

/// Links the person of id `id` and keys `keys` to `name` in `out` (`Text::add_link`, 0x7da) when the keys still match
/// his record (`database_staff_matches_names`).
pub(crate) unsafe fn news_link_person(out: usize, name: &[u8; 0x190], id: u32, keys: [u32; 3]) {
    let person = staff_at(id as i32 as isize);
    if exe::database_staff_matches_names(person, keys[0], keys[1], keys[2], 0) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7da, person);
    }
}

/// The body template of the fine reaction news for an accepted warning (`fine` false) or fine (`fine` true): by the
/// reason (1 unprofessional behaviour, 2 dismissal, 3 violent conduct, 4 poor performance), the effects (slot 11) and
/// the personality (slot 7), and for a grudging warning about behaviour the game flag (slot 12).
pub(crate) fn fine_accepted_template(fine: bool, reason: u32, effects: bool, personality: bool, game: bool) -> usize {
    match (fine, reason) {
        (false, 1) if effects => 0x9cb930,
        (false, 1) if personality => if game { 0x9cb858 } else { 0x9cb7d8 },
        (false, 1) => 0x9cb760,
        (false, 2) => if personality { 0x9cb6e8 } else { 0x9cb678 },
        (false, 3) if effects => 0x9cb4dc,
        (false, 3) => if personality { 0x9cb598 } else { 0x9cba00 },
        (false, 4) if effects => 0x9cb3f8,
        (false, 4) => if personality { 0x9cb310 } else { 0x9cb2a0 },
        (false, _) => 0x9cba00, // "has accepted his warning without comment"
        (true, 1) => if effects { 0x9cacec } else { 0x9cadbc },
        (true, 2) => 0x9cac88,
        (true, 3) if effects => 0x9caa98,
        (true, 3) => if personality { 0x9cabb4 } else { 0x9cab50 },
        (true, 4) => if effects { 0x9ca9c0 } else { 0x9ca958 },
        (true, _) => 0x9cadbc, // "has accepted his fine without comment"
    }
}

/// Does nothing: the shared empty body (`ret` with no stack cleanup) the compiler folded every empty method into.
///
/// Many virtual slots, empty destructors and direct calls land here, all with no stack arguments for the callee to
/// pop (callers that push arguments are cdecl and pop them themselves). Registers are left as they came: eax keeps
/// the caller's value, which the callers never read as a result.
/// Original: `shared_noop_ret0_5a8f60` (0x5a8f60, Fine.cpp, cdecl/thiscall with no stack arguments, ret 0).
pub(crate) unsafe extern "C" fn shared_noop_ret0_5a8f60() {
    covered!("fz_b_1 empty body");
}

/// Comparer for `shared_noop_ret0_5a8f60`: the original only (nothing to compare).
pub(crate) unsafe extern "C" fn compare_shared_noop_ret0_5a8f60() {
    original_fn::<unsafe extern "C" fn()>(IDX_SHARED_NOOP_RET0_5A8F60)()
}
