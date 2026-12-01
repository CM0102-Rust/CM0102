use super::*;

/// Decides whether an Italian loan is allowed: refuses outside the first two windows (9) and, in the five listed
/// divisions, with four players on loan from other clubs (0x25). `ITALY_RULES::can_loan_player(club, _player, msg,
/// reason)`: outside the first two windows (`exe::transfer_window_contains_date` with `[this+4]` and `[this+4]` + 0xc):
/// reason 9. A club of one of the five divisions (`KEY_CLUB_COMP_ITALIAN_SERIE_C1_A` to
/// `KEY_CLUB_COMP_ITALIAN_SERIE_C2_C`) with four players on loan from other clubs (ids below `G_STAFF_COUNT`, loan
/// contract `exe::contract_manager_get_loan_contract`) may not (0x25).
/// Original: `ITALY_RULES::can_loan_player` (0x661770, italy_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn italy_rules_can_loan_player(this: usize, club: usize, _player: usize, msg: usize, reason: *mut u16) -> u32 {
    let club = Club(club);
    // 0x8e8c40: push janela; push 0xae2c90; ecx = this -> thiscall, ret 8
    if exe::transfer_window_contains_date(this, G_CURRENT_DATE, read_usize(this + 4)) == 0 && exe::transfer_window_contains_date(this, G_CURRENT_DATE, read_usize(this + 4) + 0xc) == 0 {
        covered!("cqe_6 italy outside the window");
        return refuse_outside_window(this, msg, reason);
    }
    let comp = club.division().addr();
    if comp == 0 {
        return 1;
    }
    let id = read_usize(comp);
    if ![KEY_CLUB_COMP_ITALIAN_SERIE_C1_A, KEY_CLUB_COMP_ITALIAN_SERIE_C1_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C].iter().any(|&g| read_usize(g) == id) {
        return 1;
    }
    // 0x4cf6d0: push person; mov ecx, [0xae1050] -> thiscall, ret 4
    let mut n: i8 = 0;
    for k in 0..50usize {
        let p = club.squad(k);
        if p == 0 || read_usize(p) as i32 >= read_usize(G_STAFF_COUNT) as i32 || exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), p) == 0 {
            continue;
        }
        let cp = game_get_contract_and_store(p);
        let of = if cp != 0 { england_rules_club_of_contract(Contract(cp)) } else { 0 };
        if of != club.addr() {
            n = n.wrapping_add(1);
        }
    }
    if n >= 4 {
        covered!("cqe_6 italy four loaned out");
        if msg != 0 {
            let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
            let g = club.short_gender_name() as i8 as i32;
            text(msg, 0x9ea9dc, g, g, club.addr() + club::SHORT_NAME);
        }
        if !reason.is_null() {
            *reason = 0x25;
        }
        return 0;
    }
    1
}

/// the Italian rule (14): three windows, from 1 July to 27 September (moved to the Thursday [inference]), from 2 to 31
/// January, and from 1 July to 30 April [inference: the free-agent one]
/// Original: `ITALY_RULES::init_transfer_windows` (0x6613f0, italy_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn italy_rules_init_transfer_windows(this: usize) {
    covered!("cqk_2 italy");
    set_transfer_windows(this, 3, &ITALY_TRANSFER_WINDOWS, 0x9ea9a4, 0x52);
}

/// Tells whether a loan with an Italian club can end: in June (month 5) when asked by the loan check (flag), or on a date
/// inside one of the first two Italian windows (the third, free agents only, does not count).
///
/// `ITALY_RULES::can_end_loan(club, player, msg, date, flag)`, the vtable slot `transfer_rules_vtable::CAN_END_LOAN`,
/// from `can_end_loan` and from `transfer_manager_can_loan_player` (flag 1). Without a date, today
/// (`G_CURRENT_DATE`). With `flag` and the date's month (`exe::date_get_month`) June: 1. The date inside window 0 or
/// window 1 of the table at +4 (`exe::transfer_window_contains_date`: push window; push date; mov ecx, this): 1.
/// Otherwise 0 and, with a message, the text with the Italian adjective (`KEY_NATION_ITALY`, `loan_end_refusal_text`).
/// Original: `ITALY_RULES::can_end_loan` (0x6618f0, italy_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn italy_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let date = if date == 0 { G_CURRENT_DATE } else { date };
    if flag != 0 && exe::date_get_month(date) == 5 {
        covered!("mkc_2 italy june");
        return 1; // mkc2: Italy, June
    }
    if exe::transfer_window_contains_date(this, date, read_usize(this + 4)) != 0 || exe::transfer_window_contains_date(this, date, read_usize(this + 4) + 0xc) != 0 {
        return 1;
    }
    covered!("mkc_2 italy windows closed");
    if msg != 0 {
        loan_end_refusal_text(KEY_NATION_ITALY, club, player, msg);
    }
    0
}

pub(crate) unsafe extern "thiscall" fn compare_italy_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32>(IDX_ITALY_RULES_CAN_END_LOAN);
    rules_compare_can_end_loan(o, italy_rules_can_end_loan, "italy_rules_can_end_loan", this, club, player, msg, date, flag)
}

/// Builds Italy's transfer rules: three windows and a non-EU limit of 40.
///
/// `ITALY_RULES::ITALY_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96c96c, the three windows (`italy_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 40. Returns the object.
/// Original: `ITALY_RULES::ITALY_RULES` (0x661380, italy_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_italy_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_7 italy rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96c96c, italy_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 0x28); // sx21_7: forty non-EU players in Italy
    this
}

/// Comparer for `construct_italy_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_italy_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_ITALY_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_italy_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_italy_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Posts Italy's transfer deadline news, except the lifted notice (kind 3) of the third window (number 2).
///
/// `ITALY_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS` of
/// Italy: nothing for kind 3 in the window numbered 2; otherwise `post_country_deadline_news` with the rule set's nation
/// (`transfer_rules::NATION_ID`, its id in slot 5).
/// Original: `ITALY_RULES::post_deadline_news` (0x661a30, italy_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn italy_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) == 2 && kind as u8 == 3 {
        return;
    }
    covered!("sx21_24 italy deadline news");
    let nation = read_usize(this + transfer_rules::NATION_ID);
    post_country_deadline_news(this, window, kind, year, read_u32(nation), nation);
}

/// Comparer for `italy_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_ITALY_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Italy's squad limits of a match: an age rule (byte +6 21) and the players outside it (byte +8): four in Serie A and
/// Serie B, five elsewhere.
///
/// `ITALY_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff, byte +6 21 and byte +8 4 when the
/// id of the fixture's `competition()` is `KEY_CLUB_COMP_ITALIAN_SERIE_B` or `KEY_CLUB_COMP_ITALIAN_SERIE_A`, else 5
/// [inference: +6 an age and +8 how many may break it; the same pair as Belgium's]. The fixture is not checked.
/// Original: `ITALY_RULES::fill_squad_restrictions` (0x6619e0, italy_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn italy_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_14 italy squad limits");
    let id = read_u32(Fixture(fixture).competition().addr());
    let top = id == read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_B) || id == read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_A);
    fill_squad_restrictions_with(out, &[(6, 0x15), (8, if top { 4 } else { 5 })]); // sx21_14: four in Serie A and B
}

/// Comparer for `italy_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ITALY_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("italy_rules_fill_squad_restrictions", o, italy_rules_fill_squad_restrictions, this, fixture, out);
}

/// Whether a club may sign a player under the Italian rules: the base rules in the first two windows; in the third
/// only a free agent or a player leaving his club on a free (Bosman); outside the windows no (9).
///
/// `ITALY_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Italy. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. Inside window 0 or 1 (`date_in_window`): the base answer (`transfer_rules_can_sign_player`). Not inside
/// window 2 either: reason 9. Inside window 2: with a seller, a player without a contract
/// (`exe::contract_manager_get_contract`) or whose contract is not `leaving_on_bosman()`: reason 9; otherwise the base
/// answer.
/// Original: `ITALY_RULES::can_sign_player` (0x661520, italy_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn italy_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let refuse = || {
        if !reason.is_null() {
            *reason = 9;
        }
        0
    };
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        return refuse();
    }
    if date_in_window(this, date, 0) || date_in_window(this, date, 1) {
        return transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason);
    }
    if !date_in_window(this, date, 2) {
        return refuse();
    }
    let contract = || exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    if seller != 0 && (contract() == 0 || Contract(contract()).leaving_on_bosman() == 0) {
        covered!("sx21_21 italy third window not on a free");
        return refuse(); // sx21_21: the third window is for free transfers only
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `italy_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_ITALY_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("italy_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || italy_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Italian rules: the buyer only inside a window, and in the third
/// only with a pre-contract (a free transfer); a seller with exchange players only inside a window; otherwise the base
/// rules.
///
/// `ITALY_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Italy. A selling club (not `offer.buyer_club_id()`) without exchange players: the base answer
/// (`transfer_rules_can_make_offer`). Otherwise no window open on `date` (`exe::transfer_rules_find_open_window`): reason
/// 9. Inside window 0 or 1 (`date_in_window`): the base answer. Not inside window 2 either: reason 9. Inside window 2:
/// the buyer without `offer.pre_contract()`: reason 9; otherwise the base answer.
/// Original: `ITALY_RULES::can_make_offer` (0x661630, italy_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn italy_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let buyer = club == club_at(o.buyer_club_id() as isize).addr();
    if !buyer && o.exchange_players().addr() == 0 {
        return transfer_rules_can_make_offer(this, offer, club, date, reason);
    }
    let refuse = || {
        if !reason.is_null() {
            *reason = 9;
        }
        0
    };
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        return refuse();
    }
    if date_in_window(this, date, 0) || date_in_window(this, date, 1) {
        return transfer_rules_can_make_offer(this, offer, club, date, reason);
    }
    if !date_in_window(this, date, 2) {
        return refuse();
    }
    if buyer && o.pre_contract() == 0 {
        covered!("sx21_21 italy third window bid not on a free");
        return refuse(); // sx21_21: third window bids only on a free
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `italy_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_ITALY_RULES_CAN_MAKE_OFFER);
    compare_rule_check("italy_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || italy_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// Whether `date` is inside window `k` of the rule set (`exe::transfer_window_contains_date` with the 12-byte entry `k`
/// of the table at +4).
pub(crate) unsafe fn date_in_window(this: usize, date: usize, k: usize) -> bool {
    exe::transfer_window_contains_date(this, date, read_usize(this + 4) + k * 12) != 0
}

/// Writes the Italian transfer deadline story, with the free transfer wording for the third window; the headline is the
/// base one.
///
/// `ITALY_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT` of Italy. The news item's slots 1 (the deadline state), 2 (the
/// window number) and 5 (the nation) (`exe::newsitem_get_slot`). The headline (`story` 0): the base text
/// (`transfer_rules_write_deadline_news_text`). The story (`write_country_deadline_story`, adjective form 2): state 3,
/// clubs may buy again (0x98a148); state 0, the deadline has passed (0x9cce90, or the free transfer deadline 0x9eab38
/// from window 2); state 1, today (0x9eaae8, or 0x9eaa94); state 2, next week (0x9ccd2c, or 0x9eaa3c); another state
/// writes nothing.
/// Original: `ITALY_RULES::write_deadline_news_text` (0x661b40, italy_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn italy_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let state = exe::newsitem_get_slot(news, 1) as u8;
    let window = exe::newsitem_get_slot(news, 2) as u8 as i8;
    let nation = exe::newsitem_get_slot(news, 5);
    if story == 0 {
        transfer_rules_write_deadline_news_text(this, news, 0, text);
        return;
    }
    let free = window >= 2;
    let fmt = match state {
        3 => 0x98a148,
        0 => if free { 0x9eab38 } else { 0x9cce90 },
        1 => if free { 0x9eaa94 } else { 0x9eaae8 }, // sx21_30: the Italian deadline today
        2 => if free { 0x9eaa3c } else { 0x9ccd2c },
        _ => return,
    };
    covered!("sx21_30 italy deadline story");
    write_country_deadline_story(text, fmt, nation, 2);
}

/// Comparer for `italy_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_ITALY_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| italy_rules_write_deadline_news_text(this, news, story, t), || format!("italy_rules_write_deadline_news_text(story {})", story));
}

/// Writes a country's deadline story into a news text: the format `fmt` with the nationality adjective (form `form`,
/// 100 bytes, `exe::nation_get_nationality_adjective`) of the nation with index `nation` (`G_NATION_TABLE`) through the
/// shared buffer (0xde1f64) into the text (`exe::text_set_string`), then a link (type 0x7d5) on the adjective to that
/// nation's national team (`exe::database_get_national_team`, `exe::text_add_link`).
pub(crate) unsafe fn write_country_deadline_story(text: usize, fmt: usize, nation: u32, form: u32) {
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut adjective = [0u8; 100];
    let record = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
    exe::nation_get_nationality_adjective(record, adjective.as_mut_ptr() as usize, 100, form);
    sprintf(BACKGROUND_TEXT, fmt, 100, 100, adjective.as_ptr());
    exe::text_set_string(text, BACKGROUND_TEXT as *const u8);
    let team = exe::database_get_national_team(record);
    exe::text_add_link(text, adjective.as_ptr(), 0x7d5, team);
}
