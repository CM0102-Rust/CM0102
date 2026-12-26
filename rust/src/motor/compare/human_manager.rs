use super::*;

// The comparers of the routines in ../human_manager.rs.

/// Comparer for `get_active_tactic`.
pub(crate) unsafe extern "thiscall" fn compare_get_active_tactic(this: u32, manager: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GET_ACTIVE_TACTIC as u32);
    let t = manager_or_current_human(manager);
    if t == 0 || human_manager_human_manager_index(this, t).is_none() {
        return o(this, manager);
    }
    let r = o(this, manager);
    let n = get_active_tactic(this, manager);
    SCOREBOARD.record(r == n, || format!("get_active_tactic(manager {:#x}) original={:#x} rust={:#x}", manager, r, n));
    r
}

/// Comparer for `select_tactic_slot`.
pub(crate) unsafe extern "thiscall" fn compare_select_tactic_slot(this: u32, reserve: u32, club: u32, manager: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_SELECT_TACTIC_SLOT as u32);
    let t = manager_or_current_human(manager);
    let Some(k) = (if t != 0 { human_manager_human_manager_index(this, t) } else { None }) else {
        return o(this, reserve, club, manager);
    };
    let reg = [(human_manager_record_at(this, k) + human_manager_record::ACTIVE_TACTIC_SLOT, 1)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, reserve, club, manager), || select_tactic_slot(this, reserve, club, manager));
    SCOREBOARD.record(igual, || format!("select_tactic_slot(reserve {}, club {:#x}, manager {:#x}) {:x?} x {:x?}", reserve, club, manager, mo, mr));
}

/// Comparer for `clear_invalid_watched_fixtures`.
pub(crate) unsafe extern "thiscall" fn compare_clear_invalid_watched_fixtures(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CLEAR_INVALID_WATCHED_FIXTURES as u32);
    let reg: Vec<(u32, u32)> = (0..0x10).map(|i| (human_manager_watched_match_record(this, i), 79)).collect();
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this), || clear_invalid_watched_fixtures(this));
    SCOREBOARD.record(igual && r == n, || format!("clear_invalid_watched_fixtures {:x?} x {:x?}", mo, mr));
    r
}

/// Comparer for `is_fixture_watched`.
pub(crate) unsafe extern "thiscall" fn compare_is_fixture_watched(this: u32, fixture: u32) -> u32 {
    // 0x5fe290 only reads: can run on both sides
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_IS_FIXTURE_WATCHED as u32);
    if fixture == 0 {
        return o(this, fixture);
    }
    let r = o(this, fixture);
    let n = is_fixture_watched(this, fixture);
    SCOREBOARD.record(r == n, || format!("is_fixture_watched original={} rust={}", r, n));
    r
}

/// Comparer for `has_nickname`.
pub(crate) unsafe extern "thiscall" fn compare_has_nickname(this: u32, person: u32, human: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_HAS_NICKNAME as u32);
    if person != 0 && matches!(human_index_for_nickname(this, human), Some(None)) {
        return o(this, person, human);
    }
    let r = o(this, person, human);
    let n = has_nickname(this, person, human);
    SCOREBOARD.record(r == n, || format!("has_nickname original={} rust={}", r, n));
    r
}

/// Comparer for `get_holiday_stamp`.
pub(crate) unsafe extern "thiscall" fn compare_get_holiday_stamp(manager: u32, person: u32) -> u32 {
    if human_manager_record(manager, person).is_none() {
        return original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GET_HOLIDAY_STAMP as u32)(manager, person);
    }
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GET_HOLIDAY_STAMP as u32)(manager, person);
    let n = get_holiday_stamp(manager, person);
    SCOREBOARD.record(r == n, || format!("get_holiday_stamp original={} rust={}", r, n));
    r
}

/// Comparer for `get_saved_lineup`.
pub(crate) unsafe extern "thiscall" fn compare_get_saved_lineup(manager: u32, person: u32) -> u32 {
    if human_manager_record(manager, person).is_none() {
        return original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GET_SAVED_LINEUP as u32)(manager, person);
    }
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GET_SAVED_LINEUP as u32)(manager, person);
    let n = get_saved_lineup(manager, person);
    SCOREBOARD.record(r == n, || format!("get_saved_lineup original={:#x} rust={:#x}", r, n));
    r
}

/// Comparer for `human_manager_get_stand_in_manager`.
pub(crate) unsafe extern "C" fn compare_human_manager_get_stand_in_manager(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_HUMAN_MANAGER_GET_STAND_IN_MANAGER as u32)(club);
    let n = human_manager_get_stand_in_manager(club);
    SCOREBOARD.record(r == n, || format!("human_manager_get_stand_in_manager({:#x}) original={:#x} rust={:#x}", club, r, n));
    r
}

/// Comparer for `is_watching_fixture`.
pub(crate) unsafe extern "thiscall" fn compare_is_watching_fixture(this: u32, fixture: u32, human: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_IS_WATCHING_FIXTURE as u32);
    let r = o(this, fixture, human);
    // simplification: the error cases (message box) only in the original
    if fixture == 0 || formation_watched_match_record(this, human).is_err() {
        return r;
    }
    let n = is_watching_fixture(this, fixture, human);
    SCOREBOARD.record(r == n, || format!("is_watching_fixture original={} rust={}", r, n));
    r
}

/// Comparer for `can_watch_fixture`.
pub(crate) unsafe extern "thiscall" fn compare_can_watch_fixture(this: u32, fixture: u32, human: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CAN_WATCH_FIXTURE as u32)(this, fixture, human);
    if fixture == 0 {
        return r;
    }
    let n = can_watch_fixture(this, fixture, human);
    SCOREBOARD.record(r == n, || format!("can_watch_fixture(match {:x}, human {:x}) original={} rust={}", fixture, human, r, n));
    r
}

/// Comparer for `remove_nickname_from_all`.
pub(crate) unsafe extern "thiscall" fn compare_remove_nickname_from_all(this: u32, id: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_REMOVE_NICKNAME_FROM_ALL as u32);
    let n = read_u32(this + 4) as i32;
    if id == 0 || n <= 0 {
        return o(this, id);
    }
    let mut reg = Vec::new();
    for c in 0..n.min(128) {
        let g = (read_u32(this) as u32).wrapping_add(c as u32 * 0xa6ef);
        if g != 0 && read_u32(g + human_manager_record::NICKNAMES) != 0 {
            reg.push((g + human_manager_record::NICKNAMES, 0xc));
            reg.push((read_u32(g + human_manager_record::NICKNAMES) as u32, (read_u32(g + human_manager_record::NICKNAME_COUNT) as i32).max(0) as u32 * 30));
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, id), || remove_nickname_from_all(this, id));
    SCOREBOARD.record(igual, || format!("remove_nickname_from_all({:x}) {:x?} x {:x?}", id, mo, mr));
}

/// Comparer for `human_runs_club`.
pub(crate) unsafe extern "C" fn compare_human_runs_club(club: u32, any: u32, force: i8) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32, i8) -> u32>(IDX_HUMAN_RUNS_CLUB as u32)(club, any, force);
    let n = human_runs_club(club, any, force);
    SCOREBOARD.record(r == n, || format!("human_runs_club({:#x}, {}, {}) original={} rust={}", club, any, force, r, n));
    r
}

/// Comparer for `set_human_field`.
pub(crate) unsafe extern "thiscall" fn compare_set_human_field(t: u32, value: u32, manager: *const i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *const i32) -> u32>(IDX_SET_HUMAN_FIELD as u32);
    let mut p = manager;
    if p.is_null() {
        let team = read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32;
        p = (core::ptr::read_unaligned((0xb74c26 + team * 0x300) as u32 as *const u32) as *const i32);
    }
    let reg = if p.is_null() {
        vec![]
    } else {
        let i = (*p).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10);
        if i < 0 || i > read_i32(t + 4).wrapping_sub(1) { vec![] } else { vec![(read_usize(t) + i as u32 * 0xa6ef + human_manager_record::HOLIDAY_STAMP, 4)] }
    };
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(t, value, manager), || set_human_field(t, value, manager));
    SCOREBOARD.record(igual && r == v, || format!("set_human_field({:#x}, {:#x}, {:p}) original={} {:x?} rust={} {:x?}", t, value, manager, r, mo, v, mr));
    r
}

/// Comparer for `set_on_holiday`.
pub(crate) unsafe extern "thiscall" fn compare_set_on_holiday(this: u32, holiday: u32, manager: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_SET_ON_HOLIDAY as u32);
    let t = if manager != 0 { manager } else { read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as u32)) };
    let i = if t == 0 { -1 } else { (read_usize(t) as i32).wrapping_sub(read_usize(G_STAFF_COUNT) as i32).wrapping_add(0x10) };
    if i < 0 || i > (read_usize(this + 4) as i32).wrapping_sub(1) {
        return o(this, holiday, manager); // the message box: original only
    }
    let mark = read_usize(this).wrapping_add((i as u32).wrapping_mul(0xa6ef)).wrapping_add(0x9a01);
    let (antes, conta) = (read_usize(mark), read_usize(this + human_manager_fields::HOLIDAY_COUNT) as i32);
    let expected = conta + if holiday != 0 && antes == 0 { 1 } else if holiday == 0 && antes != 0 { -1 } else { 0 };
    o(this, holiday, manager);
    let (depois, conta2) = (read_usize(mark) as u32, read_usize(this + human_manager_fields::HOLIDAY_COUNT) as i32);
    SCOREBOARD.record(depois == holiday && conta2 == expected, || format!("set_on_holiday({}, manager {:x}): mark {:x} -> {:x}, count {} -> {} (esperava {})", holiday, t, antes, depois, conta, conta2, expected));
}

/// Comparer for `square_bit`.
pub(crate) unsafe extern "stdcall" fn compare_square_bit(code: i16) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(i16) -> u32>(IDX_SQUARE_BIT as u32)(code);
    let v = square_bit(code);
    SCOREBOARD.record(r == v, || format!("square_bit({:#x}) original={:#x} rust={:#x}", code, r, v));
    r
}

/// Comparer for `split_mask`.
pub(crate) unsafe extern "C" fn compare_split_mask(m: u32, setor: *mut u16, side: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u16, *mut u16) -> u32>(IDX_SPLIT_MASK as u32);
    let reg = [(setor as u32, 2), (side as u32, 2)];
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(m, setor, side), || split_mask(m, setor, side));
    SCOREBOARD.record(igual && r == v, || format!("split_mask({:#x}) original={} {:x?} rust={} {:x?}", m, r, mo, v, mr));
    r
}

/// Comparer for `human_club`.
pub(crate) unsafe extern "C" fn compare_human_club(club: u32, a: u32, b: u8, person: u32, c: u32) -> u32 {
    if is_recording_post_match() {
        let o = original_fn::<unsafe extern "C" fn(u32, u32, u8, u32, u32) -> u32>(IDX_HUMAN_CLUB as u32);
        return call_recording(FN_HUMAN_MANAGER_IS_HUMAN_CLUB, 0, [club as u32, a, b as u32, person as u32, c], || o(club, a, b, person, c));
    }
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u8, u32, u32) -> u32>(IDX_HUMAN_CLUB as u32)(club, a, b, person, c);
    let v = human_club(club, a, b, person, c);
    SCOREBOARD.record(r == v, || format!("human_club({:#x}, {}, {}, {:#x}, {}) original={} rust={}", club, a, b, person, c, r, v));
    r
}

/// Comparer for `manager_9a06`.
pub(crate) unsafe extern "thiscall" fn compare_manager_9a06(this: u32, person: u32, out: *mut u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut u32) -> u8>(IDX_MANAGER_9A06 as u32);
    let reg: Vec<(u32, u32)> = if out.is_null() { vec![] } else { vec![(out as u32, 4)] };
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, person, out), || manager_9a06(this, person, out));
    SCOREBOARD.record(igual && r == v, || format!("manager_9a06 original={} {:x?} rust={} {:x?}", r, mo, v, mr));
    r
}
