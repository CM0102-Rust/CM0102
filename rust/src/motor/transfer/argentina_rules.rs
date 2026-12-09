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

/// On the day before Argentina's second window opens, clears the window signing count (byte 0 of the 16-byte counter
/// entry) of every Argentine club.
///
/// `ARGENTINA_RULES::daily_update(date)`, the vtable slot `transfer_rules_vtable::DAILY_UPDATE`, every day for the 28
/// rule sets (`TRANSFER_MANAGER::daily_update`): `reset_window_signings` with one byte (the second window opens on 14
/// December: the reset is on 13 December).
/// Original: `ARGENTINA_RULES::daily_update` (0x40a710, argentina_rules.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn argentina_rules_daily_update(this: usize, date: usize) {
    covered!("sx21_22 argentina daily");
    reset_window_signings(this, date, 1); // sx21_22: Argentina clears one counter
}

/// Comparer for `argentina_rules_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_argentina_rules_daily_update(this: usize, date: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ARGENTINA_RULES_DAILY_UPDATE);
    compare_window_signings_reset("argentina_rules_daily_update", || o(this, date), || argentina_rules_daily_update(this, date));
}

/// Counts a completed signing by an Argentine club (byte 0 of its counter entry).
///
/// `ARGENTINA_RULES::record_transfer(offer)`, the vtable slot `transfer_rules_vtable::RECORD_TRANSFER`: the buying club
/// (`club_at(offer.buyer_club_id())`), when its `nation()` is the rule set's (`transfer_rules::NATION_ID`): byte 0 of its
/// `season_loans_entry` goes up.
/// Original: `ARGENTINA_RULES::record_transfer` (0x40a810, argentina_rules.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn argentina_rules_record_transfer(this: usize, offer: usize) {
    let club = club_at(Offer(offer).buyer_club_id() as isize);
    if club.nation().addr() != read_usize(this + transfer_rules::NATION_ID) {
        return;
    }
    covered!("sx21_22 argentina signing counted");
    let entry = season_loans_entry(club);
    write_u8(entry, read_u8(entry).wrapping_add(1)); // sx21_22: one more signing
}

/// Comparer for `argentina_rules_record_transfer`: side by side over the buying club's counter byte.
pub(crate) unsafe extern "thiscall" fn compare_argentina_rules_record_transfer(this: usize, offer: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ARGENTINA_RULES_RECORD_TRANSFER);
    let club = club_at(Offer(offer).buyer_club_id() as isize);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(season_loans_entry(club), 1)], || o(this, offer), || argentina_rules_record_transfer(this, offer));
    SCOREBOARD.record(equal, || format!("argentina_rules_record_transfer(offer {:#x}) original={:x?} rust={:x?}", offer, mo, mr));
}

/// Whether an Argentine club may sign a player: in the second window, two signings at most (0xe); outside the windows
/// no (9); otherwise the base rules.
///
/// `ARGENTINA_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Argentina. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9 and 0. In the window numbered 1, a club whose counter (byte 0 of `season_loans_entry`) is already 2 or more:
/// reason 0xe and 0. Otherwise the base answer (`transfer_rules_can_sign_player`).
/// Original: `ARGENTINA_RULES::can_sign_player` (0x40a860, argentina_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn argentina_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    if read_u8(window + 1) == 1 && read_u8(season_loans_entry(Club(club))) as i8 >= 2 { // sx21_22: two signings in the second window
        covered!("sx21_22 argentina third signing refused");
        if !reason.is_null() {
            *reason = 0xe;
        }
        return 0;
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `argentina_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_argentina_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_ARGENTINA_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("argentina_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || argentina_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Argentine rules: in the second window, the move may not take
/// the club past two signings (0xe); outside the windows no (9); otherwise the base rules.
///
/// `ARGENTINA_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER`
/// of Argentina. The player's selling club (the club of his contract, kept in `G_CONTRACT_LOOKUP_RESULT`; none without a
/// contract). The seller with no exchange players (`offer.exchange_players()`): the base answer
/// (`transfer_rules_can_make_offer`). Otherwise no window open on `date` (`exe::transfer_rules_find_open_window`): reason
/// 9. In the window numbered 1: the club's counter (byte 0 of `season_loans_entry`) plus the players it gets (the
/// exchange list's count, its low byte, for the seller; 1 for anyone else) above 2: reason 0xe. Otherwise the base
/// answer.
/// Original: `ARGENTINA_RULES::can_make_offer` (0x40a900, argentina_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn argentina_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let seller = game_club_of_contract(game_get_contract_and_store(staff_at(o.target_staff_id() as isize).addr())).addr();
    let list = o.exchange_players().addr();
    if club == seller && list == 0 {
        return transfer_rules_can_make_offer(this, offer, club, date, reason);
    }
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    if read_u8(window + 1) == 1 {
        let gets = if club == seller { read_u8(list) as i8 } else { 1 };
        if read_u8(season_loans_entry(Club(club))) as i8 as i32 + gets as i32 > 2 { // sx21_23: two signings in the second window
            covered!("sx21_23 argentina offer over two signings");
            if !reason.is_null() {
                *reason = 0xe;
            }
            return 0;
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `argentina_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_argentina_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_ARGENTINA_RULES_CAN_MAKE_OFFER);
    compare_rule_check("argentina_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || argentina_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// Argentina's squad limits of a match: four foreign players (byte +2) in every competition.
///
/// `ARGENTINA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +2 [inference: the
/// foreign limit in the match squad] 4. The fixture is not read.
/// Original: `ARGENTINA_RULES::fill_squad_restrictions` (0x40aa10, argentina_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn argentina_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_15 argentina squad limits");
    fill_squad_restrictions_with(out, &[(2, 4)]); // sx21_15: four foreign players in Argentina
}

/// Comparer for `argentina_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_argentina_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ARGENTINA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("argentina_rules_fill_squad_restrictions", o, argentina_rules_fill_squad_restrictions, this, fixture, out);
}
