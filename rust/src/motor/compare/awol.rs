use super::*;

// The comparers of the routines in ../awol.rs.

/// Comparer for `clear_awol`.
pub(crate) unsafe extern "thiscall" fn compare_clear_awol(this: u32, person: u32) {
    compare_toggle_mark_and_unlist(this, person, 1, 0, original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_CLEAR_AWOL as u32), "clear_awol");
}

/// Comparer for `clear_missed_training`.
pub(crate) unsafe extern "thiscall" fn compare_clear_missed_training(this: u32, person: u32) {
    compare_toggle_mark_and_unlist(this, person, 2, 4, original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_CLEAR_MISSED_TRAINING as u32), "clear_missed_training");
}

/// Comparer for `awol_post_missed_training_news`.
///
/// The original routine builds the news item and delivers it (it allocates in the inbox), so only it runs, with the
/// random draws traced; then the copy in rehearsal mode redoes the path with the draws from the tape, without
/// delivering.
///
/// It checks that the rehearsal's draws are the start of the original's tape (the rest belongs to the delivery) with
/// the same n, and records the destination (the original does not expose it).
pub(crate) unsafe extern "thiscall" fn compare_awol_post_missed_training_news(this: u32, player: u32, club: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_AWOL_POST_MISSED_TRAINING_NEWS as u32);
    let ((), tape_lock) = crate::rng::trace(|| o(this, player, club));
    let n = tape_lock.len();
    *core::ptr::addr_of_mut!(AWOL_NEWS_TAPE) = Some((tape_lock, 0, false));
    AWOL_NEWS_DESTINATION = (0, 0);
    crate::rng::without_counting(|| awol_post_missed_training_news(this, player, club));
    let (k, falhou) = match &*core::ptr::addr_of!(AWOL_NEWS_TAPE) {
        Some((_, k, f)) => (*k, *f),
        None => (0, true),
    };
    *core::ptr::addr_of_mut!(AWOL_NEWS_TAPE) = None;
    let target = AWOL_NEWS_DESTINATION;
    SCOREBOARD.record(!falhou && k <= (n as u32), || format!("awol_post_missed_training_news(player {:#x}, club {:#x}) tape_lock de {} sorteios, o dry run usou {} (n different: {}), target {:x?}",
        player, club, n, k, falhou, target));
}

/// Comparer for `awol_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_awol_daily_update(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_AWOL_DAILY_UPDATE as u32)(this)
}

/// Comparer for `has_missed_training`.
pub(crate) unsafe extern "thiscall" fn compare_has_missed_training(this: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_HAS_MISSED_TRAINING as u32);
    if person != 0 && read_i32(person) < read_i32(G_STAFF_COUNT) && read_u8(read_usize(this + awol_fields::PERSON_FLAGS).wrapping_add(read_i32(person) as u32)) & 2 != 0 {
        let k = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), person);
        if k == 0 || read_usize(G_CLUB_TABLE).wrapping_add(read_usize(k + 4).wrapping_mul(club::SIZE)) == 0 {
            // simplification: removes the foul from the list (frees the node): original only
            return o(this, person);
        }
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(this, person), || has_missed_training(this, person));
    SCOREBOARD.record(igual && r as u8 == n as u8, || format!("has_missed_training(person {:#x}) original={:#x} {:x?} rust={:#x} {:x?}", person, r, mo, n, mr));
    r
}

/// Comparer for `has_fitness_incident`.
pub(crate) unsafe extern "thiscall" fn compare_has_fitness_incident(this: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_HAS_FITNESS_INCIDENT as u32);
    let l = Llist(read_usize(this + 8));
    let regions: Vec<(u32, u32)> = if !l.is_null() { vec![(l.addr() + llist::CURSOR, 4)] } else { Vec::new() };
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, person), || has_fitness_incident(this, person));
    SCOREBOARD.record(igual && r as u8 == n as u8, || format!("has_fitness_incident(person {:#x}) original={:#x} {:x?} rust={:#x} {:x?}", person, r, mo, n, mr));
    r
}

/// Comparer for `miss_training` (comparison mode: see the header of motor.rs): the comparer of the marked absence, as a
/// dry run.
///
/// The copy stops at the decision (0 nothing, 1 goes missing, 2 marks the absence) and the original routine runs from
/// the same state (random draw, the person's mark, [`0xae1080`]); the original's decision is read from the mark (new
/// bit 1: went missing; new bit 2: missed training). Without a decision, the whole state must match (the same random
/// draws). The case byte (`+0xc` of the record) is not compared: in the original routine it is stack residue.
pub(crate) unsafe extern "thiscall" fn compare_miss_training(this: u32, person: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_MISS_TRAINING as u32);
    if person.is_null() || person.player().is_null() || read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
        return o(this, person.addr());
    }
    let m = read_usize(this + awol_fields::PERSON_FLAGS).wrapping_add(read_i32(person.addr()) as u32);
    let mut regions = vec![(m, 1), (G_CONTRACT_LOOKUP_RESULT, 4)];
    regions.extend(crate::rng::STATE_REGIONS);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    MISS_TRAINING_DRY_RUN.store(true, Relaxed);
    MISS_TRAINING_DECISION.store(0, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| miss_training(this, person.addr())));
    MISS_TRAINING_DRY_RUN.store(false, Relaxed);
    let n = MISS_TRAINING_DECISION.load(Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    let b0 = read_u8(m);
    o(this, person.addr());
    let new = read_u8(m) & !b0;
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    let r = if new & 2 != 0 { 2 } else if new & 1 != 0 { 1 } else { 0 };
    let same = (r == n || (n == 1 && b0 & 1 != 0)) && (n != 0 || mo == mr);
    SCOREBOARD.record(same, || format!("miss_training(person {:#x}) original={} {:x?} rust={} {:x?}", person.addr(), r, mo, n, mr));
}

/// Comparer for `end_absence`.
pub(crate) unsafe extern "thiscall" fn compare_end_absence(this: u32, r: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_END_ABSENCE as u32);
    if r == 0 {
        return o(this, r);
    }
    let m = read_usize(this + awol_fields::PERSON_FLAGS).wrapping_add(read_i32(r) as u32);
    let regions = [(m, 1), (G_CONTRACT_LOOKUP_RESULT, 4)];
    let before = crate::comparison::MemorySnapshot::read(&regions);
    MISS_TRAINING_DRY_RUN.store(true, Relaxed);
    MISS_TRAINING_DECISION.store(0, Relaxed);
    crate::rng::pause_trace(|| end_absence(this, r));
    MISS_TRAINING_DRY_RUN.store(false, Relaxed);
    let news = MISS_TRAINING_DECISION.load(Relaxed) != 0;
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    o(this, r);
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    let same = mo.0[0] == mr.0[0] && (news || mo.0[1] == mr.0[1]);
    SCOREBOARD.record(same, || format!("end_absence(mark {:#x}) original={:x?} rust={:x?}", m, mo, mr));
}

/// Comparer for `report_poor_fitness`.
///
/// The original runs alone (it puts the record in the list, gives the news item and fines) and the plan is checked:
/// with non-null player and club, the record with the player, the club and today's date (16 bytes; byte +0x10 is stack
/// leftover) is placed right after the previous tail (or at the head, if the list was empty).
pub(crate) unsafe extern "thiscall" fn compare_report_poor_fitness(this: u32, player: u32, club: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_REPORT_POOR_FITNESS as u32);
    let l = read_usize(this + 8);
    if player == 0 || club == 0 || l == 0 {
        return o(this, player, club);
    }
    let tail = read_usize(l + 6);
    let mut plan = [0u8; 0x10];
    plan[..4].copy_from_slice(&read_u32(player).to_le_bytes());
    plan[4..8].copy_from_slice(&read_u32(club).to_le_bytes());
    plan[8..].copy_from_slice(core::slice::from_raw_parts(G_CURRENT_DATE as *const u8, 8));
    o(this, player, club);
    let in_the = if tail != 0 { read_usize(tail + 6) } else { read_usize(l + 2) };
    let data = if in_the != 0 { read_usize(in_the) } else { 0 };
    let same = data != 0 && core::slice::from_raw_parts(data as *const u8, 0x10) == plan;
    SCOREBOARD.record(same, || format!("report_poor_fitness(player {:#x}, club {:#x}) plan={:x?} list: no {:#x} date {:#x}", player, club, plan, in_the, data));
}

/// Comparer for `is_player_awol`.
pub(crate) unsafe extern "thiscall" fn compare_is_player_awol(this: u32, p: u32, so_read: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_IS_PLAYER_AWOL as u32);
    if p != 0 && (read_usize(p) as i32) < read_usize(G_STAFF_COUNT) as i32 && so_read == 0 && read_u8(read_usize(this + awol_fields::PERSON_FLAGS) + read_usize(p)) & 1 != 0 {
        let c = injury_main_contract_stored(p); // the original routine redoes it the same way (and rewrites [0xae1080])
        if c.is_null() || injury_club_of_contract(c.addr()) == 0 {
            return o(this, p, so_read);
        }
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(this, p, so_read), || is_player_awol(this, p, so_read));
    SCOREBOARD.record(igual && r as u8 == n as u8, || format!("is_player_awol(person {:#x}, only_read {}) original={} {:x?} rust={} {:x?}", p, so_read, r as u8, mo, n as u8, mr));
    r
}
