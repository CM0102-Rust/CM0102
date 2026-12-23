use super::*;

/// The club's nation (+0x53).
pub(crate) unsafe fn club_nation(club: Club) -> usize {
    club.nation().addr()
}

/// Draws the Champions League first group phase: the 32 clubs sorted by pot, same-nation partners in opposite halves,
/// the draw of the 8 groups pot by pot, the swap of same-nation clubs within a group, the coefficient, the 1,800,000
/// prize and its news, the 8 stages, and the third qualifying round losers into the UEFA Cup. SEH frame only for the
/// stage's `new`: no destructor on the normal path. `EuropeanCup::draw_phase1_groups()`, called from the Champions
/// League's next-stage routine (`european_cup_advance_stage`, stage 0). 1) The list of the 32 (`exe::crt_calloc`(0x20,
/// 9): push 9; push 0x20; add esp, 8 -> cdecl; 9 bytes: +0 the club, +4 the same-nation partner, +8 the half: 1 groups
/// A..D, 2 groups E..H; out of memory, the error box at line 0x4cc): the first 16 of table `.entrant_book()` (6 bytes)
/// and the teams of table `.team_table()` (6 bytes) with +5 = 1 (the third qualifying round winners). Fewer than 32:
/// the error box at line 0x4ee, `.current_stage()` = −1, the list freed and `.run_by_stages()` = 0. 2) The list is
/// sorted by pot (qsort `exe::crt_qsort` with `european_cup_compare_clubs_by_seed`: the club's `club::EURO_SEEDING` and
/// the reputation) and each club without a partner gets the first following club without a partner from the same nation
/// (the two point at each other). 3) The groups (`exe::crt_calloc`(0x20, 4): 8 groups × 4 pots; out of memory, the
/// error box at line 0x515 and the game stops): for each pot of 8 (k = 0..3), 4 slots start free in each half, minus
/// those already marked; 8 times a club of the pot is drawn (`exe::utils_random`(8) + 8k, drawn again while the slot is
/// already taken); without a half, one is drawn (`exe::utils_random`(free A + free B) < free B: the second) and the
/// partner, if it is in the same pot, is put in the other half (with no slot there, it is not marked); the club enters
/// the first group of the half with the pot free. 4) In each half and pot, a club with another club of the same nation
/// in its group swaps places with the same-pot club of the first other group in the half without its nation. 5) Each
/// group: the 4 clubs earn 1 point of the nation coefficient (`exe::uefaseeding_add_nation_points` on `G_UEFA_SEEDING`:
/// push 1; push nation -> thiscall, ret 8), the 1,800,000 prize (`exe::financetable_get_club_finance` on
/// `G_FINANCE_TABLE` push club -> thiscall, ret 4; `exe::finance_add_prize_money` push amount; mov ecx, finances ->
/// thiscall, ret 4) and the prize news (`exe::comp_send_prize_money_news`: push −2; push 0; push 0x449; push −1; push
/// 0; push amount; push club; mov ecx, this -> thiscall, ret 0x1c); the round table from method
/// `comp_vtable::CREATE_SCHEDULE` (push 0; push &id; push &rounds; push g; mov ecx, this -> thiscall, ret 0x10); the
/// stage (`exe::crt_operator_new`(0xee) and the League_Stage constructor `FN_LEAGUE_STAGE_LEAGUE_STAGE`: this, 4, the
/// group, 2, +4, the table, the rounds (word), 3, 1, 8, &{4,1,2,0}, &{2,0,0,0}, the year (word), g, the id (word), 0xf,
/// 2, 0, 8, −1, 0, 2; the original pushes the year with garbage in the high bytes of edx, which the constructor does
/// not read: the copy passes the clean year) into `.stages()`[g] (without a stage, the error box at line 0x5c9 and it
/// returns, without freeing the table or the groups); the round table freed, `.current_stage()` = g and the group news
/// (`exe::league_send_group_draw_news`). 6) The groups are freed; the teams of `.team_table()` with +5 = 2 (the third
/// qualifying round losers) go to the UEFA Cup (`[G_COMP_OBJECT_TABLE + 4 × [KEY_CLUB_COMP_UEFA_CUP]]`; without it, the
/// error box at line 0x5d8): into the last 24 slots of its `.team_table()` (from `.team_count()` − 24), with +4 and +5
/// cleared, into its `.entrant_book()` with status 5 (`.entrant_count()` goes up) and with the club's European
/// competition (`club::CONTINENTAL_COMP_ID`) = `KEY_CLUB_COMP_UEFA_CUP`; then the UEFA Cup's predicted positions (its
/// method `comp_vtable::SET_PREDICTED_POSITIONS`).
/// Original: `EuropeanCup::draw_phase1_groups` (0x585290, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn draw_phase1_groups(this: usize) {
    let this = Cup(this);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, *const u8, *const u8, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let rules: [u8; 4] = [4, 1, 2, 0];
    let rules_b: [u8; 4] = [2, 0, 0, 0];
    let list = exe::crt_calloc(0x20, 9);
    if list == 0 {
        show_error_at(0x9c4900, 0x4cc);
        return;
    }
    let ent = |i: i32| list.wrapping_add((i * 9) as usize);
    let mut n = 0i16;
    for k in 0..16usize {
        let e = ent(n as i32);
        write_usize(e, read_usize(this.entrant_book() + k * 6));
        write_usize(e + 4, 0);
        n += 1;
    }
    let mut k = 0i32;
    while k < this.team_count() as i32 {
        let t = this.team_table() + k as usize * 6;
        if read_u8(t + 5) == 1 {
            let e = ent(n as i32);
            write_usize(e, read_usize(t));
            write_usize(e + 4, 0);
            n += 1;
        }
        k += 1;
    }
    if n < 0x20 {
        show_error_at(0x9c4900, 0x4ee);
        this.set_current_stage(usize::MAX);
        exe::crt_free(list);
        this.set_run_by_stages(0);
        return;
    }
    exe::crt_qsort(list, 0x20, 9, 0x586f60);
    for j in 0..0x20i32 {
        let e = ent(j);
        if read_usize(e + 4) != 0 || j + 1 >= 0x20 {
            continue;
        }
        for i in (j + 1)..0x20 {
            let o = ent(i);
            if read_usize(o + 4) == 0 && club_nation(Club(read_usize(e))) == club_nation(Club(read_usize(o))) {
                covered!("cqg_4 partner from same nation");
                write_usize(e + 4, read_usize(o)); // cqg4: the partner from the same nation
                write_usize(o + 4, read_usize(e));
                break;
            }
        }
    }
    let groups = exe::crt_calloc(0x20, 4);
    if groups == 0 {
        fatal_error_at(0x9c4900, 0x515);
    }
    let slot = |g: i32, pot: i32| groups + ((pot + g * 4) * 4) as usize;
    let mut pot = 0i32;
    let mut base = 0i32;
    while base < 0x20 {
        let (mut livres_b, mut livres_a) = (4i8, 4i8); // [esp+0x12] half 2, [esp+0x13] half 1
        for i in 0..8 {
            match read_u8(ent(base + i) + 8) {
                2 => livres_b -= 1,
                1 => livres_a -= 1,
                _ => {}
            }
        }
        for _ in 0..8 {
            let mut s = exe::utils_random(8).wrapping_add(base); // cqg4: the club drawn from the pot
            while read_usize(ent(s)) == 0 {
                s = exe::utils_random(8).wrapping_add(base);
            }
            covered!("cqg_4 club drawn");
            let e = ent(s);
            if read_u8(e + 8) == 0 {
                covered!("cqg_4 half drawn");
                let b = livres_b as i32;
                if exe::utils_random(livres_a as i32 + b) < b { // cqg4: a metade sorteada
                    write_u8(e + 8, 2);
                    livres_b -= 1;
                } else {
                    write_u8(e + 8, 1);
                    livres_a -= 1;
                }
                let par = read_usize(e + 4);
                if par != 0 {
                    if let Some(i) = (0..0x20).find(|&i| read_usize(ent(i)) == par) {
                        let same_pot = i / 8 == s / 8;
                        let mark = if same_pot {
                            let m = read_u8(e + 8);
                            if (m == 2 && livres_a == 0) || (m == 1 && livres_b == 0) {
                                false
                            } else {
                                if m == 2 {
                                    livres_a -= 1;
                                } else {
                                    livres_b -= 1;
                                }
                                true
                            }
                        } else {
                            true
                        };
                        if mark {
                            write_u8(ent(i) + 8, if read_u8(e + 8) != 2 { 2 } else { 1 });
                        }
                    }
                }
            }
            let start: i32 = if read_u8(e + 8) == 1 { 0 } else { 4 };
            for g in start..start + 4 {
                if read_usize(slot(g, pot)) == 0 {
                    write_usize(slot(g, pot), read_usize(e));
                    write_usize(e, 0);
                    break;
                }
            }
            // fix (DEFEITOS_DO_ORIGINAL 0x585650..0x585693, approved): a same-nation partner was sent to the other half
            // without checking its room; with five such clubs in a pot the half filled up and the last club got no
            // group ("Database.cpp 13126"). Only in that case, the club takes the other half's free slot
            if read_usize(e) != 0 {
                let other = 4 - start;
                if let Some(g) = (other..other + 4).find(|&g| read_usize(slot(g, pot)) == 0) {
                    fixed!("0x585650", "Champions League club {:#x} with no room in its half: group {}", read_usize(e), g);
                    write_usize(slot(g, pot), read_usize(e));
                    write_usize(e, 0);
                }
            }
        }
        base += 8;
        pot += 1;
    }
    exe::crt_free(list);
    for metade in 0..2i32 {
        let (start, fim) = (metade * 4, metade * 4 + 4);
        for p in 0..4i32 {
            let mut g = start;
            while g < fim {
                let nation = club_nation(Club(read_usize(slot(g, p))));
                let repeated = (0..4).any(|q| q != p && nation == club_nation(Club(read_usize(slot(g, q)))));
                if repeated {
                    for g2 in start..fim {
                        if g2 == g {
                            continue;
                        }
                        if (0..4).all(|q| club_nation(Club(read_usize(slot(g, p)))) != club_nation(Club(read_usize(slot(g2, q))))) {
                            covered!("cqg_4 swap by nation");
                            let x = read_usize(slot(g, p));
                            write_usize(slot(g, p), read_usize(slot(g2, p)));
                            write_usize(slot(g2, p), x);
                            break;
                        }
                    }
                }
                g += 1;
            }
        }
    }
    for g in 0..8i32 {
        let row = slot(g, 0);
        for q in 0..4usize {
            let c = read_usize(row + q * 4);
            exe::uefaseeding_add_nation_points(read_usize(G_UEFA_SEEDING), club_nation(Club(c)), 1);
            let value = 1_800_000i32; // cqg4: the group stage prize
            covered!("cqg_4 group stage prize");
            exe::finance_add_prize_money(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), c), value);
            exe::comp_send_prize_money_news(this, c, value, 0, -1, 0x449, 0, -2);
        }
        let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
        let (mut rodadas, mut id) = (0i16, 0i16);
        let table = rounds_of_cup(this.addr(), g as u32, &mut rodadas, &mut id, 0);
        let p = exe::crt_operator_new(0xee);
        let stage = if p != 0 {
            construct(
                p,
                this.addr(),
                4,
                row,
                2,
                read_usize(this.addr() + 4),
                table,
                rodadas as u16 as u32,
                3,
                1,
                8,
                rules.as_ptr(),
                rules_b.as_ptr(),
                this.year() as u16 as u32,
                g as u32,
                id as u16 as u32,
                0xf,
                2,
                0,
                8,
                -1,
                0,
                2,
            )
        } else {
            0
        };
        write_usize(this.stages() + g as usize * 4, stage);
        if read_usize(this.stages() + g as usize * 4) == 0 {
            show_error_at(0x9c4900, 0x5c9);
            return;
        }
        exe::crt_free(table);
        this.set_current_stage(g as usize);
        exe::league_send_group_draw_news(read_usize(this.stages() + g as usize * 4));
    }
    exe::crt_free(groups);
    let uefa = Cup(read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_UEFA_CUP) * 4));
    if uefa.is_null() {
        show_error_at(0x9c4900, 0x5d8);
        return;
    }
    let mut target = ((uefa.team_count() as i32 - 0x18) * 6) as usize;
    let mut k = 0i32;
    while k < this.team_count() as i32 {
        let t = this.team_table() + k as usize * 6;
        if read_u8(t + 5) == 2 {
            let e = uefa.team_table().wrapping_add(target);
            target = target.wrapping_add(6);
            write_usize(e, read_usize(t));
            write_u8(e + 4, 0);
            write_u8(e + 5, 0);
            entrant_book_append(uefa.addr(), read_usize(e), 5);
            write_usize(read_usize(e) + club::CONTINENTAL_COMP_ID, read_usize(KEY_CLUB_COMP_UEFA_CUP));
        }
        k += 1;
    }
    let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(uefa.addr()) + comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(uefa.addr());
}

/// The 32 clubs the draw puts in groups: the first 16 entrants of [+0x14] plus table entries (+0xa7) with +5 = 1,
/// sorted.
pub(crate) unsafe fn group_draw_clubs(this: Cup) -> Vec<usize> {
    let mut v: Vec<usize> = (0..16usize).map(|k| read_usize(this.entrant_book() + k * 6)).collect();
    for k in 0..this.team_count().max(0) as usize {
        let t = this.team_table() + k * 6;
        if read_u8(t + 5) == 1 {
            v.push(read_usize(t));
        }
    }
    v.sort_unstable();
    v
}

/// the pot comparison: the club's European seed (`club::EURO_SEEDING`), and on a tie the higher reputation
/// (`club::REPUTATION`) first
/// Original: `european_cup_compare_clubs_by_seed` (0x586f60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn european_cup_compare_clubs_by_seed(a: *const usize, b: *const usize) -> i32 {
    let (x, y) = (*a, *b);
    let r = read_u8(x + club::EURO_SEEDING) as i8 as i32 - read_u8(y + club::EURO_SEEDING) as i8 as i32;
    if r != 0 {
        return r;
    }
    read_i16(y + club::REPUTATION) as i32 - read_i16(x + club::REPUTATION) as i32
}

/// The positions that `european_cup_rank_teams` records, in the order of its calls to `set_club_final_position`: (index of the club in the sorted vector,
/// position).
///
/// `mata` is the knockout round table (0x68 bytes per round, +0x1a the tie count) with `nm` rounds; the preliminaries
/// come from [+0xa3] with +0x3c rounds.
///
/// 1) The knockout, from the final backwards: in the final, those of the first pass get position 1 (the counter goes up
/// with each one); in every round, each of the following ones gets the counter value from the start of the round (which
/// goes up with each one).
///
/// 2) The second group stage: 2 × (4 clubs with the counter; the counter goes up by 4). 3) The first group stage: 2 ×
/// (8 clubs; it goes up by 8).
///
/// 4) The preliminaries, from the last to the first: each club of the round gets the counter value from the start of
/// that round (it goes up with each one).
pub(crate) unsafe fn planned_final_positions(this: Cup, knockout: usize, nm: i16) -> (Vec<(i16, u8)>, usize) {
    let mut v = Vec::new();
    let mut i = 0i16;
    let mut count = 1u8;
    let mut r = nm.wrapping_sub(1);
    while r >= 0 {
        let n = read_i16(knockout + r as usize * cup_round::SIZE + cup_round::TIES);
        if r == nm.wrapping_sub(1) {
            let mut k = 0i16;
            while k < n {
                covered!("cqg_4 champion");
                v.push((i, 1u8)); // cqg4: the champion
                i += 1;
                count = count.wrapping_add(1);
                k += 1;
            }
        }
        let p = count;
        let mut k = 0i16;
        while k < read_i16(knockout + r as usize * cup_round::SIZE + cup_round::TIES) {
            v.push((i, p));
            i += 1;
            count = count.wrapping_add(1);
            k += 1;
        }
        r -= 1;
    }
    let n_knockout = v.len();
    for &(vezes, how_many) in &[(2, 4u8), (2, 8u8)] {
        for _ in 0..vezes {
            let p = count;
            count = count.wrapping_add(how_many);
            for _ in 0..how_many {
                v.push((i, p));
                i += 1;
            }
        }
    }
    let mut r = this.round_count().wrapping_sub(1);
    while r >= 0 {
        let p = count;
        let mut k = 0i16;
        while k < read_i16(this.round_table() + r as usize * cup_round::SIZE + cup_round::TIES) {
            covered!("cqg_4 position in the preliminary");
            v.push((i, p)); // cqg4: the position in the preliminary
            i += 1;
            count = count.wrapping_add(1);
            k += 1;
        }
        r -= 1;
    }
    (v, n_knockout)
}

/// Sets the Champions League predicted positions: the entrants sorted by strength, each one's predicted position taken
/// from the knockout from the final back, the second and first group phases and the qualifying rounds. Method +0x5c of
/// the Champions League: `EuropeanCup::rank_teams()`. Without statistics (+8): the error box at line 0x81b. The
/// entrants of table `.entrant_book()` (6 bytes, `.entrant_count()` of them) go into an array (`exe::crt_malloc`; out
/// of memory, the error box at line 0x823), sorted by strength (`exe::comp_util_sort_clubs_by_strength`: push n; push
/// array; add esp, 8 -> cdecl); the knockout table from method `comp_vtable::CREATE_SCHEDULE` (push 0; push &id; push
/// &rounds; push 0xc; mov ecx -> thiscall, ret 0x10), freed afterwards; each entrant's position, in array order,
/// through `exe::comp_stats_set_club_final_position` (push position; push club; mov ecx, `[+8]` -> thiscall, ret 8; the
/// original pushes the stack dword with the position in the low byte and garbage in the others, and
/// `exe::comp_stats_set_club_final_position` writes only the byte: the copy passes the clean byte) following the plan
/// in `planned_final_positions`; the array freed.
/// Original: `EuropeanCup::rank_teams` (0x586900, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn european_cup_rank_teams(this: usize) {
    let this = Cup(this);
    if read_usize(this.addr() + 8) == 0 {
        show_error_at(0x9c4900, 0x81b);
        return;
    }
    let v = exe::crt_malloc(((this.entrant_count() as i32) << 2) as u32);
    if v == 0 {
        show_error_at(0x9c4900, 0x823);
        return;
    }
    let mut i = 0i16;
    while i < this.entrant_count() {
        write_u32(v + i as usize * 4, read_usize(this.entrant_book() + i as usize * 6) as u32);
        i += 1;
    }
    exe::comp_util_sort_clubs_by_strength(v, this.entrant_count() as i32);
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut nm, mut id) = (0i16, 0i16);
    let knockout = rounds_of_cup(this.addr(), 0xc, &mut nm, &mut id, 0);
    // the knockout positions before freeing its table, the others after (like the original)
    let (plano, n_mata) = planned_final_positions(this, knockout, nm);
    for (j, &(k, p)) in plano.iter().enumerate() {
        if j == n_mata {
            exe::crt_free(knockout);
        }
        exe::comp_stats_set_club_final_position(read_usize(this.addr() + 8), read_usize(v + k as usize * 4), p as u32);
    }
    if n_mata == plano.len() {
        exe::crt_free(knockout);
    }
    exe::crt_free(v);
}

/// Copies a 7-byte group entry (club, same-nation count, first-stage group, winner/runner-up) as the original does.
pub(crate) unsafe fn copy_group_entry(para: usize, of: usize) {
    write_usize(para, read_usize(of));
    write_u16(para + 4, read_i16(of + 4) as u16);
    write_u8(para + 6, read_u8(of + 6));
}

/// Draws the Champions League second group phase: the 16 qualifiers sorted, the same-group pairs, each one's group
/// choice (shuffled order, fewest teams, no same first-phase group nor nation), the redraw up to 20 times, the
/// coefficient, the 1,200,000 prize and its news, stages 8 to 11 and the third places into the UEFA Cup. SEH frame only
/// for the stage's `new`: no destructor on the normal path. `EuropeanCup::draw_phase2_groups(attempt)`, called from the
/// Champions League's next-stage routine (`european_cup_advance_stage`, stage 8, attempt 0). 1) The 16 qualifiers
/// (`exe::crt_calloc`(0x10, 7); out of memory, the error box at line 0x61c): from each first-phase group b
/// (`.stages()`[b]) the first and second of the table (`exe::league_get_table_row` push 0 / push 1; mov ecx, stage ->
/// thiscall, ret 4), with group b and 0/1; +4 counts the clubs in the list from the same nation (itself included); the
/// list is sorted (qsort `exe::crt_qsort` with `european_cup_compare_phase2_draw_entries`) and each club's bookings are
/// cleared in the competition's governing body (`exe::rulingbody_reset_bookings_for_club`, as in the World Cup draw).
/// 2) The pairs from the same first-phase group (two cleared lists of 16; out of memory, the error boxes 0x649 and
/// 0x651): each club still in the list goes to slot k (winner) or k + 1 (runner-up) and the other club of its group to
/// the other one; k goes up by 2. 3) Each of the 16, in pair order: the order of the 4 groups is shuffled (5 swaps of
/// `exe::utils_random`(4) and `exe::utils_random`(4)); the group with fewest teams among those that have a free slot in
/// its half (winners in slots 0/1, runners-up in 2/3) and have no team from the same first-phase group nor from the
/// same nation receives the club. 4) If a club is left without a group: with attempt < 20, the lists are freed and the
/// draw is run again with attempt + 1 (the call nests inside this one); on the 20th, each leftover takes the first free
/// slot (the club stays in the pairs list). 5) Each group h (0..3): the 4 clubs earn 1 coefficient point, the 1,200,000
/// prize and the news (`exe::comp_send_prize_money_news` with round 0x44a); stage h + 8 (method
/// `comp_vtable::CREATE_SCHEDULE`, `exe::crt_operator_new`(0xee) and the constructor `FN_LEAGUE_STAGE_LEAGUE_STAGE`
/// with the same arguments as the first-phase draw, the list of the 4 clubs copied into a 0x40-byte array
/// (`exe::crt_malloc`); without a stage, the error box at line 0x715), `.current_stage()` = h + 8 and the group news.
/// The four lists are freed. 6) The first-phase third places (`exe::league_get_table_row` push 2) go to the UEFA Cup
/// (`[G_COMP_OBJECT_TABLE + 4 × [KEY_CLUB_COMP_UEFA_CUP]]`; without it, the error box at line 0x729): into the last 8
/// slots of its `.team_table()`, from back to front, into the `.entrant_book()` with status 5 and with the club's
/// European competition = the UEFA Cup; the fourth places (push 3) are left without a European competition (−1); then
/// the UEFA Cup's predicted positions (method `comp_vtable::SET_PREDICTED_POSITIONS`).
/// Original: `EuropeanCup::draw_phase2_groups` (0x585ab0, european_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn draw_phase2_groups(this: usize, attempt: u32) {
    let this = Cup(this);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, *const u8, *const u8, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let rules: [u8; 4] = [4, 1, 2, 0];
    let rules_b: [u8; 4] = [2, 0, 0, 0];
    let w = exe::crt_calloc(0x10, 7);
    if w == 0 {
        show_error_at(0x9c4900, 0x61c);
        return;
    }
    let e7 = |l: usize, i: i32| l.wrapping_add((i * 7) as usize);
    for b in 0..8i32 {
        let stage = || read_usize(this.stages() + b as usize * 4);
        let e = e7(w, 2 * b);
        write_usize(e, read_usize(exe::league_get_table_row(stage(), (0) as i32)));
        write_u8(e + 6, 0);
        write_u8(e + 5, b as u8);
        write_u8(e + 4, 0);
        let e = e7(w, 2 * b + 1);
        write_usize(e, read_usize(exe::league_get_table_row(stage(), (1) as i32)));
        write_u8(e + 6, 1);
        write_u8(e + 5, b as u8);
        write_u8(e + 4, 0);
    }
    for i in 0..16 {
        for j in 0..16 {
            if club_nation(Club(read_usize(e7(w, i)))) == club_nation(Club(read_usize(e7(w, j)))) {
                write_u8(e7(w, i) + 4, read_u8(e7(w, i) + 4).wrapping_add(1));
            }
        }
    }
    exe::crt_qsort(w, 0x10, 7, 0x5871e0);
    for i in 0..16 {
        let body = read_usize(read_usize(read_usize(G_DISCIPLINE)).wrapping_add((this.discipline_index() as i8 as i32 * 4) as usize));
        exe::rulingbody_reset_bookings_for_club(body, read_usize(e7(w, i)));
    }
    let r = exe::crt_calloc(0x10, 7);
    if r == 0 {
        show_error_at(0x9c4900, 0x649);
        return;
    }
    let g = exe::crt_calloc(0x10, 7);
    if g == 0 {
        show_error_at(0x9c4900, 0x651);
        return;
    }
    let mut k = 0i8;
    for i in 0..16i32 {
        let e = e7(w, i);
        if read_usize(e) == 0 {
            continue;
        }
        let c = k as i32;
        copy_group_entry(e7(r, if read_u8(e + 6) != 0 { c + 1 } else { c }), e);
        write_usize(e, 0);
        for a in 0..16i32 {
            if i != a && read_u8(e + 5) == read_u8(e7(w, a) + 5) {
                let o = e7(w, a);
                let target = if read_usize(e7(r, c)) != 0 { e7(r, c + 1) } else { e7(r, c) };
                covered!("cqg_6 pair from same group");
                copy_group_entry(target, o); // cqg6: the other one in the group
                k = k.wrapping_add(2);
                write_usize(o, 0);
                break;
            }
        }
    }
    let mut order = [0u8, 1, 2, 3];
    for i in 0..16i32 {
        let p = e7(r, i);
        let mut minus = 4i8;
        let mut best = 0xffu8;
        let s: i32 = if read_u8(p + 6) != 0 { 2 } else { 0 };
        for _ in 0..5 {
            let a = exe::utils_random(4) as i8 as usize;
            let b = exe::utils_random(4) as i8 as usize; // cqg6: the swap of the group order
            covered!("cqg_6 order swap");
            order.swap(a, b);
        }
        for q in 0..4usize {
            let gr = order[q] as i8 as i32;
            let mut n = 0i8;
            let mut conflito = false;
            for j in 0..4i32 {
                let v = e7(g, j + gr * 4);
                let club = read_usize(v);
                if club != 0 {
                    n += 1;
                    if read_u8(v + 5) == read_u8(p + 5) || club_nation(Club(club)) == club_nation(Club(read_usize(p))) { // cqg6: same group or nation
                        conflito = true;
                        break;
                    }
                }
            }
            let free_slot = read_usize(e7(g, s + gr * 4)) == 0 || read_usize(e7(g, s + 1 + gr * 4)) == 0;
            if free_slot && !conflito && n < minus {
                minus = n;
                best = order[q];
            }
        }
        if best != 0xff {
            covered!("cqg_6 group chosen");
            let base = best as i8 as i32 * 4;
            let v = if read_usize(e7(g, s + base)) == 0 { e7(g, s + base) } else { e7(g, s + 1 + base) };
            copy_group_entry(v, p);
            write_usize(p, 0);
        }
    }
    for i in 0..16i32 {
        let p = e7(r, i);
        if read_usize(p) == 0 {
            continue;
        }
        if (attempt as u8 as i8) < 0x14 {
            covered!("cqg_6 redraw");
            exe::crt_free(g);
            exe::crt_free(r);
            exe::crt_free(w);
            exe::europeancup_draw_phase2_groups(this, (attempt as u8).wrapping_add(1) as u32);
            return;
        }
        if let Some(v) = (0..16).map(|j| e7(g, j)).find(|&v| read_usize(v) == 0) {
            copy_group_entry(v, p);
        }
    }
    let t = exe::crt_malloc(0x40);
    for i in 0..16usize {
        write_usize(t + i * 4, read_usize(e7(g, i as i32)));
    }
    for h in 0..4i32 {
        for q in 0..4i32 {
            let c = read_usize(e7(g, h * 4 + q));
            exe::uefaseeding_add_nation_points(read_usize(G_UEFA_SEEDING), club_nation(Club(c)), 1);
            let value = 1_200_000i32; // cqg6: the second stage prize
            covered!("cqg_6 second stage prize");
            exe::finance_add_prize_money(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), c), value);
            exe::comp_send_prize_money_news(this, c, value, 0, -1, 0x44a, 0, -2);
        }
        let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
        let (mut rodadas, mut id) = (0i16, 0i16);
        let table = rounds_of_cup(this.addr(), (h + 8) as u32, &mut rodadas, &mut id, 0);
        let p = exe::crt_operator_new(0xee);
        let stage = if p != 0 {
            construct(
                p,
                this.addr(),
                4,
                t + h as usize * 16,
                2,
                read_usize(this.addr() + 4),
                table,
                rodadas as u16 as u32,
                3,
                1,
                8,
                rules.as_ptr(),
                rules_b.as_ptr(),
                this.year() as u16 as u32,
                (h + 8) as u32,
                id as u16 as u32,
                0xf,
                2,
                0,
                8,
                -1,
                0,
                2,
            )
        } else {
            0
        };
        let slot = this.stages() + (h + 8) as usize * 4;
        write_usize(slot, stage);
        if read_usize(this.stages() + (h + 8) as usize * 4) == 0 {
            show_error_at(0x9c4900, 0x715);
            return;
        }
        exe::crt_free(table);
        this.set_current_stage((h + 8) as usize);
        exe::league_send_group_draw_news(read_usize(this.stages() + (h + 8) as usize * 4));
    }
    exe::crt_free(w);
    exe::crt_free(g);
    exe::crt_free(r);
    exe::crt_free(t);
    let uefa = Cup(read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_UEFA_CUP) * 4));
    if uefa.is_null() {
        show_error_at(0x9c4900, 0x729);
        return;
    }
    let mut target = ((uefa.team_count() as i32 - 1) * 6) as usize;
    for b in 0..8usize {
        let e = uefa.team_table().wrapping_add(target);
        target = target.wrapping_sub(6);
        let third = read_usize(exe::league_get_table_row(read_usize(this.stages() + b * 4), (2) as i32));
        write_u8(e + 4, 0);
        write_usize(e, third);
        write_u8(e + 5, 0);
        entrant_book_append(uefa.addr(), read_usize(e), 5);
        write_usize(read_usize(e) + club::CONTINENTAL_COMP_ID, read_usize(KEY_CLUB_COMP_UEFA_CUP));
        let quarto = Club(read_usize(exe::league_get_table_row(read_usize(this.stages() + b * 4), (3) as i32)));
        quarto.set_continental_comp_id((usize::MAX) as u32);
    }
    let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(uefa.addr()) + comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(uefa.addr());
}

/// The 16 clubs that go to the second stage (top two of each first-stage group), sorted.
pub(crate) unsafe fn second_stage_clubs(this: Cup) -> Vec<usize> {
    let mut v = Vec::with_capacity(16);
    for b in 0..8usize {
        let f = read_usize(this.stages() + b * 4);
        v.push(read_usize(exe::league_get_table_row(f, (0) as i32)));
        v.push(read_usize(exe::league_get_table_row(f, (1) as i32)));
    }
    v.sort_unstable();
    v
}

/// The comparison for the second-phase qualifiers: more same-nation clubs first, then the higher nation word
/// `nation::REPUTATION`, then the group winner before the runner-up. `european_cup_compare_phase2_draw_entries(a, b)`,
/// the qsort comparison of the qualifiers (`draw_phase2_groups`): b's same-nation count (+4) minus a's; on a tie: the
/// nation's word `nation::REPUTATION` (the club's `club::NATION`) of b minus a's; on a tie: a's +6 (the runner-up flag)
/// minus b's.
/// Original: `european_cup_compare_phase2_draw_entries` (0x5871e0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn european_cup_compare_phase2_draw_entries(a: usize, b: usize) -> i32 {
    let r = read_u8(b + 4) as i8 as i32 - read_u8(a + 4) as i8 as i32;
    if r != 0 {
        return r;
    }
    let r = read_i16(club_nation(Club(read_usize(b))) + nation::REPUTATION) as i32 - read_i16(club_nation(Club(read_usize(a))) + nation::REPUTATION) as i32;
    if r != 0 {
        return r;
    }
    read_u8(a + 6) as i8 as i32 - read_u8(b + 6) as i8 as i32
}

/// comp_util_scale_by_round (`comp_util_scale_by_round`): a value between low and high by round, 0..100.
pub(crate) unsafe fn scale_by_round(low: u32, high: u32, round: i16, rounds: u32) -> u32 {
    // simplification: the original pushes the round in a register with garbage in the high 16 bits; 0x4bf850 only reads the word.
    exe::comp_util_scale_by_round(low, high, round as u16 as u32, rounds) as u32 
}

/// Staff_Records add_qualified_for_round_record for the club.
pub(crate) unsafe fn european_cup_add_qualified_record(club: usize, comp: usize, stage: u32, round: u32, weight: u32) {
    exe::staff_records_add_qualified_for_round_record(eng_second_staff_records(), club, comp, stage, round, weight);
}

/// Staff_Records add_failed_to_qualify_record for the club.
pub(crate) unsafe fn european_cup_add_failed_to_qualify_record(club: usize, comp: usize, stage: u32, x: u32) {
    exe::staff_records_add_failed_to_qualify_record(eng_second_staff_records(), club, comp, stage, x);
}

/// Staff_Records add_knocked_out_record for the club.
pub(crate) unsafe fn european_cup_add_knocked_out_record(club: usize, comp: usize, stage: u32, round: u32, x: u32) {
    exe::staff_records_add_knocked_out_record(eng_second_staff_records(), club, comp, stage, round, x);
}

/// Removes the club from its European competition this season (CONTINENTAL_COMP_ID +0x1db = -1).
pub(crate) unsafe fn leave_euro_competition(club: Club) {
    write_i32(club.addr() + club::CONTINENTAL_COMP_ID, -1);
}

/// Updates the staff records by outcome and stage: in qualifying, the qualified (`european_cup_add_qualified_record`)
/// or knocked-out (`european_cup_add_knocked_out_record`) record weighted by round (`scale_by_round`); in the group
/// stages, qualified (6) or failed to qualify (0xfe, `european_cup_add_failed_to_qualify_record`); in the knockout,
/// winners (`exe::staff_records_add_cup_winners_record`), runners-up (`exe::staff_records_add_cup_runners_up_record`),
/// qualified or knocked out; whoever leaves gets `club::CONTINENTAL_COMP_ID` = -1 (`leave_euro_competition`); returns
/// 0. `EuropeanCup::update_staff_records_for_status(club, outcome, stage, _a, game, end)`, the Champions League's
/// virtual +0x44. Returns 0. Comp = +4. - In qualifying (stage 0xff): outcome 0 or 1, the qualification by the
/// fixture's round (`fixture::ROUND_NUMBER`): in round 0, with `.stage_label()` and the round code of the next round
/// (round 1: `cup_round::ROUND_CODE` + `cup_round::SIZE`, +0x6f of the round table `.round_table()`) and the weight
/// `scale_by_round`(1, 0x14, 0, 2); in any other, 0x41c, 0 and `scale_by_round`(1, 0x14, round, 2). Outcome 0xff or 2:
/// the elimination (`european_cup_add_knocked_out_record`) with the fixture's `fixture::ROUND_PREFIX` and
/// `fixture::ROUND_NAME` and the weight `scale_by_round`(1, 0x14, round, 2), and the club leaves
/// (`club::CONTINENTAL_COMP_ID` = −1). - In phase 1 (stage < 8): 6, the qualification (0x44a, −1, 0x32); 0xfe, the
/// non-qualification (0x449, 0x32) and the club leaves. - In phase 2 (8 to 11): 6, the qualification (0, 0x78, 0x32);
/// 0xfe, the non-qualification (0x44a, 0x32) and the club leaves. - In the knockout (12): 1, the title
/// (`exe::staff_records_add_cup_winners_record`, thiscall(records, club, game, end), ret 0xc) and the club leaves; 2,
/// runner-up (`exe::staff_records_add_cup_runners_up_record`, likewise) and the club leaves; 0, the qualification (0,
/// the round code of the round after the fixture's (`cup_round::ROUND_CODE` + `cup_round::SIZE` from the fixture's
/// round entry) in the knockout stage's round table (`.stages()` + 0x30, `.round_table()`, `cup_round::SIZE` bytes),
/// `scale_by_round`(0x4b, 0x64, round, 2)); 0xff, the elimination (0, the fixture's `fixture::ROUND_NAME`,
/// `scale_by_round`(0x4b, 0x64, round, 2)) and the club leaves.
/// Original: `EuropeanCup::update_staff_records_for_status` (0x584ae0, european_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn european_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a: u32, game: usize, end: u32) -> u32 {
    let game = Fixture(game);
    let this = Cup(this);
    let d = outcome as u8;
    let f = stage as u8;
    let comp = read_usize(this.addr() + 4);
    if f == 0xff {
        match d {
            0 | 1 => {
                let r = game.round_number();
                if r == 0 {
                    let weight = scale_by_round(1, 0x14, 0, 2);
                    let round = read_i16(this.round_table() + cup_round::ROUND_CODE + 0x68) as u16 as u32;
                    // simplification: the stage +0x3a goes in a register with garbage in the high 16 bits; 0x86bdd0 only uses the word.
                    european_cup_add_qualified_record(club, comp, this.stage_label() as u16 as u32, round, weight);
                } else {
                    let weight = scale_by_round(1, 0x14, r, 2);
                    european_cup_add_qualified_record(club, comp, 0x41c, 0, weight);
                }
            }
            0xff | 2 => {
                let weight = scale_by_round(1, 0x14, game.round_number(), 2);
                // simplification: +0x32 and +0x30 go in registers with garbage in the high 16 bits; 0x86c000 only uses the words.
                european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
                covered!("cpz_4 out in qualifying");
                leave_euro_competition(Club(club)); // cpz4: whoever is knocked out in qualifying leaves the European competition
            }
            _ => {}
        }
    } else if (f as i8) < 8 {
        if d == 6 {
            european_cup_add_qualified_record(club, comp, 0x44a, 0xffff_ffff, 0x32);
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x449, 0x32);
            covered!("cpz_4 out in stage 1");
            leave_euro_competition(Club(club)); // cpz4: whoever is knocked out in stage 1 leaves the European competition
        }
    } else if (f as i8) < 0xc {
        if d == 6 {
            covered!("cpz_4 past stage 2");
            european_cup_add_qualified_record(club, comp, 0, 0x78, 0x32); // cpz4: passar da fase 2 pesa 0x32
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x44a, 0x32);
            leave_euro_competition(Club(club));
        }
    } else if f == 0xc {
        match d {
            1 => {
                exe::staff_records_add_cup_winners_record(eng_second_staff_records(), club, game, end);
                leave_euro_competition(Club(club));
            }
            2 => {
                exe::staff_records_add_cup_runners_up_record(eng_second_staff_records(), club, game, end);
                leave_euro_competition(Club(club));
            }
            0 => {
                let weight = scale_by_round(0x4b, 0x64, game.round_number(), 2);
                let knockout = Cup(read_usize(this.stages() + 0x30));
                let rounds = knockout.round_table();
                let r = game.round_number() as i32;
                // the upper bits of the register the original pushes are those of the stages pointer (+0xc)
                let round = (this.stages() as u32 & 0xffff_0000) | read_i16(rounds.wrapping_add((r as usize).wrapping_mul(cup_round::SIZE)) + cup_round::ROUND_CODE + 0x68) as u16 as u32;
                european_cup_add_qualified_record(club, comp, 0, round, weight);
            }
            0xff => {
                let weight = scale_by_round(0x4b, 0x64, game.round_number(), 2);
                european_cup_add_knocked_out_record(club, comp, 0, game.round_name() as u16 as u32, weight);
                leave_euro_competition(Club(club));
            }
            _ => {}
        }
    }
    0
}

// simplification: the records go to the file, touch the reputations and morale (they roll) and the champion and runner-up write the
// final squad: they do not run twice. Only the original runs; the plan checks what the routine itself writes (+0x1db of the
// club: −1 in the cases where it leaves, untouched in the others).

/// Draws four distinct group indices (rand 4 each until unused).
pub(crate) unsafe fn draw_four_groups() -> [i8; 4] {
    let a = random(4) as i8;
    let mut b = random(4) as i8;
    while b == a {
        b = random(4) as i8;
    }
    let mut c = random(4) as i8;
    while c == a || c == b {
        c = random(4) as i8;
    }
    let mut d = a;
    while d == a || d == b || d == c {
        d = random(4) as i8;
    }
    [a, b, c, d]
}

/// Club in row k of second-stage group g (League get_table_row).
pub(crate) unsafe fn second_stage_group_club(this: Cup, g: i8, k: u32) -> Club {
    Club(read_usize(exe::league_get_table_row(read_usize(this.stages() + 0x20 + 4 * (g as i32 as usize)), (k) as i32)))
}

/// Draws the order of the 4 phase 2 groups (`exe::utils_random`) and pairs the quarter-finals (1st of a v 2nd of b, 2nd
/// of a v 1st of b, same for c and d), resets the 8 clubs' bookings (`exe::rulingbody_reset_bookings_for_club`),
/// creates the knockout stage (`FN_CUP_STAGE_CUP_STAGE`) in slot `.stages()` + 0x30, drops the 3rd and 4th of each
/// group (`club::CONTINENTAL_COMP_ID` = -1, `leave_euro_competition`), sets up the round (`exe::cup_set_up_round`) and
/// sets `.current_stage()` = 12. `EuropeanCup::draw_quarter_finals()`, called from the next-stage routine
/// `european_cup_advance_stage` at stage 12. The list of the 8 (calloc `exe::crt_calloc` of 8 × 4; out of memory: the
/// error box at line 0x762) with the drawn groups a, b, c and d: 1st of a × 2nd of b, 2nd of a × 1st of b, 1st of c ×
/// 2nd of d and 2nd of c × 1st of d. Each one goes through `exe::rulingbody_reset_bookings_for_club` (thiscall(the
/// object `[[G_DISCIPLINE]]` + 4 × `.discipline_index()`, club), ret 4). The virtual `comp_vtable::CREATE_SCHEDULE`
/// (create_round_table: stage 12) and the knockout stage (operator new `exe::crt_operator_new` of 0xb2;
/// Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE` with the cup, 8, the list, the rounds, +4, the table, `.year()`, 0xc,
/// 2, the extra, 0x14, 1, 0, 0, 0) into slot `.stages()` + 0x30; the list and the table freed (`exe::crt_free`).
/// Without a stage: the error box at line 0x78a. Otherwise the 3rd and 4th of each phase 2 group leave
/// (`club::CONTINENTAL_COMP_ID` = −1), the round is set up (Cup::set_up_round `exe::cup_set_up_round`, thiscall(stage,
/// 0)) and `.current_stage()` = 12.
/// Original: `EuropeanCup::draw_quarter_finals` (0x586330, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn draw_quarter_finals(this: usize) {
    let this = Cup(this);
    let list = exe::crt_calloc(8, 4);
    if list == 0 {
        return show_error_at(0x9c4900, 0x762);
    }
    covered!("cpz_4 quarter-final draw");
    let [a, b, c, d] = draw_four_groups();
    let order: [(i8, u32); 8] = [(a, 0), (b, 1), (a, 1), (b, 0), (c, 0), (d, 1), (c, 1), (d, 0)];
    for (k, &(g, l)) in order.iter().enumerate() {
        write_usize(list + 4 * k, (second_stage_group_club(this, g, l)).addr());
    }
    for k in 0..8 {
        let obj = read_usize(read_usize(read_usize(G_DISCIPLINE)) + 4 * (this.discipline_index() as i8 as i32 as usize));
        exe::rulingbody_reset_bookings_for_club(obj, read_usize(list + 4 * k));
    }
    let table: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rodadas, mut extra) = (0i16, 0i16);
    let t = table(this.addr(), 0xc, &mut rodadas, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    // simplification: the rounds, the extra and the word +0x40 go in registers with garbage in the high 16 bits; the constructor
    // only reads the words.
    let stage = if p != 0 {
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), 8, list, rodadas as u16 as u32, read_usize(this.addr() + 4), t, this.year() as u16 as u32, 0xc, 2, extra as u16 as u32, 0x14, 1, 0, 0, 0)
    } else {
        0
    };
    write_usize(this.stages() + 0x30, stage);
    exe::crt_free(list);
    exe::crt_free(t);
    let stage = read_usize(this.stages() + 0x30);
    if stage == 0 {
        return show_error_at(0x9c4900, 0x78a);
    }
    for g in 0..4i8 {
        leave_euro_competition(Club((second_stage_group_club(this, g, 2)).addr()));
        leave_euro_competition(Club((second_stage_group_club(this, g, 3)).addr()));
    }
    exe::cup_set_up_round(stage, 0);
    this.set_current_stage((0xc) as usize);
}

// simplification: the draw rolls, 0x7e9180 and the constructor allocate and the round creates the matches: original only. The plan,
// done before: the 8 group winners and runners-up and the 3rd and 4th of each; then +0x30 = 12, the knockout stage
// with 8 clubs that are the first and second places (as a set) and the 3rd and 4th of each group with +0x1db = −1.

/// Entrants (+0x14, 6 bytes each) still in the competition (+0x1db = the cup id), optionally excluding entry round 7;
/// writes them to v and returns the count.
pub(crate) unsafe fn active_entrants(this: Cup, without_7: bool, v: *mut usize) -> i16 {
    let mut n: i16 = 0;
    let mut i: i16 = 0;
    while i < this.entrant_capacity() {
        let e = this.entrant_book().wrapping_add((i as i32 as usize).wrapping_mul(6));
        let c = Club(read_usize(e));
        if (c.continental_comp_id() as i32) == read_i32(read_usize(this.addr() + 4)) && !(without_7 && read_u8(e + 4) == 7) {
            core::ptr::write_unaligned(v.add(n as i32 as usize), c.addr());
            n = n.wrapping_add(1);
        }
        i += 1;
    }
    n
}

/// Allocates the list (0x11c bytes) of the entrants (`.entrant_book()`) still in the cup (`club::CONTINENTAL_COMP_ID` =
/// its id): kind 1 without the round 7 entries, kind 2 all, kind 3 at stage 11; otherwise the competition's own
/// (`exe::comp_collect_club_list`); returns the count. `EuropeanCup::collect_club_list(&out, kind)`, the Champions
/// League's virtual +0x58. Kind 1: the entrants still in, except those of round 7; kind 2: all those still in; kind 3
/// at stage 11 (`.current_stage()`): those still in; in any other case the competition's one (Comp::collect_club_list
/// `exe::comp_collect_club_list`, thiscall(this, &out, 0), ret 8). The list (malloc `exe::crt_malloc` of 0x11c bytes;
/// out of memory: the error box at line 0x7b5, 0x7cf or 0x7e9, null list and 0) goes into `out`; returns the count in
/// the low word (the high word is the list pointer's).
/// Original: `EuropeanCup::collect_club_list` (0x586660, european_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn european_cup_collect_club_list(this: usize, out: usize, kind: u32) -> u32 {
    let this = Cup(this);
    let t = kind as u8;
    let (row, sem_7) = match t {
        1 => (0x7b5, true),
        2 => (0x7cf, false),
        3 if (this.current_stage() as i32) == 0xb => (0x7e9, false),
        _ => {
            return exe::comp_collect_club_list(this, out, 0) as u32;
        }
    };
    let v = exe::crt_malloc(0x11c);
    if v == 0 {
        show_error_at(0x9c4900, row);
        write_usize(out, 0);
        return 0;
    }
    covered!("cpz_4 list of entrants");
    let n = active_entrants(this, sem_7, v as *mut usize);
    write_usize(out, v);
    (v as u32 & 0xffff_0000) | n as u16 as u32
}

/// CRT malloc(n).
pub(crate) unsafe fn european_cup_malloc(n: u32) -> usize {
    exe::crt_malloc(n)
}

/// Writes a 6-byte entrant record: club (+0), +5 = 0, entry round (+4), in the original's order.
pub(crate) unsafe fn european_cup_write_entrant(p: usize, club: usize, round: u8) {
    write_usize(p, club);
    write_u8(p + 5, 0);
    write_u8(p + 4, round);
}

/// Loop of `european_cup_collect_entrants` over the clubs ([0xae23b4], 0x245 bytes, [0xae235c] of them): clubs entered in the Champions League
/// go to entrant list `t` by band; returns the total count.
///
/// Clubs whose European competition (+0x1db) is the Champions League ([0x9cf6e8]) enter list `t` by band (+0x1df): 1 at
/// +0 (up to 16, round 7), 2 at +0x60 (up to 18, round 8), 3 at +0xcc (up to 19, round 0xd), 4 at +0x13e (up to 18,
/// round 0). Returns the sum of the four counts.
pub(crate) unsafe fn fill_champions_league_entrants(t: usize) -> i32 {
    let clubs = read_i32(G_CLUB_COUNT);
    let (mut n1, mut n2, mut n3, mut n4) = (0i32, 0i32, 0i32, 0i32);
    let (mut o1, mut o2, mut o3, mut o4) = (0usize, 0usize, 0usize, 0usize);
    if clubs <= 0 {
        return 0;
    }
    let cl = read_i32(KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE);
    let mut c = read_usize(G_CLUB_TABLE);
    let mut i: i32 = 0;
    loop {
        if read_i32(c + club::CONTINENTAL_COMP_ID) == cl {
            match read_u8(c + club::EURO_SEEDING) {
                1 => {
                    if o1 < 0x60 {
                        european_cup_write_entrant(t + o1, c, 7);
                        n1 += 1;
                        o1 += 6;
                    }
                }
                2 => {
                    if o2 < 0x6c {
                        covered!("cpy_5 band 2 entry");
                        european_cup_write_entrant(t + 0x60 + o2, c, 8); // cpy5: band 2 enters in round 8
                        n2 += 1;
                        o2 += 6;
                    }
                }
                3 => {
                    if o3 < 0x72 {
                        covered!("cpy_5 band 3 entry");
                        european_cup_write_entrant(t + 0xcc + o3, c, 0xd); // cpy5: band 3 enters in round 0xd
                        n3 += 1;
                        o3 += 6;
                    }
                }
                4 => {
                    if o4 < 0x6c {
                        covered!("cpy_5 band 4 entry");
                        european_cup_write_entrant(t + 0x13e + o4, c, 0); // cpy5: band 4 enters in round 0
                        n4 += 1;
                        o4 += 6;
                    }
                }
                _ => {}
            }
        }
        c = c.wrapping_add(club::SIZE);
        i += 1;
        if i as i16 as i32 >= clubs {
            break;
        }
    }
    n1 + n2 + n3 + n4
}

/// allocates the 71-entry list of 6-byte entries (`.entrant_book()`) and fills it with the Champions League clubs
/// (`club::CONTINENTAL_COMP_ID` = `KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE`) by band (`club::EURO_SEEDING`): 1 up
/// to 16 (round 7), 2 up to 18 (8), 3 up to 19 (0xd), 4 up to 18 (0); short of 71, `.entrant_count()` = 0 and returns 0
/// Original: `EuropeanCup::collect_entrants` (0x584fa0, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn european_cup_collect_entrants(this: usize) -> u32 {
    let this = Cup(this);
    this.set_entrant_count(0x47);
    this.set_entrant_capacity(0x47);
    let old = this.entrant_book();
    if old != 0 {
        exe::crt_free(old);
    }
    let t = european_cup_malloc((this.entrant_count() as i32).wrapping_mul(6) as u32);
    this.set_entrant_book(t);
    if t == 0 {
        show_error_at(0x9c4900, 0x44e);
        return 0;
    }
    if fill_champions_league_entrants(t) != this.entrant_count() as i32 {
        this.set_entrant_count(0);
        return 0;
    }
    1
}

/// Loop of `build_qualifying_entry_table` over the 55 table rows: each row gets an entrant from the list (reverse order) and a code from the
/// entry round (8 -> 2, 0xd -> 1, else 0).
pub(crate) unsafe fn fill_qualifying_table(this: Cup, t: usize) {
    let mut i: i32 = 0;
    let mut k = 0usize;
    while i < this.team_count() as i32 {
        let n = this.entrant_count() as i32;
        let list = this.entrant_book();
        // fix (DEFEITOS_DO_ORIGINAL 0x584990): with fewer entrants than rows (+0x36 = 0 included) the original reads
        // before the list (negative index); such a row stays empty
        let inside = n - i - 1 >= 0;
        if !inside {
            fixed!("0x584990", "qualifying row {} beyond the {} entrants: empty", i, n);
        }
        let club = if inside { read_usize(list.wrapping_add((n - i - 1).wrapping_mul(6) as usize)) } else { 0 };
        write_usize(t + k, club);
        let list = this.entrant_book();
        let code = if inside { read_u8(list.wrapping_add(((n - i).wrapping_mul(6) - 2) as usize)) } else { 0 };
        write_u8(t + k + 4, match code {
            8 => 2,
            0xd => 1,
            _ => 0,
        });
        write_u8(t + k + 5, 0);
        i += 1;
        k += 6;
    }
}

/// allocates the 55 qualifying rows (`.team_table()`, `.team_count()` = 55): row i takes the club of entry 70 - i and
/// its entry round (8 -> 2, 0xd -> 1, other -> 0); out of memory, -1
/// Original: `EuropeanCup::build_qualifying_entry_table` (0x584990, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn build_qualifying_entry_table(this: usize) -> i32 {
    let this = Cup(this);
    this.set_team_count(0x37);
    let t = european_cup_malloc(0x14a);
    this.set_team_table(t);
    if t == 0 {
        show_error_at(0x9c4900, 0x2f6);
        return -1;
    }
    fill_qualifying_table(this, t);
    1
}

/// Moves to the next stage (`.current_stage()`) and draws the phase 1 groups (stage 0), the phase 2 groups (8) or the
/// quarter-finals (12); at the last stage, the error box. `EuropeanCup::advance_stage()` (the virtual +0x28, from the
/// cup pass 0x51f904). At the last stage (`.current_stage()` ≥ `.stage_count()` − 1, signed): the error box at line
/// 0x495. Otherwise `.current_stage()` + 1 and, at stage 0, the phase 1 group draw (`draw_phase1_groups`,
/// thiscall(this)); at 8, the phase 2 draw (`draw_phase2_groups`, thiscall(this, 0), ret 4); at 12, the quarter-finals
/// (`draw_quarter_finals`, thiscall(this)). The caller does not read the return value.
/// Original: `EuropeanCup::advance_stage` (0x5851d0, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn european_cup_advance_stage(this: usize) {
    let this = Cup(this);
    let f = this.current_stage() as i32;
    if f >= (this.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9c4900, 0x495);
    }
    let f = f.wrapping_add(1);
    this.set_current_stage((f) as usize);
    covered!("cpy_5 next stage");
    match f {
        0 => {
            let sortear: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROPEANCUP_DRAW_PHASE1_GROUPS);
            sortear(this.addr());
        }
        8 => {
            let sortear: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_EUROPEANCUP_DRAW_PHASE2_GROUPS);
            sortear(this.addr(), 0);
        }
        0xc => {
            let sortear: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROPEANCUP_DRAW_QUARTER_FINALS);
            sortear(this.addr());
        }
        _ => {}
    }
}

// simplification: the draws roll, allocate the stages and send news: original only; the copy takes the branch.

/// Club's finance record (FINANCETABLE get_club_finance on G_FINANCE_TABLE).
pub(crate) unsafe fn european_cup_club_finance(club: usize) -> usize {
    exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club)
}

/// Adds prize money to the finance record (balance, +0xa8 and +0x148).
pub(crate) unsafe fn european_cup_add_prize_money(fin: usize, value: i32) {
    exe::finance_add_prize_money(fin, value)
}

/// Adds coefficient points for the nation (UEFASEEDING add_nation_points).
pub(crate) unsafe fn add_uefa_coefficient(nation: usize, points: u32) {
    exe::uefaseeding_add_nation_points(read_usize(G_UEFA_SEEDING), nation, points);
}

/// The dry run of the comparer of `0x583b10`.
///
/// The copy runs without the prize news (`0x48e3e0`, which allocates) and without the cup base (`0x51a150`, which
/// processes the whole match and cannot run twice).
pub(crate) static EUROPEAN_CUP_FIXTURE_DRY_RUN: AtomicBool = AtomicBool::new(false);

/// Sends the prize money news (Comp `send_prize_money_news`); nothing in dry run.
pub(crate) unsafe fn european_cup_send_prize_money_news(this: usize, club: Club, value: u32, game: Fixture) {
    if EUROPEAN_CUP_FIXTURE_DRY_RUN.load(Relaxed) {
        return;
    }
    exe::comp_send_prize_money_news(this, club, (value) as i32, (0) as i32, -1, 0, game, -2);
}

/// by the score (`.home_goals_extra_time()`/`.away_goals_extra_time()`, or `.home_goals()`/`.away_goals()`), 2 UEFA
/// coefficient points to the winner's nation or 1 each on a draw (`add_uefa_coefficient`); in the group stage
/// (`.stage_index()` from 0 to 11), 200 thousand to the winner or 100 thousand each, with the prize news item
/// (`european_cup_send_prize_money_news`); then the cup base (`exe::cup_process_fixture`)
/// Original: `EuropeanCup::process_fixture` (0x583b10, european_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn process_fixture(this: usize, game: usize, arg: u32) {
    let game = Fixture(game);
    let (ga, gb) = if (game.home_goals_extra_time() as u8) != 0xff {
        ((game.home_goals_extra_time() as u8) as i8, (game.away_goals_extra_time() as u8) as i8)
    } else {
        ((game.home_goals() as u8) as i8, (game.away_goals() as u8) as i8)
    };
    let (a, b) = (game.home_club(), game.away_club());
    let (vencedor, perdedor) = if ga > gb {
        add_uefa_coefficient(a.nation().addr(), 2);
        (game.home_club(), game.away_club())
    } else if ga < gb {
        add_uefa_coefficient(b.nation().addr(), 2);
        (game.away_club(), game.home_club())
    } else {
        add_uefa_coefficient(a.nation().addr(), 1);
        add_uefa_coefficient(game.away_club().nation().addr(), 1);
        (Club(0), Club(0))
    };
    let _ = perdedor;
    let stage = game.stage_index() as i8;
    if stage > -1 && stage < 0xc {
        if !vencedor.is_null() {
            covered!("cpy_6 win bonus");
            european_cup_add_prize_money(european_cup_club_finance(vencedor.addr()), 0x30d40); // cpy6: the win prize
            european_cup_send_prize_money_news(this, vencedor, 0x30d40, game);
        } else {
            covered!("cpy_6 draw bonus");
            european_cup_add_prize_money(european_cup_club_finance(game.home_club().addr()), 0x186a0); // cpy6: the home side’s draw prize
            european_cup_add_prize_money(european_cup_club_finance(game.away_club().addr()), 0x186a0);
            european_cup_send_prize_money_news(this, game.home_club(), 0x186a0, game);
            european_cup_send_prize_money_news(this, game.away_club(), 0x186a0, game);
        }
    }
    if EUROPEAN_CUP_FIXTURE_DRY_RUN.load(Relaxed) {
        return;
    }
    exe::cup_process_fixture(this, game, arg);
}

/// Address of the club nation's UEFA coefficient word ([G_UEFA_SEEDING] + 18 x national-team +0x1df + 0xf); 0 if
/// missing.
pub(crate) unsafe fn nation_coefficient_word(club: Club) -> usize {
    let table = read_usize(G_UEFA_SEEDING);
    let nation = club.nation().addr();
    if table == 0 || nation == 0 {
        return 0;
    }
    let s = Club(exe::database_get_national_team(nation));
    if s.is_null() {
        return 0;
    }
    table.wrapping_add((s.euro_seeding() as i8 as isize * 18) as usize + uefa_seeding_nation::SEASON_POINTS)
}

/// Converts the three progress codes by stage (qualifying, phase 1, phase 2) and writes them to `.current_position()`,
/// `.best_position()` and `.worst_position()` of the club's competition stats entry.
/// `EuropeanCup::set_club_progress(club, stage, p1, p2, p3)` (the virtual +0x68, from the cup base
/// `record_team_progress`): converts the three progress codes by stage and writes them into the club's record in the
/// competition statistics (`exe::comp_stats_find_club_entry` on +8, without checking for null, as the original)
/// `.current_position()` ← p1, `.best_position()` ← p2, `.worst_position()` ← p3. Stage −1 (qualifying): 1 → 0x19 (p2:
/// 1), 17 → 0x21, 33 → 0x31, 47 → 0x3f; stage below 8 (signed): 1 and 2 → 1 (p3: 0xd), 3 → 0x11, 4 → 0x19; below 12: 1
/// and 2 → 1 (p3: 7), 3 → 9, 4 → 0xd; the other codes and the stages from 12 on pass through unchanged.
/// Original: `EuropeanCup::set_club_progress` (0x586c00, european_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn european_cup_set_club_progress(this: usize, club: usize, stage: u32, p1: u32, p2: u32, p3: u32) {
    let e = CompStatsClub(exe::comp_stats_find_club_entry(read_usize(this + 8), club));
    let (stage, p1, p2, p3) = (stage as u8 as i8, p1 as u8, p2 as u8, p3 as u8);
    let (c73, c74, c75) = if stage == -1 {
        let m = |p: u8, um: u8| match p {
            1 => um,
            17 => 0x21,
            33 => 0x31,
            47 => 0x3f,
            _ => p,
        };
        (m(p1, 0x19), m(p2, 1), m(p3, 0x19))
    } else if stage < 8 {
        let m = |p: u8, um: u8| match p {
            1 | 2 => um,
            3 => 0x11,
            4 => 0x19,
            _ => p,
        };
        (m(p1, 1), m(p2, 1), m(p3, 0xd))
    } else if stage < 0xc {
        let m = |p: u8, um: u8| match p {
            1 | 2 => um,
            3 => 9,
            4 => 0xd,
            _ => p,
        };
        (m(p1, 1), m(p2, 1), m(p3, 7))
    } else {
        (p1, p2, p3)
    };
    e.set_best_position(c74);
    e.set_current_position(c73);
    e.set_worst_position(c75);
}

/// Builds the round table: in the group stages, the 6-round schedule (phase 1 dates in September and October and phase
/// 2 from November to March, by half) with fixture 0 of each round empty; the qualifying rounds and the knockout as
/// cup rounds. Method +0x3c of the Champions League, SEH frame for the local dates with no destructor on the
/// normal path: `EuropeanCup::create_round_table(stage, &rounds, &id, &league)`, called from the group draws
/// (`draw_phase1_groups`, `draw_phase2_groups`) and the predicted positions (`european_cup_rank_teams`). In the group
/// stages (char 0..11, and the negatives below −1, which fall into the same branch): league (if requested) = 1, rounds
/// = 6, id = 0x43d + stage; the table of 6 rounds of 0x41 bytes (`exe::crt_malloc`(0x186); out of memory, the error box
/// at line 0x17a or 0x1aa and it returns 0); in the second phase, beforehand, the date of 1 March of the following year
/// moved to the Tuesday (`exe::date_date_549f70`), one day earlier (`exe::date_sub_days`, which writes its static date)
/// and the copy (`exe::date_operator_3d`), unused afterwards (the copy calls them the same way); the dates of
/// `GROUP_STAGE_DATES` (`exe::league_round_set_date` with the cup's year `.year()`) and fixture 0 of each round empty
/// (`exe::league_round_set_match_slot` with −1). The qualifying rounds (−1): `single_stage_round_table` with
/// `EUROPEAN_CUP_QUALIFYING_ROUNDS` (box line 0x12c). The knockout (12): league = 0, rounds = 3, id = 0, the table
/// (`exe::crt_malloc`(0x138); out of memory, the box at line 0x1db and 0) with `EUROPEAN_CUP_KNOCKOUT_ROUNDS` (the final's
/// venue 0x80 instead of 4 in 2000) and match-day slot 0 of each round cleared (`exe::cup_set_round_match_day`). Above
/// 12: 0 without writing. Returns the table.
/// Original: `EuropeanCup::create_round_table` (0x583c50, european_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn european_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, id: *mut i16, league: *mut i32) -> usize {
    let this = Cup(this);
    let f = stage as u8 as i8;
    if f == -1 {
        return single_stage_round_table(this, stage, rounds, id, league, &EUROPEAN_CUP_QUALIFYING_ROUNDS, 0x9c4900, 0x12c, "european cup qualifying round table");
    }
    if f > 0xc {
        return 0;
    }
    if f == 0xc {
        if !league.is_null() {
            *league = 0;
        }
        *rounds = 3;
        *id = 0;
        let t = exe::crt_malloc(0x138);
        if t == 0 {
            show_error_at(0x9c4900, 0x1db);
            return 0;
        }
        let year = this.year() as i32 as u32;
        let mut table = EUROPEAN_CUP_KNOCKOUT_ROUNDS;
        if year == 0x7d0 {
            table[2].game.5 = 0x80; // the 2000 final's venue
        }
        for (i, r) in table.iter().enumerate() {
            fra_cup_write_cup_round(t, i as u32, r, year);
            exe::cup_set_round_match_day(t, i as i32, 0, -1, -1, -1, 0); // the original clears it before the fields (no overlap)
        }
        return t;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 6;
    *id = (f as i16).wrapping_add(0x43d);
    let t = exe::crt_malloc(0x186);
    if t == 0 {
        show_error_at(0x9c4900, if f < 8 { 0x17a } else { 0x1aa });
        return 0;
    }
    let year = this.year() as u16 as u32;
    let half = if f < 8 {
        if f < 4 { 0 } else { 1 }
    } else {
        let copy: unsafe extern "thiscall" fn(*mut [u16; 4], *mut [u16; 4], usize) -> usize = core::mem::transmute(FN_DATE_OPERATOR_3D);
        let (mut d, mut t1, mut t2) = ([0u16; 4], [0u16; 4], [0u16; 4]);
        // simplification: the year + 1 goes in ax with the rest of eax in the high bytes; 0x549f70 reads the year as a word
        exe::date_date_549f70(&mut d, 1, 2, (year as u16).wrapping_add(1) as u32, 2);
        let r = exe::date_sub_days((&mut d) as *mut [u16; 4] as usize, (&mut t1) as *mut [u16; 4] as usize, 1);
        copy(&mut d, &mut t2, r);
        if f < 10 { 2 } else { 3 }
    };
    covered!("cqh_4 round fixtures");
    for &(i, day, mes, anos, semana) in GROUP_STAGE_DATES[half].iter() {
        exe::league_round_set_date(t, i, day, mes, anos, semana, 2, year, 0);
    }
    for r in 0..6 {
        exe::league_round_set_match_slot(t, r, 0, -1, -1, -1, 0);
    }
    t
}

/// The Champions League's three qualifying rounds (stage −1): draws in late June and July, two legs (+0x21 = 2).
pub(crate) const EUROPEAN_CUP_QUALIFYING_ROUNDS: [FraCupCupRound; 3] = [
    cql11r((0x1c, 5, 0, 2), (0xc, 6, 0, 2, 2, 0), 0xfa, (4, 0, 3), 8, (0x12, 9, 0x12, 0), (0, 2, 7), (0, 0, 0)),
    cql11r((0x1c, 5, 0, 2), (0x1a, 6, 0, 2, 2, 0), 0x104, (4, 0x400, 3), 8, (0x1c, 0xe, 0x13, 0x12), (0, 2, 7), (0, 0, 0)),
    cql11r((0x15, 6, 0, 4), (9, 7, 0, 2, 2, 0), 0x10e, (4, 0x400, 3), 8, (0x20, 0x10, 0x12, 0x25), (0, 2, 0xe), (0, 0, 0)),
];

/// The Champions League's knockout (stage 12): quarter-finals and semi-finals over two legs, the one-match final (venue
/// 4, 0x80 in 2000).
pub(crate) const EUROPEAN_CUP_KNOCKOUT_ROUNDS: [FraCupCupRound; 3] = [
    cql11r((0xf, 2, 1, 3), (4, 3, 1, 2, 2, 0), 0x78, (0, 0x200, 3), 8, (8, 4, 8, 0), (0, 2, 0xe), (0x186a00, 0, 0)),
    cql11r((0x14, 3, 1, 4), (2, 4, 1, 2, 2, 0), 0x82, (0, 0, 3), 8, (4, 2, 0, 0), (0, 2, 7), (0x1e8480, 0, 0)),
    cql11r((3, 4, 1, 3), (0x17, 4, 1, 2, 2, 4), 0x96, (0, 0x83, 0), 8, (2, 1, 0, 0), (0, 1, 0), (0, 0x3d0900, 0x30d400)),
];

/// The season turnover of the European Cup (the Champions League): last season's tables, entrant book and stages freed,
/// the season archived, the year moved on by one, the UEFA seeding's new season, the entrants and the qualifying entry
/// table collected, the round table and the tie tree rebuilt and the predicted positions.
///
/// `european_cup_free_season` with the entrant book (`cup::ENTRANT_BOOK`) and the stages (destroyed, then
/// `cup::CURRENT_STAGE` = −1); then `european_turnover_update_seeding`. Then, each with its own box (european_cup.cpp):
/// the entrants (`exe::europeancup_collect_entrants` EuropeanCup::collect_entrants, thiscall, ret 0) when it returns 0
/// (line 0x40c: here zero is the failure, not a negative value), the qualifying entry table
/// (`exe::europeancup_build_qualifying_entry_table`, thiscall, ret 0) when negative (line 0x413), the round table
/// (virtual `comp_vtable::SET_UP_RULES`, line 0x41a) and the tie tree (virtual `cup_vtable::MAP_FIXTURE_TREE`, line
/// 0x421) when negative. Finally the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), whose eax it
/// returns. After a box the copy returns 0 (the original returns the box's eax; the caller does not read it).
/// Original: `EuropeanCup::start_new_season` (0x584d60, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn european_cup_start_new_season(this: usize) -> u32 {
    use european_turnover_consts as et;
    let this = Cup(this);
    european_cup_free_season(this, true, true);
    european_turnover_update_seeding();
    covered!("mwg_9 european cup rollover");
    if exe::europeancup_collect_entrants(this) == 0 {
        show_error_at(et::EUROPEAN_CUP_CPP, 0x40c);
        return 0;
    }
    if exe::europeancup_build_qualifying_entry_table(this) < 0 {
        show_error_at(et::EUROPEAN_CUP_CPP, 0x413);
        return 0;
    }
    if call_cup_virtual(this, comp_vtable::SET_UP_RULES) < 0 {
        show_error_at(et::EUROPEAN_CUP_CPP, 0x41a);
        return 0;
    }
    if call_cup_virtual(this, cup_vtable::MAP_FIXTURE_TREE) < 0 {
        show_error_at(et::EUROPEAN_CUP_CPP, 0x421);
        return 0;
    }
    call_cup_virtual(this, comp_vtable::SET_PREDICTED_POSITIONS) as u32
}

/// Comparer for `european_cup_start_new_season`: only the original runs (it frees and rebuilds the cup); the year must
/// go up by one.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EUROPEAN_CUP_START_NEW_SEASON);
    compare_cup_new_season("european_cup_start_new_season", Cup(this), || o(this))
}

/// Rule: the Champions League news of a club's fate: in the qualifying rounds (stage −1), a club going through to
/// phase 1 gets its text and one dropping out goes to the UEFA Cup ("are entered for the UEFA Cup"), unless the round
/// is a base round 0xfa or 0x104 or there is a news object (then the generic news); in the first group phase (stages up
/// to 7) qualification uses the generic cup news and elimination sends the club to the UEFA Cup; in the second group
/// phase (stages 8 to 11) elimination is "knocked out of" the competition; the final stage (12) goes to the generic
/// news.
///
/// `EuropeanCup::build_fate_news_text(club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text)` (10 dwords, ret
/// 0x28). The UEFA Cup record is [`G_CLUB_COMP_TABLE`] + 0x6b × [`KEY_CLUB_COMP_UEFA_CUP`]; the competition's own is +4.
/// Stage −1: if the base round id of the fixture's round word +0x30 (comp_util_get_base_round_id
/// `FN_COMP_UTIL_GET_BASE_ROUND_ID`, cdecl, called twice) is 0xfa or 0x104, or `news` is set: the generic news (Comp
/// 0x48c6d0(this, club_id, outcome, −1, a4, fixture, a6, 0, a8, news, text), thiscall, ret 0x28); otherwise outcome 1:
/// the text 0x9c4a1c with the competition's short name (+0x38, byte +0x52) and its link; other outcomes: the text
/// 0x9c49c0 ("are entered for the UEFA CUP") with the UEFA Cup's short name and link. Stages below 8 (signed): outcome
/// 6, cdecl 0x4b4590(club_id, a4, competition, 6, news, text); 0xfe with `news`: the text 0x9c4940 with the
/// competition's name (+4, byte +0x37) and its link; 0xfe without: the UEFA Cup text 0x9c49c0, whose competition link
/// carries the UEFA Cup's name but the competition's own record as data (as the original). Stages 8 to 11: outcome 6 as
/// above; 0xfe with `news`: the text 0x987ae0 with the competition's name (+4, byte +0x37); without: the text 0x987a80
/// ("knocked out of") with its short name (+0x38, byte +0x52). Stage 12: the generic news with 0xc for the stage.
/// Anything else: nothing (`european_cup_fate_text` writes the texts).
/// Original: `EuropeanCup::build_fate_news_text` (0x584550, european_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn european_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let fixture = Fixture(fixture);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    let uefa = read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(KEY_CLUB_COMP_UEFA_CUP).wrapping_mul(0x6b));
    let generic = |s: i32| {
        let g: unsafe extern "thiscall" fn(usize, u32, u32, i32, u32, usize, u32, u32, u32, u32, usize) = core::mem::transmute(FN_COMP_BUILD_FATE_NEWS_TEXT);
        g(this, club_id, outcome, s, a4, fixture.addr(), a6, 0, a8, news, text);
    };
    let cup_news = || {
        let g: unsafe extern "C" fn(u32, u32, usize, i32, u32, usize) = core::mem::transmute(FN_COMP_UTIL_WRITE_GROUP_QUALIFY_NEWS);
        g(club_id, a4, comp, 6, news, text);
    };
    if f == -1 {
        let w = (fixture.round_name() as u16) as u32;
        if exe::comp_util_get_base_round_id(w) as u16 == 0xfa || exe::comp_util_get_base_round_id(w) as u16 == 0x104 || news != 0 {
            return generic(-1);
        }
        covered!("cqx_14 champions league qualifying text");
        if d == 1 {
            european_cup_fate_text(text, club_id, 0x9c4a1c, read_u8(comp + competition::SHORT_GENDER_NAME), comp + competition::SHORT_NAME, comp);
        } else {
            european_cup_fate_text(text, club_id, 0x9c49c0, read_u8(uefa + competition::SHORT_GENDER_NAME), uefa + competition::SHORT_NAME, uefa); // cqx14: dropped into the UEFA Cup
        }
    } else if f < 8 {
        if d == 6 {
            cup_news();
        } else if d == 0xfe {
            if news != 0 {
                european_cup_fate_text(text, club_id, 0x9c4940, read_u8(comp + competition::GENDER_NAME), comp + 4, comp);
            } else {
                european_cup_fate_text(text, club_id, 0x9c49c0, read_u8(uefa + competition::SHORT_GENDER_NAME), uefa + competition::SHORT_NAME, comp);
            }
        }
    } else if f < 0xc {
        if d == 6 {
            cup_news();
        } else if d == 0xfe {
            if news != 0 {
                european_cup_fate_text(text, club_id, 0x987ae0, read_u8(comp + competition::GENDER_NAME), comp + 4, comp);
            } else {
                european_cup_fate_text(text, club_id, 0x987a80, read_u8(comp + competition::SHORT_GENDER_NAME), comp + competition::SHORT_NAME, comp);
            }
        }
    } else if f == 0xc {
        generic(0xc);
    }
}

/// Comparer for `european_cup_build_fate_news_text`: on the paths that only write the text (`european_cup_fate_text`)
/// side by side with `compare_text_writer` (the original into the caller's Text, the copy into a local one); on the
/// paths of the generic news (0x48c6d0, 0x4b4590, which may also write the news object) only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_european_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let fixture = Fixture(fixture);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_EUROPEAN_CUP_BUILD_FATE_NEWS_TEXT);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let text_only = text != 0 && if f == -1 {
        let w = if !fixture.is_null() { (fixture.round_name() as u16) as u32 } else { 0 };
        !fixture.is_null() && news == 0 && exe::comp_util_get_base_round_id(w) as u16 != 0xfa && exe::comp_util_get_base_round_id(w) as u16 != 0x104
    } else {
        f < 0xc && d == 0xfe
    };
    if !text_only {
        return o(this, club_id, outcome, stage, a4, fixture.addr(), a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture.addr(), a6, a7, a8, news, text),
        |t| european_cup_build_fate_news_text(this, club_id, outcome, stage, a4, fixture.addr(), a6, a7, a8, news, t),
        || format!("european_cup_build_fate_news_text(club {}, outcome {}, stage {})", club_id, d, f));
}

/// The Champions League constructor: see `european_cup_constructor_body`.
/// Original: `EuropeanCup::EuropeanCup` (0x5837c0, european_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_european_cup(this: usize, year: u32, owner: usize) -> usize {
    european_cup_constructor_body(this, year, owner) // cqv9: the Champions League
}

/// Only the original (it allocates, draws and reads the save file), checking the plan
/// (`eng_auto_european_check_constructor_plan`).
pub(crate) unsafe extern "thiscall" fn compare_construct_european_cup(this: usize, year: u32, owner: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_EUROPEAN_CUP)(this, year, owner);
    let error = eng_auto_european_check_constructor_plan(this, r, year, owner, 0x96a1d0, &CHAMPIONS_LEAGUE_FIELDS, true);
    SCOREBOARD.record(error.is_none(), || format!("construct_european_cup({:#x}, {}, {:#x}): {}", this, year as u16, owner, error.clone().unwrap_or_default()));
    r
}

/// The first half of a European cup's season turnover: last season's tables freed, the stages destroyed (when asked),
/// the season archived and the year moved on by one.
///
/// `cup::SEASON_CLOSED` = 0; the team table (`cup::TEAM_TABLE`) freed (`exe::crt_free`, cdecl) and zeroed; with
/// `entrant_book`, the entrant book (`cup::ENTRANT_BOOK`) freed and zeroed; the round table (`cup::ROUND_TABLE`) freed
/// and zeroed; with tie tables (`cup::TIE_TABLES`), each of the `cup::ROUND_COUNT` rounds' (a signed word, read again on
/// each pass) freed and zeroed, then the array freed and zeroed. With `stages`, the stages 0..=`cup::CURRENT_STAGE`
/// (signed, read again on each pass) of `cup::STAGES` destroyed (virtual 0 with 1: the destructor that frees) and
/// `cup::CURRENT_STAGE` = −1. The season archived in the statistics (+8, when there:
/// `exe::comp_stats_archive_season_and_reset`(stats, 1), thiscall, ret 4); the year (`cup::YEAR`) up by one;
/// `cup::CURRENT_ROUND` = 0 and `cup::RUN_BY_STAGES` = 0. The frees keep the original's order (the allocator is
/// reproducible).
pub(crate) unsafe fn european_cup_free_season(cup: Cup, entrant_book: bool, stages: bool) {
    cup.set_season_closed(0);
    if cup.team_table() != 0 {
        exe::crt_free(cup.team_table());
        cup.set_team_table(0);
    }
    if entrant_book && cup.entrant_book() != 0 {
        exe::crt_free(cup.entrant_book());
        cup.set_entrant_book(0);
    }
    if cup.round_table() != 0 {
        exe::crt_free(cup.round_table());
        cup.set_round_table(0);
    }
    if cup.tie_tables() != 0 {
        let mut i = 0i32;
        while i < cup.round_count() as i32 {
            let p = read_usize(cup.tie_tables() + i as usize * 4);
            if p != 0 {
                exe::crt_free(p);
                write_usize(cup.tie_tables() + i as usize * 4, 0);
            }
            i += 1;
        }
        exe::crt_free(cup.tie_tables());
        cup.set_tie_tables(0);
    }
    if stages {
        let mut i = 0i32;
        while (cup.current_stage() as i32) >= 0 && i <= cup.current_stage() as i32 {
            let f = read_usize(cup.stages() + i as usize * 4);
            if f != 0 {
                let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f)));
                destroy(f, 1);
            }
            i += 1;
        }
        cup.set_current_stage(usize::MAX);
    }
    let stats = read_usize(cup.addr() + 8);
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    cup.set_year(cup.year().wrapping_add(1)); // mwg9: the next season's European cup
    cup.set_current_round(0);
    cup.set_run_by_stages(0);
}

/// The UEFA seeding's season update (when the seeding object exists): UefaSeeding::update_season(0)
/// (`exe::uefaseeding_update_season`, push 0; mov ecx, [`G_UEFA_SEEDING`] -> thiscall, ret 4).
pub(crate) unsafe fn european_turnover_update_seeding() {
    let seeding = read_usize(G_UEFA_SEEDING);
    if seeding != 0 {
        exe::uefaseeding_update_season(seeding, 0); // mwg9: the seeding's new season
    }
}

/// The news text "{club} ... {competition}" of the European Cup fates: the text (`exe::langlib_sprintf`(0xde1f64,
/// `format`, the club's byte +0x52 twice, `comp_byte` twice, the club's name +0x38, `comp_name`): 8 pushes; add esp,
/// 0x20 -> cdecl) set in `text` (Text::set_string 0x4ae660(text, 0xde1f64), thiscall, ret 4) with the club link
/// (Text::add_link 0x4ae8a0(text, club name, 0x7d5, club), thiscall, ret 0xc) and the competition link (exe::text_add_link(text, (/// `link_name`) as usize as *const u8, 0x7d0, `link_data`)).
pub(crate) unsafe fn european_cup_fate_text(text: usize, club_id: u32, format: usize, comp_byte: u8, comp_name: usize, link_data: usize) {
    let club = Club(read_usize(G_CLUB_TABLE).wrapping_add((club_id as usize).wrapping_mul(club::SIZE)));
    let b = club.short_gender_name() as i8 as i32;
    let k = comp_byte as i8 as i32;
    let sprintf: unsafe extern "C" fn(usize, usize, i32, i32, i32, i32, usize, usize) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    sprintf(0xde1f64, format, b, b, k, k, club.addr() + club::SHORT_NAME, comp_name);
    exe::text_set_string(text, (0xde1f64) as usize as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as usize as *const u8, 0x7d5, club); // cqx14: the club link
    exe::text_add_link(text, (comp_name) as usize as *const u8, 0x7d0, link_data);
}

/// The constructor of the Champions League, on the Cup base (`exe::new_cup`, thiscall, ret 0): the fixed fields (the
/// year in `cup::YEAR`, the vtable 0x96a1d0, `cup::CURRENT_ROUND` = 0, `cup::STAGE_INDEX` = `stage_index::MAIN`,
/// `cup::CURRENT_STAGE` = -1, `cup::STAGE_COUNT` = 0xd, the competition record in `league::COMPETITION`,
/// `cup::CLUB_SIDES` = 2 (clubs of several nations), +0x1c and +0x20 = -1, +0x52 = 3, 7 substitutes named, 3
/// substitutions allowed, `cup::IMPORTANCE_BIAS` = 0xa, discipline rule `EUROPE` (1), the stage array in `cup::STAGES`
/// (`exe::crt_malloc` of 0x34, cdecl, unchecked), `cup::STAGE_LABEL` = 0, `cup::RUN_BY_STAGES` = 0); if the saved state
/// loads (Cup::load_from_disk 0x51fc00: push 1; mov ecx, this -> thiscall, ret 4; returns != 0), returns this. On a new
/// cup, in order: the year's European seeding (`update_season`, 0x9035a0, on `G_UEFA_SEEDING` if there is one: push 0;
/// mov ecx -> thiscall, ret 4); the 71 entrants (`european_cup_collect_entrants`, 0x584fa0, thiscall, ret 0,
/// unchecked); the qualifying table (`build_qualifying_entry_table`, 0x584990, thiscall, ret 0; the box for line 0x74 if
/// it returns 0); the rounds (`eng_auto_european_create_rounds`); the tie tree (`map_fixture_tree`, 0x518790, thiscall,
/// ret 0; the box for line 0x82 if it returns 0); the statistics in `league::COMP_STATS` (the box for line 0x89 without
/// them); the final ranking (`european_cup_rank_teams`, 0x586900, thiscall, ret 0, unchecked). Every failing step shows
/// its box (`show_error_at`) and returns this. Returns this. Rule: type 2 (clubs of several nations); no prize fund
/// (`cup::PRIZE_FUND` stays as the base left it); 7 substitutes on the bench and 3 substitutions; discipline rule 1 [from
/// the competitions reference reading, section 2.1].
/// Original: `EuropeanCup::EuropeanCup` (0x5837c0, european_cup.cpp, thiscall, ret 8).
pub(crate) unsafe fn european_cup_constructor_body(this: usize, year: u32, owner: usize) -> usize {
    let this = League(this);
    let cup = Cup(this.addr());
    exe::new_cup(cup);
    write_u16(this.addr() + cup::YEAR, year as u16);
    write_usize(this.addr(), 0x96a1d0);
    cup.set_current_round(0x0);
    cup.set_stage_index(stage_index::MAIN);
    write_u32(this.addr() + cup::CURRENT_STAGE, 0xffffffff);
    write_u32(this.addr() + cup::STAGE_COUNT, 0xd);
    write_usize(this.addr() + league::COMPETITION, owner);
    cup.set_club_sides(0x2);
    this.set_upper_division_id(0xffffffffu32 as i32);
    this.set_lower_division_id((0xffffffff) as usize);
    this.set_squad_flags(0x3);
    cup.set_substitutes_named(0x7);
    cup.set_substitutions_allowed(0x3);
    cup.set_importance_bias(0xa);
    cup.set_discipline_index(discipline_rule::EUROPE);
    cup.set_stages(exe::crt_malloc(0x34));
    cup.set_stage_label(0x0);
    cup.set_run_by_stages(0x0);
    if exe::cup_load_from_disk(this, 1) != 0 {
        return this.addr();
    }
    covered!("cqv_9 champions league new");
    // the year's European seeding (UefaSeeding::update_season 0x9035a0: push 0; mov ecx, [G_UEFA_SEEDING] -> thiscall, ret 4)
    let s = read_usize(G_UEFA_SEEDING);
    if s != 0 {
        let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_UEFASEEDING_UPDATE_SEASON);
        f(s, 0);
    }
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_EUROPEANCUP_COLLECT_ENTRANTS);
    f(this.addr());
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_EUROPEANCUP_BUILD_QUALIFYING_ENTRY_TABLE);
    let r = f(this.addr());
    if r == 0 {
        show_error_at(0x9c4900, 0x74);
        return this.addr();
    }
    eng_auto_european_create_rounds(cup);
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_CUP_MAP_FIXTURE_TREE);
    let r = f(this.addr());
    if r == 0 {
        show_error_at(0x9c4900, 0x82);
        return this.addr();
    }
    if !eng_auto_european_create_comp_stats(this.addr()) {
        show_error_at(0x9c4900, 0x89);
        return this.addr();
    }
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_EUROPEANCUP_RANK_TEAMS);
    f(this.addr());
    this.addr()
}

/// The fixed fields the Champions League constructor writes on a new cup (offset, width, value).
pub(crate) const CHAMPIONS_LEAGUE_FIELDS: [(usize, u8, u32); 13] = [(0x1c, 4, 0xffffffff), (0x20, 4, 0xffffffff), (cup::STAGE_COUNT, 4, 0xd), (cup::CURRENT_STAGE, 4, 0xffffffff), (cup::CLUB_SIDES, 1, 0x2), (cup::STAGE_INDEX, 1, 0xff), (cup::SUBSTITUTES_NAMED, 1, 0x7), (cup::SUBSTITUTIONS_ALLOWED, 1, 0x3), (cup::DISCIPLINE_INDEX, 1, 0x1), (cup::IMPORTANCE_BIAS, 1, 0xa), (0x52, 1, 0x3), (cup::CURRENT_ROUND, 1, 0x0), (cup::RUN_BY_STAGES, 1, 0x0)];

/// Writes the headline or body of the story that a club will not sell a player (news 0xfbe): slots 0..3 the player,
/// 5 the club, 6 the wording and 7..10 the chairman (−1 in slot 7 when he is not quoted). The player's full name
/// (style 1) and short name (style 5) and, when quoted, the chairman's full name, each in 0x78 bytes; the text goes into
/// the shared buffer [`PRAISE_TEXT_BUFFER`] with the club's gender twice and short name first:
/// - headline: 0x9c4d00 ("<club> dismiss <player> transfer talk") with the short name;
/// - wording 0: with the chairman, 0x9c4ef4 (chairman, player) when his id is odd, otherwise 0x9c4df0 (player,
///   chairman, short name); without him 0x9c4d60 (player);
/// - wording 1: 0x9c5040 (chairman, player) or 0x9c4fb0 (player);
/// - any other wording: with the chairman, 0x9c52b8 with the gender of the club's stadium name, then the player, the
///   chairman, the short name and the stadium's name when the club has a stadium, otherwise 0x9c5184 (player,
///   chairman, short name); without him 0x9c5100 (player).
/// Links: both of the player's names to him (0x7d7, when he still bears the names), the chairman's name to him, and the
/// club's short name to the club (0x7d5).
/// Original: `news_not_for_sale_text` (0x587800, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_not_for_sale_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    exe::newsitem_get_slot(news, 4);
    let club = club_at(exe::newsitem_get_slot(news, 5) as i32 as isize);
    let wording = exe::newsitem_get_slot(news, 6);
    let chairman = NewsPerson::read(news, 7);
    let (mut full_buf, mut short_buf, mut chairman_buf) = ([0u8; 0x78], [0u8; 0x78], [0u8; 0x78]);
    let full = player.format(&mut full_buf, 1);
    let short = player.format(&mut short_buf, 5);
    let quoted = chairman.present();
    let chair = if quoted { chairman.format(&mut chairman_buf, 1) } else { chairman_buf.as_ptr() as usize };
    let g = club.short_gender_name() as i8 as i32;
    let club_name = club.addr() + club::SHORT_NAME;
    let out = PRAISE_TEXT_BUFFER;
    if body == 0 {
        story_lang!(out, 0x9c4d00, g, g, club_name, short); // "<club> dismiss <player> transfer talk"
    } else {
        covered!("sbD_1 not for sale text body");
        match wording {
            0 if quoted && (chairman.id as i32) % 2 != 0 => story_lang!(out, 0x9c4ef4, g, g, club_name, chair, full),
            0 if quoted => story_lang!(out, 0x9c4df0, g, g, club_name, full, chair, short),
            0 => story_lang!(out, 0x9c4d60, g, g, club_name, full),
            1 if quoted => story_lang!(out, 0x9c5040, g, g, club_name, chair, full),
            1 => story_lang!(out, 0x9c4fb0, g, g, club_name, full),
            _ if quoted => {
                let stadium = club.stadium();
                if !stadium.is_null() {
                    let sg = stadium.gender_name() as i8 as i32;
                    story_lang!(out, 0x9c52b8, g, g, sg, club_name, full, chair, short, stadium.name_addr());
                } else {
                    story_lang!(out, 0x9c5184, g, g, club_name, full, chair, short);
                }
            }
            _ => story_lang!(out, 0x9c5100, g, g, club_name, full),
        }
    }
    exe::text_set_string(text, out as *const u8);
    player.link(text, &[full, short], 0x7d7);
    if quoted {
        chairman.link(text, &[chair], 0x7d7);
    }
    exe::text_add_link(text, club_name as *const u8, 0x7d5, club);
}

/// Writes the headline or body of the dressing room unrest story (news 0xbc7): slots 0..3 the player, 4..7 the other
/// party, 8 the kind and 9 the wording, into the shared buffer [`PRAISE_TEXT_BUFFER`].
/// - Body, with both full names (style 1, 0x190 bytes): kind 0 (a feud) the player alone in 0x9c5678, 0x9c55f0 or
///   0x9c5574 by the wording 0, 1 or 2, otherwise 0x9c550c; kind 1 0x9c5708 (player, other); any other kind, by the
///   wording, 0 0x9c5a3c (100, player, other), 1 0x9c59a4, 2 0x9c592c, 3 0x9c58a8, 4 0x9c5800, otherwise 0x9c577c
///   (player, other). Links: each name to its person (0x7da, when the names still match).
/// - Headline, with the player's short name (style 5): kind 0 "<player> in training ground bust-up" (0x9c5408) for
///   the wording 0 or 1, otherwise "<player> voices his concern" (0x9c5448); kind 1 "<player> speaks out on feud"
///   (0x9c5480); any other kind "<player> voices concern" (0x9c54b8) for the wording 1, 2 or 3, otherwise
///   "Dressing room unrest reported" (0x9c54ec). Link: the name to the player.
/// Original: `news_dressing_room_unrest_text` (0x587e90, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_dressing_room_unrest_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    let out = PRAISE_TEXT_BUFFER;
    let mut player_buf = [0u8; 0x190];
    if body != 0 {
        let other = NewsPerson::read(news, 4);
        let kind = exe::newsitem_get_slot(news, 8);
        let wording = exe::newsitem_get_slot(news, 9);
        let mut other_buf = [0u8; 0x190];
        let a = player.format(&mut player_buf, 1);
        let b = other.format(&mut other_buf, 1);
        covered!("sbD_1 dressing room unrest text body");
        match kind {
            0 => {
                let template = match wording {
                    0 => 0x9c5678,
                    1 => 0x9c55f0,
                    2 => 0x9c5574,
                    _ => 0x9c550c,
                };
                story_lang!(out, template, a);
            }
            1 => story_lang!(out, 0x9c5708, a, b),
            _ if wording == 0 => story_lang!(out, 0x9c5a3c, 0x64, a, b),
            _ => {
                let template = match wording {
                    1 => 0x9c59a4,
                    2 => 0x9c592c,
                    3 => 0x9c58a8,
                    4 => 0x9c5800,
                    _ => 0x9c577c,
                };
                story_lang!(out, template, a, b);
            }
        }
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[a], 0x7da);
        other.link(text, &[b], 0x7da);
    } else {
        let kind = exe::newsitem_get_slot(news, 8);
        let wording = exe::newsitem_get_slot(news, 9);
        let a = player.format(&mut player_buf, 5);
        match kind {
            0 if wording == 0 || wording == 1 => story_lang!(out, 0x9c5408, a), // "<player> in training ground bust-up"
            0 => story_lang!(out, 0x9c5448, a),                                 // "<player> voices his concern"
            1 => story_lang!(out, 0x9c5480, a),                                 // "<player> speaks out on feud"
            _ if (1..=3).contains(&wording) => story_lang!(out, 0x9c54b8, a),   // "<player> voices concern"
            _ => story_lang!(out, 0x9c54ec),                                    // "Dressing room unrest reported"
        }
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[a], 0x7da);
    }
}

/// Writes the headline or body of the story that a player is unhappy with his role (news 0xbc8; slots 0..3 the player,
/// 5 whether he is transfer listed, read as a byte): the body 0x9c5b80 when he is listed, otherwise 0x9c5b00, with
/// his full name; the headline "<player> unhappy with role" (0x9c5ac8) with his short name (`player_story_text`).
/// Original: `news_unhappy_with_role_text` (0x5883f0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_unhappy_with_role_text(news: usize, body: u32, text: usize) {
    covered!("sbD_1 unhappy with role text");
    player_story_text(news, body, text, |listed| if listed as u8 != 0 { 0x9c5b80 } else { 0x9c5b00 }, 0x9c5ac8);
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_not_for_sale_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_NOT_FOR_SALE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_not_for_sale_text(news, body, t), || format!("news_not_for_sale_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_dressing_room_unrest_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_DRESSING_ROOM_UNREST_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_dressing_room_unrest_text(news, body, t), || format!("news_dressing_room_unrest_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_unhappy_with_role_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_UNHAPPY_WITH_ROLE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_unhappy_with_role_text(news, body, t), || format!("news_unhappy_with_role_text(body {})", body));
}

/// Writes the headline or body of the story that a player is unhappy with training (news 0xbcd; slots 0..3 the
/// player, 5 the drawn wording): the body 0x9c5ccc ("<player> is unhappy with his training schedule at the club.")
/// for a wording other than 0, otherwise 0x9c5c5c, with his full name; the headline "<player> unhappy with training"
/// (0x9c5c20) with his short name (`player_story_text`).
/// Original: `news_unhappy_with_training_text` (0x5886d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_unhappy_with_training_text(news: usize, body: u32, text: usize) {
    covered!("sbD_2 unhappy with training text");
    player_story_text(news, body, text, |wording| if wording != 0 { 0x9c5ccc } else { 0x9c5c5c }, 0x9c5c20);
}

/// Writes the headline or body of the story that two feuding players settled their differences (news 0xbca; slots
/// 0..3 the player, 4..7 the other): both names, full (style 1) in the body 0x9c5d8c or short (style 5) in the headline
/// "<player> and <other> settle differences" (0x9c5d28), the other's formatted first; the text into the shared buffer
/// [`PRAISE_TEXT_BUFFER`]; each name linked to its person (0x7da, when the names still match).
/// Original: `news_feud_settled_text` (0x5889e0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_feud_settled_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    let other = NewsPerson::read(news, 4);
    let style = if body != 0 { 1 } else { 5 };
    let (mut player_buf, mut other_buf) = ([0u8; 0x190], [0u8; 0x190]);
    let b = other.format(&mut other_buf, style);
    let a = player.format(&mut player_buf, style);
    let template = if body != 0 { 0x9c5d8c } else { 0x9c5d28 };
    covered!("sbD_2 feud settled text");
    story_lang!(PRAISE_TEXT_BUFFER, template, a, b);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    player.link(text, &[a], 0x7da);
    other.link(text, &[b], 0x7da);
}

/// Writes the headline or body of a coach's training report on a player (news 0x138d): slots 0..3 the player, 4..7
/// the reporting coach, 8 the assessment and 9 the kind (999 praise, otherwise criticism), into the shared buffer
/// [`PRAISE_TEXT_BUFFER`].
/// - Body, with both full names (style 1, 0x190 bytes, the coach's formatted first): praise, by the assessment, 0
///   0x9c5ea8 (100, coach, player), 1 0x9c5f64 (100, player, coach), otherwise 0x9c601c (coach, player); criticism,
///   by the assessment, 0 0x9c6454, 1 0x9c63b0, 2 0x9c62e0, 3 0x9c6234, 4 0x9c6154, otherwise 0x9c60d4, each with
///   (100, coach, player). Links: each name to its person (0x7da, when the names still match).
/// - Headline: when the player's id plus the assessment is even, "Training report from <coach>" (0x9c5e70) with
///   the coach's short name, linked to him; otherwise "<player> training report" (0x9c5e44) with the player's short
///   name, linked to him.
/// Original: `news_training_report_text` (0x588f00, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_training_report_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    let coach = NewsPerson::read(news, 4);
    let assessment = exe::newsitem_get_slot(news, 8);
    let praise = exe::newsitem_get_slot(news, 9) == 0x3e7;
    let out = PRAISE_TEXT_BUFFER;
    let (mut coach_buf, mut player_buf) = ([0u8; 0x190], [0u8; 0x190]);
    if body != 0 {
        let c = coach.format(&mut coach_buf, 1);
        let p = player.format(&mut player_buf, 1);
        covered!("sbD_2 training report text body");
        if praise {
            match assessment {
                0 => story_lang!(out, 0x9c5ea8, 0x64, c, p),
                1 => story_lang!(out, 0x9c5f64, 0x64, p, c),
                _ => story_lang!(out, 0x9c601c, c, p),
            }
        } else {
            let template = match assessment {
                0 => 0x9c6454,
                1 => 0x9c63b0,
                2 => 0x9c62e0,
                3 => 0x9c6234,
                4 => 0x9c6154,
                _ => 0x9c60d4,
            };
            story_lang!(out, template, 0x64, c, p);
        }
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[p], 0x7da);
        coach.link(text, &[c], 0x7da);
    } else if (assessment as i32).wrapping_add(player.id as i32) % 2 == 0 {
        let c = coach.format(&mut coach_buf, 5);
        story_lang!(out, 0x9c5e70, c); // "Training report from <coach>"
        exe::text_set_string(text, out as *const u8);
        coach.link(text, &[c], 0x7da);
    } else {
        let p = player.format(&mut player_buf, 5);
        story_lang!(out, 0x9c5e44, p); // "<player> training report"
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[p], 0x7da);
    }
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_unhappy_with_training_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_UNHAPPY_WITH_TRAINING_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_unhappy_with_training_text(news, body, t), || format!("news_unhappy_with_training_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_feud_settled_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_FEUD_SETTLED_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_feud_settled_text(news, body, t), || format!("news_feud_settled_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_training_report_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_TRAINING_REPORT_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_training_report_text(news, body, t), || format!("news_training_report_text(body {})", body));
}

/// Writes the headline or body of the story that a player credits his manager for his form (news 0xbde): slots 0..3
/// the player, 5 his fame (1 a local newspaper, otherwise a national one) and 6..9 the manager. Body: the template
/// 0x9c654c with (100, 0, 0, 100), the player's full name, the newspaper ("local"/"national", 0x9c666c/0x9c6640) and
/// the manager's full name, the player's name linked to him (0x7da, when the names still match). Headline:
/// "<player> thanks boss" (0x9c651c). The text goes into a frame buffer.
/// Original: `news_thanks_manager_text` (0x589480, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_thanks_manager_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c651c); // "<player> thanks boss"
        return;
    }
    let player = NewsPerson::read(news, 0);
    exe::newsitem_get_slot(news, 4);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    let m = manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c666c, 0x9c6640);
    covered!("sbD_3 thanks manager text body");
    story_lang!(out.as_mut_ptr(), 0x9c654c, 0x64, 0, 0, 0x64, p, paper, m);
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
}

/// Writes the headline or body of the story that a player is ecstatic at the win after a winless run (news 0xbe1):
/// slots 0..3 the player, 4 the club, 5 his fame, 6..9 the manager, 10 the opponent and 11 the length of the run.
/// Body: the run as a number (`FN_CRT_SPRINTF` "%d"), the player's and the manager's full names (the manager's is not
/// used) and the newspaper ("A local newspaper"/"A national newspaper", 0x9c6880/0x9c6844), then the template
/// 0x9c66d4 with the club's gender, short-name gender and the opponent's short-name gender (each twice), the
/// newspaper, the club's name, the player, the club's short name, the run and the opponent's short name. Links: the
/// player (0x7da, when the names still match), the club's short and long names to the club and the opponent's long
/// name to the opponent (0x7d5). Headline: "<player> ecstatic at turn of fortune" (0x9c6694). Frame buffers.
/// Original: `news_ecstatic_at_turnaround_text` (0x589880, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_ecstatic_at_turnaround_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c6694); // "<player> ecstatic at turn of fortune"
        return;
    }
    let player = NewsPerson::read(news, 0);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let opponent = club_at(exe::newsitem_get_slot(news, 10) as i32 as isize);
    let run = exe::newsitem_get_slot(news, 11);
    let mut number = [0u8; 0x64];
    story_crt!(number.as_mut_ptr(), 0x98806c, run); // "%d"
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c6880, 0x9c6844);
    let g = club.gender_name() as i8 as i32;
    let sg = club.short_gender_name() as i8 as i32;
    let og = opponent.short_gender_name() as i8 as i32;
    let club_short = club.addr() + club::SHORT_NAME;
    covered!("sbD_3 ecstatic at turnaround text body");
    story_lang!(out.as_mut_ptr(), 0x9c66d4, g, g, sg, sg, og, og, paper, club.name_addr(), p, club_short, number.as_ptr(), opponent.addr() + club::SHORT_NAME);
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
    exe::text_add_link(text, club_short as *const u8, 0x7d5, club);
    exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
    exe::text_add_link(text, opponent.name_addr() as *const u8, 0x7d5, opponent);
}

/// Writes the headline or body of the story that a player is pleased with his first-team chance (news 0xbe2): slots
/// 0..3 the player, 4 the club, 5 his fame, 6..9 the manager and 10 the drawn wording (0 at smaller clubs). Body, with
/// the player's and the manager's full names and the newspaper ("a local newspaper"/"a national newspaper",
/// 0x9c6b8c/0x9c6b50): a drawn wording, 0x9c6a1c with the club's gender twice, its name, the player, the newspaper and
/// the manager; otherwise 0x9c68f0 with the club's gender and short-name gender (each twice), its name, the player,
/// the newspaper and its short name. Links: the player (0x7da, when the names still match) and the club's short and
/// long names to the club (0x7d5). Headline: "<player> pleased to have his chance" (0x9c68b4). Frame buffers.
/// Original: `news_pleased_with_chance_text` (0x589d60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_pleased_with_chance_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c68b4); // "<player> pleased to have his chance"
        return;
    }
    let player = NewsPerson::read(news, 0);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let wording = exe::newsitem_get_slot(news, 10);
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    let m = manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c6b8c, 0x9c6b50);
    let g = club.gender_name() as i8 as i32;
    let club_short = club.addr() + club::SHORT_NAME;
    covered!("sbD_3 pleased with chance text body");
    if wording != 0 {
        story_lang!(out.as_mut_ptr(), 0x9c6a1c, g, g, club.name_addr(), p, paper, m);
    } else {
        let sg = club.short_gender_name() as i8 as i32;
        story_lang!(out.as_mut_ptr(), 0x9c68f0, g, g, sg, sg, club.name_addr(), p, paper, club_short);
    }
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
    exe::text_add_link(text, club_short as *const u8, 0x7d5, club);
    exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_thanks_manager_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_THANKS_MANAGER_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_thanks_manager_text(news, body, t), || format!("news_thanks_manager_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_ecstatic_at_turnaround_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_ECSTATIC_AT_TURNAROUND_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_ecstatic_at_turnaround_text(news, body, t), || format!("news_ecstatic_at_turnaround_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_pleased_with_chance_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_PLEASED_WITH_CHANCE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_pleased_with_chance_text(news, body, t), || format!("news_pleased_with_chance_text(body {})", body));
}

/// Writes the headline or body of the story that a player credits his manager for an award (news 0xbe3): slots 0..3
/// the player, 4 the club, 5 his fame, 6..9 the manager and 10 the award (a 101-byte record of
/// [`G_STAFF_COMP_TABLE`]). Body, with the player's and the manager's full names and the newspaper ("a local
/// newspaper"/"a national newspaper", 0x9c6b8c/0x9c6b50): the template 0x9c6c0c with the club's gender twice, 0 twice,
/// the award's name gender twice, the club's name, the player, the newspaper, the manager and the award's name; links:
/// the player (0x7da, when the names still match) and the club's name to the club (0x7d5). Headline: "<player>
/// acknowledges his manager's contribution" (0x9c6bc0). Frame buffers.
/// Original: `news_credits_manager_for_award_text` (0x58a210, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_credits_manager_for_award_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c6bc0); // "<player> acknowledges his manager's contribution"
        return;
    }
    let player = NewsPerson::read(news, 0);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let award = read_usize(G_STAFF_COMP_TABLE).wrapping_add((exe::newsitem_get_slot(news, 10) as usize).wrapping_mul(0x65));
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    let m = manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c6b8c, 0x9c6b50);
    let g = club.gender_name() as i8 as i32;
    let ag = read_u8(award + staff_comp::GENDER_NAME) as i8 as i32; // the award's name gender
    covered!("sbD_4 credits manager for award text body");
    story_lang!(out.as_mut_ptr(), 0x9c6c0c, g, g, 0, 0, ag, ag, club.name_addr(), p, paper, m, award + 4); // +4: the award's name
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
    exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
}

/// Writes the headline or body of the story of the FA fining a club for its disciplinary record (news 0x178c): slots
/// 0 the club, 1..4 the manager, 5 the nation, 6 the kind and 7 the amount. Always first the nation's adjective
/// (`exe::nation_get_nationality_adjective`, 0x78 bytes, style 9) and the amount for display
/// (`exe::cash_get_display_amount` with 6, `exe::cash_format_money` into 500 bytes).
/// - Body: the manager's full name is formatted but not used; kind 0, the template 0x9c6ee0 with the nation's, the
///   club's and the club's short-name genders (each twice), the adjective, the club's name, the amount and its short
///   name; another kind, 0x9c6dac with the club's, the nation's and the short-name genders (each twice), the club's
///   name, the amount, the adjective and the short name. Links: the club's short and long names to the club (0x7d5).
/// - Headline: "<nationality> FA impose fine on <club>" (0x9c6d48) with the nation's and the short-name genders
///   (each twice), the nation's nationality and the club's short name; link: the club's name to the club.
/// Frame buffers.
/// Original: `news_fa_disciplinary_fine_text` (0x58a660, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_fa_disciplinary_fine_text(news: usize, body: u32, text: usize) {
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let manager = NewsPerson::read(news, 1);
    let nation_id = exe::newsitem_get_slot(news, 5);
    let kind = exe::newsitem_get_slot(news, 6);
    let amount = exe::newsitem_get_slot(news, 7);
    let nation = Nation(read_usize(G_NATION_TABLE).wrapping_add((nation_id as usize).wrapping_mul(nation::SIZE)));
    let (mut adjective, mut money) = ([0u8; 0x78], [0u8; 0x1f4]);
    exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, 9);
    exe::cash_format_money(money.as_mut_ptr() as usize, 0x1f4, exe::cash_get_display_amount(&amount as *const u32, 6), 6);
    let ng = nation.gender_name() as i8 as i32;
    let sg = club.short_gender_name() as i8 as i32;
    let club_short = club.addr() + club::SHORT_NAME;
    let mut out = [0u8; 0x1378];
    let o = out.as_mut_ptr();
    if body != 0 {
        let mut name = [0u8; 0x190];
        manager.format(&mut name, 1);
        let g = club.gender_name() as i8 as i32;
        covered!("sbD_4 fa disciplinary fine text body");
        if kind == 0 {
            story_lang!(o, 0x9c6ee0, ng, ng, g, g, sg, sg, adjective.as_ptr(), club.name_addr(), money.as_ptr(), club_short);
        } else {
            story_lang!(o, 0x9c6dac, g, g, ng, ng, sg, sg, club.name_addr(), money.as_ptr(), adjective.as_ptr(), club_short);
        }
        exe::text_set_string(text, out.as_ptr());
        exe::text_add_link(text, club_short as *const u8, 0x7d5, club);
        exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
    } else {
        story_lang!(o, 0x9c6d48, ng, ng, sg, sg, nation.addr() + nation::NATIONALITY, club_short); // "<nationality> FA impose fine on <club>"
        exe::text_set_string(text, out.as_ptr());
        exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
    }
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_credits_manager_for_award_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_CREDITS_MANAGER_FOR_AWARD_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_credits_manager_for_award_text(news, body, t), || format!("news_credits_manager_for_award_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_fa_disciplinary_fine_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_FA_DISCIPLINARY_FINE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_fa_disciplinary_fine_text(news, body, t), || format!("news_fa_disciplinary_fine_text(body {})", body));
}

/// Creates the story that a club's scout watched a player (news 0xfbd) and sends it to the manager of the player's club.
///
/// `news_create_scout_watching_story(player, club)`: nothing without a player, a player sheet (`.player()`), a club job
/// (`.club_job()`) or a watching club. The draw (`exe::utils_random`(3)) comes first; then the news: the player
/// (`set_news_person_slots`, slots 0..3), the watching club's id (4), the player's club id (5) and the draw (6). Sent
/// only when the watching club is in season (`exe::club_is_in_season` with `G_CURRENT_DATE`), the player is not injured
/// (`exe::injury_get_player_injury` on `G_INJURY`, when there is one) and he has a selection slot (signed
/// `exe::tactics_find_selection_slot`(`G_TACTICS`, club, player, 0) not negative): to the player's club manager
/// (`post_story`). SEH frame for the local news, no destructor.
/// Original: `news_create_scout_watching_story` (0x587220, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_create_scout_watching_story(player: usize, club: usize) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || player.club_job().is_null() || club == 0 {
        return;
    }
    let draw = exe::utils_random(3);
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xfbd);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(club));
    set_news_slot(n, 5, read_u32(player.club_job().addr()));
    set_news_slot(n, 6, draw as u32);
    if exe::club_is_in_season(club, G_CURRENT_DATE) == 0 {
        return;
    }
    let injury = read_usize(G_INJURY);
    if injury != 0 && exe::injury_get_player_injury(injury, player) != 0 {
        return;
    }
    if (exe::tactics_find_selection_slot(read_usize(G_TACTICS), club, player, 0) as i8) < 0 {
        return;
    }
    covered!("cx04_7 scout watching story sent");
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Posts the dressing room unrest story (news 0xbc7) about a player and a team-mate or his manager to his club's manager.
///
/// `news_post_dressing_room_unrest(player, other, kind)`: nothing without a player, a player sheet or the other party;
/// with a club job, nothing unless a human manages that club (`exe::news_club_has_human_manager`). The news: the player
/// (slots 0..3), the other party (4..7), the kind (8, signed byte) and the wording (9): kind 0 `unrest_wording_feud`,
/// kind 2 `unrest_wording_manager`, any other kind a draw of 3. Sent to the player's club manager
/// (`post_story` with `.club_job()`, even when it is null). SEH frame for the local news.
/// Original: `news_post_dressing_room_unrest` (0x587c60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_dressing_room_unrest(player: usize, other: usize, kind: u32) {
    let (player, other) = (Staff(player), Staff(other));
    if player.is_null() || player.player().is_null() || other.is_null() {
        return;
    }
    if !player.club_job().is_null() && exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbc7);
    set_news_person_slots(n, 0, player);
    set_news_person_slots(n, 4, other);
    let kind = kind as u8;
    set_news_slot(n, 8, kind as i8 as i32 as u32);
    let wording = match kind {
        0 => unrest_wording_feud(player),
        2 => unrest_wording_manager(player, other),
        _ => exe::utils_random(3) as u32,
    };
    covered!("cx04_7 dressing room unrest story");
    set_news_slot(n, 9, wording);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Posts the story that a player is unhappy with his role (news 0xbc8) to his club's manager.
///
/// `news_post_player_unhappy_with_role(player, club)`: nothing without a player, a player sheet or a club; with a club
/// job, nothing unless a human manages it (`exe::news_club_has_human_manager`). The news: the player (slots 0..3), the
/// club's id (4) and whether he is transfer listed (5: 1 or 0, `exe::staff_is_transfer_listed`(player, 0)). Sent to
/// the player's club manager (`.club_job()`). SEH frame for the local news.
/// Original: `news_post_player_unhappy_with_role` (0x5882d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_unhappy_with_role(player: usize, club: usize) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || club == 0 {
        return;
    }
    if !player.club_job().is_null() && exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbc8);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(club));
    covered!("cx04_7 unhappy with role story");
    set_news_slot(n, 5, (exe::staff_is_transfer_listed(player, 0) != 0) as u32);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_create_scout_watching_story(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_CREATE_SCOUT_WATCHING_STORY);
    compare_story_post("news_create_scout_watching_story", || o(player, club), || news_create_scout_watching_story(player, club));
}

pub(crate) unsafe extern "C" fn compare_news_post_dressing_room_unrest(player: usize, other: usize, kind: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32)>(IDX_NEWS_POST_DRESSING_ROOM_UNREST);
    compare_story_post("news_post_dressing_room_unrest", || o(player, other, kind), || news_post_dressing_room_unrest(player, other, kind));
}

pub(crate) unsafe extern "C" fn compare_news_post_player_unhappy_with_role(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_PLAYER_UNHAPPY_WITH_ROLE);
    compare_story_post("news_post_player_unhappy_with_role", || o(player, club), || news_post_player_unhappy_with_role(player, club));
}

/// Posts the story that a player is unhappy with training (news 0xbcd) to his club's human manager.
///
/// `news_post_player_unhappy_with_training(player)`: nothing without a player, a player sheet, a club job or a human
/// manager at that club (`exe::news_club_has_human_manager`). The news: the player (slots 0..3), his club's id (4) and
/// a wording drawn among 3 (5). Sent to the player's club manager (`post_story`). SEH frame for the local news.
/// Original: `news_post_player_unhappy_with_training` (0x5885c0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_unhappy_with_training(player: usize) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || player.club_job().is_null() {
        return;
    }
    if exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbcd);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(player.club_job().addr()));
    covered!("cx04_8 unhappy with training story");
    set_news_slot(n, 5, exe::utils_random(3) as u32);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Posts the story that two feuding players settle their differences (news 0xbca) to the first player's human manager.
///
/// `news_post_feud_settled(player, other)`: nothing without a player and his sheet or the other player and his sheet;
/// with a club job, nothing unless a human manages that club. The news: the player (slots 0..3) and the other player
/// (4..7). Sent to the player's club manager (`.club_job()`, even when null). SEH frame for the local news.
/// Original: `news_post_feud_settled` (0x5888a0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_feud_settled(player: usize, other: usize) {
    let (player, other) = (Staff(player), Staff(other));
    if player.is_null() || player.player().is_null() || other.is_null() || other.player().is_null() {
        return;
    }
    if !player.club_job().is_null() && exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbca);
    set_news_person_slots(n, 0, player);
    covered!("cx04_8 feud settled story");
    set_news_person_slots(n, 4, other);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Posts an assistant's training report on a player (news 0x138d), praising or criticising him, to a club's manager.
///
/// `news_post_training_report(player, reporter, club, praise)`: nothing without a player and his sheet, a reporter with
/// a non-player sheet (`staff::NON_PLAYER`) or a club. The news: the player (slots 0..3) and the reporter (4..7); with
/// `praise`, a wording drawn among 2 (players over 24) or 3 (8) and 0x3e7 (9); otherwise
/// `training_report_assessment` (8) and 0 (9). Sent to `club`'s manager. SEH frame for the local news.
/// Original: `news_post_training_report` (0x588cd0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_training_report(player: usize, reporter: usize, club: usize, praise: u32) {
    let (player, reporter) = (Staff(player), Staff(reporter));
    if player.is_null() || player.player().is_null() || reporter.is_null() || reporter.non_player().addr() == 0 || club == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0x138d);
    set_news_person_slots(n, 0, player);
    set_news_person_slots(n, 4, reporter);
    let (wording, extra) = if praise != 0 {
        covered!("cx04_8 training report praise");
        (exe::utils_random(if (player.age() as i8) > 0x18 { 2 } else { 3 }) as u32, 0x3e7)
    } else {
        covered!("cx04_8 training report criticism");
        (training_report_assessment(player), 0)
    };
    set_news_slot(n, 8, wording);
    set_news_slot(n, 9, extra);
    post_story(n, StoryTo::Club(club));
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_player_unhappy_with_training(player: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize)>(IDX_NEWS_POST_PLAYER_UNHAPPY_WITH_TRAINING);
    compare_story_post("news_post_player_unhappy_with_training", || o(player), || news_post_player_unhappy_with_training(player));
}

pub(crate) unsafe extern "C" fn compare_news_post_feud_settled(player: usize, other: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_FEUD_SETTLED);
    compare_story_post("news_post_feud_settled", || o(player, other), || news_post_feud_settled(player, other));
}

pub(crate) unsafe extern "C" fn compare_news_post_training_report(player: usize, reporter: usize, club: usize, praise: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize, u32)>(IDX_NEWS_POST_TRAINING_REPORT);
    compare_story_post("news_post_training_report", || o(player, reporter, club, praise), || news_post_training_report(player, reporter, club, praise));
}

/// Writes which newspaper carries a player's story into `buf`: the `local` template or the `national` one, with the
/// empty string for its comment. Returns the buffer's address.
pub(crate) unsafe fn story_newspaper(buf: &mut [u8; 0x34], local: bool, local_template: usize, national_template: usize) -> usize {
    story_lang!(buf.as_mut_ptr(), if local { local_template } else { national_template }, EMPTY_STRING);
    buf.as_ptr() as usize
}

/// Writes the text of a story about one player (slots 0..3) into the shared buffer [`PRAISE_TEXT_BUFFER`]: the body
/// with the full name (style 1) and the template `body_template` chooses from slot 5, or the headline with the short
/// name (style 5) and `headline`; the name is linked to the player (0x7da).
pub(crate) unsafe fn player_story_text(news: usize, body: u32, text: usize, body_template: impl FnOnce(u32) -> usize, headline: usize) {
    let player = NewsPerson::read(news, 0);
    let mut name = [0u8; 0x190];
    if body != 0 {
        exe::newsitem_get_slot(news, 4);
        let template = body_template(exe::newsitem_get_slot(news, 5));
        let full = player.format(&mut name, 1);
        story_lang!(PRAISE_TEXT_BUFFER, template, full);
    } else {
        let short = player.format(&mut name, 5);
        story_lang!(PRAISE_TEXT_BUFFER, headline, short);
    }
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    player.link(text, &[name.as_ptr() as usize], 0x7da);
}

/// Writes a headline about one player (slots 0..3) into `out`: his short name (style 5) in `template`, set into the
/// Text and linked to him (0x7da, when he still bears the names).
pub(crate) unsafe fn player_headline_text(news: usize, text: usize, out: &mut [u8], template: usize) {
    let player = NewsPerson::read(news, 0);
    let mut name = [0u8; 0x190];
    let short = player.format(&mut name, 5);
    story_lang!(out.as_mut_ptr(), template, short);
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[short], 0x7da);
}

/// Builds a news item of `kind` in `item` (`exe::new_newsitem`(item, kind, 0)) and returns its address.
pub(crate) unsafe fn new_local_news(item: &mut [u32; LOCAL_NEWS_WORDS], kind: u32) -> usize {
    let n = item.as_mut_ptr() as usize;
    exe::new_newsitem(n, kind, 0);
    n
}

/// Sends a story built on the stack (`n`) where `to` says; in the comparer's rehearsal, keeps it instead.
pub(crate) unsafe fn post_story(n: usize, to: StoryTo) {
    if STORY_DRY_RUN.load(Relaxed) {
        let mut item = [0u8; 0xe0];
        core::ptr::copy_nonoverlapping(n as *const u8, item.as_mut_ptr(), 0xe0);
        let reach = match to {
            StoryTo::Club(_) => 0,
            StoryTo::Nation(_) => 2,
            StoryTo::All => 4,
        };
        *core::ptr::addr_of_mut!(STORY_PLANNED) = Some((reach, item));
        return;
    }
    let news = read_usize(G_NEWS);
    match to {
        StoryTo::Club(c) => exe::news_send_to_club_manager(news, n, c),
        StoryTo::Nation(x) => exe::news_send_to_nation_managers(news, n, x),
        StoryTo::All => exe::news_send_to_all_managers(news, n),
    };
}

/// The comparer of the story posters: the copy runs first as a rehearsal (`STORY_DRY_RUN`: it builds the story without
/// sending it; its draws not counted), then the generator is put back and the original runs. Must hold: the copy's
/// draws are the beginning of the original's (a holiday auto-reply may draw after the delivery); each human manager's
/// inbox (News +8: 12 bytes per human, ring start at +0, next slot at +4) that advanced received the copy's story (type
/// +0..4, data and date +5..0xd6, scope +0xde); with no story planned, no inbox advances.
pub(crate) unsafe fn compare_story_post(name: &str, original: impl FnOnce(), copy: impl FnOnce()) {
    let news = read_usize(G_NEWS);
    let inboxes = if news != 0 { read_usize(news + 8) } else { 0 };
    let before_inboxes: Vec<(i32, i32)> = if inboxes != 0 { (0..0x10).map(|k| (read_i32(inboxes + 12 * k), read_i32(inboxes + 12 * k + 4))).collect() } else { Vec::new() };
    let rng = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS.to_vec());
    *core::ptr::addr_of_mut!(STORY_PLANNED) = None;
    STORY_DRY_RUN.store(true, Relaxed);
    let (_, rr) = crate::rng::trace(|| crate::rng::without_counting(copy));
    STORY_DRY_RUN.store(false, Relaxed);
    let planned = (*core::ptr::addr_of_mut!(STORY_PLANNED)).take();
    rng.write_back();
    let (_, ro) = crate::rng::trace(original);
    let (mut delivered, mut same_story) = (0, true);
    let inboxes = if news != 0 { read_usize(news + 8) } else { 0 };
    if inboxes != 0 && before_inboxes.len() == 0x10 {
        for (k, &(start, slot)) in before_inboxes.iter().enumerate() {
            let e = inboxes + 12 * k;
            if read_i32(e + 4) == slot && read_i32(e) == start {
                continue;
            }
            delivered += 1;
            let v = if start == -1 { read_i32(e) } else { slot }; // the first news item opens the ring at the start
            let g = core::slice::from_raw_parts(read_usize(news).wrapping_add((v as usize).wrapping_mul(0xdf)) as *const u8, 0xdf);
            same_story &= match &planned {
                Some((reach, item)) => g[0..4] == item[0..4] && g[5..0xd6] == item[5..0xd6] && g[0xde] == *reach,
                None => false,
            };
        }
    }
    let same = ro.len() >= rr.len() && ro[..rr.len()] == rr[..] && same_story && (planned.is_some() || delivered == 0);
    SCOREBOARD.record(same, || format!("{}: original draws {:?} rust draws {:?}; planned {} delivered {} same story {}", name, ro, rr, planned.is_some(), delivered, same_story));
}

/// The wording of the dressing room unrest story (slot 9) for a feud of `kind` 0: a player of professionalism 1 has a
/// 3 in 4 chance of wording 0; below 5, a player who favours his club (`exe::staff_favours_club`) gets wording 0 with
/// a 1 in 4 chance, and then wording 1 with a 3 in 4 chance; above 15, wording 2 with a 3 in 4 chance; otherwise 3.
pub(crate) unsafe fn unrest_wording_feud(player: Staff) -> u32 {
    if player.professionalism() == 1 && exe::utils_random(4) != 0 {
        return 0;
    }
    if player.professionalism() < 5 {
        if exe::staff_favours_club(player, player.club_job()) != 0 && exe::utils_random(4) == 0 {
            return 0;
        }
        if player.professionalism() < 5 && exe::utils_random(4) != 0 {
            return 1;
        }
    }
    if player.professionalism() > 0xf && exe::utils_random(4) != 0 {
        return 2;
    }
    3
}

/// The wording of the dressing room unrest story for a dispute with the manager (`kind` 2): with professionalism above
/// 15, an other party of professionalism below 5 gives 0, then the player's work rate below 5 gives 1 and his teamwork
/// below 5 gives 2 (both read from the other party's player sheet when it has one); otherwise 3 + a draw of 3.
pub(crate) unsafe fn unrest_wording_manager(player: Staff, other: Staff) -> u32 {
    if player.professionalism() > 0xf {
        if other.professionalism() < 5 {
            return 0;
        }
        let sheet = other.player();
        if !sheet.is_null() {
            if sheet.work_rate() < 5 {
                return 1;
            }
            if sheet.teamwork() < 5 {
                return 2;
            }
        }
    }
    exe::utils_random(3) as u32 + 3
}

/// The assessment in a critical training report (slot 8), from the player's contract (`exe::contract_manager_get_contract`
/// on `G_CONTRACT_MANAGER`) and the squad status he deserves (`exe::contract_manager_get_deserved_squad_status`, signed
/// byte). Below 4: professionalism below a draw of 7 gives 0; ambition below a draw of 7 gives 1; under 21, pressure
/// below a draw of 8 gives 2; a grievance among 0x30321 (`contract::GRIEVANCES`) gives 3; otherwise 5 + a draw of 4.
/// Status 7: 4. Others: 3 with such a grievance, else 5. Defect of the original: a player without a contract
/// (get_contract 0) has his grievances read from address 0x45 (a crash); the copy does the same.
pub(crate) unsafe fn training_report_assessment(player: Staff) -> u32 {
    let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    let aggrieved = |c: usize| read_u32(c + contract::GRIEVANCES) & 0x30321 != 0;
    if contract == 0 {
        return if aggrieved(contract) { 3 } else { 5 };
    }
    let status = exe::contract_manager_get_deserved_squad_status(read_usize(G_CONTRACT_MANAGER), player, contract) as i8;
    if status < 4 {
        if (player.professionalism() as i32) < exe::utils_random(7) {
            return 0;
        }
        if (player.ambition() as i32) < exe::utils_random(7) {
            return 1;
        }
        if (player.age() as i8) < 0x15 && (player.pressure() as i32) < exe::utils_random(8) {
            return 2;
        }
        if aggrieved(contract) {
            return 3;
        }
        return exe::utils_random(4) as u32 + 5;
    }
    if status == 7 {
        return 4;
    }
    if aggrieved(contract) { 3 } else { 5 }
}

/// A person written into four slots of a news item (as `set_news_person_slots` writes him): the id and the three name
/// ids (first, second, common).
#[derive(Clone, Copy)]
pub(crate) struct NewsPerson {
    pub(crate) id: u32,
    pub(crate) names: [u32; 3],
}

impl NewsPerson {
    /// Reads the person from slots `first`..`first + 3` of the news item (`exe::newsitem_get_slot`).
    pub(crate) unsafe fn read(news: usize, first: u32) -> Self {
        let slot = |k: u32| exe::newsitem_get_slot(news, k);
        NewsPerson { id: slot(first), names: [slot(first + 1), slot(first + 2), slot(first + 3)] }
    }

    /// Whether a person is there: the stories write −1 into the id slot for nobody.
    pub(crate) fn present(self) -> bool {
        self.id as i32 > -1
    }

    /// Formats the name into `buf` (`exe::database_format_name_from_ids`, room for the whole buffer): style 1 the full
    /// name, 5 the short one. Returns the buffer's address.
    pub(crate) unsafe fn format(self, buf: &mut [u8], style: u32) -> usize {
        exe::database_format_name_from_ids(self.names[0], self.names[1], self.names[2], buf.as_mut_ptr(), buf.len() as u32, style, self.id);
        buf.as_ptr() as usize
    }

    /// Links each of the formatted names to the person (`exe::text_add_link` with `kind`) when he still bears the names
    /// (`exe::database_staff_matches_names`).
    pub(crate) unsafe fn link(self, text: usize, names: &[usize], kind: u32) {
        let person = staff_at(self.id as i32 as isize);
        if exe::database_staff_matches_names(person, self.names[0], self.names[1], self.names[2], 0usize) != 0 {
            for &name in names {
                exe::text_add_link(text, name as *const u8, kind, person);
            }
        }
    }
}

/// The size of a news item built on the stack (NewsItem::NewsItem, the frames' 0xe0 bytes).
pub(crate) const LOCAL_NEWS_WORDS: usize = 0x38;

/// Where a story goes: the club's manager (`exe::news_send_to_club_manager`, club scope 0), the nation's managers
/// (`exe::news_send_to_nation_managers`, scope 2) or every manager (`exe::news_send_to_all_managers`, scope 4).
#[derive(Clone, Copy)]
pub(crate) enum StoryTo {
    Club(usize),
    Nation(usize),
    All,
}

/// The rehearsal of the story posters' comparer: the copy builds the news item but, instead of sending it, keeps it with
/// its scope in `STORY_PLANNED`.
pub(crate) static STORY_DRY_RUN: AtomicBool = AtomicBool::new(false);

pub(crate) static mut STORY_PLANNED: Option<(u8, [u8; 0xe0])> = None;

/// Destroys the Champions League: the vtable 0x96a1d0 back, the team table and the round table freed, each round's tie
/// array (`cup::TIE_TABLES`, `cup::ROUND_COUNT` of them) and the array freed (all left as they are); then every stage
/// up to the current one (`cup::CURRENT_STAGE`) destroyed (virtual slot 0 with 1) and the stage vector freed and
/// cleared; the statistics destroyed; then the Cup base (`exe::drop_cup`). Unlike the national cups
/// (`drop_national_cup`), the Champions League owns its group stages.
/// Original: `EuropeanCup::~EuropeanCup` (0x583a00, european_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_european_cup(this: usize) {
    let cup = Cup(this);
    write_usize(this, 0x96a1d0); // the Champions League vtable
    for table in [cup.team_table(), cup.round_table()] {
        if table != 0 {
            exe::crt_free(table);
        }
    }
    let ties = cup.tie_tables();
    if ties != 0 {
        let mut r = 0i32;
        while r < cup.round_count() as i32 {
            let round = read_usize(ties + 4 * r as usize);
            if round != 0 {
                exe::crt_free(round);
            }
            r += 1;
        }
        exe::crt_free(cup.tie_tables());
    }
    let mut k = 0i32;
    while k <= cup.current_stage() as i32 {
        let stage = read_usize(cup.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage)));
            destroy(stage, 1);
        }
        k += 1;
    }
    if cup.stages() != 0 {
        exe::crt_free(cup.stages());
        cup.set_stages(0);
    }
    delete_comp_stats(League(this).comp_stats());
    exe::drop_cup(this);
}

/// Writes the name of a club's progress in the Champions League into `buf`: in a group stage of phase 1 or 2 (the parent
/// stage of `round`, `exe::comp_util_get_parent_stage_id`, 0x449 or 0x44a), "Qualified From Phase 1/2" (with the
/// competition's name gender, byte +0x37 of `comp`) when `status` is 0, 6, 7 or 8, otherwise "Phase 1/2 Group Stage";
/// elsewhere "Winners" for status 1; with no round nor sub-round, "Runners Up" for status 2 and "Third Placed" for
/// status 3; otherwise the stage and round names (`exe::comp_util_format_stage_round_name`(round, sub_round, buf, size,
/// 0)). The texts are translated (`FN_LANGLIB_SPRINTF`). A buffer under 30 bytes shows the european_cup.cpp box (line
/// 0x950) and writes nothing. Returns what the writer returned (the original leaves it in eax; 0 after the box).
/// Original: `EuropeanCup::write_progress_text` (0x586fa0, european_cup.cpp, thiscall, ret 0x18; `this` is not used).
pub(crate) unsafe extern "thiscall" fn european_cup_write_progress_text(_this: usize, buf: usize, size: i32, round: u32, sub_round: u32, status: u32, comp: usize) -> i32 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if size < 0x1e {
        show_error_at(0x9c4900, 0x950); // european_cup.cpp
        return 0;
    }
    let (round, sub_round, status) = (round as u16 as i16 as i32, sub_round as u16 as i16 as i32, status as u8);
    let qualified = matches!(status, 0 | 6 | 7 | 8);
    if exe::comp_util_get_parent_stage_id(round) == 0x449 {
        covered!("cx04_1 champions league phase 1 progress");
        // the competition name's gender (+0x37), read only when qualified
        return if qualified { format(buf, 0x9c4aac, read_u8(comp + competition::GENDER_NAME) as i8 as i32, 0xad9c64usize) } else { format(buf, 0x9a6790) }; // "Qualified From Phase 1" / "Phase 1 Group Stage"
    }
    if exe::comp_util_get_parent_stage_id(round) == 0x44a {
        return if qualified { format(buf, 0x9c4a84, read_u8(comp + competition::GENDER_NAME) as i8 as i32, 0xad9c64usize) } else { format(buf, 0x9a677c) }; // "Qualified From Phase 2" / "Phase 2 Group Stage"
    }
    if status == 1 {
        return format(buf, 0x99b7d0); // "Winners"
    }
    if round == 0 && sub_round == 0 {
        if status == 2 {
            return format(buf, 0x99b7c4); // "Runners Up"
        }
        if status == 3 {
            return format(buf, 0x99b7b4); // "Third Placed"
        }
    }
    exe::comp_util_format_stage_round_name(round, sub_round, buf, size as u32, 0)
}

/// Comparer for `european_cup_write_progress_text`: the original into the caller's buffer, the copy into a local one of
/// the same size (up to 4 KB) side by side; the texts must match. Below 30 bytes (the box) only the original.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_write_progress_text(this: usize, buf: usize, size: i32, round: u32, sub_round: u32, status: u32, comp: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32, u32, u32, usize) -> i32>(IDX_EUROPEAN_CUP_WRITE_PROGRESS_TEXT);
    let r = o(this, buf, size, round, sub_round, status, comp);
    if size < 0x1e || buf == 0 {
        return r;
    }
    let mut local = vec![0u8; (size as usize).min(0x1000)];
    european_cup_write_progress_text(this, local.as_mut_ptr() as usize, local.len() as i32, round, sub_round, status, comp);
    let c = |p: *const u8| core::ffi::CStr::from_ptr(p as *const core::ffi::c_char).to_bytes().to_vec();
    let (mo, mr) = (c(buf as *const u8), c(local.as_ptr()));
    SCOREBOARD.record(mo == mr, || format!("european_cup_write_progress_text(round {:#x}, sub {:#x}, status {}): original {:?} rust {:?}", round as u16, sub_round as u16, status as u8, String::from_utf8_lossy(&mo), String::from_utf8_lossy(&mr)));
    r
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_european_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_EUROPEAN_CUP)(this)
}

/// The scalar deleting destructor of the European Cup: `EuropeanCup::~EuropeanCup` (0x583a00),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `EuropeanCup::scalar_deleting_destructor` (0x5839e0, european_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_european_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x583a00)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_european_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_EUROPEAN_CUP)(this, flags)
}

/// Posts the story that a player credits his manager for his form this season (news 0xbde) to the club's manager.
///
/// `news_post_player_thanks_manager(player, club)`: nothing unless `club_player_story_ready`. The news
/// (`club_player_story`) is sent to `club`'s manager. SEH frame for the local news.
/// Original: `news_post_player_thanks_manager` (0x589300, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_thanks_manager(player: usize, club: usize) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_9 player thanks manager story");
    let n = club_player_story(&mut item, 0xbde, player, club);
    post_story(n, StoryTo::Club(club.addr()));
}

/// Posts the story that a player is ecstatic at his club's win after a run without one (news 0xbe1) to the club's
/// manager.
///
/// `news_post_player_ecstatic_at_turnaround(player, club, opponent, run)`: nothing unless `club_player_story_ready` and
/// an opponent. The news (`club_player_story`) with the opponent's id (10) and the length of the run (11), sent to
/// `club`'s manager. SEH frame for the local news.
/// Original: `news_post_player_ecstatic_at_turnaround` (0x5896d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_ecstatic_at_turnaround(player: usize, club: usize, opponent: usize, run: u32) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) || opponent == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_9 player ecstatic story");
    let n = club_player_story(&mut item, 0xbe1, player, club);
    set_news_slot(n, 0xa, read_u32(opponent));
    set_news_slot(n, 0xb, run);
    post_story(n, StoryTo::Club(club.addr()));
}

/// Posts the story that a player is pleased with his first-team chance (news 0xbe2) to the club's manager.
///
/// `news_post_player_pleased_with_chance(player, club)`: nothing unless `club_player_story_ready`. The news
/// (`club_player_story`) with a wording (10): a draw of 2 at clubs of reputation above 6250 (`.reputation()`), else 0;
/// sent to `club`'s manager. SEH frame for the local news.
/// Original: `news_post_player_pleased_with_chance` (0x589bc0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_pleased_with_chance(player: usize, club: usize) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_9 player pleased with chance story");
    let n = club_player_story(&mut item, 0xbe2, player, club);
    set_news_slot(n, 0xa, if club.reputation() > 0x186a { exe::utils_random(2) as u32 } else { 0 });
    post_story(n, StoryTo::Club(club.addr()));
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_player_thanks_manager(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_PLAYER_THANKS_MANAGER);
    compare_story_post("news_post_player_thanks_manager", || o(player, club), || news_post_player_thanks_manager(player, club));
}

pub(crate) unsafe extern "C" fn compare_news_post_player_ecstatic_at_turnaround(player: usize, club: usize, opponent: usize, run: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize, u32)>(IDX_NEWS_POST_PLAYER_ECSTATIC_AT_TURNAROUND);
    compare_story_post("news_post_player_ecstatic_at_turnaround", || o(player, club, opponent, run), || news_post_player_ecstatic_at_turnaround(player, club, opponent, run));
}

pub(crate) unsafe extern "C" fn compare_news_post_player_pleased_with_chance(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_PLAYER_PLEASED_WITH_CHANCE);
    compare_story_post("news_post_player_pleased_with_chance", || o(player, club), || news_post_player_pleased_with_chance(player, club));
}

/// Posts the story that a player credits his manager for an award he won (news 0xbe3) to the club's manager.
///
/// `news_post_player_credits_manager_for_award(player, club, award)`: nothing unless `club_player_story_ready` and an
/// award. The news (`club_player_story`) with the award's id (10), sent to `club`'s manager. SEH frame for the local
/// news.
/// Original: `news_post_player_credits_manager_for_award` (0x58a070, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_credits_manager_for_award(player: usize, club: usize, award: usize) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) || award == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_10 award credit story");
    let n = club_player_story(&mut item, 0xbe3, player, club);
    set_news_slot(n, 0xa, read_u32(award));
    post_story(n, StoryTo::Club(club.addr()));
}

/// Posts the story that the national FA fines a club for its disciplinary record (news 0x178c).
///
/// `news_post_fa_disciplinary_fine(club, kind, amount)`: nothing without a club, its nation or its manager. The news:
/// the club's id (slot 0), the manager (1..4; −1 in all four when there is none, a branch the check above makes
/// unreachable), the nation's id (5), the kind (6, signed byte) and the amount (7). With a kind and a club of
/// reputation above 4750 (`.reputation()`) it goes to the nation's managers, otherwise to the club's manager. SEH frame
/// for the local news.
/// Original: `news_post_fa_disciplinary_fine` (0x58a4d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_fa_disciplinary_fine(club: usize, kind: u32, amount: u32) {
    let club = Club(club);
    if club.is_null() || club.nation().addr() == 0 || club.manager().addr() == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0x178c);
    set_news_slot(n, 0, read_u32(club.addr()));
    let manager = club.manager().addr();
    if manager != 0 {
        set_news_person_slots(n, 1, Staff(manager));
    } else {
        for k in 1..=4 {
            set_news_slot(n, k, u32::MAX);
        }
    }
    let nation = club.nation().addr();
    set_news_slot(n, 5, read_u32(nation));
    let kind = kind as u8;
    set_news_slot(n, 6, kind as i8 as i32 as u32);
    set_news_slot(n, 7, amount);
    if kind != 0 && club.reputation() > 0x128e {
        covered!("cx04_10 fa fine story to the nation");
        post_story(n, StoryTo::Nation(club.nation().addr()));
    } else {
        covered!("cx04_10 fa fine story to the club");
        post_story(n, StoryTo::Club(club.addr()));
    }
}

/// Posts the FIFA transfer system change story, or the earlier one of clubs rushing to renew contracts (news 0xfc1,
/// slot 0 the kind as a signed byte), to every manager. SEH frame for the local news.
/// Original: `news_post_transfer_system_change` (0x58a890, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_transfer_system_change(kind: u32) {
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xfc1);
    covered!("cx04_10 transfer system story");
    set_news_slot(n, 0, kind as u8 as i8 as i32 as u32);
    post_story(n, StoryTo::All);
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_player_credits_manager_for_award(player: usize, club: usize, award: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize)>(IDX_NEWS_POST_PLAYER_CREDITS_MANAGER_FOR_AWARD);
    compare_story_post("news_post_player_credits_manager_for_award", || o(player, club, award), || news_post_player_credits_manager_for_award(player, club, award));
}

pub(crate) unsafe extern "C" fn compare_news_post_fa_disciplinary_fine(club: usize, kind: u32, amount: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, u32)>(IDX_NEWS_POST_FA_DISCIPLINARY_FINE);
    compare_story_post("news_post_fa_disciplinary_fine", || o(club, kind, amount), || news_post_fa_disciplinary_fine(club, kind, amount));
}

pub(crate) unsafe extern "C" fn compare_news_post_transfer_system_change(kind: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_NEWS_POST_TRANSFER_SYSTEM_CHANGE);
    compare_story_post("news_post_transfer_system_change", || o(kind), || news_post_transfer_system_change(kind));
}

/// Posts the story that a club receives an insurance payout after a player retires early through injury (news 0xfc2)
/// to the club's manager: the player (slots 0..3), the amount (4) and the club's id (5); no checks. SEH frame for the
/// local news.
/// Original: `news_post_insurance_payout` (0x58a980, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_insurance_payout(club: usize, player: usize, amount: u32) {
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xfc2);
    set_news_person_slots(n, 0, Staff(player));
    covered!("cx04_11 insurance payout story");
    set_news_slot(n, 4, amount);
    set_news_slot(n, 5, read_u32(club));
    post_story(n, StoryTo::Club(club));
}

/// Comparer of the story poster (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_insurance_payout(club: usize, player: usize, amount: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32)>(IDX_NEWS_POST_INSURANCE_PAYOUT);
    compare_story_post("news_post_insurance_payout", || o(club, player, amount), || news_post_insurance_payout(club, player, amount));
}

/// Writes the headline or body of the scout watching story (news 0xfbd): slots 0..3 the player (id and name ids), 4
/// the watching club, 6 the wording. Body: the player's full name (`exe::database_format_name_from_ids`, 0x190 bytes,
/// style 1) and, by the wording, 0 the template 0x9c4b04, 1 0x9c4b9c, others 0x9c4c50, each with the club's short name
/// and its gender (`FN_LANGLIB_SPRINTF` into the shared buffer 0xde1f64, with 100 among the arguments as the original
/// passes it); then the name's link to the player (0x7d7, when the names still match, `exe::database_staff_matches_names`)
/// and the club's (0x7d5). Headline: "<player> watched" (0x9c4ad4) with the short name (style 5), linked to the player's
/// contract (0x7da).
/// Original: `news_write_scout_watching_text` (0x587370, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_write_scout_watching_text(news: usize, body: u32, text: usize) {
    let slot = |k: i8| exe::newsitem_get_slot(news, k as u32);
    let mut name = [0u8; 0x190];
    let nm = name.as_ptr() as usize;
    let (id, names) = (slot(0), [slot(1), slot(2), slot(3)]);
    let club_id = slot(4);
    slot(5);
    let wording = slot(6);
    if body != 0 {
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 1, id);
        let club = club_at(club_id as i32 as isize);
        let g = club.short_gender_name() as i8 as i32;
        let format = match wording {
            0 => 0x9c4b04,
            1 => 0x9c4b9c,
            _ => 0x9c4c50,
        };
        covered!("cx04_12 scout watching text body");
        story_lang!(PRAISE_TEXT_BUFFER, format, g, g, 0x64, club.addr() + club::SHORT_NAME, nm);
        exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
        link_story_person(text, nm, id, names, 0x7d7);
        exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    } else {
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 5, id);
        story_lang!(PRAISE_TEXT_BUFFER, 0x9c4ad4, nm); // "<player> watched"
        exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
        link_story_person(text, nm, id, names, 0x7da);
    }
}

/// Writes the headline or body of the transfer system story (news 0xfc1, slot 0 the kind): kind not 0, the FIFA
/// transfer system change (headline 0x9c7034, body 0x9c71b4); kind 0, the clubs rushing to renew contracts (headline
/// 0x9c7010, body 0x9c705c). Formatted (`FN_LANGLIB_SPRINTF`) into a frame buffer and set into the Text.
/// Original: `news_transfer_system_change_text` (0x58a900, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_transfer_system_change_text(news: usize, body: u32, text: usize) {
    let change = exe::newsitem_get_slot(news, 0) != 0;
    let format = match (body != 0, change) {
        (true, true) => 0x9c71b4,
        (true, false) => 0x9c705c,
        (false, true) => 0x9c7034,   // "FIFA announce transfer system change"
        (false, false) => 0x9c7010, // "Clubs desperate to renew contracts"
    };
    covered!("cx04_12 transfer system text");
    let mut buf = [0u8; 0x1388];
    story_lang!(buf.as_mut_ptr() as usize, format);
    exe::text_set_string(text, buf.as_ptr());
}

/// Writes the headline or body of the insurance payout story (news 0xfc2): slots 0..3 the player, 4 the amount, 5 the
/// club. Body: the amount for display (`exe::cash_get_display_amount` with 6, `exe::cash_format_money` into 100 bytes),
/// the player's full name (0x190, style 1) and the template 0x9c7334 with the club's short name and gender, 100, the
/// amount and the name; links: the name to the player (0x7d7, when the names match) and, for a club id above −1, the
/// club's long name (`club::NAME`) to the club (0x7d5). Headline: the template 0x9c72cc with the club's short name and
/// the player's short name (style 5), and the player's link. Defect of the original: the name is formatted with room
/// for 0x190 bytes into a frame buffer that the amount's text follows after 100 bytes (harmless for real names).
/// Original: `news_insurance_payout_text` (0x58aa60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_insurance_payout_text(news: usize, body: u32, text: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (id, names) = (slot(0), [slot(1), slot(2), slot(3)]);
    let amount = slot(4);
    let club_id = slot(5) as i32;
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    let mut name = [0u8; 0x190];
    let nm = name.as_ptr() as usize;
    let mut out = [0u8; 0x1400];
    let o = out.as_mut_ptr() as usize;
    if body != 0 {
        covered!("cx04_12 insurance payout text body");
        let mut money = [0u8; 0x64];
        exe::cash_format_money(money.as_mut_ptr() as usize, 0x64, exe::cash_get_display_amount(&amount as *const u32, 6), 6);
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 1, id);
        story_lang!(o, 0x9c7334, g, g, 0x64, club.addr() + club::SHORT_NAME, money.as_ptr() as usize, nm);
        exe::text_set_string(text, out.as_ptr());
        link_story_person(text, nm, id, names, 0x7d7);
        if club_id > -1 {
            exe::text_add_link(text, (club.addr() + club::NAME) as *const u8, 0x7d5, club);
        }
    } else {
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 5, id);
        story_lang!(o, 0x9c72cc, g, g, club.addr() + club::SHORT_NAME, nm);
        exe::text_set_string(text, out.as_ptr());
        link_story_person(text, nm, id, names, 0x7d7);
    }
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_write_scout_watching_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_WRITE_SCOUT_WATCHING_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_write_scout_watching_text(news, body, t), || format!("news_write_scout_watching_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_transfer_system_change_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_TRANSFER_SYSTEM_CHANGE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_transfer_system_change_text(news, body, t), || format!("news_transfer_system_change_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_insurance_payout_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_INSURANCE_PAYOUT_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_insurance_payout_text(news, body, t), || format!("news_insurance_payout_text(body {})", body));
}

/// Whether a player-and-manager story can be told: a player with a player sheet and a nation (`staff::NATION`), and a
/// club with a nation, a stadium with a city (`stadium::CITY`) and a manager.
pub(crate) unsafe fn club_player_story_ready(player: Staff, club: Club) -> bool {
    !player.is_null() && !player.player().is_null() && player.nation().addr() != 0 && !club.is_null()
        && club.nation().addr() != 0 && club.stadium().addr() != 0
        && read_usize(club.stadium().addr() + stadium::CITY) != 0 && club.manager().addr() != 0
}

/// Builds a player-and-manager story of `kind` in `item`: the player (slots 0..3), the club's id (4), 2 when the
/// player's current reputation is above 7250 or else 1 (5), and the club's manager (6..9).
pub(crate) unsafe fn club_player_story(item: &mut [u32; LOCAL_NEWS_WORDS], kind: u32, player: Staff, club: Club) -> usize {
    let n = new_local_news(item, kind);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(club.addr()));
    set_news_slot(n, 5, if player.player().current_reputation() > 0x1c52 { 2 } else { 1 });
    set_news_person_slots(n, 6, club.manager());
    n
}

/// Links a formatted name to the person of the given id (`exe::text_add_link`, `link`) when he still bears the names
/// (`exe::database_staff_matches_names`); as `news_text_link_person`, for a name buffer of any size.
pub(crate) unsafe fn link_story_person(text: usize, name: usize, id: u32, names: [u32; 3], link: u32) {
    let person = staff_at(id as i32 as isize);
    if exe::database_staff_matches_names(person, names[0], names[1], names[2], 0usize) != 0 {
        exe::text_add_link(text, name as *const u8, link, person);
    }
}

/// Rule: in the European cups no fixture clash counts.
///
/// `shared_return_zero_ret8(a, b)`: returns 0 and drops its two arguments. Vtable slot 0x60 of the European cups
/// (`counts_for_fixture_clash`).
/// Original: `shared_return_zero_ret8` (0x5839d0, european_cup.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn shared_return_zero_ret8(_this: usize, _a: u32, _b: u32) -> u32 {
    0
}

/// Appends a club with its code to a competition's entrant book (`cup::ENTRANT_BOOK`, 6 bytes a row).
/// Fix (DEFEITOS_DO_ORIGINAL 0x585a5a, 0x5862a4, 0x633e03): the original adds entrants mid-season without checking the
/// book's capacity (`cup::ENTRANT_CAPACITY`) and writes past it; a full book grows by 8 rows.
pub(crate) unsafe fn entrant_book_append(comp: usize, club: usize, code: u8) {
    let n = read_i16(comp + cup::ENTRANT_COUNT);
    let cap = read_i16(comp + cup::ENTRANT_CAPACITY);
    if n >= cap {
        fixed!("0x585a5a", "entrant book of {:#x} full ({} of {}): grown by 8", comp, n, cap);
        let grown = exe::crt_realloc(read_usize(comp + cup::ENTRANT_BOOK), ((cap as i32 + 8) * 6) as u32);
        if grown == 0 {
            return; // out of memory: the club is not added
        }
        write_usize(comp + cup::ENTRANT_BOOK, grown);
        write_i16(comp + cup::ENTRANT_CAPACITY, cap + 8);
    }
    let l = read_usize(comp + cup::ENTRANT_BOOK) + n as usize * 6;
    write_usize(l, club);
    write_u8(l + 4, code);
    write_i16(comp + cup::ENTRANT_COUNT, n + 1);
}
