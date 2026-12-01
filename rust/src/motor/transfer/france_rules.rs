use super::*;

/// the French rule (9): three windows, from 30 May to 31 August, from 1 September to 20 December and from 21 December
/// to 10 January (the dates move to weekdays [inference])
/// Original: `FRANCE_RULES::init_transfer_windows` (0x5c15e0, france_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn france_rules_init_transfer_windows(this: usize) {
    covered!("cqk_2 france");
    set_transfer_windows(this, 3, &FRANCE_TRANSFER_WINDOWS, 0x9cccf4, 0x4f);
}

/// Tells whether a loan with a French club can end (sent back or recalled): only on a date inside a French transfer
/// window.
///
/// `FRANCE_RULES::can_end_loan(club, player, msg, date, flag)`, the vtable slot `transfer_rules_vtable::CAN_END_LOAN`,
/// from `can_end_loan` (the loan screen, the AI loan request) and from `transfer_manager_can_loan_player` (each month
/// of the loan of a player owned by a French club, flag 1). Without a date, today (`G_CURRENT_DATE`). A French window
/// open on it (`exe::transfer_rules_find_open_window`, push 0; push date; ecx = rules): 1. Otherwise 0 and, with a
/// message, the text with the French adjective (`KEY_NATION_FRANCE`, `loan_end_refusal_text`). `flag` is not read.
/// Original: `FRANCE_RULES::can_end_loan` (0x5c1ed0, france_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn france_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, _flag: u32) -> u32 {
    let date = if date == 0 { G_CURRENT_DATE } else { date };
    if exe::transfer_rules_find_open_window(this, date, 0) != 0 {
        return 1; // mkc2: France, the window open
    }
    covered!("mkc_2 france window closed");
    if msg != 0 {
        loan_end_refusal_text(KEY_NATION_FRANCE, club, player, msg);
    }
    0
}

pub(crate) unsafe extern "thiscall" fn compare_france_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32>(IDX_FRANCE_RULES_CAN_END_LOAN);
    rules_compare_can_end_loan(o, france_rules_can_end_loan, "france_rules_can_end_loan", this, club, player, msg, date, flag)
}

/// The refusal text of a loan that cannot end before the deadline of nation `key` (`exe::nation_get_nationality_adjective`
/// of `[G_NATION_TABLE] + [key] · nation::SIZE`, 100 bytes, form 10: push; add esp, 0x10 -> cdecl): the club that
/// asks is the player's own (`club_job()`): "cannot be sent back" (0x9cd030); otherwise "cannot be recalled" (0x9ccfbc).
pub(crate) unsafe fn loan_end_refusal_text(key: usize, club: usize, player: usize, msg: usize) {
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut adjective = [0u8; 100];
    let nation = read_usize(G_NATION_TABLE).wrapping_add(read_usize(key).wrapping_mul(nation::SIZE));
    exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 100, 10);
    let format = if Staff(player).club_job().addr() == club { 0x9cd030 } else { 0x9ccfbc };
    text(msg, format, 100, 100, adjective.as_ptr());
}

/// Side-by-side comparer of a `can_end_loan`: the return and the message text (the copy starts on an emptied message and
/// the original's text is put back). Not named `compare_can_end_loan`: that is the 0x8d0530 comparer, glob-imported into
/// `motor.rs`, and a local function of the same name shadows it in the `PROLOGOS` table (the detour of 0x8d0530 then
/// lands here with the wrong arguments and calls a garbage `o`).
pub(crate) unsafe fn rules_compare_can_end_loan(o: unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32, r: unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32, name: &str, this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let ro = o(this, club, player, msg, date, flag);
    let to = message_text(msg);
    if msg != 0 {
        write_u8(msg, 0);
    }
    let rr = r(this, club, player, msg, date, flag);
    let tr = message_text(msg);
    if msg != 0 {
        core::ptr::copy_nonoverlapping(to.as_ptr(), msg as *mut u8, to.len());
    }
    SCOREBOARD.record(ro == rr && to == tr, || format!("{}(rules {:#x}, club {:#x}, player {:#x}, flag {}) original={} {:?} rust={} {:?}", name, this, club, player, flag, ro, String::from_utf8_lossy(&to), rr, String::from_utf8_lossy(&tr)));
    ro
}

/// Builds France's transfer rules: three windows, the base limits.
///
/// `FRANCE_RULES::FRANCE_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96ae48 and the three windows (`france_rules_init_transfer_windows`). Returns the object.
/// Original: `FRANCE_RULES::FRANCE_RULES` (0x5c1570, france_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_france_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_6 france rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96ae48, france_rules_init_transfer_windows); // sx21_6: the France vtable
    this
}

/// Comparer for `construct_france_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_france_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_FRANCE_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_france_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_france_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Posts France's transfer deadline news, except for the restricted window (number 1).
///
/// `FRANCE_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of France, from the transfer manager's window news: nothing for the window numbered 1; otherwise
/// `post_country_deadline_news` with the nation of `KEY_NATION_FRANCE` (id and record in `G_NATION_TABLE`).
/// Original: `FRANCE_RULES::post_deadline_news` (0x5c1a70, france_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn france_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) == 1 {
        return;
    }
    covered!("sx21_24 france deadline news");
    let id = read_u32(KEY_NATION_FRANCE);
    post_country_deadline_news(this, window, kind, year, id, read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE)));
}

/// Comparer for `france_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_FRANCE_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// On the day before France's second window opens, clears both window signing counts (bytes 0 and 1 of the 16-byte
/// counter entry) of every French club.
///
/// `FRANCE_RULES::daily_update(date)`, the vtable slot `transfer_rules_vtable::DAILY_UPDATE`, every day for the 28 rule
/// sets (`TRANSFER_MANAGER::daily_update`): `reset_window_signings` with two bytes (the second window opens on 1
/// September: the reset is on 31 August).
/// Original: `FRANCE_RULES::daily_update` (0x5c1710, france_rules.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_rules_daily_update(this: usize, date: usize) {
    covered!("sx21_20 france daily");
    reset_window_signings(this, date, 2); // sx21_20: France clears both counters
}

/// Comparer for `france_rules_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_france_rules_daily_update(this: usize, date: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_RULES_DAILY_UPDATE);
    compare_window_signings_reset("france_rules_daily_update", || o(this, date), || france_rules_daily_update(this, date));
}

/// Counts a completed signing by a French club: a free transfer in byte 1 of its counter entry, a purchase in byte 0.
///
/// `FRANCE_RULES::record_transfer(offer)`, the vtable slot `transfer_rules_vtable::RECORD_TRANSFER`: the buying club
/// (`club_at(offer.buyer_club_id())`), when its `nation()` is the rule set's (`transfer_rules::NATION_ID`): with
/// `offer.pre_contract()` set [inference: a free transfer], byte 1 of its `season_loans_entry` goes up; otherwise byte 0.
/// Original: `FRANCE_RULES::record_transfer` (0x5c17d0, france_rules.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_rules_record_transfer(this: usize, offer: usize) {
    let offer = Offer(offer);
    let club = club_at(offer.buyer_club_id() as isize);
    if club.nation().addr() != read_usize(this + transfer_rules::NATION_ID) {
        return;
    }
    covered!("sx21_20 france signing counted");
    let entry = season_loans_entry(club) + if offer.pre_contract() != 0 { 1 } else { 0 }; // sx21_20: free transfers in byte 1
    write_u8(entry, read_u8(entry).wrapping_add(1));
}

/// Comparer for `france_rules_record_transfer`: side by side over the buying club's counter entry.
pub(crate) unsafe extern "thiscall" fn compare_france_rules_record_transfer(this: usize, offer: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_RULES_RECORD_TRANSFER);
    let club = club_at(Offer(offer).buyer_club_id() as isize);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(season_loans_entry(club), 2)], || o(this, offer), || france_rules_record_transfer(this, offer));
    SCOREBOARD.record(equal, || format!("france_rules_record_transfer(offer {:#x}) original={:x?} rust={:x?}", offer, mo, mr));
}

/// Whether a French club may sign a player: in the restricted second window, one purchase and one free signing at
/// most; otherwise the base rules.
///
/// `FRANCE_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of France. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9 and 0. In the window numbered 1 (+1 of the window), with the club's counter entry (`season_loans_entry`): a
/// free agent (no seller) when byte 1 is already 1 or more: reason 0xf and 0; a purchase when byte 0 is already 1 or
/// more: reason 0x10 and 0. Otherwise the base answer (`transfer_rules_can_sign_player`).
/// Original: `FRANCE_RULES::can_sign_player` (0x5c1830, france_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn france_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    if read_u8(window + 1) == 1 {
        let entry = season_loans_entry(Club(club));
        let (byte, code) = if seller == 0 { (1, 0xf) } else { (0, 0x10) };
        if read_u8(entry + byte) as i8 >= 1 { // sx21_20: one of each in the restricted window
            covered!("sx21_20 france second signing refused");
            if !reason.is_null() {
                *reason = code;
            }
            return 0;
        }
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `france_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_FRANCE_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("france_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || france_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// France's squad limits of a match: five non-EU players (byte +5) in the French First Division, three elsewhere.
///
/// `FRANCE_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit] 5 when the fixture's `comp_id()` is `KEY_CLUB_COMP_FRENCH_FIRST_DIVISION`, else 3. The fixture is not checked.
/// Original: `FRANCE_RULES::fill_squad_restrictions` (0x5c1a30, france_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn france_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_14 france squad limits");
    let top = Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION);
    fill_squad_restrictions_with(out, &[(5, if top { 5 } else { 3 })]); // sx21_14: five in the French top flight
}

/// Comparer for `france_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_france_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_FRANCE_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("france_rules_fill_squad_restrictions", o, france_rules_fill_squad_restrictions, this, fixture, out);
}

/// Whether a club may take part in an offer under the French rules: in the restricted second window, a buyer with a
/// purchase (0x10) or a free signing (0xf) already made, or a seller whose exchange players would pass one purchase
/// (0x10), may not; otherwise the base rules.
///
/// `FRANCE_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// France. A selling club (not `offer.buyer_club_id()`) without exchange players (`offer.exchange_players()`): the base
/// answer (`transfer_rules_can_make_offer`). No window open on `date` (`exe::transfer_rules_find_open_window`): reason 9
/// and 0. In the window numbered 1, with the club's counter entry (`season_loans_entry`): the buyer with
/// `offer.pre_contract()` [inference: a free transfer] and byte 1 plus one above 1: reason 0xf; the buyer otherwise with
/// byte 0 plus one above 1: reason 0x10; the seller with the exchange list's count (its low byte) plus byte 0 above 1:
/// reason 0x10. Otherwise the base answer.
/// Original: `FRANCE_RULES::can_make_offer` (0x5c1930, france_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn france_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let buyer = club_at(o.buyer_club_id() as isize).addr();
    let list = o.exchange_players().addr();
    if club != buyer && list == 0 {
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
        let entry = season_loans_entry(Club(club));
        let (count, code) = if club != buyer {
            (read_u8(list) as i8 as i32 + read_u8(entry) as i8 as i32, 0x10)
        } else if o.pre_contract() != 0 {
            (read_u8(entry + 1) as i8 as i32 + 1, 0xf)
        } else {
            (read_u8(entry) as i8 as i32 + 1, 0x10)
        };
        if count > 1 { // sx21_21: one of each in the restricted window
            covered!("sx21_21 france offer over the window count");
            if !reason.is_null() {
                *reason = code;
            }
            return 0;
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `france_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_FRANCE_RULES_CAN_MAKE_OFFER);
    compare_rule_check("france_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || france_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// On the day before the second window opens, clears the first `bytes` bytes of the window signing counters (the
/// 16-byte entry of `season_loans_entry`) of every club of the rule set's nation.
///
/// The second window's opening date (the window table +4, entry +0xc) in `date`'s year (`exe::transfer_window_get_date`),
/// less a day (`exe::date_sub_days`), compared with `date` by year, then by day of the year; then each club
/// (`G_CLUB_COUNT` in `G_CLUB_TABLE`) whose `nation()` is the rule set's (`transfer_rules::NATION_ID`).
pub(crate) unsafe fn reset_window_signings(this: usize, date: usize, bytes: usize) {
    let (mut open, mut eve) = ([0u8; 8], [0u8; 8]);
    let d = exe::transfer_window_get_date(read_usize(this + 4) + 0xc, open.as_mut_ptr() as usize, read_u16(date + 2) as u32);
    let e = exe::date_sub_days(d, eve.as_mut_ptr() as usize, 1); // sx21_20: the day before
    if read_i16(e + 2) != read_i16(date + 2) || read_i16(e) != read_i16(date) {
        return;
    }
    let mut i: i32 = 0;
    while i < read_i32(G_CLUB_COUNT) {
        let club = club_at(i as isize);
        if club.nation().addr() == read_usize(this + transfer_rules::NATION_ID) {
            for k in 0..bytes {
                write_u8(season_loans_entry(club) + k, 0);
            }
        }
        i += 1;
    }
}

/// Side-by-side comparer of a `reset_window_signings` daily update over the counters table (16 bytes a club).
pub(crate) unsafe fn compare_window_signings_reset(name: &str, o: impl FnOnce(), r: impl FnOnce()) {
    let n = read_i32(G_CLUB_COUNT).max(0) as usize;
    let regions = [(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SEASON_LOAN_COUNTS), n * 16)];
    let (_, _, equal, _, _) = crate::comparison::side_by_side(&regions, o, r);
    SCOREBOARD.record(equal, || format!("{}: the counters table diverges", name));
}

/// Writes the French transfer deadline story: the general deadlines of the first window and the restrictions of the
/// third, with a link to the national team; the headline is the base one.
///
/// `FRANCE_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT` of France. The news item's slots 1, 2 and 5 are read first
/// (`exe::newsitem_get_slot`). The headline (`story` 0): the base text (`transfer_rules_write_deadline_news_text`). The
/// story (`write_window_deadline_story` with the link, adjective form 2): window 0, state 3 0x98a148, 0 0x9ccee0, 1
/// 0x9cce30, 2 0x9ccd80; window 2, state 3 0x9ccf60 (all restrictions lifted), 0 0x9cce90, 1 0x9ccde0, 2 0x9ccd2c.
/// Another window: the text set from the shared buffer unchanged and the link on an adjective never written. A state
/// above 3: nothing.
/// Defect of the original: in another window the link text is an uninitialised stack buffer (the copy uses zeros). The
/// French deadline news skip window 1 (`france_rules_post_deadline_news`), so it does not happen in play.
/// Original: `FRANCE_RULES::write_deadline_news_text` (0x5c1b90, france_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn france_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    if story == 0 {
        exe::newsitem_get_slot(news, 1);
        exe::newsitem_get_slot(news, 2);
        exe::newsitem_get_slot(news, 5);
        transfer_rules_write_deadline_news_text(this, news, 0, text);
        return;
    }
    let written = write_window_deadline_story(news, text, true, |state, window| match (state, window) {
        (3, 0) => Some(Some((0x98a148, 2, false))),
        (3, 2) => Some(Some((0x9ccf60, 2, false))),
        (0, 0) => Some(Some((0x9ccee0, 2, false))),
        (0, 2) => Some(Some((0x9cce90, 2, false))),
        (1, 0) => Some(Some((0x9cce30, 2, false))), // sx21_32: restrictions from tomorrow
        (1, 2) => Some(Some((0x9ccde0, 2, false))),
        (2, 0) => Some(Some((0x9ccd80, 2, false))),
        (2, 2) => Some(Some((0x9ccd2c, 2, false))),
        (0..=3, _) => Some(None),
        _ => None,
    });
    if written {
        covered!("sx21_32 france deadline story");
    }
}

/// Comparer for `france_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_FRANCE_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| france_rules_write_deadline_news_text(this, news, story, t), || format!("france_rules_write_deadline_news_text(story {})", story));
}
