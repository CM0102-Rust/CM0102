use super::*;

// The comparers of the routines in ../player_search.rs.

/// Comparer for `player_search_record_scouted_club_match`.
///
/// Comparer of `player_search_record_scouted_club_match`: side by side over the 50 slots (the whole record).
///
/// With the masks on and the club's manager human, `exe::fog_of_war_map_raise_knowledge` writes what is known about the player and draws at random:
/// then only the original routine runs (simplification: the case of a human scouting their own club; the automatic
/// career never reaches this routine).
pub(crate) unsafe extern "thiscall" fn compare_player_search_record_scouted_club_match(this: u32, game: u32, result: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_PLAYER_SEARCH_RECORD_SCOUTED_CLUB_MATCH as u32);
    let club_obs = friendly_club_by_id(read_usize(this));
    if read_u8(G_ATTRIBUTE_MASKING_ENABLED) != 0 && club_obs.manager().addr() != 0 {
        o(this, game, result);
        return;
    }
    let regions = [(this, 4 + 0x32 * 0x1a2), (0xae24d0, 0x100), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    let ((), (), igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, game, result),
        || player_search_record_scouted_club_match(this, game, result));
    SCOREBOARD.record(igual, || format!("player_search_record_scouted_club_match(club {:#x}, game {:#x}) {:x?} x {:x?}", read_usize(this), game, mo, mr));
}

/// Comparer for `player_search_scout_match` (`player_search_scout_match`; comparison mode: see the header of motor.rs).
///
/// The report draws random numbers (`exe::player_search_report_on_player`, `exe::fog_of_war_map_raise_knowledge`) and puts records in the output (allocates): only the original
/// runs. Beforehand, the copy as a dry run decides up to the report without the side effects (no history and no report,
/// with the random generator state saved and restored) and states the return value and whether the start of the list
/// moves to tomorrow; the original must match.
pub(crate) unsafe extern "thiscall" fn compare_player_search_scout_match(this: u32, game: u32, result: u32, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_PLAYER_SEARCH_SCOUT_MATCH as u32);
    if game == 0 || result == 0 {
        return o(this, game, result, out);
    }
    let state = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let before = (read_usize(this + player_search_fields::SCOUTING_START_DATE), read_usize(this + player_search_fields::SCOUTING_START_DATE + 4));
    SCOUT_MATCH_DRY_RUN.store(true, Relaxed);
    SCOUT_MATCH_WOULD_REPORT.store(false, Relaxed);
    let n = crate::rng::without_counting(|| player_search_scout_match(this, game, result, out));
    SCOUT_MATCH_DRY_RUN.store(false, Relaxed);
    let relata = SCOUT_MATCH_WOULD_REPORT.load(Relaxed);
    state.write_back();
    let predicted = if relata {
        let mut t = [0u32; 2];
        let a = exe::date_add_days(G_CURRENT_DATE, t.as_mut_ptr() as u32, 1);
        (read_i16(a + 2) as u16, read_i16(a))
    } else {
        (read_i16(this + player_search_fields::SCOUTING_START_YEAR) as u16, read_i16(this + player_search_fields::SCOUTING_START_DATE))
    };
    let r = o(this, game, result, out);
    let after = (read_i16(this + player_search_fields::SCOUTING_START_YEAR) as u16, read_i16(this + player_search_fields::SCOUTING_START_DATE));
    SCOREBOARD.record(r == n && after == predicted, || format!("player_search_scout_match(list {:#x}, game {:#x}) original={} dry run={} start before {:x?} predicted {:x?} after {:x?}",
        this, game, r, n, before, predicted, after));
    r
}

/// Comparer for `contains_player`.
pub(crate) unsafe extern "thiscall" fn compare_contains_player(this: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONTAINS_PLAYER as u32);
    if person == 0 {
        return o(this, person);
    }
    let r = o(this, person);
    let n = contains_player(this, person);
    SCOREBOARD.record(r == n, || format!("contains_player(search {:x}, person {:x}) original={} rust={}", this, person, r, n));
    r
}

/// Comparer for `player_search_find_or_claim_player_slot`.
pub(crate) unsafe extern "thiscall" fn compare_player_search_find_or_claim_player_slot(this: u32, person: u32, reservar: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_PLAYER_SEARCH_FIND_OR_CLAIM_PLAYER_SLOT as u32);
    if person == 0 {
        return o(this, person, reservar);
    }
    if reservar == 0 {
        let r = o(this, person, reservar);
        let n = player_search_find_or_claim_player_slot(this, person, reservar);
        SCOREBOARD.record(r == n, || format!("player_search_find_or_claim_player_slot(record {:x}, person {:x}) original={:x} rust={:x}", this, person, r, n));
        return r;
    }
    let (r, n, igual, _, _) = crate::comparison::side_by_side(&[((this + 4) as usize as u32, 0x32 * 0x1a2)], || o(this, person, reservar), || player_search_find_or_claim_player_slot(this, person, reservar));
    SCOREBOARD.record(igual && r == n, || format!("player_search_find_or_claim_player_slot(record {:x}, person {:x}, reservar) original={:x} rust={:x} equal={}", this, person, r, n, igual));
    r
}

/// Comparer for `player_search_get_club_target_rating`.
pub(crate) unsafe extern "C" fn compare_player_search_get_club_target_rating(club: u32, base: *mut i32, forced: *const i16) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(u32, *mut i32, *const i16) -> i32>(IDX_PLAYER_SEARCH_GET_CLUB_TARGET_RATING as u32);
    let (mut bo, mut br) = (0x7fff_0001_i32, 0x7fff_0002_i32);
    let r = o(club, &mut bo, forced);
    let n = player_search_get_club_target_rating(club, &mut br, forced);
    SCOREBOARD.record(r == n && bo == br, || format!("player_search_get_club_target_rating({:x}, forced {}) {}/{} base {}/{}", club, if forced.is_null() { -1 } else { *forced as i32 }, r, n, bo, br));
    if !base.is_null() {
        *base = bo;
    }
    r
}

/// Comparer for `player_search_slot_get_match_entry`.
pub(crate) unsafe extern "thiscall" fn compare_player_search_slot_get_match_entry(this: u32, i: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_PLAYER_SEARCH_SLOT_GET_MATCH_ENTRY as u32)(this, i);
    let n = player_search_slot_get_match_entry(this, i);
    SCOREBOARD.record(r == n, || format!("player_search_slot_get_match_entry({:x}, {}) {:x}/{:x}", this, i as u8 as i8, r, n));
    r
}

/// Comparer for `player_search_slot_sum_goals`.
pub(crate) unsafe extern "thiscall" fn compare_player_search_slot_sum_goals(this: u32) -> u16 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u16>(IDX_PLAYER_SEARCH_SLOT_SUM_GOALS as u32)(this);
    let n = player_search_slot_sum_goals(this);
    SCOREBOARD.record(r == n, || format!("player_search_slot_sum_goals({:x}) {}/{}", this, r, n));
    r
}

/// Comparer for `set_slot_index`.
pub(crate) unsafe extern "thiscall" fn compare_set_slot_index(search: u32, slot: i8) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8) -> u32>(IDX_SET_SLOT_INDEX as u32);
    if !(0..=9).contains(&slot) {
        return o(search, slot);
    }
    let (ro, rr, igual, mo, mr) = crate::comparison::side_by_side(&[((search + 4) as usize as u32, 1)], || o(search, slot), || set_slot_index(search, slot));
    SCOREBOARD.record(igual && ro == rr, || format!("set_slot_index({}) original={} rust={} {:x?} x {:x?}", slot, ro, rr, mo, mr));
    ro
}

/// Comparer for `set_list_type`.
pub(crate) unsafe extern "thiscall" fn compare_set_list_type(search: u32, kind: i8) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8) -> u32>(IDX_SET_LIST_TYPE as u32);
    if !(1..=4).contains(&kind) {
        return o(search, kind);
    }
    let (ro, rr, igual, mo, mr) = crate::comparison::side_by_side(&[((search + player_search_fields::LIST_TYPE) as usize as u32, 1)], || o(search, kind), || set_list_type(search, kind));
    SCOREBOARD.record(igual && ro == rr, || format!("set_list_type({}) original={} rust={} {:x?} x {:x?}", kind, ro, rr, mo, mr));
    ro
}

/// Comparer for `set_scout`.
pub(crate) unsafe extern "thiscall" fn compare_set_scout(this: u32, scout: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SET_SCOUT as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((this + player_search_fields::SCOUT_NAME_REF) as usize as u32, 0x25)], || o(this, scout), || set_scout(this, scout));
    SCOREBOARD.record(igual && r == n, || format!("set_scout({:x}) {:x?} x {:x?}", scout, mo, mr));
    r
}

/// Comparer for `set_manager`.
pub(crate) unsafe extern "thiscall" fn compare_set_manager(search: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SET_MANAGER as u32);
    if person == 0 || read_i32(person) < read_i32(G_STAFF_COUNT) - 0x10 {
        return o(search, person);
    }
    let (ro, rr, igual, mo, mr) = crate::comparison::side_by_side(&[(search as usize as u32, 4)], || o(search, person), || set_manager(search, person));
    SCOREBOARD.record(igual && ro == rr, || format!("set_manager original={} rust={} {:x?} x {:x?}", ro, rr, mo, mr));
    ro
}

/// Comparer for `get_scout_assignment`.
pub(crate) unsafe extern "thiscall" fn compare_get_scout_assignment(this: u32, club: *mut u32, nation: *mut u32, region: *mut u8, comp: *mut u32, base: *mut u32, opponent: *mut u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *mut u32, *mut u32, *mut u8, *mut u32, *mut u32, *mut u32) -> u32>(IDX_GET_SCOUT_ASSIGNMENT as u32);
    if check_search_scout(this).is_none() {
        return o(this, club, nation, region, comp, base, opponent);
    }
    let reg = [(club as u32, 4), (nation as u32, 4), (region as u32, 1), (comp as u32, 4), (base as u32, 4), (opponent as u32, 4)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, club, nation, region, comp, base, opponent),
        || get_scout_assignment(this, club, nation, region, comp, base, opponent));
    SCOREBOARD.record(igual && r == n, || format!("get_scout_assignment original={} rust={} {:x?} x {:x?}", r, n, mo, mr));
    r
}

/// Comparer for `scout_covers_nation`.
pub(crate) unsafe extern "thiscall" fn compare_scout_covers_nation(this: u32, nation: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SCOUT_COVERS_NATION as u32);
    let reg = [(this + player_search_fields::ASSIGNED_NATION, 0x15)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, nation), || scout_covers_nation(this, nation));
    SCOREBOARD.record(igual && r == n, || format!("scout_covers_nation(nation {:#x}) original={} rust={} {:x?} x {:x?}", nation, r, n, mo, mr));
    r
}
