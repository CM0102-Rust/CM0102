use super::*;

// The comparers of the routines in ../award/month_ratings.rs.

/// Comparer for `record_match_ratings`.
pub(crate) unsafe extern "thiscall" fn compare_record_match_ratings(this: u32, game: u32, fixture: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_RECORD_MATCH_RATINGS as u32);
    let (tab, n, cap) = (read_usize(this), read_i32(this + 4), read_i32(this + 8));
    if tab == 0 || n < 0 || cap.wrapping_sub(n) < 40 {
        // simplification: the table may grow (realloc): original only; 0x767fa0 compares each rating
        return o(this, game, fixture);
    }
    let regions = [(this, 12), (tab, (n as u32 + 40) * 12)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, game, fixture), || record_match_ratings(this, game, fixture));
    SCOREBOARD.record(igual, || format!("record_match_ratings(this {:#x}) original={:x?} rust={:x?}", this, mo, mr));
}

/// Comparer for `add_player_rating`.
pub(crate) unsafe extern "thiscall" fn compare_add_player_rating(this: u32, e: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_ADD_PLAYER_RATING as u32);
    let (tab, n, cap) = (read_usize(this), read_i32(this + 4), read_i32(this + 8));
    let found = tab != 0 && (0..n.max(0) as u32).any(|k| read_i32(tab + k * 12) == read_i32(e));
    if tab == 0 || n < 0 || (n >= cap && !found) {
        // simplification: the table grows (malloc/realloc): original only
        return o(this, e);
    }
    let slots = if n < cap { n as u32 + 1 } else { n as u32 };
    let regions = [(this, 12), (tab, slots * 12)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, e), || add_player_rating(this, e));
    SCOREBOARD.record(igual, || format!("add_player_rating(person {}) original={:x?} rust={:x?}", read_i32(e), mo, mr));
}

/// Comparer for `find_best_player`.
pub(crate) unsafe extern "thiscall" fn compare_find_best_player(this: u32, league: i32, age: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, u32) -> u32>(IDX_FIND_BEST_PLAYER as u32);
    let (tab, n) = (read_usize(this), read_i32(this + 4));
    let regions: Vec<(u32, u32)> = if tab != 0 && n > 0 { vec![(tab, n as u32 * 12)] } else { Vec::new() };
    let (r, m, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, league, age), || find_best_player(this, league, age));
    SCOREBOARD.record(igual && r == m, || format!("find_best_player(league {}, age {}) original={:#x} {:x?} rust={:#x} {:x?}", league, age as u8 as i8, r, mo, m, mr));
    r
}
