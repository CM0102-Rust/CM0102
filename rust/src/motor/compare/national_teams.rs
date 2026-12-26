use super::*;

// The comparers of the routines in ../national_teams.rs.

/// Comparer for `send_club_international_report_news`.
///
/// Comparer of `send_club_international_report_news`: the original routine delivers the news items (it allocates in the inboxes), so only it runs,
/// with the random draws traced and the squad saved beforehand.
///
/// Then the squad is put back as it was, the copy redoes the work in rehearsal mode (draws from the tape, without
/// delivering) and the squad must come out equal to the original's, with the rehearsal's draws equal to the tape's
/// (same n, all used).
pub(crate) unsafe extern "thiscall" fn compare_send_club_international_report_news(this: u32, club: u32, game: u32, result: u32, highlight: u32, squad: *mut u32, count: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, *mut u32, u32)>(IDX_SEND_CLUB_INTERNATIONAL_REPORT_NEWS as u32);
    let q = (count as u8 as i8).max(0) as u32;
    let before: Vec<u32> = (0..q).map(|k| *squad.add(k as usize)).collect();
    let ((), tape_lock) = crate::rng::trace(|| o(this, club, game, result, highlight, squad, count));
    let after: Vec<u32> = (0..q).map(|k| *squad.add(k as usize)).collect();
    let n = tape_lock.len();
    for k in 0..q {
        *squad.add(k as usize) = before[k as usize];
    }
    *core::ptr::addr_of_mut!(INTERNATIONAL_REPORT_TAPE) = Some((tape_lock, 0, false));
    crate::rng::without_counting(|| send_club_international_report_news(this, club, game, result, highlight, squad, count));
    let (k, falhou) = match &*core::ptr::addr_of!(INTERNATIONAL_REPORT_TAPE) {
        Some((_, k, f)) => (*k, *f),
        None => (0, true),
    };
    *core::ptr::addr_of_mut!(INTERNATIONAL_REPORT_TAPE) = None;
    let after_r: Vec<u32> = (0..q).map(|k| *squad.add(k as usize)).collect();
    for k in 0..q {
        *squad.add(k as usize) = after[k as usize];
    }
    SCOREBOARD.record(!falhou && k == (n as u32) && after == after_r, || format!("send_club_international_report_news(club {:#x}, game {:#x}, count {}) tape_lock de {} sorteios, dry run usou {} (n different: {}); squad original {:x?} copy {:x?}",
        club, game, q, n, k, falhou, after, after_r));
}

/// Comparer for `national_teams_post_call_up_news`.
///
/// Comparer of `national_teams_post_call_up_news`: it only builds and delivers news items (allocating in the humans' inboxes) and builds and
/// frees the opponents list: it cannot run twice and writes nothing of the game besides the inboxes.
///
/// Only the original routine runs (simplification: the effect is the human's inbox; the opponents list is checked
/// through `national_teams_collect_fixture_opponents`).
pub(crate) unsafe extern "thiscall" fn compare_national_teams_post_call_up_news(this: u32, national_team: u32, second: u32, game: u32, kind: u32, sem_adversarios: u32, adversarios: u32, count: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_NATIONAL_TEAMS_POST_CALL_UP_NEWS as u32)(this, national_team, second, game, kind, sem_adversarios, adversarios, count);
}

/// Comparer for `national_teams_collect_fixture_opponents`.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_collect_fixture_opponents(this: u32, national_team: u32, game: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_NATIONAL_TEAMS_COLLECT_FIXTURE_OPPONENTS as u32);
    *core::ptr::addr_of_mut!(FIXTURE_OPPONENTS_PLAN) = Some(Vec::new());
    national_teams_collect_fixture_opponents(this, national_team, game);
    let plan = (*core::ptr::addr_of_mut!(FIXTURE_OPPONENTS_PLAN)).take().unwrap_or_default();
    let r = o(this, national_team, game);
    let now = list_item_values(r);
    SCOREBOARD.record(now == plan, || format!("national_teams_collect_fixture_opponents(national team {:#x}, game {:#x}) plan {:x?} original {:x?}", national_team, game, plan, now));
    r
}

/// Comparer for `select_squad`.
///
/// The original allocates (`exe::new_llist`/0x68d0d0), changes the squads and the tactic slots and sends news (`national_teams_post_call_up_news`,
/// `exe::national_teams_post_squad_request_news`): it cannot run twice. Only it runs, with a tape recording open on the squad_selection_regions: the lineup
/// picker (0x6e2000) enters it as a unit, with the input arrays (the list and the codes) and the state of the regions
/// just before. Afterwards, with that state restored, the Rust copy builds the list (collect_squad_candidates) and the
/// codes (squad_position_codes), which must match the original's, together with the count, the mode and the team; the
/// original's after-state is restored at the end.
///
/// In the squads of 23 and 25 the original passes stack leftover in the slots from the 22nd on: those are left out
/// (known fix, the branch); the first 22 and the rest are checked. With no lineup pick (human manager), nothing to
/// compare. Inside an outer recording, only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_select_squad(this: u32, nation: u32, kind: u32, data: u32, p: u32, forced: u32) {
    use std::sync::atomic::Ordering::Relaxed;
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32)>(IDX_SELECT_SQUAD as u32);
    if is_recording() {
        return o(this, nation, kind, data, p, forced);
    }
    let t = kind as u8 as i8;
    let regions = squad_selection_regions(this, nation, t, p);
    let externa = tape_lock().take();
    *tape_lock() = Some((regions.clone(), Vec::new()));
    let level = RECORDABLE_DEPTH.swap(0, Relaxed);
    o(this, nation, kind, data, p, forced);
    let gravadas = tape_lock().take().map_or(Vec::new(), |f| f.1);
    RECORDABLE_DEPTH.store(level, Relaxed);
    *tape_lock() = externa;
    let Some((_, _, a, _, antes, _, (ent, _))) = gravadas.iter().find(|c| c.0 == 0x6e2000) else {
        return;
    };
    let after = crate::comparison::MemorySnapshot::read(&regions);
    let draw = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    antes.write_back();
    let reg = squad_nation_record(this, nation);
    let r = reg.wrapping_add((t as i32 * 0x14) as u32);
    let size = read_u8(r + national_squad_record::MAX_SQUAD_SIZE);
    let (elenco, _, _) = squad_team_for_type(nation, t);
    let mode: u32 = if t == 1 { 0x2100914 } else if t != 2 { 0x2000814 } else { 0x814 };
    let mut cand = [0u32; 200];
    let mut cursor = 0u32;
    let (n, codigos) = crate::rng::pause_trace(|| crate::rng::without_counting(|| {
        let n = collect_squad_candidates(this, nation, t, data, p, elenco, reg, reputation_limits(nation, Fixture(p)), &mut cand, &mut cursor);
        (n, squad_position_codes(size))
    }));
    draw.write_back();
    after.write_back();
    let n1 = (a[1] as u8 as i8).max(0) as u32;
    let dw = |k: u32| u32::from_le_bytes([ent[k as usize], ent[(k + 1) as usize], ent[(k + 2) as usize], ent[(k + 3) as usize]]) as u32;
    let list: Vec<u32> = (0..n1.min((ent.len() / 4) as u32)).map(|k| dw(4 * k)).collect();
    let code: Vec<u16> = ent.get((4 * n1) as usize..).unwrap_or(&[]).chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let fixed = size == 23 || size == 25;
    let lim = if fixed { 22.min(code.len()) } else { code.len() };
    let same = a[1] as u8 == n && a[2] == mode && a[3] as u32 == elenco && code.len() == (size as u32 as usize)
        && list[..] == cand[..n1.min(200) as usize] && code[..lim] == codigos[..lim];
    SCOREBOARD.record(same, || format!(
        "select_squad(nation {:x}, kind {}, size {}) original: n {} mode {:#x} team {:x} list {:x?} codes {:x?}; rust: n {} mode {:#x} team {:x} list {:x?} codes {:x?}",
        nation, t, size, a[1] as u8, a[2], a[3], list, code, n, mode, elenco, &cand[..(n as i8).max(0) as u32 as usize], &codigos[..size as u32 as usize]));
}

/// Comparer for `get_international_duty_club`.
pub(crate) unsafe extern "thiscall" fn compare_get_international_duty_club(this: u32, player: u32, data: u32, club: u32, comentario: u32,
                                                               opponent: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_GET_INTERNATIONAL_DUTY_CLUB as u32);
    let regions = [(0xde1f64u32, 0x80u32), (comentario, 0x40)];
    let reg = if comentario != 0 { &regions[..] } else { &regions[..1] };
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(reg,|| o(this, player, data, club, comentario, opponent),
        || get_international_duty_club(this, player, data, club, comentario, opponent));
    SCOREBOARD.record(igual && r == n, || format!("get_international_duty_club(player {:x}, date {:x}, club {:x}, opponent {:x}) original={:x} rust={:x} {:x?} x {:x?}",
        player, data, club, opponent, r, n, mo, mr));
    r
}

/// Comparer for `national_teams_player_is_eligible`.
pub(crate) unsafe extern "stdcall" fn compare_national_teams_player_is_eligible(player: u32, manager: u32) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32, u32) -> u32>(IDX_NATIONAL_TEAMS_PLAYER_IS_ELIGIBLE as u32)(player, manager);
    let n = national_teams_player_is_eligible(player, manager);
    SCOREBOARD.record(r == n, || format!("national_teams_player_is_eligible(player {:x}, manager {:x}) original={} rust={}", player, manager, r, n));
    r
}

/// Comparer for `collect_duty_competitions`.
pub(crate) unsafe extern "thiscall" fn compare_collect_duty_competitions(this: u32, out: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_COLLECT_DUTY_COMPETITIONS as u32);
    let conv = read_usize(this);
    if conv == 0 || out == 0 {
        let r = o(this, out);
        SCOREBOARD.record(r == 0, || format!("collect_duty_competitions(out {:x}) without list original={}", out, r));
        return r;
    }
    let mut has: Vec<u32> = national_teams_list_items(out).iter().map(|&x| read_usize(x)).collect();
    let before = has.len();
    for e in national_teams_list_items(conv) {
        let c = read_usize(e + 4);
        if !has.contains(&c) {
            has.push(c);
        }
    }
    let r = o(this, out);
    let after: Vec<u32> = national_teams_list_items(out).iter().map(|&x| read_usize(x)).collect();
    let same = r == (has.len() - before) as u8 && after == has;
    SCOREBOARD.record(same, || format!("collect_duty_competitions(out {:x}) original={} plan={:x?} after={:x?}", out, r, has, after));
    r
}

/// Comparer for `select_squads_for_fixture`.
///
/// The original routine runs first; the copy afterwards, as a dry run, from the same records of the two nations (+0x32
/// to +0x6c: today's marks, squad dates and call-up marks).
///
/// If the copy requested any squad (`select_squad` allocates and touches the squads), the comparison does not count and the
/// original stands; otherwise the records must match.
pub(crate) unsafe extern "thiscall" fn compare_select_squads_for_fixture(this: u32, p: u32) {
    let p = Fixture(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_SELECT_SQUADS_FOR_FIXTURE as u32);
    let regions = [(club_nation_record(this, p.home_club()) + national_squad_record::SQUAD_STAMP_DATE, 0x3a), (club_nation_record(this, p.away_club()) + national_squad_record::SQUAD_STAMP_DATE, 0x3a)];
    let before = crate::comparison::MemorySnapshot::read(&regions);
    o(this, p.addr());
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    SELECT_SQUADS_DRY_RUN.store(true, Relaxed);
    SELECT_SQUADS_REQUESTED_SQUAD.store(false, Relaxed);
    crate::rng::pause_trace(|| select_squads_for_fixture(this, p.addr()));
    SELECT_SQUADS_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    mo.write_back();
    if !SELECT_SQUADS_REQUESTED_SQUAD.load(Relaxed) {
        SCOREBOARD.record(mo == mr, || format!("select_squads_for_fixture({:x}, {:x}) original={:x?} rust={:x?}", this, p.addr(), mo, mr));
    }
}

/// Comparer for `national_teams_post_player_called_up_news`.
pub(crate) unsafe extern "stdcall" fn compare_national_teams_post_player_called_up_news(player: u32, nation: u32, slot: u32) {
    let o = original_fn::<unsafe extern "stdcall" fn(u32, u32, u32)>(IDX_NATIONAL_TEAMS_POST_PLAYER_CALLED_UP_NEWS as u32);
    let regions = [(G_CONTRACT_LOOKUP_RESULT, 4u32)];
    let before = crate::comparison::MemorySnapshot::read(&regions);
    CALLED_UP_NEWS_DRY_RUN.store(true, Relaxed);
    crate::rng::pause_trace(|| national_teams_post_player_called_up_news(player, nation, slot));
    CALLED_UP_NEWS_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    o(player, nation, slot);
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    SCOREBOARD.record(mo == mr, || format!("national_teams_post_player_called_up_news({:x}, {:x}, {}) original={:x?} rust={:x?}", player, nation, slot, mo, mr));
}

/// Comparer for `record_international_result`.
///
/// The rehearsal (the copy without the ranking, the first call-up, the transfer record and the news item, which
/// allocate, go to the file or write elsewhere) and the original routine from the same state, checked over the regions
/// the routine writes on its own (caps_update_regions).
///
/// Outside a match between national teams: only the original.
pub(crate) unsafe extern "thiscall" fn compare_record_international_result(this: u32, p: u32, m: u32) {
    let p = Fixture(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_RECORD_INTERNATIONAL_RESULT as u32);
    if exe::database_is_national_team(p.home_club()) == 0 || exe::database_is_national_team(p.away_club()) == 0 {
        return o(this, p.addr(), m); // simplification: writes nothing, original only
    }
    let regions = caps_update_regions(this, p, m);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    INTERNATIONAL_RESULT_DRY_RUN.store(true, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| record_international_result(this, p.addr(), m)));
    INTERNATIONAL_RESULT_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    o(this, p.addr(), m);
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    SCOREBOARD.record(mo == mr, || format!("record_international_result(match {:x}, summary {:x}) original={:x?} rust={:x?}", p.addr(), m, mo, mr));
}

/// Comparer for `format_squad_label`.
pub(crate) unsafe extern "thiscall" fn compare_format_squad_label(this: u32, kind: u32, sub23: u32, out: u32, size: i32, minusculo: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, i32, u32) -> u32>(IDX_FORMAT_SQUAD_LABEL as u32);
    if size < 0x14 || out == 0 {
        return o(this, kind, sub23, out, size, minusculo); // simplification: the box, original only
    }
    let reg = [(out, (size as u32).min(0x40))];
    let (ro, rr, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, kind, sub23, out, size, minusculo),
        || format_squad_label(this, kind, sub23, out, size, minusculo));
    SCOREBOARD.record(igual && ro == rr, || format!("format_squad_label({}, {}, {}) original={:x} {:x?} rust={:x} {:x?}", kind as u8, sub23, minusculo as u8, ro, mo, rr, mr));
    ro
}

/// Comparer for `withdraw_injured_player` (comparison mode: see the header of motor.rs): the withdrawal calls the news
/// (allocates), the removal from the tactics and the replacement (original routines with side effects), so only the
/// original routine runs.
///
/// The path is decided beforehand, read-only (release_plan), and checked afterwards: without withdrawal, the national
/// team's club (`+0x24`) and the call-up mark (`+0x28`) remain; with withdrawal, the player who was in one of the
/// team's 50 slots leaves them (`+0x24` zeroed by `0x7762f0`). Without a club (the box): only the original routine.
pub(crate) unsafe extern "thiscall" fn compare_withdraw_injured_player(this: u32, p: u32, days: u32) {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_WITHDRAW_INJURED_PLAYER as u32);
    let club = p.national_job();
    if (days as u16 as i16) < 0xe || club.is_null() {
        return o(this, p.addr(), days);
    }
    let plan = release_plan(this, p, days);
    let team = Club((national_team_for_type(club.nation().addr(), call_up_type(club, p))).addr());
    let estava = !team.is_null() && (0..50u32).any(|c| team.squad(c) == p.addr());
    let before = (club, p.job_for_nation());
    o(this, p.addr(), days);
    let after = (p.national_job(), p.job_for_nation());
    let ok = match plan {
        0 => after == before,
        _ => !estava || after.0 == Club(0),
    };
    SCOREBOARD.record(ok, || format!("withdraw_injured_player({:x}, {}) plan {} estava {} before {:x?} after {:x?}", p.addr(), days as u16 as i16, plan, estava, before, after));
}

/// Comparer for `national_teams_post_player_withdrawn_news`.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_post_player_withdrawn_news(this: u32, p: u32, nation: u32, kind: u32) {
    covered!("national_teams_post_player_withdrawn_news");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_NATIONAL_TEAMS_POST_PLAYER_WITHDRAWN_NEWS as u32)(this, p, nation, kind)
}

/// Comparer for `national_teams_post_replacement_needed_news`.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_post_replacement_needed_news(this: u32, p: u32, nation: u32, kind: u32, level: u32) {
    covered!("national_teams_post_replacement_needed_news");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32)>(IDX_NATIONAL_TEAMS_POST_REPLACEMENT_NEEDED_NEWS as u32)(this, p, nation, kind, level)
}

/// Comparer for `national_teams_can_change_squad`.
///
/// Side by side on the return value and the reason (the original routine in the destination, the copy in its own
/// destination of the same size). Both move the cursor of list [this] the same way; the search for the day's matches
/// builds and frees a local list (no lasting state).
///
/// No nation or a short destination (the box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_can_change_squad(this: u32, nation: u32, kind: u32, p: u32, entrando: u32, msg: u32, size: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, i32) -> u32>(IDX_NATIONAL_TEAMS_CAN_CHANGE_SQUAD as u32);
    if nation == 0 || (msg != 0 && size < 0x32) {
        return o(this, nation, kind, p, entrando, msg, size);
    }
    let r = o(this, nation, kind, p, entrando, msg, size);
    let mut my: Vec<u8> = if msg != 0 { vec![0u8; size as u32 as usize] } else { Vec::new() };
    let n = national_teams_can_change_squad(this, nation, kind, p, entrando, if msg != 0 { my.as_mut_ptr() as u32 } else { 0 }, size);
    let text = |a: *const u8, m: u32| -> Vec<u8> { (0..m).map(|i| *a.add(i as usize)).take_while(|&c| c != 0).collect() };
    let (to, tr) = if msg != 0 { (text(msg as *const u8, size as u32), text(my.as_ptr(), size as u32)) } else { (Vec::new(), Vec::new()) };
    SCOREBOARD.record(r == n && to == tr, || format!("national_teams_can_change_squad({:x}, {}, {:x}, {}) {}/{} {:?} x {:?}", nation, kind as u8, p, entrando, r, n,
        String::from_utf8_lossy(&to), String::from_utf8_lossy(&tr)));
    r
}

/// Comparador: pura.
pub(crate) unsafe extern "stdcall" fn compare_national_teams_player_in_squad(p: u32, nation: u32, kind: u32) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32, u32, u32) -> u32>(IDX_NATIONAL_TEAMS_PLAYER_IN_SQUAD as u32)(p, nation, kind);
    let n = national_teams_player_in_squad(p, nation, kind);
    SCOREBOARD.record(r == n, || format!("national_teams_player_in_squad({:x}, {:x}, {}) original={} rust={}", p, nation, kind as u8, r, n));
    r
}

/// Comparer for `can_schedule_club_fixture`.
pub(crate) unsafe extern "thiscall" fn compare_can_schedule_club_fixture(this: u32, game: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CAN_SCHEDULE_CLUB_FIXTURE as u32)(this, game);
    let n = can_schedule_club_fixture(this, game);
    SCOREBOARD.record(r == n, || format!("can_schedule_club_fixture({:x}) original={} rust={}", game, r, n));
    r
}

/// Comparer for `compare_call_up_records_by_date`.
pub(crate) unsafe extern "C" fn compare_compare_call_up_records_by_date(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_CALL_UP_RECORDS_BY_DATE as u32)(a, b);
    let n = compare_call_up_records_by_date(a, b);
    SCOREBOARD.record(r == n, || format!("compare_call_up_records_by_date({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `add_qualified_nation`.
pub(crate) unsafe extern "thiscall" fn compare_add_qualified_nation(this: u32, nation: u32, stage_final: u32) {
    let before = read_i16(this + national_teams_fields::NEW_QUALIFIERS) as i32;
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ADD_QUALIFIED_NATION as u32)(this, nation, stage_final);
    let after = read_i16(this + national_teams_fields::NEW_QUALIFIERS) as i32;
    let expected = before + (nation != 0 && stage_final != 0) as i32;
    SCOREBOARD.record(after == expected, || format!("add_qualified_nation({:x}, {:x}) count {} -> {}", nation, stage_final, before, after));
}

/// Comparer for `set_current_competition`.
pub(crate) unsafe extern "thiscall" fn compare_set_current_competition(this: u32, nation: u32, comp: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_SET_CURRENT_COMPETITION as u32);
    if nation == 0 || comp == 0 {
        return o(this, nation, comp);
    }
    let p = current_comp_plan(this, nation, comp);
    let (atual, fila) = (read_usize(p.slot) as u32, read_usize(p.queue) as u32);
    o(this, nation, comp);
    let (atual2, fila2) = (read_usize(p.slot) as u32, read_usize(p.queue) as u32);
    let ok = atual2 == p.new.unwrap_or(atual) && fila2 == p.in_queue.unwrap_or(fila);
    SCOREBOARD.record(ok, || format!("set_current_competition(nation {}, comp {}) current {:#x} -> {:#x} (esperava {:x?}), queue {:#x} -> {:#x} (esperava {:x?})",
        read_usize(nation), read_usize(comp), atual, atual2, p.new, fila, fila2, p.in_queue));
}

/// Comparer for `mark_clubs_with_fixtures`.
pub(crate) unsafe extern "thiscall" fn compare_mark_clubs_with_fixtures(this: u32, data: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_MARK_CLUBS_WITH_FIXTURES as u32);
    let n = (read_usize(G_CLUB_COUNT) as i32).wrapping_sub((read_usize(G_NATION_COUNT) as i32).wrapping_mul(2));
    if read_usize(this + national_teams_fields::CLUB_MARKS) == 0 || n <= 0 {
        return o(this, data);
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(read_usize(this + national_teams_fields::CLUB_MARKS) as usize as u32, n as u32 as usize as u32)], || o(this, data), || mark_clubs_with_fixtures(this, data));
    SCOREBOARD.record(igual, || {
        let (a, b) = (&mo.0[0].1, &mr.0[0].1);
        let dif: Vec<(u32, u8, u8)> = (0..a.len()).filter(|&i| a[i] != b[i]).take(16).map(|i| (i as u32, a[i], b[i])).collect();
        format!("mark_clubs_with_fixtures({:x}) club, original, rust: {:?}", read_u32(data), dif)
    });
}

/// Comparer for `end_duty_for_competition`.
pub(crate) unsafe extern "thiscall" fn compare_end_duty_for_competition(this: u32, comp: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_END_DUTY_FOR_COMPETITION as u32);
    let reg = end_call_ups_regions(this);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, comp), || end_duty_for_competition(this, comp));
    SCOREBOARD.record(igual, || format!("end_duty_for_competition({:x}, {:x}) {:x?} x {:x?}", this, comp, mo, mr));
}

/// Comparer for `end_duty_for_nation_in_competition`.
pub(crate) unsafe extern "thiscall" fn compare_end_duty_for_nation_in_competition(this: u32, nation: u32, comp: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_END_DUTY_FOR_NATION_IN_COMPETITION as u32);
    let reg = end_call_ups_regions(this);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, nation, comp), || end_duty_for_nation_in_competition(this, nation, comp));
    SCOREBOARD.record(igual, || format!("end_duty_for_nation_in_competition({:x}, {:x}, {:x}) {:x?} x {:x?}", this, nation, comp, mo, mr));
}

/// Comparer for `prune_club_call_up_records`.
pub(crate) unsafe extern "thiscall" fn compare_prune_club_call_up_records(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_PRUNE_CLUB_CALL_UP_RECORDS as u32);
    let n = club_call_up_record_count().max(0) as u32;
    let recs = read_usize(this + national_teams_fields::CLUB_CALL_UP_RECORDS);
    if n == 0 || recs == 0 || (0..n).any(|i| would_free_call_up_record(recs + 6 * i)) {
        return o(this);
    }
    let mut reg = vec![(recs, 6 * n)];
    for i in 0..n {
        let (v, k) = (read_usize(recs + 6 * i), read_i8(recs + 6 * i + 5));
        if v != 0 && k > 0 {
            reg.push((v, 9 * k as u32));
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || prune_club_call_up_records(this));
    SCOREBOARD.record(igual, || format!("prune_club_call_up_records({:x}) {:x?} x {:x?}", this, mo, mr));
}

/// Comparer for `add_player_to_squad`.
pub(crate) unsafe extern "thiscall" fn compare_add_player_to_squad(this: u32, nation: u32, kind: u32, p: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_ADD_PLAYER_TO_SQUAD as u32);
    let team = national_team_for_type(nation, kind as u8);
    if team.is_null() || p == 0 {
        return o(this, nation, kind, p);
    }
    let reg = squad_change_regions(team, Staff(p));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, nation, kind, p), || add_player_to_squad(this, nation, kind, p));
    SCOREBOARD.record(igual, || format!("add_player_to_squad({:x}, {}, {:x}) {:x?} x {:x?}", nation, kind as u8, p, mo, mr));
}

/// Comparer for `national_teams_remove_player_from_squad`.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_remove_player_from_squad(this: u32, nation: u32, kind: u32, p: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_NATIONAL_TEAMS_REMOVE_PLAYER_FROM_SQUAD as u32);
    let team = national_team_for_type(nation, kind as u8);
    if team.is_null() || p == 0 {
        return o(this, nation, kind, p);
    }
    let reg = squad_change_regions(team, Staff(p));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, nation, kind, p), || national_teams_remove_player_from_squad(this, nation, kind, p));
    SCOREBOARD.record(igual, || format!("national_teams_remove_player_from_squad({:x}, {}, {:x}) {:x?} x {:x?}", nation, kind as u8, p, mo, mr));
}

/// Comparer: byte +0x6b of the record, the under-21 slots and their persons (+0x24 to +0x5e).
///
/// The copy's `remove_player_from_selection` no longer finds the persons that the original routine has already removed (it stays outside the
/// regions, as in `national_teams_remove_player_from_squad`).
///
/// Null under-21 team: only the original.
pub(crate) unsafe extern "thiscall" fn compare_release_overage_u21_players(this: u32, nation: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_RELEASE_OVERAGE_U21_PLAYERS as u32);
    let team = Club(exe::database_get_national_u21_team(nation));
    if team.is_null() {
        return o(this, nation);
    }
    let mut reg = vec![(nation_record_by_id(this, nation) + national_squad_record::U21_CALLED_UP_MARK, 1), (team.addr() + club::SQUAD, 200)];
    reg.extend((0..50u32).map(|c| team.squad(c)).filter(|&p| p != 0).map(|p| (p + staff::NATIONAL_JOB, 0x3b)));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, nation), || release_overage_u21_players(this, nation));
    SCOREBOARD.record(igual, || format!("release_overage_u21_players({:x}, {:x}) {:x?} x {:x?}", this, nation, mo, mr));
}

/// Comparer for `clear_current_competition`.
pub(crate) unsafe extern "thiscall" fn compare_clear_current_competition(this: u32, nation: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_CLEAR_CURRENT_COMPETITION as u32);
    let id = read_i32(nation);
    let next = read_usize(this + national_teams_fields::NEXT_COMPETITIONS).wrapping_add((id as u32).wrapping_mul(4));
    if read_i32(next) != -1 {
        return o(this, nation);
    }
    let reg = [(read_usize(this + national_teams_fields::NATION_RECORDS).wrapping_add(id.wrapping_mul(0x6e) as u32) + 4, 4), (next, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(this, nation), || clear_current_competition(this, nation));
    SCOREBOARD.record(igual, || format!("clear_current_competition({:x}, {:x}) {:x?} x {:x?}", this, nation, mo, mr));
}

/// Comparer for `release_competitions_of_continent`.
pub(crate) unsafe extern "thiscall" fn compare_release_competitions_of_continent(this: u32, continent: u32, end_of_stage: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_RELEASE_COMPETITIONS_OF_CONTINENT as u32)(this, continent, end_of_stage)
}

/// Comparer for `call_up_replacement`.
pub(crate) unsafe extern "thiscall" fn compare_call_up_replacement(this: u32, nation: u32, kind: u32, level: u32, saindo: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32)>(IDX_CALL_UP_REPLACEMENT as u32)(this, nation, kind, level, saindo)
}

/// Comparer for `build_selection_pools`.
pub(crate) unsafe extern "thiscall" fn compare_build_selection_pools(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BUILD_SELECTION_POOLS as u32);
    let n = read_i32(G_NATION_COUNT).max(0) as u32;
    let recs = read_usize(this + national_teams_fields::NATION_RECORDS);
    let mut reg = vec![(recs, 0x6e * n)];
    for i in 0..n {
        let rec = recs + 0x6e * i;
        for sub in 0..2u32 {
            let o = 0x15 * sub;
            let total: u32 = (0..4).map(|k| read_u8(rec + o + national_squad_record::RESERVE_LEVEL_CAPACITY + 4 * k) as u32).sum();
            if total > 0 {
                reg.push((read_usize(this + national_teams_fields::RESERVE_POOLS + 4 * sub).wrapping_add(4 * read_usize(rec + o + 8)), 4 * total));
            }
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || build_selection_pools(this));
    SCOREBOARD.record(igual, || format!("build_selection_pools({:x}) {:x?} x {:x?}", this, mo, mr));
}

/// Comparer for `compare_by_rating`.
pub(crate) unsafe extern "C" fn compare_compare_by_rating(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_BY_RATING as u32)(a, b);
    let n = compare_by_rating(a, b);
    SCOREBOARD.record(r == n, || format!("compare_by_rating({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `compare_by_club`.
pub(crate) unsafe extern "C" fn compare_compare_by_club(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_BY_CLUB as u32)(a, b);
    let n = compare_by_club(a, b);
    SCOREBOARD.record(r == n, || format!("compare_by_club({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `national_teams_remove_player`.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_remove_player(this: u32, player: u32) {
    let player = Staff(player);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_NATIONAL_TEAMS_REMOVE_PLAYER as u32);
    let u = |p: u32| read_usize(p);
    let nation = player.nation();
    if nation.is_null() || player.player().is_null() {
        return o(this, player.addr());
    }
    // the regions: the player, the nation record, the level band in the list and the national team (the level,
    // 0x76d810, only reads)
    let reg = read_usize(this + national_teams_fields::NATION_RECORDS).wrapping_add((read_u32(nation.addr()) as u32).wrapping_mul(110));
    let n = exe::national_teams_get_position_group(player, (reg as *const i16) as u32, (0) as u32) as i8 as i32;
    let mut regions = [(player.addr(), 110), (reg, 110), (player.addr(), 0), (player.addr(), 0)];
    if (0..=3).contains(&n) {
        let start = (0..n as u32).fold(u(reg + 8) as i32, |s, k| s.wrapping_add(read_u8(reg + national_squad_record::RESERVE_LEVEL_CAPACITY + 4 * k) as i32));
        let size = read_u8(reg + national_squad_record::RESERVE_GROUPS + 4 * n as u32) as u32;
        if start >= 0 && size > 0 {
            regions[2] = (read_usize(this + national_teams_fields::RESERVE_POOLS) + 4 * start as u32, 4 * size);
        }
    }
    if !player.national_job().is_null() {
        regions[3] = (player.national_job().addr() + club::SQUAD, 200);
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, player.addr()), || national_teams_remove_player(this, player.addr()));
    SCOREBOARD.record(igual, || format!("national_teams_remove_player(level {}) {:x?} x {:x?}", n, mo, mr));
}

/// Comparer for `national_teams_remove_duplicate_squad_entries`.
pub(crate) unsafe extern "stdcall" fn compare_national_teams_remove_duplicate_squad_entries(nation: u32) {
    let o = original_fn::<unsafe extern "stdcall" fn(u32)>(IDX_NATIONAL_TEAMS_REMOVE_DUPLICATE_SQUAD_ENTRIES as u32);
    if nation == 0 {
        return o(nation);
    }
    let [a, b] = national_squad_slots(nation);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(a as usize as u32, 200), (b as usize as u32, 200)], || o(nation), || national_teams_remove_duplicate_squad_entries(nation));
    SCOREBOARD.record(igual, || format!("national_teams_remove_duplicate_squad_entries {:x?} x {:x?}", mo, mr));
}

/// Comparer for `national_team_level`.
pub(crate) unsafe extern "stdcall" fn compare_national_team_level(j: u32, rep: *const i16, base: u8) -> u8 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32, *const i16, u8) -> u8>(IDX_NATIONAL_TEAM_LEVEL as u32)(j, rep, base);
    let n = national_team_level(j, rep, base);
    SCOREBOARD.record(r == n, || format!("national_team_level({:#x}, {}, {}) original={} rust={}", j, *rep, base, r, n));
    r
}

/// Comparer for `national_teams_daily_update` (comparison mode: see the header of motor.rs): the original routine calls
/// up players (`0x76bab0`: news, squads), reschedules matches (`0x7777e0`), allocates the table (`0x7775c0`) and frees
/// items (`0x68d1f0`), so it cannot run twice.
///
/// Only it runs, checking the plan of what the routine itself writes: no item for today is left in the list at `+0`.
pub(crate) unsafe extern "thiscall" fn compare_national_teams_daily_update(this: u32, today: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_NATIONAL_TEAMS_DAILY_UPDATE as u32);
    let day = read_i16(today);
    let before = count_items_on_day(this, day);
    o(this, today);
    let sobra = count_items_on_day(this, day);
    SCOREBOARD.record(sobra == 0, || format!("national_teams_daily_update(day {}) items of the day before {} after {}", day, before, sobra));
}

/// Comparer for `national_team_ages`.
pub(crate) unsafe extern "stdcall" fn compare_national_team_ages(comp: u32, kind: i8, minimum: *mut u8, maxima: *mut u8) {
    let o = original_fn::<unsafe extern "stdcall" fn(u32, i8, *mut u8, *mut u8)>(IDX_NATIONAL_TEAM_AGES as u32);
    let reg = if minimum.is_null() || maxima.is_null() { vec![] } else { vec![(minimum as u32, 1), (maxima as u32, 1)] };
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(comp, kind, minimum, maxima), || national_team_ages(comp, kind, minimum, maxima));
    SCOREBOARD.record(igual, || format!("national_team_ages({:#x}, {}) {:x?} x {:x?}", comp, kind, mo, mr));
}

/// Comparer for `record_club_call_ups`.
///
/// Side by side on the team's squad (50 slots) and, for each club of the squad that counts, on the record (6 bytes) and
/// on the whole entries vector (capacity × 9).
///
/// When some vector may grow (`exe::crt_realloc` releases the old one; it cannot run twice): only the original routine, then
/// checking the squad sorted by club (the same qsort on a copy, done beforehand).
pub(crate) unsafe extern "thiscall" fn compare_record_club_call_ups(this: u32, team: u32, b: u32, p: u32) {
    let team = Club(team);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_RECORD_CLUB_CALL_UPS as u32);
    if p != 0 && callup_array_full(this, team) {
        let qsort: unsafe extern "C" fn(u32, u32, u32, u32) = core::mem::transmute(FN_CRT_QSORT as usize);
        let mut expected: Vec<u32> = (0..0x32u32).map(|i| team.squad(i) as u32).collect();
        // the CRT’s own qsort (the order of equals is its own), outside the original’s trace
        crate::rng::pause_trace(|| qsort(expected.as_mut_ptr() as u32, 0x32, 4, 0x778ef0));
        o(this, team.addr(), b, p);
        let got: Vec<u32> = (0..0x32u32).map(|i| team.squad(i) as u32).collect();
        SCOREBOARD.record(got == expected, || format!("record_club_call_ups({:x}) squad original={:x?} expected={:x?}", team.addr(), got, expected));
        return;
    }
    let mut reg = vec![(team.addr() + club::SQUAD, 0xc8)];
    let mut vistos = Vec::new();
    for i in 0..0x32u32 {
        let s = Staff(team.squad(i));
        if s.is_null() || read_usize(s.addr()) as i32 >= read_usize(G_STAFF_COUNT) as i32 {
            continue;
        }
        let c = s.club_job();
        if c.is_null() || vistos.contains(&c) {
            continue;
        }
        vistos.push(c);
        if let Some(rec) = club_callup_record(this, c) {
            reg.push((rec, 6));
            let cap = read_i8(rec + 4);
            if read_usize(rec) != 0 && cap > 0 {
                reg.push((read_usize(rec), 9 * cap as u32));
            }
        }
    }
    let fix = core::cell::Cell::new(false);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, team.addr(), b, p),
        || fix.set(crate::comparison::with_fix_check(|| record_club_call_ups(this, team.addr(), b, p)).1));
    // the approved fix 0x7772f7 (the last club's call-ups recorded) is not a divergence
    SCOREBOARD.record(igual || fix.get(), || format!("record_club_call_ups({:x}, b {}, match {:x}) {:x?} x {:x?}", team.addr(), b, p, mo, mr));
}

/// Comparer for `set_person_44`.
pub(crate) unsafe extern "thiscall" fn compare_set_person_44(this: u32, person: u32, k: i8) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, i8)>(IDX_SET_PERSON_44 as u32);
    let reg = [(person_block(this, person, k) + national_squad_record::SQUAD_SELECTED, 1)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, person, k), || set_person_44(this, person, k));
    SCOREBOARD.record(igual, || format!("set_person_44 original={:x?} rust={:x?}", mo, mr));
}

/// Comparer for `class_by_national_side`.
pub(crate) unsafe extern "stdcall" fn compare_class_by_national_side(person: u32) -> u8 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32) -> u8>(IDX_CLASS_BY_NATIONAL_SIDE as u32)(person);
    let v = class_by_national_side(person);
    SCOREBOARD.record(r == v, || format!("class_by_national_side({:#x}) original={} rust={}", person, r, v));
    r
}

/// Comparer for `national_or_special`.
pub(crate) unsafe extern "stdcall" fn compare_national_or_special(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32) -> u32>(IDX_NATIONAL_OR_SPECIAL as u32)(club);
    let v = national_or_special(club);
    SCOREBOARD.record(r == v, || format!("national_or_special({:#x}) original={} rust={}", club, r, v));
    r
}

/// Comparer for `dislikes_national_side`.
pub(crate) unsafe extern "stdcall" fn compare_dislikes_national_side(person: u32) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32) -> u32>(IDX_DISLIKES_NATIONAL_SIDE as u32)(person);
    let v = dislikes_national_side(person);
    SCOREBOARD.record(r == v, || format!("dislikes_national_side({:#x}) original={} rust={}", person, r, v));
    r
}

/// Comparer for `copy_date_and_mark`.
pub(crate) unsafe extern "thiscall" fn compare_copy_date_and_mark(this: u32, source: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_COPY_DATE_AND_MARK as u32);
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, 9)], || o(this, source), || copy_date_and_mark(this, source));
    SCOREBOARD.record(igual && r == v, || format!("copy_date_and_mark original={:#x} {:x?} rust={:#x} {:x?}", r, mo, v, mr));
    r
}
