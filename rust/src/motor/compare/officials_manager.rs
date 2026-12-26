use super::*;

// The comparers of the routines in ../officials_manager.rs.

/// Comparer for `record_referee_grade`.
pub(crate) unsafe extern "thiscall" fn compare_record_referee_grade(this: u32, r: *const u8) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *const u8)>(IDX_RECORD_REFEREE_GRADE as u32);
    if is_recording_top_level() || r.is_null() {
        return o(this, r);
    }
    let reg = official_record_region(this, *(r as *const i32));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, r), || record_referee_grade(this, r));
    SCOREBOARD.record(igual, || format!("record_referee_grade(rating {}) {:x?} x {:x?}", *r.add(6), mo, mr));
}

/// Comparer for `set_up_officials`.
pub(crate) unsafe extern "thiscall" fn compare_set_up_officials(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SET_UP_OFFICIALS as u32)(this);
    SCOREBOARD.record(read_usize(this + officials_manager_fields::NATION_BLOCKS) != 0 && read_i32(this + officials_manager_fields::BUSY_COUNT) == read_i32(G_OFFICIAL_COUNT) && read_usize(this + officials_manager_fields::BUSY_FLAGS) != 0,
        || format!("set_up_officials: blocos {:x}, count {} x {}", read_usize(this + officials_manager_fields::NATION_BLOCKS), read_i32(this + officials_manager_fields::BUSY_COUNT), read_i32(G_OFFICIAL_COUNT)));
}

/// Comparer for `officials_manager_compare_comp_level`.
pub(crate) unsafe extern "C" fn compare_officials_manager_compare_comp_level(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_OFFICIALS_MANAGER_COMPARE_COMP_LEVEL as u32)(a, b);
    let n = officials_manager_compare_comp_level(a, b);
    SCOREBOARD.record(r == n, || format!("officials_manager_compare_comp_level({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `officials_manager_compare_nation_then_quality_desc`.
pub(crate) unsafe extern "C" fn compare_officials_manager_compare_nation_then_quality_desc(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_OFFICIALS_MANAGER_COMPARE_NATION_THEN_QUALITY_DESC as u32)(a, b);
    let n = officials_manager_compare_nation_then_quality_desc(a, b);
    SCOREBOARD.record(r == n, || format!("officials_manager_compare_nation_then_quality_desc({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `officials_manager_compare_nation_then_quality_asc`.
pub(crate) unsafe extern "C" fn compare_officials_manager_compare_nation_then_quality_asc(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_OFFICIALS_MANAGER_COMPARE_NATION_THEN_QUALITY_ASC as u32)(a, b);
    let n = officials_manager_compare_nation_then_quality_asc(a, b);
    SCOREBOARD.record(r == n, || format!("officials_manager_compare_nation_then_quality_asc({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `choose_match_official`.
pub(crate) unsafe extern "thiscall" fn compare_choose_match_official(this: u32, game: u32, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CHOOSE_MATCH_OFFICIAL as u32);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((out, 2));
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, game, out),
        || crate::rng::without_counting(|| choose_match_official(this, game, out)));
    SCOREBOARD.record(igual && r == n, || format!("choose_match_official(game {:#x}) original={:#x} {:x?} rust={:#x} {:x?}", game, r, mo, n, mr));
    r
}

/// Comparer for `clear_busy_flags`.
pub(crate) unsafe extern "thiscall" fn compare_clear_busy_flags(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CLEAR_BUSY_FLAGS as u32);
    let n = read_i32(this + officials_manager_fields::BUSY_COUNT);
    let reg = if n > 0 && read_usize(this + officials_manager_fields::BUSY_FLAGS) != 0 { vec![(read_usize(this + officials_manager_fields::BUSY_FLAGS), n as u32)] } else { Vec::new() };
    let (r, m, igual, _, _) = crate::comparison::side_by_side(&reg, || o(this), || clear_busy_flags(this));
    SCOREBOARD.record(igual && r == m, || format!("clear_busy_flags(count {}) original={} rust={} memory equal {}", n, r, m, igual));
    r
}

/// Comparer for `renew_officials`.
pub(crate) unsafe extern "thiscall" fn compare_renew_officials(this: u32, comp: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_RENEW_OFFICIALS as u32);
    let total = read_i32(G_OFFICIAL_COUNT).max(0) as u32;
    if read_usize(G_OFFICIAL_TABLE) == 0 || read_usize(this) == 0 {
        return o(this, comp);
    }
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(read_usize(G_OFFICIAL_TABLE), total * 0x2b), (read_usize(this), total * 0x11), (G_MOUSE_LEFT_BUTTON_DOWN, 4)]);
    let fix = core::cell::Cell::new(false);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, comp), || {
        let (v, acted) = crate::comparison::with_fix_check(|| crate::rng::without_counting(|| renew_officials(this, comp)));
        fix.set(acted);
        v
    });
    // the approved fix 0x79cee0 (the referee's second name from the second-name table) is not a divergence
    SCOREBOARD.record((igual || fix.get()) && r == n, || {
        let (a, b) = (&mo.0, &mr.0);
        let dif: Vec<u32> = (0..a.len()).flat_map(|q| (0..a[q].1.len()).filter(move |&i| a[q].1[i] != b[q].1[i]).map(move |i| a[q].0 + (i as u32))).take(16).collect();
        format!("renew_officials(comp {:#x}) original={} rust={}, differences em {:x?}", comp, r, n, dif)
    });
    r
}

/// Comparer for `officials_manager_add_random_officials`.
///
/// The routine reallocates and sorts (it cannot run twice): only the original routine, after a dry run. The dry run
/// generates the copy's `conta` sheets (generate_official, without counting the random draws) in its own area from the
/// same random generator state, which is restored; then the original runs.
///
/// It checks the final random state, the new count ([0xae2390] + conta) and that each sheet from the dry run is in the
/// sorted table (fields the original writes). Non-positive count or nation without a continent: only the original.
pub(crate) unsafe extern "thiscall" fn compare_officials_manager_add_random_officials(this: u32, count: i32, nation: u32) {
    let nation = Nation(nation);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, u32)>(IDX_OFFICIALS_MANAGER_ADD_RANDOM_OFFICIALS as u32);
    if count <= 0 || (!nation.is_null() && nation.continent() == 0) {
        return o(this, count, nation.addr());
    }
    let state = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let mut novas = vec![[0u8; 0x2b]; count as u32 as usize];
    crate::rng::pause_trace(|| crate::rng::without_counting(|| {
        for g in novas.iter_mut() {
            generate_official(g.as_mut_ptr() as u32, nation);
        }
    }));
    let state_rust = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    state.write_back();
    let before = read_i32(G_OFFICIAL_COUNT);
    o(this, count, nation.addr());
    let state_orig = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let total = read_i32(G_OFFICIAL_COUNT);
    let t = read_usize(G_OFFICIAL_TABLE);
    let mut used = vec![false; total.max(0) as u32 as usize];
    let mut missing = Vec::new();
    for (k, g) in novas.iter().enumerate() {
        match (0..used.len()).find(|&j| !used[j] && same_official_record(g, t + ((j * 0x2b) as u32))) {
            Some(j) => used[j] = true,
            None => missing.push(k),
        }
    }
    let same = state_orig == state_rust && total == before.wrapping_add(count) && missing.is_empty();
    SCOREBOARD.record(same, || format!("officials_manager_add_random_officials(count {}, nation {:#x}) total {} (before {}), draw equal {}, sheets of the copy ausentes {:?}",
        count, nation.addr(), total, before, state_orig == state_rust, missing));
}

/// Comparer for `officials_manager_validate_officials`.
pub(crate) unsafe extern "C" fn compare_officials_manager_validate_officials() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_OFFICIALS_MANAGER_VALIDATE_OFFICIALS as u32);
    let total = read_i32(G_OFFICIAL_COUNT).max(0) as u32;
    if read_usize(G_OFFICIAL_TABLE) == 0 {
        return o();
    }
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((read_usize(G_OFFICIAL_TABLE), total * 0x2b));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(), || crate::rng::without_counting(|| officials_manager_validate_officials()));
    SCOREBOARD.record(igual, || {
        let (a, b) = (&mo.0, &mr.0);
        let dif: Vec<u32> = (0..a.len()).flat_map(|q| (0..a[q].1.len()).filter(move |&i| a[q].1[i] != b[q].1[i]).map(move |i| a[q].0 + (i as u32))).take(16).collect();
        format!("officials_manager_validate_officials ({} sheets) differences em {:x?}", total, dif)
    });
}

/// Comparer for `officials_manager_operator`.
pub(crate) unsafe extern "thiscall" fn compare_officials_manager_operator(this: u32, src: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_OFFICIALS_MANAGER_OPERATOR as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, 0x2b)], || o(this, src), || officials_manager_operator(this, src));
    SCOREBOARD.record(igual && r == n, || format!("officials_manager_operator(src {:#x}) original={:#x} {:x?} rust={:#x} {:x?}", src, r, mo, n, mr));
    r
}

/// Comparer for `save_official_stats`.
pub(crate) unsafe extern "thiscall" fn compare_save_official_stats(this: u32, save: u32) -> u8 {
    // simplification: writes to the save container (cannot run twice); the copy is proven by the save proof
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_SAVE_OFFICIAL_STATS as u32)(this, save)
}
