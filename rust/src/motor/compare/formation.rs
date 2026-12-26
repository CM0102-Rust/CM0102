use super::*;

// The comparers of the routines in ../formation.rs.

/// Comparer for `position_mask`.
pub(crate) unsafe extern "C" fn compare_position_mask(p: u32) -> u16 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u16>(IDX_POSITION_MASK as u32)(p);
    let n = position_mask(p);
    SCOREBOARD.record(r == n, || format!("position_mask({:#x}) original={:#x} rust={:#x}", p, r, n));
    r
}

/// Comparer for `pitch_cell`.
pub(crate) unsafe extern "C" fn compare_pitch_cell(mask: u32, attack: i8, band: u32, out: *mut i16) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, i8, u32, *mut i16) -> u32>(IDX_PITCH_CELL as u32);
    let reg = [(out as u32, 4)];
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(mask, attack, band, out), || pitch_cell(mask, attack, band, out));
    SCOREBOARD.record(igual && r == v, || format!("pitch_cell({:#x}, {}, {:#x}) original={} {:x?} rust={} {:x?}", mask, attack, band, r, mo, v, mr));
    r
}

/// Comparer for `set_slot_coordinate`.
pub(crate) unsafe extern "thiscall" fn compare_set_slot_coordinate(this: u32, home: u32, stage: u32, band: u32, coord: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32) -> u32>(IDX_SET_SLOT_COORDINATE as u32);
    let reg = formation_regions(this);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, home, stage, band, coord), || set_slot_coordinate(this, home, stage, band, coord));
    SCOREBOARD.record(igual && r == n, || format!("set_slot_coordinate({:x}, {}, {}, {:x}, {:x}) {}/{} {:x?} x {:x?}", this, home as u8 as i8, stage as u8 as i8, band, coord, r, n, mo, mr));
    r
}

/// Comparer for `check_duplicate_position`.
pub(crate) unsafe extern "thiscall" fn compare_check_duplicate_position(this: u32, home: u32, out: *mut u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut u32) -> u32>(IDX_CHECK_DUPLICATE_POSITION as u32);
    if !(0..=10).contains(&(home as u8 as i8)) {
        return o(this, home, out); // simplification: the box, original only
    }
    let (mut so, mut sr) = (0xdead_u32, 0xbeef_u32);
    let r = o(this, home, &mut so);
    let n = check_duplicate_position(this, home, &mut sr);
    SCOREBOARD.record(r == n && so == sr, || format!("check_duplicate_position({:x}, {}) {}/{} out {}/{}", this, home as u8 as i8, r, n, so, sr));
    *out = so;
    r
}

/// Comparador: grava um byte e +0x187f: lado a lado.
pub(crate) unsafe extern "thiscall" fn compare_set_marking_type(this: u32, home: u32, mark: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SET_MARKING_TYPE as u32);
    if !matches!(mark as u8, 1 | 2 | 4 | 8 | 0x10) {
        return o(this, home, mark); // simplification: the box, original only
    }
    let reg = [(this as i32 + home as u8 as i8 as i32 + (formation_fields::MARKING_TYPES as i32)) as u32, 1u32];
    let reg = [(reg[0], reg[1]), (this + formation_fields::CHANGED_FLAG, 4)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, home, mark), || set_marking_type(this, home, mark));
    SCOREBOARD.record(igual && r == n, || format!("set_marking_type({:x}, {}, {}) {}/{} {:x?} x {:x?}", this, home as u8 as i8, mark as u8, r, n, mo, mr));
    r
}

/// Comparer for `build_position_lookup`.
pub(crate) unsafe extern "thiscall" fn compare_build_position_lookup(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BUILD_POSITION_LOOKUP as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[((this + formation_fields::POSITION_LOOKUP) as usize as u32, 0x187b - 0x5eb)], || o(this), || build_position_lookup(this));
    SCOREBOARD.record(igual && r == n, || format!("build_position_lookup {:x?} x {:x?}", mo, mr));
    r
}

/// Comparer for `stored_cell`.
pub(crate) unsafe extern "thiscall" fn compare_stored_cell(t: u32, slot: i8, attack: i8, band: u32, out: *mut u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, i8, u32, *mut u32) -> u32>(IDX_STORED_CELL as u32);
    let reg = [(out as u32, 4)];
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(t, slot, attack, band, out), || stored_cell(t, slot, attack, band, out));
    SCOREBOARD.record(igual && r == v, || format!("stored_cell({:#x}, {}, {}, {:#x}) original={} {:x?} rust={} {:x?}", t, slot, attack, band, r, mo, v, mr));
    r
}

/// Comparer for `set_formation_flag`.
pub(crate) unsafe extern "thiscall" fn compare_set_formation_flag(t: u32, m: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SET_FORMATION_FLAG as u32);
    let reg = [(t + formation_fields::FLAGS, 4), (t + formation_fields::CHANGED_FLAG, 4)];
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(t, m), || set_formation_flag(t, m));
    SCOREBOARD.record(igual && r == v, || format!("set_formation_flag({:#x}, {:#x}) original={} {:x?} rust={} {:x?}", t, m, r, mo, v, mr));
    r
}

/// Comparer for `load_from_disk`.
pub(crate) unsafe extern "thiscall" fn compare_load_from_disk(this: u32, path: u32, quiet: u32, dimmed: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_LOAD_FROM_DISK as u32);
    if this == 0 {
        return o(this, path, quiet, dimmed);
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, 0x18e3)], || o(this, path, quiet, dimmed),
        || load_from_disk(this, path, quiet, dimmed));
    SCOREBOARD.record(igual && r == n, || {
        let (a, b) = (&mo.0[0].1, &mr.0[0].1);
        let dif: Vec<u32> = (0..a.len()).filter(|&k| a[k] != b[k]).take(8).map(|i| i as u32).collect();
        format!("load_from_disk(this {:x}) original={} rust={}, bytes diferentes {:x?}", this, r, n, dif)
    });
    r
}

/// Comparer for `set_slot_position`.
pub(crate) unsafe extern "thiscall" fn compare_set_slot_position(this: u32, home: u32, position: u32, extra: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_SET_SLOT_POSITION as u32);
    if !(0..=10).contains(&(home as u8 as i8)) {
        return o(this, home, position, extra);
    }
    let reg = [(this + formation_fields::SLOT_CELLS, 0x584 - 0x12d), (this + formation_fields::FORMATION_MASK, 8), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, home, position, extra), || set_slot_position(this, home, position, extra));
    SCOREBOARD.record(igual && r == n, || format!("set_slot_position({}, {:#x}, {}) {:x?} x {:x?}", home as u8 as i8, position as u16, extra, mo, mr));
    r
}

/// Comparer for `forget_person`.
pub(crate) unsafe extern "thiscall" fn compare_forget_person(this: u32, person: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_FORGET_PERSON as u32);
    let mut reg: Vec<(u32, u32)> = Vec::new();
    if person != 0 && *(person as *const i32) < read_i32(G_STAFF_COUNT) {
        for k in 0..16u32 {
            let q = read_usize(this + 4 * k);
            if q != 0 {
                reg.push((read_usize(q).wrapping_add((read_i32(person) as u32).wrapping_mul(9)), 1));
            }
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, person), || forget_person(this, person));
    SCOREBOARD.record(igual, || format!("forget_person original={:x?} rust={:x?}", mo, mr));
}

/// Comparer for `clear_assigned`.
pub(crate) unsafe extern "thiscall" fn compare_clear_assigned(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CLEAR_ASSIGNED as u32);
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&[((this + formation_fields::MARKING_TYPES) as usize as u32, 11), ((this + formation_fields::DESIGNATED_PEOPLE) as usize as u32, 44)], || o(this), || clear_assigned(this));
    SCOREBOARD.record(igual && r == v, || format!("clear_assigned original={} {:x?} rust={} {:x?}", r, mo, v, mr));
    r
}

/// Comparer for `competition_criterion`.
pub(crate) unsafe extern "C" fn compare_competition_criterion(record: u32, a: u32, b: u32, kind: u8) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u32, u8) -> u8>(IDX_COMPETITION_CRITERION as u32)(record, a, b, kind);
    let v = competition_criterion(record, a, b, kind);
    SCOREBOARD.record(r == v, || format!("competition_criterion({:#x}, {:#x}, {:#x}, {}) original={} rust={}", record, a, b, kind, r, v));
    r
}

/// Comparer for `formation_mask`.
pub(crate) unsafe extern "thiscall" fn compare_formation_mask(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FORMATION_MASK as u32);
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&[((this + formation_fields::FORMATION_MASK) as usize as u32, 4)], || o(this), || formation_mask(this));
    SCOREBOARD.record(igual && r == v, || format!("formation_mask original={:#x} {:x?} rust={:#x} {:x?}", r, mo, v, mr));
    r
}

/// Comparer for `set_square`.
pub(crate) unsafe extern "thiscall" fn compare_set_square(this: u32, position: i8, mask: u64) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, u64) -> u32>(IDX_SET_SQUARE as u32);
    let regions = [(this + formation_fields::CHANGED_FLAG, 0x64), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, position, mask), || set_square(this, position, mask));
    SCOREBOARD.record(igual && r == n, || format!("set_square({}, {:x}) original={} rust={} {:x?} x {:x?}", position, mask, r, n, mo, mr));
    r
}

/// Comparer for `mark_stars`.
pub(crate) unsafe extern "thiscall" fn compare_mark_stars(this: u32, side: i8) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8)>(IDX_MARK_STARS as u32);
    let regions = [(this, ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, side), || mark_stars(this, side));
    SCOREBOARD.record(igual, || {
        let (a, b) = (&mo.0, &mr.0);
        let dif: Vec<u32> = (0..a.len()).flat_map(|q| (0..a[q].1.len()).filter(move |&i| a[q].1[i] != b[q].1[i]).map(move |i| a[q].0 + (i as u32))).take(16).collect();
        format!("mark_stars({}) differences em {:x?}", side, dif)
    });
}

/// Comparer for `designated_for_position`.
pub(crate) unsafe extern "thiscall" fn compare_designated_for_position(this: u32, position: i8) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, i8) -> u32>(IDX_DESIGNATED_FOR_POSITION as u32)(this, position);
    let n = designated_for_position(this, position);
    SCOREBOARD.record(r == n, || format!("designated_for_position({}) original={:x} rust={:x}", position, r, n));
    r
}
