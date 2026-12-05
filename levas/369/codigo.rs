// ---------- sbE_3: the Bundesliga table and the Regionalliga split into north and south (ger_first.cpp) ----------

/// Rule: the Bundesliga has 18 clubs; prize fund by the share of 200,000 per place; TV pays 5,000,000 to each club. In
/// 2001 the clubs of the four old regional divisions are first gathered into the Regionalliga (their division kept as
/// the reserve division).
///
/// `GerFirst::create_table()`: `league::CLUB_COUNT` = 18; in 2001 (`league::YEAR` = 2001) `move_group_clubs_to_division`
/// (sbE_2) of `KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_WEST_SOUTHWEST`, `_EAST`, `_NORTH` and `_SOUTH` into
/// `KEY_CLUB_COMP_GERMAN_REGIONAL`; then `eng_prm_fill_league_table` with the clubs of
/// `KEY_CLUB_COMP_GERMAN_FIRST_DIVISION` (the box of ger_first.cpp (0x9cd414) at line 0x26e; not full: 0), the share
/// 0x30d40 and the TV money (League::pay_tv_rights, 0x4c4b40 to every club).
/// Original: `GerFirst::create_table` (0x5db230, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_create_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(0x12);
    if l.year() == 0x7d1 {
        covered!("sbE_3 german regional divisions gathered");
        move_group_clubs_to_division(&[KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_WEST_SOUTHWEST, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_EAST,
            KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH], KEY_CLUB_COMP_GERMAN_REGIONAL); // sbE_3: the four old divisions
    }
    eng_prm_fill_league_table(l, 0x12, 0x9cd414, 0x26e, KEY_CLUB_COMP_GERMAN_FIRST_DIVISION, 0x30d40, || {
        eng_prm_pay_tv_rights(this, 0x4c4b40, 0); // sbE_3: the TV money of each club
    })
}

/// Comparer for `ger_first_create_table`: only the original runs, against the plan (`compare_nation_league_table`);
/// in 2001 no club may still be in one of the four old regional divisions.
pub(crate) unsafe extern "thiscall" fn compare_ger_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_GER_FIRST_CREATE_TABLE);
    let r = compare_nation_league_table("ger_first_create_table", League(this), 0x12, KEY_CLUB_COMP_GERMAN_FIRST_DIVISION, Some(0x30d40), || o(this));
    if League(this).year() == 0x7d1 {
        let old = [KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_WEST_SOUTHWEST, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_EAST, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH].map(|k| read_u32(k));
        let left = (0..injury_club_count_without_nations()).map(|i| club_at(i as isize)).filter(|c| !c.division().is_null() && old.contains(&read_u32(c.division().addr()))).count();
        SCOREBOARD.record(left == 0, || format!("ger_first_create_table({:#x}): {} clubs left in the old regional divisions", this, left));
    }
    r
}

/// The Regionalliga clubs in database order (index up to `injury_club_count_without_nations`, read again at each
/// step), at most 36: those whose division (`club::DIVISION`) has the id of `KEY_CLUB_COMP_GERMAN_REGIONAL`; with the
/// number of them whose stadium (`club::STADIUM`) has a city (the stadium's +0x38, [inference] its city record).
pub(crate) unsafe fn german_regional_clubs() -> (Vec<usize>, i8) {
    let (mut v, mut located) = (Vec::new(), 0i8);
    let mut i = 0i32;
    while i < injury_club_count_without_nations() && v.len() < 0x24 {
        let c = club_at(i as isize);
        let d = c.division().addr();
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL) {
            v.push(c.addr());
            if club_city(c.addr()) != 0 {
                located = located.wrapping_add(1);
            }
        }
        i += 1;
    }
    (v, located)
}

/// The city of a club's stadium (`club::STADIUM`, then the stadium's +0x38), or 0 when either is missing.
pub(crate) unsafe fn club_city(club: usize) -> usize {
    let stadium = read_usize(club + club::STADIUM);
    if stadium == 0 { 0 } else { read_usize(stadium + 0x38) } // stadium +0x38: the city [inference]
}

/// Puts `club` in a section list of at most 18 (`list`); false when the list is full.
fn take_into_section(list: &mut Vec<usize>, club: usize) -> bool {
    if list.len() >= 0x12 {
        return false;
    }
    list.push(club);
    true
}

/// Rule: the 36 Regionalliga clubs are split into its North and South sections of 18 by the latitude of their city:
/// north of a line that moves south and south of a line that moves north until every club with a city is placed; the
/// clubs without one fill the sections by their old section, then wherever there is room; last, clubs that changed
/// section swap back in pairs (or rotate in threes) when that keeps both sections at 18.
///
/// `german_regional_clubs`; not exactly 36: the box of ger_first.cpp (0x9cd414) at line 0x419 and nothing else. The
/// lines start at 54.321 (north) and 47.55 (south): a club whose city latitude (`city::LATITUDE`) is above the north line
/// goes to the North list (while it has room), otherwise one below the south line to the South list; each pass moves the
/// north line down by 0.3 (`rdata::F64_0_3`) and the south line up by 0.278 until the placed clubs equal the clubs with
/// a city. Then two passes over the rest: the first by the old section (`club::RESERVE_DIVISION` the record of
/// `KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH` for North, `_SOUTH` for South), the second wherever there is room.
/// The old sections of the South list then the North list (in that order, 36 places) are noted, and each club gets its
/// new section in `club::RESERVE_DIVISION`. Then, for each place k (0 to 34) whose club changed section, the first later
/// place j that changed the other way (its old section is k's new one and its new one is k's old one) and both take
/// their old section back; then, for each place i that changed, the first j ≠ i that changed with i's new section
/// equal to j's old one, and the first m ≠ i, j that changed with j's new section equal to m's old one and m's new
/// section equal to i's old one: the three take their old sections back. The object it is called on is not read.
/// Original: `ger_first_split_regional_north_south` (0x5dbbd0, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_split_regional_north_south(_this: usize) {
    let north_section = comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH);
    let south_section = comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH);
    let (mut pool, located) = german_regional_clubs();
    if pool.len() != 0x24 {
        return show_error_at(0x9cd414, 0x419);
    }
    covered!("sbE_3 german regional split");
    let (mut north, mut south) = (Vec::new(), Vec::new());
    let (mut north_line, mut south_line) = (read_f64(0x96b1a8), read_f64(0x96b1a0)); // 54.321 and 47.55
    loop {
        for slot in pool.iter_mut() {
            let city = if *slot == 0 { 0 } else { club_city(*slot) };
            if city == 0 {
                continue;
            }
            let latitude = read_f64(city + city::LATITUDE);
            if (latitude > north_line && take_into_section(&mut north, *slot)) || (latitude < south_line && take_into_section(&mut south, *slot)) {
                *slot = 0;
            }
        }
        if located as i32 == (north.len() + south.len()) as i32 {
            break;
        }
        north_line -= read_f64(rdata::F64_0_3);
        south_line += read_f64(0x96b198); // sbE_3: 0.278 a pass
    }
    for pass in 0..2 {
        for slot in pool.iter_mut() {
            if *slot == 0 {
                continue;
            }
            let old = read_usize(*slot + club::RESERVE_DIVISION);
            if ((pass == 1 || old == north_section) && take_into_section(&mut north, *slot)) || ((pass == 1 || old == south_section) && take_into_section(&mut south, *slot)) {
                *slot = 0;
            }
        }
    }
    let placed: Vec<usize> = south.iter().chain(north.iter()).copied().collect();
    let old: Vec<usize> = placed.iter().map(|&c| read_usize(c + club::RESERVE_DIVISION)).collect();
    for &c in &north {
        write_usize(c + club::RESERVE_DIVISION, north_section);
    }
    for &c in &south {
        write_usize(c + club::RESERVE_DIVISION, south_section);
    }
    let new = |k: usize| read_usize(placed[k] + club::RESERVE_DIVISION);
    let set = |k: usize, v: usize| write_usize(placed[k] + club::RESERVE_DIVISION, v);
    for k in 0..0x23 {
        if new(k) == old[k] {
            continue;
        }
        let new_k = new(k);
        if let Some(j) = (k + 1..0x24).find(|&j| new(j) != old[j] && old[j] == new_k && new(j) == old[k]) {
            set(k, old[k]); // sbE_3: the pair takes its old sections back
            set(j, old[j]);
        }
    }
    for i in 0..0x24 {
        if new(i) == old[i] {
            continue;
        }
        let found = (0..0x24).filter(|&j| j != i && new(j) != old[j]).find_map(|j| {
            (0..0x24).find(|&m| m != i && m != j && new(m) != old[m] && new(i) == old[j] && new(j) == old[m] && new(m) == old[i]).map(|m| (j, m))
        });
        if let Some((j, m)) = found {
            set(i, old[i]);
            set(j, old[j]);
            set(m, old[m]);
        }
    }
}

/// Comparer for `ger_first_split_regional_north_south`: side by side on the reserve division of the Regionalliga's
/// clubs (both run: it only reads the clubs and writes their sections); with other than 36 clubs, only the original
/// (the box).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_split_regional_north_south(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_GER_FIRST_SPLIT_REGIONAL_NORTH_SOUTH);
    let (pool, _) = german_regional_clubs();
    if pool.len() != 0x24 {
        return o(this);
    }
    let regions: Vec<(usize, usize)> = pool.iter().map(|&c| (c + club::RESERVE_DIVISION, 4)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || ger_first_split_regional_north_south(this));
    SCOREBOARD.record(same, || format!("ger_first_split_regional_north_south: original={:x?} rust={:x?}", mo, mr));
}

// ---------- sbF_7: the Dutch Cup entrants and its first full day (hol_cup.cpp) ----------

/// The Dutch nation record (`G_NATION_TABLE` + [`KEY_NATION_HOLLAND`] × `nation::SIZE`), compared by address with a
/// club's `club::NATION`.
pub(crate) unsafe fn holland() -> usize {
    read_usize(G_NATION_TABLE) + read_usize(KEY_NATION_HOLLAND).wrapping_mul(nation::SIZE)
}

/// True when club `c` plays in the division whose id is in `key` (`club::DIVISION` set and its first dword equal).
pub(crate) unsafe fn plays_in(c: usize, key: usize) -> bool {
    comp_id_at(c, club::DIVISION) == Some(read_usize(key))
}

/// A Dutch amateur club: in the amateur division (`KEY_CLUB_COMP_A_LOWER_DIVISION`) and of the Dutch nation.
pub(crate) unsafe fn is_dutch_amateur(c: usize) -> bool {
    plays_in(c, KEY_CLUB_COMP_A_LOWER_DIVISION) && read_usize(c + club::NATION) == holland()
}

/// One pass over the club table (16-bit index against `G_CLUB_COUNT`): every club `keep` accepts is appended to the
/// entrant list while it holds fewer than `ita_cup_fields::ENTRANT_CLUB_COUNT`.
pub(crate) unsafe fn append_dutch_cup_entrants(this: usize, n: &mut i32, keep: impl Fn(usize) -> bool) {
    let mut k = 0i16;
    while (k as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(k as isize).addr();
        if keep(c) && *n < read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT) {
            write_usize(read_usize(this + ita_cup_fields::ENTRANT_CLUBS) + 4 * *n as usize, c);
            *n += 1;
        }
        k = k.wrapping_add(1);
    }
}

/// Rule: the Dutch Cup takes 86 clubs: the Eerste Divisie clubs and the Eredivisie clubs with no European cup, 50 Dutch
/// amateur clubs (the best ones, shuffled) placed in the gaps left among the professionals sorted by the longitude of
/// their city, the whole list shuffled in pots of eight, then the Eredivisie clubs in the Intertoto, the UEFA Cup and
/// the Champions League (in that order, at the end: they enter later), and any place still empty taken by another
/// Dutch amateur club.
///
/// `ita_cup_fields::ENTRANT_CLUB_COUNT` = 86; the list (`exe::crt_calloc`(4, 86) into `ita_cup_fields::ENTRANT_CLUBS`;
/// out of memory, the box at line 0x32c and 0). In club order (16-bit index): the Dutch amateurs into a local pool of
/// up to 300; the Dutch clubs of the Toto division (`KEY_CLUB_COMP_DUTCH_TOTO_DIVISION`); the KPN division clubs
/// (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) with no continental competition (`club::CONTINENTAL_COMP_ID` = −1),
/// each appended while the list has room. Then the first 50 entries are appended again (no bound check), the list
/// sorted by longitude (`exe::crt_qsort`(list, n, 4, `database_compare_clubs_by_longitude` 0x53fe50)), every later
/// copy of an entry zeroed (16-bit indices); the amateur pool sorted with its best 50 shuffled
/// (`exe::comp_util_sort_and_shuffle_top_clubs`(pool, count, 50)) and its first 50 put, one each, into the first empty
/// entries of the n; the list shuffled in nine pots of eight (`exe::comp_util_shuffle_pointer_array`) and the rest
/// (n − 72 from entry 72); the KPN clubs in the Intertoto, the UEFA Cup and the Champions League appended, one pass
/// each. With fewer than 86, every empty entry takes the first Dutch amateur club not yet in the list (if any).
/// Returns 1.
/// Original: `HolCup::select_entrants` (0x5f4820, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_select_entrants(this: usize) -> u32 {
    write_u32(this + ita_cup_fields::ENTRANT_CLUB_COUNT, 0x56);
    let list = exe::crt_calloc(4, 0x56);
    write_usize(this + ita_cup_fields::ENTRANT_CLUBS, list);
    if list == 0 {
        show_error_at(0x9cedd4, 0x32c);
        return 0;
    }
    covered!("sbF_7 dutch cup entrants");
    let entry = |i: i32| list.wrapping_add(4 * i as usize);
    // simplification: the original's pool is the uninitialised stack; with fewer than 50 Dutch amateur clubs it would
    // place leftovers where the copy places nulls (the database has more)
    let mut amateurs = [0usize; 300];
    let mut amateur_count = 0i16;
    let mut k = 0i16;
    while (k as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(k as isize).addr();
        if is_dutch_amateur(c) && amateur_count < 0x12c {
            amateurs[amateur_count as usize] = c;
            amateur_count += 1;
        }
        k = k.wrapping_add(1);
    }
    let mut n = 0i32;
    append_dutch_cup_entrants(this, &mut n, |c| plays_in(c, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) && read_usize(c + club::NATION) == holland());
    append_dutch_cup_entrants(this, &mut n, |c| plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == u32::MAX);
    for k in 0..0x32 {
        write_usize(entry(n), read_usize(entry(k))); // sbF7: the first 50 again, to be zeroed as copies
        n += 1;
    }
    exe::crt_qsort(list, n as u32, 4, 0x53fe50usize);
    let mut i = 1i16;
    while ((i - 1) as i32) < n {
        let mut j = i;
        while (j as i32) < n {
            if read_usize(entry((i - 1) as i32)) == read_usize(entry(j as i32)) {
                write_usize(entry(j as i32), 0);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(amateurs.as_mut_ptr() as usize, amateur_count as u32, 0x32);
    for &a in &amateurs[..0x32] {
        let mut e = 0i16;
        while (e as i32) < n {
            if read_usize(entry(e as i32)) == 0 {
                write_usize(entry(e as i32), a);
                break;
            }
            e = e.wrapping_add(1);
        }
    }
    for pot in 0..9usize {
        exe::comp_util_shuffle_pointer_array(list + 0x20 * pot, 8); // sbF7: the pots of eight
    }
    exe::comp_util_shuffle_pointer_array(list + 0x120, (n - 0x48) as u32);
    for key in [KEY_CLUB_COMP_INTER_TOTO_CUP, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE] {
        append_dutch_cup_entrants(this, &mut n, |c| plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == read_u32(key));
    }
    let places = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT);
    if n < places {
        let mut e = 0i16;
        while (e as i32) < read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT) {
            if read_usize(entry(e as i32)) == 0 {
                let places = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT);
                for k in 0..read_i32(G_CLUB_COUNT).max(0) {
                    let c = club_at(k as isize).addr();
                    if is_dutch_amateur(c) && !(0..places).any(|x| read_usize(entry(x)) == c) {
                        write_usize(entry(e as i32), c);
                        break;
                    }
                }
            }
            e = e.wrapping_add(1);
        }
    }
    1
}

/// Comparer for `hol_cup_select_entrants`: the plan (the professionals, each once, and the European clubs in order),
/// then only the original (it allocates the list and shuffles with the game's random numbers); returns 1, 86 places,
/// every planned professional in the list and the European clubs in the list in the planned order.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_select_entrants(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_SELECT_ENTRANTS);
    let clubs: Vec<usize> = (0..read_i32(G_CLUB_COUNT).max(0) as isize).map(|k| club_at(k).addr()).collect();
    let pros: Vec<usize> = clubs.iter().copied().filter(|&c| (plays_in(c, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) && read_usize(c + club::NATION) == holland())
        || (plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == u32::MAX)).collect();
    let europe: Vec<usize> = [KEY_CLUB_COMP_INTER_TOTO_CUP, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE].iter()
        .flat_map(|&key| clubs.iter().copied().filter(move |&c| plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == read_u32(key)))
        .collect();
    let r = o(this);
    let list = read_usize(this + ita_cup_fields::ENTRANT_CLUBS);
    let got: Vec<usize> = if list != 0 { (0..0x56).map(|k| read_usize(list + 4 * k)).collect() } else { Vec::new() };
    let at: Vec<Option<usize>> = europe.iter().map(|c| got.iter().position(|x| x == c)).collect();
    let ok = r == 1 && read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT) == 0x56 && pros.len() + europe.len() <= 0x56
        && pros.iter().all(|c| got.contains(c)) && at.iter().all(|p| p.is_some()) && at.windows(2).all(|w| w[0] < w[1]);
    SCOREBOARD.record(ok, || format!("hol_cup_select_entrants({:#x}) returned {}; professionals {}, european {:?}", this, r, pros.len(), at));
    r
}

/// Rule: the Dutch Cup is set up on its first full day of the season (the game's current season equal to the cup's
/// year): the 86 entrants, the predicted positions, the cup's own group with its fixtures and order, and the 19 group
/// stages; then, every day, the league day.
///
/// Once (`league::ACTIVE` = 0), when the year at +0x439 of [`G_UEFA_SEEDING`] (a word, zero-extended) equals the cup's
/// year (sign-extended) and `full` ≠ 0: HolCup::select_entrants (0x5f4820, thiscall, ret 0, unchecked), the predicted
/// positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), the cup's own group (HolCup::create_group_table
/// 0x5f3d70; 0: the box at line 0x224 and 0), the fixtures (`exe::league_create_fixtures`; 0: line 0x22a), the order
/// (`exe::league_sort_table`(this, 0); 0: line 0x231), the stages of groups 0 to 18 (HolCup::create_group_stage
/// 0x5f4220, push g -> thiscall, ret 4) and `league::ACTIVE` = 1. Then the league day (`exe::league_update_for_date`
/// (this, today, full), thiscall, ret 8), whose byte it returns (the original returns only al = 0 after a box; the
/// callers read the byte).
/// Original: `HolCup::update_for_date` (0x5f4020, hol_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hol_cup_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let t = League(this);
    if t.active() == 0 && read_u16(read_usize(G_UEFA_SEEDING) + 0x439) as i32 == t.year() as i32 && full != 0 { // sbF7: the Dutch Cup season
        covered!("sbF_7 dutch cup set up");
        let call = |f: usize| {
            let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
            f(this)
        };
        call(0x5f4820); // HolCup::select_entrants
        call(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
        if call(0x5f3d70) == 0 {
            // HolCup::create_group_table
            show_error_at(0x9cedd4, 0x224);
            return 0;
        }
        if exe::league_create_fixtures(t) == 0 {
            show_error_at(0x9cedd4, 0x22a);
            return 0;
        }
        if exe::league_sort_table(t, 0usize) == 0 {
            show_error_at(0x9cedd4, 0x231);
            return 0;
        }
        let group: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(0x5f4220usize); // HolCup::create_group_stage
        for g in 0..0x13 {
            group(this, g);
        }
        t.set_active(1);
    }
    exe::league_update_for_date(t, today, full) as u32
}

/// Comparer for `hol_cup_update_for_date`: only the original (it sets the cup up and plays the day); on the set-up day
/// (the copy's condition) `league::ACTIVE` = 1, the entrant list and the 19 group stages made and the current stage 18;
/// otherwise `league::ACTIVE` unchanged.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_HOL_CUP_UPDATE_FOR_DATE);
    let t = League(this);
    let before = t.active();
    let set_up = before == 0 && read_u16(read_usize(G_UEFA_SEEDING) + 0x439) as i32 == t.year() as i32 && full != 0;
    let r = o(this, today, full);
    let ok = if set_up {
        t.active() == 1 && read_usize(this + ita_cup_fields::ENTRANT_CLUBS) != 0 && (0..0x13usize).all(|g| read_usize(t.stages() + 4 * g) != 0) && t.current_stage() == 0x12
    } else {
        t.active() == before
    };
    SCOREBOARD.record(ok, || format!("hol_cup_update_for_date({:#x}, full {}) set up {} active {} -> {}", this, full, set_up, before, t.active()));
    r
}

// ---------- cx02_8: the Danish Cup and German League Cup rounds and the German Cup home advantage (den_cup.cpp, ger_lge_cup.cpp, ger_cup.cpp) ----------

/// The Danish Cup rounds: a prize fund of 800,000 and the round table (`set_up_prize_rounds`), then 4 substitutes
/// named and 3 substitutions allowed. Returns 1.
/// Original: `DenCup::set_up_rounds` (0x5516b0, den_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn den_cup_set_up_rounds(this: usize) -> i32 {
    let cup = Cup(this);
    covered!("cx02_8 danish cup rounds");
    set_up_prize_rounds(cup, 800_000);
    cup.set_substitutes_named(4);
    cup.set_substitutions_allowed(3);
    1
}

/// The German League Cup rounds: 6 substitutes named and 3 substitutions allowed, then a prize fund of 500,000 and the
/// round table (`set_up_prize_rounds`). Returns 1.
/// Original: `GerLgeCup::set_up_rounds` (0x5dcb90, ger_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_lge_cup_set_up_rounds(this: usize) -> i32 {
    let cup = Cup(this);
    covered!("cx02_8 german league cup rounds");
    cup.set_substitutes_named(6);
    cup.set_substitutions_allowed(3);
    set_up_prize_rounds(cup, 500_000)
}

/// The club that gets home advantage in a German Cup tie: the one outside the two Bundesliga divisions when its
/// opponent plays in one of them (the divisions compared as competition records: `club::DIVISION` against the records
/// of the German First and Second Divisions); both or neither in the Bundesliga: 0.
/// Original: `GerCup::club_in_higher_division` (0x5d9930, ger_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn ger_cup_club_in_higher_division(_this: usize, a: usize, b: usize) -> usize {
    let (first, second) = (comp_record_of(KEY_CLUB_COMP_GERMAN_FIRST_DIVISION), comp_record_of(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION));
    let bundesliga = |club: usize| {
        let division = read_usize(club + club::DIVISION);
        division == first || division == second
    };
    match (bundesliga(a), bundesliga(b)) {
        (true, false) => b,
        (false, true) => a,
        _ => 0,
    }
}

pub(crate) unsafe extern "thiscall" fn compare_den_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_DEN_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("den_cup_set_up_rounds", Cup(this), || o(this), || den_cup_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_ger_lge_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_GER_LGE_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("ger_lge_cup_set_up_rounds", Cup(this), || o(this), || ger_lge_cup_set_up_rounds(this))
}

compare_value!(compare_ger_cup_club_in_higher_division, ger_cup_club_in_higher_division, IDX_GER_CUP_CLUB_IN_HIGHER_DIVISION, (a: usize, b: usize) -> usize);

// ---------- cx02_22: the Dutch Cup progress codes and fate news (hol_cup.cpp) ----------

/// The Dutch Cup: nineteen groups (stages 0 to 18); the group places 1 and 2 become 17 (the best, 1; the worst 27 and
/// 47), 3 and 4 become 47 and 77.
pub(crate) const DUTCH_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 0x13, current: &[17, 17, 47, 77], best: &[1, 1, 47, 77], worst: &[27, 47, 47, 77] };

/// The Dutch Cup progress codes (`set_group_cup_club_progress` with `DUTCH_CUP_PROGRESS`).
/// Original: `HolCup::set_club_progress` (0x5f5390, hol_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn hol_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &DUTCH_CUP_PROGRESS)
}

/// The Dutch Cup fate news: `group_cup_fate_news_text` with the knockout at stage 19 and "through to second round"
/// (0x9a7e24).
/// Original: `HolCup::build_fate_news_text` (0x5f3c50, hol_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn hol_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 0x13, 0x9a7e24)
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_HOL_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("hol_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || hol_cup_set_club_progress(this, club, stage, current, best, worst));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("hol_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_HOL_CUP_BUILD_FATE_NEWS_TEXT), hol_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 0x13)
}

// ---------- cx08_14: the Belgian Second Division schedule (bel_second.cpp) ----------

/// The Belgian Second Division schedule: the season (the main stage) in 34 rounds from 23 August to 6 May of the next
/// year, with no TV slots; the promotion play-off group (stage 3) in 6 rounds from 13 to 31 May; the play-off cup (stage
/// 4) in three single-leg rounds in May (draws on 8, 15 and 22 May, matches from 14, 21 and 28 May).
///
/// `BelSecond::create_schedule(stage, &rounds, &extra, &is_league)`. Stage −1: is_league (if asked) = 1, rounds = 34,
/// extra = 0, the league table of 34 × 0x41 bytes (box of line 0xb1). Stage 3: is_league = 1, rounds = 6, extra =
/// 0xa0, 6 league rounds (box 0x12b). Stage 4: is_league = 0, rounds = 3, extra = 0x452, the cup table of 3 × 0x68
/// bytes (box 0x151). Any other stage: 0 and nothing written. The tables come from `exe::crt_malloc` (out of memory:
/// the bel_second.cpp box and 0).
/// Original: `BelSecond::create_schedule` (0x41f340, bel_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn bel_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let (is_league, n, code, row): (i32, i16, i16, u32) = match stage as u8 {
        0xff => (1, 0x22, 0, 0xb1),
        3 => (1, 6, 0xa0, 0x12b),
        4 => (0, 3, 0x452, 0x151),
        _ => return 0,
    };
    if !league.is_null() {
        *league = is_league;
    }
    *rounds = n;
    *extra = code;
    let t = exe::crt_malloc(n as u32 * if is_league != 0 { 0x41 } else { cup_round::SIZE as u32 });
    if t == 0 {
        show_error_at(0x989b54, row);
        return 0;
    }
    covered!("cx08_14 belgian second schedule");
    let year = this.year();
    match stage as u8 {
        0xff => fra_third_write_league_rounds(t, year as u16 as u32, 0, &BEL_SECOND_SEASON_ROUNDS),
        3 => fra_third_write_league_rounds(t, year as u16 as u32, 0, &BEL_SECOND_PLAYOFF_GROUP_ROUNDS),
        _ => {
            for (i, r) in BEL_SECOND_PLAYOFF_CUP_ROUNDS.iter().enumerate() {
                eng_cc_cup_write_cup_round(t, i as u32, r, year as i32 as u32);
            }
        }
    }
    t
}

/// Comparer for `bel_second_create_schedule`: side by side (`compare_staged_schedule`; the cup rounds at stage 4).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_BEL_SECOND_CREATE_SCHEDULE);
    let kind = if stage as u8 == 4 { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("bel_second_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, l| bel_second_create_schedule(this, stage, r, e, l))
}

/// The play-off cup (stage 4): three single-leg rounds (6, 4 and 2 clubs), no prizes.
pub(crate) const BEL_SECOND_PLAYOFF_CUP_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((8, 4, 1, 0), (14, 4, 1, 6, 2, 0x28), 0x78, (0, 3, 0), 5, (6, 3, 6, 0), (0, 1, 0), (0, 0, 0)),
    cql10r((15, 4, 1, 0), (21, 4, 1, 6, 2, 0x28), 0x82, (0, 3, 0), 5, (4, 2, 1, 6), (0, 1, 0), (0, 0, 0)),
    cql10r((22, 4, 1, 0), (28, 4, 1, 6, 2, 0x28), 0x96, (0, 3, 0), 5, (2, 1, 0, 0), (0, 1, 0), (0, 0, 0)),
];

/// The season: 34 rounds (date, TV slots).
pub(crate) const BEL_SECOND_SEASON_ROUNDS: [FraThirdLeagueRound; 34] = [
    (23, 7, 0, 2, 2, &[(-1, -1, -1)]), // 0: 23 Aug
    (30, 7, 0, 2, 2, &[(-1, -1, -1)]), // 1: 30 Aug
    (3, 8, 0, 6, 1, &[(-1, -1, -1)]), // 2: 3 Sep
    (10, 8, 0, 6, 1, &[(-1, -1, -1)]), // 3: 10 Sep
    (17, 8, 0, 6, 1, &[(-1, -1, -1)]), // 4: 17 Sep
    (24, 8, 0, 6, 1, &[(-1, -1, -1)]), // 5: 24 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]), // 6: 1 Oct
    (8, 9, 0, 6, 1, &[(-1, -1, -1)]), // 7: 8 Oct
    (15, 9, 0, 6, 1, &[(-1, -1, -1)]), // 8: 15 Oct
    (22, 9, 0, 6, 1, &[(-1, -1, -1)]), // 9: 22 Oct
    (29, 9, 0, 6, 1, &[(-1, -1, -1)]), // 10: 29 Oct
    (12, 10, 0, 6, 1, &[(-1, -1, -1)]), // 11: 12 Nov
    (19, 10, 0, 6, 1, &[(-1, -1, -1)]), // 12: 19 Nov
    (26, 10, 0, 6, 1, &[(-1, -1, -1)]), // 13: 26 Nov
    (3, 11, 0, 6, 1, &[(-1, -1, -1)]), // 14: 3 Dec
    (10, 11, 0, 6, 1, &[(-1, -1, -1)]), // 15: 10 Dec
    (17, 11, 0, 6, 1, &[(-1, -1, -1)]), // 16: 17 Dec
    (7, 0, 1, 6, 1, &[(-1, -1, -1)]), // 17: 7 Jan (+1 year)
    (14, 0, 1, 6, 1, &[(-1, -1, -1)]), // 18: 14 Jan (+1 year)
    (21, 0, 1, 6, 1, &[(-1, -1, -1)]), // 19: 21 Jan (+1 year)
    (28, 0, 1, 6, 1, &[(-1, -1, -1)]), // 20: 28 Jan (+1 year)
    (4, 1, 1, 6, 1, &[(-1, -1, -1)]), // 21: 4 Feb (+1 year)
    (11, 1, 1, 6, 1, &[(-1, -1, -1)]), // 22: 11 Feb (+1 year)
    (18, 1, 1, 6, 1, &[(-1, -1, -1)]), // 23: 18 Feb (+1 year)
    (25, 1, 1, 6, 1, &[(-1, -1, -1)]), // 24: 25 Feb (+1 year)
    (4, 2, 1, 6, 1, &[(-1, -1, -1)]), // 25: 4 Mar (+1 year)
    (11, 2, 1, 6, 1, &[(-1, -1, -1)]), // 26: 11 Mar (+1 year)
    (18, 2, 1, 6, 1, &[(-1, -1, -1)]), // 27: 18 Mar (+1 year)
    (25, 2, 1, 6, 1, &[(-1, -1, -1)]), // 28: 25 Mar (+1 year)
    (8, 3, 1, 6, 1, &[(-1, -1, -1)]), // 29: 8 Apr (+1 year)
    (15, 3, 1, 6, 1, &[(-1, -1, -1)]), // 30: 15 Apr (+1 year)
    (22, 3, 1, 6, 1, &[(-1, -1, -1)]), // 31: 22 Apr (+1 year)
    (29, 3, 1, 6, 1, &[(-1, -1, -1)]), // 32: 29 Apr (+1 year)
    (6, 4, 1, 6, 1, &[(-1, -1, -1)]), // 33: 6 May (+1 year)
];

/// The promotion play-off group: 6 rounds (date, TV slots).
pub(crate) const BEL_SECOND_PLAYOFF_GROUP_ROUNDS: [FraThirdLeagueRound; 6] = [
    (13, 4, 1, 6, 2, &[(-1, -1, -1)]), // 0: 13 May (+1 year)
    (17, 4, 1, 3, 2, &[(-1, -1, -1)]), // 1: 17 May (+1 year)
    (20, 4, 1, 6, 2, &[(-1, -1, -1)]), // 2: 20 May (+1 year)
    (24, 4, 1, 3, 2, &[(-1, -1, -1)]), // 3: 24 May (+1 year)
    (27, 4, 1, 6, 2, &[(-1, -1, -1)]), // 4: 27 May (+1 year)
    (31, 4, 1, 3, 2, &[(-1, -1, -1)]), // 5: 31 May (+1 year)
];

// ---------- cx08_15: the Belgian promotion and relegation chain and the Third Division moves and groups (bel_first.cpp) ----------

/// The four clubs the Belgian Third Division keeps for promotion into it (club ids at +0xee, +0xf2, +0xf6, +0xfa of the
/// Third Division object) [inference: the play-off and group winners of the Fourth Divisions].
pub(crate) const BEL_THIRD_INCOMING_CLUBS: usize = 0xee;

/// Rule: the Belgian Third Division moves: the play-off winners (outcome 1 in the play-off cup, stage 9) that are not
/// yet in it come into the Third Division; the clubs marked relegated (3) in its group A table go down to Fourth
/// Division A and those of its group B (stage 0) to Fourth Division B; the four stored clubs come into the Third
/// Division.
///
/// `bel_first_move_third_division_clubs()` on the Third Division object (`KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION`): over
/// stage 9's team table (`cup::TEAM_TABLE`, 6-byte entries, `cup::TEAM_COUNT` of them, a signed word index), an entry
/// with status (+5) 1 whose club's division (`club::DIVISION`) is not the Third Division's record goes there
/// (League::move_club_to_division `exe::league_move_club_to_division`(this, club, the Third Division's record, 1)).
/// Then for each row k below the Third Division's `league::CLUB_COUNT`: its row k with status 3 goes down to Fourth
/// Division A (League::relegate_club_to_division with the record of `KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_A`, 1), and
/// stage 0's row k with status 3 to Fourth Division B. Then the clubs of `BEL_THIRD_INCOMING_CLUBS` (by id, unchecked)
/// move into the Third Division (the record of `KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION`, 1).
/// Defect of the original: stage 0's table is read with the Third Division's club count, past its own rows when it is
/// shorter.
/// Original: `bel_first_move_third_division_clubs` (0x41ec90, bel_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_first_move_third_division_clubs(this: usize) {
    let this = League(this);
    let third = League(comp_by_global(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION));
    let (group_b, playoff) = (League(read_usize(third.stages())), Cup(read_usize(third.stages() + 0x24)));
    let mut k: i16 = 0;
    while k < playoff.team_count() {
        let entry = playoff.team_table() + k as usize * 6;
        let club = Club(read_usize(entry));
        if read_u8(entry + 5) == 1 && club.division().addr() != third.competition().addr() {
            exe::league_move_club_to_division(this, club, third.competition().addr(), 1);
        }
        k += 1;
    }
    covered!("cx08_15 belgian third division moves");
    let mut k: i16 = 0;
    while k < third.club_count() {
        for (table, key) in [(third.table(), KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_A), (group_b.table(), KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_B)] {
            let row = LeagueTableRow(table + k as usize * league_table_row::SIZE);
            if row.status() == 3 {
                exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_by_key(key), 1);
            }
        }
        k += 1;
    }
    for slot in 0..4 {
        let id = read_i32(third.addr() + BEL_THIRD_INCOMING_CLUBS + 4 * slot);
        exe::league_move_club_to_division(this, club_at(id as isize), comp_record_by_key(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION), 1);
    }
}

/// Comparer for `bel_first_move_third_division_clubs`: only the original (it moves clubs between divisions).
pub(crate) unsafe extern "thiscall" fn compare_bel_first_move_third_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_FIRST_MOVE_THIRD_DIVISION_CLUBS)(this)
}

/// Rule: the Belgian promotion and relegation chain: the final positions of the First, Second and Third Divisions
/// (and of the Third's group B) are recorded; then promotion and relegation between the First and the Second (one each
/// way) and between the Second and each of the Third's two groups.
///
/// `BelFirst::process_promotion_relegation_chain(pairs)` (`pairs` not read): virtual
/// `league_vtable::RECORD_FINAL_POSITIONS` on the objects of `KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION`, `..._SECOND_..` and
/// `..._THIRD_DIVISION` and on the Third's stage 0 (none checked for null); then League::promote_and_relegate
/// (`exe::league_promote_and_relegate`(this, upper, lower, 1, 1, −1, −1)) for First/Second, Second/Third and Second/the
/// Third's stage 0; the last one's eax is returned.
/// Original: `BelFirst::process_promotion_relegation_chain` (0x41ee80, bel_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_first_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let (first, second, third) = (comp_by_global(KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION), comp_by_global(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION), comp_by_global(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION));
    covered!("cx08_15 belgian chain");
    for l in [first, second, third, read_usize(League(third).stages())] {
        bra_nat_first_call_virtual_no_args(l, league_vtable::RECORD_FINAL_POSITIONS);
    }
    exe::league_promote_and_relegate(this, first, second, 1, 1, -1, -1);
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION), comp_by_global(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION), 1, 1, -1, -1);
    let third = League(comp_by_global(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION));
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION), read_usize(third.stages()), 1, 1, -1, -1)
}

/// Comparer for `bel_first_process_promotion_relegation_chain`: only the original (it moves the clubs).
pub(crate) unsafe extern "thiscall" fn compare_bel_first_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_BEL_FIRST_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// The Belgian Third Division clubs in club table order (up to 32): those whose division's id is that of
/// `KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION`.
unsafe fn belgian_third_division_clubs() -> ([usize; 32], usize) {
    let mut list = [0usize; 32];
    let mut n = 0usize;
    let mut i: i16 = 0;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if division != 0 && read_usize(division) == read_usize(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION) {
            list[n] = club.addr();
            n += 1;
            if n == 32 {
                break;
            }
        }
        i += 1;
    }
    (list, n)
}

/// Rule: the 32 Belgian Third Division clubs are split by longitude: the first 16 (west) go to group A, the rest to
/// group B.
///
/// `bel_first_split_third_division_groups()`: the clubs of `belgian_third_division_clubs` sorted
/// (`exe::crt_qsort`(list, n, 4, `database_compare_clubs_by_longitude` 0x53fe50)); slots 0..15 get the database record
/// of `KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A` and 16..31 that of `KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_B` at
/// `club::RESERVE_DIVISION` (+0x60) [inference: here the club's regional group].
/// Defect of the original: it always walks the 32 slots of its stack list, so with fewer than 32 Third Division clubs it
/// writes through stale stack values; the copy stops at the clubs found.
/// Original: `bel_first_split_third_division_groups` (0x41ef70, bel_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_first_split_third_division_groups(_this: usize) {
    let (a, b) = (comp_record_by_key(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A), comp_record_by_key(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_B));
    let (mut list, n) = belgian_third_division_clubs();
    exe::crt_qsort(list.as_mut_ptr() as usize, n as u32, 4, 0x53fe50usize);
    covered!("cx08_15 belgian third division groups");
    for (k, &club) in list.iter().enumerate().take(n) {
        write_usize(club + club::RESERVE_DIVISION, if k < 16 { a } else { b });
    }
}

/// Comparer for `bel_first_split_third_division_groups`: side by side over `club::RESERVE_DIVISION` of the Third
/// Division clubs found beforehand.
pub(crate) unsafe extern "thiscall" fn compare_bel_first_split_third_division_groups(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_FIRST_SPLIT_THIRD_DIVISION_GROUPS);
    let (list, n) = belgian_third_division_clubs();
    let regions: Vec<(usize, usize)> = list[..n].iter().map(|&c| (c + club::RESERVE_DIVISION, 4)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || bel_first_split_third_division_groups(this));
    SCOREBOARD.record(same, || format!("bel_first_split_third_division_groups: {} clubs, original {:x?} rust {:x?}", n, mo, mr));
}

// ---------- sbE_4: the Eerste Divisie schedule, its period stages and the period winners (hol_first.cpp) ----------

/// Rule: the Eerste Divisie schedule: the season (the main stage) in 34 rounds from 14 August to 14 May of the next
/// year, mostly on weekday 5 with one TV slot (0/2, one match), five midweek rounds and the last two on weekday 6; each
/// of the two play-off groups (stages 4 and 5) in 6 rounds from 17 May to 3 June of the next year.
///
/// `HolFirst::create_schedule(stage, &rounds, &extra, &is_league)`: at −1 is_league (if asked) = 1, rounds = 34 and
/// extra = 0, the table of 34 × 0x41 bytes (`exe::crt_malloc`; none: the hol_first.cpp (0x9cee08) box at line 0xad and
/// 0); at 4 and 5 is_league = 1, rounds = 6 and extra = 0x418 (stage 4) or 0x419 (stage 5), the table of 6 rounds (the
/// box at line 0x171); the dates and slots by `fra_third_write_league_rounds`. Any other stage: 0, nothing written.
/// Defect of the original: round 13 is dated 30 November (month 10 for 9), before 6 November.
/// Original: `HolFirst::create_schedule` (0x5f5790, hol_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn hol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let (n, code, row, table): (i16, i16, u32, &[FraThirdLeagueRound]) = match stage as u8 {
        0xff => (0x22, 0, 0xad, &HOL_FIRST_ROUNDS),
        4 | 5 => (6, 0x418 + (stage as u8 != 4) as i16, 0x171, &HOL_FIRST_PLAY_OFF_ROUNDS), // sbE_4: the play-off group labels
        _ => return 0,
    };
    if !league.is_null() {
        *league = 1;
    }
    *rounds = n;
    *extra = code;
    let t = exe::crt_malloc(n as u32 * 0x41);
    if t == 0 {
        show_error_at(0x9cee08, row);
        return 0;
    }
    covered!("sbE_4 eerste divisie schedule");
    fra_third_write_league_rounds(t, (l.year() as u16) as u32, 0, table);
    t
}

/// Comparer for `hol_first_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_HOL_FIRST_CREATE_SCHEDULE);
    compare_staged_schedule("hol_first_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, lg| hol_first_create_schedule(this, stage, r, e, lg))
}

/// The Eerste Divisie's period winner flags: one byte per period (+0xee to +0xf1), 1 once that period's winner is
/// known (set_up_rules clears them; `hol_first_update_positions_and_status` sets them in turn).
pub(crate) const HOL_FIRST_PERIOD_WON: usize = 0xee;

/// Rule: each of the Eerste Divisie's four periods is a stage of its own with all 18 clubs (8 rounds, 10 in the third);
/// creating it makes it the current stage, and the earlier period winners are marked as out of it (0xfe).
///
/// `HolFirst::create_period_stage(period)`: the list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; none: the
/// hol_first.cpp box at line 0x300 and nothing else) with the table's clubs in row order; a League_Stage
/// (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100, thiscall, ret 0x58: this league, the club count,
/// the list, 1 leg, the competition, no round table and 0 rounds, the win, draw and category bytes, the tie-breaks, the
/// places (0, 1, 0, 0), the year, the period, the label 0x439 + period (0x43c from the fourth on), importance 0, 1, 0,
/// rule bits 0x22, 10 for the third period and 8 for the others in the −1 slot, prize fund 0 and prize mode 2) into
/// stage slot `period` (0 without memory, unchecked); then, for each league row with status 1 (16-bit index, the count
/// read again), the first row of the new stage (League::get_table_row, up to the league's club count) with the same
/// club gets the status 0xfe; `league::CURRENT_STAGE` = the period; the list freed.
/// Original: `HolFirst::create_period_stage` (0x5f6ad0, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_first_create_period_stage(this: usize, period: u32) {
    let l = League(this);
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0x9cee08, 0x300);
    }
    let mut k: i16 = 0;
    while k < l.club_count() {
        write_usize(list + 4 * k as usize, LeagueTableRow(l.table() + k as usize * league_table_row::SIZE).club() as usize);
        k += 1;
    }
    let (label, slot): (u32, i32) = match period as u8 {
        0 => (0x439, 8),
        1 => (0x43a, 8),
        2 => (0x43b, 10),
        _ => (0x43c, 8),
    };
    covered!("sbE_4 eerste divisie period stage");
    let places: [u8; 4] = [0, 1, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this, l.club_count() as u16 as u32, list, 1, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, places.as_ptr() as usize, l.year() as u16 as u32, period, label, 0, 1, 0, 0x22, slot, 0, 2)
    } else {
        0
    };
    let g = period as u8 as i8 as i32;
    write_usize(l.stages() + 4 * g as usize, s);
    let mut k: i16 = 0;
    while k < l.club_count() {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.status() == 1 {
            let mut j: i16 = 0;
            while j < l.club_count() {
                if read_usize(exe::league_get_table_row(s, j as i32)) == row.club() as usize {
                    write_u8(exe::league_get_table_row(s, j as i32) + league_table_row::STATUS, 0xfe); // sbE_4: an earlier winner is out
                    break;
                }
                j += 1;
            }
        }
        k += 1;
    }
    l.set_current_stage(g as usize);
    exe::crt_free(list);
}

/// Comparer for `hol_first_create_period_stage`: only the original (it builds the stage); afterwards the period's slot
/// must hold a stage and be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_period_stage(this: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_HOL_FIRST_CREATE_PERIOD_STAGE)(this, period);
    let (l, g) = (League(this), period as u8 as i8 as i32);
    let s = read_usize(l.stages() + 4 * g as usize);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == g, || format!("hol_first_create_period_stage({:#x}, {}): stage {:#x}, current {}", this, g, s, l.current_stage() as i32));
}

/// Rule: after the usual table update, the winner of the next period still undecided, once that period's stage is
/// reached and its table has a row marked champion (1), qualifies for the play-off: its first row in the Eerste Divisie
/// table not decided otherwise (status other than 0 and 5) gets 1, with the news and its progress; it is marked out
/// (0xfe) of the later period stages already built; then that period counts as won.
///
/// `HolFirst::update_positions_and_status()`: League::update_positions_and_status (0x684cd0, through its detour); the
/// first period p (1 to 4) whose flag (`HOL_FIRST_PERIOD_WON` + p − 1) is 0 (none: nothing else); with
/// `league::CURRENT_STAGE` at or past p − 1, the first row with status 1 in the table of stage p − 1 (up to the league's
/// club count), and its club not null: the first league row of that club with a status other than 0 and 5 gets 1,
/// HolFirst::add_period_winner_news (0x5f7330, thiscall(club, p), ret 8) and `belgian_progress_virtual` (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`(club, `league::STAGE_INDEX`, 2, 2, 7)); then in each stage from p to the current one
/// the first row (League::get_table_row, up to the league's club count) whose club has the winner's id gets 0xfe; last,
/// the first period flag still at 0 becomes 1.
/// Original: `HolFirst::update_positions_and_status` (0x5f6d20, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_update_positions_and_status(this: usize) {
    let l = League(this);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x684cd0usize); // League::update_positions_and_status
    base(this);
    let Some(p) = (0..4).find(|&k| read_u8(this + HOL_FIRST_PERIOD_WON + k) == 0).map(|k| k as i32 + 1) else {
        return;
    };
    if (l.current_stage() as i32) < p - 1 {
        return;
    }
    let n = l.club_count() as i32;
    let period_table = League(read_usize(l.stages() + 4 * (p - 1) as usize)).table();
    let Some(k) = (0..n.max(0) as usize).find(|&k| read_u8(period_table + k * league_table_row::SIZE + league_table_row::STATUS) == 1) else {
        return;
    };
    let winner = read_usize(period_table + k * league_table_row::SIZE);
    if winner == 0 {
        return;
    }
    if let Some(row) = (0..n.max(0) as usize).map(|j| LeagueTableRow(l.table() + j * league_table_row::SIZE))
        .find(|r| r.club() as usize == winner && r.status() != 0 && r.status() != 5) {
        covered!("sbE_4 eerste divisie period winner");
        row.set_status(1); // sbE_4: the period winner goes to the play-off
        let news: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(0x5f7330usize); // HolFirst::add_period_winner_news
        news(this, row.club() as usize, p as u8 as u32);
        belgian_progress_virtual(l, row.club() as usize);
    }
    let mut g = p;
    while g <= l.current_stage() as i32 {
        let stage = read_usize(l.stages() + 4 * g as usize);
        let mut j = 0i32;
        while j < l.club_count() as i32 {
            if read_i32(read_usize(exe::league_get_table_row(stage, j))) == read_i32(winner) {
                write_u8(exe::league_get_table_row(stage, j) + league_table_row::STATUS, 0xfe);
                break;
            }
            j += 1;
        }
        g += 1;
    }
    let first_open = (0..4).find(|&k| read_u8(this + HOL_FIRST_PERIOD_WON + k) == 0).unwrap_or(3);
    write_u8(this + HOL_FIRST_PERIOD_WON + first_open, 1);
}

/// Comparer for `hol_first_update_positions_and_status`: only the original (it updates the table and sends news).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_update_positions_and_status(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_FIRST_UPDATE_POSITIONS_AND_STATUS)(this)
}

/// The Eerste Divisie season: 34 rounds (date, TV slots).
pub(crate) const HOL_FIRST_ROUNDS: [FraThirdLeagueRound; 34] = [
    (14, 7, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 0: 14 Aug
    (21, 7, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 1: 21 Aug
    (28, 7, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 2: 28 Aug
    (11, 8, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 3: 11 Sep
    (15, 8, 0, 2, 2, &[(-1, -1, -1)]), // 4: 15 Sep
    (18, 8, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 5: 18 Sep
    (25, 8, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 6: 25 Sep
    (29, 8, 0, 2, 2, &[(-1, -1, -1)]), // 7: 29 Sep
    (2, 9, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 8: 2 Oct
    (13, 9, 0, 2, 2, &[(-1, -1, -1)]), // 9: 13 Oct
    (16, 9, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 10: 16 Oct
    (23, 9, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 11: 23 Oct
    (30, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 12: 30 Nov (the original's month 10 for 9)
    (6, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 13: 6 Nov
    (20, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 14: 20 Nov
    (27, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 15: 27 Nov
    (4, 11, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 16: 4 Dec
    (11, 11, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 17: 11 Dec
    (18, 11, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 18: 18 Dec
    (5, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 19: 5 Feb (+1 year)
    (12, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 20: 12 Feb (+1 year)
    (19, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 21: 19 Feb (+1 year)
    (26, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 22: 26 Feb (+1 year)
    (4, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 23: 4 Mar (+1 year)
    (11, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 24: 11 Mar (+1 year)
    (18, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 25: 18 Mar (+1 year)
    (25, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 26: 25 Mar (+1 year)
    (1, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 27: 1 Apr (+1 year)
    (8, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 28: 8 Apr (+1 year)
    (15, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 29: 15 Apr (+1 year)
    (22, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 30: 22 Apr (+1 year)
    (29, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 31: 29 Apr (+1 year)
    (7, 4, 1, 6, 2, &[(-1, -1, -1)]), // 32: 7 May (+1 year)
    (14, 4, 1, 6, 2, &[(-1, -1, -1)]), // 33: 14 May (+1 year)
];

/// Each Eerste Divisie play-off group (stages 4 and 5): 6 rounds (date, TV slots).
pub(crate) const HOL_FIRST_PLAY_OFF_ROUNDS: [FraThirdLeagueRound; 6] = [
    (17, 4, 1, 2, 2, &[(-1, -1, -1)]), // 0: 17 May (+1 year)
    (20, 4, 1, 5, 2, &[(-1, -1, -1)]), // 1: 20 May (+1 year)
    (24, 4, 1, 2, 2, &[(-1, -1, -1)]), // 2: 24 May (+1 year)
    (27, 4, 1, 5, 2, &[(-1, -1, -1)]), // 3: 27 May (+1 year)
    (31, 4, 1, 2, 2, &[(-1, -1, -1)]), // 4: 31 May (+1 year)
    (3, 5, 1, 5, 2, &[(-1, -1, -1)]), // 5: 3 Jun (+1 year)
];

// ---------- rx12_18: the Belgian Third Division: the fate news text and the club list (bel_third.cpp) ----------

/// The fate news templates of the Belgian Third Division (langlib, `.rdata`).
pub(crate) mod bel_third_fate_texts {
    /// "{}<%s - Team Name (e.g. Falkirk)>{} win {}<%s - Competition Name(e.g.First Division)>{}"
    pub(crate) const WIN_COMPETITION: usize = 0x989da4;
    /// "{}<%s - Team Name(e.g.Brighton)>{} avoid relegation"
    pub(crate) const AVOID_RELEGATION: usize = 0x987594;
    /// "{}<%s - Team Name(e.g.Brighton)>{} win promotion"
    pub(crate) const WIN_PROMOTION: usize = 0x989c18;
    /// "{}<%s - Team Name(e.g.Falkirk)>{} relegated"
    pub(crate) const RELEGATED_FROM_PLAYOFF: usize = 0x989d78;
    /// "{}<%s - Team Name(e.g.Falkirk)>{} miss out on promotion"
    pub(crate) const MISS_OUT_ON_PROMOTION: usize = 0x989d40;
    /// "{}<%s - Team Name(e.g.Brighton)>{} relegated"
    pub(crate) const RELEGATED: usize = 0x987564;
}

/// rule: the Belgian Third Division fate news: the title decider (stage 7) "win" the competition; the promotion
/// play-off (stage 8) "win promotion" or "miss out on promotion", or, when the play-off is against a Second Division
/// club, "avoid relegation" or "relegated"; the relegation play-off (stage 9) "avoid relegation", "relegated" or the
/// shared win-or-defeat sentence; the league stages (below 7) go to the Comp base
///
/// `this.build_fate_news_text(club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, text)` (virtual +0x48; the
/// club in [`G_CLUB_TABLE`] by index, the fate byte, the stage byte (signed), four values passed on, `full_sentence` and
/// the Text; `a7` is the id of the other club's competition [inference: from the play-off's caller]).
///
/// Stage below 7: the base (`exe::comp_build_fate_news_text` with every argument). Stages 7, 8 and 9 with
/// `full_sentence`: the shared tie sentence (`exe::comp_util_write_cup_tie_result_news`(club_index, a5, a8, the fate
/// dword, a6, text)). Otherwise stage 7: "win" the competition (its short gender and short name), the club's link and
/// the competition's; stage 8: fate 1 "avoid relegation" when `a7` is the Belgian Second Division's id, else "win
/// promotion"; any other fate "relegated" or "miss out on promotion" in the same way; stage 9: fate 1 "avoid
/// relegation", fate 2 or 0xff "relegated", any other fate the shared win-or-defeat sentence
/// (`exe::comp_util_write_cup_win_or_defeat_news`(club_index, a5, the fate dword, text)); each line with the club's
/// link. Any other stage, nothing.
/// Original: `BelThird::build_fate_news_text` (0x423310, bel_third.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bel_third_build_fate_news_text(this: usize, club_index: u32, fate: u32, stage: u32, code: u32, a5: u32, a6: u32, a7: u32, a8: u32, full_sentence: u32, text: usize) {
    use bel_third_fate_texts as t;
    let s = stage as u8 as i8;
    if s < 7 {
        covered!("rx12_18 belgian third league fate");
        return exe::comp_build_fate_news_text(this, club_index, fate, stage as i32, code, a5 as usize, a6, a7, a8, full_sentence, text);
    }
    if s > 9 {
        return;
    }
    // simplification: on the paths without text the original leaves al with a byte of the arguments; the callers do not read it
    covered!("rx12_18 belgian third play-off fate");
    if full_sentence != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_index, a5, a8, fate, a6, text);
    }
    let club = club_of_index(club_index);
    let through = fate as u8 == 1;
    let template = match s {
        7 => {
            let comp = League(this).competition().addr();
            qualifying_fate_line(text, t::WIN_COMPETITION, club, Some((comp + competition::SHORT_GENDER_NAME, comp + competition::SHORT_NAME)));
            link_fate_club(text, club);
            return link_fate_competition(text, comp);
        }
        8 => {
            let against_second = a7 == read_u32(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION); // rx12_18: a play-off with a Second Division club
            match (through, against_second) {
                (true, true) => t::AVOID_RELEGATION,
                (true, false) => t::WIN_PROMOTION,
                (false, true) => t::RELEGATED_FROM_PLAYOFF,
                (false, false) => t::MISS_OUT_ON_PROMOTION,
            }
        }
        _ => match fate as u8 {
            1 => t::AVOID_RELEGATION,
            2 | 0xff => t::RELEGATED,
            _ => return exe::comp_util_write_cup_win_or_defeat_news(club_index, a5, fate, text),
        },
    };
    qualifying_fate_line(text, template, club, None);
    link_fate_club(text, club);
}

/// Comparer for `bel_third_build_fate_news_text`: side by side into two Texts (`compare_text_writer`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bel_third_build_fate_news_text(this: usize, club_index: u32, fate: u32, stage: u32, code: u32, a5: u32, a6: u32, a7: u32, a8: u32, full_sentence: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BEL_THIRD_BUILD_FATE_NEWS_TEXT);
    compare_text_writer(text, || o(this, club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, text),
        |t| bel_third_build_fate_news_text(this, club_index, fate, stage, code, a5, a6, a7, a8, full_sentence, t),
        || format!("bel_third_build_fate_news_text(club {}, fate {}, stage {}, a7 {:#x}, full {})", club_index, fate as u8, stage as u8 as i8, a7, full_sentence));
}

/// The 32 clubs of the Belgian Third Division's two groups in table order: group A's (the league's own table) at 0 to
/// its `club_count` − 1, then group B's (the table of `stages()`[0]) from there.
unsafe fn bel_third_clubs(this: League) -> Vec<(usize, usize)> {
    let n = this.club_count();
    let group_b = League(read_usize(this.stages()));
    let mut v = Vec::new();
    for i in 0..n.max(0) as usize {
        v.push((i, read_usize(this.table() + i * league_table_row::SIZE)));
    }
    // the original walks group B with group A's count too (both have 16 clubs)
    for j in 0..n.max(0) as usize {
        v.push((n as usize + j, read_usize(group_b.table() + j * league_table_row::SIZE)));
    }
    v
}

/// A new array of the Belgian Third Division's clubs and its count: the count is 32 whatever the groups hold; the array
/// of 0x80 bytes (`exe::crt_malloc`; out of memory, the box of bel_third.cpp line 0x69b and the count 0) holds group A's
/// clubs and then group B's (`bel_third_clubs`; group B is walked with group A's count, the same 16 in the game).
/// Original: `BelThird::get_club_array` (0x423f00, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_third_get_club_array(this: usize, out: *mut usize, n: *mut i16) {
    let this = League(this);
    *n = 0x20; // rx12_18: the count of the two groups
    let p = exe::crt_malloc(0x80);
    *out = p;
    if p == 0 {
        show_error_at(0x989d04, 0x69b);
        *n = 0;
        return;
    }
    covered!("rx12_18 belgian third clubs");
    for (k, club) in bel_third_clubs(this) {
        write_usize(p + 4 * k, club);
    }
}

/// Comparer for `bel_third_get_club_array`: only the original runs (it allocates the list the caller frees); the count
/// must be 32 and the list hold `bel_third_clubs`.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_get_club_array(this: usize, out: *mut usize, n: *mut i16) {
    original_fn::<unsafe extern "thiscall" fn(usize, *mut usize, *mut i16)>(IDX_BEL_THIRD_GET_CLUB_ARRAY)(this, out, n);
    if *out == 0 {
        return;
    }
    let plan = bel_third_clubs(League(this));
    let got: Vec<(usize, usize)> = plan.iter().map(|&(k, _)| (k, read_usize(*out + 4 * k))).collect();
    SCOREBOARD.record(*n == 0x20 && got == plan, || format!("bel_third_get_club_array({:#x}) count {}: original {:x?} plan {:x?}", this, *n, got, plan));
}
