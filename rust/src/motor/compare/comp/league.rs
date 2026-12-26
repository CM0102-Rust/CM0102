use super::*;

// The comparers of the routines in ../comp/league.rs.

/// Comparer for `set_club_season_expectations`.
pub(crate) unsafe extern "thiscall" fn compare_set_club_season_expectations(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SET_CLUB_SEASON_EXPECTATIONS as u32)(this)
}

/// Comparer for `relegate_club_to_division`.
pub(crate) unsafe extern "thiscall" fn compare_relegate_club_to_division(this: u32, club: u32, division: u32, x: u32) {
    let club = Club(club);
    let old = club.division().addr();
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_RELEGATE_CLUB_TO_DIVISION as u32)(this, club.addr(), division, x);
    SCOREBOARD.record(club.division().addr() == division && club.last_division().addr() == old, || format!("relegate_club_to_division: +0x57 {:#x} +0x5b {:#x}", club.division().addr(), club.last_division().addr()));
}

/// Comparer for `move_fixtures_for_tv`.
///
/// Comparer of `move_fixtures_for_tv`: only the original routine runs (the matches leave the calendar and come back through `add_fixture`,
/// which allocates, the ratings draw at random and the news items go to the managers).
///
/// The plan, made beforehand: from the date's entry, the league's matches on its day and slice (`collect_comp_fixtures_on_day` into a
/// temporary list) and the valid slots (slice 0..2) before the first empty one; each valid slot takes one match while
/// the list has any (every rating gets past the initial −1), and the slot becomes 0xff: the 0xff slots of the block
/// after the original are min(valid slots, matches).
pub(crate) unsafe extern "thiscall" fn compare_move_fixtures_for_tv(this: u32, data: u32) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_MOVE_FIXTURES_FOR_TV as u32);
    let e = match tv_date_entry(this, data) {
        Some(e) => e,
        None => return o(this.addr(), data),
    };
    let mut block = 0u32;
    let mut validas = 0u32;
    while block < 8 && read_u8(e + block * 7 + league_round_date::TV_SLOT_KIND) != 0xff {
        if (0..=2).contains(&(read_u8(e + block * 7 + league_round_date::TV_SLOT_TIME_SLICE) as i8)) {
            validas += 1;
        }
        block += 1;
    }
    let mut list = [0u8; 0x10];
    let l = list.as_mut_ptr() as u32;
    exe::new_llist(l);
    let n = (exe::fixture_manager_collect_comp_fixtures_on_day(read_usize(G_FIXTURE_MANAGER), read_i16(data + 2) as u16 as u32, read_i16(data) as u16 as u32, read_u8(e + 4) as u32,
        read_usize(this.competition().addr()) as u32, u32::MAX, this.stage_index() as u32, l) as u32) as u32 & 0xffff;
    exe::drop_llist(l);
    o(this.addr(), data);
    let expected = if n == 0 { 0 } else { validas.min(n) };
    let movidas = (0..block).filter(|k| read_u8(e + k * 7 + league_round_date::TV_SLOT_KIND) == 0xff).count();
    SCOREBOARD.record(movidas == (expected as usize), || format!("move_fixtures_for_tv(date {:x}) slots {} valid {} games {}: movidas {} (expected {})",
        data, block, validas, n, movidas, expected));
}

/// Comparer for `send_group_draw_news`.
pub(crate) unsafe extern "thiscall" fn compare_send_group_draw_news(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SEND_GROUP_DRAW_NEWS as u32)(this) // simplification: only the news item
}

/// Comparer for `send_fixture_list_news`.
pub(crate) unsafe extern "thiscall" fn compare_send_fixture_list_news(this: u32, list: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_SEND_FIXTURE_LIST_NEWS as u32)(this, list) // simplification: only the news
}

/// Comparer for `league_update_for_date`.
///
/// The league-day comparer: only the original routine runs (simplification: it calls the methods of each stage and of
/// the league, the news items, the records and the TV matches, which touch the calendar: it does not run twice).
///
/// It checks what the routine guarantees: 0 only with the league stopped or without clubs and, when complete, +0xd1
/// with the date.
pub(crate) unsafe extern "thiscall" fn compare_league_update_for_date(this: u32, data: u32, full: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_LEAGUE_UPDATE_FOR_DATE as u32);
    let parada = this.stopped() != 0 || this.active() == 0;
    let r = o(this.addr(), data, full);
    let ok = if parada { r as u8 == 0 } else { r as u8 == 1 && (full == 0 || same_date(this.addr() + league::LAST_UPDATE_DATE, data)) };
    SCOREBOARD.record(ok, || format!("league_update_for_date(full {}): stopped {} returned {} +0xd1 {:x} date {:x}",
        full, parada, r as u8, this.last_update_date(), read_usize(data)));
    r
}

/// Comparer for `create_fixtures`.
///
/// Only the original runs (simplification: it allocates the grid, draws the club order and puts the matches in the
/// calendar, which allocates: it does not run twice). It checks what the routine guarantees: with the year's own list,
/// that list is freed (+0xea = 0) when it returns 1.
pub(crate) unsafe extern "thiscall" fn compare_create_fixtures(this: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CREATE_FIXTURES as u32);
    let list = this.fixed_fixtures();
    let own = list != 0 && this.year() as i32 == read_i16(list + 2) as u16 as i32;
    let r = o(this.addr());
    let ok = !(own && r == 1) || this.fixed_fixtures() == 0;
    SCOREBOARD.record(ok, || format!("create_fixtures: list own {} returned {} +0xea {:x}", own, r, this.fixed_fixtures()));
    r
}

/// Comparer for `league_promote_and_relegate`.
pub(crate) unsafe extern "thiscall" fn compare_league_promote_and_relegate(ecx: u32, above: u32, below: u32, contracts: u32, aos_pairs: u32, sobem: u32, descem: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32)>(IDX_LEAGUE_PROMOTE_AND_RELEGATE as u32)(ecx, above, below, contracts, aos_pairs, sobem, descem)
}

/// Comparer for `update_positions_and_status` (comparison mode: see the header of motor.rs): the comparer of
/// `0x684cd0`, as a dry run (model RARE_FINANCE_EVENT_DRY_RUN).
///
/// The original routine runs fully first, recording the tape of the announcements (STATUS_ANNOUNCE_TAPE); memory is
/// restored and the copy runs without virtuals `+0x40` and `+0x68` and without the clauses (which send news, write
/// records and make random morale draws), putting back from the tape what each announcement's `+0x44` wrote into the
/// table.
///
/// Both start from the same state of the table, of `+0xa7` and of the European places of the table's clubs, which must
/// come out equal; at the end the original's state is kept. Without rows or with `+0xdd`: only the original routine.
pub(crate) unsafe extern "thiscall" fn compare_update_positions_and_status(this: u32) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_UPDATE_POSITIONS_AND_STATUS as u32);
    if this.complete() != 0 || this.club_count() <= 0 || this.table() == 0 {
        return o(this.addr());
    }
    let regions = table_status_regions(this);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    *core::ptr::addr_of_mut!(STATUS_ANNOUNCE_TAPE) = Vec::new();
    STATUS_ANNOUNCE_TAPE_POS.store(0, Relaxed);
    *core::ptr::addr_of_mut!(STATUS_ANNOUNCE_RECORD) = Some(regions.clone());
    o(this.addr());
    *core::ptr::addr_of_mut!(STATUS_ANNOUNCE_RECORD) = None;
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    POSITIONS_STATUS_DRY_RUN.store(true, Relaxed);
    let (_, fix) = crate::comparison::with_fix_check(|| crate::rng::pause_trace(|| update_positions_and_status(this.addr())));
    POSITIONS_STATUS_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    mo.write_back();
    // the fix 0x68527e (a second team plays the relegation play-off) is not a divergence
    SCOREBOARD.record(mo == mr || fix, || format!("update_positions_and_status({:#x}) original={:x?} rust={:x?}", this.addr(), mo, mr));
}

/// Comparer for `pay_prize_money`.
///
/// With +0xe1 = 3 (the competition's virtual pays on its own) or a zero divisor: only the original routine.
///
/// Otherwise, the dry run: the copy without the prize news item (`send_prize_money_news` allocates) and the original from the same
/// state, on the finance records (0x167 bytes) of all the clubs in the table.
pub(crate) unsafe extern "thiscall" fn compare_pay_prize_money(league: u32) {
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_PAY_PRIZE_MONEY as u32);
    let n = league.club_count();
    let e1 = league.prize_mode();
    if e1 == 3 || sum_of_positions(n) == 0 {
        return o(league.addr()); // simplification: the virtual or the division by zero, original only
    }
    let mut regions: Vec<(u32, u32)> = Vec::new();
    if e1 != 2 {
        for i in 0..n.max(0) as u32 {
            let fin = european_cup_club_finance(read_usize(league.table() + league_table_row::SIZE * i));
            if fin != 0 && !regions.iter().any(|r| r.0 == fin) {
                regions.push((fin, 0x167));
            }
        }
    }
    let before = crate::comparison::MemorySnapshot::read(&regions);
    LEAGUE_PRIZE_MONEY_DRY_RUN.store(true, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| pay_prize_money(league.addr())));
    LEAGUE_PRIZE_MONEY_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    o(league.addr());
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    SCOREBOARD.record(mo == mr, || format!("pay_prize_money({:x}) +0xe1 {} n {} original={:x?} rust={:x?}", league.addr(), e1, n, mo, mr));
}

/// Comparer for `league_update_staff_records_for_status`.
pub(crate) unsafe extern "thiscall" fn compare_league_update_staff_records_for_status(league: u32, club: u32, status: u32, stage: u32, out: u32, a: u32, b: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_LEAGUE_UPDATE_STAFF_RECORDS_FOR_STATUS as u32)(league, club, status, stage, out, a, b)
}

/// Comparer for `announce_team_status`.
pub(crate) unsafe extern "thiscall" fn compare_announce_team_status(league: u32, club: u32, status: u32, stage: u32, a: u32, b: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_ANNOUNCE_TEAM_STATUS as u32);
    let Some(regions) = (*core::ptr::addr_of!(STATUS_ANNOUNCE_RECORD)).clone() else {
        return o(league, club, status, stage, a, b);
    };
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let r = o(league, club, status, stage, a, b);
    let after = crate::comparison::MemorySnapshot::read(&regions);
    let mut bytes = Vec::new();
    for ((base, x), (_, y)) in before.0.iter().zip(after.0.iter()) {
        bytes.extend((0..x.len()).filter(|&k| x[k] != y[k]).map(|k| (base + (k as u32), y[k])));
    }
    (*core::ptr::addr_of_mut!(STATUS_ANNOUNCE_TAPE)).push((club, status as u8, bytes));
    r
}

/// Comparer for `league_add_result`.
///
/// The null match and the stage match (the stage's virtual receives the match and compares on its own): only the
/// original. In the other cases, a dry run: the copy without the stats (`exe::comp_stats_record_match_result` finds or creates records) and the
/// original from the same state: the date at +0xc9, the table rows with the head-to-heads (the regions of `apply_result_to_table`),
/// the match's +0x3d/+0x3e and the return value.
pub(crate) unsafe extern "thiscall" fn compare_league_add_result(league: u32, p: u32, game: u32) -> i32 {
    let p = Fixture(p);
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> i32>(IDX_LEAGUE_ADD_RESULT as u32);
    if p.is_null() || (league.stage_index() == stage_index::MAIN && p.stage_index() != stage_index::MAIN) {
        return o(league.addr(), p.addr(), game); // simplification: the box or the stage, original only
    }
    let n = league.club_count() as u16 as u32;
    let mut regions = vec![(league.addr() + league::LAST_RESULT_DATE, 8)];
    regions.extend(result_update_regions(p, league.table(), n, core::ptr::null_mut(), core::ptr::null_mut()));
    let before = crate::comparison::MemorySnapshot::read(&regions);
    LEAGUE_ADD_RESULT_DRY_RUN.store(true, Relaxed);
    let rr = crate::rng::pause_trace(|| crate::rng::without_counting(|| league_add_result(league.addr(), p.addr(), game)));
    LEAGUE_ADD_RESULT_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    let ro = o(league.addr(), p.addr(), game);
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    SCOREBOARD.record(ro == rr && mo == mr, || format!("league_add_result({:x}, match {:x}) original={} {:x?} rust={} {:x?}", league.addr(), p.addr(), ro, mo, rr, mr));
    ro
}

/// Comparer for `copy_table`.
///
/// It allocates (it cannot run twice), so only the original routine runs, with the full plan checked afterwards: the
/// expected +0xa7 (computed beforehand) and the returned copy equal to the table, row by row (except the pointers of
/// the new vectors), with the head-to-head and form vectors equal to the table's.
pub(crate) unsafe extern "thiscall" fn compare_copy_table(league: u32) -> u32 {
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_COPY_TABLE as u32);
    let table = league.table();
    let n = league.club_count();
    if table == 0 || n <= 0 || n > 0x32 {
        return o(league.addr()); // simplification: nothing to copy or the message box: original only
    }
    let a7 = if league.games_per_club() == -1 { n.wrapping_sub(1).wrapping_mul(league.legs()) } else { league.games_per_club() };
    let c = o(league.addr());
    let mut erros = Vec::new();
    if league.games_per_club() != a7 {
        erros.push(format!("+0xa7 {} expected {}", league.games_per_club(), a7));
    }
    if c != 0 {
        let (h2h, forma) = (read_usize(table + 5) != 0, read_usize(table + 9) != 0);
        let n = n as u32;
        for i in 0..n {
            let (lt, lc) = (table + 0x3b * i, c + 0x3b * i);
            for b in 0..0x3b {
                if (h2h && (5..9).contains(&b)) || (forma && (9..13).contains(&b)) {
                    continue;
                }
                if read_u8(lt + b) != read_u8(lc + b) {
                    erros.push(format!("row {} +{:#x}", i, b));
                    break;
                }
            }
            let equal = |o_: u32, t: u32| {
                let (a, b) = (read_usize(lt + o_), read_usize(lc + o_));
                b != 0 && core::slice::from_raw_parts(a as *const u8, t as usize) == core::slice::from_raw_parts(b as *const u8, t as usize)
            };
            if h2h && n > 1 && !equal(5, 14 * (n - 1)) {
                erros.push(format!("row {} confrontos", i));
            }
            if forma && a7 > 0 && !equal(9, a7 as u32) {
                erros.push(format!("row {} form", i));
            }
        }
    }
    SCOREBOARD.record(c != 0 && erros.is_empty(), || format!("copy_table({:x}) n {} copy {:x}: {}", league.addr(), n, c, erros.join("; ")));
    c
}

/// Comparer for `league_set_predicted_positions`.
///
/// The routine writes and may create records in the stats (it does not run twice): the plan is made first, over a copy
/// of the vector sorted by the core of `comp_util_sort_clubs_by_strength` (keys in a Vec); afterwards, each club's record (the last time it
/// appears) must have the planned position in +0x72.
pub(crate) unsafe extern "thiscall" fn compare_league_set_predicted_positions(league: u32) {
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_LEAGUE_SET_PREDICTED_POSITIONS as u32);
    let n = league.club_count() as i32;
    if league.comp_stats() == 0 || n <= 0 {
        return o(league.addr()); // simplification: the box or nothing to sort, original only
    }
    let mut v: Vec<u32> = (0..n as u32).map(|i| read_usize(league.table() + league_table_row::SIZE * i) as u32).collect();
    let mut k = vec![0i32; n as u32 as usize];
    sort_clubs_by_strength(v.as_mut_ptr(), k.as_mut_ptr(), n);
    o(league.addr());
    let mut erros = Vec::new();
    for (i, &c) in v.iter().enumerate() {
        if c == 0 || v[i + 1..].contains(&c) {
            continue;
        }
        let p = (i as u8).wrapping_add(1);
        let e = CompStatsClub(exe::comp_stats_find_club_entry(league.comp_stats(), c as u32));
        if e.is_null() || e.final_position() != p {
            erros.push(format!("club {:x} expected {} got {}", c, p, if e.is_null() { -1 } else { e.final_position() as i32 }));
        }
    }
    SCOREBOARD.record(erros.is_empty(), || format!("league_set_predicted_positions({:x}) {} clubs: {}", league.addr(), n, erros.join("; ")));
}

/// Comparer for `compare_projection_by_reputation_desc`.
pub(crate) unsafe extern "C" fn compare_compare_projection_by_reputation_desc(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_PROJECTION_BY_REPUTATION_DESC as u32)(a, b);
    let n = compare_projection_by_reputation_desc(a, b);
    SCOREBOARD.record(r == n, || format!("compare_projection_by_reputation_desc({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `compare_projection_by_points_desc`.
pub(crate) unsafe extern "C" fn compare_compare_projection_by_points_desc(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_PROJECTION_BY_POINTS_DESC as u32)(a, b);
    let n = compare_projection_by_points_desc(a, b);
    SCOREBOARD.record(r == n, || format!("compare_projection_by_points_desc({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `update_projected_positions`.
///
/// The projection block is allocated and freed inside (nothing of it remains); the effect is virtual `+0x68`, which
/// writes bytes `+0x73`..`+0x75` of the club's record in the league's Comp_Stats (`+8`, found via `0x4a4850`, which
/// inside `0x4ae300` returns its temporary record): compared side by side on those 3 bytes and on the return value. The
/// two versions that forward to the other competition (`0x48e380`, `0x7ef100`) write outside the region: there only the
/// return value counts.
pub(crate) unsafe extern "thiscall" fn compare_update_projected_positions(this: u32, club: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_UPDATE_PROJECTED_POSITIONS as u32);
    let stats = read_usize(this + 8);
    let reg = CompStatsClub(if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 });
    if reg.is_null() {
        return o(this, club); // simplification: no record to look at, original only
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[((reg.addr() + comp_stats_club::CURRENT_POSITION) as usize as u32, 3)], || o(this, club),
        || update_projected_positions(this, club));
    SCOREBOARD.record(igual && r == n, || format!("update_projected_positions(league {:x}, club {:x}) original={} rust={} {:x?} x {:x?}",
        this, club, r, n, mo, mr));
    r
}

/// Comparer for `init_table_row`.
///
/// The original allocates (history and head-to-heads): only it runs, and the row is checked against the plan made
/// beforehand (the total rounds, the club's status, the fields, the zeroed blocks, the arrays present and, on the last
/// row, each row's opponents).
pub(crate) unsafe extern "thiscall" fn compare_init_table_row(this: u32, i: u32, club: u32, mark: u32, rows: u32) {
    let this = League(this);
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32)>(IDX_INIT_TABLE_ROW as u32);
    let a7 = this.games_per_club();
    let n = this.club_count();
    let a7_expected = if a7 == -1 && n > 0 { (n - 1).wrapping_mul(this.legs()) } else { a7 };
    let status = if !club.is_null() { club.professional_status() } else { 0 };
    let status_expected = if status == 3 { 2 } else { status };
    let table = if rows == 0 { this.table() } else { rows };
    let confrontos = uses_head_to_head_rule(this);
    o(this.addr(), i, club.addr(), mark, rows);
    let idx = i as u8 as i8 as i32;
    let l = LeagueTableRow(table.wrapping_add((idx * TABLE_ROW_SIZE as i32) as u32));
    let mut ok = read_usize(l.addr()) == club.addr() && (l.position() as u8) == i as u8 && l.status() == table_status::UNDECIDED && l.mark() == mark as u8
        && l.best_possible_position() == 1 && l.worst_possible_position() == n as u8 && this.games_per_club() == a7_expected
        && (club.is_null() || club.professional_status() == status_expected)
        && (l.position_history() != 0) == (this.legs() > 0) && (l.h2h_entries() != 0) == confrontos;
    for k in 0..3 {
        let e = l.addr() + league_table_row::PLAYED + 14 * k;
        ok &= (e - 4..e + 10).all(|a| read_u8(a) == 0);
    }
    let last = idx == n as i32 - 1 && l.h2h_entries() != 0;
    if l.h2h_entries() != 0 && !last {
        let p = l.h2h_entries();
        ok &= (0..(n as u32).saturating_sub(1)).all(|k| (p + 14 * k + 4..p + 14 * k + 14).all(|a| read_u8(a) == 0));
    }
    if last {
        for a in 0..n as u32 {
            let p = read_usize(table + a * TABLE_ROW_SIZE + 5);
            let outros = (0..n as u32).filter(|&j| j != a);
            ok &= outros.enumerate().all(|(k, j)| read_usize(p + ((14 * k) as u32)) == read_usize(table + j * TABLE_ROW_SIZE));
        }
    }
    SCOREBOARD.record(ok, || format!("init_table_row(row {}, club {:x}, mark {}) clubs {}, rounds {} (esperava {}), confrontos {} ({:x}), history {:x}",
        idx, club.addr(), mark as u8, n, this.games_per_club(), a7_expected, confrontos, l.h2h_entries(), l.position_history()));
}

/// Comparer for `league_get_club_array`.
pub(crate) unsafe extern "thiscall" fn compare_league_get_club_array(this: u32, out: *mut u32, n: *mut i16) {
    let this = League(this);
    original_fn::<unsafe extern "thiscall" fn(u32, *mut u32, *mut i16)>(IDX_LEAGUE_GET_CLUB_ARRAY as u32)(this.addr(), out, n);
    let p = *out;
    if p == 0 {
        return; // out of memory: the box has already shown
    }
    let count = this.club_count();
    let ok = *n == count && (0..count.max(0) as u32).all(|i| read_usize(p + 4 * i) == read_usize(this.table() + i * TABLE_ROW_SIZE));
    SCOREBOARD.record(ok, || format!("league_get_club_array count {} (table {})", *n, count));
}

/// Comparer for `record_final_positions`.
pub(crate) unsafe extern "thiscall" fn compare_record_final_positions(this: u32) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_RECORD_FINAL_POSITIONS as u32);
    let reg: Vec<(u32, u32)> = (0..this.club_count().max(0) as u32)
        .map(|i| (read_usize(this.table() + i * TABLE_ROW_SIZE) + club::LAST_DIVISION, 5))
        .collect();
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this.addr()), || record_final_positions(this.addr()));
    SCOREBOARD.record(igual, || format!("record_final_positions {:x?} x {:x?}", mo, mr));
}

/// Comparer for `apply_result_to_table`.
pub(crate) unsafe extern "thiscall" fn compare_apply_result_to_table(league: u32, p: u32, table: u32, n: u32, mark: u32, pts_home: *mut i16, pts_away: *mut i16) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, *mut i16, *mut i16)>(IDX_APPLY_RESULT_TO_TABLE as u32);
    let reg = result_update_regions(Fixture(p), table, n, pts_home, pts_away);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(league, p, table, n, mark, pts_home, pts_away),
        || apply_result_to_table(league, p, table, n, mark, pts_home, pts_away));
    SCOREBOARD.record(igual, || format!("apply_result_to_table({:x}, match {:x}, {:x}, n {}, mark {}) {:x?} x {:x?}",
        league, p, table, n as i16, mark, mo, mr));
}

/// Comparer for `league_compare_table_rows_h2h`.
pub(crate) unsafe extern "C" fn compare_league_compare_table_rows_h2h(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_LEAGUE_COMPARE_TABLE_ROWS_H2H as u32)(a, b);
    let n = league_compare_table_rows_h2h(a, b);
    SCOREBOARD.record(r == n, || format!("league_compare_table_rows_h2h({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `league_compare_dates`.
pub(crate) unsafe extern "C" fn compare_league_compare_dates(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_LEAGUE_COMPARE_DATES as u32)(a, b);
    let n = league_compare_dates(a, b);
    SCOREBOARD.record(r == n, || format!("league_compare_dates({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `sort_table`.
pub(crate) unsafe extern "thiscall" fn compare_sort_table(league: u32, rows: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SORT_TABLE as u32);
    let reg = sort_regions(League(league), rows);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(league, rows), || sort_table(league, rows));
    SCOREBOARD.record(igual && r == n, || format!("sort_table({:x}, {:x}) {}/{} {:x?} x {:x?}", league, rows, r, n, mo, mr));
    r
}

/// Comparer for `build_h2h_table`.
pub(crate) unsafe extern "thiscall" fn compare_build_h2h_table(league: u32, rows: u32) {
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_BUILD_H2H_TABLE as u32);
    if rows == 0 {
        return o(league.addr(), rows);
    }
    let reg = [(rows, LEAGUE_TABLE_ROW_SIZE * league.club_count().max(0) as u32)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(league.addr(), rows), || build_h2h_table(league.addr(), rows));
    SCOREBOARD.record(igual, || format!("build_h2h_table({:x}, {:x}) {:x?} x {:x?}", league.addr(), rows, mo, mr));
}

/// Comparer for `free_table`.
pub(crate) unsafe extern "thiscall" fn compare_free_table(league: u32, table: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_FREE_TABLE as u32)(league, table)
}

/// Comparer for `league_check_complete`.
pub(crate) unsafe extern "thiscall" fn compare_league_check_complete(league: u32, stages: u32, warn: u32) -> u8 {
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u8>(IDX_LEAGUE_CHECK_COMPLETE as u32);
    if !is_complete_check_read_only(league, stages) {
        return o(league.addr(), stages, warn); // end of league (records, prizes, stages, notice): original only
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((league.addr() + league::GAMES_PER_CLUB) as usize as u32, 2)], || o(league.addr(), stages, warn), || league_check_complete(league.addr(), stages, warn));
    SCOREBOARD.record(igual && r == n, || format!("league_check_complete({:x}, {}, {}) {}/{} {:x?} x {:x?}", league.addr(), stages, warn, r, n, mo, mr));
    r
}

/// Comparer for `pay_tv_rights`.
pub(crate) unsafe extern "thiscall" fn compare_pay_tv_rights(league: u32, value: i32, filter: u32) {
    let league = League(league);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, u32)>(IDX_PAY_TV_RIGHTS as u32);
    let finances = read_usize(G_FINANCE_TABLE);
    let n = league.club_count().max(0) as u32;
    let clubs: Vec<u32> = (0..n).map(|i| read_usize(league.table() + league_table_row::SIZE * i)).collect();
    if finances == 0 || clubs.contains(&0) {
        return o(league.addr(), value, filter);
    }
    let reg: Vec<(u32, u32)> = clubs.iter().map(|&c| (exe::financetable_get_club_finance(finances, c), 0x167)).collect();
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(league.addr(), value, filter), || pay_tv_money(league, value, filter, false));
    SCOREBOARD.record(igual, || format!("pay_tv_rights({:x}, {}, {:x}) {:x?} x {:x?}", league.addr(), value, filter, mo, mr));
}

/// Comparer for `league_record_season_honours`.
pub(crate) unsafe extern "thiscall" fn compare_league_record_season_honours(league: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_LEAGUE_RECORD_SEASON_HONOURS as u32);
    if free_comp_history_row() == 0 {
        return o(league);
    }
    let mut reg = comp_history_regions();
    let how_many = read_i32(G_CLUB_COUNT).wrapping_sub(read_i32(G_NATION_COUNT)).max(0) as u32;
    reg.push((read_usize(G_CLUB_TABLE), club::SIZE * how_many));
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(league), || league_record_season_honours(league));
    SCOREBOARD.record(igual && r == n, || format!("league_record_season_honours({:x}) {:x}/{:x} {:x?} x {:x?}", league, r, n, mo, mr));
    r
}

/// Comparer for `has_relegation`.
pub(crate) unsafe extern "thiscall" fn compare_has_relegation(league: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_HAS_RELEGATION as u32)(league);
    let n = has_relegation(league);
    SCOREBOARD.record(r == n, || format!("has_relegation original={} rust={}", r, n));
    r
}

/// Comparer for `league_round_set_date`.
pub(crate) unsafe extern "C" fn compare_league_round_set_date(rounds: u32, i: u32, day: u32, month: u32, years: u32, week: u32, code: u32, base: u32, value: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_LEAGUE_ROUND_SET_DATE as u32);
    let r = rounds.wrapping_add((i as i16 as i32 * 0x41) as u32);
    let (a, b, igual, mo, mr) = crate::comparison::side_by_side_light(&[(r as usize as u32, 0x41)], || o(rounds, i, day, month, years, week, code, base, value),
        || league_round_set_date(rounds, i, day, month, years, week, code, base, value));
    SCOREBOARD.record(igual && a == b, || format!("league_round_set_date({}, {}/{} +{}) {:x?} x {:x?}", i as i16, day, month, years, mo, mr));
    a
}

/// Comparer for `get_match_importance`.
pub(crate) unsafe extern "thiscall" fn compare_get_match_importance(league: u32, fixture: u32, side: u32, out: *mut u8) -> u8 {
    // 0x68a4d0 only reads the league and writes to the local and to `saida`: it can run on both sides
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, *mut u8) -> u8>(IDX_GET_MATCH_IMPORTANCE as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(out as u32 as usize as u32, 1)], || o(league, fixture, side, out),
        || get_match_importance(league, fixture, side, out));
    SCOREBOARD.record(igual && r == n, || format!("get_match_importance original={} rust={} {:x?} x {:x?}", r, n, mo, mr));
    r
}

/// Comparer for `league_compare_table_rows`.
pub(crate) unsafe extern "C" fn compare_league_compare_table_rows(a: u32, b: u32) -> i32 {
    // the private comparison of [0xb67a00] (if any) runs on both sides: it only reads the rows
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_LEAGUE_COMPARE_TABLE_ROWS as u32)(a, b);
    let n = league_compare_table_rows(a, b);
    SCOREBOARD.record(r == n, || format!("league_compare_table_rows original={} rust={}", r, n));
    r
}

/// Comparer for `league_build_round_robin_grid`.
pub(crate) unsafe extern "stdcall" fn compare_league_build_round_robin_grid(grid: *const *mut i32, n: i32) -> u32 {
    let o = original_fn::<unsafe extern "stdcall" fn(*const *mut i32, i32) -> u32>(IDX_LEAGUE_BUILD_ROUND_ROBIN_GRID as u32);
    let regions: Vec<(u32, u32)> = (1..=n.max(0)).map(|i| (*grid.offset(i as i32 as isize) as u32 + 4, (n.max(1) as u32 - 1) * 4)).collect();
    let (r, s, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(grid, n), || league_build_round_robin_grid(grid, n));
    SCOREBOARD.record(igual && r == s, || format!("league_build_round_robin_grid({}) {:x?} x {:x?}", n, mo, mr));
    r
}

/// Comparer for `final_day_margin_needed`.
pub(crate) unsafe extern "thiscall" fn compare_final_day_margin_needed(league: u32, row: u32, out: *mut u8) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut u8) -> u8>(IDX_FINAL_DAY_MARGIN_NEEDED as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(out as u32 as usize as u32, 1)], || o(league, row, out),
        || final_day_margin_needed(league, row, out));
    SCOREBOARD.record(igual && r == n, || format!("final_day_margin_needed original={:#x} rust={:#x} {:x?} x {:x?}", r, n, mo, mr));
    r
}

/// Comparer for `league_compare_h2h_rows`.
pub(crate) unsafe extern "C" fn compare_league_compare_h2h_rows(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_LEAGUE_COMPARE_H2H_ROWS as u32)(a, b);
    let n = league_compare_h2h_rows(a, b);
    SCOREBOARD.record(r == n, || format!("league_compare_h2h_rows original={} rust={}", r, n));
    r
}

/// Comparer for `update_head_to_head`.
pub(crate) unsafe extern "thiscall" fn compare_update_head_to_head(league: u32, table: u32, row: i32, opponent: i32, pro: i8, contra: i8) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, i32, i32, i8, i8)>(IDX_UPDATE_HEAD_TO_HEAD as u32);
    if row < 0 || opponent < 0 {
        return o(league, table, row, opponent, pro, contra);
    }
    let e = head_to_head_record(table, row, opponent);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(e as usize as u32, 14)], || o(league, table, row, opponent, pro, contra),
        || update_head_to_head(league, table, row, opponent, pro, contra));
    SCOREBOARD.record(igual, || format!("update_head_to_head({}, {}, {}x{}) {:x?} x {:x?}", row, opponent, pro, contra, mo, mr));
}

/// Comparer for `rotate_round`.
pub(crate) unsafe extern "C" fn compare_rotate_round(pos: i32, step_towards: *mut i8, league: i32, rounds: i16, turnos: i16, n: i16, marks: u8) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(i32, *mut i8, i32, i16, i16, i16, u8) -> i32>(IDX_ROTATE_ROUND as u32);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((step_towards as u32, 1));
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(pos, step_towards, league, rounds, turnos, n, marks), || crate::rng::without_counting(|| rotate_round(pos, step_towards, league, rounds, turnos, n, marks)));
    SCOREBOARD.record(igual && r == v, || format!("rotate_round({}, {}, {}, {}, {}, {:#x}) original={} {:x?} rust={} {:x?}", pos, league, rounds, turnos, n, marks, r, mo, v, mr));
    r
}

/// Comparer for `store_round_match`.
pub(crate) unsafe extern "C" fn compare_store_round_match(base: u32, round: i16, j: i16, a: i16, b: i8, c: i8, value: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32, i16, i16, i16, i8, i8, u32)>(IDX_STORE_ROUND_MATCH as u32);
    let e = base.wrapping_add((round as i32 * 0x41 + j as i32 * 7) as u32);
    let reg = [(e + 5, 7)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(base, round, j, a, b, c, value), || store_round_match(base, round, j, a, b, c, value));
    SCOREBOARD.record(igual, || format!("store_round_match({:#x}, {}, {}, {}, {}, {}, {:#x}) {:x?} x {:x?}", base, round, j, a, b, c, value, mo, mr));
}

/// Comparer for `calc_prize_fund`.
pub(crate) unsafe extern "thiscall" fn compare_calc_prize_fund(league: u32, quota: i32) -> i32 {
    let league = League(league);
    let r = original_fn::<unsafe extern "thiscall" fn(u32, i32) -> i32>(IDX_CALC_PRIZE_FUND as u32)(league.addr(), quota);
    if league.club_count() == 0 {
        return r;
    }
    let n = calc_prize_fund(league.addr(), quota);
    SCOREBOARD.record(r == n, || format!("calc_prize_fund({}) original={} rust={}", quota, r, n));
    r
}

/// Comparer for `league_process_promotion_relegation_chain`.
pub(crate) unsafe extern "thiscall" fn compare_league_process_promotion_relegation_chain(this: u32, aos_pairs: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_LEAGUE_PROCESS_PROMOTION_RELEGATION_CHAIN as u32)(this, aos_pairs)
}

/// Comparer for `move_club_to_division`.
pub(crate) unsafe extern "thiscall" fn compare_move_club_to_division(this: u32, club: u32, division: u32, slot: u32) {
    covered!("move_club_to_division");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_MOVE_CLUB_TO_DIVISION as u32)(this, club, division, slot)
}

/// Comparer for `draw_team_order`.
pub(crate) unsafe extern "thiscall" fn compare_draw_team_order(this: u32, clubs: i32) {
    // simplification: rolls and allocates (does not run twice); the copy is proven by the career (the fixture grid of every league)
    original_fn::<unsafe extern "thiscall" fn(u32, i32)>(IDX_DRAW_TEAM_ORDER as u32)(this, clubs)
}

/// Comparer for `limit_club_division_tier`.
pub(crate) unsafe extern "thiscall" fn compare_limit_club_division_tier(this: u32, value: u32, away: u32, inside: u32, baixar: u32) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32)>(IDX_LIMIT_CLUB_DIVISION_TIER as u32);
    let n = this.club_count();
    let table = this.table();
    let reg: Vec<(u32, u32)> = (0..n.max(0) as u32).map(|i| (read_usize(table + i * 0x3b) + club::PROFESSIONAL_STATUS, 1)).collect();
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this.addr(), value, away, inside, baixar),
        || limit_club_division_tier(this.addr(), value, away, inside, baixar));
    SCOREBOARD.record(igual, || format!("limit_club_division_tier(value {}, away {:x}, inside {:x}, baixar {}) {:x?} x {:x?}",
        value as u8 as i8, away as u8, inside as u8, baixar, mo, mr));
}

/// Comparer for `narrate_qualification`.
pub(crate) unsafe extern "thiscall" fn compare_narrate_qualification(this: u32, side: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_NARRATE_QUALIFICATION as u32);
    if is_recording_top_level() {
        call_recording(FN_CM3_MATCH_ENGINE_POST_PERIOD_END_EVENTS, this, [side, 0, 0, 0, 0], || {
            o(this, side);
            0
        });
        return;
    }
    let (igual, n) = compare_with_commentary(|| o(this, side), |c| comment_standing_with(Engine(this), side, c));
    SCOREBOARD.record(igual, || format!("narrate_qualification({}) {} chamadas", side as u8, n));
}
