// ---------- sx21_22: Argentina: the daily reset of the window signings, the signing count and who an Argentine club may sign (argentina_rules.cpp) ----------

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

// ---------- sx21_23: Argentina's offer check (argentina_rules.cpp) ----------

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

// ---------- sx21_15: South Korea's squad limits and eligibility, and Argentina's squad limits (korea_rules.cpp, argentina_rules.cpp) ----------

/// South Korea's squad limits of a match: three foreign players (byte +0) in every competition.
///
/// `KOREA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +0 [inference: the foreign
/// limit] 3. The fixture is not read.
/// Original: `KOREA_RULES::fill_squad_restrictions` (0x66e750, korea_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn korea_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_15 korea squad limits");
    fill_squad_restrictions_with(out, &[(0, 3)]); // sx21_15: three foreign players in South Korea
}

/// Comparer for `korea_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_korea_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_KOREA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("korea_rules_fill_squad_restrictions", o, korea_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a South Korean match: the base rules, unchanged.
///
/// `KOREA_RULES::get_ineligibility_code(player, fixture)`: passes both straight to the base answer
/// (`base_ineligibility_code`) and returns its code.
/// Original: `KOREA_RULES::get_ineligibility_code` (0x66e770, korea_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn korea_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    covered!("sx21_15 korea eligibility");
    base_ineligibility_code(this, player, fixture) // sx21_15: the base answer
}

/// Comparer for `korea_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_korea_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_KOREA_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("korea_rules_get_ineligibility_code", o, korea_rules_get_ineligibility_code, this, player, fixture)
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

// ---------- cx02_6: the French cups' bench, home-advantage club and League Cup rounds (fra_cup.cpp, fra_lge_cup.cpp) ----------

/// The French cups' bench rules for a fixture (the Coupe de France and the French League Cup): the final
/// (`fixture::ROUND_NAME` 0x96) names 5 substitutes, other rounds the cup's `SUBSTITUTES_NAMED` (& 0xf), into the low
/// nibble of the fixture's `SQUAD_RULES`; then the cup's `SUBSTITUTIONS_ALLOWED` (& 0xf) into the next nibble, the
/// other bits kept.
/// Original: `FraCup::set_fixture_substitutes` (0x5bb100, fra_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fra_cup_set_fixture_substitutes(this: usize, fixture: usize) {
    let (cup, fixture) = (Cup(this), Fixture(fixture));
    if fixture.round_name() == 0x96 {
        covered!("cx02_6 french cup final bench");
        fixture.set_squad_rules((fixture.squad_rules() & 0xfff5) | 5);
    } else {
        fixture.set_squad_rules((fixture.squad_rules() & 0xfff0) | (cup.substitutes_named() & 0xf) as u16);
    }
    fixture.set_squad_rules((fixture.squad_rules() & 0xff0f) | ((cup.substitutions_allowed() & 0xf) as u16) << 4);
}

/// The club that gets home advantage in a Coupe de France tie because the other plays in a higher division, or 0.
/// Only clubs of the top French tiers count, by their division (`club::DIVISION`, a competition record): with `a` in
/// the First Division, `b` unless it plays in the First or Second Division (a `b` with no division counts as lower);
/// with `a` in the Second Division, `b` when its division's reputation is below the National's; with `a` in the
/// National, `b` when its division's reputation is below the CFA's; otherwise (or `a` with no division) 0.
/// Original: `FraCup::club_in_higher_division` (0x5bb030, fra_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn fra_cup_club_in_higher_division(_this: usize, a: usize, b: usize) -> usize {
    let (da, db) = (Club(a).division(), Club(b).division());
    if da.is_null() {
        return 0;
    }
    let id = read_u32(da.addr());
    let below = |key: usize| db.is_null() || db.reputation() < Competition(comp_record_of(key)).reputation();
    if id == read_u32(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION) {
        covered!("cx02_6 first division club");
        let top = !db.is_null() && (read_u32(db.addr()) == read_u32(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION) || read_u32(db.addr()) == read_u32(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION));
        return if top { 0 } else { b };
    }
    if id == read_u32(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION) {
        return if below(KEY_CLUB_COMP_FRENCH_NATIONAL) { b } else { 0 };
    }
    if id == read_u32(KEY_CLUB_COMP_FRENCH_NATIONAL) {
        return if below(KEY_CLUB_COMP_FRENCH_CFA) { b } else { 0 };
    }
    0
}

/// The French League Cup rounds: a prize fund of 500,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `FraLgeCup::set_up_rounds` (0x5bd5d0, fra_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_lge_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_6 french league cup rounds");
    set_up_prize_rounds(Cup(this), 500_000)
}

/// Comparer for `fra_cup_set_fixture_substitutes`: the fixture's `SQUAD_RULES` word side by side.
pub(crate) unsafe extern "thiscall" fn compare_fra_cup_set_fixture_substitutes(this: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRA_CUP_SET_FIXTURE_SUBSTITUTES);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(fixture + fixture::SQUAD_RULES, 2)], || o(this, fixture), || fra_cup_set_fixture_substitutes(this, fixture));
    SCOREBOARD.record(same, || format!("fra_cup_set_fixture_substitutes({:#x}): original {:x?} rust {:x?}", fixture, mo, mr));
}

compare_value!(compare_fra_cup_club_in_higher_division, fra_cup_club_in_higher_division, IDX_FRA_CUP_CLUB_IN_HIGHER_DIVISION, (a: usize, b: usize) -> usize);

pub(crate) unsafe extern "thiscall" fn compare_fra_lge_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_FRA_LGE_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("fra_lge_cup_set_up_rounds", Cup(this), || o(this), || fra_lge_cup_set_up_rounds(this))
}

// ---------- cx02_7: the Emperor's Cup rounds, the J. League points and the Coppa Italia seeding pots (jap_emp_cup.cpp, kor_league_cup.cpp, ita_cup.cpp) ----------

/// The Emperor's Cup rounds: a prize fund of 7,000,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `JapEmpCup::set_up_rounds` (0x662b00, jap_emp_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn jap_emp_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_7 emperor cup rounds");
    set_up_prize_rounds(Cup(this), 7_000_000)
}

/// The points a club takes from a fixture in the J1, the J2 and the Korean League Cup (the shared virtual): the win
/// points (`WIN_POINTS`) for a win in normal time, 0 for a defeat; level after normal time, with extra time
/// (`MATCH_RULES` bit 2) and a winner there, 2 for the extra-time winner and 0 for the loser; still level, with
/// penalties (bits 0x21) and a winner there, the draw points (`DRAW_POINTS`) for the shoot-out winner and 0 for the
/// loser; otherwise the draw points. The goals are compared as signed bytes. Only al is written: the 3 high bytes of
/// eax are the fixture's address.
/// Original: `KorLeagueCup::points_for_result` (0x66d770, kor_league_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_points_for_result(this: usize, club: usize, fixture: usize) -> u32 {
    let (league, p) = (League(this), Fixture(fixture));
    let (home, away) = (p.home_club(), p.away_club());
    let won = |a: i8, b: i8| (club == home.addr() && a > b) || (club == away.addr() && a < b);
    let rules = league.match_rules() as u8;
    let v = if p.home_goals() != p.away_goals() {
        if won(p.home_goals(), p.away_goals()) { league.win_points() } else { 0 }
    } else if rules & 2 != 0 && p.home_goals_extra_time() != p.away_goals_extra_time() {
        covered!("cx02_7 j league extra time");
        if won(p.home_goals_extra_time(), p.away_goals_extra_time()) { 2 } else { 0 }
    } else if rules & 0x21 != 0 && p.home_penalties() != p.away_penalties() {
        if won(p.home_penalties(), p.away_penalties()) { league.draw_points() } else { 0 }
    } else {
        league.draw_points()
    };
    (fixture as u32 & 0xffff_ff00) | v as u32
}

/// The Coppa Italia seeding pot of a club, from its last season (`club::LAST_DIVISION`, `club::LAST_POSITION` as a
/// signed byte) and its division: 4 for 3rd to 6th in Serie B, or relegated from Serie A into Serie B; 3 for 7th to
/// 14th in Serie B; 2 for 15th to 18th in Serie B, or a Serie B club that came from a division other than Serie B and
/// Serie A (promoted); 1 otherwise (and without a last division).
unsafe fn coppa_italia_seeding_pot(club: Club) -> i8 {
    let last = club.last_division();
    if last.is_null() {
        return 1;
    }
    let (serie_a, serie_b) = (read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_A), read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_B));
    let (id, position) = (read_u32(last.addr()), club.last_position() as i8);
    let division = club.division();
    if (id == serie_b && (3..=6).contains(&position)) || (id == serie_a && read_u32(division.addr()) == serie_b) {
        return 4;
    }
    if id == serie_b && (7..=14).contains(&position) {
        return 3;
    }
    if (id == serie_b && (15..=18).contains(&position)) || (read_u32(division.addr()) == serie_b && last.addr() != division.addr() && id != serie_a) {
        return 2;
    }
    1
}

/// qsort callback ordering the Coppa Italia entrants by seeding pot (`coppa_italia_seeding_pot`): pot of a − pot of b.
/// Original: `compare_clubs_by_seeding_pot` (0x640590, ita_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_clubs_by_seeding_pot(a: *const usize, b: *const usize) -> i32 {
    let (pa, pb) = (coppa_italia_seeding_pot(Club(*a)), coppa_italia_seeding_pot(Club(*b)));
    if pa == 4 {
        covered!("cx02_7 coppa italia pot 4");
    }
    pa as i32 - pb as i32
}

pub(crate) unsafe extern "thiscall" fn compare_jap_emp_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_JAP_EMP_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("jap_emp_cup_set_up_rounds", Cup(this), || o(this), || jap_emp_cup_set_up_rounds(this))
}

/// Comparer for `kor_league_cup_points_for_result`: the query only reads; the returned byte (the caller reads al) must
/// match.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_points_for_result(this: usize, club: usize, fixture: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_KOR_LEAGUE_CUP_POINTS_FOR_RESULT)(this, club, fixture);
    let c = kor_league_cup_points_for_result(this, club, fixture);
    SCOREBOARD.record(r as u8 == c as u8, || format!("kor_league_cup_points_for_result({:#x}, {:#x}) original {} copy {}", club, fixture, r as u8, c as u8));
    r
}

compare_order!(compare_compare_clubs_by_seeding_pot, compare_clubs_by_seeding_pot, IDX_COMPARE_CLUBS_BY_SEEDING_POT);

// ---------- cx02_23: the Korean League Cup predicted positions, progress codes and fate news (kor_league_cup.cpp) ----------

/// The Korean League Cup predicted positions: `italian_cup_predicted_positions` with the knockout at stage 1, bands of
/// 2 and the boxes at lines 0x38d and 0x395 of kor_league_cup.cpp (checked instruction by instruction against
/// WelPrmCup::set_predicted_positions: only the file and the lines change).
/// Original: `KorLeagueCup::set_predicted_positions` (0x66d3a0, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_set_predicted_positions(this: usize) {
    italian_cup_predicted_positions(this, 0x9eb15c, (0x38d, 0x395), 1, 2, "cx02_23 korean league cup predicted")
}

/// The Korean League Cup: two groups (stage 0); the group places 1 to 5 become 1, 1 (the worst, 3), 5, 7 and 9.
pub(crate) const KOREAN_LEAGUE_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 1, current: &[1, 1, 5, 7, 9], best: &[1, 1, 5, 7, 9], worst: &[3, 3, 5, 7, 9] };

/// The Korean League Cup progress codes (`set_group_cup_club_progress` with `KOREAN_LEAGUE_CUP_PROGRESS`).
/// Original: `KorLeagueCup::set_club_progress` (0x66d650, kor_league_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &KOREAN_LEAGUE_CUP_PROGRESS)
}

/// The Korean League Cup fate news: `group_cup_fate_news_text` with the knockout at stage 1 and "through to semi
/// finals" (0x9a7dac).
/// Original: `KorLeagueCup::build_fate_news_text` (0x66c650, kor_league_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn kor_league_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 1, 0x9a7dac)
}

pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_KOR_LEAGUE_CUP_SET_PREDICTED_POSITIONS);
    compare_italian_cup_predicted("kor_league_cup_set_predicted_positions", this, kor_league_cup_set_predicted_positions, || o(this));
}

pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_KOR_LEAGUE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("kor_league_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || kor_league_cup_set_club_progress(this, club, stage, current, best, worst));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("kor_league_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_KOR_LEAGUE_CUP_BUILD_FATE_NEWS_TEXT), kor_league_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 1)
}

// ---------- cx03_13: the round set-up of the super cups and of the Asian club cups, and the Asian Super Cup's day (spa_super.cpp, asia_cup_winner.cpp, asia_super_cup.cpp) ----------

/// The rounds of the Spanish Super Cup and of the 22 other cups that share the virtual (mostly the super cups): only the
/// round table (`build_cup_round_table_by_vtable`, the prize fund left as it is). Returns 1.
/// Original: `SpaSuper::set_up_rounds` (0x858e70, spa_super.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_super_set_up_rounds(this: usize) -> i32 {
    covered!("cx03_13 cup rounds without a prize fund");
    build_cup_round_table_by_vtable(Cup(this));
    1
}

/// The rounds of the Asian Cup Winners' Cup and of the Asian Club Championship (the same virtual): a prize fund of
/// 4,000,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `AsiaCupWinner::set_up_rounds` (0x40d800, asia_cup_winner.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_cup_winner_set_up_rounds(this: usize) -> i32 {
    covered!("cx03_13 asian club cup rounds");
    set_up_prize_rounds(Cup(this), 4_000_000)
}

/// rule: the Asian Super Cup starts its next edition on 25 June (month 5 counted from 0) once the current one is over;
/// then the cup's day (`update_cup_with_turnover_on`).
/// Original: `AsiaSuperCup::update_for_date` (0x410e20, asia_super_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn asia_super_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    update_cup_with_turnover_on(Cup(this), today, stage, 0x19, 5, "cx03_13 asian super cup next edition") // cx03_13: the Asian Super Cup on 25 June
}

pub(crate) unsafe extern "thiscall" fn compare_spa_super_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_SPA_SUPER_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("spa_super_set_up_rounds", Cup(this), || o(this), || spa_super_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_asia_cup_winner_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_ASIA_CUP_WINNER_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("asia_cup_winner_set_up_rounds", Cup(this), || o(this), || asia_cup_winner_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_asia_super_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_ASIA_SUPER_CUP_UPDATE_FOR_DATE);
    compare_update_cup_with_turnover_on("asia_super_cup_update_for_date", Cup(this), today, stage, 0x19, 5, || o(this, today, stage))
}

// ---------- sbE_12: the Spanish B team clashes at the turnover; the mould of the Spanish and Portuguese ones (spa_first.cpp) ----------

/// A nation's B team rule at the turnover: the second division, the division below it played in groups (the league
/// itself for the first group and its stages 0, 1, ... for the others) and the boxes of its source file (the second
/// division row missing, a group row missing in the top division's pass and in the second division's pass).
pub(crate) struct BTeamLimits {
    pub(crate) second_key: usize,
    pub(crate) groups_key: usize,
    pub(crate) group_keys: &'static [usize],
    pub(crate) file: usize,
    pub(crate) rows: [u32; 3],
}

/// The Spanish B team rule: the Second Division, Segunda B in groups 1 to 4, spa_first.cpp.
pub(crate) const SPANISH_B_TEAM_LIMITS: BTeamLimits = BTeamLimits {
    second_key: KEY_CLUB_COMP_SPANISH_SECOND_DIVISION,
    groups_key: KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B,
    group_keys: &[KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B1, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B2, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B3, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B4],
    file: 0xa82844,
    rows: [0x4c1, 0x4fc, 0x52e],
};

/// The leagues of the groups of `p` (the groups' league for the first, its stage k − 1 for group k).
unsafe fn b_team_group_leagues(p: &BTeamLimits) -> Vec<League> {
    let b = League(comp_by_global(p.groups_key));
    (0..p.group_keys.len()).map(|k| if k == 0 { b } else { League(read_usize(b.stages() + 4 * (k - 1))) }).collect()
}

/// The index of the group whose key has the id of the club's reserve division (`club::RESERVE_DIVISION`, read without a
/// null check), or None.
unsafe fn b_team_group_of(p: &BTeamLimits, club: usize) -> Option<usize> {
    let id = read_u32(read_usize(club + club::RESERVE_DIVISION));
    p.group_keys.iter().position(|&key| id == read_u32(key))
}

/// The body of the Spanish and Portuguese B team rules (`BTeamLimits`).
///
/// The top division's rows (16-bit index): a partner (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl) with the
/// flag not 0 and a division. In the second division: its row there (League::find_club_row(partner, 0); none: the box
/// `rows[0]`); not already 3: a promoted one (status 0) counts a place to hand over; with the senior club relegated (3)
/// the row gets 0xfb, the second division sends the override news
/// (`exe::comp_send_promotion_relegation_override_news`(the second division; this competition, partner, club, 1)) and
/// one more club is saved, otherwise the row gets 0xfe. In the groups' division (with a reserve division) and the senior
/// club relegated: its row in its group (`b_team_group_of`; with no group the row of the last lookup is kept, at first
/// the last group's object itself: a defect of the original; none: the box `rows[1]`); not 3: a promoted one counts a
/// place for its group, and the row gets 0xfe.
///
/// The second division's rows (index in a dword): a partner in the groups' division with a reserve division: its group
/// row (as above; the box `rows[2]`); not 3: a promoted one counts for its group; with the senior club relegated (3) the
/// row gets 3 and the groups' division sends the override news (this competition, partner, club, 1), otherwise 0xfe.
///
/// Then, in the second division's rows while places or saves remain: an undecided row (0xff) takes a held-back place
/// (0); otherwise a relegated row (3) is saved (0xfe). In each group, its undecided rows take its places. Last, the
/// second division's rows marked 0xfb become 3.
pub(crate) unsafe fn resolve_b_team_clashes(this: League, p: &BTeamLimits) {
    let second = League(comp_by_global(p.second_key));
    let groups = b_team_group_leagues(p);
    let mut freed = vec![0i8; groups.len()];
    let (mut held, mut saved) = (0i8, 0i8);
    let mut found = groups[groups.len() - 1].addr(); // the original's register, kept from one lookup to the next
    let mut flag: u32 = 0;
    let status = |row: usize| read_u8(row + league_table_row::STATUS);
    let count_place = |freed: &mut Vec<i8>, partner: usize| {
        if let Some(g) = b_team_group_of(p, partner) {
            freed[g] += 1;
        }
    };
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = this.table() + k as usize * league_table_row::SIZE;
        let club = read_usize(row);
        k += 1;
        let partner = exe::club_get_linked_b_team(club, &mut flag, 1);
        if partner == 0 || flag == 0 || read_usize(partner + club::DIVISION) == 0 {
            continue;
        }
        let division = read_u32(read_usize(partner + club::DIVISION));
        if division == read_u32(p.second_key) {
            found = exe::league_find_club_row(second, partner, 0);
            if found == 0 {
                show_error_at(p.file, p.rows[0]);
                continue;
            }
            if status(found) == 3 {
                continue;
            }
            if status(found) == 0 {
                held += 1;
            }
            if status(row) == 3 {
                covered!("sbE_12 b team down with its senior club");
                write_u8(found + league_table_row::STATUS, 0xfb); // sbE_12: down with the senior club
                exe::comp_send_promotion_relegation_override_news(second, this.competition(), partner, club, 1);
                saved += 1;
            } else {
                write_u8(found + league_table_row::STATUS, 0xfe);
            }
            continue;
        }
        if read_usize(partner + club::RESERVE_DIVISION) == 0 || division != read_u32(p.groups_key) || status(row) != 3 {
            continue;
        }
        if let Some(g) = b_team_group_of(p, partner) {
            found = exe::league_find_club_row(groups[g], partner, 0);
        }
        if found == 0 {
            show_error_at(p.file, p.rows[1]);
            continue;
        }
        if status(found) == 3 {
            continue;
        }
        if status(found) == 0 {
            count_place(&mut freed, partner);
        }
        write_u8(found + league_table_row::STATUS, 0xfe);
    }
    let mut k: i32 = 0;
    while (k as i16) < second.club_count() {
        let row = second.table() + k as i16 as usize * league_table_row::SIZE;
        let club = read_usize(row);
        k += 1;
        let partner = exe::club_get_linked_b_team(club, &mut flag, 1);
        if partner == 0 || flag == 0 || read_usize(partner + club::DIVISION) == 0 || read_usize(partner + club::RESERVE_DIVISION) == 0
            || read_u32(read_usize(partner + club::DIVISION)) != read_u32(p.groups_key) {
            continue;
        }
        if let Some(g) = b_team_group_of(p, partner) {
            found = exe::league_find_club_row(groups[g], partner, 0);
        }
        if found == 0 {
            show_error_at(p.file, p.rows[2]);
            continue;
        }
        if status(found) == 3 {
            continue;
        }
        if status(found) == 0 {
            count_place(&mut freed, partner);
        }
        if status(row) == 3 {
            covered!("sbE_12 group b team down");
            write_u8(found + league_table_row::STATUS, 3);
            exe::comp_send_promotion_relegation_override_news(groups[0], this.competition(), partner, club, 1);
        } else {
            write_u8(found + league_table_row::STATUS, 0xfe);
        }
    }
    let mut k: i16 = 0;
    while k < second.club_count() && (held != 0 || saved != 0) {
        let row = second.table() + k as usize * league_table_row::SIZE;
        if held != 0 && status(row) == 0xff {
            write_u8(row + league_table_row::STATUS, 0); // sbE_12: the place handed over
            held -= 1;
        } else if saved != 0 && status(row) == 3 {
            write_u8(row + league_table_row::STATUS, 0xfe);
            saved -= 1;
        }
        k += 1;
    }
    for (g, &league) in groups.iter().enumerate() {
        let mut places = freed[g];
        let mut k: i16 = 0;
        while k < league.club_count() && places != 0 {
            let row = league.table() + k as usize * league_table_row::SIZE;
            if status(row) == 0xff {
                write_u8(row + league_table_row::STATUS, 0);
                places -= 1;
            }
            k += 1;
        }
    }
    let mut k: i16 = 0;
    while k < second.club_count() {
        let row = second.table() + k as usize * league_table_row::SIZE;
        if status(row) == 0xfb {
            write_u8(row + league_table_row::STATUS, 3);
        }
        k += 1;
    }
}

/// Comparer body of the B team rules: only the original runs (it marks rows and sends news); afterwards no second
/// division row may be left with the temporary mark 0xfb.
pub(crate) unsafe fn compare_b_team_clashes(name: &str, p: &BTeamLimits, original: impl FnOnce()) {
    original();
    let second = League(comp_by_global(p.second_key));
    let marked = (0..second.club_count().max(0) as usize).filter(|&k| read_u8(second.table() + k * league_table_row::SIZE + league_table_row::STATUS) == 0xfb).count();
    SCOREBOARD.record(marked == 0, || format!("{}: {} rows left marked 0xfb", name, marked));
}

/// Rule: at the Spanish turnover with Segunda B, no B team may end in the same division as its senior club. A B team
/// in the Second Division whose senior club goes down from the First is relegated with it (with the news); one that
/// would go up is held back, and its place goes to the next undecided club. A Segunda B team whose senior club goes down
/// from the First (or is in the Second) is held back from promotion (or, when the senior club comes down to Segunda B,
/// relegated with the news); its group's promotion place goes to the next undecided club. Each B team relegated from
/// the Second Division saves one relegated club.
///
/// `resolve_b_team_clashes` with `SPANISH_B_TEAM_LIMITS` (Segunda B in groups 1 to 4; the spa_first.cpp (0xa82844) boxes
/// at lines 0x4c1, 0x4fc and 0x52e).
/// Original: `SpaFirst::resolve_b_team_clashes` (0x850970, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_resolve_b_team_clashes(this: usize) {
    resolve_b_team_clashes(League(this), &SPANISH_B_TEAM_LIMITS);
}

/// Comparer for `spa_first_resolve_b_team_clashes` (`compare_b_team_clashes`).
pub(crate) unsafe extern "thiscall" fn compare_spa_first_resolve_b_team_clashes(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SPA_FIRST_RESOLVE_B_TEAM_CLASHES);
    compare_b_team_clashes("spa_first_resolve_b_team_clashes", &SPANISH_B_TEAM_LIMITS, || o(this));
}
