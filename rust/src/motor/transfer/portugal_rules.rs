use super::*;

/// the Portugal rule (19): two windows, from 1 June to 1 September; from 15 December to 15 January
/// Original: `PORTUGAL_RULES::init_transfer_windows` (0x7d3df0, portugal_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn portugal_rules_init_transfer_windows(this: usize) {
    covered!("cqn_1 portugal");
    set_transfer_windows(this, 2, &PORTUGAL_TRANSFER_WINDOWS, 0xa78844, 0x4f);
}

/// Builds Portugal's transfer rules: two windows, the base limits.
///
/// `PORTUGAL_RULES::PORTUGAL_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96e9c0 and the two windows (`portugal_rules_init_transfer_windows`). Returns the object.
/// Original: `PORTUGAL_RULES::PORTUGAL_RULES` (0x7d3d80, portugal_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_portugal_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_8 portugal rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96e9c0, portugal_rules_init_transfer_windows); // sx21_8: the Portugal vtable
    this
}

/// Comparer for `construct_portugal_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_portugal_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_PORTUGAL_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_portugal_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_portugal_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Portugal's squad limits of a match: the non-EU players (byte +3): three in the Second Division B, four elsewhere.
///
/// `PORTUGAL_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +3 [inference: a non-EU
/// limit] 3 when the id of the fixture's `competition()` is `KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B`, else 4 (also
/// without a fixture).
/// Original: `PORTUGAL_RULES::fill_squad_restrictions` (0x7d43c0, portugal_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn portugal_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_16 portugal squad limits");
    let lower = fixture != 0 && read_u32(Fixture(fixture).competition().addr()) == read_u32(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B);
    fill_squad_restrictions_with(out, &[(3, if lower { 3 } else { 4 })]); // sx21_16: three in the Second Division B
}

/// Comparer for `portugal_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_portugal_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_PORTUGAL_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("portugal_rules_fill_squad_restrictions", o, portugal_rules_fill_squad_restrictions, this, fixture, out);
}

/// Whether a club may sign a player under the Portuguese rules: outside the windows no (9); a non-EU foreigner that
/// would take the squad past the division's non-EU limit no (0x15); otherwise the base rules.
///
/// `PORTUGAL_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Portugal. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. A player who is a non-EU foreigner for the club's `nation()` (`portugal_non_eu`): counting him and the
/// squad's non-EU foreigners (from 1), above the limit (`portugal_non_eu_limit`): reason 0x15. Otherwise the base
/// answer (`transfer_rules_can_sign_player`).
/// Original: `PORTUGAL_RULES::can_sign_player` (0x7d3ef0, portugal_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn portugal_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    let c = Club(club);
    let limit = portugal_non_eu_limit(c);
    if player != 0 && portugal_non_eu(player, c.nation().addr()) && portugal_squad_passes(c, 1, limit, |p| portugal_non_eu(p, c.nation().addr())) {
        covered!("sx21_28 portugal non-EU signing refused");
        if !reason.is_null() {
            *reason = 0x15; // sx21_28: over the non-EU limit
        }
        return 0;
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `portugal_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_portugal_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_PORTUGAL_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("portugal_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || portugal_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Portuguese rules: outside the windows no (9); a move that would
/// pass the non-EU limit no (0x15); otherwise the base rules.
///
/// `PORTUGAL_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Portugal. The target (`staff_at(offer.target_staff_id())`), his club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`), the buyer (`club_at(offer.buyer_club_id())`) and the exchange players that are non-EU
/// foreigners for the club's `nation()` (counted always, walked with `exe::llist_get_next` from the head). The buyer:
/// no window open: reason 9; a non-EU target: 1 less the exchange count, when positive, counted with the buyer's non-EU
/// squad players against the buyer's limit (`portugal_non_eu_limit`): above it, reason 0x15. The seller without exchange
/// players: the base answer. The seller with them: no window open: reason 9; the exchange count, less one when the
/// target is a non-EU foreigner for his club's nation, when positive, counted against the buyer's limit with one more
/// for each real player of the target's club squad while the target is a non-EU foreigner there: above it, reason
/// 0x15. Otherwise the base answer (`transfer_rules_can_make_offer`).
/// Defects of the original: for the seller, the squad loop tests the target instead of each squad player, and the
/// limit is the buyer's division's.
/// Original: `PORTUGAL_RULES::can_make_offer` (0x7d4040, portugal_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn portugal_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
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
            if portugal_non_eu(staff_at(read_i32(d) as isize).addr(), Club(club).nation().addr()) {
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
        if portugal_non_eu(target, Club(club).nation().addr()) {
            let limit = portugal_non_eu_limit(buyer);
            let start = 1i8.wrapping_sub(count);
            if start > 0 && portugal_squad_passes(buyer, start, limit, |p| portugal_non_eu(p, Club(club).nation().addr())) {
                covered!("sx21_28 portugal buyer over the non-EU limit");
                return refuse(0x15); // sx21_28: the buyer over the non-EU limit
            }
        }
    } else if list != 0 {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        let mut start = count;
        if portugal_non_eu(target, seller.nation().addr()) {
            start = start.wrapping_sub(1);
        }
        if start > 0 {
            let limit = portugal_non_eu_limit(buyer);
            if portugal_squad_passes(seller, start, limit, |_| portugal_non_eu(target, seller.nation().addr())) {
                covered!("sx21_28 portugal seller over the non-EU limit");
                return refuse(0x15);
            }
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `portugal_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_portugal_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_PORTUGAL_RULES_CAN_MAKE_OFFER);
    compare_rule_check("portugal_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || portugal_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// The Portuguese non-EU limit of a club by its division: 6 in the Premier Division
/// (`KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION`), 5 in the Second Division (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION`),
/// 4 elsewhere or without a division.
pub(crate) unsafe fn portugal_non_eu_limit(club: Club) -> i8 {
    let d = club.division().addr();
    if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION) {
        6 // sx21_28: six in the Premier Division
    } else if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION) {
        5
    } else {
        4
    }
}

/// Whether a person is a non-EU foreigner for a club of `nation` (`exe::database_is_staff_foreign(p, nation, 1)` and
/// not `exe::database_is_staff_eu_national(p, 0)`).
pub(crate) unsafe fn portugal_non_eu(p: usize, nation: usize) -> bool {
    exe::database_is_staff_foreign(p, nation, 1) != 0 && exe::database_is_staff_eu_national(p, 0usize) == 0
}

/// Counts a squad on top of `start` (the 50 slots of `club.squad()`, ids below `G_STAFF_COUNT`, those for whom
/// `counted` holds): true as soon as the count passes `limit`.
pub(crate) unsafe fn portugal_squad_passes(club: Club, start: i8, limit: i8, counted: impl Fn(usize) -> bool) -> bool {
    let mut count = start;
    for k in 0..50usize {
        let p = club.squad(k);
        if p != 0 && read_i32(p) < read_i32(G_STAFF_COUNT) && counted(p) {
            count = count.wrapping_add(1);
            if count > limit {
                return true;
            }
        }
    }
    false
}
