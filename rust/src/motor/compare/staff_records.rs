use super::*;

// The comparers of the routines in ../staff_records.rs.

/// Comparer for `add_league_champions_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_league_champions_record(this: usize, club: usize, comp: usize) {
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ADD_LEAGUE_CHAMPIONS_RECORD);
    if club.is_null() || comp == 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(4 * read_usize(comp))) == 0 {
        return o(this, club.addr(), comp);
    }
    let t = club.manager();
    let notes = if !t.is_null() && !t.non_player().is_null() { (t.non_player().addr() + 8, 6) } else { (club.addr() + club::REPUTATION, 2) };
    compare_champion_update("add_league_champions_record", this, club, notes, true, || o(this, club.addr(), comp),
        || add_league_champions_record(this, club.addr(), comp));
}

/// Comparer for `add_cup_winners_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_cup_winners_record(this: usize, club: usize, game: usize, fixture: usize) {
    let fixture = MatchRecord(fixture);
    let game = Fixture(game);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_ADD_CUP_WINNERS_RECORD);
    if club == 0 || game.is_null() || fixture.is_null() {
        return o(this, club, game.addr(), fixture.addr());
    }
    let notes = (fixture.addr() + match_record::HOME_MANAGER_CURRENT_REPUTATION + match_record::SIDE_SIZE * (game.away_club() == Club(club)) as usize, 6);
    compare_champion_update("add_cup_winners_record", this, Club(club), notes, false, || o(this, club, game.addr(), fixture.addr()),
        || add_cup_winners_record(this, club, game.addr(), fixture.addr()));
}

/// Comparer for `clear_human_manager_record`.
pub(crate) unsafe extern "thiscall" fn compare_clear_human_manager_record(this: usize, person: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CLEAR_HUMAN_MANAGER_RECORD);
    let id = read_i32(person);
    let lim = read_i32(G_STAFF_COUNT);
    let r = if id >= lim.wrapping_sub(0x10) && id < lim {
        let slot = id.wrapping_sub(lim).wrapping_add(read_i32(G_NON_PLAYER_COUNT)).wrapping_add(0x10);
        read_usize(this + staff_records_fields::MANAGER_RECORDS).wrapping_add((slot as usize).wrapping_mul(0xd2))
    } else {
        person
    };
    let ((), (), igual, mo, mr) = crate::comparison::side_by_side(&[(r, 0xd2)], || o(this, person),
        || clear_human_manager_record(this, person));
    SCOREBOARD.record(igual, || format!("clear_human_manager_record(person {:#x}) {:x?} x {:x?}", person, mo, mr));
}

/// Comparer for `record_match_result`.
pub(crate) unsafe extern "thiscall" fn compare_record_match_result(this: usize, p: usize, m: usize) {
    let p = Fixture(p);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RECORD_MATCH_RESULT);
    if p.category() == match_category::FRIENDLY {
        return o(this, p.addr(), m);
    }
    let a = club_manager_record(this, p.home_club());
    let v = club_manager_record(this, p.away_club());
    let mut reg = Vec::new();
    for r in [a, v] {
        if !r.is_null() {
            reg.push((r.addr(), 0xd2));
        }
    }
    let fix = core::cell::Cell::new(false);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, p.addr(), m),
        || fix.set(crate::comparison::with_fix_check(|| record_match_result(this, p.addr(), m)).1));
    // the approved fix 0x868830 (the away manager's own rating in his season points) is not a divergence
    SCOREBOARD.record(igual || fix.get(),|| format!("record_match_result(game {:#x}) original={:x?} rust={:x?}", p.addr(), mo, mr));
}

/// Comparer for `add_league_finish_records`.
pub(crate) unsafe extern "thiscall" fn compare_add_league_finish_records(this: usize, league: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ADD_LEAGUE_FINISH_RECORDS)(this, league)
}

/// Comparer for `add_supporters_player_of_year_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_supporters_player_of_year_record(this: usize, person: usize, club: usize, a: u32, b: u32) {
    let person = Staff(person);
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_ADD_SUPPORTERS_PLAYER_OF_YEAR_RECORD);
    if person.is_null() || club.is_null() {
        return o(this, person.addr(), club.addr(), a, b);
    }
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((club.addr() + club::FAV_STAFF1, 0x18));
    let pref = person.staff_preferences();
    if pref != 0 {
        reg.push((pref + preferences::STAFF_FAVOURITE_CLUBS1, 0x18));
    }
    let before = crate::comparison::MemorySnapshot::read(&reg);
    SUPPORTERS_PLAYER_OF_YEAR_DRY_RUN.store(true, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| add_supporters_player_of_year_record(this, person.addr(), club.addr(), a, b)));
    SUPPORTERS_PLAYER_OF_YEAR_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&reg);
    before.write_back();
    o(this, person.addr(), club.addr(), a, b);
    let mo = crate::comparison::MemorySnapshot::read(&reg);
    SCOREBOARD.record(mo == mr, || format!("add_supporters_player_of_year_record(person {:#x}, club {:#x}) original={:x?} rust={:x?}", person.addr(), club.addr(), mo, mr));
}

/// Comparer for `add_cup_runners_up_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_cup_runners_up_record(this: usize, club: usize, game: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_ADD_CUP_RUNNERS_UP_RECORD);
    compare_cup_placed("add_cup_runners_up_record", Club(club), Fixture(game), MatchRecord(fixture), || o(this, club, game, fixture),
        || add_cup_runners_up_record(this, club, game, fixture))
}

/// Comparer for `add_cup_third_place_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_cup_third_place_record(this: usize, club: usize, game: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_ADD_CUP_THIRD_PLACE_RECORD);
    compare_cup_placed("add_cup_third_place_record", Club(club), Fixture(game), MatchRecord(fixture), || o(this, club, game, fixture),
        || add_cup_third_place_record(this, club, game, fixture))
}

/// Comparer for `record_manager_job_change`.
///
/// A comparer in rehearsal mode: the manager's record created beforehand (`get_manager_record`, as the original routine would do on
/// the two paths that need it), the copy without the histories and the original from the same state (the record, 0xd2
/// bytes, and the static date of `exe::date_days_since`).
///
/// Nulls: only the original.
pub(crate) unsafe extern "thiscall" fn compare_record_manager_job_change(this: usize, manager: usize, club: usize, signed: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_RECORD_MANAGER_JOB_CHANGE);
    if club == 0 || manager == 0 {
        return o(this, manager, club, signed);
    }
    let mut reg = vec![(G_DAYS_SINCE_SCRATCH_DATE, 8usize)];
    if is_national_team(club) == 0 || signed as u8 == 1 {
        let r = exe::staff_records_get_manager_record(this, manager, 1);
        if r != 0 {
            reg.push((r, 0xd2));
        }
    }
    let before = crate::comparison::MemorySnapshot::read(&reg);
    CUP_PLACED_CLUB_DRY_RUN.store(true, Relaxed);
    record_manager_job_change(this, manager, club, signed);
    CUP_PLACED_CLUB_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&reg);
    before.write_back();
    o(this, manager, club, signed);
    let mo = crate::comparison::MemorySnapshot::read(&reg);
    SCOREBOARD.record(mo == mr, || format!("record_manager_job_change(manager {:#x}, club {:#x}, {}) original={:x?} rust={:x?}", manager, club, signed as u8, mo, mr));
}

/// Comparer for `add_team_of_year_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_team_of_year_record(this: usize, person: usize, club: usize, prize: usize, a: u32, b: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32)>(IDX_ADD_TEAM_OF_YEAR_RECORD)(this, person, club, prize, a, b)
}

/// Comparer for `staff_records_compare_clubs_by_manager_points`.
pub(crate) unsafe extern "C" fn compare_staff_records_compare_clubs_by_manager_points(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_STAFF_RECORDS_COMPARE_CLUBS_BY_MANAGER_POINTS)(a, b);
    let n = staff_records_compare_clubs_by_manager_points(a, b);
    SCOREBOARD.record(r == n, || format!("staff_records_compare_clubs_by_manager_points(clubs {:x}, {:x}) original={} rust={}", read_usize(a), read_usize(b), r, n));
    r
}

/// Comparer for `add_promotion_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_promotion_record(this: usize, club: usize, comp: usize, weight: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_ADD_PROMOTION_RECORD);
    let reg = if club != 0 && comp != 0 { promotion_regions(this, Club(club), true) } else { None };
    let reg = match reg {
        Some(r) => r,
        None => return o(this, club, comp, weight),
    };
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, club, comp, weight),
        || crate::rng::without_counting(|| apply_promotion(this, Club(club), Competition(comp), weight, false)));
    SCOREBOARD.record(igual, || format!("add_promotion_record(club {:x}, weight {}) {:x?} x {:x?}", club, weight as u8 as i8, mo, mr));
}

/// Comparer for `add_relegation_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_relegation_record(this: usize, club: usize, comp: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ADD_RELEGATION_RECORD);
    let reg = if club != 0 && comp != 0 { promotion_regions(this, Club(club), false) } else { None };
    let reg = match reg {
        Some(r) => r,
        None => return o(this, club, comp),
    };
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, club, comp),
        || crate::rng::without_counting(|| apply_relegation(this, Club(club), Competition(comp), false)));
    SCOREBOARD.record(igual, || format!("add_relegation_record(club {:x}) {:x?} x {:x?}", club, mo, mr));
}

/// Comparer for `add_qualified_for_round_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_qualified_for_round_record(this: usize, club: usize, comp: usize, stage: u32, round: u32, weight: u32) {
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32)>(IDX_ADD_QUALIFIED_FOR_ROUND_RECORD);
    if club.is_null() || club.manager().addr() == 0 {
        return o(this, club.addr(), comp, stage, round, weight);
    }
    let r = exe::staff_records_get_manager_record(this, club.manager().addr(), 1);
    if r == 0 {
        return o(this, club.addr(), comp, stage, round, weight);
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(r, 0xd2)], || o(this, club.addr(), comp, stage, round, weight),
        || record_qualification(this, club, Competition(comp), stage, round, weight, false));
    SCOREBOARD.record(igual, || format!("add_qualified_for_round_record(club {:x}, weight {}) {:x?} x {:x?}", club.addr(), weight as u8 as i8, mo, mr));
}

/// Comparer for `add_transfer_records`.
///
/// Side by side over global [0xae1080], the random generator state (the offer value may ask for the valuation), the
/// transfer list (the cursor) and the records of the two managers (created beforehand only when the original asks for
/// them); the copy runs without the file histories, which the original has already written, and without counting the
/// random draws.
pub(crate) unsafe extern "thiscall" fn compare_add_transfer_records(this: usize, t: usize) {
    let t = Offer(t);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ADD_TRANSFER_RECORDS);
    let (pessoa, _, vendedor, comprador) = transfer_parties(t);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((G_CONTRACT_LOOKUP_RESULT, 4));
    if read_usize(t.addr() + 4) != 0 {
        reg.push((read_usize(t.addr() + 4), 0xe));
    }
    for (clube, cargo) in [(comprador, t.job_type()), (vendedor, read_u8(pessoa + staff::JOB_FOR_CLUB))] {
        if clube != 0 && read_usize(clube + club::MANAGER) != 0 && staff_records_is_player_job(cargo) {
            let r = staff_records_manager_record(this, Staff(read_usize(clube + club::MANAGER)));
            if r != 0 {
                reg.push((r, 0xd2));
            }
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, t.addr()),
        || crate::rng::without_counting(|| record_transfer(this, t, false)));
    SCOREBOARD.record(igual, || format!("add_transfer_records(person {:x}) {:x?} x {:x?}", pessoa, mo, mr));
}

/// Comparer for `add_knocked_out_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_knocked_out_record(this: usize, club: usize, comp: usize, stage: u32, round: u32, x: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32)>(IDX_ADD_KNOCKED_OUT_RECORD)(this, club, comp, stage, round, x)
}

/// Comparer for `add_failed_to_qualify_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_failed_to_qualify_record(this: usize, club: usize, comp: usize, stage: u32, x: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_ADD_FAILED_TO_QUALIFY_RECORD)(this, club, comp, stage, x)
}

/// Comparer for `staff_records_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_staff_records_daily_update(this: usize, data: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_STAFF_RECORDS_DAILY_UPDATE);
    let turned = date_month(data) as i32 != read_i16(this + staff_records_fields::CURRENT_MONTH) as u16 as i32 || read_i16(data + 2) != read_i16(this + staff_records_fields::CURRENT_YEAR);
    let year = read_i16(data) == 0;
    let (m, a) = (date_month(data), read_i16(data + 2));
    o(this, data);
    if !turned && !year {
        return;
    }
    let mut ok = !turned || (read_i16(this + staff_records_fields::CURRENT_MONTH) == m && read_i16(this + staff_records_fields::CURRENT_YEAR) == a);
    let mut first = -1i32;
    for k in 0..manager_record_count().max(0) {
        let e = ManagerRecord(manager_record_at(this, k));
        let certo = (!turned || ((e.month_points() as usize) == 0 && e.month_league_points() == 0)) && (!year || (e.year_points() as usize) == 0);
        if !certo && first < 0 {
            first = k;
        }
        ok &= certo;
    }
    SCOREBOARD.record(ok, || format!("staff_records_daily_update(month {}, year {}) turned {} year new {}: record {} not cleared", m, a, turned, year, first));
}

/// Comparer for `staff_records_end_season_for_nation`.
pub(crate) unsafe extern "thiscall" fn compare_staff_records_end_season_for_nation(this: usize, entry: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_STAFF_RECORDS_END_SEASON_FOR_NATION);
    let p = read_usize(entry + 4);
    if !(p != 0 && read_usize(p) == read_usize(KEY_CONTINENT_EUROPE)) && read_usize(entry) == 0 {
        return o(this, entry);
    }
    let comp = read_usize(entry);
    let id = if comp != 0 { read_i32(comp) } else { -1 };
    let n = manager_record_count().max(0);
    let mut plan = Vec::with_capacity(n as usize);
    for k in 0..n {
        let s = manager_record_at(this, k) + manager_record::SEASON_POINTS;
        let (mut liga, mut copa, mut cl, mut cc) = (read_usize(s), read_usize(s + 4), read_i32(s + 8), read_i32(s + 0xc));
        if cl == id {
            if cc == id {
                cc = -1; // the cup added to the league, which goes to the hall of fame and is zeroed
                copa = 0;
            }
            liga = 0;
            cl = -1;
        } else if cc == id {
            copa = 0;
            cc = -1;
        }
        plan.push((liga, copa, cl, cc));
    }
    o(this, entry);
    let wrong = (0..n).find(|&k| {
        let s = manager_record_at(this, k) + manager_record::SEASON_POINTS;
        plan[k as usize] != (read_usize(s), read_usize(s + 4), read_i32(s + 8), read_i32(s + 0xc))
    });
    SCOREBOARD.record(wrong.is_none(), || format!("staff_records_end_season_for_nation(competition {}) record {:?} difere of the plan", id, wrong));
}

/// Comparer for `find_manager_of_the_month`.
pub(crate) unsafe extern "thiscall" fn compare_find_manager_of_the_month(this: usize, index: i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32) -> usize>(IDX_FIND_MANAGER_OF_THE_MONTH);
    let league = League(read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((index as usize).wrapping_mul(4))));
    if league.comp_type() != comp_type::LEAGUE {
        return o(this, index);
    }
    let r = o(this, index);
    let n = find_manager_of_the_month(this, index);
    SCOREBOARD.record(r == n, || format!("find_manager_of_the_month({}) original={:x} rust={:x}", index, r, n));
    r
}

/// Comparer for `get_manager_of_year_candidates`.
pub(crate) unsafe extern "thiscall" fn compare_get_manager_of_year_candidates(this: usize, clubs: usize, n: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u8>(IDX_GET_MANAGER_OF_YEAR_CANDIDATES);
    let k = (n as u16 as i16).max(0) as usize;
    let reg = [(clubs, 4 * k), (G_SUB_WEEKS_RESULT_DATE, 8), (0xae24aa, 1)];
    let (r, c, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, clubs, n), || get_manager_of_year_candidates(this, clubs, n));
    SCOREBOARD.record(igual && r == c, || format!("get_manager_of_year_candidates({}) original={} rust={} {:x?} x {:x?}", k, r, c, mo, mr));
    r
}

/// Comparer for `get_manager_record`.
pub(crate) unsafe extern "thiscall" fn compare_get_manager_record(this: usize, person: usize, create: u32) -> usize {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_GET_MANAGER_RECORD);
    if person.is_null() {
        return o(this, person.addr(), create);
    }
    let Some(r) = manager_manager_manager_record(this, person) else {
        return o(this, person.addr(), create);
    };
    let mut reg = vec![(r, 0xd2)];
    let owner = read_u32(r + manager_record::OWNER) as i32;
    if owner != -1 && owner != read_u32(person.addr()) as i32 {
        let z = (read_u32(this + staff_records_fields::MANAGER_RECORDS) as usize).wrapping_add((read_u32((person.non_player().addr() as u32) as usize) as usize).wrapping_mul(0xd2));
        if z != r {
            reg.push((z, 0xd2));
        }
    }
    let (a, b, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, person.addr(), create), || get_manager_record(this, person.addr(), create));
    SCOREBOARD.record(igual && a == b, || format!("get_manager_record(person {:x}, create {}) original={:x} rust={:x} {:x?} x {:x?}", person.addr(), create, a, b, mo, mr));
    a
}

/// Comparer for `add_free_release_records`.
pub(crate) unsafe extern "thiscall" fn compare_add_free_release_records(this: usize, person: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ADD_FREE_RELEASE_RECORDS)(this, person)
}

/// Comparer for `add_loan_records`.
pub(crate) unsafe extern "thiscall" fn compare_add_loan_records(this: usize, person: usize, of: usize, club: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_ADD_LOAN_RECORDS)(this, person, of, club)
}

/// Comparer for `rewind_staff_history`.
pub(crate) unsafe extern "thiscall" fn compare_rewind_staff_history(this: usize, person: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_REWIND_STAFF_HISTORY);
    if person == 0 {
        return o(this, person);
    }
    let par = read_usize(this + staff_records_fields::PERSON_HISTORY_LISTS).wrapping_add(read_usize(person).wrapping_mul(8));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[(par, 8)], || o(this, person), || rewind_staff_history(this, person));
    SCOREBOARD.record(igual, || format!("rewind_staff_history({}) {:x?} x {:x?}", read_usize(person), mo, mr));
}

/// Comparer for `add_year_award_record`.
///
/// The manager side by side through his points record (created beforehand by `get_manager_record`, as the original routine would
/// do; the copy without the history entry in the file).
///
/// The player draws at random, renews the contract and sends a news item (it cannot run twice): only the original.
/// Without a person or without an award (the error box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_add_year_award_record(this: usize, p: usize, club: usize, prize: usize, a4: u32, a5: u32, credito: u32) {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, u32)>(IDX_ADD_YEAR_AWARD_RECORD);
    if p.is_null() || prize == 0 {
        return o(this, p.addr(), club, prize, a4, a5, credito);
    }
    let (t3d, t28) = (p.job_for_club(), p.job_for_nation());
    if !(t3d == 5 || t3d == 0xc || t28 == 5 || t28 == 0xc) {
        covered!("add_year_award_record player");
        return o(this, p.addr(), club, prize, a4, a5, credito);
    }
    let r = staff_records_manager_record(this, p);
    if r == 0 {
        return o(this, p.addr(), club, prize, a4, a5, credito);
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(r, 0xd2)], || o(this, p.addr(), club, prize, a4, a5, credito),
        || add_year_award(this, p, club, prize, a4, a5, credito, false));
    SCOREBOARD.record(igual, || format!("add_year_award_record({:x}, prize {:x}) {:x?} x {:x?}", p.addr(), read_usize(prize), mo, mr));
}

/// Comparer for `add_first_cap_record`.
pub(crate) unsafe extern "thiscall" fn compare_add_first_cap_record(this: usize, person: usize, opponent: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ADD_FIRST_CAP_RECORD)(this, person, opponent)
}

/// Comparer for `add_month_award_record`.
///
/// The manager side by side on his points record (created beforehand by `get_manager_record`, as the original would; the copy
/// without the history entry in the file).
///
/// The player case draws at random, renews the contract and sends a news item (it cannot run twice): only the original
/// routine. No person or no award (the box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_add_month_award_record(this: usize, p: usize, club: usize, prize: usize, a4: u32, a5: u32) {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32)>(IDX_ADD_MONTH_AWARD_RECORD);
    if p.is_null() || prize == 0 {
        return o(this, p.addr(), club, prize, a4, a5);
    }
    let (t3d, t28) = (p.job_for_club(), p.job_for_nation());
    if !(t3d == 5 || t3d == 0xc || t28 == 5 || t28 == 0xc) {
        covered!("add_month_award_record player");
        return o(this, p.addr(), club, prize, a4, a5);
    }
    let r = staff_records_manager_record(this, p);
    if r == 0 {
        return o(this, p.addr(), club, prize, a4, a5);
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(r, 0xd2)], || o(this, p.addr(), club, prize, a4, a5),
        || add_month_award_record_body(this, p, club, prize, a4, a5, false));
    SCOREBOARD.record(igual, || format!("add_month_award_record({:x}, prize {:x}) {:x?} x {:x?}", p.addr(), read_usize(prize), mo, mr));
}

/// Comparer for `clear_manager_record`.
pub(crate) unsafe extern "thiscall" fn compare_clear_manager_record(records: usize, id: *const i32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *const i32)>(IDX_CLEAR_MANAGER_RECORD);
    let r = friendly_manager_record(records, id);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(r, 210)], || o(records, id), || clear_manager_record(records, id));
    SCOREBOARD.record(igual, || format!("clear_manager_record({}) {:x?} x {:x?}", *id, mo, mr));
}
