use super::*;

// The comparers of the routines in ../comp/squad_manager.rs.

/// Comparer for `process_euro_registration`.
pub(crate) unsafe extern "thiscall" fn compare_process_euro_registration(this: u32, step: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_PROCESS_EURO_REGISTRATION as u32);
    let mut has_human = false;
    for &chave in EUROPEAN_REGISTRATION_CUPS.iter() {
        let id = read_u32(chave);
        let comp = read_u32(read_u32(G_COMP_OBJECT_TABLE) as u32 + 4 * id as u32) as u32;
        if comp != 0 {
            for_each_comp_club(comp, step, |c| {
                if c != 0 && read_u32(c + club::CONTINENTAL_COMP_ID) == id && exe::news_club_has_human_manager(read_u32(G_NEWS) as u32, c) != 0 {
                    has_human = true;
                }
            });
        }
    }
    if has_human {
        return o(this, step);
    }
    let n = (read_u32(G_STAFF_COUNT) as i32).max(0) as u32;
    let reg = [(this, 2u32), (read_u32(G_STAFF_TABLE) as u32, n * staff::SIZE), (G_CONTRACT_LOOKUP_RESULT, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, step), || process_euro_registration(this, step));
    SCOREBOARD.record(igual, || {
        let base = read_u32(G_STAFF_TABLE) as u32;
        let d: Vec<String> = mo.0.iter().zip(mr.0.iter()).flat_map(|(a, b)| {
            let a0 = a.0;
            a.1.iter().zip(b.1.iter()).enumerate().filter(|(_, (x, y))| x != y).map(move |(i, (x, y))| (a0 + (i as u32), *x, *y))
        }).take(12).map(|(e, x, y)| if e >= ((base as usize) as u32) && e < (((base + n * staff::SIZE) as usize) as u32) { format!("person {} +{:x}: {}/{}", (e - ((base as usize) as u32)) / 0x6e, (e - ((base as usize) as u32)) % 0x6e, x, y) } else { format!("{:x}: {}/{}", e, x, y) }).collect();
        format!("process_euro_registration(step {}): {}", step as u8, d.join(", "))
    });
}

/// Comparer for `get_squad_number`.
pub(crate) unsafe extern "thiscall" fn compare_get_squad_number(this: u32, p: u32, c: u32) -> i8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> i8>(IDX_GET_SQUAD_NUMBER as u32);
    let r = o(this, p, c);
    let n = get_squad_number(this, p, c);
    SCOREBOARD.record(r == n, || format!("get_squad_number(person {:x}, club {:x}): original {} rust {}", p, c, r, n));
    r
}

/// Comparer for `club_uses_squad_numbers`.
pub(crate) unsafe extern "thiscall" fn compare_club_uses_squad_numbers(this: u32, c: u32, other: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CLUB_USES_SQUAD_NUMBERS as u32);
    if c == 0 {
        return o(this, c, other);
    }
    let r = o(this, c, other);
    let n = club_uses_squad_numbers(this, c, other);
    SCOREBOARD.record(r == n, || format!("club_uses_squad_numbers(club {:x}, other {:x}): original {} rust {}", c, other, r, n));
    r
}

/// Comparer for `set_squad_number`.
pub(crate) unsafe extern "thiscall" fn compare_set_squad_number(this: u32, p: u32, c: u32, n: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_SET_SQUAD_NUMBER as u32);
    if p == 0 || c == 0 || !(-50..=50).contains(&(n as u8 as i8)) {
        return o(this, p, c, n);
    }
    let mut reg = Vec::new();
    for k in [exe::contract_manager_get_contract(read_u32(G_CONTRACT_MANAGER) as u32, p), exe::contract_manager_get_loan_contract(read_u32(G_CONTRACT_MANAGER) as u32, p)] {
        if k != 0 {
            reg.push((k + contract::SQUAD_NUMBER, 1));
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, p, c, n), || set_squad_number(this, p, c, n));
    SCOREBOARD.record(igual, || format!("set_squad_number(person {:x}, club {:x}, {}): original {:?} rust {:?}", p, c, n as u8 as i8, mo.0, mr.0));
}

/// Comparer for `allocate_squad_number` (comparison mode: see the header of motor.rs): side by side on `+0x3a` of the
/// person's two contracts (the only one the routine numbers) and on the box mark.
///
/// When no position on the player sheet is good, the original routine reads the 4-byte list of preferred numbers with
/// no value on the stack (left over from the caller): the copy uses the empty list (a value the game produces when the
/// leftover is 0xff) and the comparer leaves only the original routine.
pub(crate) unsafe extern "thiscall" fn compare_allocate_squad_number(this: u32, c: u32, p: u32) {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ALLOCATE_SQUAD_NUMBER as u32);
    if p.is_null() || (p.player().addr() as u32) == 0 || preferred_squad_numbers((p.player().addr() as u32) as u32).is_none() {
        return o(this, c, p.addr());
    }
    let reg = squad_number_regions(&[p.addr()]);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, c, p.addr()), || allocate_squad_number(this, c, p.addr()));
    SCOREBOARD.record(igual, || format!("allocate_squad_number(club {:x}, person {:x}): original {:?} rust {:?}", c, p.addr(), mo.0, mr.0));
}

/// Comparer for `assign_club_squad_numbers`.
pub(crate) unsafe extern "thiscall" fn compare_assign_club_squad_numbers(this: u32, c: u32, keep: u32) {
    let c = Club(c);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_ASSIGN_CLUB_SQUAD_NUMBERS as u32);
    let mut ps: Vec<u32> = (0..50).map(|k| (c.squad(k) as u32) as u32).collect();
    let l = Club(exe::club_get_linked_b_team(c, (0) as *mut u32, 1));
    if !l.is_null() {
        ps.extend((0..50).map(|k| (l.squad(k) as u32) as u32));
    }
    let reg = squad_number_regions(&ps);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, c.addr(), keep), || assign_club_squad_numbers(this, c.addr(), keep));
    SCOREBOARD.record(igual, || {
        let d: Vec<String> = mo.0.iter().zip(mr.0.iter()).filter(|(a, b)| a.1 != b.1).take(12).map(|(a, b)| format!("{:x}: {:?}/{:?}", a.0, a.1, b.1)).collect();
        format!("assign_club_squad_numbers(club {:x}, keep {}): {}", c.addr(), keep, d.join(", "))
    });
}

/// Comparer for `init_new_game`.
pub(crate) unsafe extern "thiscall" fn compare_init_new_game(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_INIT_NEW_GAME as u32);
    let mut plan = Vec::new();
    for_each_numbered_league(|c| plan.push(c));
    SQUAD_NUMBERS_PLAN = Some(Vec::new());
    o(this);
    let done = SQUAD_NUMBERS_PLAN.take().unwrap_or_default();
    let cleared = read_u16(this) == 0;
    SCOREBOARD.record(done == plan && cleared, || format!("init_new_game: plan {:x?} original {:x?} year cleared {}", plan, done, cleared));
}

/// Comparer for `assign_league_squad_numbers`.
///
/// Side by side: +0x3a of the contracts (the club one and the loan one) of everyone in the squad of each league club
/// and of the linked club, and the error box mark. If some club has a human manager without `automatico` (the request
/// news item cannot run twice), only the original runs. The club list comes from the same method +0x58 (freed
/// afterwards).
pub(crate) unsafe extern "thiscall" fn compare_assign_league_squad_numbers(this: u32, league: u32, initial: u32, automatico: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_ASSIGN_LEAGUE_SQUAD_NUMBERS as u32);
    if let Some(v) = (*core::ptr::addr_of_mut!(SQUAD_NUMBERS_PLAN)).as_mut() {
        v.push(league);
    }
    let clubs: unsafe extern "thiscall" fn(u32, *mut u32, u32) -> u16 = core::mem::transmute((read_u32(read_u32(league) as u32 + 0x58) as u32) as usize);
    let mut list = 0u32;
    let n = clubs(league, &mut list, 0) as i16 as i32;
    let cs: Vec<u32> = (0..n.max(0) as u32).map(|i| read_u32(list + 4 * i) as u32).collect();
    if list != 0 {
        exe::crt_free(list);
    }
    if automatico == 0 && cs.iter().any(|&c| exe::news_club_has_human_manager(read_u32(G_NEWS) as u32, c) != 0) {
        return o(this, league, initial, automatico);
    }
    let mut reg = vec![(0xb67a34u32, 4u32)];
    for &c in &cs {
        let l = exe::club_get_linked_b_team(c, (0) as *mut u32, 1);
        for q in [c, l] {
            if q == 0 {
                continue;
            }
            for k in 0..50 {
                let p = read_u32(q + club::SQUAD + 4 * k) as u32;
                if p == 0 {
                    continue;
                }
                for ct in [exe::contract_manager_get_contract(read_u32(G_CONTRACT_MANAGER) as u32, p), exe::contract_manager_get_loan_contract(read_u32(G_CONTRACT_MANAGER) as u32, p)] {
                    if ct != 0 && !reg.contains(&(ct + contract::SQUAD_NUMBER, 1)) {
                        reg.push((ct + contract::SQUAD_NUMBER, 1));
                    }
                }
            }
        }
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, league, initial, automatico), || assign_league_squad_numbers(this, league, initial, automatico));
    SCOREBOARD.record(igual, || {
        let d: Vec<String> = mo.0.iter().zip(mr.0.iter()).filter(|(a, b)| a.1 != b.1).take(12).map(|(a, b)| format!("{:x}: {:?}/{:?}", a.0, a.1, b.1)).collect();
        format!("assign_league_squad_numbers(league {:x}, {} {}): {}", league, initial, automatico, d.join(", "))
    });
}

/// Comparer for `select_euro_registered_players`.
pub(crate) unsafe extern "thiscall" fn compare_select_euro_registered_players(this: u32, c: u32, step: u32, mark: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u8>(IDX_SELECT_EURO_REGISTERED_PLAYERS as u32);
    let mut sq = [0u32; 50];
    exe::database_collect_club_squad(c, sq.as_mut_ptr(), 0);
    let mut reg = vec![(G_CONTRACT_LOOKUP_RESULT, 4u32)];
    for &p in sq.iter() {
        if p != 0 && !reg.contains(&(p + staff::SQUAD_SELECTED_FOR, 1)) {
            reg.push((p + staff::SQUAD_SELECTED_FOR, 1));
        }
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, c, step, mark), || select_euro_registered_players(this, c, step, mark));
    SCOREBOARD.record(igual && r == n, || {
        let d: Vec<String> = mo.0.iter().zip(mr.0.iter()).filter(|(a, b)| a.1 != b.1).take(12).map(|(a, b)| format!("{:x}: {:?}/{:?}", a.0, a.1, b.1)).collect();
        format!("select_euro_registered_players(club {:x}, step {}, mark {}): original {} rust {} {}", c, step as u8, mark, r, n, d.join(", "))
    });
    r
}

/// Comparer for `squad_manager_save`.
pub(crate) unsafe extern "thiscall" fn compare_squad_manager_save(this: u32, save: u32) -> u32 {
    // simplification: writes to the save container (cannot run twice); the copy is proven by the save proof
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SQUAD_MANAGER_SAVE as u32)(this, save)
}
