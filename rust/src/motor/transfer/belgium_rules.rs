use super::*;

/// the Belgium rule (3): three windows, from 1 June to 30 June; from 1 June to 31 December; from 1 June to 31 March
/// Original: `BELGIUM_RULES::init_transfer_windows` (0x424c00, belgium_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn belgium_rules_init_transfer_windows(this: usize) {
    covered!("cqn_2 belgium");
    set_transfer_windows(this, 3, &BELGIUM_TRANSFER_WINDOWS, 0x989e34, 0x53);
}

/// Opens the board request screen of a club (`club` points to the club's id): `ScreenManager::open_screen` with
/// `FN_BOARD_REQUEST_SCREEN_DRAW` and `FN_BOARD_REQUEST_SCREEN_HANDLE_EVENT`, single instance, the empty 0x5a8f60 as
/// the leave function; when it opens, parameter 0 = the club id, 1 (the chosen request) and 2 (its button) = 0.
/// Original: `board_request_screen_open` (0x425390, belgium_rules.cpp, cdecl).
pub(crate) unsafe extern "C" fn board_request_screen_open(club: usize) {
    if exe::screenmanager_open_screen(G_SCREEN_MANAGER, FN_BOARD_REQUEST_SCREEN_DRAW, FN_BOARD_REQUEST_SCREEN_HANDLE_EVENT, 1, FN_SHARED_NOOP_RET0_5A8F60, 0) == 0 {
        return;
    }
    covered!("tel30_4 board request screen opened");
    exe::screenmanager_set_screen_param(G_SCREEN_MANAGER, 0, read_usize(club), 0);
    exe::screenmanager_set_screen_param(G_SCREEN_MANAGER, 1, 0usize, 0);
    exe::screenmanager_set_screen_param(G_SCREEN_MANAGER, 2, 0usize, 0);
}

/// Builds the board request screen of the club in parameter 0 (nothing without a chairman at +0xcf).
///
/// Parameter 1 is the chosen request; parameter 2 is read too (unused). The boardroom picture
/// (`background_set_section_picture(7, 0)`); the title is the chairman's name (`database_format_staff_name`, style 1)
/// in the club's kit colours (kit 1, background then foreground); the subtitle "Meet with Board". An area
/// (0x6e, 0x8c)-(0x30c, 0x221) with the 7 column bytes [2, 0x14, 2, 0xa, 2, 4, 3] and 0x195 / font_get_height(3)
/// rows holds the wrapped introduction ("  Specify the details of requests from board:", font 3, pale grey) from row 0;
/// a second area over the same rectangle (2 columns [2, 0x11]) takes, from two rows below the text, one button per
/// request 1 to 5 (`get_board_request_option_text` on the manager manager, 2000 bytes): an unavailable one
/// (`is_board_request_available`) grey with no id, an available one pale grey (yellow when chosen) with id 0x64 and
/// the request as value; the first button's index goes to parameter 2. Then the menu bar (`menubar_build(4, 0)`) and
/// an area (0x64, 0x22b)-(0x316, 0x24e) with the columns [3, 1], one row and the club's kit background: "Cancel"
/// (id 8) and "Confirm" (id 9, a plain text with no request chosen). The colour words are passed zero-extended (the
/// original pushes registers with only their low half loaded).
/// Original: `board_request_screen_draw` (0x4253f0, belgium_rules.cpp, cdecl).
pub(crate) unsafe extern "C" fn board_request_screen_draw() {
    let mut text = [0usize; 2];
    exe::new_text(text.as_mut_ptr(), 0usize);
    let mut row: i32 = 0;
    let club = board_request_club();
    let chairman = read_usize(club + 0xcf);
    if chairman != 0 {
        covered!("tel30_4 board request screen built");
        let chosen = get_screen_param(1) as u8;
        get_screen_param(2);
        background_set_section_picture(7, 0);
        let (mut foreground, mut background) = (0u32, 0u32);
        exe::database_get_club_kit_colours(club, 1, &mut foreground, &mut background);
        let mut name = [0u8; 500];
        exe::database_format_staff_name(chairman, name.as_mut_ptr() as usize, 0x1f4, 1);
        exe::screenmanager_add_screen_title(G_SCREEN_MANAGER, background & 0xffff, foreground & 0xffff, name.as_ptr() as usize);
        let langlib: unsafe extern "C" fn(usize, usize, ...) -> usize = core::mem::transmute(FN_LANGLIB_SPRINTF);
        langlib(JOB_TEXT, BOARD_REQUEST_TITLE);
        exe::screenmanager_add_screen_subtitle(G_SCREEN_MANAGER, JOB_TEXT, 1);
        let rows = (0x195 / exe::font_get_height(3)) as u8 as u32;
        let columns: [u8; 7] = [2, 0x14, 2, 0xa, 2, 4, 3];
        let buttons: [u8; 2] = [2, 0x11];
        let footer: [u8; 2] = [3, 1];
        let intro = tel26_add_area(current_human_display(), [0x6e, 0x8c, 0x30c, 0x221, 7, columns.as_ptr() as u32, rows, 0, 2, 0, 0xffff_ffff]);
        langlib(JOB_TEXT, BOARD_REQUEST_INTRO);
        exe::text_set_string(text.as_mut_ptr() as usize, JOB_TEXT as *const u8);
        exe::text_draw_wrapped(text.as_mut_ptr() as usize, intro, 0x6e, 0x30c, &mut row, 3, read_u16(G_GUI_COLOUR_PALE_GREY) as u32, 0, 0);
        let list = tel26_add_area(current_human_display(), [0x6e, 0x8c, 0x30c, 0x221, 2, buttons.as_ptr() as u32, rows, 0, 1, 0, 0xffff_ffff]);
        row += 2;
        let mm = read_usize(G_MANAGER_MANAGER);
        let mut request: u8 = 1;
        loop {
            exe::get_board_request_option_text(mm, request as u32, JOB_TEXT, 0x7d0);
            if request == 6 {
                break;
            }
            let (colour, id) = if exe::is_board_request_available(mm, club, request as u32) == 0 {
                (read_u16(G_GUI_COLOUR_GREY) as u32, 0)
            } else if chosen == request {
                (read_u16(G_GUI_COLOUR_YELLOW) as u32, BOARD_REQUEST_ITEM_REQUEST as u32)
            } else {
                (read_u16(G_GUI_COLOUR_PALE_GREY) as u32, BOARD_REQUEST_ITEM_REQUEST as u32)
            };
            let button = tel26_area_button([list, 1, row as u32, 1, 0, 1, 3, colour, JOB_TEXT as u32, id, request as i8 as i32 as u32]);
            if request == 1 {
                set_screen_param(2, button as i16 as i32 as usize);
            }
            row += 1;
            request += 1;
            if request > 6 {
                break;
            }
        }
        exe::menubar_build(4, 0);
        let bar = tel26_add_area(current_human_display(), [0x64, 0x22b, 0x316, 0x24e, 2, footer.as_ptr() as u32, 1, 0, 1, background, 0xffff_ffff]);
        langlib(JOB_TEXT, BOARD_REQUEST_CANCEL);
        let (grey, pale) = (read_u16(G_GUI_COLOUR_GREY) as u32, read_u16(G_GUI_COLOUR_PALE_GREY) as u32);
        tel26_area_button([bar, 0, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, BOARD_REQUEST_ITEM_CANCEL as u32, 0]);
        langlib(JOB_TEXT, BOARD_REQUEST_CONFIRM);
        if chosen == 0 {
            tel26_area_text([bar, 1, 0, 0x30, grey, 0x2c, 3, pale, JOB_TEXT as u32]);
        } else {
            tel26_area_button([bar, 1, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, BOARD_REQUEST_ITEM_CONFIRM as u32, 0]);
        }
    }
    exe::drop_text(text.as_mut_ptr());
}

/// Answers a click on the board request screen.
///
/// Parameters 0 (the club), 1 (the chosen request) and 2 are read. In a network game the pending command argument
/// is cleared and -9 returned. A request button (id 0x64) puts its value (the request) in parameter 1 and returns -11
/// (redraw); Confirm (id 9) with a request chosen passes it to `MANAGER_MANAGER::handle_board_request(club,
/// request)`, and Confirm or Cancel (id 8) return -9 (back); any other item goes to the menu bar
/// (`menubar_handle_command`, then `menubar_handle_object_link` when it returns 0).
/// Original: `board_request_screen_handle_event` (0x4257f0, belgium_rules.cpp, cdecl).
pub(crate) unsafe extern "C" fn board_request_screen_handle_event(item: u32) -> i32 {
    let club = board_request_club();
    let chosen = get_screen_param(1);
    get_screen_param(2);
    if read_u32(BOARD_REQUEST_NETWORK_GAME) != 0 {
        write_u32(G_PENDING_COMMAND_ARG, 0);
        return -9;
    }
    let raw = item;
    let item = item as i16;
    let id = board_request_item_id(item);
    if id == BOARD_REQUEST_ITEM_REQUEST {
        set_screen_param(1, tel26_item_value(item) as usize);
        return -11;
    }
    if id == BOARD_REQUEST_ITEM_CONFIRM {
        if chosen != 0 {
            covered!("tel30_4 board request confirmed");
            exe::manager_manager_handle_board_request(read_usize(G_MANAGER_MANAGER), club, chosen as u32);
        }
        return -9;
    }
    if id == BOARD_REQUEST_ITEM_CANCEL {
        return -9;
    }
    let r = exe::menubar_handle_command(raw);
    if r != 0 {
        return r;
    }
    exe::menubar_handle_object_link(raw)
}

/// Comparer for `board_request_screen_open`.
pub(crate) unsafe extern "C" fn compare_board_request_screen_open(club: usize) {
    original_fn::<unsafe extern "C" fn(usize)>(IDX_BOARD_REQUEST_SCREEN_OPEN)(club);
    let node = current_screen_node(G_SCREEN_MANAGER);
    if node == 0 || read_usize(node) != FN_BOARD_REQUEST_SCREEN_DRAW {
        return;
    }
    let (p0, p1, p2) = (get_screen_param(0), get_screen_param(1), get_screen_param(2));
    SCOREBOARD.record(p0 == read_usize(club) && p1 == 0 && p2 == 0, || format!("board_request_screen_open (Meet with Board): params {:#x} {} {}", p0, p1, p2));
}

/// Comparer for `board_request_screen_draw`: through the display list (`compare_by_display_list_with`), plus the
/// screen's picture path (the boardroom picture rolls the generator, which the list comparer restores).
pub(crate) unsafe extern "C" fn compare_board_request_screen_draw() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_BOARD_REQUEST_SCREEN_DRAW);
    let mut extra = Vec::new();
    let node = current_screen_node(G_SCREEN_MANAGER);
    if node != 0 {
        extra.push((node + screen_node_fields::PICTURE, screen_node_fields::PICTURE_SIZE));
    }
    compare_by_display_list_with("board_request_screen_draw (Meet with Board)", &extra, || o(), || board_request_screen_draw());
}

/// Comparer for `board_request_screen_handle_event`: a request button and Cancel side by side over the parameters
/// and the answer (`compare_resposta`); Confirm (the board's answer), the menu bar and a network game the original
/// only.
pub(crate) unsafe extern "C" fn compare_board_request_screen_handle_event(item: u32) -> i32 {
    let id = board_request_item_id(item as i16);
    let stays = read_u32(BOARD_REQUEST_NETWORK_GAME) == 0 && (id == BOARD_REQUEST_ITEM_REQUEST || id == BOARD_REQUEST_ITEM_CANCEL);
    compare_resposta("board_request_screen_handle_event (Meet with Board)", item, original_fn(IDX_BOARD_REQUEST_SCREEN_HANDLE_EVENT), board_request_screen_handle_event, !stays)
}

/// The club of the screen: parameter 0 is its id in the club table.
pub(crate) unsafe fn board_request_club() -> usize {
    read_usize(G_CLUB_TABLE).wrapping_add(get_screen_param(0).wrapping_mul(club::SIZE))
}

/// The id of an item of the board request screen (`display_item_id`; none, -1, gives the current command id).
pub(crate) unsafe fn board_request_item_id(item: i16) -> u16 {
    tel26_item_id(item)
}

/// The screen's build and input functions (passed to `ScreenManager::open_screen`).
pub(crate) const FN_BOARD_REQUEST_SCREEN_DRAW: usize = 0x4253f0;

pub(crate) const FN_BOARD_REQUEST_SCREEN_HANDLE_EVENT: usize = 0x4257f0;

/// The texts "Meet with Board", "  Specify the details of requests from board:", "Cancel" and "Confirm".
pub(crate) const BOARD_REQUEST_TITLE: usize = 0x98a1d8;

pub(crate) const BOARD_REQUEST_INTRO: usize = 0x98a1a8;

pub(crate) const BOARD_REQUEST_CANCEL: usize = 0x98a1a0;

pub(crate) const BOARD_REQUEST_CONFIRM: usize = 0x98a198;

/// u32: the game is a network game.
pub(crate) const BOARD_REQUEST_NETWORK_GAME: usize = 0xb77c84;

/// The item ids of the screen: a request (its value is the request), Cancel and Confirm.
pub(crate) const BOARD_REQUEST_ITEM_REQUEST: u16 = 0x64;

pub(crate) const BOARD_REQUEST_ITEM_CANCEL: u16 = 8;

pub(crate) const BOARD_REQUEST_ITEM_CONFIRM: u16 = 9;

/// Builds Belgium's transfer rules: three windows and no foreign nor non-EU limit.
///
/// `BELGIUM_RULES::BELGIUM_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x967c10, the three windows (`belgium_rules_init_transfer_windows`) and
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` and `transfer_rules::NON_EU_PLAYER_LIMIT` 0xff (no limit). Returns the object.
/// Original: `BELGIUM_RULES::BELGIUM_RULES` (0x424b90, belgium_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_belgium_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_6 belgium rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x967c10, belgium_rules_init_transfer_windows);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 0xff);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 0xff); // sx21_6: no non-EU limit
    this
}

/// Comparer for `construct_belgium_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_belgium_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_BELGIUM_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_belgium_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_belgium_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Posts Belgium's transfer deadline news, except the lifted notices (kind 3) of the later windows.
///
/// `BELGIUM_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of Belgium: nothing for kind 3 in a window numbered other than 0; otherwise `post_country_deadline_news` with the id
/// of `KEY_NATION_BELGIUM` in slot 5, sent to the rule set's nation (`transfer_rules::NATION_ID`).
/// Original: `BELGIUM_RULES::post_deadline_news` (0x424fa0, belgium_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn belgium_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) != 0 && kind as u8 == 3 {
        return;
    }
    covered!("sx21_25 belgium deadline news");
    post_country_deadline_news(this, window, kind, year, read_u32(KEY_NATION_BELGIUM), read_usize(this + transfer_rules::NATION_ID));
}

/// Comparer for `belgium_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_BELGIUM_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Posts a country's transfer deadline news item (0xfb2) to the managers of a nation's clubs: slot 0 the rule number
/// (+9), 1 the kind (the deadline state), 2 the window number (+1 of the window), 3 and 4 the window's date in `year`
/// (`exe::transfer_window_get_date`: day of the year and year), 5 `nation_id`; sent with
/// `exe::news_send_to_nation_club_managers` to `nation`.
pub(crate) unsafe fn post_country_deadline_news(this: usize, window: usize, kind: u32, year: u32, nation_id: u32, nation: usize) {
    let mut date = [0u8; 8];
    exe::transfer_window_get_date(window, date.as_mut_ptr() as usize, year);
    let (build, set) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    build(n, 0xfb2, 0);
    set(n, 0, read_u8(this + 9) as i8 as u32);
    set(n, 1, kind as u8 as i8 as u32);
    set(n, 2, read_u8(window + 1) as i8 as u32);
    set(n, 3, read_i16(date.as_ptr() as usize) as u32);
    set(n, 4, read_u16(date.as_ptr() as usize + 2) as u32);
    set(n, 5, nation_id);
    exe::news_send_to_nation_club_managers(read_usize(G_NEWS), n, nation);
}

/// Writes the Belgian transfer deadline story: the lower league, inter-club and general deadlines of the three windows;
/// the headline is the base one.
///
/// `BELGIUM_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT` of Belgium. As Germany's (`write_window_deadline_story`), with the
/// third window: state 0, window 2, 0x98a020 (the deadline has passed); state 1, window 2, 0x989f20 (today); state 2,
/// windows 1 and 2, 0x989e70 (next week). Another window: the text set from the shared buffer unchanged; a state above
/// 3: nothing.
/// Defect of the original: as Germany's, a window without a format sets the text from the stale shared buffer.
/// Original: `BELGIUM_RULES::write_deadline_news_text` (0x4250b0, belgium_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn belgium_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    if story == 0 {
        exe::newsitem_get_slot(news, 1);
        exe::newsitem_get_slot(news, 2);
        exe::newsitem_get_slot(news, 5);
        transfer_rules_write_deadline_news_text(this, news, 0, text);
        return;
    }
    let written = write_window_deadline_story(news, text, false, |state, window| match (state, window) {
        (3, _) => Some(Some((0x98a148, 2, false))),
        (0, 0) => Some(Some((0x98a0c4, 2, true))),
        (0, 1) => Some(Some((0x98a070, 2, false))),
        (0, 2) => Some(Some((0x98a020, 2, false))),
        (1, 0) => Some(Some((0x989fc8, 0xe, false))),
        (1, 1) => Some(Some((0x989f70, 2, false))),
        (1, 2) => Some(Some((0x989f20, 2, false))), // sx21_31: the Belgian deadline today
        (2, 0) => Some(Some((0x989ec4, 0xe, false))),
        (2, 1) | (2, 2) => Some(Some((0x989e70, 2, false))),
        (0..=2, _) => Some(None),
        _ => None,
    });
    if written {
        covered!("sx21_31 belgium deadline story");
    }
}

/// Comparer for `belgium_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_BELGIUM_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| belgium_rules_write_deadline_news_text(this, news, story, t), || format!("belgium_rules_write_deadline_news_text(story {})", story));
}

/// Writes a German or Belgian deadline story: `pick` gives the format of the news item's state (slot 1) and window
/// number (slot 2); the adjective is the one of the nation in slot 5 (`exe::nation_get_nationality_adjective`, 100
/// bytes); through the shared buffer (0xde1f64) into the text (`exe::text_set_string`); with `link`, a link (type
/// 0x7d5) on the adjective to the nation's national team (`exe::database_get_national_team`, `exe::text_add_link`).
pub(crate) unsafe fn write_window_deadline_story(news: usize, text: usize, link: bool, pick: impl Fn(u8, u8) -> DeadlineStory) -> bool {
    let state = exe::newsitem_get_slot(news, 1) as u8;
    let window = exe::newsitem_get_slot(news, 2) as u8;
    let nation = exe::newsitem_get_slot(news, 5);
    let Some(story) = pick(state, window) else {
        return false;
    };
    let mut adjective = [0u8; 100];
    let record = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
    if let Some((fmt, form, twice)) = story {
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        exe::nation_get_nationality_adjective(record, adjective.as_mut_ptr() as usize, 100, form);
        if twice {
            sprintf(BACKGROUND_TEXT, fmt, 100, 100, 100, 100, adjective.as_ptr(), adjective.as_ptr());
        } else {
            sprintf(BACKGROUND_TEXT, fmt, 100, 100, adjective.as_ptr());
        }
    }
    exe::text_set_string(text, BACKGROUND_TEXT as *const u8);
    if link {
        let team = exe::database_get_national_team(record);
        exe::text_add_link(text, adjective.as_ptr(), 0x7d5, team);
    }
    true
}

/// What a German or Belgian deadline story writes for a (state, window): `None` leaves the text alone (a state above
/// 3); `Some(None)` sets the text from the shared buffer as it is (a window without a format of its own: whatever the
/// buffer last held); `Some(Some((fmt, form, twice)))` formats it first, with the nationality adjective in form `form`
/// (once, or `twice`).
pub(crate) type DeadlineStory = Option<Option<(usize, u32, bool)>>;
