use super::*;

// The comparers of the routines in ../discipline.rs.

/// Comparer for `serve_international_bans`.
///
/// The count (`update_ban_progress`) writes the history to the file when the suspension ends and cannot run twice: the plan first
/// (the nation's persons and, for each one, what `update_ban_progress` will do, serve_ban_match_plan), then the original routine
/// runs.
///
/// It checks, person by person, the new counter or the released suspension (free: +0 = 0xff, +2 = −1).
pub(crate) unsafe extern "thiscall" fn compare_serve_international_bans(this: u32, team: u32) {
    let (ini, fim) = nation_index_range(this, Club(team));
    let mut plan = Vec::new();
    let mut e = ini;
    while ini != 0 && e < fim {
        let id = read_usize(e) as u32;
        let j = serve_ban_match_plan(this, id, 0, 1);
        let before = if j.suspensao != 0 { read_u8(j.suspensao + 1) } else { 0 };
        plan.push((id, j, before));
        e += 8;
    }
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_SERVE_INTERNATIONAL_BANS as u32)(this, team);
    let mut error = None;
    for (id, j, before) in &plan {
        if j.suspensao == 0 {
            continue;
        }
        let s = j.suspensao;
        let (jogos, contador, dias) = (read_u8(s), read_u8(s + ban_record::MATCHES_SERVED), read_i16(s + ban_record::DAYS));
        let ok = if j.cumprida { jogos == 0xff && dias == -1 } else { contador == j.counter.unwrap_or(*before) };
        if !ok && error.is_none() {
            error = Some(format!("person {} counter {} (esperava {:?}, before {}), served={} suspension {:#x}/{}", id, contador, j.counter, before, j.cumprida, jogos, dias));
        }
    }
    SCOREBOARD.record(error.is_none(), || format!("serve_international_bans(team {:#x}, {} persons): {}", team, plan.len(), error.clone().unwrap_or_default()));
}

/// Comparer for `apply_appeal_result`.
pub(crate) unsafe extern "thiscall" fn compare_apply_appeal_result(this: u32, id: u32, rule: u32, reduces: u32, minus_games: u32, minus_days: u32, new: u32, days_fixed: u32, x: u32) {
    let r = appeal_plan(this, id, rule, reduces, minus_games, minus_days, new, days_fixed);
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_APPLY_APPEAL_RESULT as u32)(this, id, rule, reduces, minus_games, minus_days, new, days_fixed, x);
    if r.suspensao == 0 {
        return;
    }
    let s = r.suspensao;
    let (jogos, dias) = (read_u8(s), read_i16(s + ban_record::DAYS));
    let ok = if r.solta { jogos == 0xff && dias == -1 } else { jogos == r.games && dias == r.days };
    SCOREBOARD.record(ok, || format!("apply_appeal_result({}, rule {}) games {:#x} days {} (esperava {:#x}/{}, solta={})", id, rule as i8, jogos, dias, r.games, r.days, r.solta));
}

/// Comparer for `get_slot_text`.
pub(crate) unsafe extern "thiscall" fn compare_get_slot_text(this: u32, person: u32, slot: u32, out: u32, size: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32) -> u32>(IDX_GET_SLOT_TEXT as u32);
    if person == 0 || (read_usize(person) as i32) < read_usize(G_STAFF_COUNT) as i32 && ban_slot_rule(this, person, slot) != 0xff {
        // simplification: the governing body’s text does not run twice; the copy only passes it on
        return o(this, person, slot, out, size);
    }
    let r = o(this, person, slot, out, size);
    let n = get_slot_text(this, person, slot, out, size);
    SCOREBOARD.record(r == n, || format!("get_slot_text(person {:#x}, slot {}) original={} rust={}", person, slot as i8, r, n));
    r
}

/// Comparer for `add_ban` (comparison mode: see the header of motor.rs): `0x556940` reallocates the vectors and links
/// the bodies (it cannot run twice).
///
/// The plan first, then the original routine runs; it checks the old ban extended (matches, days, bit 0 of both), or
/// the new one in the slot (matches, days, the 4 rules), the count, the rule entries pointing to the slot and, with the
/// fourth rule, the nations index with one more.
pub(crate) unsafe extern "thiscall" fn compare_add_ban(this: u32, id: u32, ban: u32) {
    let plan = add_ban_plan(this, id, ban);
    let index = read_i16(this + discipline_fields::NATION_INDEX_COUNT);
    let mut rules = [0u8; 4];
    core::ptr::copy_nonoverlapping((ban + ban_record::RULES) as *const u8, rules.as_mut_ptr(), 4);
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ADD_BAN as u32)(this, id, ban);
    let (ok, detalhe) = match plan {
        SuspensionPlan::Caixa => return,
        SuspensionPlan::Estender { s, games: jogos, days: dias } => {
            let ok = read_u8(s) == jogos && read_i16(s + ban_record::DAYS) == dias && *((s + ban_record::FLAGS) as *const u8) & 1 == 1
                && *((ban + ban_record::FLAGS) as *const u8) & 1 == 1;
            (ok, format!("estender: games {} (esperava {}), days {} (esperava {})", read_u8(s), jogos, read_i16(s + ban_record::DAYS), dias))
        }
        SuspensionPlan::Nova { slot: vaga, count: conta } => {
            let s = read_usize(this + discipline_fields::BANS).wrapping_add((vaga as i32 as u32).wrapping_mul(20));
            let mut ok = read_i16(this + discipline_fields::BAN_COUNT) == conta && *(s as *const u8) == read_u8(ban) && read_i16(s + ban_record::DAYS) == read_i16(ban + ban_record::DAYS);
            for k in 0..4u32 {
                ok &= read_u8(s + ban_record::RULES + k) == rules[k as usize];
                if rules[k as usize] != 0xff {
                    let e = ruling_body_entry(ruling_body_of_rule(this, rules[k as usize]), id);
                    ok &= e != 0 && read_i16(e + ruling_body_entry::BAN_INDEX) == vaga;
                }
            }
            if rules[3] != 0xff {
                ok &= read_i16(this + discipline_fields::NATION_INDEX_COUNT) == index.wrapping_add(1);
            }
            (ok, format!("new: slot {} count {} (esperava {}), index {} (before {})", vaga, read_i16(this + discipline_fields::BAN_COUNT), conta, read_i16(this + discipline_fields::NATION_INDEX_COUNT), index))
        }
    };
    SCOREBOARD.record(ok, || format!("add_ban({}) {}", id, detalhe));
}

/// Comparer for `clear_bans_invalid_for_club`.
///
/// `clear_bans_invalid_for_club` releases bans (nation index, governing bodies): the plan beforehand (the slots the club does not cover and
/// the entries), then the original runs; it checks the freed slots (0xff, −1, entry −1) and that the others are intact.
/// An entry repeated in two slots is not checked for the second one.
pub(crate) unsafe extern "thiscall" fn compare_clear_bans_invalid_for_club(this: u32, person: u32, nada: u32, club: u32) {
    let id = read_usize(person) as u32;
    let r = discipline_record(this, id);
    let mut before = [0u8; 29];
    core::ptr::copy_nonoverlapping(r as *const u8, before.as_mut_ptr(), 29);
    let mut plan: [Option<u32>; 4] = [None; 4];
    let mut doubt = [false; 4];
    let (_, fix) = crate::comparison::with_fix_check(|| for k in 0..4u32 {
        let rule = before[(k * 5) as usize];
        if rule == 0xff {
            continue;
        }
        let body = ruling_body_of_rule(this, rule);
        if !ruling_body_covers_club(body, Club(club)) {
            let e = ruling_body_entry(body, id);
            if e != 0 {
                doubt[k as usize] = plan[..k as usize].iter().any(|x| *x == Some(e));
                plan[k as usize] = Some(e);
            }
        }
    });
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_CLEAR_BANS_INVALID_FOR_CLUB as u32)(this, person, nada, club);
    let mut after = [0u8; 29];
    core::ptr::copy_nonoverlapping(r as *const u8, after.as_mut_ptr(), 29);
    let mut ok = after[20..] == before[20..];
    for k in 0..4u32 {
        if doubt[k as usize] {
            continue;
        }
        let v = &after[(k * 5) as usize..(k * 5 + 5) as usize];
        ok &= match plan[k as usize] {
            Some(e) => v == [0xff; 5] && read_usize(e) as u32 == 0xffff_ffff,
            None => *v == before[(k * 5) as usize..(k * 5 + 5) as usize],
        };
    }
    // the approved fix 0x7e833c (a nation's body covers the clubs of its divisions) is not a divergence, here and in the
    // two below
    SCOREBOARD.record(ok || fix, || format!("clear_bans_invalid_for_club({}) plan {:x?} before {:02x?} after {:02x?}", id, plan, before, after));
}

/// Comparer for `restore_held_bans`.
///
/// `restore_held_bans` removes and frees items from the list (lesson 1: the expected result is built BEFORE; no item is read
/// afterwards) and releases suspensions: the plan first, then the original routine runs.
///
/// It checks [0xae1080], the restored slots (the 5 stored bytes), the released ones (0xff, −1, entry −1), the count of
/// held ones and that the other slots are intact.
pub(crate) unsafe extern "thiscall" fn compare_restore_held_bans(this: u32, person: u32) {
    let id = read_usize(person) as u32;
    let r = discipline_record(this, id);
    let (p, fix) = crate::comparison::with_fix_check(|| return_bans_plan(this, person));
    let mut before = [0u8; 29];
    core::ptr::copy_nonoverlapping(r as *const u8, before.as_mut_ptr(), 29);
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_RESTORE_HELD_BANS as u32)(this, person);
    let mut after = [0u8; 29];
    core::ptr::copy_nonoverlapping(r as *const u8, after.as_mut_ptr(), 29);
    let mut expected = before;
    for (k, b) in &p.guardadas {
        expected[(k * 5) as usize..(k * 5 + 5) as usize].copy_from_slice(b);
    }
    let mut ok = read_usize(G_CONTRACT_LOOKUP_RESULT) == p.contract;
    for (k, e) in &p.soltas {
        expected[(k * 5) as usize..(k * 5 + 5) as usize].copy_from_slice(&[0xff; 5]);
        ok &= read_usize(*e) as u32 == 0xffff_ffff;
    }
    expected[0x1c] = p.rest;
    ok &= after == expected;
    SCOREBOARD.record(ok || fix, || format!("restore_held_bans({}) club {:x} expected {:02x?} after {:02x?}", id, p.club, expected, after));
}

/// Comparer for `update_ban_progress`.
pub(crate) unsafe extern "thiscall" fn compare_update_ban_progress(this: u32, id: u32, rule: u32, count: u32) {
    let j = serve_ban_match_plan(this, id, rule, count);
    let before = if j.suspensao != 0 { read_u8(j.suspensao + 1) } else { 0 };
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_UPDATE_BAN_PROGRESS as u32)(this, id, rule, count);
    if j.suspensao == 0 {
        return;
    }
    let s = j.suspensao;
    let (jogos, contador, dias) = (read_u8(s), read_u8(s + ban_record::MATCHES_SERVED), read_i16(s + ban_record::DAYS));
    let ok = if j.cumprida {
        jogos == 0xff && dias == -1 && read_i16(j.entry + ruling_body_entry::BAN_INDEX) == -1
    } else {
        contador == j.counter.unwrap_or(before)
    };
    SCOREBOARD.record(ok, || {
        format!("update_ban_progress({}, {}, {}) counter {} (esperava {:?}, before {}), served={} suspension {:#x}/{} entry {}",
            id, rule as u8, count, contador, j.counter, before, j.cumprida, jogos, dias, read_i16(j.entry + ruling_body_entry::BAN_INDEX))
    });
}

/// Comparer for `release_ban`.
pub(crate) unsafe extern "thiscall" fn compare_release_ban(this: u32, id: u32, index: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_RELEASE_BAN as u32);
    let s = read_usize(this + discipline_fields::BANS).wrapping_add((index as u16 as i16 as i32 as u32).wrapping_mul(20));
    if read_u8(s + ban_record::NATION_RULE) != 0xff && find_in_nation_index(this, id) == 0 {
        return o(this, id, index);
    }
    let mut reg = vec![(s, 20), (this + discipline_fields::NATION_INDEX_CAPACITY, 4)];
    let n = read_i16(this + discipline_fields::NATION_INDEX_COUNT);
    if n > 0 {
        reg.push((read_usize(this + discipline_fields::NATION_INDEX), n as u32 * 8));
    }
    for k in 0..4u32 {
        let rule = read_u8(s + ban_record::RULES + k);
        if rule != 0xff {
            let e = ruling_body_entry(ruling_body_for_rule(this, rule), id);
            if e != 0 {
                reg.push((e, 14));
            }
        }
    }
    let (r, m, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, id, index), || release_ban(this, id, index));
    SCOREBOARD.record(igual && r == m, || format!("release_ban({}, {}) {:x?} x {:x?}", id, index as u16 as i16, mo, mr));
    r
}

/// Comparer for `clear_ban_history`.
pub(crate) unsafe extern "thiscall" fn compare_clear_ban_history(this: u32, person: u32) -> u32 {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CLEAR_BAN_HISTORY as u32);
    if person.is_null() || person.player().is_null() {
        return o(this, person.addr());
    }
    let r = person_discipline_record(this, read_usize(person.addr()));
    let (a, b, igual, mo, mr) = crate::comparison::side_by_side_light(&[((r + discipline_record::HISTORY_START) as usize as u32, 8)], || o(this, person.addr()), || clear_ban_history(this, person.addr()));
    SCOREBOARD.record(igual && a == b, || format!("clear_ban_history({}) {:x?} x {:x?}", read_usize(person.addr()), mo, mr));
    a
}

/// Comparer for `discipline_operator`.
pub(crate) unsafe extern "thiscall" fn compare_discipline_operator(this: u32, source: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_DISCIPLINE_OPERATOR as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(this as usize as u32, 0x14)], || o(this, source), || discipline_operator(this, source));
    SCOREBOARD.record(igual && r == n, || format!("discipline_operator {:x?} x {:x?}", mo, mr));
    r
}

/// Comparer for `discipline_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_discipline_new_season(this: u32, id: *const i32) {
    original_fn::<unsafe extern "thiscall" fn(u32, *const i32)>(IDX_DISCIPLINE_NEW_SEASON as u32)(this, id)
}

/// Comparer for `discipline_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_discipline_daily_update(this: u32, today: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_DISCIPLINE_DAILY_UPDATE as u32)(this, today)
}

/// Comparer for `discipline_set_slot`.
pub(crate) unsafe extern "thiscall" fn compare_discipline_set_slot(this: u32, id: i32, slot: i8, kind: u8, value: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, i8, u8, u32)>(IDX_DISCIPLINE_SET_SLOT as u32);
    let a = (read_usize(this + discipline_fields::PERSON_RECORDS) as i32 + id as i32 * 29 + slot as i32 * 5) as u32;
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(a as usize as u32, 5)], || o(this, id, slot, kind, value), || discipline_set_slot(this, id, slot, kind, value));
    SCOREBOARD.record(igual, || format!("discipline_set_slot({}, {}) {:x?} x {:x?}", id, slot, mo, mr));
}

/// Comparer for `is_player_suspended`.
pub(crate) unsafe extern "thiscall" fn compare_is_player_suspended(this: u32, player: u32, comp: *const i32, extra: u32, fixture: u32) -> u32 {
    let player = Staff(player);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *const i32, u32, u32) -> u32>(IDX_IS_PLAYER_SUSPENDED as u32);
    let club = Club(if !player.is_null() { player.club_job().addr() } else { 0 });
    let regions: &[(u32, u32)] = if !club.is_null() { &[(club.addr() + club::TEAM_SELECTED, 80)] } else { &[] };
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(regions, || o(this, player.addr(), comp, extra, fixture), || is_player_suspended(this, player.addr(), comp, extra, fixture));
    SCOREBOARD.record(igual && r == n, || format!("is_player_suspended({:x}, {}) original={} rust={} {:x?} x {:x?}", player.addr(), *comp, r, n, mo, mr));
    r
}

/// Comparer for `drop_held_bans`.
pub(crate) unsafe extern "thiscall" fn compare_drop_held_bans(this: u32, person: *const u32) {
    let l = this + discipline_fields::HELD_BANS;
    let n = stored_suspension_counter(this, *person as u32);
    let before = list_items_capped(l);
    let mut left = *n;
    let mut expected = Vec::new();
    for &e in &before {
        if left > 0 && read_usize(e) as u32 == *person {
            left -= 1;
        } else {
            expected.push(e);
        }
    }
    original_fn::<unsafe extern "thiscall" fn(u32, *const u32)>(IDX_DROP_HELD_BANS as u32)(this, person);
    let after = list_items_capped(l);
    SCOREBOARD.record(after == expected && *n == left, || format!("drop_held_bans({}) items {} -> {} (esperava {}), counter {} (esperava {})", *person, before.len(), after.len(), expected.len(), *n, left));
}

/// Comparer for `hold_bans_for_loan`.
pub(crate) unsafe extern "thiscall" fn compare_hold_bans_for_loan(this: u32, player: u32) {
    let sheet = exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), (player as *const i32) as u32);
    if sheet == 0 {
        return original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_HOLD_BANS_FOR_LOAN as u32)(this, player);
    }
    let ((reg, vagas), fix) = crate::comparison::with_fix_check(|| suspensions_to_store(this, sheet, player));
    let mut expected = core::slice::from_raw_parts(reg as *const u8, 29).to_vec();
    for &k in &vagas {
        expected[(5 * k as u32) as usize..(5 * k as u32 + 5) as usize].fill(0xff);
    }
    expected[0x1c] = expected[0x1c].wrapping_add(vagas.len() as u8);
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_HOLD_BANS_FOR_LOAN as u32)(this, player);
    let after = core::slice::from_raw_parts(reg as *const u8, 29).to_vec();
    SCOREBOARD.record(after == expected || fix, || format!("hold_bans_for_loan({:x}) slots {:?} {:x?} x {:x?}", player, vagas, after, expected));
}

/// Comparer for `is_one_booking_from_ban`.
pub(crate) unsafe extern "thiscall" fn compare_is_one_booking_from_ban(this: u32, person: u32, competition: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_IS_ONE_BOOKING_FROM_BAN as u32)(this, person, competition);
    let n = is_one_booking_from_ban(this, person, competition);
    SCOREBOARD.record(r == n, || format!("is_one_booking_from_ban(person {:x}, competition {:x}) original={:x} rust={:x}", person, competition, r, n));
    r
}

/// Comparer for `process_match`.
pub(crate) unsafe extern "thiscall" fn compare_process_match(this: u32, fixture: u32, result: u32) -> u32 {
    covered!("process_match");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_PROCESS_MATCH as u32)(this, fixture, result)
}

/// Comparer for `discipline_remove_player`.
pub(crate) unsafe extern "thiscall" fn compare_discipline_remove_player(this: u32, id: u32) {
    let r = read_usize(this + discipline_fields::PERSON_RECORDS).wrapping_add((id as u32).wrapping_mul(29));
    let mut entries = Vec::new();
    for k in 0..4u32 {
        let rule = read_u8(r + k * 5);
        if rule != 0xff {
            let e = ruling_body_entry(ruling_body_of_rule(this, rule), id);
            if e != 0 {
                entries.push(e);
            }
        }
    }
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_DISCIPLINE_REMOVE_PLAYER as u32)(this, id);
    let mut after = [0u8; 29];
    core::ptr::copy_nonoverlapping(r as *const u8, after.as_mut_ptr(), 29);
    let ok = after[..0x1c].iter().all(|&b| b == 0xff) && after[0x1c] == 0
        && entries.iter().all(|&e| read_usize(e) as u32 == 0xffff_ffff);
    SCOREBOARD.record(ok, || format!("discipline_remove_player({}) record {:02x?} entries {:x?}", id, after, entries));
}

/// Comparer for `find_held_ban`.
pub(crate) unsafe extern "thiscall" fn compare_find_held_ban(discipline: u32, id: i32, slot: i8) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, i8) -> u32>(IDX_FIND_HELD_BAN as u32);
    // the list keeps the cursor: both start from the same one and must leave it the same
    let (ro, rr, igual, mo, mr) = crate::comparison::side_by_side(&[((discipline + discipline_fields::HELD_BANS) as usize as u32, 0x12)], || o(discipline, id, slot), || find_held_ban(discipline, id, slot));
    SCOREBOARD.record(igual && ro == rr, || format!("find_held_ban({}, {}) original={:#x} rust={:#x} {:x?} x {:x?}", id, slot, ro, rr, mo, mr));
    ro
}
