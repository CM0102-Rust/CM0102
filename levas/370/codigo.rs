/// The person's name from a news item's name ids into `buf` (`exe::database_format_name_from_ids`, the size of `buf`,
/// mode `mode`: 1 in a body, 5 in a headline).
pub(crate) unsafe fn news_text_name_n<const N: usize>(ids: (u32, u32, u32), buf: &mut [u8; N], mode: u32, id: u32) {
    exe::database_format_name_from_ids(ids.0, ids.1, ids.2, buf.as_mut_ptr(), N as u32, mode, id);
}

/// Links the person's name in `buf` to the person (0x7d7) when the news item's names still match him
/// (`exe::database_staff_matches_names`).
pub(crate) unsafe fn news_text_link_name_n<const N: usize>(out: usize, buf: &[u8; N], id: u32, ids: (u32, u32, u32)) {
    let p = staff_at(id as i32 as isize);
    if exe::database_staff_matches_names(p, ids.0, ids.1, ids.2, 0usize) != 0 {
        exe::text_add_link(out, buf.as_ptr(), 0x7d7, p);
    }
}

/// The club of a news slot with its short name's address and gender (signed, as the templates take it).
pub(crate) unsafe fn news_text_club(id: u32) -> (usize, i32) {
    let c = club_at(id as i32 as isize);
    (c.addr() + club::SHORT_NAME, c.short_gender_name() as i8 as i32)
}

/// Writes the headline or the body of the news that a club gets a percentage of a player's transfer fee by a
/// sell-on clause.
///
/// `write_sale_percentage_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 400 bytes; mode 1
/// in the body, 5 in the headline), the percentage in slot 4 (signed byte), the club of slot 5. The headline: "<club>
/// get <percentage>% of <name>'s transfer fee" (0xa9721c) and the links to the club (0x7d5) and the person (0x7d7).
/// The body: "<club> have been given <money> because of a <percentage>% sell-on clause for <name>'s transfer from
/// <club 2> to <club 3>." (0xa97290; the money of slot 7, `news_text_money`; club 2 of slot 6, club 3 of slot 9) and
/// the links to the three clubs and the person.
///
/// Defect of the original: the body passes the grammar markers as club 1, club 1, club 2, club 2, 0x64, club 3,
/// club 3, while the template asks club 1, club 1, the name's 0x64, club 2, club 2: the name's possessive takes club
/// 2's gender and club 2's second mark takes 0x64. The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_sale_percentage_news_text` (0x8db580, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_sale_percentage_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x190];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    let percentage = slot(4) as u8 as i8 as i32;
    let s5 = slot(5);
    let (c1, g1) = news_text_club(s5);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9721c, g1, g1, 0x64, c1, percentage, np); // "<club> get <n>% of <name>'s transfer fee"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s5);
    } else {
        let (s6, s9) = (slot(6), slot(9));
        let mut money = [0u8; 0x34];
        news_text_money(slot(7), &mut money);
        news_text_name_n(ids, &mut name, 1, person);
        let ((c2, g2), (c3, g3)) = (news_text_club(s6), news_text_club(s9));
        covered!("rxs1_1 sale percentage body");
        fmt(NEWS_TEXT_BUFFER, 0xa97290, g1, g1, g2, g2, 0x64, g3, g3, c1, money.as_ptr() as usize, percentage, np, c2, c3); // rxs1_1: sell-on clause
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s5);
        news_text_link_club(out, s6);
        news_text_link_club(out, s9);
    }
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_sale_percentage_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_sale_percentage_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SALE_PERCENTAGE_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_sale_percentage_news_text(this, news, full, t), || format!("write_sale_percentage_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a club paid another club money after a player's league or
/// international appearances.
///
/// `write_appearance_money_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 400 bytes; mode
/// 1 in the body, 5 in the headline), the money of slot 4 (`news_text_money`), the receiving club of slot 6. The
/// headline: "<club> receive <money> from <name>'s transfer deal" (0xa973b4) and the links to the club (0x7d5) and the
/// person (0x7d7). The body: "<payer> have paid <club> <money> as part of the <name>'s transfer deal." with the paying
/// club of slot 8 and, by the kind (slot 7 as a byte: 2 league games, otherwise international games) and the count
/// (slot 5: 1 "his first ... game", otherwise "<count> ... games"), the second sentence naming the payer again:
/// 0xa977b4 / 0xa97690 (league) or 0xa97564 / 0xa9742c (international); the links to the payer, the club and the
/// person.
/// Original: `TRANSFER_MANAGER::write_appearance_money_news_text` (0x8dba80, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_appearance_money_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x190];
    let np = name.as_ptr() as usize;
    let mut money = [0u8; 0x34];
    let mp = money.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    let (cash, s6) = (slot(4), slot(6));
    let (club, gc) = news_text_club(s6);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        news_text_money(cash, &mut money);
        fmt(NEWS_TEXT_BUFFER, 0xa973b4, gc, gc, 0x64, club, mp, np); // "<club> receive <money> from <name>'s transfer deal"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s6);
    } else {
        let (count, kind, s8) = (slot(5), slot(7) as u8, slot(8));
        news_text_name_n(ids, &mut name, 1, person);
        news_text_money(cash, &mut money);
        let (payer, gp) = news_text_club(s8);
        if count == 1 {
            let t = if kind == 2 { 0xa977b4 } else { 0xa97564 }; // "... his first league / international game ..."
            fmt(NEWS_TEXT_BUFFER, t, gp, gp, gc, gc, 0x64, gp, gp, payer, club, mp, np, payer);
        } else {
            covered!("rxs1_1 appearance money with a count");
            let t = if kind == 2 { 0xa97690 } else { 0xa9742c }; // "... <count> league / international games ..."
            fmt(NEWS_TEXT_BUFFER, t, gp, gp, gc, gc, 0x64, gp, gp, payer, club, mp, np, count, payer); // rxs1_1: appearance count
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s8);
        news_text_link_club(out, s6);
    }
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_appearance_money_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_appearance_money_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_APPEARANCE_MONEY_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_appearance_money_news_text(this, news, full, t), || format!("write_appearance_money_news_text(news {:#x}, full {})", news, full));
}

/// The template of the transfer delay request by the reason (slot 10 as a byte), for an exchange deal (slot 6 = 0x11,
/// "transfer to") or a plain one ("transfer from"); `None` leaves the text buffer as it was.
fn transfer_delay_template(exchange: bool, reason: u8) -> Option<usize> {
    if exchange {
        match reason {
            0 => Some(0xa994a4), // "... by a week."
            r if r & 5 != 0 => Some(0xa993b8), // "... no space in their squad for the exchanged player(s)."
            r if r & 0x23 != 0 => Some(0xa992ec), // "... too many staff employed."
            _ => None,
        }
    } else {
        match reason {
            0 => Some(0xa9924c), // "... by a week."
            3 => Some(0xa9917c), // "... cannot afford the transfer fee."
            4 => Some(0xa990a4), // "... not have enough space in their squad."
            0x22 => Some(0xa98fd8), // "... too many staff employed."
            _ => None,
        }
    }
}

/// Writes the headline or the body of the news that a club would like to delay a player's transfer by a week, and
/// whether the delay was accepted.
///
/// `write_transfer_delay_request_news_text(news, full, out)`: the person of slot 2 (name from slots 3-5 into 300
/// bytes; mode 1 in the body, 5 in the headline). The headline: "<name> transfer delayed" (0xa98f64) and the person's
/// link (0x7d7). The body: clubs of slots 0 and 1; in an exchange deal (slot 6 = 0x11) the asking club is slot 0 and
/// the other slot 1, otherwise the reverse; "<asking club> would like to delay <name>'s transfer to/from <other> by a
/// week" with the reason of slot 10 (`transfer_delay_template`); a reason without a template sets the text buffer as
/// it was. With an answer (slot 7 ≠ 0), "<club> have accepted the delay." (slot 8 ≠ 0, 0xa98f98) or "<club> have
/// cancelled the transfer." (0xa96bb4) is appended, the club being slot 1 in an exchange deal and slot 0 otherwise.
/// Then the links to the person, the club of slot 1 and the club of slot 0.
///
/// Defect of the original: an exchange deal with a reason outside 0, 5 and 0x23 (and a plain deal outside 0, 3, 4 and
/// 0x22) writes no body and sets the text to whatever the shared text buffer held before. The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_transfer_delay_request_news_text` (0x8ddc70, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_transfer_delay_request_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(2), (slot(3), slot(4), slot(5)));
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa98f64, 0x64, np); // "<name> transfer delayed"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (s0, s1) = (slot(0), slot(1));
    let exchange = slot(6) as u8 == 0x11;
    let answered = slot(7) as u8 != 0;
    let accepted = slot(8) as u8 != 0;
    let reason = slot(10) as u8;
    news_text_name_n(ids, &mut name, 1, person);
    let (asking, other) = if exchange { (s0, s1) } else { (s1, s0) };
    if let Some(t) = transfer_delay_template(exchange, reason) {
        let ((ca, ga), (co, go)) = (news_text_club(asking), news_text_club(other));
        covered!("rxs1_1 delay request body");
        fmt(NEWS_TEXT_BUFFER, t, ga, ga, 0x64, go, go, ca, np, co); // rxs1_1: the delay request
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if answered {
        let (c, g) = news_text_club(if exchange { s1 } else { s0 });
        let t = if accepted { 0xa98f98 } else { 0xa96bb4 }; // "<club> have accepted the delay." / "... cancelled the transfer."
        fmt(NEWS_TEXT_BUFFER, t, g, g, c);
        exe::text_append_string(out, NEWS_TEXT_BUFFER);
    }
    news_text_link_name_n(out, &name, person, ids);
    news_text_link_club(out, s1);
    news_text_link_club(out, s0);
}

/// Comparer for `write_transfer_delay_request_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_transfer_delay_request_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRANSFER_DELAY_REQUEST_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_transfer_delay_request_news_text(this, news, full, t), || format!("write_transfer_delay_request_news_text(news {:#x}, full {})", news, full));
}

/// The transfer manager's offer a news item points to: the offer at `index` in its offer array (the first one when
/// the index is not below the count); null when that place is empty.
pub(crate) unsafe fn news_offer_at(index: i32) -> Offer {
    let tm = read_usize(G_TRANSFER_MANAGER);
    let offers = read_usize(tm);
    let at = if index < read_i32(tm + 4) { offers.wrapping_add((index as usize).wrapping_mul(4)) } else { offers };
    Offer(read_usize(at))
}

/// Stores `value` in slot `k` of the news item for the current human manager (`exe::news_set_item_slot`, with the
/// news item's id at +0xd6 and the last argument `last`).
pub(crate) unsafe fn news_store_item_slot(news: usize, k: u32, value: u32, last: u32) {
    let human = scout_manager_current_human_manager();
    exe::news_set_item_slot(read_usize(G_NEWS), human, read_usize(news + 0xd6), k, value, last);
}

/// The cash amount `value` as display text (unit 6) into a 100-byte buffer.
pub(crate) unsafe fn news_text_money_100(value: u32, buf: &mut [u8; 0x64]) {
    let amount = exe::cash_get_display_amount(&value, 6);
    exe::cash_format_money(buf.as_mut_ptr() as usize, 0x64, amount, 6);
}

/// Writes the headline or the body of the news that a club removed, or no longer wants, a player in a part exchange
/// deal.
///
/// `write_exchange_player_removed_news_text(news, full, out)`: the exchange player of slot 6 (name from slots 7-9 into
/// 300 bytes; mode 1 in the body, 5 in the headline). The headline: "<name> removed from transfer deal" (0xa94fc0) and
/// his link (0x7d7). The body: the clubs of slots 0 and 1, the target of slot 2 (name from slots 3-5), the fees of
/// slots 10 and 11 and the reason of slot 12 (a word). When slot 11 is below slot 10, slot 10 is written as money
/// (100 bytes) and the template adds "The transfer fee will be adjusted to <money>.". Reason 0x16: "<club 0> have
/// removed <exchange player> from <club 1>'s part exchange deal for <target> as they cannot afford the player's
/// wages." (0xa997fc / 0xa9971c); otherwise "<club 0> have decided that they do not want <exchange player> in part
/// exchange for <club 1>'s <target>." (0xa99608 / 0xa99540). Then the links to the two clubs (0x7d5), the target and
/// the exchange player (0x7d7).
/// Original: `TRANSFER_MANAGER::write_exchange_player_removed_news_text` (0x8de320, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_exchange_player_removed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(6), (slot(7), slot(8), slot(9)));
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa94fc0, np); // "<name> removed from transfer deal"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (s0, s1, target, target_ids) = (slot(0), slot(1), slot(2), (slot(3), slot(4), slot(5)));
    let (fee, old_fee, reason) = (slot(10) as i32, slot(11) as i32, slot(12) as u16);
    let mut target_name = [0u8; 0x12c];
    news_text_name_n(target_ids, &mut target_name, 1, target);
    news_text_name_n(ids, &mut name, 1, person);
    let mut money = [0u8; 0x64];
    let adjusted = old_fee < fee;
    if adjusted {
        news_text_money_100(fee as u32, &mut money);
    }
    let ((c0, g0), (c1, g1)) = (news_text_club(s0), news_text_club(s1));
    let tp = target_name.as_ptr() as usize;
    let t = match (reason == 0x16, adjusted) {
        (true, true) => 0xa997fc, // "... cannot afford the player's wages. ... adjusted to <money>."
        (true, false) => 0xa9971c,
        (false, true) => 0xa99608, // "... do not want <player> in part exchange ... adjusted to <money>."
        (false, false) => 0xa99540,
    };
    if adjusted {
        covered!("rxs1_2 exchange player removed with the fee adjusted");
        fmt(NEWS_TEXT_BUFFER, t, g0, g0, g1, g1, c0, np, c1, tp, money.as_ptr() as usize); // rxs1_2: exchange player removed
    } else {
        fmt(NEWS_TEXT_BUFFER, t, g0, g0, g1, g1, c0, np, c1, tp);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s0);
    news_text_link_club(out, s1);
    news_text_link_name_n(out, &target_name, target, target_ids);
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_exchange_player_removed_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_exchange_player_removed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_EXCHANGE_PLAYER_REMOVED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_exchange_player_removed_news_text(this, news, full, t), || format!("write_exchange_player_removed_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a proposed transfer cannot proceed because of a nation's
/// transfer deadline.
///
/// `write_offer_on_hold_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 300 bytes; mode 1
/// in the body, 5 in the headline), the buying club of slot 4, the state in slot 10. With state 1 (not known yet) the
/// offer is looked up (`news_offer_at` with slot 11; slot 12 its serial): none gives 4; one with that serial keeps
/// state 1 in status 1 and takes its status otherwise; one for the same player (`.target_staff_id()`) and buyer
/// (`.buyer_club_id()`) gives 0, anything else 4; a new state is stored in slot 10 (`news_store_item_slot`). The
/// headline: "<name> transfer to <buyer> put on hold" (0xa9c180), the links to the person (0x7d7) and the buyer
/// (0x7d5). The body: the nationality adjective of the nation of slot 9 (100 bytes,
/// `exe::nation_get_nationality_adjective` with 10); with no selling club (slot 5 = −1) "<name>'s proposed transfer to
/// <buyer> cannot proceed at the current time due to the <adjective> transfer deadline." (0xa9c218), otherwise "...
/// from <seller> to <buyer> ..." (0xa9c2e0); then the links to the person, the buyer and the seller (when there is
/// one).
///
/// Defect of the original: in states 0 and 3 it formats "A new offer was made by <buyer>" (0xa9c1dc) into the text
/// buffer but never appends it, so the news never shows it. The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_offer_on_hold_news_text` (0x8e1370, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_offer_on_hold_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    let s4 = slot(4);
    let mut state = slot(10) as u8;
    if state == 1 {
        let (index, serial) = (slot(11) as i32, slot(12));
        let o = news_offer_at(index);
        let found = if o.is_null() {
            Some(4)
        } else if o.serial() as u32 == serial {
            if o.status() == 1 { None } else { Some(o.status()) }
        } else if o.target_staff_id() as u32 == person && o.buyer_club_id() as u32 == s4 {
            Some(0)
        } else {
            Some(4)
        };
        if let Some(v) = found {
            state = v;
            news_store_item_slot(news, 10, v as i8 as i32 as u32, 0);
        }
    }
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (buyer, gb) = news_text_club(s4);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9c180, 0x64, gb, gb, np, buyer); // "<name> transfer to <buyer> put on hold"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        news_text_link_club(out, s4);
        return;
    }
    let (s5, s9) = (slot(5), slot(9));
    news_text_name_n(ids, &mut name, 1, person);
    let mut adjective = [0u8; 0x64];
    let ap = adjective.as_mut_ptr() as usize;
    exe::nation_get_nationality_adjective(nation_by_id(s9 as usize), ap, 0x64, 10);
    if s5 == u32::MAX {
        covered!("rxs1_2 offer on hold without a seller");
        fmt(NEWS_TEXT_BUFFER, 0xa9c218, 0x64, gb, gb, 0x64, 0x64, np, buyer, ap); // rxs1_2: on hold, no seller
    } else {
        let (seller, gs) = news_text_club(s5);
        fmt(NEWS_TEXT_BUFFER, 0xa9c2e0, 0x64, gs, gs, gb, gb, 0x64, 0x64, np, seller, buyer, ap);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if state == 0 || state == 3 {
        fmt(NEWS_TEXT_BUFFER, 0xa9c1dc, gb, gb, buyer); // "A new offer was made by <buyer>", never appended
    }
    news_text_link_name_n(out, &name, person, ids);
    news_text_link_club(out, s4);
    if s5 != u32::MAX {
        news_text_link_club(out, s5);
    }
}

/// Comparer for `write_offer_on_hold_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_offer_on_hold_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OFFER_ON_HOLD_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_offer_on_hold_news_text(this, news, full, t), || format!("write_offer_on_hold_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a club offered to loan a player until a date, and the parent
/// club's answer.
///
/// `write_loan_offer_news_text(news, full, out)`: the answer in slot 9; with none yet (0) the offer is looked up
/// (`news_offer_at` with slot 6; slot 7 its serial), and an offer with that serial and a status stores the status in
/// slot 9 (`news_store_item_slot`, the news item itself as the last argument). The person of slot 0 (name from slots
/// 1-3 into 300 bytes; mode 1 in the body, 5 in the headline), the bidding club of slot 4. The headline: "<bidder> loan
/// offer for <name>" (0xa9c3d4), the links to the bidder (0x7d5) and the person (0x7d7). The body: the parent club of
/// slot 5, the wage of slot 8 (a local `STAFF_CONTRACT` and `exe::staff_contract_format_wage_text` with 2, 2), the
/// date of slots 10 (day) and 11 (year) as a long date (200 bytes). When the parent club's `.manager()` is not the
/// current human manager (or there is none): "<bidder> have made an offer to loan <parent>'s <name> until <date>."
/// (0xa9c550), otherwise "<bidder> have made an offer to loan <name> until <date>." (0xa9c4c0). When the manager is the
/// human (by equality alone) and the wage is above 0: "They will take over this player's wages for that period."
/// (0xa9c484) when it equals slot 12, otherwise "They will pay <wage> towards the player's wages for that period."
/// (0xa9c42c), appended. The answer: 0xf or 8 "<parent> have accepted the offer." (0xa8f660), 2 "... rejected ..."
/// (0xa8f620), 1 "... decided to negotiate ..." (0xa8f6a0, the parent's long name and gender), appended when not empty;
/// any other empties the text buffer. Then the links to the bidder, the parent and the person.
/// Original: `TRANSFER_MANAGER::write_loan_offer_news_text` (0x8e19c0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_loan_offer_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut answer = slot(9) as u8;
    if answer == 0 {
        let (index, serial) = (slot(6) as i32, slot(7));
        let o = news_offer_at(index);
        if !o.is_null() && o.serial() as u32 == serial && o.status() != 0 {
            answer = o.status();
            news_store_item_slot(news, 9, answer as i8 as i32 as u32, news as u32);
        }
    }
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    let s4 = slot(4);
    let (bidder, gb) = news_text_club(s4);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9c3d4, gb, gb, bidder, np); // "<bidder> loan offer for <name>"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s4);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (s5, wage, day, year, s12) = (slot(5), slot(8) as i32, slot(10), slot(11), slot(12) as i32);
    let parent = club_at(s5 as i32 as isize);
    let human = scout_manager_current_human_manager();
    let manager = read_usize(parent.addr() + club::MANAGER);
    news_text_name_n(ids, &mut name, 1, person);
    let mut contract = [0u32; 0x14]; // a local STAFF_CONTRACT (0x50 bytes)
    let cp = contract.as_mut_ptr() as usize;
    exe::new_staff_contract(cp);
    write_u32(cp + 0x10, wage as u32); // the contract's wage
    let mut wage_text = [0u8; 0x64];
    exe::staff_contract_format_wage_text(cp, wage_text.as_mut_ptr() as usize, 2, 2);
    let mut date = [0u8; 8];
    exe::new_date(date.as_mut_ptr() as usize, day, year);
    let mut until = [0u8; 0xc8];
    let up = until.as_mut_ptr() as usize;
    exe::date_get_long_date_string(date.as_ptr() as usize, up, 0xc8, 0xff);
    if manager == 0 || manager != human {
        let gp = parent.short_gender_name() as i8 as i32;
        covered!("rxs1_2 loan offer for another club's player");
        fmt(NEWS_TEXT_BUFFER, 0xa9c550, gb, gb, gp, gp, 0x64, bidder, parent.addr() + club::SHORT_NAME, np, up); // rxs1_2: loan offer
    } else {
        fmt(NEWS_TEXT_BUFFER, 0xa9c4c0, gb, gb, 0x64, bidder, np, up);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if manager == human && wage > 0 {
        if wage == s12 {
            fmt(NEWS_TEXT_BUFFER, 0xa9c484); // "They will take over this player's wages for that period."
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa9c42c, wage_text.as_ptr() as usize); // "They will pay <wage> towards ..."
        }
        news_text_append(out, NEWS_TEXT_BUFFER);
    }
    let reply = match answer {
        0xf | 8 => Some((0xa8f660, parent.short_gender_name(), club::SHORT_NAME)), // "... have accepted the offer."
        2 => Some((0xa8f620, parent.short_gender_name(), club::SHORT_NAME)), // "... have rejected the offer."
        1 => Some((0xa8f6a0, read_u8(parent.addr() + club::GENDER_NAME), club::NAME)), // "... decided to negotiate ..."
        _ => None,
    };
    match reply {
        Some((t, g, field)) => {
            let g = g as i8 as i32;
            fmt(NEWS_TEXT_BUFFER, t, g, g, parent.addr() + field);
            if read_u8(NEWS_TEXT_BUFFER) != 0 {
                news_text_append(out, NEWS_TEXT_BUFFER);
            }
        }
        None => write_u8(NEWS_TEXT_BUFFER, 0),
    }
    news_text_link_club(out, s4);
    news_text_link_club(out, s5);
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_loan_offer_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_loan_offer_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_LOAN_OFFER_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_loan_offer_news_text(this, news, full, t), || format!("write_loan_offer_news_text(news {:#x}, full {})", news, full));
}

/// The body template of a cancelled loan move by the reason (slot 6 as a byte) and whether the player's club is
/// managed by someone other than the current human (`other`); `None` leaves the text buffer as it was.
fn loan_cancelled_template(reason: u8, other: bool) -> Option<usize> {
    Some(match reason {
        4 if other => 0xa9cdc4, // "<club>'s <name> proposed loan move to <club 2> ... <club 3> do not have any space in their squad."
        4 => 0xa9cd04, // "<name> proposed loan move to <club 1> ... <club 2> do not have any space in their squad."
        9 if other => 0xa9cc44, // "<club>'s <name> proposed loan move to <club 2> ... the transfer deadline has passed."
        9 => 0xa9cbac, // "<name> proposed loan move to <club 1> ... the transfer deadline has passed."
        0x26 => 0xa9cae0, // "... cannot loan more than two players at one time."
        0x1e => 0xa9ca18, // "... has already loaned five players this season."
        0x25 => 0xa9c958, // "... have four players already on loan."
        0x1d => 0xa9c888, // "... loans between <competition> clubs are not allowed."
        0x1f => 0xa9c7c8, // "... he has played at least 5 games for <club 3>."
        _ => return None,
    })
}

/// Writes the headline or the body of the news that a proposed loan move was cancelled, with the reason.
///
/// `write_loan_cancelled_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 300 bytes; mode 1
/// in the body, 5 in the headline). The headline: "<name> loan cancelled" (0xa9c790) and the person's link (0x7d7).
/// The body: the loan club of slot 4, the player's club of slot 5, the reason of slot 6 (`loan_cancelled_template`;
/// "other" when the player's club `.manager()` is none or not the current human manager), the competition of slot 7
/// (reason 0x1d). The arguments follow the original: the genders are always the clubs' short-name genders, while the
/// names are the long names (`club::NAME`), except the loan club's short name in the "other" templates. A reason
/// without a template sets the text to whatever the shared text buffer held. Then the links to the loan club and the
/// player's club (their long names, 0x7d5) and the person.
///
/// Defects of the original (the copy keeps them): the long club names go with the short names' genders; a reason
/// without a template shows the text buffer's previous contents.
/// Original: `TRANSFER_MANAGER::write_loan_cancelled_news_text` (0x8e2570, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_loan_cancelled_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9c790, np); // "<name> loan cancelled"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (s4, s5, reason, s7) = (slot(4), slot(5), slot(6) as u8, slot(7));
    let (to, from) = (club_at(s4 as i32 as isize), club_at(s5 as i32 as isize));
    let manager = read_usize(from.addr() + club::MANAGER);
    let other = manager == 0 || manager != scout_manager_current_human_manager();
    news_text_name_n(ids, &mut name, 1, person);
    if let Some(t) = loan_cancelled_template(reason, other) {
        let (g4, g5) = (to.short_gender_name() as i8 as i32, from.short_gender_name() as i8 as i32);
        let (long4, short4, long5) = (to.addr() + club::NAME, to.addr() + club::SHORT_NAME, from.addr() + club::NAME);
        match t {
            0xa9cdc4 => fmt(NEWS_TEXT_BUFFER, t, g5, g5, 0x64, g4, g4, g4, g4, long5, np, short4, short4),
            0xa9cc44 => fmt(NEWS_TEXT_BUFFER, t, g5, g5, 0x64, g4, g4, long5, np, short4),
            0xa9cbac => fmt(NEWS_TEXT_BUFFER, t, 0x64, g4, g4, np, long4),
            0xa9c888 => {
                let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((s7 as usize).wrapping_mul(0x6b)));
                let gc = comp.gender_name() as i8 as i32;
                fmt(NEWS_TEXT_BUFFER, t, 0x64, g4, g4, gc, np, long4, comp.name_addr())
            }
            0xa9c7c8 => fmt(NEWS_TEXT_BUFFER, t, 0x64, g4, g4, g5, g5, np, long4, long5),
            _ => {
                covered!("rxs1_3 loan cancelled for the loan club's reason");
                fmt(NEWS_TEXT_BUFFER, t, 0x64, g4, g4, g4, g4, np, long4, long4) // rxs1_3: loan cancelled
            }
        };
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club_field(out, to, club::NAME);
    news_text_link_club_field(out, from, club::NAME);
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_loan_cancelled_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_loan_cancelled_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_LOAN_CANCELLED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_loan_cancelled_news_text(this, news, full, t), || format!("write_loan_cancelled_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a proposed transfer is delayed for a few weeks awaiting one or
/// more work permit decisions.
///
/// `write_work_permit_delay_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 300 bytes;
/// mode 1 in the body, 5 in the headline). The headline: "<name> transfer delayed due to work permit" (0xa9ceac) and
/// the person's link (0x7d7). The body: the buying club of slot 4, the selling club of slot 5 (−1 none), slot 6, the
/// kind of slot 7 (a byte). Kind 0, one permit: "The proposed transfer of <name> from <seller> to <buyer> has been
/// delayed ... awaiting a decision to grant a work permit." (0xa9d17c), without "from <seller>" when there is none
/// (0xa9d0cc). Another kind names a second person (slot 8, names from slots 9-11, 300 bytes, mode 1): kind 1 with slot
/// 6 = 0 "... a work permit for <second person>." (0xa9d25c, with the seller even when there is none); otherwise
/// "... decisions to grant work permits for players involved in the transfer." (0xa9cfc8, or 0xa9cef4 without a
/// seller). The short names and their genders. Then the links to the buyer, the seller (when there is one), the person
/// and, with another kind, the second person.
///
/// Defect of the original: kind 1 with slot 6 = 0 reads the selling club even when slot 5 is −1 (the record before the
/// club table). The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_work_permit_delay_news_text` (0x8e2cd0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_work_permit_delay_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9ceac, 0x64, np); // "<name> transfer delayed due to work permit"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (s4, s5, s6, kind) = (slot(4), slot(5), slot(6), slot(7) as u8);
    news_text_name_n(ids, &mut name, 1, person);
    let (buyer, gb) = news_text_club(s4);
    let has_seller = s5 != u32::MAX;
    let mut second = [0u8; 0x12c];
    let (mut second_id, mut second_ids) = (0, (0, 0, 0));
    if kind == 0 {
        if has_seller {
            let (seller, gs) = news_text_club(s5);
            fmt(NEWS_TEXT_BUFFER, 0xa9d17c, 0x64, gs, gs, gb, gb, np, seller, buyer); // "... from <seller> to <buyer> ..."
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa9d0cc, 0x64, gb, gb, np, buyer); // "... to <buyer> ..."
        }
    } else {
        second_id = slot(8);
        second_ids = (slot(9), slot(10), slot(11));
        news_text_name_n(second_ids, &mut second, 1, second_id);
        if kind == 1 && s6 == 0 {
            covered!("rxs1_3 work permit delay for a second person");
            let (seller, gs) = news_text_club(s5);
            fmt(NEWS_TEXT_BUFFER, 0xa9d25c, 0x64, gs, gs, gb, gb, np, seller, buyer, second.as_ptr() as usize); // rxs1_3: second person
        } else if has_seller {
            let (seller, gs) = news_text_club(s5);
            fmt(NEWS_TEXT_BUFFER, 0xa9cfc8, 0x64, gs, gs, gb, gb, np, seller, buyer); // "... work permits for players involved ..."
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa9cef4, 0x64, gb, gb, np, buyer);
        }
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s4);
    if has_seller {
        news_text_link_club(out, s5);
    }
    news_text_link_name_n(out, &name, person, ids);
    if kind != 0 {
        news_text_link_name_n(out, &second, second_id, second_ids);
    }
}

/// Comparer for `write_work_permit_delay_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_work_permit_delay_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WORK_PERMIT_DELAY_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_work_permit_delay_news_text(this, news, full, t), || format!("write_work_permit_delay_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player rejected a loan or a move to a club, with his reasons.
///
/// `write_player_rejects_move_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 300 bytes;
/// mode 1 in the body, 5 in the headline), the bidding club of slot 5. The headline: "<name> rejects move to
/// <bidder>" (0xa94cc4), the links to the person (0x7d7) and the bidder (0x7d5). The body: the player's club of slot 4
/// (−1 none), the loan flag of slot 6 (a byte), the reasons from `refusal_reasons_text` (slot 4, slot 5, slots 8 and
/// 9, the flags of slot 7, no interest; 400 bytes, empty first). Without a club: "<name> has rejected the move to
/// <bidder>." (0xa94d20) or "... because he <reasons>." (0xa94d84). Otherwise, a loan: "<club>'s <name> has rejected
/// the loan offer from <bidder>." (0xa94f30); a move: "<club>'s <name> has rejected the move to <bidder>." (0xa94e04)
/// or "... because he <reasons>." (0xa94e8c). The short names and their genders. Then the links to the player's club
/// (when its id is not negative), the bidder and the person.
/// Original: `TRANSFER_MANAGER::write_player_rejects_move_news_text` (0x8d84e0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_rejects_move_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    let (s5, loan, flags, s8, s9) = (slot(5), slot(6) as u8 == 1, slot(7), slot(8), slot(9));
    let (bidder, gb) = news_text_club(s5);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa94cc4, gb, gb, np, bidder); // "<name> rejects move to <bidder>"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        news_text_link_club(out, s5);
        return;
    }
    let s4 = slot(4);
    news_text_name_n(ids, &mut name, 1, person);
    let mut reasons = [0u8; 0x190];
    let rp = reasons.as_mut_ptr() as usize;
    let count = refusal_reasons_text(s4, s5, s8, s9, flags, 0.0, rp);
    if s4 == u32::MAX {
        if count == 0 {
            fmt(NEWS_TEXT_BUFFER, 0xa94d20, gb, gb, np, bidder); // "<name> has rejected the move to <bidder>."
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa94d84, gb, gb, np, bidder, rp); // "... because he <reasons>."
        }
    } else {
        let (club, gc) = news_text_club(s4);
        if loan {
            fmt(NEWS_TEXT_BUFFER, 0xa94f30, gc, gc, gb, gb, club, np, bidder); // "... rejected the loan offer from <bidder>."
        } else if count == 0 {
            fmt(NEWS_TEXT_BUFFER, 0xa94e04, gc, gc, gb, gb, club, np, bidder);
        } else {
            covered!("rxs1_3 player rejects move with reasons");
            fmt(NEWS_TEXT_BUFFER, 0xa94e8c, gc, gc, gb, gb, club, np, bidder, rp); // rxs1_3: rejects with reasons
        }
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if (s4 as i32) >= 0 {
        news_text_link_club(out, s4);
    }
    news_text_link_club(out, s5);
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_player_rejects_move_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_player_rejects_move_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_REJECTS_MOVE_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_player_rejects_move_news_text(this, news, full, t), || format!("write_player_rejects_move_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player offered in a swap rejected the move and left the deal.
///
/// `write_swap_player_rejects_news_text(news, full, out)`: the exchange player of slot 6 (name from slots 7-9 into 300
/// bytes; mode 1 in the body, 5 in the headline). The headline: "<name> removed from transfer deal" (0xa94fc0) and
/// his link (0x7d7). The body: the clubs of slots 0 (his club) and 1 (the other club), the target of slot 2 (name
/// from slots 3-5), the fees of slots 10 and 11. "<club 1>'s <exchange player> has rejected a possible move to
/// <club 0> as part of a swap deal for <target>." (0xa95000) and, when slot 11 is below slot 10, "The transfer fee
/// will be adjusted to <slot 10>." (0xa950d4, the money in 100 bytes). Then the links to the clubs of slots 0 and 1
/// (0x7d5), the target and the exchange player (0x7d7).
/// Original: `TRANSFER_MANAGER::write_swap_player_rejects_news_text` (0x8d8af0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_swap_player_rejects_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(6), (slot(7), slot(8), slot(9)));
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa94fc0, np); // "<name> removed from transfer deal"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (s0, s1, target, target_ids) = (slot(0), slot(1), slot(2), (slot(3), slot(4), slot(5)));
    let (fee, old_fee) = (slot(10) as i32, slot(11) as i32);
    let mut target_name = [0u8; 0x12c];
    let tp = target_name.as_ptr() as usize;
    news_text_name_n(target_ids, &mut target_name, 1, target);
    news_text_name_n(ids, &mut name, 1, person);
    let ((c0, g0), (c1, g1)) = (news_text_club(s0), news_text_club(s1));
    if old_fee < fee {
        let mut money = [0u8; 0x64];
        news_text_money_100(fee as u32, &mut money);
        covered!("rxs1_4 swap player rejects with the fee adjusted");
        fmt(NEWS_TEXT_BUFFER, 0xa950d4, g1, g1, g0, g0, c1, np, c0, tp, money.as_ptr() as usize); // rxs1_4: swap rejected
    } else {
        fmt(NEWS_TEXT_BUFFER, 0xa95000, g1, g1, g0, g0, c1, np, c0, tp);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s0);
    news_text_link_club(out, s1);
    news_text_link_name_n(out, &target_name, target, target_ids);
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_swap_player_rejects_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_swap_player_rejects_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SWAP_PLAYER_REJECTS_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_swap_player_rejects_news_text(this, news, full, t), || format!("write_swap_player_rejects_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player was released on a free transfer, and that a bid or a
/// part exchange deal for him ended.
///
/// `write_player_released_news_text(news, full, out)`: the person of slot 0. The headline: "<name> given free
/// transfer" (0xa9b79c; the name from slots 1-3 into 500 bytes, mode 5) and his link (0x7d7). The body names him by
/// his record (`exe::database_format_staff_name`, 500 bytes, mode 1) and goes by the kind in slot 12 (a byte):
/// - 0: "<name> has been released on a free tranfer by <club 5>. <club 4>'s transfer bid for the player has thus been
///   cancelled." (0xa9bad0, the original's spelling); the links to the person, club 5 and club 4.
/// - 1: the second person of slot 8 (by his record; names in slots 9-11), the fees of slots 6 and 7: "<name> has been
///   released on a free transfer by <club 5>. He has been removed from <club 5>'s part exchange transfer bid for
///   <club 4>'s <second person>." (0xa9b844) and, when slot 7 is above slot 6, "The transfer fee has been increased
///   to <slot 7>." (0xa9b964, `news_text_money`); the links to the two people, club 5 and club 4.
/// - otherwise: "<name> has been released on a free transfer by <club 5>." (0xa9b7d0); the links to the person and
///   club 5.
/// Original: `TRANSFER_MANAGER::write_player_released_news_text` (0x8dffe0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_released_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x1f4];
    let np = name.as_ptr() as usize;
    let (person, ids) = (slot(0), (slot(1), slot(2), slot(3)));
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9b79c, np); // "<name> given free transfer"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    match slot(12) as u8 {
        0 => {
            let (s4, s5) = (slot(4), slot(5));
            exe::database_format_staff_name(staff_at(person as i32 as isize), name.as_mut_ptr() as usize, 0x1f4, 1);
            let ((c4, g4), (c5, g5)) = (news_text_club(s4), news_text_club(s5));
            fmt(NEWS_TEXT_BUFFER, 0xa9bad0, g5, g5, g4, g4, np, c5, c4); // "... released ... <club 4>'s transfer bid ... cancelled."
            exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
            news_text_link_name_n(out, &name, person, ids);
            news_text_link_club(out, s5);
            news_text_link_club(out, s4);
        }
        1 => {
            let (s4, s5, s6, s7) = (slot(4), slot(5), slot(6) as i32, slot(7) as i32);
            let (second, second_ids) = (slot(8), (slot(9), slot(10), slot(11)));
            exe::database_format_staff_name(staff_at(person as i32 as isize), name.as_mut_ptr() as usize, 0x1f4, 1);
            let mut second_name = [0u8; 0x1f4];
            let sp = second_name.as_mut_ptr() as usize;
            exe::database_format_staff_name(staff_at(second as i32 as isize), sp, 0x1f4, 1);
            let ((c4, g4), (c5, g5)) = (news_text_club(s4), news_text_club(s5));
            if s6 < s7 {
                let mut money = [0u8; 0x34];
                news_text_money(s7 as u32, &mut money);
                covered!("rxs1_4 released exchange player with the fee increased");
                fmt(NEWS_TEXT_BUFFER, 0xa9b964, g5, g5, g5, g5, g4, g4, np, c5, c5, c4, sp, money.as_ptr() as usize); // rxs1_4: released from the exchange
            } else {
                fmt(NEWS_TEXT_BUFFER, 0xa9b844, g5, g5, g5, g5, g4, g4, np, c5, c5, c4, sp);
            }
            exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
            news_text_link_name_n(out, &name, person, ids);
            news_text_link_name_n(out, &second_name, second, second_ids);
            news_text_link_club(out, s5);
            news_text_link_club(out, s4);
        }
        _ => {
            let s5 = slot(5);
            exe::database_format_staff_name(staff_at(person as i32 as isize), name.as_mut_ptr() as usize, 0x1f4, 1);
            let (c5, g5) = news_text_club(s5);
            fmt(NEWS_TEXT_BUFFER, 0xa9b7d0, g5, g5, np, c5); // "<name> has been released on a free transfer by <club>."
            exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
            news_text_link_name_n(out, &name, person, ids);
            news_text_link_club(out, s5);
        }
    }
}

/// Comparer for `write_player_released_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_player_released_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_RELEASED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_player_released_news_text(this, news, full, t), || format!("write_player_released_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of transfer negotiation news: the selling club's demand, and whether the bidder
/// cancelled or made a new bid.
///
/// `write_offer_negotiation_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 300 bytes; mode
/// 1 in the body, 5 in the headline), the bidding club of slot 4, the state in slot 11. With state 1 (not known yet)
/// the offer is looked up (`news_offer_at` with slot 6; slot 7 its serial) as in `write_offer_on_hold_news_text` and a
/// new state is stored in slot 11 (`news_store_item_slot`). The headline: "<club 5> negotiation over <name>"
/// (0xa94304), the links to the bidder (0x7d5, not club 5) and the person (0x7d7). The body: the selling club of slot
/// 5, the exchange players of slots 13 (count) and 14 on (`NewsPlayerList`), the fees of slots 10 and 12. When slot 10
/// is below slot 12: "<seller> will settle for a deal worth <slot 12> for <name>." (0xa94690) or "... want a deal worth
/// <slot 12> plus <players> for <name>." (0xa945dc). Otherwise, with the money of slot 10: no players, "<seller> want
/// nothing for <name>." (0xa94518, slot 10 below 1) or "... want <money> for <name>." (0xa94570); with players, "...
/// want <players> in exchange for <name>." (0xa943dc, slot 10 below 1) or "... want <money> plus <players> for
/// <name>." (0xa94470). State 3 appends "<bidder> have cancelled the deal." (0xa9439c), state 0 "<bidder> have made a
/// new bid." (0xa94360); any other state empties `NEWS_TEXT_BUFFER`. Then the links to the bidder, the seller, the
/// person and the named exchange players.
/// Original: `TRANSFER_MANAGER::write_offer_negotiation_news_text` (0x8d6e80, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_offer_negotiation_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let (person, s4) = (slot(0), slot(4));
    let mut state = slot(11) as u8;
    if state == 1 {
        let (index, serial) = (slot(6) as i32, slot(7));
        let o = news_offer_at(index);
        let found = if o.is_null() {
            Some(4)
        } else if o.serial() as u32 == serial {
            if o.status() == 1 { None } else { Some(o.status()) }
        } else if o.target_staff_id() as u32 == person && o.buyer_club_id() as u32 == s4 {
            Some(0)
        } else {
            Some(4)
        };
        if let Some(v) = found {
            state = v;
            news_store_item_slot(news, 0xb, v as i8 as i32 as u32, 0);
        }
    }
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let ids = (slot(1), slot(2), slot(3));
    let s5 = slot(5);
    let (seller, gs) = news_text_club(s5);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa94304, gs, gs, seller, np); // "<club> negotiation over <name>"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s4);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let (fee, asked) = (slot(10) as i32, slot(12) as i32);
    let players = NewsPlayerList::read(news, 0xe, slot(0xd) as i8);
    let lp = players.text.as_ptr() as usize;
    news_text_name_n(ids, &mut name, 1, person);
    let mut money = [0u8; 0x34];
    let mp = money.as_ptr() as usize;
    if fee < asked {
        news_text_money(asked as u32, &mut money);
        if players.count == 0 {
            fmt(NEWS_TEXT_BUFFER, 0xa94690, gs, gs, seller, mp, np); // "<seller> will settle for a deal worth <money> ..."
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa945dc, gs, gs, seller, mp, lp, np); // "... a deal worth <money> plus <players> ..."
        }
    } else {
        news_text_money(fee as u32, &mut money);
        match (players.count == 0, fee < 1) {
            (true, true) => fmt(NEWS_TEXT_BUFFER, 0xa94518, gs, gs, seller, np), // "<seller> want nothing for <name>."
            (true, false) => fmt(NEWS_TEXT_BUFFER, 0xa94570, gs, gs, seller, mp, np), // rxs1_4: want money
            (false, true) => fmt(NEWS_TEXT_BUFFER, 0xa943dc, gs, gs, seller, lp, np), // "... want <players> in exchange ..."
            (false, false) => {
                covered!("rxs1_4 negotiation for money and players");
                fmt(NEWS_TEXT_BUFFER, 0xa94470, gs, gs, seller, mp, lp, np) // rxs1_4: money and players
            }
        };
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    let (bidder, gb) = news_text_club(s4);
    let t = match state {
        3 => Some(0xa9439c), // "<bidder> have cancelled the deal."
        0 => Some(0xa94360), // "<bidder> have made a new bid."
        _ => None,
    };
    match t {
        Some(t) => {
            fmt(NEWS_TEXT_BUFFER, t, gb, gb, bidder);
            if read_u8(NEWS_TEXT_BUFFER) != 0 {
                news_text_append(out, NEWS_TEXT_BUFFER);
            }
        }
        None => write_u8(NEWS_TEXT_BUFFER, 0),
    }
    news_text_link_club(out, s4);
    news_text_link_club(out, s5);
    news_text_link_name_n(out, &name, person, ids);
    players.link(out);
}

/// Comparer for `write_offer_negotiation_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_offer_negotiation_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OFFER_NEGOTIATION_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_offer_negotiation_news_text(this, news, full, t), || format!("write_offer_negotiation_news_text(news {:#x}, full {})", news, full));
}

/// The argument pattern of a collapsed transfer template, by the clubs it names: the buyer `B` (slot 1), the seller
/// `S` (slot 0) and the third club `N` (slot 6), each as its short-name gender twice and its short name, with the
/// grammar marker 0x64 for the name. `SBN` with `Nation` adds two more markers and the buyer's nationality adjective.
#[derive(Clone, Copy)]
enum CollapsedArgs {
    /// 0x64, B, the name, B.
    B,
    /// 0x64, B, B, the name, B, B.
    BB,
    /// 0x64, B, N, the name, B, N.
    BN,
    /// 0x64, S, B, the name, S, B.
    SB,
    /// 0x64, S, B, B, the name, S, B, B.
    SBB,
    /// 0x64, S, B, S, the name, S, B, S.
    SBS,
    /// 0x64, S, B, N, the name, S, B, N.
    SBN,
    /// 0x64, S, B, N, 0x64, 0x64, the name, S, B, N, the adjective.
    SBNNation,
    /// N, 0x64, N, the name.
    N,
    /// N, 0x64, S, N, the name, S.
    NS,
    /// N, 0x64, B, N, the name, B.
    NB,
}

/// The body template of a collapsed transfer by the reason (slot 7 as a word), the loan flag (slot 8 ≠ 0, reason 0xb
/// only), whether there is a seller (slot 0 ≠ −1) and whether the third club is the buyer (reasons 0x17 and 0x18).
fn offer_collapsed_template(reason: i16, loan: bool, seller: bool, third_is_buyer: bool) -> (usize, CollapsedArgs) {
    use CollapsedArgs::*;
    let pick = |with: (usize, CollapsedArgs), without: (usize, CollapsedArgs)| if seller { with } else { without };
    match reason {
        0xb if loan => pick((0xa9b52c, SBN), (0xa9b47c, BN)),
        0xb => pick((0xa9b6bc, SBN), (0xa9b608, BN)),
        0x24 => pick((0xa9b3bc, NS), (0xa9b328, N)),
        0x17 if third_is_buyer => pick((0xa9b25c, NS), (0xa9b1b8, N)),
        0x17 => (0xa9b0f0, NB),
        0x18 if third_is_buyer => pick((0xa9b020, NS), (0xa9af78, N)),
        0x18 => (0xa9aeac, NB),
        0x13 => pick((0xa9ade8, SB), (0xa9ad4c, B)),
        0xe => pick((0xa9ac44, SBN), (0xa9ab68, BN)),
        0x14 => pick((0xa9aa70, SBN), (0xa9a9a4, BN)),
        0x15 => pick((0xa9a8ac, SBN), (0xa9a7e0, BN)),
        0xc => (0xa9a6d8, SBN),
        0xd => (0xa9a5b4, SBNNation),
        0xf => (0xa9a4d0, BN),
        0x10 => (0xa9a3d4, SBN),
        0x11 => pick((0xa9a2e4, SBN), (0xa9a220, BN)),
        3 => pick((0xa9a138, SBB), (0xa99a70, B)),
        4 => pick((0xa9a028, SBB), (0xa99f44, BB)),
        0x22 => pick((0xa99e54, SBB), (0xa99d8c, BB)),
        5 | 0x23 => pick((if reason == 5 { 0xa99c7c } else { 0xa99b88 }, SBS), (0xa99a70, B)),
        _ => pick((0xa99ae8, SB), (0xa99a70, B)),
    }
}

/// The headline template of a collapsed transfer: a loan (slot 8 ≠ 0) "<name> loan to <buyer> cancelled"
/// (0xa99928); otherwise one of four by the buyer's id `b` and the person's id `p` (signed remainders, as the
/// original): b % 3 = p % 4 "<name> deal vetoed" (0xa99a40), b % 4 = p % 2 "<name> deal falls through" (0xa99a08),
/// b % 3 ≠ p % 2 "<name> move to <buyer> cancelled" (0xa99980), otherwise "<name> going nowhere" (0xa999d8).
fn offer_collapsed_headline(loan: bool, b: i32, p: i32) -> usize {
    if loan {
        0xa99928
    } else if b % 3 == p % 4 {
        0xa99a40
    } else if b % 4 == p % 2 {
        0xa99a08
    } else if b % 3 != p % 2 {
        0xa99980
    } else {
        0xa999d8
    }
}

/// Writes the headline or the body of the news that a proposed transfer or loan collapsed, was vetoed by the board or
/// was cancelled, with the reason.
///
/// `write_offer_collapsed_news_text(news, full, out)`: the buyer of slot 1, the person of slot 2 (name from slots 3-5
/// into 300 bytes; mode 1 in the body, 5 in the headline), the loan flag of slot 8. The headline by
/// `offer_collapsed_headline`; the ones naming the buyer take its short name and gender after the grammar marker, the
/// "going nowhere" one only the name. The body: the seller of slot 0 (−1 none), the third club of slot 6, the reason of
/// slot 7 (a word), the template and arguments by `offer_collapsed_template`; reason 0xd adds the nationality
/// adjective of the buyer's `.nation()` (100 bytes, `exe::nation_get_nationality_adjective` with 2). Then the links to
/// the person (0x7d7), the buyer and, in the body, the seller when there is one (0x7d5).
///
/// Defect of the original: reasons 0xc, 0xd and 0x10 name the seller even when slot 0 is −1 (the record before the club
/// table). The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_offer_collapsed_news_text` (0x8de980, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_offer_collapsed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (b, person, ids) = (slot(1), slot(2), (slot(3), slot(4), slot(5)));
    let loan = slot(8) as u8 != 0;
    let (cb, gb) = news_text_club(b);
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        let t = offer_collapsed_headline(loan, b as i32, person as i32);
        match t {
            0xa99928 | 0xa99980 => fmt(NEWS_TEXT_BUFFER, t, 0x64, gb, gb, np, cb), // "<name> loan to / move to <buyer> cancelled"
            0xa999d8 => fmt(NEWS_TEXT_BUFFER, t, np), // "<name> going nowhere"
            _ => fmt(NEWS_TEXT_BUFFER, t, 0x64, np), // "<name> deal vetoed / falls through"
        };
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        news_text_link_club(out, b);
        return;
    }
    let (s, n, reason) = (slot(0), slot(6), slot(7) as i16);
    news_text_name_n(ids, &mut name, 1, person);
    let has_seller = s != u32::MAX;
    let (t, args) = offer_collapsed_template(reason, loan, has_seller, n == b);
    // the seller and the third club are read only by the templates that name them, as the original does
    let seller = || news_text_club(s);
    let third = || news_text_club(n);
    use CollapsedArgs::*;
    match args {
        B => fmt(NEWS_TEXT_BUFFER, t, 0x64, gb, gb, np, cb),
        BB => fmt(NEWS_TEXT_BUFFER, t, 0x64, gb, gb, gb, gb, np, cb, cb),
        BN => {
            let (cn, gn) = third();
            fmt(NEWS_TEXT_BUFFER, t, 0x64, gb, gb, gn, gn, np, cb, cn)
        }
        SB => {
            let (cs, gs) = seller();
            fmt(NEWS_TEXT_BUFFER, t, 0x64, gs, gs, gb, gb, np, cs, cb)
        }
        SBB => {
            let (cs, gs) = seller();
            fmt(NEWS_TEXT_BUFFER, t, 0x64, gs, gs, gb, gb, gb, gb, np, cs, cb, cb)
        }
        SBS => {
            let (cs, gs) = seller();
            fmt(NEWS_TEXT_BUFFER, t, 0x64, gs, gs, gb, gb, gs, gs, np, cs, cb, cs)
        }
        SBN => {
            let ((cs, gs), (cn, gn)) = (seller(), third());
            covered!("rxs1_5 collapsed transfer naming three clubs");
            fmt(NEWS_TEXT_BUFFER, t, 0x64, gs, gs, gb, gb, gn, gn, np, cs, cb, cn) // rxs1_5: three clubs
        }
        SBNNation => {
            let mut adjective = [0u8; 0x64];
            let ap = adjective.as_mut_ptr() as usize;
            exe::nation_get_nationality_adjective(club_at(b as i32 as isize).nation(), ap, 0x64, 2);
            let ((cs, gs), (cn, gn)) = (seller(), third());
            fmt(NEWS_TEXT_BUFFER, t, 0x64, gs, gs, gb, gb, gn, gn, 0x64, 0x64, np, cs, cb, cn, ap)
        }
        N => {
            let (cn, gn) = third();
            fmt(NEWS_TEXT_BUFFER, t, gn, gn, 0x64, cn, np)
        }
        NS => {
            let ((cs, gs), (cn, gn)) = (seller(), third());
            fmt(NEWS_TEXT_BUFFER, t, gn, gn, 0x64, gs, gs, cn, np, cs)
        }
        NB => {
            let (cn, gn) = third();
            fmt(NEWS_TEXT_BUFFER, t, gn, gn, 0x64, gb, gb, cn, np, cb)
        }
    };
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_name_n(out, &name, person, ids);
    news_text_link_club(out, b);
    if has_seller {
        news_text_link_club(out, s);
    }
}

/// Comparer for `write_offer_collapsed_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_offer_collapsed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OFFER_COLLAPSED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_offer_collapsed_news_text(this, news, full, t), || format!("write_offer_collapsed_news_text(news {:#x}, full {})", news, full));
}

/// The reasons a player gives for wanting to leave, as up to five strings of 250 bytes each, and how many there are.
pub(crate) struct LeaveReasons {
    pub(crate) text: [[u8; 0xfa]; 5],
    pub(crate) count: i8,
}

impl LeaveReasons {
    pub(crate) fn new() -> LeaveReasons {
        LeaveReasons { text: [[0; 0xfa]; 5], count: 0 }
    }

    /// Formats the next reason (`langlib_sprintf` with up to three arguments) and counts it.
    pub(crate) unsafe fn add(&mut self, template: usize, args: &[usize]) {
        let fmt = news_text_format();
        let at = self.text[self.count as usize].as_mut_ptr() as usize;
        match *args {
            [a, b, c] => fmt(at, template, a, b, c),
            _ => fmt(at, template),
        };
        self.count += 1;
    }

    /// The address of reason `k`.
    pub(crate) fn at(&self, k: usize) -> usize {
        self.text[k].as_ptr() as usize
    }
}

/// The reasons of the transfer listed news from the contract's grievance flags (`flags`), up to five: 1 "wants to move
/// to a bigger club"; 2 "is unhappy that his pay demands have not been met" (with 0x1000000) or "is unhappy with his
/// current contract"; 0x100 "feels he needs a new challenge in his career"; 0x10 one of three first team phrases by
/// the person's id `person` and the count of interested clubs `count` (signed remainders: person % 3 = count % 3
/// "wants regular...", person % 3 = count % 2 "needs to be playing regular...", otherwise "requires guaranteed...");
/// 0x20 "has found it impossible to adapt to life in <the club's nation>" (with a nation); 0x4000 "believes that he
/// should have been given a more important role in the team"; 0x20000 "wants return to <his nation>" (the person's
/// `.nation()`, short name).
unsafe fn transfer_listed_reasons(flags: u32, person: u32, count: i32, club: Club) -> LeaveReasons {
    let mut r = LeaveReasons::new();
    if flags & 1 != 0 {
        r.add(0x9acb14, &[]); // "wants to move to a bigger club"
    }
    if flags & 2 != 0 {
        r.add(if flags & 0x1000000 == 0 { 0x9acab8 } else { 0x9acae0 }, &[]); // "is unhappy with his current contract" / pay demands
    }
    if r.count < 5 && flags & 0x100 != 0 {
        r.add(0x9aca88, &[]); // "feels he needs a new challenge in his career"
    }
    if r.count < 5 && flags & 0x10 != 0 {
        let p = person as i32 % 3;
        r.add(if p == count % 3 { 0x9aca64 } else if p == count % 2 { 0x9aca34 } else { 0x9aca0c }, &[]); // first team football
    }
    if r.count < 5 && flags & 0x20 != 0 {
        let nation = club.nation();
        if !nation.is_null() {
            let g = read_i8(nation.addr() + nation::GENDER_NAME) as i32 as usize;
            r.add(0x9ac9c0, &[g, g, nation.addr() + 4]); // "has found it impossible to adapt to life in <nation>"
        }
    }
    if r.count < 5 && flags & 0x4000 != 0 {
        r.add(0x9ac974, &[]); // "believes that he should have been given a more important role in the team"
    }
    if r.count < 5 && flags & 0x20000 != 0 {
        let home = staff_at(person as i32 as isize).nation();
        let g = read_i8(home.addr() + nation::SHORT_GENDER_NAME) as i32 as usize;
        r.add(0x9ac93c, &[g, g, home.addr() + nation::SHORT_NAME]); // "wants return to <home nation>"
    }
    r
}

/// The interested clubs of the transfer listed news (slot 14 the count, from slot 15 the ids) in the original's four
/// places, the fourth holding the fee of slot 13 unless a fourth club overwrites it; the slot after the clubs (the
/// "off the list" flag).
///
/// Defect of the original: the clubs go into an array of three followed by the fee, so a fourth club replaces the fee
/// (the money, the reasons and the remainders below then use the club's address) and more clubs write over other
/// locals. The poster names at most three, so it never happens; the copy keeps four places and ignores the rest.
unsafe fn transfer_listed_clubs(news: usize, fee: u32, count: i32) -> ([usize; 4], u32) {
    let mut places = [0usize, 0, 0, fee as usize];
    let mut k = 0;
    while k < count {
        let c = club_at(exe::newsitem_get_slot(news, 0xf + k as u32) as i32 as isize);
        if k < 4 {
            places[k as usize] = c.addr();
        }
        k += 1;
    }
    let after = if count > 0 { 0xf + count as u32 } else { 0xf };
    (places, exe::newsitem_get_slot(news, after))
}

/// Writes the headline or the body of the news that a player is put on the transfer list, with his reasons, the fee
/// and the interested clubs.
///
/// `write_transfer_listed_news_text(news, full, out)`: the club of slot 0, the player of slot 1 (names from slots 2-4)
/// and the manager of slot 5 (names from slots 6-8), each named in 120 bytes in modes 1 and 5; the grievance flags of
/// slot 9, the squad status of slot 10, the position of slot 11 (`exe::formation_get_position_name`, 120 bytes; its
/// gender), a draw of slot 12, the fee of slot 13 (`news_text_money` of the fourth place), the interested clubs
/// (`transfer_listed_clubs`) and the "off the list" flag after them (0 when the manager put him up for sale).
/// The body, with the reasons (`transfer_listed_reasons`, only off the list) joined into 1024 bytes ("gave the reason
/// that he ...", "said that he ... and ...", "said he ..., ... and ...", "indicated that he <reason p%2> and <reason
/// 2+p%2>", or for five one of three phrases by the fee % 3):
/// - draw 0: "<club>'s <position> <name> has been ..." by the squad status (1: "sensationally put up for sale ...")
///   and the flag (0x9aba1c / 0x9abae8 / 0x9ab864 / 0x9ab930), or with the reasons (0x9abd20 / 0x9abbcc); then one
///   club "The news has already alerted the attention of <club>..." (0x9ab7c4), two or three "A projected fee of
///   around <fee> is unlikely to deter ..." (0x9ab6fc / 0x9ab618), otherwise by the fee % 6 "However, <name> will not
///   be allowed to leave for less than <fee>." (0x9ab550) or "<manager> is willing to do business at around <fee>."
///   (0x9ab5b8), appended;
/// - otherwise, with clubs and an odd fee − flags: "<club 1> are ready to spend around <fee> on ..." (0x9ac54c /
///   0x9ac674 by the flag); else "<club> boss <manager> has made his <position> <name> available ..." (0x9ac470, the
///   flag 0), "... has slapped a <fee> price tag on ..." (0x9ac368, squad status 1), "... has agreed to let <name> go
///   on the transfer list at his own request ..." (0x9abf7c without flags, 0x9ac09c with them, 0x9ac1e4 with reasons),
///   then one club "The news will be of interest to <club>..." (0x9abef4) or more "The likes of <club> and <club>..."
///   (0x9abe6c), appended.
/// The headline by ((flags / 5 + draw) × player) % 4 (signed): 0 "<name> put up for sale" (0x9ab3ec, flag 0 and player
/// % 20 > 5) or "<name> on the move" (0x9ab3c0); 1 "<name> set to leave <club>" (0x9ab41c); 2 "<manager> puts <name> on
/// transfer list" (0x9ab46c, flag 0) or "<manager> grants <name>'s transfer request" (0x9ab4c0); 3 "Unhappy <name>
/// transfer listed" (0x9ab518). The links: the club (long name), the player's two names, the manager and each
/// interested club (long and short names).
/// Original: `CONTRACT_MANAGER::write_transfer_listed_news_text` (0x4d7770, contract_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_transfer_listed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let (s0, person, ids) = (slot(0), slot(1), (slot(2), slot(3), slot(4)));
    let (manager, manager_ids) = (slot(5), (slot(6), slot(7), slot(8)));
    let (flags, squad) = (slot(9), slot(10) as i32);
    let mut position = [0u8; 0x78];
    let pp = position.as_mut_ptr() as usize;
    let gp = exe::formation_get_position_name(slot(11), pp, 0x78, 1) as u8 as i8 as i32;
    let (draw, fee, count) = (slot(12) as i32, slot(13), slot(14) as i32);
    let (places, off_list) = transfer_listed_clubs(news, fee, count);
    let (mut name1, mut name5, mut boss1, mut boss5) = ([0u8; 0x78], [0u8; 0x78], [0u8; 0x78], [0u8; 0x78]);
    news_text_name_n(ids, &mut name1, 1, person);
    news_text_name_n(ids, &mut name5, 5, person);
    news_text_name_n(manager_ids, &mut boss1, 1, manager);
    news_text_name_n(manager_ids, &mut boss5, 5, manager);
    let (n1, n5, b1, b5) = (name1.as_ptr() as usize, name5.as_ptr() as usize, boss1.as_ptr() as usize, boss5.as_ptr() as usize);
    let mut money = [0u8; 0x34];
    news_text_money(places[3] as u32, &mut money);
    let mp = money.as_ptr() as usize;
    let club = club_at(s0 as i32 as isize);
    let (cl, gc) = (club.addr() + club::NAME, club.gender_name() as i32);
    let interested = |k: usize| (places[k] + club::SHORT_NAME, read_i8(places[k] + club::SHORT_GENDER_NAME) as i32);
    let remainder = places[3] as i32;
    if full == 0 {
        let v = ((flags as i32 / 5).wrapping_add(draw)).wrapping_mul(person as i32) % 4;
        match v {
            0 => {
                let t = if off_list == 0 && person as i32 % 0x14 > 5 { 0x9ab3ec } else { 0x9ab3c0 }; // "put up for sale" / "on the move"
                fmt(NEWS_TEXT_BUFFER, t, n5)
            }
            1 => fmt(NEWS_TEXT_BUFFER, 0x9ab41c, gc, gc, n5, cl), // "<name> set to leave <club>"
            2 if off_list == 0 => fmt(NEWS_TEXT_BUFFER, 0x9ab46c, b5, n5), // "<manager> puts <name> on transfer list"
            2 => fmt(NEWS_TEXT_BUFFER, 0x9ab4c0, 0x64, b5, n5), // "<manager> grants <name>'s transfer request"
            _ => fmt(NEWS_TEXT_BUFFER, 0x9ab518, n5), // "Unhappy <name> transfer listed"
        };
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    } else {
        let mut reasons = LeaveReasons::new();
        let mut said = [0u8; 0x400];
        let sp = said.as_mut_ptr() as usize;
        if off_list != 0 {
            reasons = transfer_listed_reasons(flags, person, count, club);
            let k = (person as i32 % 2) as usize;
            match reasons.count {
                1 => fmt(sp, 0x9ac914, reasons.at(0)), // "gave the reason that he <1>"
                2 => fmt(sp, 0x9ac8e0, reasons.at(0), reasons.at(1)), // "said that he <1> and <2>"
                3 => fmt(sp, 0x9ac8a0, reasons.at(0), reasons.at(1), reasons.at(2)), // "said he <1>, <2> and <3>"
                4 => fmt(sp, 0x9ac868, reasons.at(k), reasons.at(2 + k)), // "indicated that he <1> and <2>"
                5 => fmt(sp, [0x9ac778, 0x9ac7c4, 0x9ac810][match remainder % 3 { 0 => 0, 1 => 1, _ => 2 }]), // five reasons
                _ => 0,
            };
        }
        if draw == 0 {
            if reasons.count == 0 {
                let t = match (squad == 1, off_list != 0) {
                    (true, false) => 0x9aba1c, // "... sensationally put up for sale by boss <manager> today."
                    (true, true) => 0x9abae8, // "... after showdown talks with boss <manager> today."
                    (false, false) => 0x9ab864, // "... made available for transfer by his manager <manager>."
                    (false, true) => 0x9ab930, // "... at his own request after a meeting with manager <manager>."
                };
                fmt(NEWS_TEXT_BUFFER, t, gc, gc, gp, gp, cl, pp, n1, b1);
            } else {
                covered!("rxs1_6 transfer listed with the player's reasons");
                let t = if squad == 1 { 0x9abd20 } else { 0x9abbcc };
                fmt(NEWS_TEXT_BUFFER, t, gc, gc, gp, gp, cl, pp, n1, b1, n5, sp); // rxs1_6: listed with reasons
            }
            exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
            match count {
                1 => {
                    let (c0, g0) = interested(0);
                    fmt(NEWS_TEXT_BUFFER, 0x9ab7c4, g0, g0, c0, mp); // "The news has already alerted ..."
                }
                2 => {
                    let ((c0, g0), (c1, g1)) = (interested(0), interested(1));
                    fmt(NEWS_TEXT_BUFFER, 0x9ab6fc, g0, g0, g1, g1, mp, c0, c1); // "A projected fee ... the likes of ..."
                }
                3 => {
                    let ((c0, g0), (c1, g1), (c2, g2)) = (interested(0), interested(1), interested(2));
                    fmt(NEWS_TEXT_BUFFER, 0x9ab618, g0, g0, g1, g1, g2, g2, mp, c0, c1, c2);
                }
                _ if remainder % 6 < 3 => {
                    fmt(NEWS_TEXT_BUFFER, 0x9ab550, n5, mp); // "However, <name> will not be allowed ..."
                }
                _ => {
                    fmt(NEWS_TEXT_BUFFER, 0x9ab5b8, b5, mp); // "<manager> is willing to do business ..."
                }
            }
            news_text_append(out, NEWS_TEXT_BUFFER);
        } else if count != 0 && (remainder.wrapping_sub(flags as i32)) % 2 != 0 {
            let (c0, g0) = interested(0);
            if off_list == 0 {
                fmt(NEWS_TEXT_BUFFER, 0x9ac54c, g0, g0, gc, gc, gp, gp, c0, mp, n1, cl, pp, b1); // "<club> are ready to spend ..."
            } else {
                fmt(NEWS_TEXT_BUFFER, 0x9ac674, g0, g0, gc, gc, gp, gp, c0, mp, cl, pp, n1);
            }
            exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        } else {
            if off_list == 0 {
                fmt(NEWS_TEXT_BUFFER, 0x9ac470, gc, gc, gp, gp, cl, b1, pp, n1, mp); // "... made his <position> <name> available ..."
            } else if squad == 1 {
                fmt(NEWS_TEXT_BUFFER, 0x9ac368, gc, gc, gp, gp, cl, b1, mp, n1, pp); // "... slapped a <fee> price tag ..."
            } else if reasons.count == 0 {
                if flags == 0 {
                    fmt(NEWS_TEXT_BUFFER, 0x9abf7c, gc, gc, 0x64, cl, b1, n1, b5, mp); // "... agreed to let <name> go ..."
                } else {
                    fmt(NEWS_TEXT_BUFFER, 0x9ac09c, gc, gc, 0x64, gp, gp, cl, b1, n1, b5, mp, pp);
                }
            } else {
                fmt(NEWS_TEXT_BUFFER, 0x9ac1e4, gc, gc, 0x64, cl, b1, n1, b5, mp, sp); // "... who at a press conference <reasons>."
            }
            exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
            if count == 1 {
                let (c0, g0) = interested(0);
                fmt(NEWS_TEXT_BUFFER, 0x9abef4, g0, g0, c0, n5); // "The news will be of interest to <club>..."
                news_text_append(out, NEWS_TEXT_BUFFER);
            } else if count > 1 {
                let ((c0, g0), (c1, g1)) = (interested(0), interested(1));
                fmt(NEWS_TEXT_BUFFER, 0x9abe6c, g0, g0, g1, g1, c0, c1); // "The likes of <club> and <club> ..."
                news_text_append(out, NEWS_TEXT_BUFFER);
            }
        }
    }
    news_text_link_club_field(out, club, club::NAME);
    let p = staff_at(person as i32 as isize);
    if exe::database_staff_matches_names(p, ids.0, ids.1, ids.2, 0usize) != 0 {
        exe::text_add_link(out, n1 as *const u8, 0x7d7, p);
        exe::text_add_link(out, n5 as *const u8, 0x7d7, p);
    }
    news_text_link_name_n(out, &boss1, manager, manager_ids);
    // at most the four places: the poster names three clubs at most
    for &c in places.iter().take(count.clamp(0, 4) as usize) {
        news_text_link_club_field(out, Club(c), club::NAME);
        news_text_link_club_field(out, Club(c), club::SHORT_NAME);
    }
}

/// Comparer for `write_transfer_listed_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_transfer_listed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRANSFER_LISTED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_transfer_listed_news_text(this, news, full, t), || format!("write_transfer_listed_news_text(news {:#x}, full {})", news, full));
}

/// The reasons of the transfer request news from the contract's grievance flags (`flags`), up to five, in the original's
/// order: 1 bigger club; 2 the agent's better contract (`agent`) or the contract / pay demands; 4 left out; 0x100 new
/// challenge; 8 a different manager; 0x10 regular first team football; 0x20000000 a more ambitious club (only at a club
/// with `.reputation()` below 6750); 0x20 impossible to adapt to life in the club's nation; 0x40 personal reasons; 0x80
/// allowed to talk to clubs; 0x200 treated unfairly; 0x4000 a more important role; 0x400 players not respected; 0x800
/// dislikes a teammate; 0x2000 your style of management; 0x800 again the assistant manager; 0x20000 homesick, or
/// "wants to end his career in <nation>" (with `ending` and a nation id ≠ −1: the nation's short name); 0x400000 the
/// club's finances; 0x2000000 his strongest position; 0x4000000 more than a bit part; 0x200000 more loyalty; 0x40000
/// without 1 the media spotlight; 0x80 of `extra` a manager who listens.
///
/// Defect of the original: "dislikes the assistant manager" tests the teammate's bit 0x800 again, so it only comes
/// with "dislikes one of his teammates" and no flag of its own gives it. The copy keeps it.
unsafe fn transfer_request_reasons(flags: u32, agent: bool, club: Club, ending: bool, nation_id: u32, extra: u32) -> LeaveReasons {
    let mut r = LeaveReasons::new();
    let bit = |b: u32| flags & b != 0;
    if bit(1) {
        r.add(0x9acb14, &[]); // "wants to move to a bigger club"
    }
    if bit(2) {
        let t = if agent { 0x9ad598 } else if bit(0x1000000) { 0x9acae0 } else { 0x9acab8 }; // the agent / pay demands / contract
        r.add(t, &[]);
    }
    for (b, t) in [(4, 0x9ad568), (0x100, 0x9aca88), (8, 0x9ad540), (0x10, 0x9aca64)] {
        if r.count < 5 && bit(b) {
            r.add(t, &[]); // left out, new challenge, different manager, regular first team football
        }
    }
    if read_i16(club.addr() + club::REPUTATION) < 0x1a5e && r.count < 5 && bit(0x20000000) {
        r.add(0x9ad518, &[]); // "wants to move to a more ambitious club"
    }
    if r.count < 5 && bit(0x20) {
        let nation = club.nation();
        if !nation.is_null() {
            let g = read_i8(nation.addr() + nation::GENDER_NAME) as i32 as usize;
            r.add(0x9ad4cc, &[g, g, nation.addr() + 4]); // "is finding it impossible to adapt to life in <nation>"
        }
    }
    for (b, t) in [(0x40, 0x9ad4a8), (0x80, 0x9ad468), (0x200, 0x9ad444), (0x4000, 0x9ad40c), (0x400, 0x9ad3cc), (0x800, 0x9ad3ac), (0x2000, 0x9ad380), (0x800, 0x9ad360)] {
        if r.count < 5 && bit(b) {
            r.add(t, &[]); // personal reasons ... the assistant manager (the teammate's bit again)
        }
    }
    if r.count < 5 && bit(0x20000) {
        if !ending || nation_id == u32::MAX {
            r.add(0x9ad314, &[]); // "is homesick"
        } else {
            let home = Nation(nation_by_id(nation_id as usize));
            let g = read_i8(home.addr() + nation::SHORT_GENDER_NAME) as i32 as usize;
            r.add(0x9ad320, &[g, g, home.addr() + nation::SHORT_NAME]); // "wants to end his career in <nation>"
        }
    }
    for (b, t) in [(0x400000, 0x9ad2e0), (0x2000000, 0x9ad2b8), (0x4000000, 0x9ad284), (0x200000, 0x9ad248)] {
        if r.count < 5 && bit(b) {
            r.add(t, &[]); // finances, strongest position, bit part, loyalty
        }
    }
    if r.count < 5 && bit(0x40000) && !bit(1) {
        r.add(0x9ad224, &[]); // "wants to escape the media spotlight"
    }
    if r.count < 5 && extra & 0x80 != 0 {
        r.add(0x9ad1d8, &[]); // "wants to move to a club where the manager listens to his player's concerns"
    }
    r
}

/// Writes the headline or the body of the news that a player or his agent requests a transfer, with his reasons and
/// the answer.
///
/// `write_transfer_request_news_text(news, full, out)`: the club of slot 0, the player of slot 2 (names from slots 3-5
/// into 300 bytes; mode 1 in the body, 5 in the headline), the answer of slots 7 (answered) and 8 (1 granted). The
/// headline: "<name> requests move" (0x9acb34) and the person's link (0x7d7). The body: the reasons
/// (`transfer_request_reasons` with the flags of slot 6, the agent of slot 9, the nation of slot 10, the flag of slot
/// 11 and slot 12) joined into 1024 bytes ("<1>", "<1> and <2>", "<1>, <2> and <3>", "said that amongst other things,
/// he <reason p%2> and <reason 2+p%2>", or for five "claimed that he would do anything to get away ..."). None: "<name>
/// is unhappy at <club> and has requested a transfer." (0x9acba4). More reasons than player % 3 + 2: "A furious <name>
/// has demanded a transfer from <club>. He <reasons>." (0x9ace88) without the agent or when (flags − player) % 3 = 0,
/// otherwise the agent "has demanded ... immediately" (0x9ad020 with the reasons up to three, 0x9acf20 "several very
/// good reasons"). Otherwise "<name> has requested to leave <club>. He <reasons>." (0x9acc1c) without the agent or when
/// (flags − player) % 3 ≠ 0, otherwise the agent "has requested ..." (0x9acdb0 up to three, 0x9acca4). The club's long
/// name and gender; with an answer, "The request has been granted." (0x9acb84) or "... turned down." (0x9acb60) is
/// appended. Then the links to the club (long name) and the person.
/// Original: `CONTRACT_MANAGER::write_transfer_request_news_text` (0x4d8990, contract_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_transfer_request_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let (s0, person, ids) = (slot(0), slot(2), (slot(3), slot(4), slot(5)));
    let (flags, answered, granted, agent) = (slot(6), slot(7), slot(8) as i32, slot(9) as u8 != 0);
    let (nation_id, ending, extra) = (slot(10), slot(11) as u8 != 0, slot(12));
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full == 0 {
        news_text_name_n(ids, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0x9acb34, np); // "<name> requests move"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_name_n(out, &name, person, ids);
        return;
    }
    let club = club_at(s0 as i32 as isize);
    let reasons = transfer_request_reasons(flags, agent, club, ending, nation_id, extra);
    let mut said = [0u8; 0x400];
    let sp = said.as_mut_ptr() as usize;
    let k = (person as i32 % 2) as usize;
    match reasons.count {
        1 => {
            let crt_format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
            crt_format(sp, 0x991944, reasons.at(0)); // "%s"
        }
        2 => {
            fmt(sp, 0x9a9f28, reasons.at(0), reasons.at(1)); // "<1> and <2>"
        }
        3 => {
            fmt(sp, 0x9ad1a0, reasons.at(0), reasons.at(1), reasons.at(2)); // "<1>, <2> and <3>"
        }
        4 => {
            fmt(sp, 0x9ad158, reasons.at(k), reasons.at(2 + k)); // "said that amongst other things, he <1> and <2>"
        }
        5 => {
            fmt(sp, 0x9ad100); // "claimed that he would do anything to get away ..."
        }
        _ => {}
    }
    let mut name5 = [0u8; 0x12c];
    news_text_name_n(ids, &mut name, 1, person);
    news_text_name_n(ids, &mut name5, 5, person);
    let n5 = name5.as_ptr() as usize;
    let (cl, gc) = (club.addr() + club::NAME, club.gender_name() as i32);
    let n = reasons.count as i32;
    let plain = !agent || (flags.wrapping_sub(person) as i32) % 3 == 0;
    if n == 0 {
        fmt(NEWS_TEXT_BUFFER, 0x9acba4, gc, gc, np, cl); // "<name> is unhappy at <club> and has requested a transfer."
    } else if person as i32 % 3 + 2 < n {
        if plain {
            fmt(NEWS_TEXT_BUFFER, 0x9ace88, gc, gc, np, cl, sp); // "A furious <name> has demanded a transfer ..."
        } else if n < 4 {
            fmt(NEWS_TEXT_BUFFER, 0x9ad020, 0x64, gc, gc, np, cl, n5, sp); // the agent has demanded, with the reasons
        } else {
            fmt(NEWS_TEXT_BUFFER, 0x9acf20, 0x64, gc, gc, np, cl, n5); // the agent: "several very good reasons"
        }
    } else if !agent || (flags.wrapping_sub(person) as i32) % 3 != 0 {
        covered!("rxs1_6 transfer request with the player's reasons");
        fmt(NEWS_TEXT_BUFFER, 0x9acc1c, gc, gc, np, cl, sp); // rxs1_6: requested to leave
    } else if n < 4 {
        fmt(NEWS_TEXT_BUFFER, 0x9acdb0, 0x64, gc, gc, np, cl, n5, sp); // the agent has requested, with the reasons
    } else {
        fmt(NEWS_TEXT_BUFFER, 0x9acca4, 0x64, gc, gc, np, cl, n5); // the agent: "unhappy ... for several reasons"
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if answered != 0 {
        fmt(NEWS_TEXT_BUFFER, if granted == 1 { 0x9acb84 } else { 0x9acb60 }); // "The request has been granted / turned down."
        news_text_append(out, NEWS_TEXT_BUFFER);
    }
    news_text_link_club_field(out, club, club::NAME);
    news_text_link_name_n(out, &name, person, ids);
}

/// Comparer for `write_transfer_request_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_transfer_request_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRANSFER_REQUEST_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_transfer_request_news_text(this, news, full, t), || format!("write_transfer_request_news_text(news {:#x}, full {})", news, full));
}

/// Writes up to two reasons why a player refuses a move into `out` from the reason flags, joined with "and", and
/// returns how many it wrote.
///
/// `transfer_manager_build_refusal_reasons_text(seller, buyer, _, _, flags, interest, out)`: the clubs by id (−1 none);
/// "same nation" when both exist and their `.nation()` are equal. Flag 0x80000000 alone: "wants to wait until the end
/// of the current season before deciding his future" (0xa9e17c) straight into `out`, 1. Otherwise, in order, while
/// fewer than two: one of 8 "revealed that he would find it very difficult to leave <seller>" (0xa9e124), 0x20 "is not
/// prepared to leave <seller> for a rival club" (0xa9e0d8), 0x400 "is currently very happy at <seller>" (0xa9e09c),
/// 0x1000 "is currently very happy with his..." (0xa9e050), 0x100000 "has only recently joined current club <seller>"
/// (0xa9e008) (all with a seller), or 1 with `interest` ≥ 2.75 "is not yet ready to come to a decision regarding his
/// future" (0xa9dfcc); 0x400000 with a seller in a continental competition (`club::CONTINENTAL_COMP_ID`, or its
/// `G_CLUB_STATE_TABLE` entry) "does not want to lose the opportunity of playing in the <competition>" (0xa9df68);
/// 0x80000 outside the same nation "is not prepared to move abroad to play in the reserves" (0xa9df30), or 0x8000
/// "doesn't want to drop down to a lower division without the guarantee of first team football" (0xa9ded4, both
/// divisions in the same nation and the seller's division `.reputation()` above the buyer's) or "is not prepared to
/// move unless he is guaranteed first team football" (0xa9de90); 0x1000000 outside the same nation, with the buyer's
/// nation, "is unwilling to move to a club in <nation>" (0xa9de4c), or 0x2000000 with the buyer's nation's continent
/// "... in <continent>" (0xa9de08), or 0x10000 outside the same nation "is concerned about the difference in language
/// and lifestyle" (0xa9ddcc); 0x20000000 "is unsure whether the move would benefit him in the long term" (0xa9dd8c).
/// One reason is copied (`FN_CRT_SPRINTF` with "%s"), two are joined by 0x9a9f28; none leaves `out` as it was.
/// Original: `transfer_manager_build_refusal_reasons_text` (0x8e4ae0, transfer_manager.cpp, stdcall, ret 0x20).
pub(crate) unsafe extern "stdcall" fn transfer_manager_build_refusal_reasons_text(seller: i32, buyer: i32, _a: u32, _b: u32, flags: u32, interest: f64, out: usize) -> u8 {
    let fmt = news_text_format();
    let mut reasons = [[0u8; 0xfa]; 5];
    let mut n = 0usize;
    let club = |id: i32| club_at(id as isize);
    let same_nation = buyer > -1 && seller > -1 && club(seller).nation().addr() == club(buyer).nation().addr();
    if flags & 0x80000000 != 0 {
        fmt(out, 0xa9e17c); // "wants to wait until the end of the current season before deciding his future"
        return 1;
    }
    let bit = |b: u32| flags & b != 0;
    let seller_template = if seller < 0 {
        None
    } else if bit(8) {
        Some(0xa9e124) // "revealed that he would find it very difficult to leave <club>"
    } else if bit(0x20) {
        Some(0xa9e0d8) // "is not prepared to leave <club> for a rival club"
    } else if bit(0x400) {
        Some(0xa9e09c) // "is currently very happy at <club>"
    } else if bit(0x1000) {
        Some(0xa9e050) // "is currently very happy with his ..."
    } else if bit(0x100000) {
        Some(0xa9e008) // "has only recently joined current club <club>"
    } else {
        None
    };
    if let Some(t) = seller_template {
        let s = club(seller);
        let g = s.short_gender_name() as i8 as i32;
        fmt(reasons[0].as_mut_ptr() as usize, t, g, g, s.addr() + club::SHORT_NAME);
        n = 1;
    } else if bit(1) && interest >= read_f64(rdata::F64_2_75) {
        fmt(reasons[0].as_mut_ptr() as usize, 0xa9dfcc); // "is not yet ready to come to a decision regarding his future"
        n = 1;
    }
    if bit(0x400000) && seller > -1 {
        let mut comp = read_i32(club(seller).addr() + club::CONTINENTAL_COMP_ID);
        if comp <= -1 {
            comp = read_i32(read_usize(G_CLUB_STATE_TABLE) + seller as usize * 6);
        }
        if comp > -1 {
            let c = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp as usize).wrapping_mul(0x6b)));
            let g = c.gender_name() as i8 as i32;
            covered!("rxs1_7 refusal for the continental competition");
            fmt(reasons[n].as_mut_ptr() as usize, 0xa9df68, g, g, c.name_addr()); // rxs1_7: continental competition
            n += 1;
        }
    }
    if n < 2 {
        let t = if !same_nation && bit(0x80000) {
            Some(0xa9df30) // "is not prepared to move abroad to play in the reserves"
        } else if bit(0x8000) {
            let lower = buyer > -1 && seller > -1 && {
                let (from, to) = (club(seller).division(), club(buyer).division());
                !from.is_null() && !to.is_null() && read_u32(to.addr() + competition::NATION) == read_u32(from.addr() + competition::NATION)
                    && read_i16(from.addr() + competition::REPUTATION) > read_i16(to.addr() + competition::REPUTATION)
            };
            Some(if lower { 0xa9ded4 } else { 0xa9de90 }) // a lower division / first team football
        } else {
            None
        };
        if let Some(t) = t {
            fmt(reasons[n].as_mut_ptr() as usize, t);
            n += 1;
        }
    }
    if n < 2 {
        let buyer_nation = if buyer > -1 { club(buyer).nation() } else { Nation(0) };
        if !same_nation && bit(0x1000000) && !buyer_nation.is_null() {
            let g = read_i8(buyer_nation.addr() + nation::GENDER_NAME) as i32;
            fmt(reasons[n].as_mut_ptr() as usize, 0xa9de4c, g, g, buyer_nation.addr() + 4); // "... a club in <nation>"
            n += 1;
        } else if bit(0x2000000) && !buyer_nation.is_null() && read_usize(buyer_nation.addr() + nation::CONTINENT) != 0 {
            let continent = read_usize(buyer_nation.addr() + nation::CONTINENT);
            let g = read_i8(continent + 0x1e) as i32; // the continent name's gender
            fmt(reasons[n].as_mut_ptr() as usize, 0xa9de08, g, g, continent + 4); // "... a club in <continent>"
            n += 1;
        } else if !same_nation && bit(0x10000) {
            fmt(reasons[n].as_mut_ptr() as usize, 0xa9ddcc); // "is concerned about the difference in language and lifestyle"
            n += 1;
        }
    }
    if n < 2 && bit(0x20000000) {
        fmt(reasons[n].as_mut_ptr() as usize, 0xa9dd8c); // "is unsure whether the move would benefit him in the long term"
        n += 1;
    }
    match n {
        1 => {
            let crt_format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
            crt_format(out, 0x991944, reasons[0].as_ptr() as usize); // "%s"
        }
        2 => {
            fmt(out, 0x9a9f28, reasons[0].as_ptr() as usize, reasons[1].as_ptr() as usize); // "<1> and <2>"
        }
        _ => {}
    }
    n as u8
}

/// Comparer for `transfer_manager_build_refusal_reasons_text`: side by side over the string and the count (the copy
/// writes into a local buffer that starts as a copy of the caller's string, the original into `out`).
pub(crate) unsafe extern "stdcall" fn compare_transfer_manager_build_refusal_reasons_text(seller: i32, buyer: i32, a: u32, b: u32, flags: u32, interest: f64, out: usize) -> u8 {
    let o = original_fn::<unsafe extern "stdcall" fn(i32, i32, u32, u32, u32, f64, usize) -> u8>(IDX_TRANSFER_MANAGER_BUILD_REFUSAL_REASONS_TEXT);
    let c_string = |p: usize| core::slice::from_raw_parts(p as *const u8, (0..0x400).find(|&k| read_u8(p + k) == 0).unwrap_or(0x3ff)).to_vec();
    let mut mine = [0u8; 0x400];
    let before = c_string(out);
    mine[..before.len()].copy_from_slice(&before);
    let r = o(seller, buyer, a, b, flags, interest, out);
    let rr = transfer_manager_build_refusal_reasons_text(seller, buyer, a, b, flags, interest, mine.as_mut_ptr() as usize);
    let (theirs, ours) = (c_string(out), c_string(mine.as_ptr() as usize));
    SCOREBOARD.record(r == rr && theirs == ours, || {
        format!("transfer_manager_build_refusal_reasons_text(flags {:#x}): original {} {:?} rust {} {:?}", flags, r,
            String::from_utf8_lossy(&theirs), rr, String::from_utf8_lossy(&ours))
    });
    r
}

/// Copies a 110-byte staff record (`staff::SIZE`) into another and returns the destination.
///
/// `Staff::operator=(src)` on `dest`: the fields one by one in the record's order, the five embedded dates through
/// `Date::operator=` (an 8-byte copy each); every byte of the record is copied. Called by the fake players' record
/// swap (`database_shuffle_player_records`) and by `VIRTUAL_STAFF::relocate_virtual_players` (0x90e9a0).
/// Original: `Staff::operator=` (0x5335f0, Database.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn staff_assign(dest: usize, src: usize) -> usize {
    covered!("rxs1_10 staff record copied");
    core::ptr::copy_nonoverlapping(src as *const u8, dest as *mut u8, staff::SIZE); // rxs1_10: the whole record
    dest
}

/// Comparer for `staff_assign`: side by side, the original into `dest` and the copy into a local record from the same
/// source; the bytes and the returned pointer must agree.
pub(crate) unsafe extern "thiscall" fn compare_staff_assign(dest: usize, src: usize) -> usize {
    let mut mine = [0u8; 0x6e];
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_STAFF_ASSIGN)(dest, src);
    staff_assign(mine.as_mut_ptr() as usize, src);
    let theirs = core::slice::from_raw_parts(dest as *const u8, 0x6e);
    SCOREBOARD.record(r == dest && theirs == &mine[..], || format!("staff_assign(dest {:#x}, src {:#x}): original {:x?} rust {:x?}", dest, src, theirs, &mine[..]));
    r
}

// ---------- rx11b_1: the reserve competition's fixtures: the reserve matches of a date and the B or Under 21 match of a national team match (record_utils.cpp) ----------

/// A club's reserve stadium (`Club` +0x6e, ReserveStadium in docs/FORMATOS.md; no name in `fields.rs` yet).
const CLUB_RESERVE_STADIUM: usize = 0x6e;

/// The stadium a reserve or youth fixture is played at when it is free: the home club's reserve stadium
/// (`CLUB_RESERVE_STADIUM`) when it is set and `FIXTURE_MANAGER::is_stadium_in_use` says no for the day and year dwords
/// given (all three slices); 0 otherwise.
unsafe fn free_reserve_stadium(home: Club, day: u32, year: u32) -> usize {
    let stadium = read_usize(home.addr() + CLUB_RESERVE_STADIUM);
    if stadium != 0 && exe::fixture_manager_is_stadium_in_use(read_usize(G_FIXTURE_MANAGER), stadium, day, year, u32::MAX) == 0 {
        return read_usize(home.addr() + CLUB_RESERVE_STADIUM);
    }
    0
}

/// The date of the reserve matches for the league matches of `date` (8 bytes): two days later when `date` is weekday 4
/// (`Date::get_weekday`), two days earlier otherwise.
unsafe fn reserve_match_date(date: usize) -> [u8; 8] {
    let mut when = [0u8; 8];
    exe::date_date_54a110(when.as_mut_ptr() as usize);
    let mut t = [0u8; 8];
    let r = if exe::date_get_weekday(date) as u16 == 4 {
        exe::date_add_days(date, t.as_mut_ptr() as usize, 2)
    } else {
        exe::date_sub_days(date, t.as_mut_ptr() as usize, 2)
    };
    core::ptr::copy_nonoverlapping(r as *const u8, when.as_mut_ptr(), 8);
    when
}

/// The reserve fixture of league fixture `game` on `when`, or None when neither club side has a free ground.
///
/// A copy of the fixture: outside Turkish competitions (`competition().nation()` = `KEY_NATION_TURKEY`) the clubs swap
/// grounds (the ids follow); the reserve competition (`KEY_CLUB_COMP_RESERVE`, its record), the date `when`, category
/// 1, no stage, stage index or side marks, no round name, prefix or number, no statistics slot, the 0x100/0x200 bits of
/// the squad rules clear. The ground: the home club's reserve stadium when it is free on the day (`free_reserve_stadium`),
/// else its stadium (`club::STADIUM`) when free; neither: None. In a Belgian competition (`KEY_NATION_BELGIUM`) the squad
/// rules' low byte becomes 0x44 (four substitutes, four substitutions).
unsafe fn reserve_fixture_of(game: Fixture, when: &[u8; 8]) -> Option<[u8; fixture::SIZE]> {
    let mut r = [0u8; fixture::SIZE];
    core::ptr::copy_nonoverlapping(game.addr() as *const u8, r.as_mut_ptr(), fixture::SIZE);
    let f = Fixture(r.as_mut_ptr() as usize);
    // the competition's nation is read without a null check, as in the original
    if read_i32(game.competition().nation().addr()) != read_i32(KEY_NATION_TURKEY) { // rx11b_1: the reserves play at the other ground
        let (home, away) = (f.home_club(), f.away_club());
        f.set_home_club(away);
        f.set_away_club(home);
        f.set_home_club_id(read_usize(away.addr()));
        f.set_away_club_id(read_usize(home.addr()));
    }
    let (day, year) = (read_u32(when.as_ptr() as usize), read_u32(when.as_ptr() as usize + 2));
    f.set_squad_rules(f.squad_rules() & 0xfcff);
    f.set_comp_id(read_i32(KEY_CLUB_COMP_RESERVE));
    f.set_day(day as u16);
    f.set_year(year as u16);
    f.set_home_side_mark(0);
    f.set_away_side_mark(0);
    f.set_stage(0xff);
    f.set_category(1);
    f.set_stage_index(0xff);
    f.set_round_number(0);
    f.set_match_stats_slot(usize::MAX);
    f.set_competition(Competition(key_comp_record(KEY_CLUB_COMP_RESERVE)));
    f.set_round_prefix(0);
    f.set_round_name(0);
    let home = f.home_club();
    let mut stadium = free_reserve_stadium(home, day, year);
    if stadium == 0 {
        let main = home.stadium().addr();
        // the second check passes the fixture's own date dwords (+0x2a day, +0x28 year), the original's registers
        if main == 0 || exe::fixture_manager_is_stadium_in_use(read_usize(G_FIXTURE_MANAGER), main, read_u32(f.addr() + fixture::DAY),
            read_u32(f.addr() + fixture::YEAR), u32::MAX) != 0 {
            return None;
        }
        stadium = home.stadium().addr();
        if stadium == 0 {
            return None;
        }
    }
    f.set_stadium(stadium);
    f.set_stadium_id(read_usize(stadium));
    let nation = game.competition().nation();
    if !nation.is_null() && read_i32(nation.addr()) == read_i32(KEY_NATION_BELGIUM) {
        covered!("rx11b_1 Belgian reserve squad rules");
        f.set_squad_rules((f.squad_rules() & 0xff00) | 0x44);
    }
    Some(r)
}

/// The reserve fixtures of `date` (`reserve_fixture_of`), handed to `add` in the original's order: for the 35 key
/// nations of `G_LEAGUE_TABLE` (0x48 bytes each) with a nation whose league is chosen (`league_selected`) and that is not
/// France (`KEY_NATION_FRANCE`), the three slices of the day; each league fixture (`comp_util_is_league_division` of its
/// competition id) whose clubs can field reserve sides (`ReserveComp::can_clubs_field_reserve_sides` with the date
/// checks). The list of the date is walked on a copy of its header, as the original does (the list's own cursor is not
/// moved).
unsafe fn for_each_reserve_fixture(this: usize, date: usize, add: &mut dyn FnMut(&mut [u8; fixture::SIZE])) {
    let can_field: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(FN_RESERVECOMP_CAN_CLUBS_FIELD_RESERVE_SIDES);
    let when = reserve_match_date(date);
    for k in 0..0x23usize {
        let entry = G_LEAGUE_TABLE + k * 0x48;
        let nation = Nation(read_usize(entry));
        if nation.is_null() || nation.league_selected() == 0 || read_i32(nation.addr()) == read_i32(KEY_NATION_FRANCE) {
            continue;
        }
        for slice in 0..3u32 {
            // the list header (count, head, tail, cursor: 14 bytes) copied, the cursor at the head
            let mut list = [0u8; 0xe];
            let l = exe::fix_man_get_fixture_list_for_date(read_usize(G_FIXTURE_MANAGER), date, slice, read_u8(entry + key_nation_record::ACTIVE_INDEX) as u32);
            if l != 0 {
                core::ptr::copy_nonoverlapping(l as *const u8, list.as_mut_ptr(), 0xe);
            }
            let lp = list.as_mut_ptr() as usize;
            write_u32(lp + llist::CURSOR, read_u32(lp + llist::HEAD));
            loop {
                let game = Fixture(exe::llist_get_next(lp));
                if game.is_null() {
                    break;
                }
                if exe::comp_util_is_league_division(read_i32(game.competition().addr())) == 0 || can_field(this, game.addr(), 1) == 0 {
                    continue;
                }
                if let Some(mut r) = reserve_fixture_of(game, &when) {
                    add(&mut r);
                }
            }
        }
    }
}

const FN_RESERVECOMP_CAN_CLUBS_FIELD_RESERVE_SIDES: usize = 0x7e6ba0;

/// For the league fixtures of a date, adds the reserve matches two days later (when the date is weekday 4) or two days
/// earlier: for the 35 key nations with a chosen league other than France, the three slices of the date, each league
/// fixture whose two clubs can field reserve sides becomes a reserve fixture (`for_each_reserve_fixture`,
/// `reserve_fixture_of`) added to the fixture manager (`FIXTURE_MANAGER::add_fixture`, clearing the retry count). The
/// reserve match is played at the other club's ground (not in Turkey), at its reserve stadium when free, else at its
/// stadium when free, else not at all. The original's three local lists (two never used) are left out.
/// Original: `ReserveComp::schedule_reserve_fixtures` (0x7e6380, record_utils.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn schedule_reserve_fixtures(this: usize, date: usize) {
    for_each_reserve_fixture(this, date, &mut |r| {
        covered!("rx11b_1 reserve fixture added");
        exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), r.as_mut_ptr() as usize, 1);
    });
}

/// The linked fixture a national team fixture gets (`add_b_or_under21_fixture`): 0x100 a B international, 0x200 an
/// Under 21 one, 0 none.
///
/// Both clubs need a reputation of 2500. A B international when the fixture's competition is a friendly
/// (`Friendly::is_friendly_competition`), the day before it is in an even year and no later in its year than 20 May
/// (day of year of 20 May 1998), both nations have 70 staff (`nation::NUMBER_STAFF`) and both clubs a reserve squad
/// (`database_club_has_reserve_squad`). Otherwise an Under 21 one when the fixture has no round prefix or no round name
/// and, in a year divisible by four, it is not between 1 February and 1 August (days of year of 2000).
unsafe fn linked_fixture_kind(game: Fixture) -> u16 {
    let (home, away) = (game.home_club(), game.away_club());
    if (home.reputation() as i16) < 0x9c4 || (away.reputation() as i16) < 0x9c4 {
        return 0;
    }
    let mut d = [0u8; 8];
    let mut before = [0u8; 8];
    let p = exe::new_date(d.as_mut_ptr() as usize, game.day() as u32, game.year() as u32);
    exe::date_sub_days(p, before.as_mut_ptr() as usize, 1);
    let (day_before, year_before) = (read_i16(before.as_ptr() as usize), read_u16(before.as_ptr() as usize + 2));
    if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), game.competition()) != 0 && year_before % 2 == 0 {
        let mut may20 = [0u16; 4];
        let m = exe::date_date_549f70(&mut may20, 0x14, 5, 0x7ce, u32::MAX);
        if day_before <= read_i16(m) && home.nation().number_staff() >= 0x46 && away.nation().number_staff() >= 0x46
            && exe::database_club_has_reserve_squad(home) != 0 && exe::database_club_has_reserve_squad(away) != 0 {
            return 0x100;
        }
    }
    if game.round_prefix() != 0 && game.round_name() != 0 {
        return 0;
    }
    if game.year() % 4 == 0 {
        let mut t = [0u16; 4];
        let feb1 = read_i16(exe::date_date_549f70(&mut t, 1, 2, 0x7d0, u32::MAX)) as i32;
        if game.day() as i32 > feb1 {
            let aug1 = read_i16(exe::date_date_549f70(&mut t, 1, 8, 0x7d0, u32::MAX)) as i32;
            if (game.day() as i32) < aug1 {
                return 0;
            }
        }
    }
    0x200
}

/// The fixture the manager keeps for `game` (`FIXTURE_MANAGER::find_stored_fixture`), or `game` itself.
unsafe fn stored_fixture(game: usize) -> Fixture {
    let stored = exe::fixture_manager_find_stored_fixture(read_usize(G_FIXTURE_MANAGER), game);
    Fixture(if stored != 0 { stored } else { game })
}

/// Adds a linked B or Under 21 international the day before a match between two national teams
/// (`linked_fixture_kind`).
///
/// A copy of the fixture on the day before, category 9, no stage, stage index, round name, prefix or number, the 0x400
/// bit of the squad rules clear. A B international (`KEY_CLUB_COMP_B_INTERNATIONAL`) keeps the two teams, clears the side
/// marks and sets the 0x100 bit (clearing 0x200) in its rules and in the stored senior fixture's (`stored_fixture`); an
/// Under 21 one (`KEY_CLUB_COMP_UNDER_21_INTERNATIONAL`) takes both nations' Under 21 teams
/// (`database_get_national_u21_team`, not checked for null, as in the original) and sets 0x200 (clearing 0x100). The
/// ground: the home team's reserve stadium when free (`free_reserve_stadium`), else `Stadium::set_fixture_venue` (flag
/// 0x20, the team's own country). With no stadium after that, the senior fixture loses both bits and nothing is added;
/// otherwise the fixture goes to the fixture manager (`FIXTURE_MANAGER::add_fixture`, clearing the retry count).
/// Original: `ReserveComp::add_b_or_under21_fixture` (0x7e6720, record_utils.cpp, thiscall, ret 4; this is not read).
pub(crate) unsafe extern "thiscall" fn add_b_or_under21_fixture(_this: usize, game: usize) {
    let game = Fixture(game);
    let kind = linked_fixture_kind(game);
    if kind == 0 {
        return;
    }
    let mut r = [0u8; fixture::SIZE];
    core::ptr::copy_nonoverlapping(game.addr() as *const u8, r.as_mut_ptr(), fixture::SIZE);
    let f = Fixture(r.as_mut_ptr() as usize);
    let (mut d, mut before) = ([0u8; 8], [0u8; 8]);
    let p = exe::new_date(d.as_mut_ptr() as usize, game.day() as u32, game.year() as u32);
    exe::date_sub_days(p, before.as_mut_ptr() as usize, 1);
    f.set_squad_rules(f.squad_rules() & 0xfbff);
    f.set_year(read_u16(before.as_ptr() as usize + 2));
    f.set_day(read_u16(before.as_ptr() as usize));
    f.set_stage(0xff);
    f.set_category(9);
    f.set_stage_index(0xff);
    f.set_round_number(0);
    f.set_round_prefix(0);
    f.set_round_name(0);
    let senior = stored_fixture(game.addr());
    let (key, clear) = if kind == 0x100 {
        covered!("rx11b_1 B international");
        f.set_home_side_mark(0);
        f.set_away_side_mark(0);
        (KEY_CLUB_COMP_B_INTERNATIONAL, 0x200u16)
    } else {
        covered!("rx11b_1 Under 21 international");
        let home = exe::database_get_national_u21_team(f.home_club().nation());
        let away = exe::database_get_national_u21_team(f.away_club().nation());
        f.set_home_club(Club(home));
        f.set_away_club(Club(away));
        f.set_home_club_id(read_usize(home));
        f.set_away_club_id(read_usize(away));
        (KEY_CLUB_COMP_UNDER_21_INTERNATIONAL, 0x100u16)
    };
    f.set_comp_id(read_i32(key));
    f.set_squad_rules((f.squad_rules() & !clear) | kind);
    f.set_competition(Competition(key_comp_record(key)));
    senior.set_squad_rules((senior.squad_rules() & !clear) | kind); // rx11b_1: the senior fixture's linked fixture bit
    let stadium = free_reserve_stadium(f.home_club(), read_u32(f.addr() + fixture::DAY), read_u32(f.addr() + fixture::YEAR));
    if stadium != 0 {
        f.set_stadium(stadium);
        f.set_stadium_id(read_usize(stadium));
    } else {
        exe::stadium_set_fixture_venue(read_usize(G_STADIUM), 0x20usize, f.addr(), usize::MAX);
    }
    if f.stadium() == 0 {
        senior.set_squad_rules(senior.squad_rules() & 0xfcff);
        return;
    }
    exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), f.addr(), 1);
}

/// The (home club, away club) pairs of the reserve competition's fixtures on `when`, over every active key nation's
/// list and the three slices (a copy of each list's header).
unsafe fn reserve_pairs_on(when: &[u8; 8]) -> Vec<(usize, usize)> {
    let record = key_comp_record(KEY_CLUB_COMP_RESERVE);
    let mut v = Vec::new();
    for k in 0..read_i8(G_KEY_NATION_ACTIVE_COUNT).max(0) as u32 {
        for slice in 0..3u32 {
            let l = exe::fix_man_get_fixture_list_for_date(read_usize(G_FIXTURE_MANAGER), when.as_ptr() as usize, slice, k);
            if l == 0 {
                continue;
            }
            let mut list = [0u8; 0xe];
            core::ptr::copy_nonoverlapping(l as *const u8, list.as_mut_ptr(), 0xe);
            let lp = list.as_mut_ptr() as usize;
            write_u32(lp + llist::CURSOR, read_u32(lp + llist::HEAD));
            loop {
                let f = Fixture(exe::llist_get_next(lp));
                if f.is_null() {
                    break;
                }
                if f.competition().addr() == record {
                    v.push((f.home_club().addr(), f.away_club().addr()));
                }
            }
        }
    }
    v
}

/// Comparer for `schedule_reserve_fixtures`: the fixtures go into the calendar (and `add_fixture` may refuse or move
/// one), so only the original runs. The plan first: the reserve fixtures the copy would add (their pairs of clubs); then
/// every reserve fixture of the reserve date the original left that was not there before must be one of them, with the
/// planned clubs.
pub(crate) unsafe extern "thiscall" fn compare_schedule_reserve_fixtures(this: usize, date: usize) {
    let mut planned = Vec::new();
    for_each_reserve_fixture(this, date, &mut |r| {
        let f = Fixture(r.as_ptr() as usize);
        planned.push((f.home_club().addr(), f.away_club().addr()));
    });
    let when = reserve_match_date(date);
    let mut before = reserve_pairs_on(&when);
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SCHEDULE_RESERVE_FIXTURES)(this, date);
    let mut unplanned = Vec::new();
    for pair in reserve_pairs_on(&when) {
        if let Some(k) = before.iter().position(|p| *p == pair) {
            before.swap_remove(k);
        } else if let Some(k) = planned.iter().position(|p| *p == pair) {
            planned.swap_remove(k);
        } else {
            unplanned.push(pair);
        }
    }
    SCOREBOARD.record(unplanned.is_empty(), || format!("schedule_reserve_fixtures(date {:x?}): reserve fixtures the copy did not plan {:x?} (still planned {:x?})",
        (read_u16(date), read_u16(date + 2)), unplanned, planned));
}

/// Comparer for `add_b_or_under21_fixture`: the linked fixture goes into the calendar, so only the original runs; the
/// plan is the kind (`linked_fixture_kind`): with none the stored senior fixture's squad rules stay as they were; with one
/// only its 0x300 bits may change, to the planned bit (or to none, when no ground was found).
pub(crate) unsafe extern "thiscall" fn compare_add_b_or_under21_fixture(this: usize, game: usize) {
    let kind = linked_fixture_kind(Fixture(game));
    let senior = stored_fixture(game);
    let before = senior.squad_rules();
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ADD_B_OR_UNDER21_FIXTURE)(this, game);
    let after = senior.squad_rules();
    let ok = if kind == 0 { after == before } else { after & !0x300 == before & !0x300 && (after & 0x300 == kind || after & 0x300 == 0) };
    SCOREBOARD.record(ok, || format!("add_b_or_under21_fixture(fixture {:#x}): planned kind {:#x}, senior rules {:#x} -> {:#x}", game, kind, before, after));
}

// ---------- rx11b_2: the reserve match result news: who gets it and its text (record_utils.cpp) ----------

/// The news type of a reserve match result.
const RESERVE_RESULT_NEWS: u32 = 0x25;

/// The manager who gets one side's reserve result (`reserve_result_news`), or None.
///
/// A side with its side mark set (`fixture::HOME_SIDE_MARK`/`AWAY_SIDE_MARK`, `marked`) needs a linked team
/// (`club_get_linked_b_team` with the output) whose output is 0. The manager: the club's own when it has a human manager
/// (`news_club_has_human_manager`), else the human manager of its linked team (`club_get_linked_b_team` without the
/// output); none: None. A marked side is skipped when that manager controls the reserve team
/// (`HUMAN_MANAGER::controls_reserve_team`).
unsafe fn reserve_result_manager(club: Club, marked: bool) -> Option<Staff> {
    if marked {
        let mut linked = 0u32;
        if exe::club_get_linked_b_team(club, &mut linked, 1) == 0 || linked != 0 {
            return None;
        }
    }
    let manager = if exe::news_club_has_human_manager(read_usize(G_NEWS), club) != 0 {
        club.manager()
    } else {
        let linked = exe::club_get_linked_b_team(club, core::ptr::null_mut(), 1);
        if linked == 0 || exe::news_club_has_human_manager(read_usize(G_NEWS), linked) == 0 {
            return None;
        }
        Club(linked).manager()
    };
    if marked && exe::human_manager_controls_reserve_team(read_usize(G_HUMAN_MANAGER), manager) != 0 {
        return None;
    }
    Some(manager)
}

/// The reserve result news items of a fixture, handed to `send` (the item, the manager's club) home side first.
///
/// For each side (`reserve_result_manager`): a news item of type `RESERVE_RESULT_NEWS` with the side's match record
/// (`fill_match_record_from_fixture`, `write_match_record_to_news`), then three slots: the side's mark clear, the other
/// side's mark clear and the stadium id (`fixture::STADIUM`, −1 none).
unsafe fn reserve_result_news(game: Fixture, send: &mut dyn FnMut(usize, Club)) {
    let sides = [(game.home_club(), game.home_side_mark(), game.away_side_mark() as u8),
                 (game.away_club(), game.away_side_mark() as u8, game.home_side_mark())];
    for (club, own, other) in sides {
        let Some(manager) = reserve_result_manager(club, own != 0) else { continue };
        covered!("rx11b_2 reserve result news");
        let mut item = [0u32; 0x38]; // the local news item (0xe0 bytes)
        let news = item.as_mut_ptr() as usize;
        exe::new_newsitem(news, RESERVE_RESULT_NEWS, 0);
        let mut record = [0u8; 0x20];
        exe::fill_match_record_from_fixture(game, club, record.as_mut_ptr() as usize);
        let mut k = 0u8;
        exe::write_match_record_to_news(record.as_ptr() as usize, news, &mut k);
        exe::newsitem_set_slot(news, k as i8, (own == 0) as u32);
        exe::newsitem_set_slot(news, k.wrapping_add(1) as i8, (other == 0) as u32); // rx11b_2: the other side's mark
        let stadium = game.stadium();
        exe::newsitem_set_slot(news, k.wrapping_add(2) as i8, if stadium != 0 { read_u32(stadium) } else { u32::MAX });
        send(news, manager.club_job());
    }
}

/// Sends the result of a reserve match to the human managers of the two clubs (or of their linked teams):
/// `reserve_result_news` and `News::send_to_club_manager` to the manager's club. National teams (the home club,
/// `database_is_national_team`) get nothing. Returns 1.
/// Original: `ReserveComp::add_result` (0x7e6f70, record_utils.cpp, thiscall, ret 8; slot 0x4 of the ReserveComp
/// vtable 0x96ef54; the second argument is not read).
pub(crate) unsafe extern "thiscall" fn reserve_comp_add_result(_this: usize, game: usize, _unused: u32) -> u32 {
    let game = Fixture(game);
    if exe::database_is_national_team(game.home_club()) != 0 {
        return 1;
    }
    reserve_result_news(game, &mut |news, club| {
        exe::news_send_to_club_manager(read_usize(G_NEWS), news, club);
    });
    1
}

/// The reserve match result's text: the headline ("<club> win", "draw" or "lose") or the body ("<club> have beaten
/// <opponent> <score> at <stadium>.", "have drawn <score> with", "have lost <score> to"; without "at <stadium>" when the
/// stadium slot is −1).
///
/// The news item: the match record (`read_match_record_from_news`, `BanMatch`), then the club's mark-clear slot (its
/// name as the first team when set: `club_get_national_team_name`, the last two arguments 1, 1 in the headline and 1, 0
/// in the body), the opponent's and the stadium id (`G_STADIUM_TABLE`, 0x4e bytes, its name at +4 and gender at +0x37).
/// The score is the larger goal count first (0x9c116c). The links: the score when the match statistics still match
/// (`Match_Stats::fixture_entry_matches`, 0x7d3), the club by its built name and the opponent by its short name (0x7d6
/// for a first team, 0x7d5 otherwise). Genders sign-extended, twice each, in the original's order.
/// Original: `reserve_result_news_text` (0x7e7280, record_utils.cpp, thiscall, ret 0xc; this is the reserve
/// competition, not read).
pub(crate) unsafe extern "thiscall" fn reserve_result_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u8| exe::newsitem_get_slot(news, k as u32);
    let mut k = 0u8;
    let mut m = BanMatch([0u8; 0x20]);
    m.0[..8].copy_from_slice(&BAN_DEFAULT_DATE);
    exe::read_match_record_from_news(news, &mut k, m.0.as_mut_ptr());
    let club = Club(m.club());
    let (gf, ga) = m.goals();
    let link = |first_team: u32| if first_team != 0 { 0x7d6 } else { 0x7d5 };
    let mut name = [0u8; 0x12c];
    let np = name.as_mut_ptr() as usize;
    let cg = club.short_gender_name() as i8 as i32;
    if full == 0 {
        covered!("rx11b_2 reserve result headline");
        let own = slot(k);
        exe::club_get_national_team_name(club, own as usize, np, 0x12c, 1, 1);
        let template = if gf > ga { 0xa7a49c } else if gf == ga { 0xa7a46c } else { 0xa7a43c }; // "<club> win/draw/lose"
        fmt(NEWS_TEXT_BUFFER, template, cg, cg, np);
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        exe::text_add_link(out, name.as_ptr(), link(own), club);
        return;
    }
    covered!("rx11b_2 reserve result body");
    let (own, other, stadium) = (slot(k), slot(k.wrapping_add(1)), slot(k.wrapping_add(2)));
    let opponent = Club(m.opponent());
    let mut opponent_name = [0u8; 0x12c];
    let op = opponent_name.as_mut_ptr() as usize;
    exe::club_get_national_team_name(club, own as usize, np, 0x12c, 1, 0);
    exe::club_get_national_team_name(opponent, other as usize, op, 0x12c, 1, 0);
    let og = opponent.short_gender_name() as i8 as i32;
    let mut score = [0u8; 0xc];
    let sp = score.as_mut_ptr() as usize;
    fmt(sp, 0x9c116c, gf.max(ga) as i32, gf.min(ga) as i32); // "<more>-<fewer>"
    if stadium != u32::MAX {
        let st = read_usize(G_STADIUM_TABLE).wrapping_add((stadium as usize).wrapping_mul(0x4e));
        let (sg, sn) = (read_i8(st + 0x37) as i32, st + 4); // the stadium's gender and name
        if gf > ga {
            fmt(NEWS_TEXT_BUFFER, 0xa7a7b0, cg, cg, og, og, sg, sg, np, op, sp, sn); // "have beaten .. at"
        } else if gf == ga {
            fmt(NEWS_TEXT_BUFFER, 0xa7a704, cg, cg, og, og, sg, sg, np, sp, op, sn); // "have drawn .. with .. at"
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa7a65c, cg, cg, og, og, sg, sg, np, sp, op, sn); // "have lost .. to .. at"
        }
    } else if gf > ga {
        fmt(NEWS_TEXT_BUFFER, 0xa7a5d8, cg, cg, og, og, np, op, sp); // "have beaten"
    } else {
        let template = if gf == ga { 0xa7a550 } else { 0xa7a4cc }; // "have drawn .. with", "have lost .. to"
        fmt(NEWS_TEXT_BUFFER, template, cg, cg, og, og, np, sp, op);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), m.fixture() as i32, read_i32(m.at(0x11)),
        read_i32(m.at(0x15)), read_i32(m.at(0)), read_i32(m.at(2))) != 0 {
        exe::text_add_link(out, score.as_ptr(), 0x7d3, m.fixture() as usize);
    }
    exe::text_add_link(out, name.as_ptr(), link(own), club);
    exe::text_add_link(out, (opponent.addr() + club::SHORT_NAME) as *const u8, link(other), opponent);
}

/// Comparer for `reserve_comp_add_result`: the news goes to the managers' inboxes, so only the original runs. The plan
/// first: the items the copy would send (the manager's club and the item's type and slots). After the original, each
/// planned item for a human manager (one of the last 16 people) must be among the newest of his inbox ring (News +8:
/// start, next slot; 100 items of 0xdf bytes), with the same type and the same written slots; and the return is 1.
pub(crate) unsafe extern "thiscall" fn compare_reserve_comp_add_result(this: usize, game: usize, unused: u32) -> u32 {
    let mut planned: Vec<(usize, Vec<u8>)> = Vec::new();
    if exe::database_is_national_team(Fixture(game).home_club()) == 0 {
        reserve_result_news(Fixture(game), &mut |news, club| {
            // the type (+0) and the slots the routine writes (the match record and three more, at most 20 slots)
            let bytes = core::slice::from_raw_parts(news as *const u8, news_item::DATA + 4 * 20).to_vec();
            planned.push((club.addr(), bytes));
        });
    }
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_RESERVE_COMP_ADD_RESULT)(this, game, unused);
    let news_obj = read_usize(G_NEWS);
    let mut missing = Vec::new();
    let mut taken: Vec<usize> = Vec::new();
    for (club, bytes) in &planned {
        let manager = Club(*club).manager();
        if manager.is_null() {
            continue;
        }
        let idx = read_i32(manager.addr()).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10);
        if idx < 0 {
            continue; // not a human: nothing delivered
        }
        let e = read_usize(news_obj + news_fields::HUMAN_INBOXES) + idx as usize * 12;
        let (start, next) = (read_i32(e), read_i32(e + 4));
        let found = (1..=planned.len() as i32).any(|back| {
            let mut s = next - back;
            if s < start {
                s += 0x64;
            }
            let item = read_usize(news_obj).wrapping_add((s as usize).wrapping_mul(NEWS_NEWS_RECORD_SIZE));
            let stored = core::slice::from_raw_parts(item as *const u8, bytes.len());
            if !taken.contains(&item) && stored[..4] == bytes[..4] && stored[news_item::DATA..] == bytes[news_item::DATA..] {
                taken.push(item);
                true
            } else {
                false
            }
        });
        if !found {
            missing.push(*club);
        }
    }
    SCOREBOARD.record(r == 1 && missing.is_empty(), || format!("reserve_comp_add_result(fixture {:#x}): return {}, planned items not delivered to the clubs {:x?}",
        game, r, missing));
    r
}

/// Comparer for `reserve_result_news_text`: the original into the caller's Text, the copy into a local one
/// (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_reserve_result_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_RESERVE_RESULT_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| reserve_result_news_text(this, news, full, t),
        || format!("reserve_result_news_text(news {:#x}, full {})", news, full));
}

// ---------- batch 370: the award base class's destructors (award_manager.cpp) ----------

/// The vtable of the award base class `AWARD` (slot 0 its scalar deleting destructor 0x412ed0).
pub(crate) const AWARD_VTABLE: usize = 0x967864;

/// Destroys an award base object: puts back the base class's vtable (`AWARD_VTABLE`); nothing else to free.
///
/// `AWARD::~AWARD()`: the tail of the derived award classes' destructors (WorldCupAwards' and others call or jump to
/// it).
/// Original: `AWARD::~AWARD` (0x412ef0, award_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn award_destruct(this: usize) {
    covered!("rxf_3 award destructor");
    write_usize(this, AWARD_VTABLE);
}

/// Comparer for `award_destruct`: side by side over the object's vtable dword.
pub(crate) unsafe extern "thiscall" fn compare_award_destruct(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_AWARD_DESTRUCT);
    let (_, _, equal, a, b) = crate::comparison::side_by_side(&[(this, 4)], || o(this), || award_destruct(this));
    SCOREBOARD.record(equal, || format!("award_destruct {:?}", first_differences(&a, &b)));
}

/// The scalar deleting destructor of the award base class: the base destructor (the vtable put back) and, with bit 0
/// of `flags`, `operator delete` on the object. Returns the object.
///
/// `AWARD::scalar deleting destructor(flags)`: slot 0 of `AWARD_VTABLE`; only an object whose dynamic class is the base
/// `AWARD` reaches it (every derived class has its own), so it does not run in the careers.
/// Original: `AWARD::scalar_deleting_destructor` (0x412ed0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_scalar_destruct(this: usize, flags: u32) -> usize {
    covered!("rxf_3 award scalar destructor");
    write_usize(this, AWARD_VTABLE);
    if flags & 1 != 0 {
        exe::crt_operator_delete(this);
    }
    this
}

/// Comparer for `award_scalar_destruct`: with the delete bit it frees the object, so only the original runs; without
/// it, side by side over the vtable dword.
pub(crate) unsafe extern "thiscall" fn compare_award_scalar_destruct(this: usize, flags: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_AWARD_SCALAR_DESTRUCT);
    if flags & 1 != 0 {
        return o(this, flags);
    }
    let (r, v, equal, a, b) = crate::comparison::side_by_side(&[(this, 4)], || o(this, flags), || award_scalar_destruct(this, flags));
    SCOREBOARD.record(equal && r == v, || format!("award_scalar_destruct {:?}", first_differences(&a, &b)));
    r
}

// ---------- batch 370: the award shortlist news text (award_manager.cpp) ----------

/// The award shortlist news' texts: the headline "<award> shortlist decided", the body "You have been invited to vote
/// in this year's <award> award.", and the vote line "You voted for <club> <player>." (or without a club).
pub(crate) const SHORTLIST_DECIDED: usize = 0x987f64;
pub(crate) const SHORTLIST_VOTE_INVITE: usize = 0x987ef4;
pub(crate) const SHORTLIST_VOTED_WITH_CLUB: usize = 0x987e94;
pub(crate) const SHORTLIST_VOTED: usize = 0x987e5c;

/// The year award's shortlist (+0x1f) [inference: read only here and by the shortlist news].
pub(crate) const YEAR_AWARD_SHORTLIST: usize = 0x1f;

/// Writes the headline or the body of an award shortlist news item, and the human's vote when he has cast one.
///
/// `AWARD_MANAGER::write_shortlist_news(news, out, body)`. Slots: 0 the nation awards, 1 the award, 2/3 the
/// announcement day and year, 4 whether the vote is already in the item, 5 the voted club (-1 none), 6 the voted person,
/// 7..9 his name ids. The award is [[`NATION_AWARDS`][slot 0] + 4][slot 1] and its competition record is at +5.
/// The headline (`body` 0): "<award> shortlist decided" with the competition's short name; the body: "You have been
/// invited to vote in this year's <award> award." with its full name; either goes into the shared buffer `JOB_TEXT` and
/// becomes the text (`Text::set_string`).
/// Slot 4 at 0: when the award has a shortlist (`YEAR_AWARD_SHORTLIST`) announced on the item's date (slots 2/3 as a
/// date against `award_shortlist_fields::DATE`) and the screen slot's manager (`G_SCREEN_RECORDS_MANAGER`) has voted in
/// it (`AWARD_SHORTLIST::get_vote_status` ≥ 0), the vote is written into the stored item for him
/// (`News::set_item_slot` with the item's id: 4 = 1, 5 the entry's club, 6..9 the person's reference by
/// `fill_staff_name_ref`: id, then the three name ids) and used below; otherwise the award's two links (short name
/// and name, link 0x7d4 to the competition) end the text. Slot 4 set: the vote comes from slots 5..9.
/// With a vote, only the body goes on: the person's name (`database_format_name_from_ids`, 300 bytes, style 1), the
/// line "You voted for <club> <player>." (the club's short name) or "You voted for <player>." appended
/// (`Text::append_string`), the person's link (0x7d7) when the names still match him (`database_staff_matches_names`)
/// and the club's link (0x7d5). The headline with a vote has no links.
/// Original: `AWARD_MANAGER::write_shortlist_news` (0x414420, award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_shortlist_news(this: usize, news: usize, out: usize, body: u32) {
    let fmt = news_text_format();
    let s: [u32; 5] = core::array::from_fn(|k| exe::newsitem_get_slot(news, k as u32));
    let awards = read_usize(read_usize(this + award_manager_consts::NATION_AWARDS) + 4 * s[0] as usize);
    let award = read_usize(read_usize(awards + 4) + 4 * s[1] as usize);
    let comp = read_usize(award + 5);
    if body == 0 {
        let g = read_i8(comp + competition::SHORT_GENDER_NAME) as i32;
        fmt(JOB_TEXT, SHORTLIST_DECIDED, g, g, comp + competition::SHORT_NAME);
    } else {
        let g = read_i8(comp + competition::GENDER_NAME) as i32;
        fmt(JOB_TEXT, SHORTLIST_VOTE_INVITE, g, g, comp + competition::NAME);
    }
    exe::text_set_string(out, JOB_TEXT as *const u8);
    // the vote: (club id, person id, the three name ids)
    let vote = if s[4] != 0 {
        let v: [u32; 5] = core::array::from_fn(|k| exe::newsitem_get_slot(news, 5 + k as u32));
        Some((v[0], v[1], [v[2], v[3], v[4]]))
    } else {
        shortlist_vote_into_news(news, read_usize(award + YEAR_AWARD_SHORTLIST), s[2], s[3])
    };
    let Some((club, person, names)) = vote else {
        covered!("rxf_4 shortlist news without a vote");
        exe::text_add_link(out, (comp + competition::SHORT_NAME) as *const u8, 0x7d4, comp);
        exe::text_add_link(out, (comp + competition::NAME) as *const u8, 0x7d4, comp);
        return;
    };
    if body == 0 {
        return;
    }
    covered!("rxf_4 shortlist news with the vote");
    let mut name = [0u8; 0x12c];
    exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x12c, 1, person);
    let c = club_at(club as i32 as isize);
    if club as i32 != -1 {
        let g = read_i8(c.addr() + club::SHORT_GENDER_NAME) as i32;
        fmt(JOB_TEXT, SHORTLIST_VOTED_WITH_CLUB, g, g, 0x64, c.addr() + club::SHORT_NAME, name.as_ptr()); // rxf_4: the vote line
    } else {
        fmt(JOB_TEXT, SHORTLIST_VOTED, name.as_ptr());
    }
    exe::text_append_string(out, JOB_TEXT);
    let p = staff_at(person as i32 as isize);
    if exe::database_staff_matches_names(p, names[0], names[1], names[2], 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7d7, p);
    }
    if club as i32 != -1 {
        exe::text_add_link(out, (c.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c);
    }
}

/// The screen slot manager's vote in an award's shortlist, written into his stored copy of the news item: with a
/// shortlist announced on the item's day and year and a vote cast (`AWARD_SHORTLIST::get_vote_status` ≥ 0), the voted
/// entry's club and person (`fill_staff_name_ref`: name ids, then the id) go into slots 4..9 of the stored item
/// (`News::set_item_slot`: 4 = 1, 5 the club, 6 the id, 7..9 the names) and come back as (club, id, names); otherwise
/// None.
pub(crate) unsafe fn shortlist_vote_into_news(news: usize, shortlist: usize, day: u32, year: u32) -> Option<(u32, u32, [u32; 3])> {
    if shortlist == 0 {
        return None;
    }
    let mut d = [0u16; 4];
    exe::new_date(d.as_mut_ptr() as usize, day, year);
    if d[1] != read_u16(shortlist + award_shortlist_fields::DATE + 2) || d[0] != read_u16(shortlist + award_shortlist_fields::DATE) {
        return None;
    }
    let slot_manager = || read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize as usize);
    let k = exe::award_shortlist_get_vote_status(shortlist, slot_manager()) as i16;
    if k < 0 {
        return None;
    }
    let entry = read_usize(shortlist + award_shortlist_fields::ENTRIES) + k as usize * award_shortlist_fields::ENTRY_SIZE;
    let club = read_u32(entry + award_shortlist_fields::ENTRY_CLUB_ID);
    let mut r = [0u32; 4]; // the name reference: the three name ids, then the id
    exe::fill_staff_name_ref(staff_at(read_i32(entry) as isize), r.as_mut_ptr() as usize);
    let manager = slot_manager();
    let id = read_u32(news + news_item::ID);
    for (slot, value) in [(4, 1), (5, club), (6, r[3]), (7, r[0]), (8, r[1]), (9, r[2])] {
        exe::news_set_item_slot(read_usize(G_NEWS), manager, id as usize, slot, value, 0);
    }
    Some((club, r[3], [r[0], r[1], r[2]]))
}

/// Comparer for `write_shortlist_news`: side by side into two Texts (`compare_text_writer`). The vote written into the
/// stored item is the same both times.
pub(crate) unsafe extern "thiscall" fn compare_write_shortlist_news(this: usize, news: usize, out: usize, body: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_WRITE_SHORTLIST_NEWS);
    compare_text_writer(out, || o(this, news, out, body), |t| write_shortlist_news(this, news, t, body),
        || format!("write_shortlist_news(news {:#x}, body {})", news, body));
}

// --- r7_07_1: the player_setup.cfg lines applied on game creation (player_regen.cpp, 0x7a30c0 and 0x7a3a10) ---

/// TRANSFER_MANAGER's future transfer from the player_setup.cfg (0x8bf060, transfer_manager.cpp, no name in the map):
/// thiscall(person, club, date, fee, wages, contract years) ret 0x18.
const FN_TRANSFER_MANAGER_ADD_CONFIG_FUTURE_TRANSFER: usize = 0x8bf060;
/// The shared text buffer the player_setup.cfg error boxes are formatted into.
const PLAYER_SETUP_TEXT: usize = 0xde1f64;
const PLAYER_SETUP_ERROR_TITLE: usize = 0x9870e0; // "Error"
const PLAYER_SETUP_NO_CLUB: usize = 0xa6bf94; // "None"
const PLAYER_SETUP_FILE: usize = 0xa6b2e4; // "player_setup.cfg"
const PLAYER_SETUP_DATA_DIR: usize = 0x9b5348; // "CM3_DATA"
const PLAYER_SETUP_READ_MODE: usize = 0x9899fc; // "r"
const PLAYER_SETUP_PERMANENT: usize = 0xa6bd14; // "PERMANENT_"
const PLAYER_SETUP_FUTURE_PERMANENT: usize = 0xa6bd00; // "FUTURE_PERMANENT_"
const PLAYER_SETUP_UNKNOWN_TYPE: usize = 0xa6b848; // "Player config - unknown type"
/// sscanf formats.
const SCAN_DATE: usize = 0xa6bf0c; // "%hd %hd %hd"
const SCAN_SHORT: usize = 0xa6bc70; // "%hd"
const SCAN_INT: usize = 0x98806c; // "%d"
const SCAN_FUTURE_TRANSFER: usize = 0xa6b9cc; // "%hd %hd %hd %ld %ld %hd"
const SCAN_LOAN: usize = 0xa6b89c; // "%hd %hd %hd %hd %hd %hd"

/// The "found at club" / "not found" error formats of one line type ('%s' first, last, common names and the club).
#[derive(Clone, Copy)]
struct SetupNames {
    found: usize,
    missing: usize,
}
const NAMES_INJURY: SetupNames = SetupNames { found: 0xa6bf54, missing: 0xa6bf18 }; // also AWOL and the drug bans
const NAMES_MISCONDUCT: SetupNames = SetupNames { found: 0xa6be60, missing: 0xa6be20 };
const NAMES_FALSE_PASSPORT: SetupNames = SetupNames { found: 0xa6bda0, missing: 0xa6bd5c };
const NAMES_MANAGER_CONF: SetupNames = SetupNames { found: 0xa6bcb8, missing: 0xa6bc74 };
const NAMES_RETIREMENT: SetupNames = SetupNames { found: 0xa6bbc0, missing: 0xa6bb80 };
const NAMES_INT_RETIREMENT: SetupNames = SetupNames { found: 0xa6bb38, missing: 0xa6baf4 };
const NAMES_FUTURE_TRANSFER: SetupNames = SetupNames { found: 0xa6baac, missing: 0xa6ba68 };
const NAMES_LOAN: SetupNames = SetupNames { found: 0xa6b914, missing: 0xa6b8dc };
/// The "invalid parameters\n%s" formats (the rest of the line after the type).
const BAD_RETIREMENT: usize = 0xa6bed4; // also the drug and false passport bans' count error
const BAD_BAN: usize = 0xa6bea4;
const BAD_MISCONDUCT: usize = 0xa6bde8;
const BAD_FALSE_PASSPORT: usize = 0xa6bd20;
const BAD_MANAGER_CONF: usize = 0xa6bc38;
const BAD_FUTURE_TRANSFER_COUNT: usize = 0xa6b990;
const BAD_FUTURE_TRANSFER_YEAR: usize = 0xa6b954;
const BAD_LOAN: usize = 0xa6b868; // also the retirement's date error
/// The "'%s' not found" formats of the club name.
const CLUB_MISSING_MANAGER_CONF: usize = 0xa6bc04;
const CLUB_MISSING_FUTURE_TRANSFER: usize = 0xa6b9e4;
const CLUB_MISSING_LOAN: usize = 0xa6b8b4;
const NOT_A_PLAYER_FUTURE_TRANSFER: usize = 0xa6ba1c;

/// The quoted fields of one player_setup.cfg line, read by `player_setup_read_quoted_token`.
struct SetupTokens {
    kind: [u8; 0x100],
    first: [u8; 0x100],
    common: [u8; 0x100],
    last: [u8; 0x100],
    club: [u8; 0x100],
    extra: [u8; 0x100],
    /// The line after the type token (what the "invalid parameters" boxes print).
    rest: usize,
}

impl SetupTokens {
    fn new() -> Self {
        SetupTokens { kind: [0; 0x100], first: [0; 0x100], common: [0; 0x100], last: [0; 0x100], club: [0; 0x100], extra: [0; 0x100], rest: 0 }
    }
    fn first(&self) -> usize {
        self.first.as_ptr() as usize
    }
    fn common(&self) -> usize {
        self.common.as_ptr() as usize
    }
    fn last(&self) -> usize {
        self.last.as_ptr() as usize
    }
    fn club(&self) -> usize {
        self.club.as_ptr() as usize
    }
    /// The person of the line by the three names in the named club (`player_setup_find_staff`).
    unsafe fn person(&self, in_squad: u32) -> Staff {
        Staff(player_setup_find_staff(self.first(), self.common(), self.last(), self.club(), in_squad))
    }
}

/// A date of the file (day, month 0..11, year).
#[derive(Clone, Copy, PartialEq, Debug)]
struct SetupDate {
    day: i16,
    month: i16,
    year: i16,
}

impl SetupDate {
    fn valid_day_month(self) -> bool {
        (1..=31).contains(&self.day) && (0..=11).contains(&self.month)
    }
    /// `Date::Date(day, month, year, -1)`.
    unsafe fn date(self) -> [u16; 4] {
        let mut d = [0u16; 4];
        exe::date_date_549f70(&mut d, self.day as i32 as u32, self.month as i32 as u32, self.year as i32 as u32, u32::MAX);
        d
    }
}

/// What one line asks for, decided before anything is changed.
enum SetupAction {
    Nothing,
    /// An error box: the format and up to four '%s' arguments.
    Report(usize, [usize; 4]),
    Absence(Staff),
    SetFlag(usize),
    MarkAllRegen,
    Ban { person: Staff, reason: u8, until: SetupDate },
    Injury { person: Staff, kind: u8, days: i32, future: u32 },
    BoardRatings { club: Club, value: i16 },
    Retirement { person: Staff, when: SetupDate },
    IntRetirement(Staff),
    FutureTransfer { person: Staff, club: Club, when: SetupDate, fee: i32, wages: i32, years: i16 },
    Loan { person: Staff, club: Club, start: SetupDate, end: SetupDate },
}

/// Two-digit years: below 10 is 20xx, below 100 is 19xx.
fn setup_year(y: i16) -> i16 {
    if y < 10 {
        y.wrapping_add(2000)
    } else if y < 100 {
        y.wrapping_add(1900)
    } else {
        y
    }
}

/// The club whose English name matches (51 characters), or 0.
unsafe fn club_by_english_name(name: usize) -> usize {
    for k in 0..read_i32(G_CLUB_COUNT).max(0) {
        let c = club_at(k as isize);
        if strncmp(exe::club_get_english_name(c.addr()), name, 0x33) == 0 {
            return c.addr();
        }
    }
    0
}

/// An "invalid parameters" box with the rest of the line, only when reporting.
fn setup_bad(report: u32, format: usize, rest: usize) -> SetupAction {
    if report == 0 {
        return SetupAction::Nothing;
    }
    SetupAction::Report(format, [rest, 0, 0, 0])
}

/// The person of the line was not found: when reporting, looks for the names in every club and boxes where they are
/// ("found at club", the club or "None") or that they are nowhere.
unsafe fn setup_missing_person(t: &SetupTokens, report: u32, in_squad: u32, names: SetupNames) -> SetupAction {
    if report == 0 {
        return SetupAction::Nothing;
    }
    let p = Staff(player_setup_find_staff(t.first(), t.common(), t.last(), 0, in_squad));
    if p.is_null() {
        return SetupAction::Report(names.missing, [t.first(), t.last(), t.common(), t.club()]);
    }
    let club = p.club_job();
    let where_ = if club.is_null() { PLAYER_SETUP_NO_CLUB } else { club.addr() + club::NAME };
    SetupAction::Report(names.found, [t.first(), t.last(), t.common(), where_])
}

/// DRUGS/NANDROLONE (reason 5), MISCONDUCT (3) and FALSE_PASSPORT (6): a ban by days until the date (day month year)
/// after the names. The year (two digits: 20xx or 19xx, applied twice) up to 2010 and not before the current year.
/// Applied in report mode too.
unsafe fn decode_setup_ban(t: &SetupTokens, tail: usize, report: u32, reason: u8, names: SetupNames, bad_count: usize, bad_date: usize) -> SetupAction {
    let person = t.person(1);
    if person.is_null() {
        return setup_missing_person(t, report, 1, names);
    }
    let scan: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let (mut day, mut month, mut year) = (0i16, 0i16, 0i16);
    if scan(tail, SCAN_DATE, &mut day as *mut i16, &mut month as *mut i16, &mut year as *mut i16) != 3 {
        return setup_bad(report, bad_count, t.rest);
    }
    let until = SetupDate { day, month: month.wrapping_sub(1), year: setup_year(setup_year(year)) };
    if !until.valid_day_month() || until.year > 2010 || (until.year as i32) < read_u16(G_CURRENT_DATE + 2) as i32 {
        return setup_bad(report, bad_date, t.rest);
    }
    if read_usize(G_DISCIPLINE) == 0 {
        return SetupAction::Nothing;
    }
    covered!("r7_07_1 ban");
    SetupAction::Ban { person, reason, until }
}

/// INJURY: the injury by name (`player_setup_injury_from_name`); "PERMANENT_<name> n" (and "FUTURE_PERMANENT_<name>
/// n", only as a recurrence) with the number after it. Only on players, never in report mode.
unsafe fn decode_setup_injury(t: &mut SetupTokens, tail: usize, report: u32) -> SetupAction {
    let person = t.person(1);
    if person.is_null() {
        return setup_missing_person(t, report, 1, NAMES_INJURY);
    }
    let name = t.extra.as_mut_ptr() as usize;
    let after = player_setup_read_quoted_token(tail, name);
    if report != 0 || person.player().is_null() {
        return SetupAction::Nothing;
    }
    covered!("r7_07_1 injury");
    let scan: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let mut days = 0i32; // the original leaves it unset when sscanf meets the end of the line (-1)
    if exe::crt_strstr(name, PLAYER_SETUP_PERMANENT) != 0 && scan(after, SCAN_INT, &mut days as *mut i32) != 0 {
        let (skip, future) = if exe::crt_strstr(name, PLAYER_SETUP_FUTURE_PERMANENT) != 0 { (0x11, 1) } else { (0xa, 0) };
        let kind = player_setup_injury_from_name(name + skip) as u8;
        return SetupAction::Injury { person, kind, days, future };
    }
    SetupAction::Injury { person, kind: player_setup_injury_from_name(name) as u8, days: 0, future: 0 }
}

/// MANAGER_CONF: the board's four ratings of the club ("%hd") when the person found (squad not searched) is its manager.
unsafe fn decode_setup_manager_conf(t: &SetupTokens, tail: usize, report: u32) -> SetupAction {
    let person = t.person(0);
    if person.is_null() {
        return setup_missing_person(t, report, 0, NAMES_MANAGER_CONF);
    }
    let scan: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let mut value = 0i16;
    if scan(tail, SCAN_SHORT, &mut value as *mut i16) == 0 {
        return setup_bad(report, BAD_MANAGER_CONF, t.rest);
    }
    let club = Club(club_by_english_name(t.club()));
    if club.is_null() {
        return if report == 0 { SetupAction::Nothing } else { SetupAction::Report(CLUB_MISSING_MANAGER_CONF, [t.club(), 0, 0, 0]) };
    }
    if report != 0 || read_usize(club.addr() + club::MANAGER) != person.addr() {
        return SetupAction::Nothing;
    }
    SetupAction::BoardRatings { club, value }
}

/// RETIREMENT: the retirement announced today for the date (1980 to 2010) after the names.
unsafe fn decode_setup_retirement(t: &SetupTokens, tail: usize, report: u32) -> SetupAction {
    let person = t.person(1);
    if person.is_null() {
        return setup_missing_person(t, report, 1, NAMES_RETIREMENT);
    }
    let scan: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let (mut day, mut month, mut year) = (0i16, 0i16, 0i16);
    if scan(tail, SCAN_DATE, &mut day as *mut i16, &mut month as *mut i16, &mut year as *mut i16) != 3 {
        return setup_bad(report, BAD_RETIREMENT, t.rest);
    }
    let when = SetupDate { day, month: month.wrapping_sub(1), year: setup_year(setup_year(year)) };
    if !when.valid_day_month() || !(1980..=2010).contains(&when.year) {
        return setup_bad(report, BAD_LOAN, t.rest);
    }
    if report != 0 || read_usize(G_PLAYER_REGEN) == 0 {
        return SetupAction::Nothing;
    }
    SetupAction::Retirement { person, when }
}

/// FUTURE_TRANSFER: "club" day month year fee wages years (contract up to 10 years, year 1980 to 2010), on players.
unsafe fn decode_setup_future_transfer(t: &mut SetupTokens, tail: usize, report: u32) -> SetupAction {
    let person = t.person(1);
    if person.is_null() {
        return setup_missing_person(t, report, 1, NAMES_FUTURE_TRANSFER);
    }
    if person.player().is_null() {
        return if report == 0 { SetupAction::Nothing } else { SetupAction::Report(NOT_A_PLAYER_FUTURE_TRANSFER, [t.first(), t.last(), t.common(), t.club()]) };
    }
    let after = player_setup_read_quoted_token(tail, t.club()); // the buying club replaces the club name
    let club = Club(club_by_english_name(t.club()));
    if club.is_null() {
        return if report == 0 { SetupAction::Nothing } else { SetupAction::Report(CLUB_MISSING_FUTURE_TRANSFER, [t.club(), 0, 0, 0]) };
    }
    let scan: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let (mut day, mut month, mut year, mut fee, mut wages, mut years) = (0i16, 0i16, 0i16, 0i32, 0i32, 0i16);
    let n = scan(after, SCAN_FUTURE_TRANSFER, &mut day as *mut i16, &mut month as *mut i16, &mut year as *mut i16, &mut fee as *mut i32,
        &mut wages as *mut i32, &mut years as *mut i16);
    let when = SetupDate { day, month: month.wrapping_sub(1), year: setup_year(year) };
    if n != 6 || !when.valid_day_month() || years > 10 {
        return setup_bad(report, BAD_FUTURE_TRANSFER_COUNT, t.rest);
    }
    if !(1980..=2010).contains(&when.year) {
        return setup_bad(report, BAD_FUTURE_TRANSFER_YEAR, t.rest);
    }
    if report != 0 {
        return SetupAction::Nothing;
    }
    SetupAction::FutureTransfer { person, club, when, fee, wages, years }
}

/// LOAN: "club" and the start and end dates (years 1980 to 2010).
unsafe fn decode_setup_loan(t: &mut SetupTokens, tail: usize, report: u32) -> SetupAction {
    let person = t.person(1);
    if person.is_null() {
        return setup_missing_person(t, report, 1, NAMES_LOAN);
    }
    let after = player_setup_read_quoted_token(tail, t.club()); // the loan club replaces the club name
    let club = Club(club_by_english_name(t.club()));
    if club.is_null() {
        return if report == 0 { SetupAction::Nothing } else { SetupAction::Report(CLUB_MISSING_LOAN, [t.club(), 0, 0, 0]) };
    }
    let scan: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let mut v = [0i16; 6]; // day, month, year of the start, then of the end
    let p = v.as_mut_ptr();
    if scan(after, SCAN_LOAN, p, p.add(1), p.add(2), p.add(3), p.add(4), p.add(5)) != 6 {
        return setup_bad(report, BAD_LOAN, t.rest);
    }
    let start = SetupDate { day: v[0], month: v[1].wrapping_sub(1), year: setup_year(v[2]) };
    let end = SetupDate { day: v[3], month: v[4].wrapping_sub(1), year: setup_year(v[5]) };
    if !start.valid_day_month() || !(1980..=2010).contains(&start.year) || !end.valid_day_month() || !(1980..=2010).contains(&end.year) {
        return setup_bad(report, BAD_LOAN, t.rest);
    }
    if report != 0 {
        return SetupAction::Nothing;
    }
    covered!("r7_07_1 loan");
    SetupAction::Loan { person, club, start, end }
}

/// Reads the fields of one line and decides what it asks for: the type (`player_setup_type_from_name`), skipped when
/// outside the mask unless reporting, then the names and the type's own fields.
unsafe fn decode_player_setup_line(line: usize, mask: u32, report: u32, t: &mut SetupTokens) -> SetupAction {
    t.rest = player_setup_read_quoted_token(line, t.kind.as_mut_ptr() as usize);
    let kind = player_setup_type_from_name(t.kind.as_ptr() as usize);
    if kind & mask == 0 && report == 0 {
        return SetupAction::Nothing;
    }
    let p = player_setup_read_quoted_token(t.rest, t.first());
    let p = player_setup_read_quoted_token(p, t.common());
    let p = player_setup_read_quoted_token(p, t.last());
    let tail = player_setup_read_quoted_token(p, t.club());
    match kind {
        0x40 => {
            // AWOL, applied in report mode too; its error boxes are the INJURY ones
            let person = t.person(1);
            if person.is_null() {
                return setup_missing_person(t, report, 1, NAMES_INJURY);
            }
            if read_usize(G_AWOL) == 0 { SetupAction::Nothing } else { SetupAction::Absence(person) }
        }
        0x2000 => SetupAction::SetFlag(TACTICS_PRESETS_ON),
        0x20 => {
            if read_usize(G_STAFF_STATE_TABLE) == 0 { SetupAction::Nothing } else { SetupAction::MarkAllRegen }
        }
        0x400 => SetupAction::SetFlag(G_PLAYER_SETUP_COLOURBLIND_FLAG),
        0x100 => decode_setup_ban(t, tail, report, 5, NAMES_INJURY, BAD_RETIREMENT, BAD_BAN),
        0x1000 => decode_setup_ban(t, tail, report, 3, NAMES_MISCONDUCT, BAD_MISCONDUCT, BAD_MISCONDUCT),
        0x800 => decode_setup_ban(t, tail, report, 6, NAMES_FALSE_PASSPORT, BAD_RETIREMENT, BAD_FALSE_PASSPORT),
        0x80 => SetupAction::SetFlag(G_PLAYER_SETUP_GERMAN_FLAG),
        1 => decode_setup_injury(t, tail, report),
        2 => decode_setup_manager_conf(t, tail, report),
        0x200 => decode_setup_retirement(t, tail, report),
        4 => {
            let person = t.person(1);
            if person.is_null() {
                return setup_missing_person(t, report, 1, NAMES_INT_RETIREMENT);
            }
            if report != 0 { SetupAction::Nothing } else { SetupAction::IntRetirement(person) }
        }
        8 => decode_setup_future_transfer(t, tail, report),
        0x10 => decode_setup_loan(t, tail, report),
        _ => SetupAction::Report(PLAYER_SETUP_UNKNOWN_TYPE, [0; 4]),
    }
}

/// The ban record of a player_setup.cfg ban: by days (matches 0xff) from today until the date, the reason, only the
/// fourth rule (0, FIFA), flags | 6 (the other flag bits are the stack's in the original; `BanRecord::operator=` copies
/// only bits 0..2 and `add_ban` sets bit 0).
unsafe fn setup_ban_record(reason: u8, until: SetupDate) -> [u8; 0x14] {
    let mut ban = [0u8; 0x14];
    let b = ban.as_mut_ptr() as usize;
    exe::date_date_54a110(b + ban_record::START_DATE);
    let mut end = until.date();
    write_u8(b + ban_record::MATCHES, 0xff);
    write_u16(b + ban_record::DAYS, exe::date_days_since(end.as_ptr() as usize, read_u32(G_CURRENT_DATE), read_u32(G_CURRENT_DATE + 4)) as u16);
    write_u8(b + ban_record::MATCHES_SERVED, 0);
    exe::date_operator_3d(b + ban_record::START_DATE, end.as_mut_ptr() as usize, G_CURRENT_DATE);
    write_u8(b + ban_record::REASON, reason);
    write_u16(b + ban_record::REASON_AMOUNT, 0);
    for (k, rule) in [0xffu8, 0xff, 0xff, 0].into_iter().enumerate() {
        write_u8(b + ban_record::RULES + k, rule); // r7_07_1: the FIFA rule only
    }
    write_u8(b + ban_record::FLAGS, read_u8(b + ban_record::FLAGS) | 6);
    ban
}

/// The pending retirement of a RETIREMENT line: announced today (`retirement_entry::ANNOUNCED` 1), retiring on the
/// date, reason 0x20, with the person's club id (-1 without a club).
unsafe fn setup_retirement_record(person: Staff, when: SetupDate) -> [u8; retirement_entry::SIZE] {
    let mut r = [0u8; retirement_entry::SIZE];
    let a = r.as_mut_ptr() as usize;
    exe::date_date_54a110(a + retirement_entry::ANNOUNCE_DATE);
    exe::date_date_54a110(a + retirement_entry::RETIRE_DATE);
    let mut scratch = [0u16; 4];
    exe::date_operator_3d(a + retirement_entry::ANNOUNCE_DATE, scratch.as_mut_ptr() as usize, G_CURRENT_DATE);
    write_u8(a + retirement_entry::ANNOUNCED, 1);
    let date = when.date();
    let club = person.club_job();
    write_u32(a + retirement_entry::CLUB_ID, if club.is_null() { u32::MAX } else { read_u32(club.addr()) });
    write_u32(a, read_u32(person.addr()));
    exe::date_operator_3d(a + retirement_entry::RETIRE_DATE, scratch.as_mut_ptr() as usize, date.as_ptr() as usize);
    write_u8(a + retirement_entry::REASON, 0x20);
    r
}

/// Carries out what a line asked for.
unsafe fn apply_player_setup_action(action: &SetupAction) {
    match *action {
        SetupAction::Nothing => {}
        SetupAction::Report(format, a) => {
            let crt_format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
            crt_format(PLAYER_SETUP_TEXT, format, a[0], a[1], a[2], a[3]);
            exe::gui_show_message_box(PLAYER_SETUP_ERROR_TITLE, PLAYER_SETUP_TEXT, 0);
        }
        SetupAction::Absence(person) => awol_start_absence(read_usize(G_AWOL), person.addr(), 0, 0),
        SetupAction::SetFlag(flag) => write_u8(flag, 1),
        SetupAction::MarkAllRegen => {
            covered!("r7_07_1 mark every person");
            let mut i = 0;
            while i < read_i32(G_STAFF_COUNT) {
                let f = read_usize(G_STAFF_STATE_TABLE) + i as usize * staff_state::SIZE + staff_state::STATUS_FLAGS;
                write_u8(f, read_u8(f) | staff_state_status_flags::REGEN_MARK);
                i += 1;
            }
        }
        SetupAction::Ban { person, reason, until } => {
            let mut ban = setup_ban_record(reason, until);
            add_ban(read_usize(G_DISCIPLINE), read_u32(person.addr()), ban.as_mut_ptr() as usize);
        }
        SetupAction::Injury { person, kind, days, future } => {
            add_injury(read_usize(G_INJURY), kind as u32, 0, person.addr(), 0, 1, u32::MAX, days as u32, future);
        }
        SetupAction::BoardRatings { club, value } => set_board_ratings(read_usize(G_MANAGER_MANAGER), club.addr(), value as i32 as u32),
        SetupAction::Retirement { person, when } => {
            let mut r = setup_retirement_record(person, when);
            add_retirement(read_usize(G_PLAYER_REGEN), r.as_mut_ptr() as usize);
            let f = retirement_flags_byte(read_u32(person.addr()) as i32);
            *f = *f & !staff_state_status_flags::RETIRED | staff_state_status_flags::RETIREMENT_ANNOUNCED;
        }
        SetupAction::IntRetirement(person) => {
            staff_add_disliked_club(person.addr(), main_national_team(person.nation().addr()), 1);
        }
        SetupAction::FutureTransfer { person, club, when, fee, wages, years } => {
            let mut date = when.date();
            let add: unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, u32) = core::mem::transmute(FN_TRANSFER_MANAGER_ADD_CONFIG_FUTURE_TRANSFER);
            add(read_usize(G_TRANSFER_MANAGER), person.addr(), club.addr(), date.as_mut_ptr() as usize, fee, wages, years as i32 as u32);
        }
        SetupAction::Loan { person, club, start, end } => {
            let (mut s, mut e) = (start.date(), end.date());
            add_config_loan(read_usize(G_TRANSFER_MANAGER), person.addr(), club.addr(), s.as_mut_ptr() as usize, e.as_mut_ptr() as usize);
        }
    }
}

/// Reads the next line of the player_setup.cfg (`exe::utils_read_config_line`, comments skipped) into `line` and
/// applies it; returns 0 at the end of the file, otherwise 1.
///
/// `player_setup_apply_line(file, line, mask, report)`: the line's type (`player_setup_type_from_name`) is applied when
/// it is in the mask, or always when reporting. The names (first, common, last, club; `player_setup_find_staff`, in the
/// club's squad and manager except MANAGER_CONF, which skips the squad) pick the person; not found, only when
/// reporting, an "Error" box saying in which club the names are or that they are nowhere. By type:
/// - AWOL (0x40): the person goes absent (`awol_start_absence`, with the AWOL object), in report mode too;
/// - PRESET_TACTICS (0x2000), COLOURBLIND (0x400), GERMAN (0x80): their flag is raised (0xb7434a, 0xb74349, 0xb74348);
/// - ARSE (0x20): every person gets the regen mark (`staff_state_status_flags::REGEN_MARK`);
/// - DRUGS and NANDROLONE (0x100), MISCONDUCT (0x1000), FALSE_PASSPORT (0x800): a ban by days until the date (reason
///   5, 3, 6; `add_ban` with the FIFA rule), year up to 2010 and not before the current one, in report mode too;
/// - INJURY (1), only for players outside report mode: the injury by name (`player_setup_injury_from_name`), or
///   "PERMANENT_<name> n" with n, or "FUTURE_PERMANENT_<name> n" as a recurrence only (`add_injury`);
/// - MANAGER_CONF (2): the four board ratings ("%hd", `set_board_ratings`) of the club when the person is its manager;
/// - RETIREMENT (0x200): a pending retirement on the date (`add_retirement`, reason 0x20, announced today) and the
///   person's retirement state "announced";
/// - INT_RETIREMENT (4): the person's national side among his disliked clubs (`staff_add_disliked_club`, forced);
/// - FUTURE_TRANSFER (8), players only: the transfer to the club on the date for the fee, wages and years (0x8bf060);
/// - LOAN (0x10): the loan to the club between the two dates (`add_config_loan`);
/// - any other type: the "Player config - unknown type" box.
/// Dates are "day month year" with a two-digit year read as 20xx below 10 and 19xx below 100 (twice for the bans and
/// the retirement), months from 1.
/// Defects of the original: AWOL and the drug bans box with the CFG_INJURY texts, the drug and false passport bans'
/// count error with the CFG_RETIREMENT one and the retirement's date error with the CFG_LOAN one; a sscanf that meets
/// the end of the line (-1) passes as read, leaving the stack's values (MANAGER_CONF, the PERMANENT_ number); the
/// ban's flag bits 3..7 and the injury type's upper bytes are the stack's.
/// Original: `player_setup_apply_line` (0x7a3a10, player_regen.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_setup_apply_line(file: usize, line: usize, mask: u32, report: u32) -> u8 {
    if exe::utils_read_config_line(file, line as *mut u8) == 0 {
        return 0;
    }
    let mut t = SetupTokens::new();
    let action = decode_player_setup_line(line, mask, report, &mut t);
    apply_player_setup_action(&action);
    1
}

/// Applies every line of CM3_DATA\player_setup.cfg whose type is in the mask (`player_setup_apply_line`), until the
/// end of the file; without the file, nothing.
/// Original: `player_setup_cfg_load` (0x7a30c0, player_regen.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_setup_cfg_load(mask: u32, report: u32) {
    let file = exe::crt_fopen(exe::utils_build_file_path(PLAYER_SETUP_DATA_DIR, PLAYER_SETUP_FILE), PLAYER_SETUP_READ_MODE);
    if file == 0 {
        return;
    }
    covered!("r7_07_1 player setup file");
    let mut line = [0u8; 0x3e8];
    while player_setup_apply_line(file, line.as_mut_ptr() as usize, mask, report) != 0 {}
    exe::crt_fclose(file);
}

/// What the comparer reads before the original runs, to check the effect after it.
enum SetupBefore {
    Nothing,
    /// The person already had a ban under the FIFA rule (`add_ban` extends it).
    Ban { banned: bool, ban: [u8; 0x14] },
    /// The person's current injury before (`add_injury` refuses a second one).
    Injury { current: i32 },
    Retirement { count: usize },
    Loan { allowed: bool, before: usize },
}

unsafe fn player_setup_before(action: &SetupAction) -> SetupBefore {
    match *action {
        SetupAction::Ban { person, reason, until } => {
            let d = read_usize(G_DISCIPLINE);
            let e = ruling_body_entry(ruling_body_of_rule(d, 0), read_u32(person.addr()));
            SetupBefore::Ban { banned: e != 0 && read_i16(e + ruling_body_entry::BAN_INDEX) > -1, ban: setup_ban_record(reason, until) }
        }
        SetupAction::Injury { person, .. } => {
            SetupBefore::Injury { current: PhysicalRecord(physical_record(read_usize(G_INJURY), read_usize(person.addr()))).current_injury() }
        }
        SetupAction::Retirement { .. } => SetupBefore::Retirement { count: read_usize(read_usize(G_PLAYER_REGEN) + player_regen_fields::RETIREMENT_COUNT) },
        SetupAction::Loan { person, club, start, end } => {
            let (s, e) = (start.date(), end.date());
            SetupBefore::Loan {
                allowed: config_loan_allowed(person.addr(), club.addr(), s.as_ptr() as usize, e.as_ptr() as usize).is_some(),
                before: exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), person.addr()),
            }
        }
        _ => SetupBefore::Nothing,
    }
}

/// Whether the original did what the copy decided, by the state it leaves (the callees have their own comparers).
unsafe fn player_setup_effect_ok(action: &SetupAction, before: &SetupBefore) -> bool {
    match (action, before) {
        (SetupAction::SetFlag(flag), _) => read_u8(*flag) == 1,
        (SetupAction::MarkAllRegen, _) => {
            let n = read_i32(G_STAFF_COUNT);
            n <= 0 || (0..n).all(|i| read_u8(read_usize(G_STAFF_STATE_TABLE) + i as usize * staff_state::SIZE + staff_state::STATUS_FLAGS) & staff_state_status_flags::REGEN_MARK != 0)
        }
        (SetupAction::Ban { .. }, SetupBefore::Ban { banned, ban }) => {
            let d = read_usize(G_DISCIPLINE);
            let b = ban.as_ptr() as usize;
            *banned || (0..read_i16(d + discipline_fields::BAN_COUNT).max(0) as usize).any(|i| {
                let s = read_usize(d + discipline_fields::BANS) + i * 20;
                read_u8(s) == 0xff && read_i16(s + ban_record::DAYS) == read_i16(b + ban_record::DAYS) && read_u8(s + ban_record::REASON) == read_u8(b + ban_record::REASON)
                    && read_u32(s + ban_record::RULES) == read_u32(b + ban_record::RULES)
            })
        }
        (SetupAction::Injury { person, kind, future, .. }, SetupBefore::Injury { current }) => {
            if *future != 0 || *current != -1 {
                return true;
            }
            let reg = PhysicalRecord(physical_record(read_usize(G_INJURY), read_usize(person.addr())));
            let last = reg.last_injury_type();
            (reg.current_injury() != -1 || read_usize(read_usize(G_INJURY) + injury_fields::INJURY_ENTRIES) == 0) && (last == *kind || (0x4d..=0x4f).contains(&last))
        }
        (SetupAction::BoardRatings { club, value }, _) => {
            read_u16(read_usize(read_usize(G_MANAGER_MANAGER)).wrapping_add((read_i32(club.addr()) as u32).wrapping_mul(0x49) as usize) + 6) == *value as u16
        }
        (SetupAction::Retirement { person, .. }, SetupBefore::Retirement { count }) => {
            let regen = read_usize(G_PLAYER_REGEN);
            let n = read_usize(regen + player_regen_fields::RETIREMENT_COUNT);
            let item = read_usize(regen + player_regen_fields::RETIREMENTS) + n.wrapping_sub(1) * retirement_entry::SIZE;
            n == count + 1 && read_u32(item) == read_u32(person.addr())
                && *retirement_flags_byte(read_u32(person.addr()) as i32) & staff_state_status_flags::RETIREMENT_STATE == staff_state_status_flags::RETIREMENT_ANNOUNCED
        }
        (SetupAction::Loan { person, .. }, SetupBefore::Loan { allowed, before }) => {
            let has = exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), person.addr());
            if *allowed { has != 0 } else { has == *before }
        }
        _ => true,
    }
}

/// A short name of the action for the comparer's message.
fn player_setup_action_name(action: &SetupAction) -> &'static str {
    match action {
        SetupAction::Nothing => "nothing",
        SetupAction::Report(..) => "report",
        SetupAction::Absence(_) => "absence",
        SetupAction::SetFlag(_) => "flag",
        SetupAction::MarkAllRegen => "mark all",
        SetupAction::Ban { .. } => "ban",
        SetupAction::Injury { .. } => "injury",
        SetupAction::BoardRatings { .. } => "board ratings",
        SetupAction::Retirement { .. } => "retirement",
        SetupAction::IntRetirement(_) => "international retirement",
        SetupAction::FutureTransfer { .. } => "future transfer",
        SetupAction::Loan { .. } => "loan",
    }
}

/// Comparer for `player_setup_apply_line`: the line can only be applied once, so the comparer reads the same line first
/// (ftell, `exe::utils_read_config_line`, fseek back), decides with the copy's decoder, runs the original and checks
/// that it read the same line and left the decided effect (flags, regen marks, the ban, the injury, the board ratings,
/// the retirement, the loan). In report mode (the error boxes) only the original.
pub(crate) unsafe extern "C" fn compare_player_setup_apply_line(file: usize, line: usize, mask: u32, report: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32, u32) -> u8>(IDX_PLAYER_SETUP_APPLY_LINE);
    if report != 0 || file == 0 {
        return o(file, line, mask, report);
    }
    let pos = exe::crt_ftell(file);
    let mut ahead = [0u8; 0x400];
    let has = exe::utils_read_config_line(file, ahead.as_mut_ptr()) != 0;
    exe::crt_fseek(file, pos, 0);
    let mut t = SetupTokens::new();
    let action = if has { decode_player_setup_line(ahead.as_ptr() as usize, mask, 0, &mut t) } else { SetupAction::Nothing };
    let before = player_setup_before(&action);
    let r = o(file, line, mask, report);
    let same_line = !has || strncmp(line, ahead.as_ptr() as usize, 0x400) == 0;
    let ok = r == has as u8 && same_line && player_setup_effect_ok(&action, &before);
    SCOREBOARD.record(ok, || {
        format!("player_setup_apply_line(mask {:#x}) original={} expected={} same line={} action={}", mask, r, has as u8, same_line, player_setup_action_name(&action))
    });
    r
}

/// Comparer for `player_setup_cfg_load`: opens and reads the file, so only the original runs (each line goes through
/// `compare_player_setup_apply_line`).
pub(crate) unsafe extern "C" fn compare_player_setup_cfg_load(mask: u32, report: u32) {
    original_fn::<unsafe extern "C" fn(u32, u32)>(IDX_PLAYER_SETUP_CFG_LOAD)(mask, report)
}

// --- r7_08_1: a pre-arranged future transfer from the player configuration file (transfer_manager.cpp) ---

/// The release fee a configured future transfer writes when the desired contract has one: the larger of the fee +
/// 250,000 and 1.5 × the fee (the x87 comparison: on a tie the 1.5 × side), truncated.
pub(crate) unsafe fn config_transfer_release_fee(fee: i32) -> i32 {
    let plus = fee.wrapping_add(250_000) as f64;
    let times = fee as f64 * read_f64(rdata::F64_1_5);
    ftol(if plus <= times { times } else { plus })
}

/// Sets up a future transfer the player configuration file arranges (a FUTURE_TRANSFER line of `player_setup.cfg`,
/// applied on game creation): the bid, the contract offer and the future transfer record, and with a free transfer the
/// player's current contract ends the day before.
///
/// `TRANSFER_MANAGER::add_config_future_transfer(p, club, date, fee, wage, years)`, from `player_setup_apply_line`
/// (0x7a3a10). A local TRANSFER_OFFER (`exe::new_transfer_offer`, destroyed at the end) and a local STAFF_CONTRACT
/// (`exe::new_staff_contract`). A fee of −1 becomes the player's `.value()`. The player's current contract
/// (`exe::contract_manager_get_contract`, kept for the end) is read first. A player who already has an offer
/// (`exe::transfer_manager_get_offers_for_player`) gets two "Error" boxes (transfer_manager.cpp lines 0x6ce and 0x6d0,
/// with his name formatted in between into the 0xde1f64 buffer, which nothing reads) and nothing else.
///
/// Otherwise: the bid (`exe::transfer_offer_build_bid` with the fee, and "free" when the fee is 0), the completion timing's
/// low nibble 3 (`offer::COMPLETION_TIMING`: (b & 0xf3) | 3), the fee in `offer::FEE`, job 11 (`offer::JOB_TYPE`), and
/// the offer goes in (`exe::transfer_manager_add_transfer_offer`). The desired contract
/// (`exe::staff_contract_set_to_desired_contract` with the offer's slot, 2, job 11): a wage of −1 keeps its wage within
/// the club's cap (`exe::finance_get_max_wage` with −1), any other wage replaces it; a contract with a release fee gets
/// `config_transfer_release_fee`; years below 1 become random(4) + 2; it starts on the date and ends 365 × years days
/// later (`exe::date_add_days`). The contract offer goes to the contract manager (`exe::contract_manager_add_contract_offer`
/// with the offer's slot and serial, job 11, 0, 0, 1) and the offer becomes a future transfer on the date
/// (`exe::transfer_manager_add_future_transfer`).
///
/// A free transfer (fee 0) of a player under contract (looked up twice, kept in `G_CONTRACT_LOOKUP_RESULT`) at a club
/// whose nation allows free transfers (`exe::nation_allows_free_transfers`): the contract read first is marked
/// `contract::LEAVING_ON_BOSMAN` = 1, loses bit 3 of `contract::TRANSFER_STATUS`, and ends the day before the date
/// (`exe::date_sub_days` 1).
/// Original: `TRANSFER_MANAGER::add_config_future_transfer` (0x8bf060, transfer_manager.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn add_config_future_transfer(this: usize, p: usize, club: usize, date: usize, fee: i32, wage: i32, years: i32) {
    let p = Staff(p);
    let club = Club(club);
    let mut offer_buf = [0u8; 0x44]; // the local TRANSFER_OFFER
    let mut contract_buf = [0u8; 0x50]; // the local STAFF_CONTRACT
    let offer = Offer(offer_buf.as_mut_ptr() as usize);
    let terms = Contract(contract_buf.as_mut_ptr() as usize);
    exe::new_transfer_offer(offer);
    exe::new_staff_contract(terms);
    let fee = if fee == -1 { p.value() as i32 } else { fee };
    let current = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p));
    if exe::transfer_manager_get_offers_for_player(this, p, 0usize, 0) != 0 {
        covered!("r7_08_1 player already has an offer");
        show_error_box(0xa8d514, 0x6ce);
        exe::database_format_staff_name(p, 0xde1f64usize, 0x7d0, 1);
        show_error_box(0xa8d514, 0x6d0);
        exe::drop_transfer_offer(offer);
        return;
    }
    exe::transfer_offer_build_bid(offer, p, club, 0usize, fee as u32, (fee == 0) as u32, core::ptr::null_mut());
    offer.set_completion_timing((offer.completion_timing() & 0xf3) | 3);
    offer.set_fee(fee as usize);
    offer.set_job_type(0xb);
    exe::transfer_manager_add_transfer_offer(this, offer.addr() as *mut u8, core::ptr::null_mut());
    exe::staff_contract_set_to_desired_contract(terms, p, club, offer.slot_index() as i32, 2, 0xb, 0, 0);
    if wage == -1 {
        let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club);
        let cap = exe::finance_get_max_wage(finance, p, u32::MAX);
        if terms.wage() > cap {
            terms.set_wage(cap); // r7_08_1: the wage within the club's cap
        }
    } else {
        terms.set_wage(wage);
    }
    if terms.release_fee() != 0 {
        terms.set_release_fee(config_transfer_release_fee(fee) as usize);
    }
    let years = if (years as i8) < 1 { (exe::utils_random(4) as u8).wrapping_add(2) as i8 } else { years as i8 }; // r7_08_1: 2 to 5 years
    transfer_manager_assign_date(terms.addr() + contract::DATE_STARTED, date);
    let mut t = [0u32; 2];
    let end = exe::date_add_days(date, t.as_mut_ptr() as usize, (years as i16).wrapping_mul(365) as u16 as u32);
    transfer_manager_assign_date(terms.addr() + contract::CONTRACT_EXPIRES, end);
    exe::contract_manager_add_contract_offer(read_usize(G_CONTRACT_MANAGER), terms.addr() as *mut u8, offer.slot_index(), offer.serial(), 0xb, 0, 0, 1);
    let placed = read_usize(read_usize(this).wrapping_add(offer.slot_index().wrapping_mul(4)));
    exe::transfer_manager_add_future_transfer(this, placed, date as *mut [u32; 2]);
    covered!("r7_08_1 future transfer added");
    if fee == 0 && free_transfer_allowed(p) {
        covered!("r7_08_1 free transfer: the contract ends the day before");
        current.set_leaving_on_bosman(1);
        current.set_transfer_status(current.transfer_status() & 0xf7);
        let mut t = [0u32; 2];
        let day_before = exe::date_sub_days(date, t.as_mut_ptr() as usize, 1);
        transfer_manager_assign_date(current.addr() + contract::CONTRACT_EXPIRES, day_before);
    }
    exe::drop_transfer_offer(offer);
}

/// The free transfer test of `add_config_future_transfer`, with the original's two contract lookups (both kept in
/// `G_CONTRACT_LOOKUP_RESULT`): a contract, its club, and the club's nation allows free transfers.
unsafe fn free_transfer_allowed(p: Staff) -> bool {
    let c = Contract(contract_of_staff_cached(p));
    if c.is_null() || transfer_manager_club_by_id(c.club()).is_null() {
        return false;
    }
    let c = Contract(contract_of_staff_cached(p));
    let club = if c.is_null() { Club(0) } else { transfer_manager_club_by_id(c.club()) };
    exe::nation_allows_free_transfers(read_usize(club.addr() + club::NATION)) != 0
}

/// Comparer for `add_config_future_transfer`: the original only (it adds an offer, a contract offer and a future
/// transfer: it cannot run twice); the plan is checked on exit: a player without offers has one afterwards, one with
/// offers keeps the same count.
pub(crate) unsafe extern "thiscall" fn compare_add_config_future_transfer(this: usize, p: usize, club: usize, date: usize, fee: i32, wage: i32, years: i32) {
    let before = exe::transfer_manager_get_offers_for_player(this, p, 0usize, 0);
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, i32)>(IDX_ADD_CONFIG_FUTURE_TRANSFER)(this, p, club, date, fee, wage, years);
    let after = exe::transfer_manager_get_offers_for_player(this, p, 0usize, 0);
    let same = if before == 0 { after != 0 } else { after == before };
    SCOREBOARD.record(same, || format!("add_config_future_transfer(person {:#x}, club {:#x}) offers before={} after={}", read_usize(p), read_usize(club), before, after));
}
