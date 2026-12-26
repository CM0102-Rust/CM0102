use super::*;

// The comparers of the routines in ../comp/uefa_seeding.rs.

/// Comparer for `roll_coefficients`.
pub(crate) unsafe extern "thiscall" fn compare_roll_coefficients(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ROLL_COEFFICIENTS as u32);
    let reg = seeding_regions(this);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || roll_coefficients(this));
    SCOREBOARD.record(igual, || format!("roll_coefficients: differences em {:x?}", memory_diff_addresses(&mo, &mr)));
}

/// Comparer for `set_place_counts`.
pub(crate) unsafe extern "thiscall" fn compare_set_place_counts(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SET_PLACE_COUNTS as u32);
    let mut reg = vec![(this, 0x43b), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    reg.extend(crate::rng::STATE_REGIONS);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || crate::rng::without_counting(|| set_place_counts(this)));
    SCOREBOARD.record(igual, || format!("set_place_counts: differences em {:x?}", memory_diff_addresses(&mo, &mr)));
}

/// Comparer for `uefa_find_nth_unplaced_club_of_nation`.
pub(crate) unsafe extern "thiscall" fn compare_uefa_find_nth_unplaced_club_of_nation(this: u32, clubs: u32, count: u32, nation: u32, n: u32, without_slot: u32, without_human: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_UEFA_FIND_NTH_UNPLACED_CLUB_OF_NATION as u32);
    let r = o(this, clubs, count, nation, n, without_slot, without_human);
    let c = uefa_find_nth_unplaced_club_of_nation(this, clubs, count, nation, n, without_slot, without_human);
    SCOREBOARD.record(r == c, || format!("uefa_find_nth_unplaced_club_of_nation(nation {:x}, n {}, {} {}): original {:x} rust {:x}", nation, n as u8, without_slot, without_human, r, c));
    r
}

/// Comparer for `collect_european_clubs`.
pub(crate) unsafe extern "thiscall" fn compare_collect_european_clubs(this: u32, out: *mut u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *mut u32) -> u32>(IDX_COLLECT_EUROPEAN_CLUBS as u32);
    let mut t2 = 0u32;
    let reg = club_regions();
    let (a, b, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, out), || collect_european_clubs(this, &mut t2));
    let (n, m) = (a as u16 as i16, b as u16 as i16);
    let t1 = *out;
    let table = n == m && (n <= 0 || t1 == 0 || t2 == 0 || core::slice::from_raw_parts(t1 as *const u8, (n as u32 * 12) as usize) == core::slice::from_raw_parts(t2 as *const u8, (n as u32 * 12) as usize));
    if t2 != 0 {
        exe::crt_free(t2);
    }
    SCOREBOARD.record(igual && table, || format!("collect_european_clubs: {} e {} clubs, table {}, differences em {:x?}", n, m, table, memory_diff_addresses(&mo, &mr)));
    a
}

/// Comparer for `assign_champions_league_places`.
pub(crate) unsafe extern "thiscall" fn compare_assign_champions_league_places(this: u32, clubs: u32, count: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ASSIGN_CHAMPIONS_LEAGUE_PLACES as u32);
    let mut reg = club_regions();
    reg.push((this, 0x440));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, clubs, count), || assign_champions_league_places(this, clubs, count));
    SCOREBOARD.record(igual, || format!("assign_champions_league_places: differences em {:x?}", memory_diff_addresses(&mo, &mr)));
}

/// Comparer for `assign_intertoto_places`.
pub(crate) unsafe extern "thiscall" fn compare_assign_intertoto_places(this: u32, clubs: u32, count: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ASSIGN_INTERTOTO_PLACES as u32);
    if read_i16(G_CURRENT_DATE_YEAR) != 0x7d1 || read_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS) != 0 {
        return o(this, clubs, count);
    }
    let mut reg = club_regions();
    reg.push((this, 0x440));
    reg.extend(crate::rng::STATE_REGIONS);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, clubs, count), || crate::rng::without_counting(|| assign_intertoto_places(this, clubs, count)));
    SCOREBOARD.record(igual, || format!("assign_intertoto_places: differences em {:x?}", memory_diff_addresses(&mo, &mr)));
}

/// Comparer for `assign_uefa_cup_places`.
pub(crate) unsafe extern "thiscall" fn compare_assign_uefa_cup_places(this: u32, clubs: u32, count: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ASSIGN_UEFA_CUP_PLACES as u32);
    let n = (read_u32(G_CLUB_COUNT) as i32).max(0) as u32;
    // the competition history too: 0x4afd80 reorders it (tied rows: the previous order changes the club found)
    let mut reg = vec![(this, 0x698), (read_u32(G_CLUB_TABLE) as u32, n * club::SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (read_u32(G_CLUB_COMP_HISTORY_TABLE) as u32, (read_u32(G_CLUB_COMP_HISTORY_COUNT) as i32).max(0) as u32 * 0x1a)];
    reg.extend(crate::rng::STATE_REGIONS);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, clubs, count), || crate::rng::without_counting(|| assign_uefa_cup_places(this, clubs, count)));
    SCOREBOARD.record(igual, || format!("assign_uefa_cup_places: differences em {:x?}", memory_diff_addresses(&mo, &mr)));
}

/// Comparer for `pick_english_intertoto_club`.
pub(crate) unsafe extern "thiscall" fn compare_pick_english_intertoto_club(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_PICK_ENGLISH_INTERTOTO_CLUB as u32);
    if read_i16(G_CURRENT_DATE_YEAR) != 0x7d1 {
        return o(this);
    }
    let r = o(this);
    let c = pick_english_intertoto_club(this);
    SCOREBOARD.record(r == c, || format!("pick_english_intertoto_club: original {:x} rust {:x}", r, c));
    r
}

/// Comparer for `update_season`.
pub(crate) unsafe extern "thiscall" fn compare_update_season(this: u32, diario: u32) {
    // simplification: redoes the whole table and delivers news items: cannot run twice
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_UPDATE_SEASON as u32)(this, diario)
}

/// Comparer for `uefa_seeding_save_to_temp_file`.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_save_to_temp_file(this: u32) {
    // simplification: writes a file to CM3_TEMP (cannot run twice); the copy is proven by the save proof
    // (the .tmp goes into the .qst via zadd_matching_files)
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_UEFA_SEEDING_SAVE_TO_TEMP_FILE as u32)(this)
}
