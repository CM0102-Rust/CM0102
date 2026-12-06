// ---------- sx21_19: the squad limits of Belgian and German matches and who a German club may sign in the second window (belgium_rules.cpp, germany_rules.cpp) ----------

/// Belgium's squad limits of a match: an age rule (byte +6 21) with two players outside it (byte +8).
///
/// `BELGIUM_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff, byte +6 21 and byte +8 2
/// [inference: an age and how many may break it]. The fixture is not read.
/// Original: `BELGIUM_RULES::fill_squad_restrictions` (0x424f80, belgium_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn belgium_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_19 belgium squad limits");
    fill_squad_restrictions_with(out, &[(6, 0x15), (8, 2)]); // sx21_19: two in Belgium
}

/// Comparer for `belgium_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_BELGIUM_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("belgium_rules_fill_squad_restrictions", o, belgium_rules_fill_squad_restrictions, this, fixture, out);
}

/// Germany's squad limits of a match: the non-EU players (byte +5): three in the German Cup, five elsewhere.
///
/// `GERMANY_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit] 3 with a fixture whose `comp_id()` is `KEY_CLUB_COMP_GERMAN_CUP`, else 5.
/// Original: `GERMANY_RULES::fill_squad_restrictions` (0x5e02d0, germany_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn germany_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_19 germany squad limits");
    let cup = fixture != 0 && Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_GERMAN_CUP);
    fill_squad_restrictions_with(out, &[(5, if cup { 3 } else { 5 })]); // sx21_19: three in the German Cup
}

/// Comparer for `germany_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_GERMANY_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("germany_rules_fill_squad_restrictions", o, germany_rules_fill_squad_restrictions, this, fixture, out);
}

/// Whether a club may sign a player under the German rules: outside the windows no (9); in the first window the base
/// rules; in the second window a German club outside the top two divisions may not sign (9), nor buy from a German
/// club of a less reputed division or of none (9), and otherwise the base rules.
///
/// `GERMANY_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Germany. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9 and 0. The date in window 0 (`exe::transfer_window_contains_date` with the table at +4): the base answer
/// (`transfer_rules_can_sign_player`). Not in window 1 (+0xc either): reason 9 and 0. In window 1: a club of the rule
/// set's nation (`transfer_rules::NATION_ID`) with a division other than `KEY_CLUB_COMP_GERMAN_FIRST_DIVISION` and
/// `KEY_CLUB_COMP_GERMAN_SECOND_DIVISION`: 9. A selling club of the buyer's nation, with the buyer in a division, the
/// seller without one or with a division of lower `reputation()`: 9. Otherwise the base answer.
/// Original: `GERMANY_RULES::can_sign_player` (0x5e00e0, germany_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn germany_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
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
    if exe::transfer_window_contains_date(this, date, read_usize(this + 4)) != 0 {
        return transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason);
    }
    if exe::transfer_window_contains_date(this, date, read_usize(this + 4) + 0xc) == 0 {
        return refuse();
    }
    let buyer = Club(club);
    if club != 0 && buyer.nation().addr() == read_usize(this + transfer_rules::NATION_ID) {
        let division = buyer.division().addr();
        if division != 0 && read_u32(division) != read_u32(KEY_CLUB_COMP_GERMAN_FIRST_DIVISION) && read_u32(division) != read_u32(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION) {
            covered!("sx21_19 germany lower division in the second window");
            return refuse(); // sx21_19: only the top two divisions buy in the second window
        }
    }
    let from = Club(seller);
    if seller != 0 && from.nation().addr() == buyer.nation().addr() && buyer.division().addr() != 0
        && (from.division().addr() == 0 || from.division().reputation() < buyer.division().reputation()) {
        covered!("sx21_19 germany from a lower division");
        return refuse();
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `germany_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_GERMANY_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("germany_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || germany_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

// ---------- sx21_29: Belgium's signing and offer checks (belgium_rules.cpp) ----------

/// Whether a club may sign a player under the Belgian rules: the base rules in the first window; in the second, a
/// club may buy from a club of its own nation only when the seller's division is more reputed (or the Belgian First
/// Division); in the third, only First Division clubs may sign, and not from clubs of their own nation.
///
/// `BELGIUM_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Belgium. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. Inside window 0 (`exe::transfer_window_contains_date` with the table at +4): the base answer (`transfer_rules_can_sign_player`). Inside window 1: a
/// free agent, or a seller in `KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION`: the base answer; a seller of the club's nation,
/// with the club in a division, without a division or with a division whose `reputation()` is not above the club's:
/// reason 9; otherwise the base answer. Inside window 2: a club outside the First Division (or without a division), or
/// buying from a club of its own nation: reason 9; otherwise the base answer. Outside the three: reason 9.
/// Original: `BELGIUM_RULES::can_sign_player` (0x424d30, belgium_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn belgium_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let refuse = || {
        if !reason.is_null() {
            *reason = 9;
        }
        0
    };
    let base = || transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason);
    let in_window = |k: usize| exe::transfer_window_contains_date(this, date, read_usize(this + 4) + k * 12) != 0;
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        return refuse();
    }
    if in_window(0) {
        return base();
    }
    let first = |c: Club| c.division().addr() != 0 && read_u32(c.division().addr()) == read_u32(KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION);
    let (buyer, from) = (Club(club), Club(seller));
    if in_window(1) {
        if seller == 0 || first(from) {
            return base();
        }
        if from.nation().addr() == buyer.nation().addr() && buyer.division().addr() != 0
            && (from.division().addr() == 0 || from.division().reputation() <= buyer.division().reputation()) {
            covered!("sx21_29 belgium second window from below");
            return refuse(); // sx21_29: only from a more reputed division
        }
        return base();
    }
    if !in_window(2) {
        return refuse();
    }
    if !first(buyer) || (seller != 0 && from.nation().addr() == buyer.nation().addr()) {
        covered!("sx21_29 belgium third window refused");
        return refuse();
    }
    base()
}

/// Comparer for `belgium_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_BELGIUM_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("belgium_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || belgium_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Belgian rules: the buyer goes through the rule set's own signing
/// check; a seller with exchange players too, as if it were signing the target from the buyer; otherwise the base
/// rules.
///
/// `BELGIUM_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Belgium. The target (`staff_at(offer.target_staff_id())`), his selling club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`; none without a contract or with a contract of type 5, `contract_type()` & 0x3f) and the
/// buyer (`club_at(offer.buyer_club_id())`). The buyer: the rule set's `transfer_rules_vtable::CAN_SIGN_PLAYER` (buyer,
/// target, seller, date, reason). A seller with exchange players (`offer.exchange_players()`): the same check with
/// (seller, target, buyer, date, reason). Otherwise the base answer (`transfer_rules_can_make_offer`).
/// Original: `BELGIUM_RULES::can_make_offer` (0x424eb0, belgium_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn belgium_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let target = staff_at(o.target_staff_id() as isize).addr();
    let c = game_get_contract_and_store(target);
    let seller = if c != 0 && Contract(c).contract_type() & 0x3f != 5 { game_club_of_contract(c).addr() } else { 0 };
    let buyer = club_at(o.buyer_club_id() as isize).addr();
    let sign: unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32 = core::mem::transmute(read_usize(read_usize(this) + transfer_rules_vtable::CAN_SIGN_PLAYER));
    if club == buyer {
        covered!("sx21_29 belgium buyer check");
        return sign(this, buyer, target, seller, date, reason); // sx21_29: the buyer signs the target
    }
    if o.exchange_players().addr() != 0 {
        return sign(this, seller, target, buyer, date, reason);
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `belgium_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_BELGIUM_RULES_CAN_MAKE_OFFER);
    compare_rule_check("belgium_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || belgium_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

// ---------- cx10_10: the progress codes of the Dutch Premier Division and the German Regional League ----------

/// Stores a club's three progress codes in its statistics entry (`store_club_progress`), the play-off codes 16 and 17
/// becoming 15 in the best code and 18 in the worst code; the current code stays.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes; the stage is not read.
/// Original: `HolPrm::set_club_progress` (0x5f87e0, hol_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn hol_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let (mut best, mut worst) = (best as u8, worst as u8);
    if (0x10..=0x11).contains(&best) {
        covered!("cx10_10 dutch play-off best code");
        best = 0xf;
    }
    if (0x10..=0x11).contains(&worst) {
        worst = 0x12;
    }
    store_club_progress(this, club, current as u8, best, worst);
}

/// Stores a club's three progress codes in its statistics entry (`store_club_progress`) as odd values: each code c
/// becomes 2c − 1 (byte arithmetic), the two Regional sections sharing one table of positions.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes; the stage is not read.
/// Original: `GerRegional::set_club_progress` (0x5de2a0, ger_regional.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ger_regional_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let odd = |c: u32| (c as u8).wrapping_mul(2).wrapping_sub(1);
    store_club_progress(this, club, odd(current), odd(best), odd(worst));
}

pub(crate) unsafe extern "thiscall" fn compare_hol_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_HOL_PRM_SET_CLUB_PROGRESS);
    compare_club_progress("hol_prm_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || hol_prm_set_club_progress(this, club, stage, current, best, worst));
}

pub(crate) unsafe extern "thiscall" fn compare_ger_regional_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_GER_REGIONAL_SET_CLUB_PROGRESS);
    compare_club_progress("ger_regional_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ger_regional_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx10_15: the Dutch First Division's progress codes and period winner news ----------

/// The Dutch Premier Division's (Eredivisie) statistics entry of a club, when the club's division is it; else none.
unsafe fn hol_premier_entry(club: usize) -> Option<usize> {
    let id = read_i32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION);
    if read_i32(read_usize(club + club::DIVISION)) != id {
        return None;
    }
    let premier = read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * id as usize);
    Some(exe::comp_stats_find_club_entry(League(premier).comp_stats(), club))
}

/// A play-off code of a Premier Division club: 1 becomes 15 and 2 to 4 become 18; 0 and above 4 stay.
fn hol_premier_play_off_code(c: u8) -> u8 {
    match c {
        1 => 0xf,
        2..=4 => 0x12,
        _ => c,
    }
}

/// Stores a club's three progress codes, by the stage.
///
/// The club's table status (`league_table_row::STATUS` of its row in `league::TABLE`, −1 without a row) is looked up
/// first. In the league (stage −1): a period winner (status 1) is skipped; the best code 2 to 7 becomes 2 and, when the
/// worst code is 2 to 7, it becomes 7. In the play-off groups (stages 4 and 5): a club of the Premier Division
/// (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) has its three codes stored in the Premier Division's statistics
/// (`hol_premier_play_off_code`); a First Division club has each code raised by 1. Other stages store the codes as
/// they come. The entries come from `exe::comp_stats_find_club_entry` (unchecked); the bytes are
/// `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION` and `WORST_POSITION`.
/// Original: `HolFirst::set_club_progress` (0x5f73d0, hol_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn hol_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let l = League(this);
    let mut entry = exe::comp_stats_find_club_entry(l.comp_stats(), club);
    let mut status = 0xffu8;
    for k in 0..l.club_count() {
        let row = l.table() + k as usize * league_table_row::SIZE;
        if read_usize(row + league_table_row::CLUB) == club {
            status = read_u8(row + league_table_row::STATUS);
            break;
        }
    }
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            if status == 1 {
                covered!("cx10_15 dutch period winner skipped");
                return;
            }
            if (2..=7).contains(&best) {
                best = 2;
            }
            if (2..=7).contains(&worst) {
                worst = 7;
            }
        }
        4 | 5 => match hol_premier_entry(club) {
            Some(premier) => {
                covered!("cx10_15 dutch premier club in the play-off");
                entry = premier;
                current = hol_premier_play_off_code(current);
                best = hol_premier_play_off_code(best);
                worst = hol_premier_play_off_code(worst);
            }
            None => {
                current = current.wrapping_add(1);
                best = best.wrapping_add(1);
                worst = worst.wrapping_add(1);
            }
        },
        _ => {}
    }
    let e = CompStatsClub(entry);
    e.set_current_position(current);
    e.set_best_position(best);
    e.set_worst_position(worst);
}

/// Sends the news 0x12 that a club won a period of the First Division (slots: 0 the club id, 1 `period` as a signed
/// byte, 2 the competition id) to the managers of the division (`exe::news_send_to_division_managers` with
/// `league::COMPETITION`).
///
/// SEH frame only for the local news item, no destructor on the normal path. `exe::new_newsitem` (lea ecx, local;
/// push 0; push 0x12 -> thiscall, ret 8), `exe::newsitem_set_slot` (thiscall, ret 8), the sender (ecx = `[G_NEWS]`;
/// push comp; push &local -> thiscall, ret 8).
/// Original: `HolFirst::add_period_winner_news` (0x5f7330, hol_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hol_first_add_period_winner_news(this: usize, club: usize, period: u32) {
    covered!("cx10_15 dutch period winner news");
    let comp = League(this).competition();
    let mut n = [0u8; 0xe0];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x12, 0);
    exe::newsitem_set_slot(p, 0, read_u32(club));
    exe::newsitem_set_slot(p, 1, period as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(p, 2, read_u32(comp.addr()));
    exe::news_send_to_division_managers(read_usize(G_NEWS), p, comp);
}

/// Comparer of the progress codes: side by side over the three progress bytes of the club's entry in this league's
/// statistics and, for a Premier Division club, in the Premier Division's (the play-off stages write there).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_HOL_FIRST_SET_CLUB_PROGRESS);
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let mut regions = vec![(entry + comp_stats_club::CURRENT_POSITION, 3)];
    if let Some(premier) = hol_premier_entry(club).filter(|&e| e != 0) {
        regions.push((premier + comp_stats_club::CURRENT_POSITION, 3));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, stage, current, best, worst),
        || hol_first_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("hol_first_set_club_progress({:#x}, stage {}): original {:x?} copy {:x?}", club, stage as u8 as i8, mo, mr));
}

/// Comparer of the period winner news: it sends news (it cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_add_period_winner_news(this: usize, club: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_HOL_FIRST_ADD_PERIOD_WINNER_NEWS)(this, club, period)
}
