use super::*;

// The comparers of the routines in ../comp/leagues/bra_nat_third.rs.

/// Comparer for `bra_nat_third_create_final_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_create_final_stage(this: u32) {
    let this = League(this);
    let (a, b) = (stage_leader(this, 8), stage_leader(this, 9));
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_NAT_THIRD_CREATE_FINAL_STAGE as u32)(this.addr());
    let stage = Cup(read_usize(this.stages() + 0x28));
    let same = !stage.is_null() && {
        let l = stage.team_table();
        let (x, y) = (read_usize(l), read_usize(l + 6));
        stage.team_count() == 2 && this.current_stage() == 10 && ((x, y) == (a, b) || (x, y) == (b, a))
    };
    SCOREBOARD.record(same, || format!("bra_nat_third_create_final_stage({:#x}) champions={:#x},{:#x} stage={:#x}", this.addr(), a, b, stage.addr()));
}

/// Comparer for `bra_nat_third_start_new_season`.
///
/// Only the original runs (simplification: it frees tables and stages, allocates the new ones, draws fixtures,
/// officials and groups; it cannot run twice), checking what only it guarantees: the year + 1, the seven groups in
/// slots 0 to 6 and the list of 56 zeroed.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_start_new_season(this: u32) -> u32 {
    let this = League(this);
    let before = this.year();
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_THIRD_START_NEW_SEASON as u32)(this.addr());
    let after = this.year();
    let same = after == before.wrapping_add(1) && read_usize(this.addr() + bra_nat_third::CLUB_LIST) == 0 && (0..7).all(|g| read_usize(this.stages() + 4 * g) != 0);
    SCOREBOARD.record(same, || format!("bra_nat_third_start_new_season({:#x}) year before={} after={} +0xee={:#x}", this.addr(), before, after, read_usize(this.addr() + bra_nat_third::CLUB_LIST)));
    r
}

/// Comparer for `bra_nat_third_set_predicted_positions`.
///
/// The predicted positions comparer: only the original routine runs (`set_club_final_position` adds the record of a club that has none;
/// it cannot run twice), with the plan made beforehand: the list of the 56 sorted by the same qsort on a copy.
///
/// Afterwards, the league's list in the same order and the position (+0x72 of the record found by `exe::comp_stats_find_club_entry`) of each
/// club.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_set_predicted_positions(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_NAT_THIRD_SET_PREDICTED_POSITIONS as u32);
    if read_usize(this + 8) == 0 || read_usize(this + bra_nat_third::CLUB_LIST) == 0 {
        return o(this);
    }
    let mut v = [0u32; 0x38];
    for (k, c) in v.iter_mut().enumerate() {
        *c = read_usize(read_usize(this + bra_nat_third::CLUB_LIST) + ((4 * k) as u32));
    }
    exe::crt_qsort((v.as_mut_ptr()) as u32, 0x38, 4, 0x4b07d0);
    o(this);
    let wrong = (0..0x38).find(|&k| {
        let e = CompStatsClub(if v[k] != 0 { exe::comp_stats_find_club_entry(read_usize(this + 8), v[k]) } else { 0 });
        read_usize(read_usize(this + bra_nat_third::CLUB_LIST) + ((4 * k) as u32)) != v[k] || e.is_null() || e.final_position() != place_for_index(k as u32)
    });
    SCOREBOARD.record(wrong.is_none(), || format!("bra_nat_third_set_predicted_positions({:#x}): a slot {:?} not bate", this, wrong));
}

/// Comparer for `bra_nat_third_create_group_stage` (comparison mode: see the header of motor.rs): the comparer of one
/// group; only the original routine runs (it allocates the vector, the round table and the stage), with the plan made
/// beforehand.
///
/// The plan: the seven clubs of slots 7(g + 1).. of the list of 56. Afterwards: the stage in slot g with `+0x3e` = 7,
/// the seven in its table (as a set) and `+0x30` = g.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_create_group_stage(this: u32, g: u32) {
    let this = League(this);
    let k = g as u8 as i8 as i32;
    let mut plan = [0u32; 7];
    for (j, c) in plan.iter_mut().enumerate() {
        *c = read_usize(read_usize(this.addr() + bra_nat_third::CLUB_LIST) + 4 * (7 * (k + 1) as u32 + (j as u32)));
    }
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_BRA_NAT_THIRD_CREATE_GROUP_STAGE as u32)(this.addr(), g);
    let stage = League(read_usize(this.stages() + 4 * k as u32));
    let same = !stage.is_null() && stage.club_count() == 7 && this.current_stage() as i32 == k && {
        let mut in_it = [0u32; 7];
        for (j, c) in in_it.iter_mut().enumerate() {
            *c = read_usize(stage.table() + ((j * (league_table_row::SIZE as usize)) as u32));
        }
        let mut a = plan;
        a.sort_unstable();
        in_it.sort_unstable();
        a == in_it
    };
    SCOREBOARD.record(same, || format!("bra_nat_third_create_group_stage({:#x}, {}) stage={:#x} plan={:x?}", this.addr(), k, stage.addr(), plan));
}

/// Comparer for `create_second_round_stage`.
///
/// The second-round comparer: only the original routine runs (it allocates the list, the table and the stage and draws
/// the round), with the plan made beforehand by the same selection on a copy of the records.
///
/// The stage in slot 7 exists, with +0x3e = 16 and the sixteen in slot order in its list (+0xa7, 6 bytes), and +0x30 =
/// 7.
pub(crate) unsafe extern "thiscall" fn compare_create_second_round_stage(this: u32) {
    let this = League(this);
    let mut r = [(0u32, 0i16); 16];
    for (k, g) in (-1i32..7).enumerate() {
        let t = LeagueTableRow(read_usize(if g == -1 { this.addr() } else { read_usize(this.stages() + 4 * g as u32) } + league::TABLE));
        r[2 * k] = (read_usize(t.addr()), t.points());
        r[2 * k + 1] = (read_usize(t.addr() + 0x3b), read_i16(t.addr() + 0x54));
    }
    let mut plan = [0u32; 16];
    for k in 0..16 {
        let mut best: Option<u32> = None;
        for (i, e) in r.iter().enumerate() {
            if best.map_or(true, |m| e.1 > r[m as usize].1) && e.0 != 0 {
                best = Some(i as u32);
            }
        }
        if let Some(m) = best {
            plan[SECOND_ROUND_SEEDS[k] as u32 as usize] = r[m as usize].0;
            r[m as usize].0 = 0;
        }
    }
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_CREATE_SECOND_ROUND_STAGE as u32)(this.addr());
    let stage = Cup(read_usize(this.stages() + 0x1c));
    let same = !stage.is_null() && stage.team_count() == 0x10 && this.current_stage() == 7 && {
        let mut in_it = [0u32; 16];
        for (j, c) in in_it.iter_mut().enumerate() {
            *c = read_usize(stage.team_table() + ((6 * j) as u32));
        }
        let (mut a, mut b) = (plan, in_it);
        a.sort_unstable();
        b.sort_unstable();
        a == b
    };
    SCOREBOARD.record(same, || format!("create_second_round_stage({:#x}) stage={:#x} plan={:x?}", this.addr(), stage.addr(), plan));
}

/// Comparer for `create_third_round_groups`.
pub(crate) unsafe extern "thiscall" fn compare_create_third_round_groups(this: u32) {
    let this = League(this);
    let second = Cup(read_usize(this.stages() + 0x1c));
    let mut plan = [0u32; 8];
    let mut n = 0u32;
    let mut i = 0i32;
    while i < second.team_count() as i32 && n < 8 {
        let e = second.team_table() + 6 * i as u32;
        if read_u8(e + 5) == 1 {
            plan[n as usize] = read_usize(e);
            n += 1;
        }
        i += 1;
    }
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_CREATE_THIRD_ROUND_GROUPS as u32)(this.addr());
    let (a, b) = (read_usize(this.stages() + 0x20), read_usize(this.stages() + 0x24));
    let same = a != 0 && b != 0 && read_i16(a + league::CLUB_COUNT) == 4 && read_i16(b + league::CLUB_COUNT) == 4 && this.current_stage() == 9 && {
        let mut in_it = [0u32; 8];
        for j in 0..4 {
            in_it[j] = read_usize(read_usize(a + league::TABLE) + ((j * (league_table_row::SIZE as usize)) as u32));
            in_it[4 + j] = read_usize(read_usize(b + league::TABLE) + ((j * (league_table_row::SIZE as usize)) as u32));
        }
        let mut p = plan;
        p.sort_unstable();
        in_it.sort_unstable();
        p == in_it
    };
    SCOREBOARD.record(same, || format!("create_third_round_groups({:#x}) n={} plan={:x?}", this.addr(), n, plan));
}

/// Comparer for `bra_nat_third_create_table` (the Série C; comparison mode: see the header of motor.rs).
///
/// The original frees, allocates and draws: only it runs. The plan, made beforehand: the clubs whose division is
/// [this+4], in database order, up to 56. Afterwards: return value 1, +0x3e = 7, the list (+0xee) with the plan's clubs
/// in some order (the random draw) and table rows 0..6 with the first 7 of the list.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_create_table(this: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_THIRD_CREATE_TABLE as u32);
    let mut plan = Vec::new();
    let mut i: i32 = 0;
    while i < read_usize(G_CLUB_COUNT) as i32 && plan.len() < 0x38 {
        let club = Club(read_usize(G_CLUB_TABLE) + (i as u32) * club::SIZE);
        if club.division() == this.competition() {
            plan.push(club.addr());
        }
        i += 1;
    }
    let r = o(this.addr());
    let (lista, t) = (read_usize(this.addr() + bra_nat_third::CLUB_LIST), this.table());
    let mut same = r == 1 && this.club_count() == 7 && lista != 0 && t != 0 && plan.len() >= 7;
    let mut drawn: Vec<u32> = Vec::new();
    if same {
        drawn = (0..plan.len()).map(|k| read_usize(lista + ((k * 4) as u32))).collect();
        let rows_ok = (0..7u32).all(|j| read_usize(t + j * 0x3b) == drawn[j as usize]);
        let (mut a, mut b) = (drawn.clone(), plan.clone());
        a.sort_unstable();
        b.sort_unstable();
        same = rows_ok && a == b;
    }
    SCOREBOARD.record(same, || format!("bra_nat_third_create_table({:#x}) original={} plan={:x?} list={:x?}", this.addr(), r, plan, drawn));
    r
}

/// Comparer for `bra_nat_third_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_set_up_rules(this: u32) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_THIRD_SET_UP_RULES as u32)(this), || {
        set_serie_c_rules(this);
        1
    });
    SCOREBOARD.record(igual && r == n, || format!("bra_nat_third_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}

/// Comparer for `bra_nat_third_update_staff_records_for_status`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_update_staff_records_for_status(this: u32, club: u32, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let (n, l, dest) = serie_c_staff_records(League(this), club, status, stage, false);
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_BRA_NAT_THIRD_UPDATE_STAFF_RECORDS_FOR_STATUS as u32)(this, club, status, stage, a4, a5, a6);
    let written = if l == 0 { dest } else { read_u8(l + league_table_row::STATUS) };
    SCOREBOARD.record(r == n && written == dest, || format!("bra_nat_third_update_staff_records_for_status({:x}, {:x}, {}, {}) original={} rust={} target {} x {}", this, club, status as u8 as i8, stage as u8 as i8, r as i32, n as i32, written as i8, dest as i8));
    r
}

/// Comparador: como o do Mineiro.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_set_club_progress(this: u32, club: u32, stage: u32, a: u32, b: u32, c: u32) -> u32 {
    let e = CompStatsClub(bra_reg_minas_gerais_comp_stats_club_entry(this, club));
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[((e.addr() + comp_stats_club::CURRENT_POSITION) as usize as u32, 3)], || original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_BRA_NAT_THIRD_SET_CLUB_PROGRESS as u32)(this, club, stage, a, b, c), || bra_nat_third_set_club_progress(this, club, stage, a, b, c));
    SCOREBOARD.record(igual && r == n, || format!("bra_nat_third_set_club_progress({:x}, {:x}, {}, {}, {}, {}) original={:x} rust={:x} {:?} {:?}", this, club, stage as u8 as i8, a as u8, b as u8, c as u8, r, n, mo, mr));
    r
}
