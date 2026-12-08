// ---------- sx21_16: Norway's squad limits and eligibility, and Portugal's squad limits (norway_rules.cpp, portugal_rules.cpp) ----------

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
    let game = Fixture(fixture);
    let comp = game.competition().addr();
    if comp == 0 || read_u32(comp) == read_u32(KEY_CLUB_COMP_RESERVE) || exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        return 0;
    }
    let mut close = [0u8; 8];
    exe::transfer_window_get_date(read_usize(this + 4) + 6, close.as_mut_ptr() as usize, game.season_year() as u32);
    let (close_day, close_year) = (read_i16(close.as_ptr() as usize), read_u16(close.as_ptr() as usize + 2));
    let joined = player + staff::DATE_JOINED_CLUB;
    if close_year < read_u16(joined + 2) || (close_year == read_u16(joined + 2) && close_day < read_i16(joined)) {
        covered!("sx21_16 norway joined after the window");
        return 5; // sx21_16: joined after the window closed
    }
    if (player == 0 || read_i32(player) < read_i32(G_STAFF_COUNT)) && exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), player) == 0 {
        let today = (read_i16(G_CURRENT_DATE), read_u16(G_CURRENT_DATE_YEAR));
        let mut later = [0u8; 8];
        let d = exe::date_add_days(joined, later.as_mut_ptr() as usize, 3); // sx21_16: three days
        if today.1 < read_u16(d + 2) || (today.1 == read_u16(d + 2) && today.0 < read_i16(d)) {
            covered!("sx21_16 norway joined three days ago");
            return 2;
        }
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `norway_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_norway_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_NORWAY_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("norway_rules_get_ineligibility_code", o, norway_rules_get_ineligibility_code, this, player, fixture)
}

// ---------- sx21_28: Portugal's signing and offer checks: the non-EU limit by division (portugal_rules.cpp) ----------

/// The Portuguese non-EU limit of a club by its division: 6 in the Premier Division
/// (`KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION`), 5 in the Second Division (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION`),
/// 4 elsewhere or without a division.
unsafe fn portugal_non_eu_limit(club: Club) -> i8 {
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
unsafe fn portugal_non_eu(p: usize, nation: usize) -> bool {
    exe::database_is_staff_foreign(p, nation, 1) != 0 && exe::database_is_staff_eu_national(p, 0usize) == 0
}

/// Counts a squad on top of `start` (the 50 slots of `club.squad()`, ids below `G_STAFF_COUNT`, those for whom
/// `counted` holds): true as soon as the count passes `limit`.
unsafe fn portugal_squad_passes(club: Club, start: i8, limit: i8, counted: impl Fn(usize) -> bool) -> bool {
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

// ---------- sx21_17: Scotland's squad limits and cup-tied players (scotland_rules.cpp) ----------

/// Scotland's squad limits of a match: the reserve age rule for Premier Division clubs, and an age rule in the Premier
/// Division.
///
/// `SCOTLAND_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff. When the id of the fixture's
/// `competition()` is `KEY_CLUB_COMP_RESERVE` and the home club's `division()` is
/// `KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION`: byte +0x16 21, +0x17 3 [inference: an age limit and how many may be
/// older] and the dword +0x26 the reserve key's value. Otherwise, when that id is the Premier Division's: byte +6 21,
/// +8 2 [inference: the same pair of the first block] and +0x26 the Premier Division key's value.
/// Original: `SCOTLAND_RULES::fill_squad_restrictions` (0x7f64c0, scotland_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn scotland_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_17 scotland squad limits");
    fill_squad_restrictions_with(out, &[]);
    let game = Fixture(fixture);
    let id = read_u32(game.competition().addr());
    let premier = read_u32(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION);
    if id == read_u32(KEY_CLUB_COMP_RESERVE) {
        let division = game.home_club().division().addr();
        if division != 0 && read_u32(division) == premier {
            write_u8(out + 0x16, 0x15);
            write_u8(out + 0x17, 3); // sx21_17: three older reserves
            write_u32(out + 0x26, read_u32(KEY_CLUB_COMP_RESERVE));
            return;
        }
    }
    if id == premier {
        write_u8(out + 6, 0x15);
        write_u8(out + 8, 2); // sx21_17: two in the Premier Division
        write_u32(out + 0x26, read_u32(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION));
    }
}

/// Comparer for `scotland_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_scotland_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_SCOTLAND_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("scotland_rules_fill_squad_restrictions", o, scotland_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a Scottish match, or 0: cup-tied in the Scottish Cup or the League Cup before the round
/// two after his last appearance (1), else the base rules.
///
/// `SCOTLAND_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of Scotland: in `KEY_CLUB_COMP_SCOTTISH_CUP` or
/// `KEY_CLUB_COMP_SCOTTISH_LEAGUE_CUP`, a player who played that cup for another club (`cup_tied_entry`) gets 1 while
/// the fixture's `round_number()` is below the entry's byte +0x1c (signed) [inference: the last round he played] plus
/// 2; any other case, the base answer (`base_ineligibility_code`).
/// Original: `SCOTLAND_RULES::get_ineligibility_code` (0x7f65d0, scotland_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn scotland_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let entry = cup_tied_entry(player, fixture, &[KEY_CLUB_COMP_SCOTTISH_CUP, KEY_CLUB_COMP_SCOTTISH_LEAGUE_CUP]);
    if entry != 0 && (Fixture(fixture).round_number() as i32) < read_u8(entry + 0x1c) as i8 as i32 + 2 { // sx21_17: two rounds later
        covered!("sx21_17 scotland cup-tied");
        return 1;
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `scotland_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_scotland_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_SCOTLAND_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("scotland_rules_get_ineligibility_code", o, scotland_rules_get_ineligibility_code, this, player, fixture)
}

// ---------- sx21_18: Ireland's squad limits and cup-tied players, and Northern Ireland's cup-tied players (ireland_rules.cpp, northern_ireland_rules.cpp) ----------

/// Ireland's squad limits of a match: none.
///
/// `IRELAND_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff. The fixture is not read.
/// Original: `IRELAND_RULES::fill_squad_restrictions` (0x63c330, ireland_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn ireland_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_18 ireland squad limits");
    fill_squad_restrictions_with(out, &[]); // sx21_18: no limits in Ireland
}

/// Comparer for `ireland_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_ireland_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_IRELAND_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("ireland_rules_fill_squad_restrictions", o, ireland_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play an Irish match, or 0: cup-tied in one of the three Irish cups (1), else the base rules.
///
/// `IRELAND_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of Ireland: in `KEY_CLUB_COMP_IRISH_LEAGUE_CUP`,
/// `KEY_CLUB_COMP_IRISH_SENIOR_CHALLENGE_CUP` or `KEY_CLUB_COMP_IRISH_SUPER_CUP`, a player who already played that cup for
/// another club (`cup_tied_entry`) gets 1; any other case, the base answer (`base_ineligibility_code`).
/// Original: `IRELAND_RULES::get_ineligibility_code` (0x63c350, ireland_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn ireland_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    if cup_tied_entry(player, fixture, &[KEY_CLUB_COMP_IRISH_LEAGUE_CUP, KEY_CLUB_COMP_IRISH_SENIOR_CHALLENGE_CUP, KEY_CLUB_COMP_IRISH_SUPER_CUP]) != 0 {
        covered!("sx21_18 ireland cup-tied");
        return 1; // sx21_18: cup-tied in Ireland
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `ireland_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_ireland_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_IRELAND_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("ireland_rules_get_ineligibility_code", o, ireland_rules_get_ineligibility_code, this, player, fixture)
}

/// Why a player may not play a Northern Irish match, or 0: cup-tied in one of the three Northern Irish cups (1), else
/// the base rules.
///
/// `NORTHERN_IRELAND_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of Northern Ireland: in `KEY_CLUB_COMP_NORTHERN_IRISH_CUP`,
/// `KEY_CLUB_COMP_NORTHERN_IRISH_LEAGUE_CUP` or `KEY_CLUB_COMP_NORTHERN_IRISH_GOLD_CUP`, a player who already played that
/// cup for another club (`cup_tied_entry`) gets 1; any other case, the base answer (`base_ineligibility_code`).
/// Original: `NORTHERN_IRELAND_RULES::get_ineligibility_code` (0x7937f0, northern_ireland_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn northern_ireland_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    if cup_tied_entry(player, fixture, &[KEY_CLUB_COMP_NORTHERN_IRISH_CUP, KEY_CLUB_COMP_NORTHERN_IRISH_LEAGUE_CUP, KEY_CLUB_COMP_NORTHERN_IRISH_GOLD_CUP]) != 0 {
        covered!("sx21_18 northern ireland cup-tied");
        return 1; // sx21_18: cup-tied in Northern Ireland
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `northern_ireland_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_northern_ireland_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_NORTHERN_IRELAND_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("northern_ireland_rules_get_ineligibility_code", o, northern_ireland_rules_get_ineligibility_code, this, player, fixture)
}

// ---------- cx03_12: the Portuguese Cup round set-up, the Swedish Cup's day and the Swedish Cup progress (por_cup.cpp, swe_cup.cpp) ----------

/// The rounds of the Portuguese Cup and of the four other cups that share the virtual (the Belgian, Russian and Swedish
/// Cups and vtable 0x96dd80): a prize fund of 800,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `PorCup::set_up_rounds` (0x7ce6f0, por_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx03_12 cup rounds with an 800,000 prize fund");
    set_up_prize_rounds(Cup(this), 800_000)
}

/// rule: the Swedish Cup starts its next edition on 1 July (month 6 counted from 0) once the current one is over; then
/// the cup's day (`update_cup_with_turnover_on`).
/// Original: `SweCup::update_for_date` (0x88d8a0, swe_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn swe_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    update_cup_with_turnover_on(Cup(this), today, stage, 1, 6, "cx03_12 swedish cup next edition") // cx03_12: the Swedish Cup on 1 July
}

/// rule: in the Swedish Cup's seven preliminary sections (stages below 7) a club's progress codes n become 8n − 7 (byte
/// arithmetic), the section's place on the scale of the 64-club main draw [inference]; in the main draw the codes as
/// they come (`store_club_progress`).
/// Original: `SweCup::set_club_progress` (0x88e580, swe_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn swe_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 7 {
        covered!("cx03_12 swedish cup section progress");
        let scale = |code: u8| (code << 3).wrapping_sub(7);
        current = scale(current);
        best = scale(best);
        worst = scale(worst);
    }
    store_club_progress(this, club, current, best, worst);
}

pub(crate) unsafe extern "thiscall" fn compare_por_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_POR_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("por_cup_set_up_rounds", Cup(this), || o(this), || por_cup_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_swe_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_SWE_CUP_UPDATE_FOR_DATE);
    compare_update_cup_with_turnover_on("swe_cup_update_for_date", Cup(this), today, stage, 1, 6, || o(this, today, stage))
}

pub(crate) unsafe extern "thiscall" fn compare_swe_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_SWE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("swe_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || swe_cup_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx10_11: the progress codes of the Finnish Premier Division ----------

/// Stores a club's three progress codes in its statistics entry (`store_club_progress`), the worst code 11 becoming 12;
/// the current and best codes stay.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes; the stage is not read.
/// Original: `FinPrm::set_club_progress` (0x596020, fin_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn fin_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let mut worst = worst as u8;
    if worst == 0xb {
        covered!("cx10_11 finnish worst code 11");
        worst = 0xc;
    }
    store_club_progress(this, club, current as u8, best as u8, worst);
}

pub(crate) unsafe extern "thiscall" fn compare_fin_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_FIN_PRM_SET_CLUB_PROGRESS);
    compare_club_progress("fin_prm_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || fin_prm_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx10_12: the Irish Premier Division's progress codes and fixed draw slots ----------

/// The Irish Premier Division's fixed draw slot table: 10 entries of 5 bytes at +0xee, a club id (dword, −1 free) and
/// its slot (byte, at +4).
const IRE_DRAW_SLOTS: usize = 0xee;
const IRE_DRAW_SLOT_ENTRY: usize = 5;
const IRE_DRAW_SLOT_COUNT: usize = 10;

/// The address of entry `k` of the fixed draw slot table.
unsafe fn ire_draw_slot_entry(this: usize, k: usize) -> usize {
    this + IRE_DRAW_SLOTS + k * IRE_DRAW_SLOT_ENTRY
}

/// Stores a club's three progress codes in its statistics entry (`store_club_progress`), the worst code 10 becoming
/// 11; the current and best codes stay.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes; the stage is not read.
/// Defect of the original: the best code is compared with 10 and the branch jumps to the next instruction, so nothing
/// happens (the remap of the best code was lost).
/// Original: `IrePrm::set_club_progress` (0x63ab60, ire_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ire_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let mut worst = worst as u8;
    if worst == 0xa {
        covered!("cx10_12 irish worst code 10");
        worst = 0xb;
    }
    store_club_progress(this, club, current as u8, best as u8, worst);
}

/// Returns the fixed draw slot stored for the club (its id at `club`), or −1 (0xff) when none of the 10 entries holds
/// it. The slot is returned as a byte (the upper bytes of eax are 0).
/// Original: `IrePrm::get_fixed_draw_slot` (0x63aba0, ire_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ire_prm_get_fixed_draw_slot(this: usize, club: usize) -> u32 {
    let id = read_u32(club);
    for k in 0..IRE_DRAW_SLOT_COUNT {
        let e = ire_draw_slot_entry(this, k);
        if read_u32(e) == id {
            return read_u8(e + 4) as u32;
        }
    }
    0xff
}

/// Stores the club's fixed draw slot: in its own entry when one holds its id; otherwise in the first entry that is free
/// (−1) or holds a club whose division (`club::DIVISION`) is not this competition (`league::COMPETITION`), which takes
/// the club's id; with none, nothing.
/// Original: `IrePrm::set_fixed_draw_slot` (0x63abe0, ire_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn ire_prm_set_fixed_draw_slot(this: usize, club: usize, slot: u32) {
    let id = read_u32(club);
    for k in 0..IRE_DRAW_SLOT_COUNT {
        let e = ire_draw_slot_entry(this, k);
        if read_u32(e) == id {
            write_u8(e + 4, slot as u8);
            return;
        }
    }
    for k in 0..IRE_DRAW_SLOT_COUNT {
        let e = ire_draw_slot_entry(this, k);
        let held = read_i32(e);
        if held == -1 || read_usize(club_at(held as isize).addr() + club::DIVISION) != League(this).competition().addr() {
            covered!("cx10_12 irish draw slot taken");
            write_u32(e, id);
            write_u8(e + 4, slot as u8);
            return;
        }
    }
}

pub(crate) unsafe extern "thiscall" fn compare_ire_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_IRE_PRM_SET_CLUB_PROGRESS);
    compare_club_progress("ire_prm_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ire_prm_set_club_progress(this, club, stage, current, best, worst));
}

/// Comparer of the slot reader: side by side, the returns.
pub(crate) unsafe extern "thiscall" fn compare_ire_prm_get_fixed_draw_slot(this: usize, club: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_IRE_PRM_GET_FIXED_DRAW_SLOT)(this, club);
    let c = ire_prm_get_fixed_draw_slot(this, club);
    SCOREBOARD.record(r as u8 == c as u8, || format!("ire_prm_get_fixed_draw_slot({:#x}): original {:#x} copy {:#x}", club, r, c));
    r
}

/// Comparer of the slot writer: side by side over the 50-byte slot table.
pub(crate) unsafe extern "thiscall" fn compare_ire_prm_set_fixed_draw_slot(this: usize, club: usize, slot: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_IRE_PRM_SET_FIXED_DRAW_SLOT);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(this + IRE_DRAW_SLOTS, IRE_DRAW_SLOT_COUNT * IRE_DRAW_SLOT_ENTRY)],
        || o(this, club, slot), || ire_prm_set_fixed_draw_slot(this, club, slot));
    SCOREBOARD.record(same, || format!("ire_prm_set_fixed_draw_slot({:#x}, {}): original {:x?} copy {:x?}", club, slot as u8, mo, mr));
}

// ---------- cx12_11: the Norwegian First Division staff records, fate news text and club progress (nor_first.cpp) ----------

/// The Norwegian First Division and Premier Division (`FirstDivisionPlayOff`): the relegation of a Premier club that loses
/// the play-off names the Norwegian Premier Division; the league band starts at 3 and a Premier club's play-off codes 1
/// and 2 become 11 and 14.
pub(crate) const NORWEGIAN_PLAY_OFF_DIVISIONS: FirstDivisionPlayOff = FirstDivisionPlayOff {
    premier: KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION,
    first: KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION,
    relegated_from: KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION,
    band: 3, // cx12_11: the Norwegian play-off band
    premier_codes: [0xb, 0xe],
};

/// Updates the staff records by a club's outcome in the Norwegian First Division and its play-off against the Premier
/// Division (`first_division_update_staff_records` with `NORWEGIAN_PLAY_OFF_DIVISIONS`).
/// Original: `NorFirst::update_staff_records_for_status` (0x791080, nor_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn nor_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    covered!("cx12_11 norwegian first division records");
    first_division_update_staff_records(this, club, status, stage, &NORWEGIAN_PLAY_OFF_DIVISIONS)
}

/// Writes the news text of a club's fate in the Norwegian First Division and its play-off (`first_division_fate_news_text`
/// with `NORWEGIAN_PLAY_OFF_DIVISIONS`).
/// Original: `NorFirst::build_fate_news_text` (0x791270, nor_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn nor_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    first_division_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORWEGIAN_PLAY_OFF_DIVISIONS)
}

/// The club's progress codes in the Norwegian First Division (`first_division_set_club_progress` with
/// `NORWEGIAN_PLAY_OFF_DIVISIONS`: the league band 3, best 3 → 2 and worst 3 → 4; a Premier club in the play-off 1 → 11
/// and 2 → 14, in the Premier's statistics).
/// Original: `NorFirst::set_club_progress` (0x7913f0, nor_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nor_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_11 norwegian first division progress");
    first_division_set_club_progress(this, club, stage, current, best, worst, &NORWEGIAN_PLAY_OFF_DIVISIONS)
}

/// Comparer for `nor_first_update_staff_records_for_status` (`compare_first_division_update_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_nor_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_NOR_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_first_division_update_staff_records("nor_first_update_staff_records_for_status", this, club, status, stage, &NORWEGIAN_PLAY_OFF_DIVISIONS, || o(this, club, status, stage, a4, a5, a6))
}

/// Comparer for `nor_first_build_fate_news_text` (`compare_first_division_fate_news_text`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_nor_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_NOR_FIRST_BUILD_FATE_NEWS_TEXT);
    compare_first_division_fate_news_text("nor_first_build_fate_news_text", this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORWEGIAN_PLAY_OFF_DIVISIONS,
        |t| o(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, t));
}

/// Comparer for `nor_first_set_club_progress` (`compare_first_division_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nor_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NOR_FIRST_SET_CLUB_PROGRESS);
    compare_first_division_club_progress("nor_first_set_club_progress", this, club, stage, &NORWEGIAN_PLAY_OFF_DIVISIONS, || o(this, club, stage, current, best, worst),
        || nor_first_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx12_12: the Norwegian Premier Division club progress and the Second Division turnover steps (nor_prm.cpp) ----------

/// The club's progress codes in the Norwegian Premier Division (`premier_play_off_progress`): code 12 (the play-off
/// place) becomes 11 as the best and 14 as the worst.
/// Original: `NorPrm::set_club_progress` (0x792d40, nor_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nor_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_12 norwegian premier progress");
    premier_play_off_progress(this, club, current, best, worst, 0xc, 0xb, 0xe) // cx12_12: the play-off place
}

/// The eight groups of the Norwegian Second Division, by key.
const NORWEGIAN_SECOND_DIVISION_GROUPS: [usize; 8] = [0x9cf6c4, 0x9cf6c8, 0x9cf6cc, 0x9cf6d0, 0x9cf6d4, 0x9cf6d8, 0x9cf6dc, 0x9cf6e0];

/// Whether a division id is one of the eight Second Division groups.
unsafe fn is_norwegian_second_division(id: u32) -> bool {
    NORWEGIAN_SECOND_DIVISION_GROUPS.iter().any(|&k| read_u32(k) == id)
}

/// Promotes four Norwegian Second Division clubs and relegates the First Division's bottom clubs, at the turnover.
///
/// A list of `G_CLUB_COUNT` pointers (`exe::crt_malloc`; out of memory, the error box at line 0x24b of nor_prm.cpp) gets,
/// in club table order, every club with a division and a nation whose division is one of the eight Second Division
/// groups and whose nation is Norway (`KEY_NATION_NORWAY`). With at least one, the list is sorted and shuffled
/// (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 4)) and its first four go to the First Division
/// (`exe::league_move_club_to_division`(this, club, the First Division's record, 1)); then every row of the First
/// Division's table with status 3 (relegated) goes to Group 1 (`exe::league_relegate_club_to_division`(this, club,
/// Group 1's record, 1)). The list is freed.
///
/// Defect of the original: with fewer than four candidates, the move reads list entries never written (the rest of the
/// allocation).
/// Original: `nor_prm_swap_first_and_second_division_clubs` (0x792960, nor_prm.cpp, called with ecx = the Premier
/// Division object and no arguments, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_swap_first_and_second_division_clubs(this: usize) {
    let first = League(comp_object_of_key(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION));
    let list = exe::crt_malloc(read_u32(G_CLUB_COUNT).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0xa6977c, 0x24b);
    }
    let mut n = 0u32;
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        let club = club_at(k as isize);
        let (division, nation) = (club.division().addr(), club.nation().addr());
        if division != 0 && nation != 0 && is_norwegian_second_division(read_u32(division)) && read_u32(nation) == read_u32(KEY_NATION_NORWAY) {
            write_usize(list + n as usize * 4, club.addr());
            n += 1;
        }
        k += 1;
    }
    if n as u16 != 0 {
        covered!("cx12_12 norwegian second division promotion");
        exe::comp_util_sort_and_shuffle_top_clubs(list, n, 4);
        for j in 0..4 { // cx12_12: four clubs go up
            exe::league_move_club_to_division(this, read_usize(list + j * 4), comp_record_of_key(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION), 1);
        }
        let mut row = 0i32;
        while row < first.club_count() as i32 {
            let r = LeagueTableRow(exe::league_get_table_row(first, row));
            if r.status() == 3 {
                exe::league_relegate_club_to_division(this, r.club() as usize, comp_record_of_key(NORWEGIAN_SECOND_DIVISION_GROUPS[0]), 1);
            }
            row += 1;
        }
    }
    exe::crt_free(list);
}

/// The Second Division group of the k-th club from the north: blocks of twelve, Group 1 for the first twelve and so on,
/// Group 8 for the 85th on.
fn norwegian_second_division_group(k: i16) -> usize {
    NORWEGIAN_SECOND_DIVISION_GROUPS[(k / 12).clamp(0, 7) as usize]
}

/// The Norwegian Second Division clubs, in club table order (the index a word compared with `G_CLUB_COUNT`, re-read
/// each turn; nothing when the count is not positive), whose `club::DIVISION` is one of the eight group records, up to
/// 96 (the count a signed byte), sorted by their city's latitude (`exe::crt_qsort` with the comparer 0x53fd40).
unsafe fn norwegian_second_division_clubs() -> ([usize; 0x60], i8) {
    let records = NORWEGIAN_SECOND_DIVISION_GROUPS.map(|k| comp_record_of_key(k));
    let mut list = [0usize; 0x60];
    let mut n = 0i8;
    if read_i32(G_CLUB_COUNT) > 0 {
        let mut k = 0i16;
        while n < 0x60 {
            let club = club_at(k as isize);
            if records.contains(&club.division().addr()) {
                list[n as usize] = club.addr();
                n += 1;
            }
            k = k.wrapping_add(1);
            if k as i32 >= read_i32(G_CLUB_COUNT) {
                break;
            }
        }
    }
    exe::crt_qsort(list.as_mut_ptr() as usize, n as i32 as u32, 4, 0x53fd40usize);
    (list, n)
}

/// Regroups the Norwegian Second Division at the turnover: its clubs (`norwegian_second_division_clubs`, up to 96,
/// sorted by their city's latitude) go to the eight groups in blocks of twelve (`norwegian_second_division_group`), each
/// club's `club::DIVISION` set to its group's competition record.
/// Original: `nor_prm_regroup_second_division_clubs` (0x792b40, nor_prm.cpp, called with ecx = the Premier Division
/// object and no arguments, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_regroup_second_division_clubs(_this: usize) {
    let (list, n) = norwegian_second_division_clubs();
    covered!("cx12_12 norwegian second division regrouping");
    for k in 0..n as i16 {
        Club(list[k as usize]).set_division(Competition(comp_record_of_key(norwegian_second_division_group(k)))); // cx12_12: by latitude
    }
}

/// Comparer for `nor_prm_set_club_progress`: side by side on the 3 bytes of the club's entry (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NOR_PRM_SET_CLUB_PROGRESS);
    compare_c1_club_progress("nor_prm_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || nor_prm_set_club_progress(this, club, stage, current, best, worst))
}

/// Comparer for `nor_prm_swap_first_and_second_division_clubs`: only the original (it moves clubs after a shuffle).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_swap_first_and_second_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NOR_PRM_SWAP_FIRST_AND_SECOND_DIVISION_CLUBS)(this)
}

/// Comparer for `nor_prm_regroup_second_division_clubs`: only the original (it moves the clubs); the plan, made before
/// (the same sorted list), must match every club's new division.
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_regroup_second_division_clubs(this: usize) {
    let (list, n) = norwegian_second_division_clubs();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NOR_PRM_REGROUP_SECOND_DIVISION_CLUBS)(this);
    let wrong: Vec<(usize, usize)> = (0..n.max(0) as i16)
        .filter(|&k| Club(list[k as usize]).division().addr() != comp_record_of_key(norwegian_second_division_group(k)))
        .map(|k| (list[k as usize], Club(list[k as usize]).division().addr())).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("nor_prm_regroup_second_division_clubs: {} clubs, (club, division) out of plan {:x?}", n, wrong));
}

// ---------- cx16_2: the round tables of the CONCACAF and European World Cup qualifying (wc_concacaf_cup.cpp, wc_europe_league.cpp) ----------

/// Builds a qualifying round table whose plan has fields that depend on the competition: the stage plan by
/// `build_phase_table` (outputs, table, the dates in order), then `fields` (only `Cqp12B`/`Cqp12W`/`Cqp12X`) written
/// into the table. The calls of each round touch only that round's bytes and the original writes every field after
/// the calls of its round, so the bytes end the same.
pub(crate) unsafe fn build_phase_table_with_fields(this: League, plan: Option<GoldcupStagePlan>, fields: &[GoldcupScheduleOp], rounds: *mut i16, extra: *mut i16, league: *mut i32, file: usize) -> usize {
    let t = build_phase_table(this, plan, rounds, extra, league, file);
    if t != 0 {
        for op in fields {
            match *op {
                Cqp12B(o, v) => write_u8(t + o, v),
                Cqp12W(o, v) => write_u16(t + o, v),
                Cqp12X(o, v) => write_u32(t + o, v),
                _ => {}
            }
        }
    }
    t
}

/// Side-by-side comparer of `build_phase_table_with_fields`: as `compare_phase_table`, with the bytes of the plan's
/// operations and of `fields` in both tables.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_phase_table_with_fields(name: &str, stage: u32, plan: Option<GoldcupStagePlan>, fields: &[GoldcupScheduleOp], rounds: *mut i16, extra: *mut i16, league: *mut i32,
    o: impl FnOnce() -> usize, c: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let Some(p) = plan else {
        let a = o();
        SCOREBOARD.record(a == 0, || format!("{}(stage {}) returned {:#x}", name, stage as u8 as i8, a));
        return a;
    };
    let (mut r2, mut e2, mut l2) = (*rounds, *extra, if league.is_null() { 0 } else { *league });
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], o, || c(&mut r2, &mut e2, if league.is_null() { core::ptr::null_mut() } else { &mut l2 }));
    let outs = *rounds == r2 && *extra == e2 && (league.is_null() || *league == l2);
    let table = if a != 0 && b != 0 { phase_table_written_bytes(p.ops, fields, a) == phase_table_written_bytes(p.ops, fields, b) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("{}(stage {}): outs {} ({} x {}, {} x {}) table {}", name, stage as u8 as i8, outs, *rounds, r2, *extra, e2, table));
    a
}

/// The CONCACAF qualifying stage plan of `stage` (signed byte), with `others` the exempt non-Caribbean count (+0xbc):
/// −1 the Caribbean knockout (3 cup rounds, label 0x40f); 0, 1 and below −1 a Central American group league (label
/// 0x473, or 0x474 when not stage 0) of 2 rounds (when the exempt count is 2, or 1 for stage 1) or 6; 2 the play-off
/// cup round; 3 to 5 the semi-final groups (6 rounds, label 0x409 + stage); 6 the final group (10 rounds, label 0x96);
/// above, none.
pub(crate) fn wc_concacaf_cup_stage_plan(stage: u32, others: i8) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    let name = "cx16_2 concacaf qualifying round table";
    match f {
        -1 => Some(GoldcupStagePlan { league: 0, rounds: 3, extra: 0x40f, extra_check: false, size: 0x138, row: 0xd4, ops: &WC_CONCACAF_KNOCKOUT_OPS, ops2: &[], name }),
        -128..=1 => {
            let short = (others == 1 && f == others) || others == 2; // cx16_2: two rounds when Central America has exempt nations
            let ops: &'static [GoldcupScheduleOp] = if short { &WC_CONCACAF_GROUP_OPS[..4] } else { &WC_CONCACAF_GROUP_OPS };
            let rounds = if short { 2 } else { 6 };
            Some(GoldcupStagePlan { league: 1, rounds, extra: 0x473 + (f != 0) as i16, extra_check: false, size: rounds as u32 * league_round_date::SIZE as u32, row: 0x136, ops, ops2: &[], name })
        }
        2 => Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0x162, ops: &WC_CONCACAF_PLAY_OFF_OPS, ops2: &[], name }),
        3..=5 => Some(GoldcupStagePlan { league: 1, rounds: 6, extra: 0x409 + f as i16, extra_check: false, size: 0x186, row: 0x18c, ops: &WC_CONCACAF_SEMI_FINAL_OPS, ops2: &[], name }),
        6 => Some(GoldcupStagePlan { league: 1, rounds: 0xa, extra: 0x96, extra_check: false, size: 0x28a, row: 0x1b5, ops: &WC_CONCACAF_FINAL_GROUP_OPS, ops2: &[], name }),
        7..=127 => None,
    }
}

/// The fields of the CONCACAF knockout's three rounds (stage −1) that depend on the competition: the exempt Caribbean
/// count `caribbean` (+0xbb) sets the teams, ties and new teams of the first two rounds, and the 2000 campaign has the
/// draw rule 0x200 in every round; the rest of each round (round code, legs, prizes...) as the original writes it.
pub(crate) fn wc_concacaf_cup_knockout_fields(caribbean: i8, year: i16) -> Vec<GoldcupScheduleOp> {
    let draw = if year == 0x7d0 { 0x200 } else { 0 }; // cx16_2: the 2000 campaign's draw rule
    let first = (0xc - caribbean as i16) as u16;
    vec![
        Cqp12W(7, 0xa), Cqp12W(9, 0), Cqp12W(0xb, 0), Cqp12W(0xd, draw), Cqp12B(0x17, 0xa), Cqp12W(0x18, first.wrapping_mul(2)),
        Cqp12W(0x1a, first), Cqp12W(0x1c, first.wrapping_mul(2)), Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0), Cqp12B(0x21, 2),
        Cqp12B(0x22, 0xe), Cqp12X(0x5c, 0), Cqp12X(0x60, 0), Cqp12X(0x64, 0),
        Cqp12W(0x6f, 0x14), Cqp12W(0x71, 1), Cqp12W(0x73, 0), Cqp12W(0x75, draw), Cqp12W(0x77, 3), Cqp12B(0x7f, 0xa), Cqp12W(0x80, 0xc),
        Cqp12W(0x82, 6), Cqp12W(0x84, caribbean as i16 as u16), Cqp12B(0x88, 0), Cqp12W(0x86, first.wrapping_mul(2)), Cqp12B(0x89, 2),
        Cqp12B(0x8a, 0xe), Cqp12X(0xc4, 0), Cqp12X(0xc8, 0), Cqp12X(0xcc, 0),
        Cqp12W(0xd7, 0x1e), Cqp12W(0xd9, 2), Cqp12W(0xdb, 0), Cqp12W(0xdd, draw), Cqp12W(0xdf, 3), Cqp12B(0xe7, 0xa), Cqp12W(0xe8, 6),
        Cqp12W(0xea, 3), Cqp12W(0xec, 0), Cqp12W(0xee, 0), Cqp12B(0xf0, 0), Cqp12B(0xf1, 2), Cqp12B(0xf2, 0xe), Cqp12X(0x12c, 0),
        Cqp12X(0x130, 0), Cqp12X(0x134, 0),
    ]
}

/// The competition-dependent fields of a CONCACAF stage: the knockout's (stage −1), none for the others.
pub(crate) unsafe fn wc_concacaf_cup_stage_fields(this: usize, stage: u32) -> Vec<GoldcupScheduleOp> {
    if stage as u8 == 0xff {
        wc_concacaf_cup_knockout_fields(read_u8(this + 0xbb) as i8, Cup(this).year())
    } else {
        Vec::new()
    }
}

/// rule: the CONCACAF World Cup qualifying plays a Caribbean knockout of three two-legged rounds (January to April:
/// 24 teams less the exempt Caribbean nations, then 12 with the exempt joining, then 6), two Central American groups
/// (February to April, six rounds, or two when Central America has exempt nations), a play-off round (May), three
/// semi-final groups of six rounds (June to October) and a final group of ten rounds over the next year (February to
/// October); later stages have no table
///
/// The stage plan of `wc_concacaf_cup_stage_plan` and, for the knockout, the fields of `wc_concacaf_cup_knockout_fields`
/// (`build_phase_table_with_fields`): each date is a call of the original (league_round_set_date 0x68a160,
/// league_round_set_match_slot 0x68a1c0, cup_set_round_draw_date 0x521e60, cup_set_round_match_date 0x521eb0: pushes;
/// add esp -> cdecl) in the original's order (months from 0 = January); the outputs (`rounds`, `extra` always written,
/// `league` only when not null; 0 for the cup stages, 1 for the groups), the table size and the error-box line when out
/// of memory per stage. The original pushes the year as a word with garbage in the high bytes to 0x68a160, which reads
/// the word.
/// Original: `WcConcacafCup::create_round_table` (0x914de0, wc_concacaf_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn wc_concacaf_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    covered!("cx16_2 concacaf qualifying round table");
    let plan = wc_concacaf_cup_stage_plan(stage, read_u8(this + 0xbc) as i8);
    build_phase_table_with_fields(League(this), plan, &wc_concacaf_cup_stage_fields(this, stage), rounds, extra, league, wc_cup_turnover_consts::WC_CONCACAF_CUP_CPP)
}

/// Comparer for `wc_concacaf_cup_create_round_table`: side by side (`compare_phase_table_with_fields`).
pub(crate) unsafe extern "thiscall" fn compare_wc_concacaf_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_WC_CONCACAF_CUP_CREATE_ROUND_TABLE);
    let plan = wc_concacaf_cup_stage_plan(stage, read_u8(this + 0xbc) as i8);
    let fields = wc_concacaf_cup_stage_fields(this, stage);
    compare_phase_table_with_fields("wc_concacaf_cup_create_round_table", stage, plan, &fields, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| wc_concacaf_cup_create_round_table(this, stage, r, e, l))
}

/// The CONCACAF knockout's three rounds: the draw and the first-leg dates of each (10 Jan / 4 Mar, 19 Mar / 2 Apr, 17 Apr / 7 May).
pub(crate) const WC_CONCACAF_KNOCKOUT_OPS: [GoldcupScheduleOp; 6] = [
    Cqp12S(0, 0xa, 1, 0, 4), Cqp12J(0, 4, 2, 0, 5, 1, 0), Cqp12S(1, 0x13, 2, 0, 6), Cqp12J(1, 2, 3, 0, 5, 1, 0),
    Cqp12S(2, 0x11, 3, 0, 6), Cqp12J(2, 7, 4, 0, 6, 1, 0),
];

/// The Central American group rounds (the first four operations when the group has two rounds).
pub(crate) const WC_CONCACAF_GROUP_OPS: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 5, 2, 0, 6, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 0x13, 2, 0, 6, 1, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 2, 3, 0, 6, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0x10, 3, 0, 6, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 7, 4, 0, 6, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0x13, 4, 0, 6, 1, 0), Cqp12L(5, 0, -1, -1, -1, 0),
];

/// The CONCACAF play-off cup round (stage 2): drawn 20 May, played 3 Jun, six teams in three two-legged ties.
pub(crate) const WC_CONCACAF_PLAY_OFF_OPS: [GoldcupScheduleOp; 18] = [
    Cqp12S(0, 0x14, 4, 0, 0), Cqp12J(0, 3, 5, 0, 5, 1, 0), Cqp12W(0x18, 6), Cqp12W(0x1c, 6), Cqp12W(7, 0x172), Cqp12W(9, 0),
    Cqp12W(0xb, 0), Cqp12W(0xd, 0), Cqp12B(0x17, 0xa), Cqp12W(0x1a, 3), Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0),
    Cqp12B(0x21, 2), Cqp12B(0x22, 0xe), Cqp12X(0x5c, 0), Cqp12X(0x60, 0), Cqp12X(0x64, 0),
];

/// The CONCACAF semi-final group rounds (stages 3 to 5).
pub(crate) const WC_CONCACAF_SEMI_FINAL_OPS: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xc, 6, 0, 2, 2, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 0x1a, 6, 0, 2, 2, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 0x10, 7, 0, 2, 2, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 2, 8, 0, 5, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 0xb, 9, 0, 2, 2, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0xf, 0xa, 0, 2, 2, 0), Cqp12L(5, 0, -1, -1, -1, 0),
];

/// The CONCACAF final group rounds (stage 6), the year after.
pub(crate) const WC_CONCACAF_FINAL_GROUP_OPS: [GoldcupScheduleOp; 20] = [
    Cqp12D(0, 2, 2, 1, 6, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 0x10, 2, 1, 6, 1, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 0x17, 2, 1, 6, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0x14, 3, 1, 6, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 0x1d, 5, 1, 6, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 9, 8, 1, 2, 1, 0), Cqp12L(5, 0, -1, -1, -1, 0),
    Cqp12D(6, 1, 9, 1, 2, 2, 0), Cqp12L(6, 0, -1, -1, -1, 0), Cqp12D(7, 2, 0xa, 1, 6, 1, 0), Cqp12L(7, 0, -1, -1, -1, 0),
    Cqp12D(8, 9, 0xa, 1, 6, 1, 0), Cqp12L(8, 0, -1, -1, -1, 0), Cqp12D(9, 0x10, 0xa, 1, 6, 1, 0), Cqp12L(9, 0, -1, -1, -1, 0),
];

/// The European qualifying stage plan of `stage` (signed byte), on the tables of the European Championship qualifiers
/// (the same dates): up to the last group stage (+0xff, signed byte) a group of 10 rounds over two years
/// (`EURO_QUAL_GROUP_OPS`, label 0x3e9 + stage, box line 0xdb); the runners-up stage (+0x100) none; the play-off stage
/// (+0x101) one cup round of two legs in November of the next year (`EURO_QUAL_PLAYOFF_OPS`, box line 0x115) of eight
/// nations (four ties) with none or one exempt nation (`WC_EUROPE_EXEMPT`), else six; any other, none.
pub(crate) unsafe fn wc_europe_league_stage_plan(this: usize, stage: u32) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    let name = "cx16_2 european qualifying round table";
    if f <= read_u8(this + 0xff) as i8 {
        let label = (f as i16).wrapping_add(0x3e9); // cx16_2: the European group label
        return Some(GoldcupStagePlan { league: 1, rounds: 0xa, extra: label, extra_check: false, size: 0x28a, row: 0xdb, ops: &EURO_QUAL_GROUP_OPS, ops2: &[], name });
    }
    if f == read_u8(this + 0x100) as i8 || f != read_u8(this + 0x101) as i8 {
        return None;
    }
    let teams: &'static [GoldcupScheduleOp] = if read_u8(this + WC_EUROPE_EXEMPT) <= 1 { &EURO_QUAL_PLAYOFF_EIGHT } else { &EURO_QUAL_PLAYOFF_SIX }; // cx16_2: eight play-off teams with at most one exempt
    Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0x115, ops: &EURO_QUAL_PLAYOFF_OPS, ops2: teams, name })
}

/// rule: the European World Cup qualifying groups play ten rounds from September of the draw year to September of the
/// next (2 and 6 Sep, 7 and 11 Oct, 24 and 28 Mar, 6 Jun, 2 and 6 Sep, 7 Oct), the dates of the European Championship
/// qualifiers; the play-off is one two-legged round drawn in October and played in November of the next year, with
/// eight teams (four ties) when at most one nation is exempt, else six
///
/// The stage plan of `wc_europe_league_stage_plan` by the round-table machine (`build_phase_table`): the dates are calls
/// of the original (0x68a160, 0x68a1c0, 0x521e60, 0x521eb0, cdecl) in the original's order; the outputs (`rounds`,
/// `extra` always written, `league` only when not null), the table size and the error-box line when out of memory per
/// stage; the runners-up stage and any stage past the play-off return 0 without writing anything.
/// Original: `WcEuropeLeague::create_schedule` (0x9185c0, wc_europe_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn wc_europe_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    covered!("cx16_2 european qualifying round table");
    build_phase_table(League(this), wc_europe_league_stage_plan(this, stage), rounds, extra, league, wc_cup_turnover_consts::WC_EUROPE_LEAGUE_CPP)
}

/// Comparer for `wc_europe_league_create_schedule`: side by side (`compare_phase_table`).
pub(crate) unsafe extern "thiscall" fn compare_wc_europe_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_WC_EUROPE_LEAGUE_CREATE_SCHEDULE);
    compare_phase_table("wc_europe_league_create_schedule", stage, wc_europe_league_stage_plan(this, stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| wc_europe_league_create_schedule(this, stage, r, e, l))
}

// ---------- sbG_2: the African World Cup qualifying: its constructor, the round tables and the predicted positions (wc_african_cup.cpp) ----------

/// The African section's vtable (WcAfricanCup).
pub(crate) const WC_AFRICAN_CUP_VTABLE: usize = 0x970ad0;

/// WcAfricanCup::rank_teams (thiscall, ret 0), called by the constructor.
pub(crate) const FN_WC_AFRICAN_CUP_RANK_TEAMS: usize = 0x9111d0;

/// The stage count of the African qualifying by its format byte (`wc_cup_turnover_consts::AFRICAN_FORMAT`): 0 or 3 give 5,
/// 1 gives 4, any other 7 (the same choice as the turnover's).
pub(crate) fn african_stage_count(format: u8) -> usize {
    match format {
        0 | 3 => 5,
        1 => 4,
        _ => 7,
    }
}

/// The African World Cup qualifying at career creation.
///
/// Cup::Cup (`exe::new_cup`), the record (`league::COMPETITION`), the vtable, the year `year` (word), `cup::CURRENT_ROUND`
/// 0, the main stage, no current stage (−1), `cup::CLUB_SIDES` 4, the South American section above and the European one
/// below (the competition ids of [`KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT`] and
/// [`KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION`]), 7 substitutes named and 3 allowed, discipline 0 and importance
/// bias 0xa; the campaign year (`qualifying_campaign_year`). If the saved state loads (Cup::load_from_disk
/// `exe::cup_load_from_disk`(this, 1)), returns this.
///
/// Otherwise the entrants (WcAfricanCup::collect_entrants 0x9106a0; 0: the error box of line 0x55 and this); the stage
/// count by the format byte (`african_stage_count`); the statistics (operator new of 0x5ce and Comp_Stats::Comp_Stats into
/// `league::COMP_STATS`; null: the box of line 0x65 and this); the stage vector (`exe::crt_malloc` of 4 × count, or none);
/// `cup::RUN_BY_STAGES` 0 and `cup::STAGE_LABEL` 0; the predicted positions (WcAfricanCup::rank_teams 0x9111d0) and the
/// first round entries (WcAfricanCup::build_first_round_entries 0x910120; only 0 is an error: the box of line 0x7b and
/// this; its own −1 out of memory goes on), all thiscall, ret 0, called directly; the round table of stage −1 (virtual
/// `comp_vtable::CREATE_SCHEDULE`(−1, &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, 0)) into `cup::ROUND_TABLE`. A campaign
/// that started before the game's year (`cup::YEAR` below `year`, signed words) stays dormant (`cup::SEASON_SET_UP` 0, a
/// dword). Last the tie tree (Cup::map_fixture_tree `exe::cup_map_fixture_tree`; 0: the box of line 0x90). Returns this.
/// The SEH frame covers only the statistics' new.
/// Original: `WcAfricanCup::WcAfricanCup` (0x90f210, wc_african_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_wc_african_cup(this: usize, year: u32, record: usize) -> usize {
    use wc_cup_turnover_consts as wt;
    let cup = Cup(this);
    exe::new_cup(cup);
    write_usize(this + league::COMPETITION, record);
    write_usize(this, WC_AFRICAN_CUP_VTABLE);
    cup.set_year(year as i16);
    cup.set_current_round(0);
    cup.set_stage_index(stage_index::MAIN);
    cup.set_current_stage(usize::MAX);
    cup.set_club_sides(4);
    write_u32(this + league::UPPER_DIVISION_ID, read_u32(KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT));
    write_u32(this + league::LOWER_DIVISION_ID, read_u32(KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION));
    cup.set_substitutes_named(7);
    cup.set_substitutions_allowed(3);
    cup.set_discipline_index(0);
    cup.set_importance_bias(0xa);
    cup.set_year(qualifying_campaign_year(cup.year())); // sbG_2: the campaign of the four-year cycle
    if exe::cup_load_from_disk(cup, 1) != 0 {
        return this;
    }
    covered!("sbG_2 african qualifying");
    if call_section_routine(wt::FN_WC_AFRICAN_CUP_COLLECT_ENTRANTS, this) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x55);
        return this;
    }
    cup.set_stage_count(african_stage_count(read_u8(this + wt::AFRICAN_FORMAT)));
    let p = exe::crt_operator_new(0x5ce);
    let stats = if p != 0 { exe::new_comp_stats(p, cup) } else { 0 };
    write_usize(this + league::COMP_STATS, stats);
    if stats == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x65);
        return this;
    }
    let n = cup.stage_count() as i32;
    cup.set_stages(if n > 0 { exe::crt_malloc((n as u32) << 2) } else { 0 });
    cup.set_run_by_stages(0);
    write_u16(this + cup::STAGE_LABEL, 0);
    call_section_routine(FN_WC_AFRICAN_CUP_RANK_TEAMS, this);
    if call_section_routine(wt::FN_WC_AFRICAN_CUP_SET_UP_FIRST_ROUND, this) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x7b);
        return this;
    }
    let create_schedule: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    cup.set_round_table(create_schedule(this, u32::MAX, this + cup::ROUND_COUNT, this + cup::STAGE_LABEL, 0));
    if cup.year() < year as i16 {
        cup.set_season_set_up(0); // sbG_2: a campaign begun before the game stays dormant
    }
    if exe::cup_map_fixture_tree(cup) == 0 {
        show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x90);
    }
    this
}

/// Comparer for `construct_wc_african_cup`: it allocates, reads the save and builds the stages, so only the original
/// runs; then the plan: this returned, the vtable, the record, the campaign year, the sections above and below, the stage
/// count of the format and, for a new campaign begun before the game's year, a dormant cup (`cup::SEASON_SET_UP` 0).
pub(crate) unsafe extern "thiscall" fn compare_construct_wc_african_cup(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_WC_AFRICAN_CUP);
    let loaded = league_will_load_saved_state(record);
    let r = o(this, year, record);
    let cup = Cup(this);
    let expected = qualifying_campaign_year(year as i16);
    let dormant = loaded || expected >= year as i16 || cup.season_set_up() == 0;
    let stages = loaded || cup.stage_count() == african_stage_count(read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT));
    let ok = r == this && read_usize(this) == WC_AFRICAN_CUP_VTABLE && read_usize(this + league::COMPETITION) == record
        && built_year_ok(cup.year() as u16, expected as u16) && read_u32(this + league::UPPER_DIVISION_ID) == read_u32(KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT)
        && read_u32(this + league::LOWER_DIVISION_ID) == read_u32(KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION) && stages && dormant;
    SCOREBOARD.record(ok, || format!("construct_wc_african_cup({:#x}, {}, {:#x}): returned {:#x}, year {} expected {}, vtable {:#x}, stages {}, +0x45 {}", this, year as i16, record, r,
        cup.year(), expected, read_usize(this), cup.stage_count(), cup.season_set_up()));
    r
}

/// The African qualifying stage plan of `stage` (signed byte) by the format byte `format`: −1 the first round (one
/// two-legged cup round); the group stages (format 0 below 5, 1 below 4, 2 below 6, 3 below 4; label 0x407 + stage, or
/// 0x472 for stage 5) a league of 10 rounds over two years, or 6 with format 2; the final play-off (format 2 stage 6,
/// format 3 stage 4) one cup round; any other, none.
pub(crate) fn wc_african_cup_stage_plan(stage: u32, format: u8) -> Option<GoldcupStagePlan> {
    let name = "sbG_2 african qualifying round table";
    let s = stage as u8 as i8;
    if s == -1 {
        return Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0xde, ops: &WC_AFRICAN_FIRST_ROUND_OPS, ops2: &[], name });
    }
    let group = (format == 0 && s < 5) || (format == 1 && s < 4) || (format == 2 && s < 6) || (format == 3 && s < 4);
    if group {
        let (rounds, ops): (i16, &'static [GoldcupScheduleOp]) = if format == 2 { (6, &WC_AFRICAN_GROUP_SIX_OPS) } else { (0xa, &WC_AFRICAN_GROUP_TEN_OPS) };
        let extra = if s == 5 { 0x472 } else { (s as i16).wrapping_add(0x407) };
        return Some(GoldcupStagePlan { league: 1, rounds, extra, extra_check: false, size: rounds as u32 * league_round_date::SIZE as u32, row: 0x126, ops, ops2: &[], name });
    }
    if (format == 2 && s == 6) || (format == 3 && s == 4) {
        return Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0x171, ops: &WC_AFRICAN_PLAY_OFF_OPS, ops2: &[], name });
    }
    None
}

/// The fields of an African cup round that depend on the format byte: the first round (stage −1) takes 50 teams in 25
/// ties (format 0), 48 in 24 (formats 1 and 2) or 46 in 23 (any other), all of them new; the final play-off 6 teams in 3
/// ties (format 2) or 4 in 2. The group stages have none.
pub(crate) fn wc_african_cup_stage_fields(stage: u32, format: u8) -> Vec<GoldcupScheduleOp> {
    let s = stage as u8 as i8;
    let (teams, ties) = if s == -1 {
        match format {
            0 => (0x32, 0x19), // sbG_2: 50 teams in the first round
            1 | 2 => (0x30, 0x18),
            _ => (0x2e, 0x17),
        }
    } else if (format == 2 && s == 6) || (format == 3 && s == 4) {
        if format == 2 { (6, 3) } else { (4, 2) }
    } else {
        return Vec::new();
    };
    vec![Cqp12W(cup_round::TIES, ties), Cqp12W(cup_round::TEAMS, teams), Cqp12W(cup_round::NEW_TEAMS, teams)]
}

/// rule: the African World Cup qualifying opens with a two-legged first round (drawn 18 January, played from 8 April;
/// 50, 48 or 46 teams by the exempt nations), then group stages of ten rounds (June to July of the next year) or six
/// with format 2, and with formats 2 and 3 a final two-legged play-off (drawn 29 September, played 20 October of the next
/// year)
///
/// The stage plan of `wc_african_cup_stage_plan` with the fields of `wc_african_cup_stage_fields`
/// (`build_phase_table_with_fields`): each date is a call of the original (league_round_set_date 0x68a160,
/// league_round_set_match_slot 0x68a1c0, cup_set_round_draw_date 0x521e60, cup_set_round_match_date 0x521eb0: pushes;
/// add esp -> cdecl) in the original's order (months from 0 = January); the outputs (`rounds` and `extra` always written,
/// `league` only when not null), the table size and the error-box line when out of memory per stage. The original pushes
/// the year as a word with garbage in the high bytes to 0x68a160, and the last group round's index with the caller's ebx
/// in the high bytes; 0x68a160 reads both words.
/// Original: `WcAfricanCup::create_round_table` (0x90f600, wc_african_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let plan = wc_african_cup_stage_plan(stage, format);
    build_phase_table_with_fields(League(this), plan, &wc_african_cup_stage_fields(stage, format), rounds, extra, league, wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP)
}

/// Comparer for `wc_african_cup_create_round_table`: side by side (`compare_phase_table_with_fields`).
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_WC_AFRICAN_CUP_CREATE_ROUND_TABLE);
    let format = read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let plan = wc_african_cup_stage_plan(stage, format);
    let fields = wc_african_cup_stage_fields(stage, format);
    compare_phase_table_with_fields("wc_african_cup_create_round_table", stage, plan, &fields, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| wc_african_cup_create_round_table(this, stage, r, e, l))
}

/// The African first round (stage −1): drawn 18 January, first legs 8 April, two legs 14 days apart, rule 0x400.
pub(crate) const WC_AFRICAN_FIRST_ROUND_OPS: [GoldcupScheduleOp; 15] = [
    Cqp12S(0, 0x12, 0, 0, 4), Cqp12J(0, 8, 3, 0, 5, 1, 0), Cqp12W(7, 0xa), Cqp12W(9, 0), Cqp12W(0xb, 0), Cqp12W(0xd, 0x400), Cqp12B(0x17, 0xa),
    Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0), Cqp12B(0x21, 2), Cqp12B(0x22, 0xe), Cqp12X(0x5c, 0), Cqp12X(0x60, 0), Cqp12X(0x64, 0),
];

/// The African group rounds with ten rounds (formats other than 2): from 17 June to 17 July of the next year.
pub(crate) const WC_AFRICAN_GROUP_TEN_OPS: [GoldcupScheduleOp; 20] = [
    Cqp12D(0, 0x11, 5, 0, 5, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 8, 6, 0, 6, 1, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 0x1b, 0, 1, 5, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0x18, 1, 1, 5, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 0xa, 2, 1, 5, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0x15, 3, 1, 5, 1, 0), Cqp12L(5, 0, -1, -1, -1, 0),
    Cqp12D(6, 5, 4, 1, 5, 1, 0), Cqp12L(6, 0, -1, -1, -1, 0), Cqp12D(7, 0x1e, 5, 1, 5, 1, 0), Cqp12L(7, 0, -1, -1, -1, 0),
    Cqp12D(8, 0xe, 6, 1, 5, 1, 0), Cqp12L(8, 0, -1, -1, -1, 0), Cqp12D(9, 0x11, 6, 1, 2, 2, 0), Cqp12L(9, 0, -1, -1, -1, 0),
];

/// The African group rounds with six rounds (format 2): the ten-round dates without the first, the fourth, the eighth
/// and the last.
pub(crate) const WC_AFRICAN_GROUP_SIX_OPS: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 8, 6, 0, 6, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 0x1b, 0, 1, 5, 1, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 0xa, 2, 1, 5, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0x15, 3, 1, 5, 1, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 5, 4, 1, 5, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0xe, 6, 1, 5, 1, 0), Cqp12L(5, 0, -1, -1, -1, 0),
];

/// The African final play-off (format 2 stage 6, format 3 stage 4): drawn 29 September, first legs 20 October of the
/// next year, round code 0x96.
pub(crate) const WC_AFRICAN_PLAY_OFF_OPS: [GoldcupScheduleOp; 15] = [
    Cqp12S(0, 0x1d, 8, 1, 0), Cqp12J(0, 0x14, 9, 1, 5, 1, 0), Cqp12W(7, 0x96), Cqp12W(9, 0), Cqp12W(0xb, 0), Cqp12W(0xd, 0), Cqp12B(0x17, 0xa),
    Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0), Cqp12B(0x21, 2), Cqp12B(0x22, 0xe), Cqp12X(0x5c, 0), Cqp12X(0x60, 0), Cqp12X(0x64, 0),
];

/// The places an African entrant at sorted index `k` gets by the format byte, in the order the original writes them:
/// format 0 bands of five (1, 6, 11, 16, 21, then 26), format 1 bands of four (1, 5, 9, 13, 17, 21, then 25), format 2
/// bands 3/3/6/6/6 (1, 4, 7, 13, 19, then 25), format 3 bands of four (3, 5, 9, 13, 17, 21, then 25; the first two get 1
/// and then 3: a defect of the original, the best two end with 3), any other format none.
pub(crate) fn african_predicted_places(k: i16, format: u8) -> &'static [u32] {
    let band = |limits: &[i16]| limits.iter().position(|&l| k < l).unwrap_or(limits.len());
    const FORMAT_0: [&[u32]; 6] = [&[1], &[6], &[0xb], &[0x10], &[0x15], &[0x1a]];
    const FORMAT_1: [&[u32]; 7] = [&[1], &[5], &[9], &[0xd], &[0x11], &[0x15], &[0x19]];
    const FORMAT_2: [&[u32]; 6] = [&[1], &[4], &[7], &[0xd], &[0x13], &[0x19]];
    const FORMAT_3: [&[u32]; 8] = [&[1, 3], &[3], &[5], &[9], &[0xd], &[0x11], &[0x15], &[0x19]];
    match format {
        0 => FORMAT_0[band(&[5, 10, 15, 20, 25])], // sbG_2: bands of five
        1 => FORMAT_1[band(&[4, 8, 12, 16, 20, 24])],
        2 => FORMAT_2[band(&[3, 6, 12, 18, 24])],
        3 => FORMAT_3[band(&[2, 4, 8, 12, 16, 20, 24])],
        _ => &[],
    }
}

/// rule: the African qualifying predicts the places by reputation in bands that depend on how many nations are exempt;
/// every entrant's national team becomes busy with this competition
///
/// Without statistics (`league::COMP_STATS`), the error box of line 0x556; a copy of the entrant list
/// (`wc_cup_turnover_consts::CUP_ENTRANT_LIST`, the count +0xb6 dword; `exe::crt_malloc` of 4 × count, cdecl; out of
/// memory, the box of line 0x55e) sorted by reputation (`predicted_by_reputation_sort`: qsort with 0x4b07d0). The African
/// national teams are released (`exe::nationalteams_release_competitions_of_continent`([`G_NATIONAL_TEAMS`], the continent
/// of [`KEY_CONTINENT_AFRICA`] in [`G_CONTINENT_TABLE`], 0xc6 bytes each, 0)); then, for each k (a signed word) below the
/// count, the places of `african_predicted_places`(k, the format byte read again each time) go to entrant k
/// (`exe::comp_stats_set_club_final_position`) and its national team becomes busy with the record
/// (`exe::nationalteams_set_current_competition`, the nation `club::NATION` of the entrant, neither checked). The copy is
/// freed (`exe::crt_free`).
/// Original: `WcAfricanCup::rank_teams` (0x9111d0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_rank_teams(this: usize) {
    use wc_cup_turnover_consts as wt;
    let stats = read_usize(this + league::COMP_STATS);
    if stats == 0 {
        return show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x556);
    }
    let n = read_u32(this + 0xb6); // the entrant count
    let v = exe::crt_malloc(n << 2);
    if v == 0 {
        return show_error_at(wt::WC_AFRICAN_CUP_CPP, 0x55e);
    }
    core::ptr::copy_nonoverlapping(read_usize(this + wt::CUP_ENTRANT_LIST) as *const u8, v as *mut u8, (n << 2) as usize);
    predicted_by_reputation_sort(v, n);
    let national_teams = read_usize(G_NATIONAL_TEAMS);
    exe::nationalteams_release_competitions_of_continent(national_teams, read_usize(G_CONTINENT_TABLE).wrapping_add(read_usize(KEY_CONTINENT_AFRICA).wrapping_mul(0xc6)), 0);
    covered!("sbG_2 african predicted positions");
    let mut k = 0i16;
    while (k as i32) < read_i32(this + 0xb6) {
        let team = read_usize(v + k as usize * 4);
        for &place in african_predicted_places(k, read_u8(this + wt::AFRICAN_FORMAT)) {
            exe::comp_stats_set_club_final_position(stats, team, place);
        }
        exe::nationalteams_set_current_competition(national_teams, read_usize(team + club::NATION), read_usize(this + league::COMPETITION));
        k = k.wrapping_add(1);
    }
    exe::crt_free(v);
}

/// Comparer for `wc_african_cup_rank_teams`: the original runs, then the copy again on the state it left (the places
/// and the busy marks are written again the same way); each entrant's place and its national team's competition
/// (`concacaf_entrant_marks`, the same fields) must not change.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_rank_teams(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_AFRICAN_CUP_RANK_TEAMS)(this);
    let a = concacaf_entrant_marks(this);
    if a.is_empty() {
        return;
    }
    wc_african_cup_rank_teams(this);
    let b = concacaf_entrant_marks(this);
    SCOREBOARD.record(a == b, || format!("wc_african_cup_rank_teams({:#x}, format {}): original {:x?} rust {:x?}", this, read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), a, b));
}

// ---------- sbG_3: dealing the Swedish Second Division clubs into the six regional sections (swe_prm.cpp) ----------

/// The six Swedish Second Division sections in the layout of the original's contiguous array of 72 clubs (twelve each):
/// North, South Götaland, East Svealand, West Svealand, East Götaland, West Götaland.
pub(crate) const SWEDISH_SECTION_LAYOUT: [usize; 6] = [KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND,
    KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_SVEALAND, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_SVEALAND, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_GOTALAND,
    KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_GOTALAND];

/// The order the dealing tries the sections in (indices into `SWEDISH_SECTION_LAYOUT`): North, South Götaland, East
/// Götaland, West Götaland, East Svealand, West Svealand.
pub(crate) const SWEDISH_SECTION_TRY_ORDER: [usize; 6] = [0, 1, 4, 5, 2, 3];

/// How well a club's city fits a Swedish Second Division section, from 0 to 100, by the latitude and longitude of its
/// stadium's city.
///
/// No stadium (`club::STADIUM`) or no city (`stadium::CITY`): 20. South Götaland: latitude below 54 gives 100, below 55
/// 80, below 56 70, below 57 60, below 59 40. North: above 62 100, above 61 90, above 60 70, above 58 50. East Götaland:
/// latitude between 57 and 59 and longitude between 14 and 17, 100; between 56 and 60 and 13 and 18, 80. West Götaland:
/// latitude between 58 and 58.5 and longitude below 15, 100; latitude between 57.5 and 59 and longitude below 16, 80.
/// East Svealand: latitude between 57 and 59 and longitude above 17, 100; between 56 and 60 and above 16, 80. West
/// Svealand: latitude between 59.3 and 59.7 and longitude between 14 and 17, 100; between 59 and 60 and 13 and 18, 80.
/// Anything else (another section or no fit) 0. All bounds strict; the original's x87 compares take an unordered
/// (NaN) coordinate as below every bound and above none (`below`, `above`).
/// Original: `swe_prm_region_fit_score` (0x891370, swe_prm.cpp, thiscall with ecx unread, ret 8).
pub(crate) unsafe extern "thiscall" fn swe_prm_region_fit_score(_this: usize, club: usize, section: u32) -> i32 {
    let stadium = Club(club).stadium();
    if stadium.0 == 0 || stadium.city() == 0 {
        return 0x14;
    }
    let city = City(stadium.city());
    let (lat, lon) = (city.latitude(), city.longitude());
    let below = |a: f64, b: f64| !(a >= b);
    let above = |a: f64, b: f64| a > b;
    let is = |key: usize| section == read_u32(key);
    if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND) {
        covered!("sbG_3 swedish region score");
        return [(54.0, 0x64), (55.0, 0x50), (56.0, 0x46), (57.0, 0x3c), (59.0, 0x28)].iter().find(|&&(b, _)| below(lat, b)).map_or(0, |&(_, s)| s); // sbG_3: the south by latitude
    }
    if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH) {
        return [(62.0, 0x64), (61.0, 0x5a), (60.0, 0x46), (58.0, 0x32)].iter().find(|&&(b, _)| above(lat, b)).map_or(0, |&(_, s)| s);
    }
    let fits = |lat_from: f64, lat_to: f64, lon_from: Option<f64>, lon_to: Option<f64>| {
        above(lat, lat_from) && below(lat, lat_to) && lon_from.map_or(true, |b| above(lon, b)) && lon_to.map_or(true, |b| below(lon, b))
    };
    let (core, wide) = if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_GOTALAND) {
        (fits(57.0, 59.0, Some(14.0), Some(17.0)), fits(56.0, 60.0, Some(13.0), Some(18.0)))
    } else if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_GOTALAND) {
        (fits(58.0, 58.5, None, Some(15.0)), fits(57.5, 59.0, None, Some(16.0)))
    } else if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_SVEALAND) {
        (fits(57.0, 59.0, Some(17.0), None), fits(56.0, 60.0, Some(16.0), None))
    } else if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_SVEALAND) {
        (fits(59.3, 59.7, Some(14.0), Some(17.0)), fits(59.0, 60.0, Some(13.0), Some(18.0)))
    } else {
        (false, false)
    };
    if core { 0x64 } else if wide { 0x50 } else { 0 }
}

/// Comparer for `swe_prm_region_fit_score`: a pure function, the two results side by side.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_region_fit_score(this: usize, club: usize, section: u32) -> i32 {
    let a = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> i32>(IDX_SWE_PRM_REGION_FIT_SCORE)(this, club, section);
    let b = swe_prm_region_fit_score(this, club, section);
    SCOREBOARD.record(a == b, || format!("swe_prm_region_fit_score(club {:#x}, section {}): original {} rust {}", club, section as i32, a, b));
    a
}

/// The clubs the dealing works on: in database order (the first [`G_CLUB_COUNT`] − 2 × [`G_NATION_COUNT`] records),
/// those whose division (`club::DIVISION`) is the Second Division ([`KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`]), up to 72;
/// and how many of them have a stadium with a city.
pub(crate) unsafe fn swedish_second_division_clubs() -> (Vec<usize>, i8) {
    let (mut v, mut with_city) = (Vec::new(), 0i8);
    let n = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
    let mut i = 0;
    while i < n && v.len() < 0x48 {
        let club = read_usize(G_CLUB_TABLE) + i as usize * club::SIZE;
        let d = read_usize(club + club::DIVISION);
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION) {
            v.push(club);
            if Club(club).stadium().0 != 0 && Club(club).stadium().city() != 0 {
                with_city = with_city.wrapping_add(1);
            }
        }
        i += 1;
    }
    (v, with_city)
}

/// Deals the 72 Swedish Second Division clubs into its six regional sections of twelve (`club::RESERVE_DIVISION`), by
/// where their city lies, keeping as many clubs as it can in the section they had.
///
/// The clubs of `swedish_second_division_clubs`; fewer than 71: the error box of swe_prm.cpp (0xa8b578) line 0x2ca and
/// nothing else. With 71, the first club (database order) of the Lower Division ([`KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`])
/// fills the gap: its division goes to `club::LAST_DIVISION`, the Second Division's record to its division and South
/// Götaland's record to its section. First pass, with a threshold from 100 down in steps of 10: each club not yet
/// placed goes to the first section, in `SWEDISH_SECTION_TRY_ORDER`, where `swe_prm_region_fit_score` reaches the
/// threshold and fewer than twelve are placed; the passes stop when every club with a city is placed or all 72 are.
/// Then the rest go to their own section (the one they had) and, in a last pass, to any section with room. Each club's
/// old section is kept; every placed club gets its new section's record; then, to keep clubs where they were, each club
/// that moved is swapped with a later one that moved the opposite way between the same two sections, and three clubs
/// that moved in a cycle are put back. With 71 clubs and no Lower Division club, one of the 72 places stays empty and the
/// original reads a stale stack dword as a club there (a defect); the copy takes the place as empty.
/// Original: `swe_prm_assign_second_division_sections` (0x890c70, swe_prm.cpp, thiscall: ecx = the Allsvenskan, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_assign_second_division_sections(this: usize) {
    let record = |k: usize| comp_record_of(SWEDISH_SECTION_LAYOUT[k]);
    let (mut clubs, with_city) = swedish_second_division_clubs();
    if clubs.len() < 0x47 {
        return show_error_at(0xa8b578, 0x2ca);
    }
    covered!("sbG_3 swedish sections dealt");
    if clubs.len() == 0x47 {
        if let Some(c) = swedish_lower_division_club() {
            write_usize(c + club::LAST_DIVISION, read_usize(c + club::DIVISION));
            write_usize(c + club::DIVISION, comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION));
            write_usize(c + club::RESERVE_DIVISION, comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND));
            clubs.push(c);
        }
    }
    let n = clubs.len();
    let mut all = [0usize; 0x48];
    let mut count = [0usize; 6];
    fn place(e: &mut usize, s: usize, all: &mut [usize; 0x48], count: &mut [usize; 6]) {
        all[s * 12 + count[s]] = *e;
        count[s] += 1;
        *e = 0;
    }
    let mut threshold = 0x64i32;
    loop {
        for e in clubs.iter_mut().filter(|e| **e != 0) {
            for &s in &SWEDISH_SECTION_TRY_ORDER {
                if swe_prm_region_fit_score(this, *e, read_u32(SWEDISH_SECTION_LAYOUT[s])) >= threshold && count[s] < 12 {
                    place(e, s, &mut all, &mut count);
                    break;
                }
            }
        }
        let total: usize = count.iter().sum();
        if with_city as i32 == total as i32 || total == 0x48 {
            break;
        }
        threshold -= 0xa; // sbG_3: the threshold steps down by 10
    }
    for pass in 0..2 {
        for e in clubs.iter_mut().filter(|e| **e != 0) {
            for &s in &SWEDISH_SECTION_TRY_ORDER {
                if (pass == 1 || read_usize(*e + club::RESERVE_DIVISION) == record(s)) && count[s] < 12 {
                    place(e, s, &mut all, &mut count);
                    break;
                }
            }
        }
    }
    let section_of = |c: usize| if c != 0 { read_usize(c + club::RESERVE_DIVISION) } else { 0 };
    let set_section = |c: usize, v: usize| if c != 0 { write_usize(c + club::RESERVE_DIVISION, v) };
    let old: Vec<usize> = (0..n).map(|k| section_of(all[k])).collect();
    for (s, &placed) in count.iter().enumerate() {
        for &c in &all[s * 12..s * 12 + placed] {
            set_section(c, record(s));
        }
    }
    swap_swedish_section_pairs(&all[..n], &old);
    undo_swedish_section_cycles(&all[..n], &old);
}

/// The first club (database order, the same records as `swedish_second_division_clubs`) of the Swedish Lower Division.
pub(crate) unsafe fn swedish_lower_division_club() -> Option<usize> {
    let n = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
    (0..n.max(0) as usize).map(|i| read_usize(G_CLUB_TABLE) + i * club::SIZE).find(|&c| {
        let d = read_usize(c + club::DIVISION);
        c != 0 && d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION)
    })
}

/// The pair swaps after the dealing: for each club i (but the last) that moved, the first later club j that also moved,
/// from i's new section into i's old one, takes its old section back and i too.
pub(crate) unsafe fn swap_swedish_section_pairs(all: &[usize], old: &[usize]) {
    let section_of = |c: usize| if c != 0 { read_usize(c + club::RESERVE_DIVISION) } else { 0 };
    for i in 0..all.len().saturating_sub(1) {
        let now = section_of(all[i]);
        if now == old[i] {
            continue;
        }
        if let Some(j) = (i + 1..all.len()).find(|&j| section_of(all[j]) != old[j] && old[j] == now && section_of(all[j]) == old[i]) {
            covered!("sbG_3 swedish section pair swapped");
            if all[i] != 0 {
                write_usize(all[i] + club::RESERVE_DIVISION, old[i]);
            }
            if all[j] != 0 {
                write_usize(all[j] + club::RESERVE_DIVISION, old[j]); // sbG_3: both back where they were
            }
        }
    }
}

/// The three-club cycles after the pair swaps: for each club a that moved, the first club b (≠ a) that moved for which a
/// club c (≠ a, b) that moved closes a cycle (a now in b's old section, b in c's old one, c in a's old one) puts all
/// three back in their old sections.
pub(crate) unsafe fn undo_swedish_section_cycles(all: &[usize], old: &[usize]) {
    let section_of = |c: usize| if c != 0 { read_usize(c + club::RESERVE_DIVISION) } else { 0 };
    let n = all.len();
    for i in 0..n {
        if section_of(all[i]) == old[i] {
            continue;
        }
        'b: for j in 0..n {
            let b_now = section_of(all[j]);
            if j == i || b_now == old[j] {
                continue;
            }
            for k in 0..n {
                if k == i || k == j {
                    continue;
                }
                let c_now = section_of(all[k]);
                if c_now != old[k] && section_of(all[i]) == old[j] && b_now == old[k] && c_now == old[i] {
                    covered!("sbG_3 swedish section cycle undone");
                    for (c, v) in [(all[i], old[i]), (all[j], old[j]), (all[k], old[k])] {
                        if c != 0 {
                            write_usize(c + club::RESERVE_DIVISION, v);
                        }
                    }
                    break 'b;
                }
            }
        }
    }
}

/// Comparer for `swe_prm_assign_second_division_sections`: side by side over each club's divisions and section
/// (`club::DIVISION` to `club::RESERVE_DIVISION`, the records the routine may write). With fewer than 71 Second Division
/// clubs only the original runs (the error box would show twice).
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_assign_second_division_sections(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_PRM_ASSIGN_SECOND_DIVISION_SECTIONS);
    if swedish_second_division_clubs().0.len() < 0x47 {
        return o(this);
    }
    let n = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT)).max(0) as usize;
    let regions: Vec<(usize, usize)> = (0..n).map(|i| (read_usize(G_CLUB_TABLE) + i * club::SIZE + club::DIVISION, club::RESERVE_DIVISION + 4 - club::DIVISION)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || swe_prm_assign_second_division_sections(this));
    SCOREBOARD.record(same, || format!("swe_prm_assign_second_division_sections({:#x}): the sections differ: original {:?} rust {:?}", this, mo, mr));
}

// ---------- rx09_9: the Swedish Second Division sections, promotion play-off and relegation play-off (swe_second.cpp) ----------

/// The key of Swedish Second Division section stage k (0 East Svealand, 1 West Svealand, 2 East Götaland, 3 West
/// Götaland, any other value South Götaland), as `swe_second_create_section_stage` picks it.
pub(crate) fn swedish_second_section_key(k: u8) -> usize {
    match k {
        0 => KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_SVEALAND,
        1 => KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_SVEALAND,
        2 => KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_GOTALAND,
        3 => KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_GOTALAND,
        _ => KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND,
    }
}

/// Builds Swedish Second Division section stage `section` (0 to 4, `swedish_second_section_key`) as stage `section`:
/// the league's club count read first; its round table (`stage_round_table`, the argument pushed as it came), a list of
/// that many clubs (`exe::crt_malloc` of 4 each; none: the box at line 0x272) with the section's clubs
/// (`swedish_second_section_clubs`); each club past the count shows the box at line 0x283 and loses its division
/// (`club::DIVISION` = 0, a defect of the original) and the scan goes on; fewer: the box at line 0x290. Then the
/// League_Stage (`category_b_league_stage`: the league's own places from `league::PROMOTED_COUNT`, importance and rule
/// bits) into stage slot `section` (signed byte); none: the box at line 0x29b. Otherwise the list and the round table
/// freed, each row of the new stage gets the B team mark (`mark_b_team_row`) and the current stage = `section`. On the
/// error paths the round table (and the list) are not freed (leaks of the original).
/// Original: `SweSecond::create_section_stage` (0x892670, swe_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn swe_second_create_section_stage(this: usize, section: u32) {
    let l = League(this);
    let n = l.club_count();
    let (table, rounds, extra) = stage_round_table(l, section);
    let key = swedish_second_section_key(section as u8);
    let list = exe::crt_malloc((n as i32 * 4) as u32);
    if list == 0 {
        return show_error_at(SWEDISH_SECOND_SOURCE, 0x272);
    }
    let mut count = 0i16;
    for c in swedish_second_section_clubs(l, key) {
        if count >= n {
            show_error_at(SWEDISH_SECOND_SOURCE, 0x283);
            write_usize(c.addr() + club::DIVISION, 0);
        } else {
            write_usize(list + 4 * count as usize, c.addr()); // rx09_9: the next club of the section
            count += 1;
        }
    }
    if count < n {
        return show_error_at(SWEDISH_SECOND_SOURCE, 0x290);
    }
    let slot = section as u8 as i8 as isize as usize;
    let places = &*((this + league::PROMOTED_COUNT) as *const [u8; 4]);
    let stage = category_b_league_stage(l, n as u16 as u32, list, table, rounds, extra, places, section, l.importance() as u32, l.league_flags() as u16 as u32);
    write_usize(l.stages() + 4 * slot, stage);
    if read_usize(l.stages() + 4 * slot) == 0 {
        return show_error_at(SWEDISH_SECOND_SOURCE, 0x29b);
    }
    covered!("rx09_9 swedish second section stage");
    exe::crt_free(list);
    exe::crt_free(table);
    for k in 0..(n as i32).max(0) as usize {
        mark_b_team_row(League(read_usize(l.stages() + 4 * slot)), k);
    }
    l.set_current_stage(slot);
}

/// Comparer for `swe_second_create_section_stage`: only the original runs (it allocates the stage); with a full
/// section in the plan, the stage's clubs (as a set) and the current stage against it.
pub(crate) unsafe extern "thiscall" fn compare_swe_second_create_section_stage(this: usize, section: u32) {
    let l = League(this);
    let n = l.club_count().max(0) as usize;
    let plan: Vec<usize> = swedish_second_section_clubs(l, swedish_second_section_key(section as u8)).iter().take(n).map(|c| c.addr()).collect();
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_SWE_SECOND_CREATE_SECTION_STAGE)(this, section);
    if plan.len() == n {
        compare_category_b_stage("swe_second_create_section_stage", l, section as u8 as i8 as isize as usize, &plan);
    }
}

/// The club of the first row of a table whose status (`league_table_row::STATUS`) is `status`, if any.
pub(crate) unsafe fn first_club_with_status(t: League, status: u8) -> Option<usize> {
    let mut i = 0i16;
    while i < t.club_count() {
        let row = t.table() + i as usize * league_table_row::SIZE;
        if read_u8(row + league_table_row::STATUS) == status {
            return Some(read_usize(row));
        }
        i += 1;
    }
    None
}

/// The club of each of the six sections (the North at −1 in the league's own table, the others in stages 0 to 4)
/// whose row has `status` (`first_club_with_status`), in section order; none: 0 (the original leaves stack leftovers
/// in that slot; never seen, every section has its winner and runner-up).
pub(crate) unsafe fn swedish_second_section_places(l: League, status: u8) -> [usize; 6] {
    let mut v = [0usize; 6];
    for (k, slot) in v.iter_mut().enumerate() {
        let t = if k == 0 { l } else { League(read_usize(l.stages() + 4 * (k - 1))) };
        if let Some(c) = first_club_with_status(t, status) {
            *slot = c;
        }
    }
    v
}

/// Builds the promotion play-off of the Swedish Second Division as stage 5: the six section winners (row status 1,
/// `swedish_second_section_places`) in a local list, the round table of stage 5 (`stage_round_table`), the Cup_Stage
/// (`league_cup_stage`: six clubs, stage 5, 1) into slot 5; none: the box at line 0x2e0 (the round table not freed).
/// Otherwise the round table freed, its round drawn (Cup::draw_round `exe::cup_draw_round`(stage, 0)) and the current
/// stage = 5.
/// Original: `SweSecond::create_promotion_play_off_stage` (0x892a10, swe_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_second_create_promotion_play_off_stage(this: usize) {
    let l = League(this);
    let list = swedish_second_section_places(l, 1); // rx09_9: the six section winners
    let (table, rounds, extra) = stage_round_table(l, 5);
    let p = league_cup_stage(l, 6, list.as_ptr() as usize, table, rounds, extra, 5, 1, 0);
    write_usize(l.stages() + 4 * 5, p);
    if read_usize(l.stages() + 4 * 5) == 0 {
        return show_error_at(SWEDISH_SECOND_SOURCE, 0x2e0);
    }
    covered!("rx09_9 swedish second promotion play-off");
    exe::crt_free(table);
    exe::cup_draw_round(read_usize(l.stages() + 4 * 5), 0); // rx09_9: the promotion ties drawn
    l.set_current_stage(5);
}

/// Comparer for `swe_second_create_promotion_play_off_stage`: only the original runs (it allocates and draws); the
/// stage's clubs and the current stage against the planned winners.
pub(crate) unsafe extern "thiscall" fn compare_swe_second_create_promotion_play_off_stage(this: usize) {
    let l = League(this);
    let plan = swedish_second_section_places(l, 1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_SECOND_CREATE_PROMOTION_PLAY_OFF_STAGE)(this);
    compare_league_cup_stage("swe_second_create_promotion_play_off_stage", l, 5, &plan);
}

/// The seed levels of the relegation play-off's 18 clubs (a local array of the original): 2 for the twelve lower
/// division clubs, 1 for the six section runners-up.
pub(crate) const SWEDISH_RELEGATION_PLAY_OFF_SEEDS: [u8; 18] = [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1];

/// The Swedish Lower Division clubs in database order (at most 400): among the first [`G_CLUB_COUNT`] − 2 ×
/// [`G_NATION_COUNT`] clubs, those with a nation (`club::NATION`) and a division whose ids are Sweden's
/// ([`KEY_NATION_SWEDEN`]) and the Lower Division's ([`KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`]).
pub(crate) unsafe fn swedish_lower_division_clubs() -> Vec<usize> {
    let mut v = Vec::new();
    for c in domestic_clubs() {
        let nation = read_usize(c.addr() + club::NATION);
        let division = read_usize(c.addr() + club::DIVISION);
        if nation != 0 && division != 0 && read_usize(division) == read_usize(KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION) && read_usize(nation) == read_usize(KEY_NATION_SWEDEN) {
            v.push(c.addr());
            if v.len() == 0x190 {
                break;
            }
        }
    }
    v
}

/// Builds the relegation play-off of the Swedish Second Division as stage 6: the Swedish Lower Division clubs
/// (`swedish_lower_division_clubs`, in a local array of 400); fewer than 24: the box at line 0x313 and nothing else.
/// Otherwise they are sorted by reputation and the best 72 shuffled (`exe::comp_util_sort_and_shuffle_top_clubs`(list,
/// n, 0x18)); the ids of the first twelve are stored at +0xee (the clubs promoted at the turnover [inference]); the
/// next twelve and the six section runners-up (row status 2, `swedish_second_section_places`) make the stage's list
/// of 18 with the seed levels `SWEDISH_RELEGATION_PLAY_OFF_SEEDS`; the round table of stage 6, the Cup_Stage
/// (`league_cup_stage`: 18 clubs, stage 6, 1, the seeds) into slot 6; none: the box at line 0x33f (the round table not
/// freed). Otherwise its first round set up (Cup::set_up_round `exe::cup_set_up_round`(stage, 0)), the round table
/// freed and the current stage = 6.
/// Original: `SweSecond::create_relegation_play_off_stage` (0x892bb0, swe_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_second_create_relegation_play_off_stage(this: usize) {
    let l = League(this);
    let lower = swedish_lower_division_clubs();
    if lower.len() < 0x18 {
        return show_error_at(SWEDISH_SECOND_SOURCE, 0x313);
    }
    covered!("rx09_9 swedish second relegation play-off");
    let mut all = [0usize; 0x190];
    all[..lower.len()].copy_from_slice(&lower);
    exe::comp_util_sort_and_shuffle_top_clubs(all.as_mut_ptr() as usize, lower.len() as u32, 0x18);
    for k in 0..12 {
        write_usize(this + 0xee + 4 * k, read_usize(all[k])); // +0xee: the twelve promoted club ids
    }
    let mut list = [0usize; 0x12];
    list[..12].copy_from_slice(&all[12..24]); // rx09_9: the next twelve play the runners-up
    list[12..].copy_from_slice(&swedish_second_section_places(l, 2));
    let (table, rounds, extra) = stage_round_table(l, 6);
    let p = league_cup_stage(l, 0x12, list.as_ptr() as usize, table, rounds, extra, 6, 1, SWEDISH_RELEGATION_PLAY_OFF_SEEDS.as_ptr() as usize);
    write_usize(l.stages() + 4 * 6, p);
    if read_usize(l.stages() + 4 * 6) == 0 {
        return show_error_at(SWEDISH_SECOND_SOURCE, 0x33f);
    }
    exe::cup_set_up_round(read_usize(l.stages() + 4 * 6), 0);
    exe::crt_free(table);
    l.set_current_stage(6);
}

/// Comparer for `swe_second_create_relegation_play_off_stage`: only the original runs (it shuffles and allocates); with
/// enough lower division clubs, the stage holds the six runners-up and twelve lower division clubs, the twelve ids at
/// +0xee are lower division clubs outside the stage, and the current stage is 6.
pub(crate) unsafe extern "thiscall" fn compare_swe_second_create_relegation_play_off_stage(this: usize) {
    let l = League(this);
    let lower = swedish_lower_division_clubs();
    let runners_up = swedish_second_section_places(l, 2);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_SECOND_CREATE_RELEGATION_PLAY_OFF_STAGE)(this);
    if lower.len() < 0x18 {
        return;
    }
    let stage = read_usize(l.stages() + 4 * 6);
    let clubs = if stage == 0 { Vec::new() } else { league_cup_stage_clubs(stage) };
    let ids: Vec<u32> = (0..12).map(|k| read_u32(this + 0xee + 4 * k)).collect();
    let in_stage_lower = clubs.iter().filter(|c| lower.contains(c)).count();
    let promoted_ok = ids.iter().all(|&id| lower.iter().any(|&c| read_u32(c) == id) && !clubs.iter().any(|&c| read_u32(c) == id));
    let same = l.current_stage() == 6 && clubs.len() == 0x12 && runners_up.iter().all(|c| clubs.contains(c)) && in_stage_lower == 12 && promoted_ok;
    SCOREBOARD.record(same, || format!("swe_second_create_relegation_play_off_stage({:#x}) current {} clubs {:x?} runners-up {:x?} promoted {:x?}", this, l.current_stage() as i32, clubs,
        runners_up, ids));
}

// ---------- rx10_7: the Portuguese Segunda B constructor, rules and table (por_second_b.cpp) ----------

/// The Portuguese Segunda Divisão B: vtable 0x96e858, the Portuguese discipline rules, two section stages (the Central
/// and South zones), its set_up_rules 0x7d2610, create_table 0x7d2400, create_zone_stage 0x7d2870 and
/// set_predicted_positions 0x7d2cd0, the boxes of por_second_b.cpp at lines 0x47, 0x4e, 0x55, 0x5d and 0x66.
pub(crate) const SEGUNDA_B: DividedLeague = DividedLeague { vtable: 0x96e858, discipline: discipline_rule::PORTUGAL, sections: 2, set_up_rules: 0x7d2610,
    create_table: 0x7d2400, section_stage: 0x7d2870, predicted: 0x7d2cd0, file: 0xa78798, lines: [0x47, 0x4e, 0x55, 0x5d, 0x66] };

/// Rule: the Portuguese Segunda B is a league of the game's year under the Portuguese discipline rules, in three
/// zones (North in its own table, Central and South as stages); with nothing saved, its rules, North table, order,
/// statistics, fixtures, the two zone stages and the predicted positions are made.
///
/// `construct_divided_league` with `SEGUNDA_B` (the original pushes the zone index with the statistics pointer's high
/// bytes; the zone routine reads the byte for its stage slot, but passes the whole dword to virtual
/// `comp_vtable::CREATE_SCHEDULE`, which reads the byte too).
/// Original: `PorSecondB::PorSecondB` (0x7d1920, por_second_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_por_second_b(this: usize, year: u32, record: usize) -> usize {
    covered!("rx10_7 new segunda b");
    construct_divided_league(this, year, record, &SEGUNDA_B)
}

/// Comparer for `construct_por_second_b` (`compare_divided_league_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_por_second_b(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POR_SECOND_B);
    compare_divided_league_ctor("construct_por_second_b", this, year, record, &SEGUNDA_B, || o(this, year, record))
}

/// The rule writes of the Portuguese Segunda B (offset, size, value).
///
/// Two legs, 3 points a win and 1 a draw, category 2, national clubs, tie-breaks 4, 1 and 2, one promoted from each
/// zone to the Liga de Honra (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION` in `league::UPPER_DIVISION_ID`), no play-off,
/// 4 relegated with no league below (−1), `league::SQUAD_FLAGS` = 2, 7 substitutes named and 3 used.
pub(crate) unsafe fn segunda_b_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 4), (0xc6, 1, 1), (0xc7, 1, 2), (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0)];
    v.push((0xc1, 1, 4)); // rx10_7: four go down from each zone
    v.extend_from_slice(&[(0x1c, 4, read_usize(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION) as u32), (0x52, 1, 2), (0x20, 4, 0xffff_ffff), (0x49, 1, 7), (0x4a, 1, 3)]);
    v
}

/// Rule: the Segunda B is played home and away, 3 points a win and 1 a draw; each zone's champion goes up to the Liga
/// de Honra and four go down, with no league below; 7 substitutes named and 3 used.
///
/// The fields of `segunda_b_rules`, then the round table (virtual `comp_vtable::CREATE_SCHEDULE`(−1,
/// &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0)) in `league::ROUND_DATES` (`eng_prm_apply_league_rules`). Returns 1.
/// Original: `PorSecondB::set_up_rules` (0x7d2610, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_set_up_rules(this: usize) -> u32 {
    covered!("rx10_7 segunda b rules");
    eng_prm_apply_league_rules(League(this), &segunda_b_rules())
}

/// Comparer for `por_second_b_set_up_rules`, as a dry run (`eng_prm_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POR_SECOND_B_SET_UP_RULES);
    eng_prm_compare_league_rules("por_second_b_set_up_rules", League(this), segunda_b_rules(), || o(this), || por_second_b_set_up_rules(this))
}

/// The three Segunda B zones (North, Central, South) as division keys.
pub(crate) const SEGUNDA_B_ZONES: [usize; 3] = [KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL,
    KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH];

/// Rule: the Segunda B North has 20 clubs: the Segunda B clubs of the North zone, in database order. In 2001 the
/// clubs of the three old zone divisions are first gathered into the Segunda B, the zone kept as their section.
///
/// `league::CLUB_COUNT` = 20; in 2001 the clubs before the national teams whose division id is one of
/// `SEGUNDA_B_ZONES` get `club::RESERVE_DIVISION` = that division and `club::DIVISION` = this league's record; then
/// `fill_section_table` with the Segunda B (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B`) and the North zone, no B team
/// marks, the boxes at lines 0x192 and 0x1a3. No prize fund. Returns 1 when full.
/// Original: `PorSecondB::create_table` (0x7d2400, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_create_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(0x14); // rx10_7: 20 in each zone
    if l.year() == 0x7d1 {
        covered!("rx10_7 segunda b gathered");
        let mut i = 0i32;
        while i < read_usize(G_CLUB_COUNT) as i32 - 2 * read_usize(G_NATION_COUNT) as i32 {
            let club = Club(read_usize(G_CLUB_TABLE) + i as usize * club::SIZE);
            let d = club.division().addr();
            if d != 0 && SEGUNDA_B_ZONES.iter().any(|&g| read_usize(d) == read_usize(g)) {
                write_usize(club.addr() + club::RESERVE_DIVISION, d);
                write_usize(club.addr() + club::DIVISION, l.competition().addr());
            }
            i += 1;
        }
    }
    fill_section_table(l, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, false, 0xa78798, [0x192, 0x1a3])
}

/// Comparer for `por_second_b_create_table`: only the original (in 2001 it moves clubs), with the plan
/// (`compare_section_table`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POR_SECOND_B_CREATE_TABLE);
    compare_section_table("por_second_b_create_table", this, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, || o(this))
}

// ---------- rx10_8: the Portuguese Segunda B schedule, zone stages and club array (por_second_b.cpp) ----------

/// Rule: the Segunda B schedule, the same for the three zones: 38 rounds from 29 August to 11 June, mostly on
/// weekday 6 [inference: Sunday], some on weekday 5, and two midweek rounds.
///
/// `PorSecondB::create_schedule(stage, &rounds, &extra, &league)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage 2 or
/// above (signed byte): 0 with nothing written. Otherwise league = 1 (if asked), 38 rounds, extra 0x453 for stage −1,
/// 0x457 for stage 0 and 0x456 for any other, all written before the table (`exe::crt_malloc`(0x9a6); none: the box at
/// line 0xb9 and 0); each round's date and its empty match slot (`eng_second_set_league_rounds` with
/// `SEGUNDA_B_ROUNDS` and the year, a word). Returns the table.
/// Original: `PorSecondB::create_schedule` (0x7d1c40, por_second_b.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn por_second_b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let s = stage as u8 as i8;
    if s >= 2 {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0x26;
    *extra = match s {
        -1 => 0x453,
        0 => 0x457,
        _ => 0x456,
    };
    let t = exe::crt_malloc(0x9a6);
    if t == 0 {
        show_error_at(0xa78798, 0xb9);
        return 0;
    }
    covered!("rx10_8 segunda b calendar");
    eng_second_set_league_rounds(t, l.year() as u16 as u32, 0, &SEGUNDA_B_ROUNDS);
    t
}

/// Comparer for `por_second_b_create_schedule` (`compare_section_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POR_SECOND_B_CREATE_SCHEDULE);
    compare_section_schedule("por_second_b_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| por_second_b_create_schedule(this, stage, r, e, l))
}

/// A Segunda B zone stage: 20 clubs of the Segunda B (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B`), the league's own
/// places, no B team marks, the boxes of por_second_b.cpp at lines 0x246, 0x257, 0x264 and 0x26f.
pub(crate) const SEGUNDA_B_ZONE: SectionStage = SectionStage { count: 0x14, division: Some(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B), places: None, mark_b_teams: false,
    file: 0xa78798, lines: [0x246, 0x257, 0x264, 0x26f] };

/// The zone of Segunda B stage k: Central for 0, South for any other.
pub(crate) fn segunda_b_zone(k: u8) -> usize {
    if k == 0 { KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL } else { KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH }
}

/// Rule: the Segunda B Central (stage 0) and South (stage 1) zones are stages of their own, 20 clubs each, home and
/// away, with the league's places (one up, four down).
///
/// `divided_league_section_stage` with `SEGUNDA_B_ZONE` and the zone of `segunda_b_zone(k)` (the index a byte; the round table
/// asked with the whole dword).
/// Original: `PorSecondB::create_zone_stage` (0x7d2870, por_second_b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn por_second_b_create_zone_stage(this: usize, k: u32) {
    covered!("rx10_8 segunda b zone stage");
    divided_league_section_stage(this, k as u8, segunda_b_zone(k as u8), &SEGUNDA_B_ZONE)
}

/// Comparer for `por_second_b_create_zone_stage`: only the original, with the plan (`compare_section_stage`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_create_zone_stage(this: usize, k: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_POR_SECOND_B_CREATE_ZONE_STAGE);
    compare_section_stage("por_second_b_create_zone_stage", this, k as u8, segunda_b_zone(k as u8), &SEGUNDA_B_ZONE, || o(this, k))
}

/// Rule: the Segunda B's club array: 60 places, the North table's 20 clubs first; but both zone stages are copied from
/// index 20 (the South over the Central), so the Central zone's clubs are lost and the last 20 places are never
/// written (a defect of the original).
///
/// `divided_league_club_array` with 60, two sections bounded by this league's own count and the box at line 0x290.
/// Original: `PorSecondB::get_club_array` (0x7d2b80, por_second_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn por_second_b_get_club_array(this: usize, out: *mut usize, count: *mut i16) {
    covered!("rx10_8 segunda b clubs");
    divided_league_club_array(this, out, count, 0x3c, 2, false, 0xa78798, 0x290)
}

/// Comparer for `por_second_b_get_club_array`: side by side (`compare_divided_league_club_array`, the 40 entries the
/// routine writes).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_get_club_array(this: usize, out: *mut usize, count: *mut i16) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut usize, *mut i16)>(IDX_POR_SECOND_B_GET_CLUB_ARRAY);
    compare_divided_league_club_array("por_second_b_get_club_array", this, out, count, 0x28, || o(this, out, count), |a, n| por_second_b_get_club_array(this, a, n))
}

/// The Segunda B rounds (every stage): 38, from 29 August to 11 June, each with one empty match slot.
pub(crate) const SEGUNDA_B_ROUNDS: [EngSecondScheduleRound; 38] = [
    (29, 7, 0, 6, 1, &[(-1, -1, -1)]), // 0: 29 Aug
    (12, 8, 0, 6, 1, &[(-1, -1, -1)]), // 1: 12 Sep
    (26, 8, 0, 6, 1, &[(-1, -1, -1)]), // 2: 26 Sep
    (2, 9, 0, 5, 1, &[(-1, -1, -1)]), // 3: 2 Oct
    (17, 9, 0, 6, 1, &[(-1, -1, -1)]), // 4: 17 Oct
    (24, 9, 0, 6, 1, &[(-1, -1, -1)]), // 5: 24 Oct
    (31, 9, 0, 6, 1, &[(-1, -1, -1)]), // 6: 31 Oct
    (7, 10, 0, 6, 1, &[(-1, -1, -1)]), // 7: 7 Nov
    (21, 10, 0, 6, 1, &[(-1, -1, -1)]), // 8: 21 Nov
    (28, 10, 0, 6, 1, &[(-1, -1, -1)]), // 9: 28 Nov
    (4, 11, 0, 5, 1, &[(-1, -1, -1)]), // 10: 4 Dec
    (8, 11, 0, 2, 2, &[(-1, -1, -1)]), // 11: 8 Dec
    (12, 11, 0, 6, 1, &[(-1, -1, -1)]), // 12: 12 Dec
    (19, 11, 0, 6, 1, &[(-1, -1, -1)]), // 13: 19 Dec
    (2, 0, 1, 6, 1, &[(-1, -1, -1)]), // 14: 2 Jan (+1 year)
    (16, 0, 1, 6, 1, &[(-1, -1, -1)]), // 15: 16 Jan (+1 year)
    (23, 0, 1, 6, 1, &[(-1, -1, -1)]), // 16: 23 Jan (+1 year)
    (30, 0, 1, 6, 1, &[(-1, -1, -1)]), // 17: 30 Jan (+1 year)
    (6, 1, 1, 6, 1, &[(-1, -1, -1)]), // 18: 6 Feb (+1 year)
    (13, 1, 1, 6, 1, &[(-1, -1, -1)]), // 19: 13 Feb (+1 year)
    (20, 1, 1, 6, 1, &[(-1, -1, -1)]), // 20: 20 Feb (+1 year)
    (27, 1, 1, 6, 1, &[(-1, -1, -1)]), // 21: 27 Feb (+1 year)
    (4, 2, 1, 5, 1, &[(-1, -1, -1)]), // 22: 4 Mar (+1 year)
    (12, 2, 1, 6, 1, &[(-1, -1, -1)]), // 23: 12 Mar (+1 year)
    (19, 2, 1, 6, 1, &[(-1, -1, -1)]), // 24: 19 Mar (+1 year)
    (26, 2, 1, 6, 1, &[(-1, -1, -1)]), // 25: 26 Mar (+1 year)
    (2, 3, 1, 6, 1, &[(-1, -1, -1)]), // 26: 2 Apr (+1 year)
    (9, 3, 1, 6, 1, &[(-1, -1, -1)]), // 27: 9 Apr (+1 year)
    (16, 3, 1, 6, 1, &[(-1, -1, -1)]), // 28: 16 Apr (+1 year)
    (22, 3, 1, 5, 1, &[(-1, -1, -1)]), // 29: 22 Apr (+1 year)
    (30, 3, 1, 6, 1, &[(-1, -1, -1)]), // 30: 30 Apr (+1 year)
    (7, 4, 1, 6, 1, &[(-1, -1, -1)]), // 31: 7 May (+1 year)
    (10, 4, 1, 2, 2, &[(-1, -1, -1)]), // 32: 10 May (+1 year)
    (14, 4, 1, 6, 1, &[(-1, -1, -1)]), // 33: 14 May (+1 year)
    (20, 4, 1, 5, 1, &[(-1, -1, -1)]), // 34: 20 May (+1 year)
    (28, 4, 1, 6, 1, &[(-1, -1, -1)]), // 35: 28 May (+1 year)
    (4, 5, 1, 6, 1, &[(-1, -1, -1)]), // 36: 4 Jun (+1 year)
    (11, 5, 1, 6, 1, &[(-1, -1, -1)]), // 37: 11 Jun (+1 year)
];

// ---------- rx10_9: the Portuguese Segunda B predicted positions and season turnover (por_second_b.cpp) ----------

/// Rule: the Segunda B's predicted positions: each zone's clubs by reputation, the best first, placed 1, 4, 7, ...
/// (the three zones get the same places).
///
/// `section_predicted_positions` with two zone stages, step 3 and the boxes of por_second_b.cpp at lines 0x2b7 (no
/// statistics) and 0x2bf (no memory).
/// Original: `PorSecondB::set_predicted_positions` (0x7d2cd0, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_set_predicted_positions(this: usize) {
    covered!("rx10_9 segunda b predicted");
    section_predicted_positions(this, 2, 3, 0xa78798, [0x2b7, 0x2bf]) // rx10_9: places 1, 4, 7...
}

/// Comparer for `por_second_b_set_predicted_positions`: the original, then the copy (`compare_section_predicted`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POR_SECOND_B_SET_PREDICTED_POSITIONS);
    compare_section_predicted("por_second_b_set_predicted_positions", this, 2, || o(this), || por_second_b_set_predicted_positions(this))
}

/// Rule: at the season turn the Segunda B archives the season, clears the North table, the dates and the zone stages,
/// moves the year on and rebuilds the rules, the North table, the order, the fixtures and the two zones; then the
/// predicted positions and the referee renewal.
///
/// `divided_league_turnover` with `SEGUNDA_B` and the boxes of por_second_b.cpp at lines 0x1fe, 0x205, 0x20c and
/// 0x212 (the zone index pushed clean).
/// Original: `PorSecondB::start_new_season` (0x7d26b0, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_start_new_season(this: usize) -> u32 {
    covered!("rx10_9 segunda b turnover");
    divided_league_turnover(this, &SEGUNDA_B, [0x1fe, 0x205, 0x20c, 0x212])
}

/// Comparer for `por_second_b_start_new_season`: only the original (it frees and rebuilds the league); the year must go
/// up by one (`compare_state_league_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POR_SECOND_B_START_NEW_SEASON);
    compare_state_league_new_season("por_second_b_start_new_season", League(this), || o(this))
}

// ---------- rx13_17: the Portuguese Second Division B's exchange with the Third Division and its three zones (por_prm.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\comp\leagues\por_prm.cpp" (the error boxes).
const POR_PRM_CPP: usize = 0xa78724;

/// Whether a club may go up to the Portuguese Second Division B: it has a division and a nation, the nation is Portugal
/// and the division is the Third Division or the generic lower division.
unsafe fn portuguese_second_b_candidate(c: usize) -> bool {
    let d = read_usize(c + club::DIVISION);
    let nation = read_usize(c + club::NATION);
    d != 0 && nation != 0 && read_u32(nation) == read_u32(KEY_NATION_PORTUGAL)
        && (read_u32(d) == read_u32(KEY_CLUB_COMP_PORTUGUESE_THIRD_DIVISION) || read_u32(d) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION))
}

/// rule: at the Portuguese turnover with a played Second Division B, the clubs relegated from it and its two stages go
/// down to the Third Division, and as many Portuguese clubs of the Third Division or the lower division, drawn from the
/// strongest, go up into the Second Division B
///
/// A list of `G_CLUB_COUNT` × 4 bytes (`exe::crt_malloc`; out of memory, the box of por_prm.cpp line 0x2ee) takes, in
/// club table order, every `portuguese_second_b_candidate`; none: the list freed and the box of line 0x301. The Second
/// Division B ([`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B`]) and its stages 0 and 1: every row with
/// `league_table_row::STATUS` 3 goes down (`exe::league_relegate_club_to_division`(this, club, the Third Division's
/// record, 1)), counted in a signed byte. More relegated than candidates: the box of line 0x320 (the list is not freed:
/// a leak of the original). Otherwise `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, relegated) and the first
/// `relegated` entries go up (`exe::league_move_club_to_division`(this, club, the Second Division B record, 1)); the
/// list is freed.
/// Original: `por_prm_exchange_second_b_with_lower` (0x7cff70, por_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_prm_exchange_second_b_with_lower(this: usize) {
    let this = League(this);
    let second_b = League(comp_by_global(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B));
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(POR_PRM_CPP, 0x2ee);
        return;
    }
    let mut n = 0u32;
    for i in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let c = read_usize(G_CLUB_TABLE) + i * club::SIZE;
        if portuguese_second_b_candidate(c) {
            write_usize(list + n as usize * 4, c);
            n += 1;
        }
    }
    if n == 0 {
        exe::crt_free(list);
        show_error_at(POR_PRM_CPP, 0x301);
        return;
    }
    let mut relegated = 0i8;
    for k in -1i8..2 {
        let g = if k < 0 { second_b } else { League(read_usize(second_b.stages() + k as usize * 4)) };
        for r in 0..g.club_count().max(0) as usize {
            let row = g.table() + r * 0x3b;
            if read_u8(row + league_table_row::STATUS) == 3 {
                exe::league_relegate_club_to_division(this, read_usize(row), comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_THIRD_DIVISION), 1);
                relegated = relegated.wrapping_add(1);
            }
        }
    }
    if relegated as i16 > n as u16 as i16 {
        show_error_at(POR_PRM_CPP, 0x320); // the original returns without freeing the list
        return;
    }
    covered!("rx13_17 second division b exchange");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n, relegated as i16 as u16 as u32);
    for k in 0..relegated.max(0) as usize {
        exe::league_move_club_to_division(this, read_usize(list + k * 4), comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B), 1); // rx13_17: one up per relegated
    }
    exe::crt_free(list);
}

/// rule: the Second Division B clubs (up to 60) are dealt into its three zones from south to north by their stadium
/// city: the 20 southernmost to the South zone, the next 20 to the Central zone and the rest to the North zone
///
/// In club table order (stopping at 60), the clubs whose division is the record of the North, Central or South zone or
/// of the Second Division B; `exe::crt_qsort`(list, n, 4, `CLUB_LATITUDE_COMPARE`); entry k's `club::RESERVE_DIVISION`
/// [the dword at +0x60: the zone] becomes the South zone's record (k < 20), the Central's (k < 40) or the North's.
/// Original: `por_prm_assign_second_b_zones` (0x7d0210, por_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_prm_assign_second_b_zones(_this: usize) {
    let (north, central, south) = (comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH),
        comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL), comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH));
    let second_b = comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B);
    let mut list = [0usize; 60];
    let mut n = 0usize;
    let mut i = 0i16;
    while (i as i32) < read_i32(G_CLUB_COUNT) && n < 60 {
        let c = read_usize(G_CLUB_TABLE) + i as u16 as usize * club::SIZE;
        let d = read_usize(c + club::DIVISION);
        if d == south || d == north || d == central || d == second_b {
            list[n] = c;
            n += 1;
        }
        i = i.wrapping_add(1);
    }
    covered!("rx13_17 second division b zones");
    exe::crt_qsort(list.as_mut_ptr() as usize, n as u32, 4, CLUB_LATITUDE_COMPARE);
    for (k, &c) in list[..n].iter().enumerate() {
        let zone = if k < 0x14 { south } else if k < 0x28 { central } else { north }; // rx13_17: south to north
        write_usize(c + club::RESERVE_DIVISION, zone);
    }
}

/// Comparer for `por_prm_exchange_second_b_with_lower`: only the original runs (it draws in the sort and moves clubs);
/// afterwards no relegated row may still hold a club in the Second Division B.
pub(crate) unsafe extern "thiscall" fn compare_por_prm_exchange_second_b_with_lower(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POR_PRM_EXCHANGE_SECOND_B_WITH_LOWER)(this);
    let second_b = League(comp_by_global(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B));
    let record = comp_record_of_key(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B);
    let wrong: Vec<usize> = (-1i8..2).flat_map(|k| {
        let g = if k < 0 { second_b } else { League(read_usize(second_b.stages() + k as usize * 4)) };
        (0..g.club_count().max(0) as usize).map(move |r| g.table() + r * 0x3b)
    }).filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) == record)
        .map(|row| read_usize(row)).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("por_prm_exchange_second_b_with_lower({:#x}) relegated clubs still in the Second Division B: {:x?}", this, wrong));
}

/// Comparer for `por_prm_assign_second_b_zones`: side by side over the +0x60 dword of the clubs it deals (the copy's
/// sort on a copy of the list gives the same order).
pub(crate) unsafe extern "thiscall" fn compare_por_prm_assign_second_b_zones(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POR_PRM_ASSIGN_SECOND_B_ZONES);
    let records = [KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH,
        KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B].map(|k| comp_record_of_key(k));
    let regions: Vec<(usize, usize)> = (0..read_i32(G_CLUB_COUNT).max(0) as usize)
        .map(|i| read_usize(G_CLUB_TABLE) + i * club::SIZE)
        .filter(|&c| records.contains(&read_usize(c + club::DIVISION)))
        .take(60)
        .map(|c| (c + club::RESERVE_DIVISION, 4))
        .collect();
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || por_prm_assign_second_b_zones(this));
    SCOREBOARD.record(equal, || format!("por_prm_assign_second_b_zones {:?}", first_differences(&mo, &mr)));
}
