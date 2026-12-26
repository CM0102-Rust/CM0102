use super::*;

/// Fills the match record as seen by the club: date, fixture id, competition, venue, club, opponent and goals for and
/// against (the extra-time score, if any).
///
/// `fill_match_record_from_fixture(game, club, out)`, from the tactic statistics (`record_tactic_result`, at the end of
/// each match without a human) and from the records. Null match, club or output: the box (lines 0x29, 0x31, 0x39) and
/// 0. Otherwise the date (+0, `exe::date_operator_3d` of the Date(day `.day()`, year `.year()`) from `exe::new_date`),
/// +8 the match id (+0), `club_match_record::ROUND_PREFIX` word `.round_prefix()`, `club_match_record::ROUND_NAME` word
/// `.round_name()`, `club_match_record::VENUE` the side (`exe::comp_util_get_fixture_venue_side`, cdecl(club, match)),
/// `club_match_record::CLUB_ID` the club id, `club_match_record::MATCH_STATS_SLOT` the match's `.match_stats_slot()`;
/// home side (`.home_club()`): `club_match_record::OPPONENT_ID` the match's `.away_club_id()` and the score
/// (`club_match_record::GOALS_FOR` for, `club_match_record::GOALS_AGAINST` against) from the extra-time one
/// (`.home_goals_extra_time()`/`.away_goals_extra_time()`) if it is not negative, otherwise the normal one
/// (`.home_goals()`/`.away_goals()`); away side: `club_match_record::OPPONENT_ID` the `.home_club_id()` and the score
/// reversed. Returns 1.
/// Original: `fill_match_record_from_fixture` (0x7e4750, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn fill_match_record_from_fixture(game: usize, club: usize, out: usize) -> u32 {
    let game = Fixture(game);
    if game.is_null() {
        show_error_at(0xa7a088, 0x29);
        return 0;
    }
    if club == 0 {
        show_error_at(0xa7a088, 0x31);
        return 0;
    }
    if out == 0 {
        show_error_at(0xa7a088, 0x39);
        return 0;
    }
    let (mut t0, mut t1) = ([0u8; 8], [0u8; 8]);
    let (p0, p1) = (t0.as_mut_ptr() as usize, t1.as_mut_ptr() as usize);
    let d = exe::new_date(p0, game.day() as u32, game.year() as u32);
    exe::date_operator_3d(out, p1, d);
    core::ptr::write_unaligned(((out + 8) as *mut u8) as *mut u32, read_u32(game.addr()));
    core::ptr::write_unaligned(((out + club_match_record::ROUND_PREFIX) as *mut u8) as *mut u16, game.round_prefix() as u16);
    core::ptr::write_unaligned(((out + club_match_record::ROUND_NAME) as *mut u8) as *mut u16, game.round_name() as u16);
    *((out + club_match_record::VENUE) as *mut u8) = exe::comp_util_get_fixture_venue_side(club, game);
    core::ptr::write_unaligned(((out + club_match_record::CLUB_ID) as *mut u8) as *mut u32, read_u32(club));
    core::ptr::write_unaligned(((out + club_match_record::MATCH_STATS_SLOT) as *mut u8) as *mut u32, game.match_stats_slot() as u32);
    if club as u32 == (game.home_club().addr() as u32) { // cpz7: the club is the home team
        core::ptr::write_unaligned(((out + club_match_record::OPPONENT_ID) as *mut u8) as *mut u32, game.away_club_id() as u32);
        if (game.home_goals_extra_time() as u8) as i8 > -1 {
            *((out + club_match_record::GOALS_FOR) as *mut u8) = game.home_goals_extra_time() as u8;
            *((out + club_match_record::GOALS_AGAINST) as *mut u8) = game.away_goals_extra_time() as u8;
        } else {
            covered!("cpz_7 home side score");
            *((out + club_match_record::GOALS_FOR) as *mut u8) = game.home_goals() as u8; // cpz7: the home team goals
            *((out + club_match_record::GOALS_AGAINST) as *mut u8) = game.away_goals() as u8;
        }
    } else {
        core::ptr::write_unaligned(((out + club_match_record::OPPONENT_ID) as *mut u8) as *mut u32, game.home_club_id() as u32);
        if (game.away_goals_extra_time() as u8) as i8 > -1 {
            *((out + club_match_record::GOALS_FOR) as *mut u8) = game.away_goals_extra_time() as u8;
            *((out + club_match_record::GOALS_AGAINST) as *mut u8) = game.home_goals_extra_time() as u8;
        } else {
            covered!("cpz_7 away side score");
            *((out + club_match_record::GOALS_FOR) as *mut u8) = game.away_goals() as u8;
            *((out + club_match_record::GOALS_AGAINST) as *mut u8) = game.home_goals() as u8; // cpz7: the goals conceded by the away team
        }
    }
    1
}

/// Name id (+0x33 of a name record), or -1 without name.
pub(crate) unsafe fn name_id(p: u32) -> u32 {
    if p != 0 { read_u32(p as usize + names::ID) } else { u32::MAX }
}

/// Stores the three name ids (−1 when missing), the person's id and birth date in a compact reference.
///
/// `fill_staff_name_ref(person, out)`, from the club and competition records, the suspension news, the award and the
/// player search. Null person or output: the box (lines 0x80, 0x88) and 0. Otherwise +0, +4, +8 the name ids
/// (`staff::FIRST_NAME` and the two after it; −1 with no name), `record_holder::STAFF_ID` the person's id and
/// `record_holder::DATE` the birth date (`staff::DATE_OF_BIRTH`, `exe::date_operator_3d`); returns 1.
/// Original: `fill_staff_name_ref` (0x7e4920, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn fill_staff_name_ref(person: usize, out: usize) -> u32 {
    let person = Staff(person);
    if person.is_null() {
        show_error_at(0xa7a088, 0x80);
        return 0;
    }
    if out == 0 {
        show_error_at(0xa7a088, 0x88);
        return 0;
    }
    for k in 0..3 {
        write_u32(out + 4 * k, name_id(read_u32(person.addr() + staff::FIRST_NAME + 4 * k)));
    }
    write_u32(out + record_holder::STAFF_ID, read_u32(person.addr()));
    let mut t = [0u8; 8];
    exe::date_operator_3d(out + record_holder::DATE, t.as_mut_ptr() as usize, person.addr() + staff::DATE_OF_BIRTH);
    1
}

/// Returns the result code of the record: 3 win, 2 score draw, 1 goalless draw, −3 defeat.
///
/// `match_record_result_code(record)`, from the competition statistics (`exe::comp_stats_record_match_result`, on each
/// match). Null record: the box (line 0x25a) and 0. For (`club_match_record::GOALS_FOR`) > against
/// (`club_match_record::GOALS_AGAINST`), signed: 3; draw with goals: 2; goalless draw: 1; defeat: −3 (only the byte
/// counts: the caller reads al).
/// Original: `match_record_result_code` (0x7e56d0, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn match_record_result_code(record: usize) -> u8 {
    if record == 0 {
        show_error_at(0xa7a088, 0x25a);
        return 0;
    }
    let (p, c) = (read_u8(record + club_match_record::GOALS_FOR) as i8, read_u8(record + club_match_record::GOALS_AGAINST) as i8);
    if p > c {
        3
    } else if p == c && p > 0 {
        2
    } else if p == c {
        1
    } else {
        (-3i8) as u8
    }
}

/// Body of Staff_Records::add_year_award_record (`add_year_award_record`); without gravar (the comparer's copy) skips the history file
/// entry.
pub(crate) unsafe fn add_year_award(this: usize, p: Staff, club: usize, prize: usize, a4: u32, a5: u32, credito: u32, write: bool) {
    let mut e = history_entry();
    stamp_game_date(e.as_mut_ptr());
    e[0xc] = 0x34;
    put_i32(&mut e, 8, if club != 0 { read_usize(club) as i32 } else { -1 });
    put_i32(&mut e, 0xd, read_usize(prize) as i32);
    put_i32(&mut e, 0x11, (a4 & 0xffff) as i32);
    put_i32(&mut e, 0x15, a5 as u8 as i8 as i32);
    put_i32(&mut e, 0x19, credito as u8 as i8 as i32);
    append_person_history_by_id(write, this, read_usize(p.addr()), &e);
    let (t3d, t28) = (p.job_for_club(), p.job_for_nation());
    if t3d == 5 || t3d == 0xc || t28 == 5 || t28 == 0xc {
        let r = ManagerRecord(staff_records_manager_record(this, p));
        if !r.is_null() {
            covered!("cpy_10 manager award");
            let a = (r.addr() + manager_record::AWARDS) as *mut u16;
            core::ptr::write_unaligned(a, core::ptr::read_unaligned(a).wrapping_add(1));
        }
        return;
    }
    if p.player().is_null() {
        return;
    }
    let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p));
    write_usize(G_CONTRACT_LOOKUP_RESULT, c.addr());
    if c.is_null() || c.contract_type() & 0x3f == 5 {
        return;
    }
    if read_usize(G_CLUB_TABLE).wrapping_add(c.club().wrapping_mul(club::SIZE)) == 0 {
        return;
    }
    let k = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), p, contract_club_except_type5(p)));
    if k.is_null() {
        return;
    }
    if read_usize(G_TRANSFER_MANAGER) != 0 {
        if exe::date_days_since(G_CURRENT_DATE, (k.date_started()) as u32, read_usize(k.addr() + contract::DATE_STARTED + 4) as u32) > 0x12c { // cpy10: mais de 300 dias
            let owner = contract_club_except_type5(p);
            let x = ShortlistSlot(exe::shortlist_manager_find_club_shortlist_entry(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), owner, p, 0, 0));
            if !x.is_null() && x.target_staff_id() == read_usize(p.addr()) {
                covered!("cpy_10 renewal");
                offer_renewal(p.addr());
            }
        }
    }
    if credito as u8 != 1 {
        covered!("cpy_10 without credit");
        return; // cpy10: só o creditado
    }
    if (k.grievances() as usize) != 0 {
        return;
    }
    let v59 = (p.loyalty() as u8) as i8;
    if v59 <= 0xf { // cpy10: o +0x59
        return;
    }
    if (p.professionalism() as u8) as i8 <= 0xa {
        return;
    }
    covered!("cpy_10 thanks draw");
    if random(v59 as i32) <= 5 {
        return;
    }
    exe::news_post_player_credits_manager_for_award(p, club, prize);
}

/// Tells whether the match record is a win by a larger margin than the other one, or the same margin with more goals
/// scored.
///
/// `match_record_is_bigger_win(a, b)`, from the club records after each match (0x444930) and from the competition ones
/// (0x49fb93): 1 if `a` is a win (goals `club_match_record::GOALS_FOR` > `club_match_record::GOALS_AGAINST`, signed
/// bytes) by a larger margin than that of `b`, or equal with more goals scored. Null record: the error box
/// (`record_utils.cpp 169`) and 0.
/// Original: `match_record_is_bigger_win` (0x7e4a30, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn match_record_is_bigger_win(a: usize, b: usize) -> u32 {
    if a == 0 || b == 0 {
        show_error_at(RECORD_UTILS_CPP, 0xa9);
        return 0;
    }
    let (fa, sa, fb, signed_byte_at) = (read_u8(a + club_match_record::GOALS_FOR) as i8, read_u8(a + club_match_record::GOALS_AGAINST) as i8, read_u8(b + club_match_record::GOALS_FOR) as i8, read_u8(b + club_match_record::GOALS_AGAINST) as i8);
    if fa <= sa {
        return 0;
    }
    let (da, db) = (fa as i32 - sa as i32, fb as i32 - signed_byte_at as i32);
    (da > db || (da == db && fa > fb)) as u32
}

/// Tells whether the match record is a defeat by a larger margin than the other one, or the same margin with more goals
/// conceded.
///
/// `match_record_is_bigger_defeat(a, b)`, from the club records after each match (0x444930): 1 if `a` is a defeat
/// (`club_match_record::GOALS_FOR` < `club_match_record::GOALS_AGAINST`) by a larger margin than that of `b`, or equal
/// with more goals conceded. Null record: the error box (`record_utils.cpp 216`) and 0.
/// Original: `match_record_is_bigger_defeat` (0x7e4b00, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn match_record_is_bigger_defeat(a: usize, b: usize) -> u32 {
    if a == 0 || b == 0 {
        show_error_at(RECORD_UTILS_CPP, 0xd8);
        return 0;
    }
    let (fa, sa, fb, signed_byte_at) = (read_u8(a + club_match_record::GOALS_FOR) as i8, read_u8(a + club_match_record::GOALS_AGAINST) as i8, read_u8(b + club_match_record::GOALS_FOR) as i8, read_u8(b + club_match_record::GOALS_AGAINST) as i8);
    if fa >= sa {
        return 0;
    }
    let (da, db) = (sa as i32 - fa as i32, signed_byte_at as i32 - fb as i32);
    (da > db || (da == db && sa > signed_byte_at)) as u32
}

/// Rule: the treatment confirm screen opens for a player with a club: a leave of absence when asked, otherwise the
/// treatment of his recurring injury type.
///
/// `open_treatment_confirm_screen(person, leave)`: nothing with no person or no `staff::CLUB_JOB`. `open_screen` with
/// the builder 0x7e5c00, the handler 0x7e5e30, single instance, the no-op leave routine 0x5a8f60 and 0; when it opens,
/// the kind: 'Q' with `leave` (a char), otherwise `Injury::get_recurring_injury_type(person)` on `G_INJURY` − 0xb
/// through `TREATMENT_CASE` ('N', 'O' or 'M'; outside 0..0x30 'M'). Parameter 0 = the person's id, 1 = the kind
/// (sign-extended), 2 = the club's id.
/// Original: `open_treatment_confirm_screen` (0x7e5b10, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn open_treatment_confirm_screen(person: usize, leave: u32) {
    let person = Staff(person);
    if person.is_null() || person.club_job().addr() == 0 {
        return;
    }
    if exe::screenmanager_open_screen(G_SCREEN_MANAGER, 0x7e5c00usize, 0x7e5e30usize, 1, 0x5a8f60usize, 0) == 0 {
        return;
    }
    covered!("tel36_1 open the treatment confirm");
    let kind = if leave as u8 != 0 {
        TREATMENT_LEAVE
    } else {
        let t = (exe::injury_get_recurring_injury_type(read_usize(G_INJURY), person) as i8 as i32).wrapping_sub(0xb) as u32;
        match TREATMENT_CASE.get(t as usize) {
            Some(0) => TREATMENT_PHYSIO,
            Some(1) => TREATMENT_SURGERY,
            _ => TREATMENT_FAITH_HEALER,
        }
    };
    set_screen_param(0, read_u32(person.addr()) as usize);
    set_screen_param(1, kind as i8 as isize as usize);
    set_screen_param(2, read_u32(person.club_job().addr()) as usize);
}

/// Rule: the treatment confirm screen asks whether to send the player on a two-week leave of absence, to a faith
/// healer, to physiotherapy or to surgery (by the kind), with No / Yes.
///
/// `draw_treatment_confirm_screen()`: `tel36_confirm_build` with the question by the kind (parameter 1): 'Q' the leave
/// of absence (0xa7a3cc), 'M' the faith healer (0xa7a318), 'N' the physiotherapy (0xa7a27c), 'O' the surgery
/// (0xa7a1d8), each with the player's name; another kind ('P') leaves "Please Confirm" in the text.
/// Original: `draw_treatment_confirm_screen` (0x7e5c00, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn draw_treatment_confirm_screen() {
    covered!("tel36_1 draw the treatment confirm");
    let kind = get_screen_param(1) as u8;
    tel36_confirm_build(|name| {
        let question = match kind {
            TREATMENT_LEAVE => 0xa7a3cc,
            TREATMENT_FAITH_HEALER => 0xa7a318,
            TREATMENT_PHYSIO => 0xa7a27c,
            TREATMENT_SURGERY => 0xa7a1d8,
            _ => return,
        };
        tel36_langlib()(JOB_TEXT, question, name);
    });
}

/// Rule: confirming a treatment pays it from the club's finances (except a leave of absence): 22,500 for
/// physiotherapy, 75,000 for surgery, 7,500 otherwise; then the player gets the treatment as an injury and loses the
/// low flag of his state record.
///
/// `handle_treatment_confirm_screen(item)`: `tel36_confirm_answer`; "Yes": with a club (`staff::CLUB_JOB`) and a kind
/// other than 'Q', `FinanceTable::get_club_finance(club)` on `G_FINANCE_TABLE` and, when there is one,
/// `Finance::pay_other_costs` (0x5999e0) with 22500 ('N'), 75000 ('O') or 7500; then `Injury::add_injury(kind, 0,
/// person, 0, 1, -1, 0, 0)` on `G_INJURY` and bit 0 of byte +0xc of the person's record in `G_STAFF_STATE_TABLE`
/// (0x4f bytes each) cleared.
/// Original: `handle_treatment_confirm_screen` (0x7e5e30, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn handle_treatment_confirm_screen(raw: u32) -> i32 {
    let person = Staff(tel36_staff_param(0));
    let kind = get_screen_param(1) as u8;
    tel36_confirm_answer(raw, || {
        covered!("tel36_1 confirm the treatment");
        let club = person.club_job().addr();
        if club != 0 && kind != TREATMENT_LEAVE {
            let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club);
            if finance != 0 {
                let cost = match kind {
                    TREATMENT_PHYSIO => 0x57e4,
                    TREATMENT_SURGERY => 0x124f8,
                    _ => 0x1d4c,
                };
                exe::finance_pay_other_costs(finance, cost);
            }
        }
        exe::injury_add_injury(read_usize(G_INJURY), kind as u32, 0, person, 0, 1, -1, 0, 0);
        let state = read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_u32(person.addr()) as usize).wrapping_mul(0x4f)) + staff_state::EXTRA_FLAGS;
        write_u8(state, read_u8(state) & 0xfe);
    })
}

/// Comparer for `open_treatment_confirm_screen`.
pub(crate) unsafe extern "C" fn compare_open_treatment_confirm_screen(person: usize, leave: u32) {
    // simplification: opening a screen does not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(usize, u32)>(IDX_OPEN_TREATMENT_CONFIRM_SCREEN)(person, leave)
}

/// Comparer for `draw_treatment_confirm_screen`: the screen side by side over the display list.
pub(crate) unsafe extern "C" fn compare_draw_treatment_confirm_screen() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_DRAW_TREATMENT_CONFIRM_SCREEN);
    compare_by_display_list_with("treatment confirm screen (draw_treatment_confirm_screen)", &[], || o(), || draw_treatment_confirm_screen());
}

/// Comparer for `handle_treatment_confirm_screen`.
pub(crate) unsafe extern "C" fn compare_handle_treatment_confirm_screen(item: u32) -> i32 {
    // simplification: the payment, the injury and the menu bar commands do not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(u32) -> i32>(IDX_HANDLE_TREATMENT_CONFIRM_SCREEN)(item)
}

/// Whether the first match record has more goals in all than the second.
///
/// `match_record_has_more_goals(a, b)`. A missing record shows the game's error box (line 0x107) and gives 0. When
/// a's home goals plus b's away goals make 0 the answer is 0 (the original mixes the two records in this check: a
/// defect, kept); otherwise a's home + away goals above b's.
/// Original: `match_record_has_more_goals` (0x7e4be0, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn match_record_has_more_goals(a: usize, b: usize) -> u32 {
    use record_utils_consts as ru;
    if a == 0 || b == 0 {
        show_error_at(ru::RECORD_UTILS_CPP, 0x107);
        return 0;
    }
    let a_home = read_i8(a + ru::HOME_GOALS) as i32;
    let b_away = read_i8(b + ru::AWAY_GOALS) as i32;
    if a_home + b_away == 0 {
        covered!("mwg_8 no goals");
        return 0;
    }
    covered!("mwg_8 goals compared");
    let b_total = read_i8(b + ru::HOME_GOALS) as i32 + b_away;
    let total = read_i8(a + ru::AWAY_GOALS) as i32 + a_home;
    (total > b_total) as u32 // mwg8: more goals
}

/// Comparer for `match_record_has_more_goals`.
pub(crate) unsafe extern "C" fn compare_match_record_has_more_goals(a: usize, b: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_MATCH_RECORD_HAS_MORE_GOALS)(a, b);
    let n = match_record_has_more_goals(a, b);
    SCOREBOARD.record(r == n, || format!("match_record_has_more_goals({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Writes a number of days as words: approximate ("about a week") or exact ("3 weeks").
///
/// `format_duration_text(days, out, size, approximate)`. A buffer under 12 bytes shows the game's error box (line
/// 0x288) and gives 0; otherwise 1. Under one day the text is empty. Approximate: 1 "one day", under 6 "a few days",
/// under 9 "about a week", under 14 "about ten days", under 28 "about N weeks" (days / 7), under 40 "about a month",
/// under 365 "about N months" (days / 30 + 1), under 450 "about a year", under 630 "about 18 months", under 910 "about
/// 2 years", otherwise "about N years" (days / 365). Exact: under 14 "1 day" or "N days", under 43 "1 week" or "N
/// weeks" (days / 7), otherwise "1 month" or "N months" ((days − 15) / 30 + 1). The texts are translated
/// (`FN_LANGLIB_SPRINTF`).
/// Original: `format_duration_text` (0x7e5780, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn format_duration_text(days: i32, out: usize, size: i32, approximate: u32) -> u32 {
    use record_utils_consts as ru;
    if size < 12 {
        show_error_at(ru::RECORD_UTILS_CPP, 0x288);
        return 0;
    }
    let write: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if days < 1 {
        write_u8(out, 0);
        return 1;
    }
    if approximate != 0 {
        covered!("mwg_8 approximate duration");
        match days {
            1 => write(out, ru::ONE_DAY),
            2..=5 => write(out, ru::A_FEW_DAYS),
            6..=8 => write(out, ru::ABOUT_A_WEEK),
            9..=13 => write(out, ru::ABOUT_TEN_DAYS),
            14..=27 => write(out, ru::ABOUT_N_WEEKS, days / 7), // mwg8: about N weeks
            28..=39 => write(out, ru::ABOUT_A_MONTH),
            40..=364 => write(out, ru::ABOUT_N_MONTHS, days / 30 + 1),
            365..=449 => write(out, ru::ABOUT_A_YEAR),
            450..=629 => write(out, ru::ABOUT_18_MONTHS),
            630..=909 => write(out, ru::ABOUT_2_YEARS),
            _ => write(out, ru::ABOUT_N_YEARS, days / 365),
        };
    } else if days < 14 {
        covered!("mwg_8 exact duration");
        if days == 1 { write(out, ru::EXACT_1_DAY) } else { write(out, ru::EXACT_N_DAYS, days) };
    } else if days < 43 {
        let weeks = days / 7;
        if weeks == 1 { write(out, ru::EXACT_1_WEEK) } else { write(out, ru::EXACT_N_WEEKS, weeks) };
    } else {
        let months = (days - 15) / 30 + 1;
        if months == 1 { write(out, ru::EXACT_1_MONTH) } else { write(out, ru::EXACT_N_MONTHS, months) };
    }
    1
}

/// Comparer for `format_duration_text`: side by side over the output buffer.
pub(crate) unsafe extern "C" fn compare_format_duration_text(days: i32, out: usize, size: i32, approximate: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(i32, usize, i32, u32) -> u32>(IDX_FORMAT_DURATION_TEXT);
    let regions = [(out, size.clamp(0, 256) as usize)];
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(days, out, size, approximate), || format_duration_text(days, out, size, approximate));
    SCOREBOARD.record(equal && r == n, || format!("format_duration_text({}, approximate {}) original={} {:x?} rust={} {:x?}", days, approximate, r, mo, n, mr));
    r
}

/// The "Please Confirm" screen of a person and a club (the screens of record_utils.cpp and ultimatum.cpp): the
/// person of parameter 0, the club of parameter 2. The club's background picture, the menu bar (4, 0), the title (the
/// person's name, 2000 bytes, style 1, in the club's kit 1 colours), the subtitle "Please Confirm", the question
/// written by `question` into the screens' text buffer (it gets the person's name), the question as a text area
/// (0x6e, 0x91)-(0x30c, 0x217) (font 4, pale grey) and a two-column area (weights 3/1) with "No" (id 2) and "Yes"
/// (id 3).
pub(crate) unsafe fn tel36_confirm_build(question: impl FnOnce(*const u8)) {
    let text = tel36_langlib();
    let weights: [u8; 2] = [3, 1];
    let person = tel36_staff_param(0);
    let club = tel36_club_param(2);
    exe::background_set_club_picture(club, 0, 0);
    exe::menubar_build(4, 0);
    let (mut fore, mut back) = (0u32, 0u32);
    exe::database_get_club_kit_colours(club, 1, &mut fore, &mut back);
    let mut name = [0u8; 0x7d0];
    exe::database_format_staff_name(person, name.as_mut_ptr() as usize, 0x7d0, 1);
    exe::screenmanager_add_screen_title(G_SCREEN_MANAGER, back, fore, name.as_ptr() as usize);
    text(JOB_TEXT, 0x9909b8);
    exe::screenmanager_add_screen_subtitle(G_SCREEN_MANAGER, JOB_TEXT, 1);
    question(name.as_ptr());
    tel26_text_area([0x6e, 0x91, 0x30c, 0x217, 2, 0, 0x10, 4, job_colour(JOB_COLOUR_3184), JOB_TEXT as u32, 0]);
    let area = tel26_add_area(current_human_display(), [0x64, 0x22b, 0x316, 0x24e, 2, weights.as_ptr() as u32, 1, 0, 1, 0, u32::MAX]);
    text(JOB_TEXT, 0x98e8cc);
    tel26_area_button([area, 0, 0, 0x30, job_colour(JOB_COLOUR_317E), 0xc, 3, job_colour(JOB_COLOUR_3184), JOB_TEXT as u32, 2, 0]);
    text(JOB_TEXT, 0x98e8d0);
    tel26_area_button([area, 1, 0, 0x30, job_colour(JOB_COLOUR_317E), 0xc, 3, job_colour(JOB_COLOUR_3184), JOB_TEXT as u32, 3, 0]);
}

/// The answer of a "Please Confirm" screen: in a network game (`TEL35_NETWORK_FLAG`) the pending command argument is
/// cleared and -9 comes back; "Yes" (id 3) runs `yes` and closes with -9, "No" (id 2) closes with -9, other widgets go
/// to the menu bar.
pub(crate) unsafe fn tel36_confirm_answer(raw: u32, yes: impl FnOnce()) -> i32 {
    if read_u32(TEL35_NETWORK_FLAG) != 0 {
        write_u32(G_PENDING_COMMAND_ARG, 0);
        return -9;
    }
    match tel26_item_id(raw as i16) {
        3 => {
            yes();
            -9
        }
        2 => -9,
        _ => manager_menu_bar(raw),
    }
}

/// The treatment of each recurring injury type from 0xb to 0x3b (`Injury::get_recurring_injury_type` − 0xb): 0 a
/// physiotherapy ('N'), 1 a surgery ('O'), 2 a faith healer ('M'); outside the table also the faith healer.
pub(crate) const TREATMENT_CASE: [u8; 0x31] = [0, 1, 1, 2, 2, 2, 0, 1, 2, 1, 2, 2, 0, 2, 1, 1, 1, 1, 2, 0, 1, 2, 2, 2, 0, 1, 1, 2, 2, 2, 0, 2, 2,
    1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0];

/// The treatment kinds of the screen (parameter 1): 'M' faith healer, 'N' physiotherapy, 'O' surgery, 'Q' leave of
/// absence ('P' has no question).
pub(crate) const TREATMENT_FAITH_HEALER: u8 = 0x4d;

pub(crate) const TREATMENT_PHYSIO: u8 = 0x4e;

pub(crate) const TREATMENT_SURGERY: u8 = 0x4f;

pub(crate) const TREATMENT_LEAVE: u8 = 0x51;

/// Stores the eleven fields of a club match record (`match_record_slot_values`) in the news item's slots from `*k` on
/// and advances `*k`; returns 1. A null record or news item shows the error box (lines 0x160, 0x168) and returns 0.
/// Original: `write_match_record_to_news` (0x7e4de0, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn write_match_record_to_news(record: usize, news: usize, k: usize) -> u32 {
    if record == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x160);
        return 0;
    }
    if news == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x168);
        return 0;
    }
    covered!("sx18_4 match record to news");
    news_put_slots(news, k, &match_record_slot_values(record));
    1
}

/// Reads a club match record back from the news item's slots from `*k` on and advances `*k`: the date from the first
/// two (day, year), then the fixture id, the round prefix and name (words), the venue (byte), the club and opponent
/// ids, the goals for and against (bytes) and the match statistics slot; returns 1. A null news item or record shows
/// the error box (lines 0x18e, 0x196) and returns 0.
/// Original: `read_match_record_from_news` (0x7e4fa0, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn read_match_record_from_news(news: usize, k: usize, record: usize) -> u32 {
    if news == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x18e);
        return 0;
    }
    if record == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x196);
        return 0;
    }
    covered!("sx18_4 match record from news");
    let [day, year] = news_take_slots::<2>(news, k);
    news_slot_date(record, day, year);
    let v = news_take_slots::<9>(news, k);
    write_u32(record + club_match_record::FIXTURE_ID, v[0]);
    write_u16(record + club_match_record::ROUND_PREFIX, v[1] as u16);
    write_u16(record + club_match_record::ROUND_NAME, v[2] as u16);
    write_u8(record + club_match_record::VENUE, v[3] as u8);
    write_u32(record + club_match_record::CLUB_ID, v[4]);
    write_u32(record + club_match_record::OPPONENT_ID, v[5]);
    write_u8(record + club_match_record::GOALS_FOR, v[6] as u8);
    write_u8(record + club_match_record::GOALS_AGAINST, v[7] as u8); // sx18_4: the goals against
    write_u32(record + club_match_record::MATCH_STATS_SLOT, v[8]);
    1
}

/// Stores a staff name reference (`staff_name_ref_slot_values`: the three name ids, the staff id, the date) in the news
/// item's slots from `*k` on and advances `*k`; returns 1. A null reference or news item shows the error box (lines
/// 0x1bb, 0x1c3) and returns 0.
/// Original: `write_staff_name_ref_to_news` (0x7e5160, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn write_staff_name_ref_to_news(r: usize, news: usize, k: usize) -> u32 {
    if r == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x1bb);
        return 0;
    }
    if news == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x1c3);
        return 0;
    }
    covered!("sx18_4 name reference to news");
    news_put_slots(news, k, &staff_name_ref_slot_values(r));
    1
}

pub(crate) unsafe extern "C" fn compare_write_match_record_to_news(record: usize, news: usize, k: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_WRITE_MATCH_RECORD_TO_NEWS);
    if record == 0 || news == 0 {
        return o(record, news, k);
    }
    compare_news_slot_writer(news, k, &match_record_slot_values(record), || o(record, news, k), "write_match_record_to_news")
}

pub(crate) unsafe extern "C" fn compare_read_match_record_from_news(news: usize, k: usize, record: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_READ_MATCH_RECORD_FROM_NEWS);
    if news == 0 || record == 0 {
        return o(news, k, record);
    }
    compare_news_slot_reader(k, record, 0x1f, || o(news, k, record), |kc, rc| read_match_record_from_news(news, kc, rc), "read_match_record_from_news")
}

pub(crate) unsafe extern "C" fn compare_write_staff_name_ref_to_news(r: usize, news: usize, k: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_WRITE_STAFF_NAME_REF_TO_NEWS);
    if r == 0 || news == 0 {
        return o(r, news, k);
    }
    compare_news_slot_writer(news, k, &staff_name_ref_slot_values(r), || o(r, news, k), "write_staff_name_ref_to_news")
}

/// Reads a staff name reference back from the news item's slots from `*k` on and advances `*k`: the three name ids and
/// the staff id (dwords), then the date from the next two (day, year); returns 1. A null news item or reference shows
/// the error box (lines 0x1e4, 0x1ec) and returns 0.
/// Original: `read_staff_name_ref_from_news` (0x7e52c0, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn read_staff_name_ref_from_news(news: usize, k: usize, r: usize) -> u32 {
    if news == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x1e4);
        return 0;
    }
    if r == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x1ec);
        return 0;
    }
    covered!("sx18_5 name reference from news");
    let v = news_take_slots::<6>(news, k);
    write_u32(r, v[0]); // sx18_5: the first name id
    write_u32(r + record_holder::SECOND_NAME_ID, v[1]);
    write_u32(r + record_holder::COMMON_NAME_ID, v[2]);
    write_u32(r + record_holder::STAFF_ID, v[3]);
    news_slot_date(r + record_holder::DATE, v[4], v[5]);
    1
}

/// Stores a span record (`date_span_slot_values`: the value, the start and end dates) in the news item's slots from
/// `*k` on and advances `*k`; returns 1. A null record or news item shows the error box (lines 0x20c, 0x214) and
/// returns 0.
/// Original: `write_date_span_record_to_news` (0x7e5420, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn write_date_span_record_to_news(r: usize, news: usize, k: usize) -> u32 {
    if r == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x20c);
        return 0;
    }
    if news == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x214);
        return 0;
    }
    covered!("sx18_5 span record to news");
    news_put_slots(news, k, &date_span_slot_values(r));
    1
}

/// Reads a span record back from the news item's slots from `*k` on and advances `*k`: the value (+0), then the start
/// date and the end date, each from two slots (day, year); returns 1. A null news item or record shows the error box
/// (lines 0x234, 0x23c) and returns 0.
/// Original: `read_date_span_record_from_news` (0x7e5570, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn read_date_span_record_from_news(news: usize, k: usize, r: usize) -> u32 {
    if news == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x234);
        return 0;
    }
    if r == 0 {
        show_error_at(RECORD_UTILS_CPP, 0x23c);
        return 0;
    }
    covered!("sx18_5 span record from news");
    let [value, d0, y0] = news_take_slots::<3>(news, k);
    write_u32(r, value);
    news_slot_date(r + run_record::START_DATE, d0, y0);
    let [d1, y1] = news_take_slots::<2>(news, k);
    news_slot_date(r + run_record::END_DATE, d1, y1); // sx18_5: the end date
    1
}

pub(crate) unsafe extern "C" fn compare_read_staff_name_ref_from_news(news: usize, k: usize, r: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_READ_STAFF_NAME_REF_FROM_NEWS);
    if news == 0 || r == 0 {
        return o(news, k, r);
    }
    compare_news_slot_reader(k, r, 0x18, || o(news, k, r), |kc, rc| read_staff_name_ref_from_news(news, kc, rc), "read_staff_name_ref_from_news")
}

pub(crate) unsafe extern "C" fn compare_write_date_span_record_to_news(r: usize, news: usize, k: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_WRITE_DATE_SPAN_RECORD_TO_NEWS);
    if r == 0 || news == 0 {
        return o(r, news, k);
    }
    compare_news_slot_writer(news, k, &date_span_slot_values(r), || o(r, news, k), "write_date_span_record_to_news")
}

pub(crate) unsafe extern "C" fn compare_read_date_span_record_from_news(news: usize, k: usize, r: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_READ_DATE_SPAN_RECORD_FROM_NEWS);
    if news == 0 || r == 0 {
        return o(news, k, r);
    }
    compare_news_slot_reader(k, r, 0x14, || o(news, k, r), |kc, rc| read_date_span_record_from_news(news, kc, rc), "read_date_span_record_from_news")
}

/// Whether both clubs of a fixture can field a reserve side (`reserve_squad`, `reserve_side_ok`).
///
/// With `check_date`: not for a fixture with a round name (`fixture::ROUND_NAME` ≠ 0), nor when the home club is
/// Turkish (`club::NATION`) and its division is not the Turkish one, nor for the round prefixes 0x418, 0x419 and 0xa0,
/// nor on 26 December of the fixture's year. A home club in the Scottish Premier Division or Turkish needs 15 young
/// players (21 or under at the fixture's date); the others none (−1). Both clubs must have a reserve squad
/// (`database_club_has_reserve_squad`); then the home club's side and the away club's are checked in turn.
/// Original: `ReserveComp::can_clubs_field_reserve_sides` (0x7e6ba0, record_utils.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn can_clubs_field_reserve_sides(_this: usize, fixture: usize, check_date: u32) -> u32 {
    let fixture = Fixture(fixture);
    let f = fixture;
    // fix (DEFEITOS_DO_ORIGINAL 0x7e6c07): a club of no country (one that a database closed) has no reserve match; the original
    // reads its nation and closes
    if [f.home_club(), f.away_club()].iter().any(|c| !c.is_null() && c.nation().is_null()) {
        fixed!("0x7e6c07", "no reserve match for a club of no country");
        return 0;
    }
    let nation_is_turkey = |club: usize| read_i32(read_usize(club + club::NATION)) == read_i32(KEY_NATION_TURKEY);
    if check_date != 0 {
        let home = f.home_club().addr();
        if (fixture.round_name() as u16) != 0 {
            return 0;
        }
        if nation_is_turkey(home) {
            let division = read_usize(home + club::DIVISION);
            if division == 0 || read_i32(division) != read_i32(KEY_RESERVE_TURKISH_DIVISION) {
                return 0;
            }
        }
        if matches!(fixture.round_prefix() as u16, 0x418 | 0x419 | 0xa0) {
            return 0;
        }
        let (mut boxing_day, mut played) = ([0u16; 4], [0u8; 8]);
        exe::date_date_549f70(&mut boxing_day, 0x1a, 0xb, f.year() as u32, u32::MAX);
        let p = exe::new_date(played.as_mut_ptr() as usize, f.day() as u32, f.year() as u32);
        if boxing_day[1] == read_u16(p + 2) && boxing_day[0] == read_u16(p) { // sx18_28: no reserve match on 26 December
            return 0;
        }
    }
    let (mut min_young, mut when) = (-1i8, [0u16; 4]);
    exe::date_date_54a110(when.as_mut_ptr() as usize);
    let home = f.home_club().addr();
    if home != 0 {
        let division = read_usize(home + club::DIVISION);
        if division != 0 && (read_i32(division) == read_i32(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION) || nation_is_turkey(home)) {
            covered!("sx18_28 reserve sides with young players");
            min_young = 0xf;
            let mut t = [0u8; 8];
            let p = exe::new_date(t.as_mut_ptr() as usize, f.day() as u32, f.year() as u32);
            copy_record_date(when.as_mut_ptr() as usize, p);
        }
    }
    let away = f.away_club().addr();
    if exe::database_club_has_reserve_squad(home) == 0 || exe::database_club_has_reserve_squad(away) == 0 {
        return 0;
    }
    covered!("sx18_28 reserve sides counted");
    for club in [home, away] {
        let s = reserve_squad(club, min_young, when.as_ptr());
        if !reserve_side_ok(club, &s, min_young) {
            return 0;
        }
    }
    1
}

/// Removes today's reserve fixtures that cannot be played: for each active key nation's fixture list of today
/// (`fix_man_get_fixture_list_for_date` with today, the day slice and the index), each fixture of the reserve
/// competition or of the French CFA or lower division whose clubs cannot field reserve sides
/// (`can_clubs_field_reserve_sides` without the date checks) is copied to a local list; then each one is removed
/// (`FIXTURE_MANAGER::remove_fixture`).
/// Original: `ReserveComp::cancel_unplayable_reserve_fixtures` (0x7e6a70, record_utils.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn cancel_unplayable_reserve_fixtures(this: usize) {
    for fixture in unplayable_reserve_fixtures(this) {
        covered!("sx18_28 reserve fixture cancelled");
        exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), fixture.as_ptr() as usize);
    }
}

/// Registers the reserve competition and builds its two sub competitions: the reserve competition object goes to its
/// slot of `G_COMP_OBJECT_TABLE` (`KEY_CLUB_COMP_RESERVE`); a B international competition (0xa3 bytes, `Comp::Comp`,
/// vtable 0x96f074, its record `KEY_CLUB_COMP_B_INTERNATIONAL`) goes to +0xa3 and to its slot, and an Under 21
/// international one (vtable 0x96efe4, `KEY_CLUB_COMP_UNDER_21_INTERNATIONAL`) to +0xa7 and to its slot (0 when out of
/// memory). Then, with the French first division built, the French CFA's slot gets its object's +0xee and the French
/// lower division's its +0xf2; with the Spanish first division built, the Spanish lower division's slot gets its +0xee.
/// Original: `ReserveComp::create_sub_comps` (0x7e61c0, record_utils.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn reserve_comp_create_sub_comps(this: usize) {
    let slot = |key: usize| read_usize(G_COMP_OBJECT_TABLE).wrapping_add((read_i32(key) as usize).wrapping_mul(4));
    let put = |key: usize, object: usize| if read_i32(key) != -1 { write_usize(slot(key), object) }; // none for a competition the database does not have
    put(KEY_CLUB_COMP_RESERVE, this);
    for (at, vtable, key) in [(0xa3usize, 0x96f074u32, KEY_CLUB_COMP_B_INTERNATIONAL), (0xa7, 0x96efe4, KEY_CLUB_COMP_UNDER_21_INTERNATIONAL)] {
        let p = exe::crt_operator_new(0xa3);
        let comp = if p != 0 {
            exe::new_comp(p);
            write_u32(p, vtable);
            write_usize(p + 4, reserve_comp_record(key)); // the competition's record
            p
        } else {
            0
        };
        write_usize(this + at, comp); // the B (+0xa3) and Under 21 (+0xa7) international competitions
        put(key, comp);
    }
    covered!("sx18_28 reserve sub competitions");
    let french = read_usize(slot(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION));
    if french != 0 {
        write_usize(slot(KEY_CLUB_COMP_FRENCH_CFA), read_usize(french + fra_first::CFA_MARKER)); // the French first division's CFA object
        write_usize(slot(KEY_CLUB_COMP_FRENCH_LOWER_DIVISION), read_usize(read_usize(slot(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION)) + fra_first::LOWER_MARKER));
    }
    let spanish = read_usize(slot(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION));
    if spanish != 0 {
        write_usize(slot(KEY_CLUB_COMP_SPANISH_LOWER_DIVISION), read_usize(spanish + spa_first_fields::LOWER_DIVISION)); // the Spanish first division's lower object
    }
}

/// Comparer for `cancel_unplayable_reserve_fixtures`: the fixtures cannot be removed twice; the copy lists the
/// fixtures it would remove first (their first 0x14 bytes: competition, stadium, statistics slot and clubs), then only
/// the original runs; none of them may be left among today's fixtures.
pub(crate) unsafe extern "thiscall" fn compare_cancel_unplayable_reserve_fixtures(this: usize) {
    let expected: Vec<[u8; 0x14]> = unplayable_reserve_fixtures(this).iter().map(|f| f[..0x14].try_into().unwrap()).collect();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_CANCEL_UNPLAYABLE_RESERVE_FIXTURES)(this);
    let mut left = 0;
    let mut k = 0i8;
    while k < read_i8(G_KEY_NATION_ACTIVE_COUNT) {
        let list = exe::fix_man_get_fixture_list_for_date(read_usize(G_FIXTURE_MANAGER), G_CURRENT_DATE, read_u8(G_CURRENT_DAY_SLICE) as u32, k as u8 as u32);
        if list != 0 {
            write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
            loop {
                let fixture = exe::llist_get_next(list);
                if fixture == 0 {
                    break;
                }
                if expected.iter().any(|e| core::slice::from_raw_parts(fixture as *const u8, 0x14) == &e[..]) {
                    left += 1;
                }
            }
        }
        k += 1;
    }
    SCOREBOARD.record(left == 0, || format!("cancel_unplayable_reserve_fixtures: {} of {} unplayable fixtures still there", left, expected.len()));
}

/// Comparer for `reserve_comp_create_sub_comps`: it allocates the sub competitions (it cannot run twice); only the
/// original runs and the table slots it leaves are checked.
pub(crate) unsafe extern "thiscall" fn compare_reserve_comp_create_sub_comps(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RESERVE_COMP_CREATE_SUB_COMPS)(this);
    let slot = |key: usize| read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((read_i32(key) as usize).wrapping_mul(4)));
    let (b, u21) = (read_usize(this + reserve_comp_fields::B_INTERNATIONAL_COMP), read_usize(this + reserve_comp_fields::UNDER_21_INTERNATIONAL_COMP));
    let mut ok = slot(KEY_CLUB_COMP_RESERVE) == this && slot(KEY_CLUB_COMP_B_INTERNATIONAL) == b && slot(KEY_CLUB_COMP_UNDER_21_INTERNATIONAL) == u21
        && (b == 0 || (read_u32(b) == 0x96f074 && read_usize(b + 4) == reserve_comp_record(KEY_CLUB_COMP_B_INTERNATIONAL)))
        && (u21 == 0 || (read_u32(u21) == 0x96efe4 && read_usize(u21 + 4) == reserve_comp_record(KEY_CLUB_COMP_UNDER_21_INTERNATIONAL)));
    let french = slot(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION);
    if french != 0 {
        ok &= slot(KEY_CLUB_COMP_FRENCH_CFA) == read_usize(french + fra_first::CFA_MARKER) && slot(KEY_CLUB_COMP_FRENCH_LOWER_DIVISION) == read_usize(french + fra_first::LOWER_MARKER);
    }
    let spanish = slot(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION);
    if spanish != 0 {
        ok &= slot(KEY_CLUB_COMP_SPANISH_LOWER_DIVISION) == read_usize(spanish + spa_first_fields::LOWER_DIVISION);
    }
    SCOREBOARD.record(ok, || format!("reserve_comp_create_sub_comps({:#x}): B {:#x}, Under 21 {:#x}", this, b, u21));
}

/// Stores `values` in the news item's slots from `*k` on (`NewsItem::set_slot`), advancing `*k` past them.
pub(crate) unsafe fn news_put_slots(news: usize, k: usize, values: &[u32]) {
    for &v in values {
        let slot = read_u8(k);
        write_u8(k, slot.wrapping_add(1));
        exe::newsitem_set_slot(news, slot as i8, v);
    }
}

/// Reads `N` slots of the news item from `*k` on (`NewsItem::get_slot`), advancing `*k` past them.
pub(crate) unsafe fn news_take_slots<const N: usize>(news: usize, k: usize) -> [u32; N] {
    let mut v = [0u32; N];
    for x in v.iter_mut() {
        let slot = read_u8(k);
        write_u8(k, slot.wrapping_add(1));
        *x = exe::newsitem_get_slot(news, slot as u32);
    }
    v
}

/// Writes the date (day, year) read from two slots into `at` (`Date::Date` then `Date::operator=`).
pub(crate) unsafe fn news_slot_date(at: usize, day: u32, year: u32) {
    let mut d = [0u8; 8];
    let p = exe::new_date(d.as_mut_ptr() as usize, day, year);
    copy_record_date(at, p);
}

/// The eleven slot values of a club match record, in the original's order: the date (day, year), the fixture id, the
/// round prefix and name words (sign-extended), the venue byte (sign-extended), the club and opponent ids, the goals for
/// and against (sign-extended) and the match statistics slot.
pub(crate) unsafe fn match_record_slot_values(record: usize) -> [u32; 11] {
    let [day, year] = date_slot_values(record);
    [day, year, read_u32(record + club_match_record::FIXTURE_ID),
     read_i16(record + club_match_record::ROUND_PREFIX) as i32 as u32, read_i16(record + club_match_record::ROUND_NAME) as i32 as u32,
     read_i8(record + club_match_record::VENUE) as i32 as u32, read_u32(record + club_match_record::CLUB_ID),
     read_u32(record + club_match_record::OPPONENT_ID), read_i8(record + club_match_record::GOALS_FOR) as i32 as u32, // sx18_4: the goals for
     read_i8(record + club_match_record::GOALS_AGAINST) as i32 as u32, read_u32(record + club_match_record::MATCH_STATS_SLOT)]
}

/// The six slot values of a staff name reference: the three name ids, the staff id and the date (day, year).
pub(crate) unsafe fn staff_name_ref_slot_values(r: usize) -> [u32; 6] {
    let [day, year] = date_slot_values(r + record_holder::DATE);
    [read_u32(r), read_u32(r + record_holder::SECOND_NAME_ID), read_u32(r + record_holder::COMMON_NAME_ID),
     read_u32(r + record_holder::STAFF_ID), day, year]
}

/// Comparer of the slot writers: the copy's values are taken first, then only the original writes (a news item's slots
/// are written once); the slots it wrote from the old `*k` must hold the copy's values, and `*k` must have moved past
/// them.
pub(crate) unsafe fn compare_news_slot_writer(news: usize, k: usize, values: &[u32], original: impl FnOnce() -> u32, name: &str) -> u32 {
    let k0 = read_u8(k);
    let r = original();
    let got: Vec<u32> = (0..values.len()).map(|i| exe::newsitem_get_slot(news, k0.wrapping_add(i as u8) as u32)).collect();
    let ok = r == 1 && read_u8(k) == k0.wrapping_add(values.len() as u8) && got == values;
    SCOREBOARD.record(ok, || format!("{}(news {:#x}, slot {}): original {:x?}, copy {:x?}", name, news, k0, got, values));
    r
}

/// Comparer of the slot readers: the copy reads into a copy of the record with its own `*k` first, then the original
/// reads into the record; the `size` bytes of both records and the two `*k` must match.
pub(crate) unsafe fn compare_news_slot_reader(k: usize, record: usize, size: usize, original: impl FnOnce() -> u32, copy: impl FnOnce(usize, usize) -> u32, name: &str) -> u32 {
    let mut local = vec![0u8; size];
    core::ptr::copy_nonoverlapping(record as *const u8, local.as_mut_ptr(), size);
    let mut k_copy = read_u8(k);
    let n = copy(&mut k_copy as *mut u8 as usize, local.as_mut_ptr() as usize);
    let r = original();
    let same = core::slice::from_raw_parts(record as *const u8, size) == &local[..];
    SCOREBOARD.record(r == n && same && read_u8(k) == k_copy, || format!("{}: original {:x?} k {}, copy {:x?} k {}", name,
        core::slice::from_raw_parts(record as *const u8, size), read_u8(k), local, k_copy));
    r
}

/// The five slot values of a span record: the value (+0), the start date (day, year) and the end date (day, year).
pub(crate) unsafe fn date_span_slot_values(r: usize) -> [u32; 5] {
    let [d0, y0] = date_slot_values(r + run_record::START_DATE);
    let [d1, y1] = date_slot_values(r + run_record::END_DATE);
    [read_u32(r), d0, y0, d1, y1]
}

/// The competition record (0x6b bytes in `G_CLUB_COMP_TABLE`) of the competition whose id the key holds.
pub(crate) unsafe fn reserve_comp_record(key: usize) -> usize {
    read_usize(G_CLUB_COMP_TABLE).wrapping_add((read_i32(key) as usize).wrapping_mul(0x6b))
}

pub(crate) unsafe fn reserve_squad(club: usize, min_young: i8, when: *const u16) -> ReserveSquad {
    let club = Club(club);
    let mut s = ReserveSquad { empty: 0, listed: 0, young: 0, available: 0, available_listed: 0 };
    for k in 0..50 {
        let p = Staff(club.squad(k));
        if p.is_null() {
            s.empty += 1;
            continue;
        }
        if p.club_job() != club || exe::injury_get_player_injury_status(read_usize(G_INJURY), p) != 0 {
            continue;
        }
        let listed = read_i32(p.addr()) < read_i32(G_STAFF_COUNT);
        if listed {
            s.listed += 1;
        }
        if min_young != -1 && exe::database_get_staff_age(p, when) <= 0x15 {
            s.young += 1;
        }
        if p.playing_squad() & 1 == 0 {
            if listed {
                s.available_listed += 1;
            }
            s.available += 1;
        }
    }
    s
}

/// Whether a club can field its reserve side: with fewer than 11 available players, no more than 36 listed and enough
/// empty slots to make up 14; a human club needs 11 available and one of them listed; and the young players must reach
/// `min_young`.
pub(crate) unsafe fn reserve_side_ok(club: usize, s: &ReserveSquad, min_young: i8) -> bool {
    if s.available < 0xb && (s.listed > 0x24 || (s.empty as i32) < 0xe - s.available as i32) {
        return false;
    }
    if exe::human_manager_is_human_club(club, 1, 1, 0, 0) != 0 && (s.available < 0xb || s.available_listed < 1) { // sx18_28: a human club's reserve side
        return false;
    }
    s.young >= min_young
}

/// Today's reserve fixtures whose clubs cannot field reserve sides, copied (`fixture::SIZE` bytes each), in order.
pub(crate) unsafe fn unplayable_reserve_fixtures(this: usize) -> Vec<[u8; fixture::SIZE]> {
    let mut out = Vec::new();
    let mut k = 0i8;
    while k < read_i8(G_KEY_NATION_ACTIVE_COUNT) {
        let list = exe::fix_man_get_fixture_list_for_date(read_usize(G_FIXTURE_MANAGER), G_CURRENT_DATE, read_u8(G_CURRENT_DAY_SLICE) as u32, k as u8 as u32);
        if list != 0 {
            write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
            loop {
                let fixture = Fixture(exe::llist_get_next(list));
                if fixture.is_null() {
                    break;
                }
                let comp = fixture.competition().addr();
                if comp == 0 {
                    continue;
                }
                let id = read_i32(comp);
                let reserve = [KEY_CLUB_COMP_RESERVE, KEY_CLUB_COMP_FRENCH_CFA, KEY_CLUB_COMP_FRENCH_LOWER_DIVISION].iter().any(|&key| id == read_i32(key));
                if reserve && can_clubs_field_reserve_sides(this, fixture.addr(), 0) == 0 {
                    let mut copy = [0u8; fixture::SIZE];
                    core::ptr::copy_nonoverlapping(fixture.addr() as *const u8, copy.as_mut_ptr(), fixture::SIZE);
                    out.push(copy);
                }
            }
        }
        k += 1;
    }
    out
}

/// The two slot values of a date: the day word sign-extended, the year word zero-extended.
pub(crate) unsafe fn date_slot_values(at: usize) -> [u32; 2] {
    [read_i16(at) as i32 as u32, read_u16(at + 2) as u32]
}

/// A Turkish competition key the reserve rules require of a Turkish home club's division (no name in `keys.rs` yet).
pub(crate) const KEY_RESERVE_TURKISH_DIVISION: usize = 0x9cf8d4;

/// One club's squad for a reserve match, over the 50 `club::SQUAD` slots: the empty slots; and, among the players at
/// the club (`staff::CLUB_JOB` = the club) and not injured (`Injury::get_player_injury_status`), the listed ones (id
/// below `G_STAFF_COUNT`), the young ones (age at `when` up to 21, counted only when `min_young` is not −1), the
/// available ones (bit 0 of `staff::PLAYING_SQUAD` clear) and those of them listed.
pub(crate) struct ReserveSquad {
    pub(crate) empty: i8,
    pub(crate) listed: i8,
    pub(crate) young: i8,
    pub(crate) available: i8,
    pub(crate) available_listed: i8,
}

/// Writes the venue marker of a match record into `out`: "H<%s - COMMENT - home>" for venue 1, "A<...away>" for 2,
/// "N<...neutral>" for 3 (`langlib_sprintf` with the empty string as the comment), returning 1. A null buffer or one
/// under 5 bytes shows the error box (line 0x12c) and another venue the box at line 0x14d (after clearing the buffer),
/// both returning 0.
/// Original: `format_venue_marker` (0x7e4ca0, record_utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn format_venue_marker(venue: i8, out: usize, len: i32) -> u32 {
    if out == 0 || len < 5 {
        show_error_at(RECORD_UTILS_CPP, 0x12c);
        return 0;
    }
    write_u8(out, 0);
    let template = match venue {
        1 => 0x98f880usize, // "H<%s - COMMENT - home>"
        2 => 0x98f868,      // "A<%s - COMMENT - away>"
        3 => 0x990b98,      // "N<%s - COMMENT - neutral>"
        _ => {
            show_error_at(RECORD_UTILS_CPP, 0x14d);
            return 0;
        }
    };
    let text: unsafe extern "C" fn(usize, usize, ...) -> u32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    text(out, template, EMPTY_STRING);
    1
}

/// Destroys the reserve competition: its vtable back, the B international (+0xa3) and Under 21 (+0xa7) sub
/// competitions deleted through their scalar deleting destructors (vtable slot 0 with 1), then the Comp base destructor.
/// Original: `ReserveComp::~ReserveComp` (0x7e6150, record_utils.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn reserve_comp_destructor(this: usize) {
    write_u32(this, RESERVE_COMP_VTABLE);
    for at in [0xa3usize, 0xa7] {
        let sub = read_usize(this + at); // the B and Under 21 international competitions
        if sub != 0 {
            let delete: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(sub)));
            delete(sub, 1);
        }
    }
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_COMP_DESTRUCTOR);
    base(this);
}

/// Destroys the Under 21 international competition: its vtable 0x96efe4 back, then the Comp base destructor.
/// Original: `Under21IntComp::~Under21IntComp` (0x7e6340, record_utils.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn under21_int_comp_destructor(this: usize) {
    write_u32(this, 0x96efe4);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_COMP_DESTRUCTOR);
    base(this);
}

/// Destroys the B international competition: its vtable 0x96f074 back, then the Comp base destructor.
/// Original: `BIntComp::~BIntComp` (0x7e6370, record_utils.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn b_int_comp_destructor(this: usize) {
    write_u32(this, 0x96f074);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_COMP_DESTRUCTOR);
    base(this);
}

/// Comparer for `format_venue_marker`: the copy writes into a local buffer first, then the original into the
/// caller's; returns and texts must match (a bad buffer or venue, the error box, runs only the original).
pub(crate) unsafe extern "C" fn compare_format_venue_marker(venue: i8, out: usize, len: i32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(i8, usize, i32) -> u32>(IDX_FORMAT_VENUE_MARKER);
    if out == 0 || len < 5 || !(1..=3).contains(&venue) {
        return o(venue, out, len);
    }
    let mut local = vec![0u8; len as usize];
    let n = format_venue_marker(venue, local.as_mut_ptr() as usize, len);
    let r = o(venue, out, len);
    let text = |p: *const u8| { let s = core::slice::from_raw_parts(p, len as usize); s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())].to_vec() };
    let (a, b) = (text(out as *const u8), text(local.as_ptr()));
    SCOREBOARD.record(r == n && a == b, || format!("format_venue_marker({}): original {:?}, copy {:?}", venue, String::from_utf8_lossy(&a), String::from_utf8_lossy(&b)));
    r
}

/// Comparer of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_reserve_comp_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RESERVE_COMP_DESTRUCTOR)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_under21_int_comp_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_UNDER21_INT_COMP_DESTRUCTOR)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_b_int_comp_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_B_INT_COMP_DESTRUCTOR)(this)
}

/// rule: deleting the reserve competition runs its destructor and frees the object when asked
///
/// `delete_through` with `ReserveComp::~ReserveComp` (0x7e6150, through its hook).
/// Original: `ReserveComp::scalar_deleting_destructor` (0x7e6130, record_utils.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_reserve_comp(this: usize, flags: u32) -> usize {
    covered!("rx11_11 reserve competition deleted");
    delete_through(this, flags, 0x7e6150)
}

/// rule: deleting the Under 21 international competition runs its destructor and frees the object when asked
///
/// `delete_through` with `Under21IntComp::~Under21IntComp` (0x7e6340, through its hook).
/// Original: `Under21IntComp::scalar_deleting_destructor` (0x7e6320, record_utils.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_under21_int_comp(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7e6340)
}

/// rule: deleting the B international competition runs its destructor and frees the object when asked
///
/// `delete_through` with `BIntComp::~BIntComp` (0x7e6370, through its hook).
/// Original: `BIntComp::scalar_deleting_destructor` (0x7e6350, record_utils.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_b_int_comp(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7e6370)
}

/// Comparers of the three deleting destructors: they free the object; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_delete_reserve_comp(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_RESERVE_COMP)(this, flags)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_under21_int_comp(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_UNDER21_INT_COMP)(this, flags)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_b_int_comp(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_B_INT_COMP)(this, flags)
}

/// The body of the cups' scalar deleting destructors (thiscall, ret 4): the class destructor at `drop` (thiscall, ret 0,
/// called through its detour) and, with bit 0 of `flags`, the object itself (`exe::crt_operator_delete`). Returns the
/// object.
pub(crate) unsafe fn delete_through(this: usize, flags: u32, drop: usize) -> usize {
    let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(drop);
    destroy(this);
    if flags as u8 & 1 != 0 {
        exe::crt_operator_delete(this);
    }
    this
}

/// `Comp::~Comp` (0x48c650, comp.cpp, thiscall): the competition base destructor.
pub(crate) const FN_COMP_DESTRUCTOR: usize = 0x48c650;

/// The reserve competition's vtable.
pub(crate) const RESERVE_COMP_VTABLE: u32 = 0x96ef54;

/// rule: the reserve competition is a competition of its own, the reserve record of the competitions table, with no B
/// or Under 21 sub-competition yet; building it asks for the game CD first
///
/// Comp::Comp (`exe::new_comp`), the ReserveComp vtable 0x96ef54, `RESERVE_COMP_UNDER21_INT` and `RESERVE_COMP_B_INT`
/// null; the CD check (`find_game_cd`, the no-CD patch read at 0x7e603c and 0x7e607f); `league::COMPETITION` = the
/// reserve record ([`KEY_CLUB_COMP_RESERVE`] in [`G_CLUB_COMP_TABLE`], 0x6b bytes each). Returns this. The SEH frame
/// covers only the base's destructor.
/// Original: `ReserveComp::ReserveComp` (0x7e5fc0, record_utils.cpp, thiscall, ret 4; the argument is not read).
pub(crate) unsafe extern "thiscall" fn construct_reserve_comp(this: usize, _unused: u32) -> usize {
    let this = League(this);
    exe::new_comp(this);
    write_usize(this.addr(), 0x96ef54); // the ReserveComp vtable
    write_usize(this.addr() + RESERVE_COMP_UNDER21_INT, 0);
    write_usize(this.addr() + RESERVE_COMP_B_INT, 0);
    find_game_cd(0x7e603c, 0x7e607f);
    covered!("rx11_12 reserve competition built");
    write_usize(this.addr() + league::COMPETITION, key_comp_record(KEY_CLUB_COMP_RESERVE)); // rx11_12: the reserve record
    this.addr()
}

/// Comparer for `construct_reserve_comp`: it builds the object (and may wait for the CD), so only the original runs;
/// then the plan: the vtable, the reserve record and no sub-competition.
pub(crate) unsafe extern "thiscall" fn compare_construct_reserve_comp(this: usize, unused: u32) -> usize {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_CONSTRUCT_RESERVE_COMP)(this.addr(), unused);
    let record = key_comp_record(KEY_CLUB_COMP_RESERVE);
    SCOREBOARD.record(r == this.addr() && read_usize(this.addr()) == 0x96ef54 && this.competition().addr() == record
        && read_usize(this.addr() + RESERVE_COMP_B_INT) == 0 && read_usize(this.addr() + RESERVE_COMP_UNDER21_INT) == 0,
        || format!("construct_reserve_comp: vtable {:#x}, competition {:#x} (plan {:#x}), subs {:#x}/{:#x}", read_usize(this.addr()),
            this.competition().addr(), record, read_usize(this.addr() + RESERVE_COMP_B_INT), read_usize(this.addr() + RESERVE_COMP_UNDER21_INT)));
    r
}

/// The reserve competition's sub-competitions: the B international (+0xa3) and the Under 21 international (+0xa7)
/// objects (null until built; the destructor deletes them).
pub(crate) const RESERVE_COMP_B_INT: usize = 0xa3;

pub(crate) const RESERVE_COMP_UNDER21_INT: usize = 0xa7;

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
        exe::stadium_set_fixture_venue(read_usize(G_STADIUM), 0x20usize, f, usize::MAX);
    }
    if f.stadium() == 0 {
        senior.set_squad_rules(senior.squad_rules() & 0xfcff);
        return;
    }
    exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), f, 1);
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
        let (sg, sn) = (read_i8(st + stadium::GENDER_NAME) as i32, st + 4); // the stadium's gender and name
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

/// The stadium a reserve or youth fixture is played at when it is free: the home club's reserve stadium
/// (`CLUB_RESERVE_STADIUM`) when it is set and `FIXTURE_MANAGER::is_stadium_in_use` says no for the day and year dwords
/// given (all three slices); 0 otherwise.
pub(crate) unsafe fn free_reserve_stadium(home: Club, day: u32, year: u32) -> usize {
    let stadium = read_usize(home.addr() + CLUB_RESERVE_STADIUM);
    if stadium != 0 && exe::fixture_manager_is_stadium_in_use(read_usize(G_FIXTURE_MANAGER), stadium, day, year, u32::MAX) == 0 {
        return read_usize(home.addr() + CLUB_RESERVE_STADIUM);
    }
    0
}

/// The date of the reserve matches for the league matches of `date` (8 bytes): two days later when `date` is weekday 4
/// (`Date::get_weekday`), two days earlier otherwise.
pub(crate) unsafe fn reserve_match_date(date: usize) -> [u8; 8] {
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
pub(crate) unsafe fn reserve_fixture_of(game: Fixture, when: &[u8; 8]) -> Option<[u8; fixture::SIZE]> {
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
pub(crate) unsafe fn for_each_reserve_fixture(this: usize, date: usize, add: &mut dyn FnMut(&mut [u8; fixture::SIZE])) {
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

/// The linked fixture a national team fixture gets (`add_b_or_under21_fixture`): 0x100 a B international, 0x200 an
/// Under 21 one, 0 none.
///
/// Both clubs need a reputation of 2500. A B international when the fixture's competition is a friendly
/// (`Friendly::is_friendly_competition`), the day before it is in an even year and no later in its year than 20 May
/// (day of year of 20 May 1998), both nations have 70 staff (`nation::NUMBER_STAFF`) and both clubs a reserve squad
/// (`database_club_has_reserve_squad`). Otherwise an Under 21 one when the fixture has no round prefix or no round name
/// and, in a year divisible by four, it is not between 1 February and 1 August (days of year of 2000).
pub(crate) unsafe fn linked_fixture_kind(game: Fixture) -> u16 {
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
pub(crate) unsafe fn stored_fixture(game: usize) -> Fixture {
    let stored = exe::fixture_manager_find_stored_fixture(read_usize(G_FIXTURE_MANAGER), game);
    Fixture(if stored != 0 { stored } else { game })
}

/// The (home club, away club) pairs of the reserve competition's fixtures on `when`, over every active key nation's
/// list and the three slices (a copy of each list's header).
pub(crate) unsafe fn reserve_pairs_on(when: &[u8; 8]) -> Vec<(usize, usize)> {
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

/// The reserve result news items of a fixture, handed to `send` (the item, the manager's club) home side first.
///
/// For each side (`reserve_result_manager`): a news item of type `RESERVE_RESULT_NEWS` with the side's match record
/// (`fill_match_record_from_fixture`, `write_match_record_to_news`), then three slots: the side's mark clear, the other
/// side's mark clear and the stadium id (`fixture::STADIUM`, −1 none).
pub(crate) unsafe fn reserve_result_news(game: Fixture, send: &mut dyn FnMut(usize, Club)) {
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

/// The manager who gets one side's reserve result (`reserve_result_news`), or None.
///
/// A side with its side mark set (`fixture::HOME_SIDE_MARK`/`AWAY_SIDE_MARK`, `marked`) needs a linked team
/// (`club_get_linked_b_team` with the output) whose output is 0. The manager: the club's own when it has a human manager
/// (`news_club_has_human_manager`), else the human manager of its linked team (`club_get_linked_b_team` without the
/// output); none: None. A marked side is skipped when that manager controls the reserve team
/// (`HUMAN_MANAGER::controls_reserve_team`).
pub(crate) unsafe fn reserve_result_manager(club: Club, marked: bool) -> Option<Staff> {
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

/// A club's reserve stadium (`Club` +0x6e, ReserveStadium in docs/FORMATOS.md; no name in `fields.rs` yet).
pub(crate) const CLUB_RESERVE_STADIUM: usize = 0x6e;

pub(crate) const FN_RESERVECOMP_CAN_CLUBS_FIELD_RESERVE_SIDES: usize = 0x7e6ba0;

/// The news type of a reserve match result.
pub(crate) const RESERVE_RESULT_NEWS: u32 = 0x25;
