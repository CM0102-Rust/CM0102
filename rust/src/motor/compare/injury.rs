use super::*;

// The comparers of the routines in ../injury.rs.

/// Comparer for `register_injury`.
pub(crate) unsafe extern "thiscall" fn compare_register_injury(this: u32, sheet: u32, kind: *mut u8, chance: *mut u8) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut u8, *mut u8)>(IDX_REGISTER_INJURY as u32)(this, sheet, kind, chance)
}

/// Comparer for `player_highlight`.
pub(crate) unsafe extern "thiscall" fn compare_player_highlight(p: u32, code: u32) -> u32 {
    let p = MatchPlayer(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_PLAYER_HIGHLIGHT as u32);
    if is_recording_top_level() {
        return o(p.addr(), code);
    }
    let m = p.engine();
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4)]);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(p.addr(), code), || crate::rng::without_counting(|| player_highlight(p.addr(), code)));
    SCOREBOARD.record(igual && r == n, || format!("player_highlight({:#x}) original={} rust={} {:x?} x {:x?}", code as u16, r, n, mo, mr));
    r
}

/// Comparer for `post_recovery_news` (comparison mode: see the header of motor.rs), as a dry run (model
/// RARE_FINANCE_EVENT_DRY_RUN).
///
/// The copy runs first without delivering the news item and stopping before the absconding, then the original routine
/// from the same state; compares the player record (0x6e), the player sheet (0x46), the contract (0x4f), the form
/// record (31), byte +0xc of the 79-byte record, the club manager's record and the random generator state.
///
/// With the absconding in the copy (the original puts him on the list, draws at random and sends a news item): only the
/// original.
pub(crate) unsafe extern "thiscall" fn compare_post_recovery_news(this: u32, p: u32, estagio: u32, kind: u32, force: u32, days: u32) {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32)>(IDX_POST_RECOVERY_NEWS as u32);
    if p.is_null() {
        return o(this, p.addr(), estagio, kind, force, days);
    }
    let mut reg: Vec<(u32, u32)> = Vec::from(crate::rng::STATE_REGIONS);
    reg.push((p.addr(), 0x6e));
    if !p.player().is_null() {
        reg.push((p.player().addr(), 0x46));
    }
    let before_1080 = read_usize(G_CONTRACT_LOOKUP_RESULT);
    let c = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p);
    write_usize(G_CONTRACT_LOOKUP_RESULT, before_1080);
    if c != 0 {
        reg.push((c, 0x4f));
    }
    reg.push((G_CONTRACT_LOOKUP_RESULT, 4));
    reg.push((physical_record_of_player(this, p.addr()), 31));
    reg.push((read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_i32(p.addr()) as i32 * (staff_state::SIZE as i32)) as u32), 0x4f));
    let club = p.club_job();
    if !club.is_null() && club.manager().addr() != 0 {
        reg.push((club.manager().addr(), 0x6e));
    }
    let before = crate::comparison::MemorySnapshot::read(&reg);
    RECOVERY_NEWS_DRY_RUN.store(true, Relaxed);
    RECOVERY_NEWS_WOULD_GO_AWOL.store(false, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| post_recovery_news(this, p.addr(), estagio, kind, force, days)));
    RECOVERY_NEWS_DRY_RUN.store(false, Relaxed);
    let fugiu = RECOVERY_NEWS_WOULD_GO_AWOL.load(Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&reg);
    before.write_back();
    o(this, p.addr(), estagio, kind, force, days);
    if fugiu {
        return;
    }
    let mo = crate::comparison::MemorySnapshot::read(&reg);
    SCOREBOARD.record(mo == mr, || format!("post_recovery_news(person {:x}, estagio {}, kind {:x}) {:x?} x {:x?}", p.addr(), estagio as u8, kind as u8, mo.0, mr.0));
}

/// Comparer for `injury_get_category_name`.
pub(crate) unsafe extern "stdcall" fn compare_injury_get_category_name(category: u32, text: u32, size: i32) -> u32 {
    let o = original_fn::<unsafe extern "stdcall" fn(u32, u32, i32) -> u32>(IDX_INJURY_GET_CATEGORY_NAME as u32);
    if size < 0x14 || text == 0 {
        return o(category, text, size);
    }
    let (r, n, igual, _, _) = crate::comparison::side_by_side(&[(text as usize as u32, (size as u32).min(0x100) as usize as u32)], || o(category, text, size), || injury_get_category_name(category, text, size));
    SCOREBOARD.record(igual && r == n, || format!("injury_get_category_name({}) original={} rust={}", category as u8 as i8, r, n));
    r
}

/// Comparer for `add_injury` (`add_injury`; comparison mode: see the header of motor.rs).
///
/// Only the original runs (it allocates, delivers the news item, schedules retirement and calls original routines that
/// draw random numbers along the way, such as training `update_player_training` and relapse `roll_recurring_injury`, which may injure again: it cannot
/// run twice). It checks what the injury guarantees afterwards: invalid arguments or recurrence only give −1; otherwise
/// −1 only with the person still injured (+0xe ≠ −1) or with no array; a valid slot with the person still in it (+0xe =
/// slot, with no relapse having changed it): the type in the slot and at +0x1d, +0x1c = 0, +0x2c = +0x28, +0x2e =
/// +0x2a, and +0x2a = the return to training from duration +0x28 (the copy's x87).
pub(crate) unsafe extern "thiscall" fn compare_add_injury(this: u32, kind_arg: u32, retroativa: u32, p: u32, game: u32, surto: u32, news: u32, rec_arg: u32, so_recorrencia: u32) -> i32 {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> i32>(IDX_ADD_INJURY as u32);
    let r = o(this, kind_arg, retroativa, p.addr(), game, surto, news, rec_arg, so_recorrencia);
    let kind = kind_arg as u8 as i8;
    let valid = !p.is_null() && (read_usize(p.addr()) as i32) < read_usize(G_STAFF_COUNT) as i32 && !p.player().is_null() && (0..0x52).contains(&kind);
    let ok = if !valid || so_recorrencia != 0 {
        r == -1
    } else {
        let reg = PhysicalRecord(physical_record(this, read_usize(p.addr())));
        let current = (reg.current_injury() as u32) as i32;
        if r == -1 {
            current != -1 || read_usize(this + injury_fields::INJURY_ENTRIES) == 0
        } else if r < 0 || current != r {
            r >= 0 // replaced later (the relapse injured him again): nothing to check
        } else {
            let l = InjuryEntry(injury_entry(this, r as u32));
            // the relapse (0x62e500) may injure the person themselves again with 0x4d/0x4e/0x4f: the swap frees this slot and
            // the new injury reoccupies it (the first free one), with its type; checks the new one
            let t = read_u8(l.addr()) as i8;
            let kind = if t != kind && (0x4d..=0x4f).contains(&t) { t } else { kind };
            read_u8(l.addr()) as i8 == kind
                && reg.last_injury_type() as i8 == kind
                && reg.training_news_sent() == 0
                && l.days_left() == l.days_out()
                && l.training_days_left() == l.training_return_days()
                && l.training_return_days() == return_to_training_days(kind, l.days_out())
        }
    };
    SCOREBOARD.record(ok, || format!("add_injury(kind {:#x}, retroativa {}, person {:#x}, recorrencia {}, only {}) = {}", kind_arg, retroativa, p.addr(), rec_arg as u8 as i8, so_recorrencia, r));
    r
}

/// Comparer for `injury_post_injury_news`.
pub(crate) unsafe extern "thiscall" fn compare_injury_post_injury_news(this: u32, p: u32, l: u32, arg: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_INJURY_POST_INJURY_NEWS as u32)(this, p, l, arg)
}

/// Comparer for `injury_daily_update` (comparison mode: see the header of motor.rs): side-by-side comparer of the
/// training phase.
///
/// The copy runs as a dry run (without freeing the list, without the new injury and without the final routines) and the
/// original routine from the same state (the Injury header, the injury table and the random draw); the original is
/// checked when it reaches the return-from-injury news (`0x62e010`, detoured in the same item), before the final
/// routines. With a new injury (it allocates and sends news) or with everyone's fitness (day 180 of the first season):
/// only the original routine.
pub(crate) unsafe extern "thiscall" fn compare_injury_daily_update(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_INJURY_DAILY_UPDATE as u32);
    let mut reg = vec![(this, 0x2c)];
    let n = read_i32(this + injury_fields::INJURY_ENTRY_COUNT);
    if n > 0 && read_usize(this + injury_fields::INJURY_ENTRIES) != 0 {
        reg.push((read_usize(this + injury_fields::INJURY_ENTRIES), n as u32 * 0x30));
    }
    reg.extend(crate::rng::STATE_REGIONS);
    let before = crate::comparison::MemorySnapshot::read(&reg);
    INJURY_DAILY_DRY_RUN.store(true, Relaxed);
    INJURY_DAILY_STOPPED.store(false, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| injury_daily_update(this)));
    INJURY_DAILY_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&reg);
    before.write_back();
    if INJURY_DAILY_STOPPED.load(Relaxed) {
        covered!("cpw_9 new injury only in the original");
        return o(this);
    }
    *core::ptr::addr_of_mut!(INJURY_DAILY_PENDING_REGIONS) = Some((reg, mr));
    o(this);
    // without 0x62e010 hooked (disabled), the original did not go through the checkpoint: it stays without comparison
    *core::ptr::addr_of_mut!(INJURY_DAILY_PENDING_REGIONS) = None;
}

/// Comparer for `post_due_recovery_news`.
pub(crate) unsafe extern "thiscall" fn compare_post_due_recovery_news(this: u32) {
    if let Some((reg, mr)) = (*core::ptr::addr_of_mut!(INJURY_DAILY_PENDING_REGIONS)).take() {
        let mo = crate::comparison::MemorySnapshot::read(&reg);
        SCOREBOARD.record(mo == mr, || format!("injury_daily_update({:x}) {:x?} x {:x?}", this, mo, mr));
    }
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_POST_DUE_RECOVERY_NEWS as u32)(this)
}

/// Comparer for `apply_match_effects`.
///
/// Side by side on the random generator's state, on the cursor of the knocks list and on the recovery (+0xa, 4 bytes,
/// of the 31-byte record at [this]) of each person in the slots.
///
/// A match with a knock that reaches the injury type: only the original routine (the new injury allocates and sends the
/// news item; the severity of the first knock may be stack residue).
pub(crate) unsafe extern "thiscall" fn compare_apply_match_effects(this: u32, game: u32, fixture: u32) {
    let fixture = MatchRecord(fixture);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_APPLY_MATCH_EFFECTS as u32);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    let mut taken = false;
    for side in 0..2u32 {
        for k in 0..0x14u32 {
            let slot = fixture.addr() + match_record::ROW_MINUTE_OFF + match_record::SIDE_SIZE * side + 0x49 * k;
            let Some((id, person)) = staff_of_match_slot(slot) else { continue };
            if person == 0 {
                return o(this, game, fixture.addr());
            }
            reg.push(((read_i32(this) as u32).wrapping_add((id as u32).wrapping_mul(31)).wrapping_add(0xa) as u32, 4));
            if read_u8(slot - 0x11) != 0 && read_i32(this + injury_fields::MATCH_HIT_LIST) != 0 && has_injury_hit(this, id, Staff(person)) {
                taken = true;
            }
        }
    }
    if taken {
        covered!("apply_match_effects with collision");
        return o(this, game, fixture.addr());
    }
    if read_i32(this + injury_fields::MATCH_HIT_LIST) != 0 {
        reg.push((read_i32(this + injury_fields::MATCH_HIT_LIST) as u32 + llist::CURSOR, 4)); // the cursor of the kicks list
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, game, fixture.addr()), || crate::rng::without_counting(|| apply_match_effects(this, game, fixture.addr())));
    SCOREBOARD.record(igual, || format!("apply_match_effects({:x}, {:x}) {:x?} x {:x?}", game, fixture.addr(), mo, mr));
}

/// Comparer for `find_match_injury`.
pub(crate) unsafe extern "thiscall" fn compare_find_match_injury(this: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_FIND_MATCH_INJURY as u32);
    let list = Llist(read_i32(this + injury_fields::MATCH_HIT_LIST) as u32);
    let reg: &[(u32, u32)] = if list.is_null() { &[] } else { &[(list.addr() + llist::CURSOR, 4)] };
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(reg, || o(this, person), || find_match_injury(this, person));
    SCOREBOARD.record(igual && r == n, || format!("find_match_injury({:x}) original={:x} {:x?} rust={:x} {:x?}", person, r, mo, n, mr));
    r
}

/// Comparer for `is_player_on_holiday`.
pub(crate) unsafe extern "thiscall" fn compare_is_player_on_holiday(this: u32, person: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_IS_PLAYER_ON_HOLIDAY as u32);
    let r = o(this, person);
    let n = is_player_on_holiday(this, person);
    SCOREBOARD.record(r == n, || format!("is_player_on_holiday({:x}) original={} rust={}", person, r, n));
    r
}

/// Comparer for `end_player_injury`.
pub(crate) unsafe extern "thiscall" fn compare_end_player_injury(this: u32, person: u32, news: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_END_PLAYER_INJURY as u32);
    if person.is_null() || read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
        return o(this, person.addr(), news);
    }
    let r = PhysicalRecord(physical_record_of_id(this, read_i32(person.addr())));
    let i = r.current_injury();
    if i == -1 {
        return o(this, person.addr(), news);
    }
    let e = (read_i32(this + injury_fields::INJURY_ENTRIES) as u32).wrapping_add((i as u32).wrapping_mul(0x30)) as u32;
    let club = (person.club_job().addr() as i32) as u32;
    let away = read_u8(e) != 0x51 || (news != 0 && club != 0 && exe::human_manager_is_human_club(club, 0, 1, 0, 0) != 0);
    if away {
        o(this, person.addr(), news);
        let ok = read_u8(e) == 0xff && read_i32(physical_record_of_id(this, read_i32(person.addr())) + physical_record::CURRENT_INJURY) == -1;
        SCOREBOARD.record(ok, || format!("end_player_injury({:x}, {}) plan: kind {:x} e +0xe {}", person.addr(), news, read_u8(e), read_i32(physical_record_of_id(this, read_i32(person.addr())) + physical_record::CURRENT_INJURY)));
        return;
    }
    let reg = [(e, 1), (r.addr() + physical_record::CURRENT_INJURY, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, person.addr(), news), || end_player_injury(this, person.addr(), news));
    SCOREBOARD.record(igual, || format!("end_player_injury({:x}, {}) {:x?} x {:x?}", person.addr(), news, mo, mr));
}

/// Comparer for `get_player_injury_status`.
pub(crate) unsafe extern "thiscall" fn compare_get_player_injury_status(this: u32, person: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_GET_PLAYER_INJURY_STATUS as u32)(this, person);
    if person != 0 && (read_usize(person) as i32) < read_usize(G_STAFF_COUNT) as i32 {
        let n = injury_status(this, person);
        SCOREBOARD.record(r == n, || format!("get_player_injury_status(person {:x}) original={} rust={}", person, r, n));
    }
    r
}

/// Comparer for `add_illness_outbreak`.
///
/// The original routine draws at random, allocates and reorders: the plan first (the draws and the selection, with the
/// random generator's state saved and restored); then the original runs.
///
/// It checks the same random generator state and, if the outbreak was added, the count +1 and the outbreak (date, type,
/// club, match) in the vector; otherwise the count unchanged.
pub(crate) unsafe extern "thiscall" fn compare_add_illness_outbreak(this: u32, data: u32, kind: u32, club_i: i32, fixture: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, i32, u32)>(IDX_ADD_ILLNESS_OUTBREAK as u32);
    let state = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let enters = crate::rng::pause_trace(|| crate::rng::without_counting(|| outbreak_takes_hold(kind as u8, club_i)));
    let after_of_plan = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    state.write_back();
    let n0 = read_i32(this + injury_fields::OUTBREAK_COUNT);
    let mut expected = [0u8; OUTBREAK_SIZE as usize];
    expected[..8].copy_from_slice(&*(data as *const [u8; 8]));
    expected[8] = kind as u8;
    expected[9..13].copy_from_slice(&club_i.to_le_bytes());
    let id = if fixture != 0 { read_i32(fixture) } else { -1 };
    expected[13..17].copy_from_slice(&id.to_le_bytes());
    o(this, data, kind, club_i, fixture);
    let n = read_i32(this + injury_fields::OUTBREAK_COUNT);
    let same_draw = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS) == after_of_plan;
    let v = read_usize(this + injury_fields::OUTBREAKS);
    let ok = if enters && v != 0 {
        n == n0 + 1 && (0..n.max(0) as u32).any(|k| *((v + k * OUTBREAK_SIZE) as *const [u8; OUTBREAK_SIZE as usize]) == expected)
    } else {
        n == n0
    };
    SCOREBOARD.record(ok && same_draw, || {
        format!("add_illness_outbreak(kind {}, club {}) plan enters={}, count {} -> {}, same draw={}", kind as u8, club_i, enters, n0, n, same_draw)
    });
}

/// Comparer for `spread_illness_outbreaks`.
///
/// The original routine draws at random and makes people ill (`add_injury`, which may add outbreaks): only it runs, and the
/// plan made beforehand is checked: how many outbreaks were more than five days old (the ones that leave) and,
/// afterwards, no outbreak older than five days and the count at least the previous one minus those that leave.
pub(crate) unsafe extern "thiscall" fn compare_spread_illness_outbreaks(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SPREAD_ILLNESS_OUTBREAKS as u32);
    let five = five_days_ago();
    let n0 = read_i32(this + injury_fields::OUTBREAK_COUNT);
    let hoje4 = read_usize(G_CURRENT_DATE) as u32;
    let mut saem = 0;
    for k in 0..n0.max(0) as u32 {
        let e = read_usize(this + injury_fields::OUTBREAKS) + k * OUTBREAK_SIZE;
        let (ano_e, ano_h) = (read_i16(e + 2) as u16, (hoje4 >> 16) as u16);
        if ano_h < ano_e || (ano_h == ano_e && (hoje4 as u16 as i16) < read_i16(e)) {
            break;
        }
        if is_after_outbreak(&five, e) {
            saem += 1;
        }
    }
    o(this);
    let n = read_i32(this + injury_fields::OUTBREAK_COUNT);
    let old = (0..n.max(0) as u32).find(|&k| is_after_outbreak(&five, read_usize(this + injury_fields::OUTBREAKS) + k * OUTBREAK_SIZE));
    SCOREBOARD.record(old.is_none() && n >= n0 - saem, || {
        format!("spread_illness_outbreaks: count {} -> {} (saem {}), surto old {:?}", n0, n, saem, old)
    });
}

/// Comparer for `injury_player_in_close_season`.
pub(crate) unsafe extern "stdcall" fn compare_injury_player_in_close_season(person: u32) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32) -> u32>(IDX_INJURY_PLAYER_IN_CLOSE_SEASON as u32)(person);
    let (n, fix) = crate::comparison::with_fix_check(|| injury_player_in_close_season(person));
    // the approved fix 0x62cf1e (a club with a match to come is not in its close season) is not a divergence
    SCOREBOARD.record(r == n || fix,|| format!("injury_player_in_close_season({:x}) original={} rust={}", person, r, n));
    r
}

/// Comparer for `init_squad_fitness`.
pub(crate) unsafe extern "thiscall" fn compare_init_squad_fitness(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_INIT_SQUAD_FITNESS as u32);
    let base = read_usize(G_CLUB_TABLE);
    let mut regions = vec![(read_usize(this), (read_i32(G_STAFF_COUNT).max(0) as u32) * 31), (base, (read_i32(G_CLUB_COUNT).max(0) as u32) * club::SIZE)];
    for i in 0..injury_club_count_without_nations().max(0) as u32 {
        for s in 0..50u32 {
            let p = Staff(read_usize(base + i * club::SIZE + club::SQUAD + 4 * s));
            if !p.is_null() && read_i32(p.addr()) < read_i32(G_STAFF_COUNT) && p.player().is_null() {
                regions.push((p.addr() + staff::CLUB_JOB, 5));
            }
        }
    }
    let (_, _, igual, _, _) = crate::comparison::side_by_side(&regions, || o(this), || init_squad_fitness(this));
    SCOREBOARD.record(igual, || format!("init_squad_fitness: memory difere ({} regions)", regions.len()));
}

/// Comparer for `init_records`.
pub(crate) unsafe extern "thiscall" fn compare_init_records(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_INIT_RECORDS as u32)(this);
    let v = read_usize(this);
    if v == 0 {
        return;
    }
    let wrong = (0..read_i32(G_STAFF_COUNT).max(0) as u32).find(|&k| read_u8(v + 31 * k + physical_record::PRONENESS) != 0x32);
    SCOREBOARD.record(wrong.is_none(), || format!("init_records: record {:?} without o +0x1e = 50", wrong));
}

/// Comparer for `roll_recurring_injury` (comparison mode: see the header of motor.rs): `0x62d250` (treat) cannot run
/// twice.
///
/// The plan first, with the random-draw state saved (without counting or tracing) and the record marks restored; then
/// the original routine runs. It checks the marks of the record and of the chosen one and, outside the treat path, that
/// the random-draw state equals the plan's (the same random draws).
pub(crate) unsafe extern "thiscall" fn compare_roll_recurring_injury(this: u32, record: u32, injury: *const u8) {
    let record = PhysicalRecord(record);
    let state = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let marks = (record.recurring_type(), record.recurrence_grade());
    let plan = crate::rng::pause_trace(|| crate::rng::without_counting(|| plan_recurring_injury(this, record.addr(), injury)));
    let after_of_plan = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    state.write_back();
    record.set_recurring_type(marks.0);
    record.set_recurrence_grade(marks.1);
    let kind = *injury;
    original_fn::<unsafe extern "thiscall" fn(u32, u32, *const u8)>(IDX_ROLL_RECURRING_INJURY as u32)(this, record.addr(), injury);
    let now = (record.recurring_type(), record.recurrence_grade());
    let same_draw = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS) == after_of_plan;
    let ok = match plan {
        RecurringInjuryOutcome::Nada => now == marks && same_draw,
        RecurringInjuryOutcome::Marcada => now == (kind, 0) && same_draw,
        RecurringInjuryOutcome::Limpar(r) => {
            (read_u8(r + physical_record::RECURRING_TYPE), read_u8(r + physical_record::RECURRENCE_GRADE)) == (0xff, 0) && (r == record.addr() || now == (kind, 0)) && same_draw
        }
        RecurringInjuryOutcome::Tratar(_) => true, // 0x62d250 draws and writes the rest
    };
    SCOREBOARD.record(ok, || {
        format!("roll_recurring_injury(kind {}) plan {:x?}, marks {:?} -> {:?}, same draw={}", kind, plan, marks, now, same_draw)
    });
}

/// Comparer for `reset_player_history`.
pub(crate) unsafe extern "thiscall" fn compare_reset_player_history(this: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_RESET_PLAYER_HISTORY as u32);
    if person == 0 {
        return o(this, person);
    }
    let r = PhysicalRecord(injury_history_record(this, read_usize(person)));
    let (a, b, igual, mo, mr) = crate::comparison::side_by_side_light(&[((r.addr() + physical_record::HISTORY_FIRST) as usize as u32, 8)], || o(this, person), || reset_player_history(this, person));
    SCOREBOARD.record(igual && a == b, || format!("reset_player_history({}) {:x?} x {:x?}", read_usize(person), mo, mr));
    a
}

/// Comparer for `injury_reset_player`.
pub(crate) unsafe extern "thiscall" fn compare_injury_reset_player(this: u32, id: u32) -> u32 {
    let l = read_usize(this + injury_fields::MATCH_HIT_LIST);
    let expected: Vec<u32> = if l != 0 { list_items_capped(l).into_iter().filter(|&e| read_usize(e) as u32 != id).collect() } else { Vec::new() };
    let r = PhysicalRecord(injury_history_record(this, id as u32));
    let g = read_usize(G_STAFF_STATE_TABLE).wrapping_add((id as u32).wrapping_mul(staff_state::SIZE)) + staff_state::EXTRA_FLAGS;
    let (byte, level, b1c) = (read_u8(g) & 0xfe, r.recurrence_grade(), r.training_news_sent());
    let ret = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_INJURY_RESET_PLAYER as u32)(this, id);
    let items = if l != 0 { list_items_capped(l) } else { Vec::new() };
    let w = |o: u32| read_i16(r.addr() + o);
    let dd = |o: u32| read_usize(r.addr() + o) as i32;
    let ok = items == expected && ret == g && read_u8(g) == byte
        && read_usize(r.addr()) == read_usize(G_CURRENT_DATE) && read_usize(r.addr() + 4) == read_usize(G_CURRENT_DATE_LEAP)
        && w(8) == 10000 && w(physical_record::CONDITION) == 10000 && w(physical_record::FATIGUE) == 0 && dd(physical_record::CURRENT_INJURY) == -1 && r.recurring_type() == 0xff
        && r.recurrence_grade() == level && dd(physical_record::HISTORY_FIRST) == -1 && dd(physical_record::HISTORY_LAST) == -1 && r.training_news_sent() == b1c && r.last_injury_type() == 0xff;
    SCOREBOARD.record(ok, || {
        let v: Vec<u8> = (0..31).map(|o| read_u8(r.addr() + o)).collect();
        format!("injury_reset_player({}) items {} (esperava {}), byte {:#x} (esperava {:#x}), record {:02x?}", id, items.len(), expected.len(), read_u8(g), byte, v)
    });
    ret
}

/// Comparer for `recover_injury`.
pub(crate) unsafe extern "thiscall" fn compare_recover_injury(t: u32, p: *const i32, mark: i16, ritmo: i16) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *const i32, i16, i16)>(IDX_RECOVER_INJURY as u32);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    if !p.is_null() && *p < read_i32(G_STAFF_COUNT) {
        reg.push((read_usize(t).wrapping_add((*p as u32).wrapping_mul(31)).wrapping_add(0xa), 4));
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(t, p, mark, ritmo), || crate::rng::without_counting(|| recover_injury(t, p, mark, ritmo)));
    SCOREBOARD.record(igual, || format!("recover_injury({:#x}, {:p}, {}, {}) {:x?} x {:x?}", t, p, mark, ritmo, mo, mr));
}

/// Comparer for `get_condition`.
pub(crate) unsafe extern "thiscall" fn compare_get_condition(this: u32, player: u32, in_percent: u32) -> u16 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u16>(IDX_GET_CONDITION as u32)(this, player, in_percent);
    let n = get_condition(this, player, in_percent);
    SCOREBOARD.record(r == n, || format!("get_condition({:x}, {}) original={} rust={}", player, in_percent, r, n));
    r
}

/// Comparer for `set_training_load`.
pub(crate) unsafe extern "thiscall" fn compare_set_training_load(injuries: u32, id: *const i32, value: u8) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *const i32, u8)>(IDX_SET_TRAINING_LOAD as u32);
    let a = training_load_byte(injuries, id) as u32;
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(a as usize as u32, 1)], || o(injuries, id, value), || set_training_load(injuries, id, value));
    SCOREBOARD.record(igual, || format!("set_training_load({}, {}) {:x?} x {:x?}", *id, value, mo, mr));
}

/// Comparer for `update_player_fitness` (comparison mode: see the header of motor.rs), side by side.
///
/// Compared: the person's 31-byte record, byte +0xa of the 79-byte record, the statics and the club's saved data
/// (0xb63d08..0xb63d34), and the random draw. The copy runs as a dry run, without the end of the injury (`end_player_injury`):
/// when it reaches that point, only the original stands (it already ran first). The first time (statics still to be
/// created, with atexit) and with no record (null person, id outside the table, no player sheet): only the original
/// runs.
pub(crate) unsafe extern "thiscall" fn compare_update_player_fitness(this: u32, person: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_UPDATE_PLAYER_FITNESS as u32);
    if read_u8(G_FITNESS_UPDATE_STATIC_INIT_FLAGS) & 7 != 7 || person.is_null() || read_i32(person.addr()) < 0 || read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) || person.player().is_null() {
        return o(this, person.addr()); // simplification: the statics and the first-time atexit cannot run twice
    }
    let id = read_i32(person.addr()) as u32;
    let rec = read_usize(this).wrapping_add(id.wrapping_mul(31));
    let general = read_usize(G_STAFF_STATE_TABLE).wrapping_add(id.wrapping_mul(staff_state::SIZE));
    let e = crate::rng::STATE_REGIONS;
    let reg = [(rec, 31), (general + staff_state::UNREST_LEVEL, 1), (G_FITNESS_UPDATE_CACHE_DATE, 0x2c), e[0], e[1]];
    END_INJURY_REACHED.store(false, Relaxed);
    let fix = core::cell::Cell::new(false);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, person.addr()), || {
        END_INJURY_DRY_RUN.store(true, Relaxed);
        fix.set(crate::comparison::with_fix_check(|| crate::rng::without_counting(|| update_player_fitness(this, person.addr()))).1);
        END_INJURY_DRY_RUN.store(false, Relaxed);
    });
    let igual = igual || fix.get(); // the approved fix 0x62c976 (in season with a match to come) is not a divergence
    if END_INJURY_REACHED.load(Relaxed) {
        covered!("cpw_8 end of injury only in the original");
        return;
    }
    SCOREBOARD.record(igual, || format!("update_player_fitness(person {:x}) {:x?} x {:x?}", person.addr(), mo, mr));
}

/// Comparer for `daily_wear`.
pub(crate) unsafe extern "thiscall" fn compare_daily_wear(t: u32, id: i32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32)>(IDX_DAILY_WEAR as u32);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    if id < read_i32(G_STAFF_COUNT) {
        reg.push((read_usize(t).wrapping_add((id as u32).wrapping_mul(31)).wrapping_add(0xc), 2));
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(t, id), || crate::rng::without_counting(|| daily_wear(t, id)));
    SCOREBOARD.record(igual, || format!("daily_wear({:#x}, {}) {:x?} x {:x?}", t, id, mo, mr));
}

/// Comparer for `choose_injury_type`.
pub(crate) unsafe extern "thiscall" fn compare_choose_injury_type(injuries: u32, category: i8, severity: i8, player: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, i8, u32) -> u8>(IDX_CHOOSE_INJURY_TYPE as u32);
    // simplification: a null player opens the error box of 0x62ed70; does not run twice
    if player == 0 {
        return o(injuries, category, severity, player);
    }
    // simplification: 0x62ed70 (first effect of 0x62d140, before any random roll of its own) goes through the
    // 0x62c680, which rolls only on the first query of the day and caches it; calling it here first fills the
    // cache in the same order as the original, and both sides of lado_a_lado find the cache full
    exe::injury_get_player_injury(injuries, player);
    let (r, n, igual, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS,
        || o(injuries, category, severity, player), || crate::rng::without_counting(|| choose_injury_type(injuries, category, severity, player)));
    SCOREBOARD.record(igual && r == n, || format!("choose_injury_type({}, {}) original={} rust={} draw equal={}", category, severity, r, n, igual));
    r
}

/// Comparer for `injury_compare_entry_dates`.
pub(crate) unsafe extern "C" fn compare_injury_compare_entry_dates(key: u32, item: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_INJURY_COMPARE_ENTRY_DATES as u32)(key, item);
    let n = injury_compare_entry_dates(key, item);
    SCOREBOARD.record(r == n, || format!("injury_compare_entry_dates(key {:x}, item {:x}) original={} rust={}", key, item, r, n));
    r
}

/// Comparador: o al devolvido.
pub(crate) unsafe extern "thiscall" fn compare_get_recurring_injury_type(this: u32, person: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_GET_RECURRING_INJURY_TYPE as u32)(this, person);
    let n = get_recurring_injury_type(this, person);
    SCOREBOARD.record(r == n, || format!("get_recurring_injury_type(person {:x}) original={:x} rust={:x}", person, r, n));
    r
}

/// Comparer for `injury_severity`.
pub(crate) unsafe extern "thiscall" fn compare_injury_severity(injuries: u32, kind: i8) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, i8) -> u8>(IDX_INJURY_SEVERITY as u32)(injuries, kind);
    let n = injury_severity(injuries, kind);
    SCOREBOARD.record(r == n, || format!("injury_severity({}) original={} rust={}", kind, r, n));
    r
}

/// Comparer for `injury_grade`.
pub(crate) unsafe extern "thiscall" fn compare_injury_grade(injuries: u32, person: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_INJURY_GRADE as u32)(injuries, person);
    let n = injury_grade(injuries, person);
    SCOREBOARD.record(r == n, || format!("injury_grade() original={} rust={}", r, n));
    r
}
