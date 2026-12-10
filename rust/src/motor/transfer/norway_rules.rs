use super::*;

/// bytes at VA 0x9cf088 in cm0102.exe (.data starts 0x987000; the lowest fixed key in chaves_uso.csv is 0x9cf178 (KEY_COLOUR_BLACK), whose initial bytes  (string in .data)
pub(crate) const LOAN_DEADLINE_PASSED_MSG: usize = 0x9cf088;

/// Constructs a nation's transfer rules: base TRANSFER_RULES ctor, the nation vtable and the transfer windows.
pub(crate) unsafe fn construct_nation_rules(this: usize, a: [u32; 5], vtable: u32, n: u8, t: &[[u8; 6]], file: usize, row: u32) {
    exe::new_transfer_rules(this, a[0], a[1], a[2], a[3], a[4]);
    write_u32(this, vtable);
    set_transfer_windows(this, n, t, file, row);
}

/// As janelas da Noruega: uma janela, de 1º de setembro a 31 de agosto.
pub(crate) const NORWAY_TRANSFER_WINDOWS: [[u8; 6]; 2] = [
    [0x11, 0x00, 0xff, 0x01, 0x08, 0x01],
    [0x11, 0x00, 0xff, 0x1f, 0x07, 0x00], // cqm2: a Noruega
];

/// Constructs the Norway transfer rules (rule 17): one window, from 1 September to 31 August.
///
/// `NORWAY_RULES::NORWAY_RULES`; SEH frame only for the `new`, no destructor on the normal path: the transfer rules of
/// Norway (rule 17): the base (`exe::new_transfer_rules`), the vtable 0x96dfe4, 1 window from `NORWAY_TRANSFER_WINDOWS`. Returns the
/// object.
/// Original: `NORWAY_RULES::NORWAY_RULES` (0x7944f0, norway_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_norway_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("cqm_2 norway");
    construct_nation_rules(this, [a1, a2, a3, a4, a5], 0x96dfe4, 1, &NORWAY_TRANSFER_WINDOWS, 0xa69870, 0x51);
    this
}

/// Northern Ireland's transfer windows: one window, from 6 May (moved to the Saturday [inference]) to 20 March.
pub(crate) const NORTHERN_IRELAND_TRANSFER_WINDOWS: [[u8; 6]; 2] = [
    [0x10, 0x00, 0x06, 0x06, 0x04, 0x01], // cqm2: Northern Ireland
    [0x10, 0x00, 0xff, 0x14, 0x02, 0x00],
];

/// The transfer windows of Wales: one window, from 7 May (moving to the Sunday [inference]) to 20 March.
pub(crate) const WALES_TRANSFER_WINDOWS: [[u8; 6]; 2] = [
    [0x1a, 0x00, 0x00, 0x07, 0x04, 0x01], // cqm2: Wales
    [0x1a, 0x00, 0xff, 0x14, 0x02, 0x00],
];

/// Tells whether a club under the Norwegian rules can take a player on loan: only today inside one of the rules' transfer
/// windows.
///
/// `NORWAY_RULES::can_loan_player(club, player, msg, reason)`, the vtable slot `transfer_rules_vtable::CAN_LOAN_PLAYER` of
/// Norway and Holland, from `transfer_manager_can_loan_player` and `handle_player_accepted_terms` with the borrowing
/// club's nation. A window open today (`exe::transfer_rules_find_open_window`, push 0; push `G_CURRENT_DATE`; mov ecx,
/// this): 1. Otherwise, with a message, "The deadline for loans to <adjective> clubs has passed." (0x9cf088, the
/// adjective of the rules' nation `transfer_rules::NATION_ID`, form 2); the reason 9 (written even without a message)
/// and 0. `club` and `player` are not read.
/// Original: `NORWAY_RULES::can_loan_player` (0x794760, norway_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn norway_rules_can_loan_player(this: usize, _club: usize, _player: usize, msg: usize, reason: *mut u16) -> u32 {
    if exe::transfer_rules_find_open_window(this, G_CURRENT_DATE, 0) != 0 {
        return 1; // mkc5: Norway, the window open
    }
    covered!("mkc_5 norway deadline");
    if msg != 0 {
        let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        let mut adjective = [0u8; 100];
        exe::nation_get_nationality_adjective(read_usize(this + transfer_rules::NATION_ID), adjective.as_mut_ptr() as usize, 100, 2);
        text(msg, LOAN_DEADLINE_PASSED_MSG, 100, 100, adjective.as_ptr());
    }
    if !reason.is_null() {
        *reason = 9;
    }
    0
}

pub(crate) unsafe extern "thiscall" fn compare_norway_rules_can_loan_player(this: usize, club: usize, player: usize, msg: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_NORWAY_RULES_CAN_LOAN_PLAYER);
    england_rules_compare_can_loan(o, norway_rules_can_loan_player, "norway_rules_can_loan_player", this, club, player, msg, reason)
}

/// Posts Norway's transfer deadline news, except the lifted notices (kind 3).
///
/// `NORWAY_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of Norway: nothing for kind 3; otherwise `post_country_deadline_news` with the rule set's nation
/// (`transfer_rules::NATION_ID`, its id in slot 5).
/// Original: `NORWAY_RULES::post_deadline_news` (0x7947d0, norway_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn norway_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if kind as u8 == 3 {
        return;
    }
    covered!("sx21_24 norway deadline news");
    let nation = read_usize(this + transfer_rules::NATION_ID);
    post_country_deadline_news(this, window, kind, year, read_u32(nation), nation);
}

/// Comparer for `norway_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_norway_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_NORWAY_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Writes the Norwegian transfer deadline story for the passed, today and next week states; the headline and the other
/// states are the base text.
///
/// `NORWAY_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT` of Norway. The news item's slots 1 (the deadline state) and 5 (the
/// nation) (`exe::newsitem_get_slot`). The headline (`story` 0): the base text (`transfer_rules_write_deadline_news_text`).
/// The story (`write_country_deadline_story`): state 0, 0xa69974 (adjective form 2); state 1, 0xa698f8 (form 2); state
/// 2, 0xa698a8 (form 0xe); another state, the base text.
/// Original: `NORWAY_RULES::write_deadline_news_text` (0x7948e0, norway_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn norway_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let state = exe::newsitem_get_slot(news, 1) as u8;
    let nation = exe::newsitem_get_slot(news, 5);
    if story == 0 {
        transfer_rules_write_deadline_news_text(this, news, 0, text);
        return;
    }
    let (fmt, form) = match state {
        0 => (0xa69974, 2),
        1 => (0xa698f8, 2),
        2 => (0xa698a8, 0xe), // sx21_30: the Norwegian deadline next week
        _ => {
            transfer_rules_write_deadline_news_text(this, news, story, text);
            return;
        }
    };
    covered!("sx21_30 norway deadline story");
    write_country_deadline_story(text, fmt, nation, form);
}

/// Comparer for `norway_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_norway_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_NORWAY_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| norway_rules_write_deadline_news_text(this, news, story, t), || format!("norway_rules_write_deadline_news_text(story {})", story));
}

/// Norway's squad limits of a match: two non-EU players (byte +5) in every competition.
///
/// `NORWAY_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit] 2. The fixture is not read.
/// Original: `NORWAY_RULES::fill_squad_restrictions` (0x794740, norway_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn norway_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_16 norway squad limits");
    fill_squad_restrictions_with(out, &[(5, 2)]); // sx21_16: two non-EU players in Norway
}

/// Comparer for `norway_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_norway_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_NORWAY_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("norway_rules_fill_squad_restrictions", o, norway_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a Norwegian match, or 0: a player who joined his club after the first window closed (5),
/// one who joined in the last three days (2), otherwise the base rules.
///
/// `NORWAY_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of Norway. 0 without the fixture's `competition()`, in
/// `KEY_CLUB_COMP_RESERVE` or in a friendly (`exe::friendly_is_friendly_competition` on `G_FRIENDLY`). The first window's
/// closing date (the window table +4, entry +6) in the fixture's `season_year()` (`exe::transfer_window_get_date`)
/// before the player's `date_joined_club()` (by year, then by day of the year): 5. Then a real person (no player, or
/// an id below `G_STAFF_COUNT`) without a loan contract (`exe::contract_manager_get_loan_contract`) whose joining date
/// plus 3 days (`exe::date_add_days`) is after today (`G_CURRENT_DATE`): 2. Otherwise the base answer
/// (`base_ineligibility_code`).
/// Original: `NORWAY_RULES::get_ineligibility_code` (0x794610, norway_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn norway_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let player = Staff(player);
    let game = Fixture(fixture);
    let comp = game.competition().addr();
    if comp == 0 || read_u32(comp) == read_u32(KEY_CLUB_COMP_RESERVE) || exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        return 0;
    }
    let mut close = [0u8; 8];
    exe::transfer_window_get_date(read_usize(this + 4) + 6, close.as_mut_ptr() as usize, game.season_year() as u32);
    let (close_day, close_year) = (read_i16(close.as_ptr() as usize), read_u16(close.as_ptr() as usize + 2));
    let joined = player.addr() + staff::DATE_JOINED_CLUB;
    if close_year < read_u16(joined + 2) || (close_year == read_u16(joined + 2) && close_day < read_i16(joined)) {
        covered!("sx21_16 norway joined after the window");
        return 5; // sx21_16: joined after the window closed
    }
    if (player.is_null() || read_i32(player.addr()) < read_i32(G_STAFF_COUNT)) && exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), player) == 0 {
        let today = (read_i16(G_CURRENT_DATE), read_u16(G_CURRENT_DATE_YEAR));
        let mut later = [0u8; 8];
        let d = exe::date_add_days(joined, later.as_mut_ptr() as usize, 3); // sx21_16: three days
        if today.1 < read_u16(d + 2) || (today.1 == read_u16(d + 2) && today.0 < read_i16(d)) {
            covered!("sx21_16 norway joined three days ago");
            return 2;
        }
    }
    base_ineligibility_code(this, player.addr(), fixture)
}

/// Comparer for `norway_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_norway_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_NORWAY_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("norway_rules_get_ineligibility_code", o, norway_rules_get_ineligibility_code, this, player, fixture)
}
