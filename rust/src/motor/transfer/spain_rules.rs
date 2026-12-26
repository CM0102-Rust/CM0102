use super::*;

/// As janelas da Espanha: de 17 de junho a 20 de agosto e de 15 de dezembro a 31 de janeiro.
pub(crate) const SPAIN_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x16, 0x00, 0x03, 0x11, 0x05, 0x01],
    [0x16, 0x00, 0x04, 0x14, 0x07, 0x00], // cqk2: Spain closes in August
    [0x16, 0x01, 0xff, 0x0f, 0x0b, 0x01],
    [0x16, 0x01, 0xff, 0x1f, 0x00, 0x00],
];

/// the Spanish rule (22): two windows, from 17 June (moved to the Wednesday [inference]) to 20 August (moved to the
/// Thursday [inference]) and from 15 December to 31 January
/// Original: `SPAIN_RULES::init_transfer_windows` (0x859470, spain_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spain_rules_init_transfer_windows(this: usize) {
    covered!("cqk_2 spain");
    set_transfer_windows(this, 2, &SPAIN_TRANSFER_WINDOWS, 0xa82ac8, 0x54);
}

/// Italy's transfer windows: from 1 July to 27 September (moved to the Thursday [inference]), from 2 to 31 January, and
/// a third one from 1 July to 30 April [inference: the one for players without a contract].
pub(crate) const ITALY_TRANSFER_WINDOWS: [[u8; 6]; 6] = [
    [0x0e, 0x00, 0xff, 0x01, 0x06, 0x01],
    [0x0e, 0x00, 0x04, 0x1b, 0x09, 0x00], // cqk2: Italy closes in September
    [0x0e, 0x01, 0xff, 0x02, 0x00, 0x01],
    [0x0e, 0x01, 0xff, 0x1f, 0x00, 0x00],
    [0x0e, 0x02, 0xff, 0x01, 0x06, 0x01],
    [0x0e, 0x02, 0xff, 0x1e, 0x03, 0x00],
];

/// France's transfer windows: from 30 May to 31 August, from 1 September to 20 December and from 21 December to 10
/// January (with the weekdays the dates are moved to [inference]).
pub(crate) const FRANCE_TRANSFER_WINDOWS: [[u8; 6]; 6] = [
    [0x09, 0x00, 0x06, 0x1e, 0x04, 0x01],
    [0x09, 0x00, 0x03, 0x1f, 0x07, 0x00], // cqk2: France closes in August
    [0x09, 0x01, 0x04, 0x01, 0x08, 0x01],
    [0x09, 0x01, 0x04, 0x14, 0x0b, 0x00],
    [0x09, 0x02, 0x05, 0x15, 0x0b, 0x01],
    [0x09, 0x02, 0x04, 0x0a, 0x00, 0x00],
];

/// Decides whether a Spanish loan is allowed: refuses outside the window (9) and between clubs of the same division
/// after five league games of the player (0x1f).
///
/// `SPAIN_RULES::can_loan_player(club, player, msg, reason)`: outside the window
/// (`exe::transfer_rules_find_open_window`): 9; with a contract, between clubs of the same division (`.division()`)
/// after more than `rdata::F32_5` league matches of the player (`exe::playerstats_get_stat` of record `.player()`, type
/// 2, 1, 6.5): 0x1f.
/// Original: `SPAIN_RULES::can_loan_player` (0x859630, spain_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn spain_rules_can_loan_player(this: usize, club: usize, player: usize, msg: usize, reason: *mut u16) -> u32 {
    let player = Staff(player);
    let club = Club(club);
    // 0x8e8e50: push 0; push 0xae2c90; mov ecx, edi (this) -> thiscall, ret 8
    if exe::transfer_rules_find_open_window(this, G_CURRENT_DATE, 0) == 0 {
        covered!("cqe_6 spain outside the window");
        return refuse_outside_window(this, msg, reason);
    }
    let owner = Club(match loan_owner_club(player.addr()) {
        None => return 1,
        Some(d) => d,
    });
    if club.division() == owner.division() {
        // 0x7c1e30: push 6,5f; push 1; push 2; push record; mov ecx, [0xb74350] -> thiscall, ret 0x10 (returns in st0)
        let v = exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 2, 1, 6.5);
        if v > read_f32(rdata::F32_5) as f64 {
            covered!("cqe_6 spain same division");
            return refuse_loan(msg, reason, 0xa82b00, read_usize(this + transfer_rules::NATION_ID), 0x1f);
        }
    }
    1
}

/// Builds Spain's transfer rules: two windows and a non-EU limit of 6.
///
/// `SPAIN_RULES::SPAIN_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96fdec, the two windows (`spain_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 6. Returns the object.
/// Original: `SPAIN_RULES::SPAIN_RULES` (0x859400, spain_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_spain_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_9 spain rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96fdec, spain_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 6); // sx21_9: six non-EU players in Spain
    this
}

/// Comparer for `construct_spain_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_spain_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_SPAIN_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_spain_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_spain_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Spain's squad limits of a match: the non-EU players (byte +5) by competition and season.
///
/// `SPAIN_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit]: in the First Division (`KEY_CLUB_COMP_SPANISH_FIRST_DIVISION`) and the Spanish Cup
/// (`KEY_CLUB_COMP_SPANISH_CUP`), by the fixture's `comp_id()`, 4 in the 2000 season (`season_year()`) and 3 after; in
/// the other competitions 4 in 2000, 3 in 2001 and 2002 and 2 after.
/// Original: `SPAIN_RULES::fill_squad_restrictions` (0x859570, spain_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn spain_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_13 spain squad limits");
    let game = Fixture(fixture);
    let id = game.comp_id() as u32;
    let season = game.season_year();
    let limit = if id == read_u32(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) || id == read_u32(KEY_CLUB_COMP_SPANISH_CUP) {
        if season == 0x7d0 { 4 } else { 3 }
    } else if season == 0x7d0 {
        4
    } else if season == 0x7d1 || season == 0x7d2 {
        3 // sx21_13: three in 2001 and 2002
    } else {
        2
    };
    fill_squad_restrictions_with(out, &[(5, limit)]);
}

/// Comparer for `spain_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_SPAIN_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("spain_rules_fill_squad_restrictions", o, spain_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a Spanish match, or 0: anyone may play friendlies and reserve matches, otherwise the base
/// rules.
///
/// `SPAIN_RULES::get_ineligibility_code(player, fixture)`, the vtable slot `transfer_rules_vtable::GET_INELIGIBILITY_CODE`
/// of Spain: 0 without the fixture's `competition()`, in `KEY_CLUB_COMP_RESERVE` or in a friendly
/// (`exe::friendly_is_friendly_competition` on `G_FRIENDLY`); otherwise the base answer (`base_ineligibility_code`).
/// Original: `SPAIN_RULES::get_ineligibility_code` (0x8595e0, spain_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn spain_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let comp = Fixture(fixture).competition().addr();
    if comp == 0 || read_u32(comp) == read_u32(KEY_CLUB_COMP_RESERVE) || exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        covered!("sx21_14 spain friendly or reserve");
        return 0; // sx21_14: friendlies and reserve matches
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `spain_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_SPAIN_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("spain_rules_get_ineligibility_code", o, spain_rules_get_ineligibility_code, this, player, fixture)
}

/// Whether a club may sign a player under the Spanish rules: outside the windows no (9); a non-EU foreigner by a club
/// in the top two divisions or without a division no (0x15); otherwise the base rules.
///
/// `SPAIN_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Spain. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. A player who is a non-EU foreigner for the club's `nation()` (`non_eu_foreigner`), when the club is in the
/// First or Second Division or has none (`spanish_top_or_no_division`): reason 0x15. Otherwise the base answer
/// (`transfer_rules_can_sign_player`).
/// Defect of the original: the condition is the reverse of `can_make_offer`'s, which refuses the non-EU player to a
/// club outside the top two divisions; here the top two (and clubs without a division) are the ones refused.
/// Original: `SPAIN_RULES::can_sign_player` (0x859780, spain_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn spain_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    let restricted = spanish_top_or_no_division(Club(club));
    if player != 0 && non_eu_foreigner(player, Club(club).nation().addr()) && restricted { // sx21_26: the top two divisions refuse
        covered!("sx21_26 spain non-EU signing refused");
        if !reason.is_null() {
            *reason = 0x15;
        }
        return 0;
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `spain_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_SPAIN_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("spain_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || spain_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Spanish rules: outside the windows no (9); a move bringing
/// non-EU foreigners to a buyer outside the top two divisions no (0x15); otherwise the base rules.
///
/// `SPAIN_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Spain. The target (`staff_at(offer.target_staff_id())`), his selling club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`), the buyer (`club_at(offer.buyer_club_id())`) and the exchange players that are non-EU
/// foreigners for the club's `nation()` (`non_eu_foreigner`, walked with `exe::llist_get_next` from the head). The
/// buyer: no window open (`exe::transfer_rules_find_open_window`): reason 9; a non-EU target for the club's nation with
/// the buyer in a division other than the top two (`spanish_top_or_no_division`): reason 0x15. The seller without
/// exchange players: the base answer. The seller with them: no window open: reason 9; the count, less one when the
/// target is a non-EU foreigner for the selling club's nation, positive with the seller in a division other than the
/// top two: reason 0x15. Otherwise the base answer (`transfer_rules_can_make_offer`).
/// Repaired: for the seller, the original asks the buyer's division (0x859a27), and refuses the exchange with any club of
/// another country.
/// Original: `SPAIN_RULES::can_make_offer` (0x859850, spain_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn spain_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let target = staff_at(o.target_staff_id() as isize).addr();
    let seller = game_club_of_contract(game_get_contract_and_store(target));
    let buyer = club_at(o.buyer_club_id() as isize);
    let list = o.exchange_players().addr();
    let mut count: i8 = 0;
    if list != 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            if non_eu_foreigner(staff_at(read_i32(d) as isize).addr(), Club(club).nation().addr()) {
                count = count.wrapping_add(1);
            }
        }
    }
    let refuse = |code: u16| {
        if !reason.is_null() {
            *reason = code;
        }
        0
    };
    let mut window = 0usize;
    if club == buyer.addr() {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        if non_eu_foreigner(target, Club(club).nation().addr()) && !spanish_top_or_no_division(buyer) {
            covered!("sx21_26 spain non-EU bid refused");
            return refuse(0x15); // sx21_26: the lower divisions may not bid for non-EU players
        }
    } else if list != 0 {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        if non_eu_foreigner(target, seller.nation().addr()) {
            count = count.wrapping_sub(1);
        }
        if count > 0 && !spanish_top_or_no_division(seller) {
            covered!("sx21_26 spain non-EU exchange refused");
            return refuse(0x15);
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `spain_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_SPAIN_RULES_CAN_MAKE_OFFER);
    compare_rule_check("spain_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || spain_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// Whether a Spanish club's division keeps it out of the non-EU restriction: true without a division or in the First
/// or Second Division (`KEY_CLUB_COMP_SPANISH_FIRST_DIVISION`, `KEY_CLUB_COMP_SPANISH_SECOND_DIVISION`).
pub(crate) unsafe fn spanish_top_or_no_division(club: Club) -> bool {
    let d = club.division().addr();
    d == 0 || read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) || read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION)
}

/// Whether a person is a non-EU foreigner for a club of `nation`: foreign there (`exe::database_is_staff_foreign(p,
/// nation, 1)`) and not an EU national (`exe::database_is_staff_eu_national(p, 0)`, asked with nation 0).
pub(crate) unsafe fn non_eu_foreigner(p: usize, nation: usize) -> bool {
    exe::database_is_staff_foreign(p, nation, 1) != 0 && exe::database_is_staff_eu_national(p, 0usize) == 0
}
