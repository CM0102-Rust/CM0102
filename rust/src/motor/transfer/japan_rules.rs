use super::*;

/// Japan's rule (15): two windows, from 12 December to 4 May and from 30 May to 29 October.
///
/// `JAPAN_RULES::init_transfer_windows()`: the window count (+8) 2 and the table at +4 (`set_transfer_windows`, 24 bytes
/// via `exe::crt_malloc`; out of memory, the japan_rules.cpp line 0x4d box) from `JAPAN_TRANSFER_WINDOWS`.
/// Original: `JAPAN_RULES::init_transfer_windows` (0x666c40, japan_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn japan_rules_init_transfer_windows(this: usize) {
    covered!("sx21_8 japan windows");
    set_transfer_windows(this, 2, &JAPAN_TRANSFER_WINDOWS, 0x9eafbc, 0x4d);
}

/// Comparer for `japan_rules_init_transfer_windows` (`compare_transfer_rules_ctor`: fields and windows).
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_init_transfer_windows(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_JAPAN_RULES_INIT_TRANSFER_WINDOWS);
    compare_transfer_rules_ctor("japan_rules_init_transfer_windows", this, || o(this), |s| japan_rules_init_transfer_windows(s));
}

/// Builds Japan's transfer rules: two windows, the base limits.
///
/// `JAPAN_RULES::JAPAN_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments (`construct_country_rules`), the vtable 0x96ccfc and the two windows (`japan_rules_init_transfer_windows`).
/// Returns the object.
/// Original: `JAPAN_RULES::JAPAN_RULES` (0x666bd0, japan_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_japan_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_8 japan rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96ccfc, japan_rules_init_transfer_windows); // sx21_8: the Japan vtable
    this
}

/// Comparer for `construct_japan_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_japan_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_JAPAN_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_japan_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_japan_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Japan's transfer windows: from 12 December (moved to the Saturday [inference]) to 4 May; and from 30 May (moved to
/// the Saturday [inference]) to 29 October.
pub(crate) const JAPAN_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x0f, 0x00, 0x06, 0x0c, 0x0b, 0x01],
    [0x0f, 0x00, 0xff, 0x04, 0x04, 0x00],
    [0x0f, 0x01, 0x06, 0x1e, 0x04, 0x01], // sx21_8: Japan's second window opens on 30 May
    [0x0f, 0x01, 0xff, 0x1d, 0x09, 0x00],
];

/// Japan's squad limits of a match: three foreign players (byte +2) in every competition.
///
/// `JAPAN_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +2 [inference: the foreign
/// limit in the match squad] 3. The fixture is not read.
/// Original: `JAPAN_RULES::fill_squad_restrictions` (0x667090, japan_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn japan_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_12 japan squad limits");
    fill_squad_restrictions_with(out, &[(2, 3)]); // sx21_12: three foreign players in Japan
}

/// Comparer for `japan_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_JAPAN_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("japan_rules_fill_squad_restrictions", o, japan_rules_fill_squad_restrictions, this, fixture, out);
}

/// Whether a club may sign a player under the Japanese rules: outside the windows no (9); a foreign player that would
/// take the squad past five foreign players no (0x11); otherwise the base rules.
///
/// `JAPAN_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Japan. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. A player foreign to the rule set's nation (`transfer_rules::NATION_ID`): counting him and the squad's
/// foreign players (`japan_squad_passes_five` from 1), above 5: reason 0x11. Otherwise the base answer
/// (`transfer_rules_can_sign_player`).
/// Original: `JAPAN_RULES::can_sign_player` (0x666d40, japan_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn japan_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    let nation = read_usize(this + transfer_rules::NATION_ID);
    if player != 0 && exe::database_is_staff_foreign(player, nation, 1) != 0 && japan_squad_passes_five(Club(club), nation, 1) {
        covered!("sx21_27 japan sixth foreigner refused");
        if !reason.is_null() {
            *reason = 0x11;
        }
        return 0;
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `japan_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_JAPAN_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("japan_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || japan_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Japanese rules: outside the windows no (9); a move that would
/// leave the buying or the selling club with more than five foreign players no (0x11); otherwise the base rules.
///
/// `JAPAN_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Japan. The target (`staff_at(offer.target_staff_id())`), his club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`), the buyer (`club_at(offer.buyer_club_id())`) and the exchange players foreign to the
/// rule set's nation (counted always, walked with `exe::llist_get_next` from the head). The buyer: no window open
/// (`exe::transfer_rules_find_open_window`): reason 9; a foreign target: 1 less the exchange count, when positive,
/// counted with the buyer's squad (`japan_squad_passes_five`): above 5, reason 0x11. The seller without exchange
/// players: the base answer. The seller with them: no window open: reason 9; the exchange count, less one when the
/// target is not foreign, when positive, counted with the target's club squad: above 5, reason 0x11. Otherwise the base
/// answer (`transfer_rules_can_make_offer`).
/// Defect of the original: for the seller, one is taken off when the target is not foreign; the target leaving is a
/// foreigner less only when he is foreign.
/// Original: `JAPAN_RULES::can_make_offer` (0x666e20, japan_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn japan_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let nation = read_usize(this + transfer_rules::NATION_ID);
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
            if exe::database_is_staff_foreign(staff_at(read_i32(d) as isize).addr(), nation, 1) != 0 {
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
        if exe::database_is_staff_foreign(target, nation, 1) != 0 {
            let start = 1i8.wrapping_sub(count);
            if start > 0 && japan_squad_passes_five(buyer, nation, start) {
                covered!("sx21_27 japan buyer over five");
                return refuse(0x11); // sx21_27: the buyer over five foreigners
            }
        }
    } else if list != 0 {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        let foreign = exe::database_is_staff_foreign(target, nation, 1) != 0;
        let start = count.wrapping_sub(if foreign { 0 } else { 1 });
        if start > 0 && japan_squad_passes_five(seller, nation, start) {
            covered!("sx21_27 japan seller over five");
            return refuse(0x11);
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `japan_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_JAPAN_RULES_CAN_MAKE_OFFER);
    compare_rule_check("japan_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || japan_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// Counts the foreign players of a squad on top of `start`, for the Japanese limit: true as soon as the count passes 5.
/// The 50 slots of `club.squad()`; a player with an id below `G_STAFF_COUNT` foreign to the rule set's nation
/// (`exe::database_is_staff_foreign(p, nation, 1)`) adds one.
pub(crate) unsafe fn japan_squad_passes_five(club: Club, nation: usize, start: i8) -> bool {
    let mut count = start;
    for k in 0..50usize {
        let p = club.squad(k);
        if p != 0 && read_i32(p) < read_i32(G_STAFF_COUNT) && exe::database_is_staff_foreign(p, nation, 1) != 0 {
            count = count.wrapping_add(1);
            if count > 5 { // sx21_27: five foreign players
                return true;
            }
        }
    }
    false
}
