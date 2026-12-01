use super::*;

/// Argentina's transfer windows: two windows, from 24 July (moved to the Sunday [inference]) to 6 August (moved to the
/// Wednesday [inference]); and from 14 December (moved to the Sunday [inference]) to 4 March (moved to the Wednesday
/// [inference]).
pub(crate) const ARGENTINA_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x01, 0x00, 0x00, 0x18, 0x06, 0x01],
    [0x01, 0x00, 0x03, 0x06, 0x07, 0x00], // cqn1: a Argentina
    [0x01, 0x01, 0x00, 0x0e, 0x0b, 0x01],
    [0x01, 0x01, 0x03, 0x04, 0x02, 0x00],
];

/// the Argentina rule (1): two windows, from 24 July (moved to the Sunday [inference]) to 6 August (moved to the
/// Wednesday [inference]); from 14 December (moved to the Sunday [inference]) to 4 March (moved to the Wednesday
/// [inference])
/// Original: `ARGENTINA_RULES::init_transfer_windows` (0x40a620, argentina_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn argentina_rules_init_transfer_windows(this: usize) {
    covered!("cqn_1 argentina");
    set_transfer_windows(this, 2, &ARGENTINA_TRANSFER_WINDOWS, 0x987960, 0x50);
}

/// As janelas de Portugal: duas janelas, de 1º de junho a 1º de setembro; de 15 de dezembro a 15 de janeiro.
pub(crate) const PORTUGAL_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x13, 0x00, 0xff, 0x01, 0x05, 0x01],
    [0x13, 0x00, 0xff, 0x01, 0x08, 0x00], // cqn1: a Portugal
    [0x13, 0x01, 0xff, 0x0f, 0x0b, 0x01],
    [0x13, 0x01, 0xff, 0x0f, 0x00, 0x00],
];

/// South Korea's transfer windows: one window, from 25 November (moved to the Sunday [inference]) to 25 July.
pub(crate) const SOUTH_KOREA_TRANSFER_WINDOWS: [[u8; 6]; 2] = [
    [0x1b, 0x00, 0x00, 0x19, 0x0a, 0x01],
    [0x1b, 0x00, 0xff, 0x19, 0x06, 0x00], // cqn1: South Korea
];

/// The base answer of vtable slot 0x14: always 1 (no country of 3.9.68 overrides it).
///
/// `TRANSFER_RULES::rule_slot_5(_a1, _a2, _a3)`: returns 1 without reading its arguments.
/// Original: `TRANSFER_RULES::rule_slot_5` (0x40a5f0, argentina_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_rules_rule_slot_5(_this: usize, _a1: u32, _a2: u32, _a3: u32) -> u32 {
    covered!("sx21_4 slot 5");
    1 // sx21_4: slot 5 allows
}

/// Comparer for `transfer_rules_rule_slot_5`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_rule_slot_5(this: usize, a1: u32, a2: u32, a3: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32) -> u32>(IDX_TRANSFER_RULES_RULE_SLOT_5)(this, a1, a2, a3);
    let c = transfer_rules_rule_slot_5(this, a1, a2, a3);
    SCOREBOARD.record(r == c, || format!("transfer_rules_rule_slot_5 original={} rust={}", r, c));
    r
}

/// The base loan check: every loan is allowed.
///
/// `TRANSFER_RULES::can_loan_player(_club, _player, _msg, _reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_LOAN_PLAYER` of the countries without a loan rule: returns 1, writing no message nor
/// reason.
/// Original: `TRANSFER_RULES::can_loan_player` (0x40a600, argentina_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_loan_player(_this: usize, _club: usize, _player: usize, _msg: usize, _reason: *mut u16) -> u32 {
    covered!("sx21_4 base loan check");
    1 // sx21_4: the loan is allowed
}

/// Comparer for `transfer_rules_can_loan_player`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_loan_player(this: usize, club: usize, player: usize, msg: usize, reason: *mut u16) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_TRANSFER_RULES_CAN_LOAN_PLAYER)(this, club, player, msg, reason);
    let c = transfer_rules_can_loan_player(this, club, player, msg, reason);
    SCOREBOARD.record(r == c, || format!("transfer_rules_can_loan_player(club {:#x}, player {:#x}) original={} rust={}", club, player, r, c));
    r
}

/// The base check of a loan's end: a loaned player may be recalled or sent back at any time.
///
/// `TRANSFER_RULES::can_end_loan(_club, _player, _msg, _date, _flag)`, the vtable slot
/// `transfer_rules_vtable::CAN_END_LOAN` of the countries without a loan deadline (England among them): returns 1.
/// Original: `TRANSFER_RULES::can_end_loan` (0x40a610, argentina_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_end_loan(_this: usize, _club: usize, _player: usize, _msg: usize, _date: usize, _flag: u32) -> u32 {
    covered!("sx21_4 base loan end");
    1 // sx21_4: the loan may end
}

/// Comparer for `transfer_rules_can_end_loan` (`rules_compare_can_end_loan`: the return and the message).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32>(IDX_TRANSFER_RULES_CAN_END_LOAN);
    rules_compare_can_end_loan(o, transfer_rules_can_end_loan, "transfer_rules_can_end_loan", this, club, player, msg, date, flag)
}

/// The date of a transfer window entry in a given year.
///
/// `transfer_window_get_date(out, year)`, on a 6-byte window date (`this`): the Date (`exe::date_date_549f70`) with the
/// day (+3, signed), the month (+4), `year` and the weekday the date moves to (+2, signed; -1 none) [inference].
/// Returns `out`.
/// Original: `transfer_window_get_date` (0x40a7d0, argentina_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn transfer_window_get_date(this: usize, out: usize, year: u32) -> usize {
    covered!("sx21_5 window date");
    exe::date_date_549f70(out as *mut [u16; 4], read_u8(this + 3) as i8 as i16 as u16 as u32, read_u8(this + transfer_window::MONTH) as u32, year, read_u8(this + 2) as i8 as i16 as u16 as u32); // sx21_5: the day and the month
    out
}

/// Comparer for `transfer_window_get_date`: side by side over the 8 bytes of the date.
pub(crate) unsafe extern "thiscall" fn compare_transfer_window_get_date(this: usize, out: usize, year: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_TRANSFER_WINDOW_GET_DATE);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(out, 8)], || o(this, out, year), || transfer_window_get_date(this, out, year));
    SCOREBOARD.record(equal && ro == rr, || format!("transfer_window_get_date(window {:#x}, year {}) original={:x?} rust={:x?}", this, year as u16, mo, mr));
    ro
}

/// Builds Argentina's transfer rules: two windows and a foreign player limit of 20.
///
/// `ARGENTINA_RULES::Argentina_rules(a1..a5)`, once, when the transfer manager builds its rules (0x8d2743). The base
/// with the five arguments, the vtable 0x9674a0, the two windows (`argentina_rules_init_transfer_windows`) and
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` 20. Returns the object.
/// Original: `ARGENTINA_RULES::Argentina_rules` (0x40a580, argentina_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_argentina_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_6 argentina rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x9674a0, argentina_rules_init_transfer_windows);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 0x14); // sx21_6: 20 foreign players
    this
}

/// Comparer for `construct_argentina_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_argentina_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_ARGENTINA_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_argentina_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_argentina_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Writes the Argentine deadline story when the second window lifts the restrictions, else the base text.
///
/// `ARGENTINA_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT` of Argentina. The news item's slots 1 (the deadline state), 2 (the
/// window number) and 5 (the nation) (`exe::newsitem_get_slot`). The story (`story` set) of state 3 (lifted) in window
/// 1: the format 0x98799c (Argentine clubs may buy again, two signings at most before February) with the nationality
/// adjective (`format_with_nationality`) into the text (`exe::text_set_string`). Otherwise the base text
/// (`transfer_rules_write_deadline_news_text`).
/// Original: `ARGENTINA_RULES::write_deadline_news_text` (0x40aa30, argentina_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn argentina_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let state = exe::newsitem_get_slot(news, 1) as u8;
    let window = exe::newsitem_get_slot(news, 2) as u8;
    let nation = exe::newsitem_get_slot(news, 5);
    if state == 3 && window == 1 && story != 0 { // sx21_31: the second window opens
        covered!("sx21_31 argentina second window story");
        format_with_nationality(0x98799c, nation);
        exe::text_set_string(text, BACKGROUND_TEXT as *const u8);
        return;
    }
    transfer_rules_write_deadline_news_text(this, news, story, text);
}

/// Comparer for `argentina_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_argentina_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_ARGENTINA_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| argentina_rules_write_deadline_news_text(this, news, story, t), || format!("argentina_rules_write_deadline_news_text(story {})", story));
}
