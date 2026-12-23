use super::*;

/// adds the grade to the referee's record (17 bytes at [this] + id × 17, id in 0..`G_OFFICIAL_COUNT`):
/// `official_stats::CARDS` the cards, words +8 and `official_stats::GRADE_SUM` the fouls and the grade,
/// `official_stats::LAST_GRADE` the last grade, `official_stats::MATCHES` the matches and +4 the average
/// (`official_stats::GRADE_SUM` / `official_stats::MATCHES`, float). Compared side by side (the record)
/// Original: `record_referee_grade` (0x79ce10, officials_manager.cpp (208 bytes), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn record_referee_grade(this: usize, r: *const u8) {
    let base = *(this as *const usize);
    if base == 0 || r.is_null() {
        return;
    }
    let id = *(r as *const i32);
    if id < 0 || id >= *(G_OFFICIAL_COUNT as *const i32) {
        return;
    }
    let f = base + id as usize * 17;
    *((f + official_stats::CARDS) as *mut u8) = (*((f + official_stats::CARDS) as *mut u8)).wrapping_add(*r.add(4));
    *((f + 8) as *mut i16) = (*((f + 8) as *mut i16)).wrapping_add(*r.add(5) as i8 as i16);
    *((f + official_stats::GRADE_SUM) as *mut i16) = (*((f + official_stats::GRADE_SUM) as *mut i16)).wrapping_add(*r.add(6) as i8 as i16);
    *((f + official_stats::LAST_GRADE) as *mut u8) = *r.add(6);
    *((f + official_stats::MATCHES) as *mut i16) = (*((f + official_stats::MATCHES) as *mut i16)).wrapping_add(1);
    if *((f + official_stats::MATCHES) as *mut i16) != 0 {
        *((f + 4) as *mut f32) = (*((f + official_stats::GRADE_SUM) as *mut i16) as f64 / *((f + official_stats::MATCHES) as *mut i16) as f64) as f32;
    }
}

/// Region of the official's 17-byte record that `record_referee_grade` touches (empty if id invalid).
pub(crate) unsafe fn official_record_region(manager: usize, id: i32) -> Vec<(usize, usize)> {
    let base = read_usize(manager);
    if base == 0 || id < 0 || id >= read_i32(G_OFFICIAL_COUNT) {
        return Vec::new();
    }
    vec![(base + id as usize * 17, 17)]
}

/// Record of official i (0x2b bytes in [0xae23e8]).
pub(crate) unsafe fn official_record(i: i32) -> usize {
    read_usize(G_OFFICIAL_TABLE).wrapping_add((i as isize * 0x2b) as usize)
}

/// Original's fatal out-of-memory end: box at officials_manager.cpp line, cleanup and exit(-1).
pub(crate) unsafe fn officials_out_of_memory(row: u32) -> ! {
    show_error_at(0xa6a22c, row);
    let exit: unsafe extern "C" fn(i32) -> ! = core::mem::transmute(FN_CRT_EXIT);
    exe::game_fatal_cleanup();
    exe::shared_noop_ret0_5a8f60();
    exit(-1)
}

/// Calls the game's qsort (`exe::crt_qsort`) with the given comparison routine.
pub(crate) unsafe fn officials_manager_crt_qsort(base: usize, n: u32, size: u32, cmp: usize) {
    exe::crt_qsort(base, n, size, cmp);
}

/// Calls the game's calloc (`exe::crt_calloc`).
pub(crate) unsafe fn crt_calloc(n: u32, size: u32) -> usize {
    exe::crt_calloc(n, size)
}

/// Calls the game's free (`exe::crt_free`).
pub(crate) unsafe fn crt_free(p: usize) {
    exe::crt_free(p);
}

/// Sets up the referees on a new game: reviews them, sorts them by nation and quality, keeps 6 per nation (61 in some
/// nations), builds the per-nation blocks with one slot per league, draws the missing referees and shares the nation's
/// referees among the slots. `OfficialsManager::set_up_officials()`, from the constructor (0x79b580) on a new game. It
/// reviews the records (`officials_manager_validate_officials`), sorts them by nation and quality (qsort
/// `officials_manager_compare_nation_then_quality_desc`) and, per nation, keeps the first 6 (nation with
/// `nation::LEAGUE_SELECTED` zero) or 61 (the first of each nation after the first one is not kept: the count restarts
/// on it), copied (`officials_manager_operator`) into a new table; the per-nation blocks
/// (`officials_manager_fields::NATION_BLOCKS`, 0x102 bytes: +0 the nation, `officials_nation_block::REFEREE_COUNT` the
/// referees, `officials_nation_block::FIRST_REFEREE` the first, `officials_nation_block::DEMAND` the demand,
/// `officials_nation_block::COMP_COUNT` the competitions and 15 slots of 16 bytes at
/// `officials_nation_block::COMP_SLOTS`): each league (`exe::comp_util_is_league_division`, not a friendly
/// `exe::friendly_is_friendly_competition`, with nation `nation()`) gets a slot with the demand (`league::CLUB_COUNT`
/// of the competition) / 2 + 10; a nation with competitions asks for the largest × the number and, if short, draws the
/// missing ones (`officials_manager_add_random_officials`); without competitions and with fewer than 5, it draws up to
/// the nation's `nation::REPUTATION` (1..5). The indexes (+0), the first of each nation and, per nation, the slots
/// sorted (qsort `officials_manager_compare_comp_level`) with each one's share; `officials_manager_fields::BUSY_COUNT`
/// the count and `officials_manager_fields::BUSY_FLAGS` the flags (calloc).
/// Original: `OfficialsManager::set_up_officials` (0x79bf60, officials_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn set_up_officials(this: usize) {
    exe::officials_manager_validate_officials();
    officials_manager_crt_qsort(read_usize(G_OFFICIAL_TABLE), read_i32(G_OFFICIAL_COUNT) as u32, 0x2b, 0x79d4e0);
    let n = read_i32(G_OFFICIAL_COUNT);
    let marks = crt_calloc(n as u32, 1);
    let mut ficam = 0i32;
    if n > 0 {
        let mut current = read_usize(official_record(0) + official::NATION);
        let mut group = 0i32;
        for i in 0..n {
            let nation = read_usize(official_record(i) + official::NATION);
            if nation != current {
                group = 0;
                current = nation;
                continue;
            }
            let m = (marks + i as usize) as *mut u8;
            if nation == 0 {
                *m = 0;
                continue;
            }
            let limit = if read_u8(nation + nation::LEAGUE_SELECTED) == 0 { 5 } else { 0x3c }; // cqg9: the referees who stay per nation
            if group <= limit {
                ficam += 1;
                *m = 1;
                covered!("cqg_9 referee kept");
            } else {
                *m = 0;
            }
            group += 1;
        }
    }
    let new = crt_calloc(ficam as u32, 0x2b);
    let mut dst = new;
    let mut i = 0i32;
    while i < read_i32(G_OFFICIAL_COUNT) {
        if read_u8(marks + i as usize) != 0 {
            exe::official_operator_3d(dst, official_record(i));
            dst += 0x2b;
        }
        i += 1;
    }
    crt_free(read_usize(G_OFFICIAL_TABLE));
    write_u32(G_OFFICIAL_TABLE, new as u32);
    write_u32(G_OFFICIAL_COUNT, ficam as u32);
    let nations = read_i32(G_NATION_COUNT);
    let blocos = exe::crt_malloc((nations as u32).wrapping_mul(0x102));
    write_u32(this + officials_manager_fields::NATION_BLOCKS, blocos as u32);
    if blocos == 0 {
        officials_out_of_memory(0x1ff);
    }
    for k in 0..nations.max(0) {
        let b = blocos + k as usize * 0x102;
        write_i16(b + officials_nation_block::COMP_COUNT, 0);
        write_u32(b + officials_nation_block::REFEREE_COUNT, 0);
        write_u32(b + officials_nation_block::FIRST_REFEREE, 1_000_000);
        write_u32(b + officials_nation_block::DEMAND, 0);
        write_u32(b, k as u32);
        for j in 0..0xf {
            let v = b + officials_nation_block::COMP_SLOTS + 16 * j;
            write_u32(v, 1_000_000);
            write_u32(v + 4, 0);
            write_u32(v + 8, 0);
            write_u32(v + 0xc, 0xffff_ffff);
        }
    }
    for k in 0..read_i32(G_COMP_OBJECT_COUNT).max(0) {
        if read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * k as usize) == 0 || exe::comp_util_is_league_division(k) == 0 {
            continue;
        }
        let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add(k as usize * 0x6b));
        if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
            continue;
        }
        let nation = comp.nation();
        if nation.is_null() {
            continue;
        }
        let b = blocos.wrapping_add((read_i32(nation.addr()) as isize * 0x102) as usize);
        // fix (DEFEITOS_DO_ORIGINAL 0x79bf60): the block has 15 slots and the original writes the 16th into the next
        // nation's block; as the CLZ.DLL does, the extra league gets no slot and takes the nation's general band
        if read_i16(b + officials_nation_block::COMP_COUNT) >= 0xf {
            fixed!("0x79bf60", "league {} beyond the 15 slots of its nation: no slot", k);
            continue;
        }
        let v = b.wrapping_add((read_i16(b + officials_nation_block::COMP_COUNT) as isize * 0x10) as usize);
        write_u32(v + 0x1e, k as u32);
        let request = read_i16(read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * k as usize) + league::CLUB_COUNT) as i32 / 2 + 0xa; // cqg9: the slot request
        covered!("cqg_9 competition slot");
        write_u32(v + 0x1a, request as u32);
        if read_i32(v + 0x1a) > read_i32(b + officials_nation_block::DEMAND) {
            write_u32(b + officials_nation_block::DEMAND, read_usize(v + 0x1a) as u32);
        }
        write_i16(b + officials_nation_block::COMP_COUNT, read_i16(b + officials_nation_block::COMP_COUNT).wrapping_add(1));
    }
    for i in 0..read_i32(G_OFFICIAL_COUNT).max(0) {
        let b = blocos.wrapping_add((read_i32(read_usize(official_record(i) + official::NATION)) as isize * 0x102) as usize);
        write_u32(b + officials_nation_block::REFEREE_COUNT, read_usize(b + officials_nation_block::REFEREE_COUNT).wrapping_add(1) as u32);
    }
    for k in 0..read_i32(G_NATION_COUNT).max(0) {
        let b = blocos + k as usize * 0x102;
        let nation = read_usize(G_NATION_TABLE).wrapping_add(k as usize * nation::SIZE);
        let c = read_i16(b + officials_nation_block::COMP_COUNT);
        if c > 0 {
            write_u32(b + officials_nation_block::DEMAND, (c as i32).wrapping_mul(read_i32(b + officials_nation_block::DEMAND)) as u32);
            if read_i32(b + officials_nation_block::DEMAND) > read_i32(b + officials_nation_block::REFEREE_COUNT) {
                exe::officials_manager_add_random_officials(read_i32(b + officials_nation_block::DEMAND) - read_i32(b + officials_nation_block::REFEREE_COUNT), nation);
                write_u32(b + officials_nation_block::REFEREE_COUNT, read_usize(b + officials_nation_block::DEMAND) as u32);
            }
        } else if read_i32(b + officials_nation_block::REFEREE_COUNT) < 5 {
            if read_i16(nation + nation::REPUTATION) == 0 {
                write_i16(nation + nation::REPUTATION, 1);
            }
            exe::officials_manager_add_random_officials((read_i16(nation + nation::REPUTATION) as i32).min(5), nation);
            write_u32(b + officials_nation_block::REFEREE_COUNT, (read_i16(read_usize(G_NATION_TABLE).wrapping_add(k as usize * nation::SIZE) + nation::REPUTATION) as i32).min(5) as u32);
        }
    }
    for i in 0..read_i32(G_OFFICIAL_COUNT).max(0) {
        write_u32(official_record(i), i as u32);
    }
    for i in 0..read_i32(G_OFFICIAL_COUNT).max(0) {
        let r = official_record(i);
        let b = blocos.wrapping_add((read_i32(read_usize(r + official::NATION)) as isize * 0x102) as usize);
        if read_i32(r) < read_i32(b + officials_nation_block::FIRST_REFEREE) {
            write_u32(b + officials_nation_block::FIRST_REFEREE, read_usize(r) as u32);
        }
    }
    for k in 0..read_i32(G_NATION_COUNT).max(0) {
        let b = read_usize(this + officials_manager_fields::NATION_BLOCKS) + k as usize * 0x102;
        let c = read_i16(b + officials_nation_block::COMP_COUNT);
        if c == 0 {
            continue;
        }
        officials_manager_crt_qsort(b + officials_nation_block::COMP_SLOTS, c as i32 as u32, 0x10, 0x79d410);
        let mut j = 0i32;
        while j < read_i16(b + officials_nation_block::COMP_COUNT) as i32 {
            let c = read_i16(b + officials_nation_block::COMP_COUNT) as i32;
            covered!("cqg_9 part of the slot");
            write_u32(b + 0x16 + 16 * j as usize, (read_i32(b + officials_nation_block::REFEREE_COUNT) / c) as u32); // cqg9: the share of each slot
            let c = read_i16(b + officials_nation_block::COMP_COUNT) as i32;
            write_u32(b + officials_nation_block::COMP_SLOTS + 16 * j as usize, (read_i32(b + officials_nation_block::REFEREE_COUNT).wrapping_mul(j) / c).wrapping_add(read_i32(b + officials_nation_block::FIRST_REFEREE)) as u32);
            j += 1;
        }
    }
    let total = read_i32(G_OFFICIAL_COUNT);
    write_u32(this + officials_manager_fields::BUSY_COUNT, total as u32);
    let m = crt_calloc(total as u32, 1);
    write_u32(this + officials_manager_fields::BUSY_FLAGS, m as u32);
    if m == 0 {
        officials_out_of_memory(0x2dd);
    }
    crt_free(marks);
}

/// Orders a nation's referee slots by competition level (the invalid ones last or first), tie by id.
/// `officials_manager_compare_comp_level(a, b)` (cdecl), the order of a nation's competition slots (qsort of
/// `set_up_officials`, 16-byte entries with the competition at `officials_comp_slot::COMP_ID`): `a`'s competition
/// outside 0..`G_CLUB_COMP_COUNT`: 1; `b`'s outside: −1; by level (`competition::REPUTATION`, word, of the 0x6b-byte
/// competition in `G_CLUB_COMP_TABLE`); same level: the difference of the ids.
/// Original: `officials_manager_compare_comp_level` (0x79d410, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn officials_manager_compare_comp_level(a: usize, b: usize) -> i32 {
    let (ca, cb) = (read_i32(a + officials_comp_slot::COMP_ID), read_i32(b + officials_comp_slot::COMP_ID));
    let max = read_i32(G_CLUB_COMP_COUNT);
    if ca < 0 || ca > max {
        return 1;
    }
    if cb < 0 || cb > max {
        return -1;
    }
    let base = read_i32(G_CLUB_COMP_TABLE) as u32 as usize;
    let sa = read_i16(base.wrapping_add((ca as isize * 0x6b + (competition::REPUTATION as isize)) as usize));
    let signed_byte_at = read_i16(base.wrapping_add((cb as isize * 0x6b + (competition::REPUTATION as isize)) as usize));
    if sa == signed_byte_at {
        return ca.wrapping_sub(cb);
    }
    sa as i32 - signed_byte_at as i32
}

/// Official's sorting quality: byte +0x28 x 50 + word +0x22, in 16 bits.
pub(crate) unsafe fn official_quality(r: usize) -> i16 {
    (read_i8(r + official::REFEREEING) as i16).wrapping_mul(0x32).wrapping_add(read_i16(r + official::REPUTATION)) // cqh7: the quality weight
}

/// Nation id of the official ([+0x16] + 0).
pub(crate) unsafe fn official_nation_id(r: usize) -> i32 {
    read_i32(read_i32(r + official::NATION) as u32 as usize)
}

/// Orders the referees by nation and, within it, by quality (+0x28 × 50 + +0x22) from highest to lowest; tie by index,
/// descending.
///
/// `officials_manager_compare_nation_then_quality_desc(a, b)` (cdecl), the qsort order of `set_up_officials` (those kept per
/// nation): by nation (id) and, within it, by quality from highest to lowest; tie: `b`'s index +0 minus `a`'s.
/// Original: `officials_manager_compare_nation_then_quality_desc` (0x79d4e0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn officials_manager_compare_nation_then_quality_desc(a: usize, b: usize) -> i32 {
    let (na, nb) = (official_nation_id(a), official_nation_id(b));
    if na != nb {
        return na.wrapping_sub(nb);
    }
    let (ka, kb) = (official_quality(a), official_quality(b));
    covered!("cqh_7 descending order");
    if ka == kb {
        return read_i32(b).wrapping_sub(read_i32(a)); // cqh7: the tie by the index
    }
    kb as i32 - ka as i32
}

/// Orders the referees by nation and by quality from lowest to highest; tie by index, ascending.
///
/// `officials_manager_compare_nation_then_quality_asc(a, b)` (cdecl), the qsort order of `officials_manager_add_random_officials` (after the new
/// referees): by nation and by quality from lowest to highest; tie: `a`'s index +0 minus `b`'s.
/// Original: `officials_manager_compare_nation_then_quality_asc` (0x79d480, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn officials_manager_compare_nation_then_quality_asc(a: usize, b: usize) -> i32 {
    let (na, nb) = (official_nation_id(a), official_nation_id(b));
    if na != nb {
        return na.wrapping_sub(nb);
    }
    let (ka, kb) = (official_quality(a), official_quality(b));
    covered!("cqh_7 ascending order");
    if ka == kb {
        return read_i32(a).wrapping_sub(read_i32(b));
    }
    ka as i32 - kb as i32 // cqh7: a ordem crescente
}

/// The nation's officials block in the manager (0x102 bytes in [this+0xc]: counts, first index, league bands).
pub(crate) unsafe fn nation_officials_block(this: usize, nation: i32) -> usize {
    read_usize(this + officials_manager_fields::NATION_BLOCKS).wrapping_add(nation.wrapping_mul(0x102) as usize)
}

/// Nation id of the club (+0x53), or None without nation.
pub(crate) unsafe fn officials_manager_club_nation_id(club: Club) -> Option<i32> {
    let n = club.nation().addr();
    if n != 0 { Some(read_i32(n)) } else { None }
}

/// Chooses a match referee: the referee range for the competition, a random one in it and the next free one.
/// `OfficialsManager::choose_match_official(game, out)`, from setting up the day (`set_up_the_day`, output at +0x2e of
/// the match). Removed match (−2): 0 (eax 0xffffff00, as in the original). The referee range: without a competition,
/// the home club's nation (`home_club()`, `nation()`) or a random one; a friendly
/// (`FN_FRIENDLY_IS_FRIENDLY_COMPETITION` on `G_FRIENDLY`), the home club's; a competition without an object
/// (`G_COMP_OBJECT_TABLE`), as without a competition; a competition of types 2 and 4 (`club_sides()`), the top quarter
/// (ftol of 0.75 and 0.25 of the count) of the first nation, starting from a random one, of the continent
/// (`continent()` of the competition, or `nation::CONTINENT` of the home club's nation, of the away club's, or a random
/// one) that is not that of either club (a neutral nation); in the others, the competition's range in its nation's
/// block (`nation()`; or the home club's, the away club's, or a random one), the last that matches, or the whole block.
/// Count 1: the first; otherwise first + random(count − 1). Busy (the byte of the referee's id in
/// `officials_manager_fields::BUSY_FLAGS`): the next in the range, wrapping around; all busy, the drawn one. Writes the
/// index (word) and returns 1 in al (the rest of eax with the index, as in the original).
/// Original: `OfficialsManager::choose_match_official` (0x79c7b0, officials_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn choose_match_official(this: usize, game: usize, out: usize) -> u32 {
    let game = Fixture(game);
    if read_i32(game.addr()) == -2 {
        return 0xffff_ff00;
    }
    let nations = read_i32(G_NATION_COUNT);
    let home = game.home_club();
    let away = game.away_club();
    let comp = game.competition();
    let band_of_nation = |nation_id: i32| {
        let b = nation_officials_block(this, nation_id);
        (read_i32(b + officials_nation_block::FIRST_REFEREE), read_i32(b + officials_nation_block::REFEREE_COUNT))
    };
    let (ini, n) = if comp.is_null() {
        band_of_nation(officials_manager_club_nation_id(home).unwrap_or_else(|| random(nations)))
    } else {
        if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
            band_of_nation(read_i32(home.nation().addr())) // like the original, without checking the nation
        } else {
            let c = Cup(read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(read_i32(comp.addr()).wrapping_mul(4) as usize)));
            if c.is_null() {
                band_of_nation(officials_manager_club_nation_id(home).unwrap_or_else(|| random(nations)))
            } else {
                let kind = c.club_sides() as i8;
                if kind == 2 || kind == 4 {
                    let continent_of = |club: Club| {
                        let n = club.nation().addr();
                        if n != 0 && read_usize(n + nation::CONTINENT) != 0 { Some(read_i32(read_usize(n + nation::CONTINENT))) } else { None }
                    };
                    let continent = if comp.continent() != 0 {
                        read_i32(comp.continent())
                    } else if let Some(k) = continent_of(home) {
                        k
                    } else if let Some(k) = continent_of(away) {
                        k
                    } else {
                        random(read_i32(G_CONTINENT_COUNT))
                    };
                    let start = random(nations);
                    let mut k = start;
                    loop {
                        let nation = read_usize(G_NATION_TABLE).wrapping_add(k.wrapping_mul(0x122) as usize);
                        let cont = read_usize(nation + nation::CONTINENT);
                        if cont != 0 && read_i32(cont) == continent
                            && officials_manager_club_nation_id(home) != Some(read_i32(nation))
                            && officials_manager_club_nation_id(away) != Some(read_i32(nation))
                        {
                            break;
                        }
                        k += 1;
                        if k >= read_i32(G_NATION_COUNT) {
                            k = 0;
                        }
                        if k == start {
                            break;
                        }
                    }
                    let b = nation_officials_block(this, k);
                    let count = read_i32(b + officials_nation_block::REFEREE_COUNT) as f64;
                    covered!("cpy_8 neutral referee");
                    (read_i32(b + officials_nation_block::FIRST_REFEREE).wrapping_sub(ftol(count * -0.75)), ftol(count * 0.25)) // cpy8: the top quarter
                } else {
                    let nation_id = if !comp.nation().is_null() {
                        read_i32(comp.nation().addr())
                    } else if let Some(k) = officials_manager_club_nation_id(home) {
                        k
                    } else if let Some(k) = officials_manager_club_nation_id(away) {
                        k
                    } else {
                        random(nations)
                    };
                    let b = nation_officials_block(this, nation_id);
                    let id = read_i32(comp.addr());
                    let mut found = None;
                    for f in 0..read_i16(b + officials_nation_block::COMP_COUNT).max(0) as usize {
                        let e = b + officials_nation_block::COMP_SLOTS + f * 0x10;
                        if read_i32(e + officials_comp_slot::COMP_ID) == id {
                            found = Some((read_i32(e), read_i32(e + officials_comp_slot::SHARE)));
                        }
                    }
                    match found {
                        Some(band) => {
                            covered!("cpy_8 league band");
                            band // cpy8: the league band
                        }
                        None => (read_i32(b + officials_nation_block::FIRST_REFEREE), read_i32(b + officials_nation_block::REFEREE_COUNT)),
                    }
                }
            }
        }
    };
    let drawn = if n == 1 {
        ini
    } else {
        covered!("cpy_8 drawn referee");
        ini.wrapping_add(random(n.wrapping_sub(1))) // cpy8: the random draw within the band
    };
    let occupied = |k: i32| {
        let sheet = read_usize(G_OFFICIAL_TABLE).wrapping_add(k.wrapping_mul(0x2b) as usize);
        read_u8(read_usize(this + officials_manager_fields::BUSY_FLAGS).wrapping_add(read_usize(sheet))) != 0
    };
    let mut k = drawn;
    if occupied(k) {
        let end = n.wrapping_add(ini);
        loop {
            k += 1;
            if k >= end {
                k = ini;
            }
            if k == drawn || !occupied(k) {
                break;
            }
        }
    }
    write_i16(out, k as i16);
    (k as u32 & 0xffff_ff00) | 1
}

/// Clears the daily referee busy bytes. `OfficialsManager::clear_busy_flags`, in the day loop (0x5cccd0) and in the run
/// up to the start date (0x5cc850): zeroes the `officials_manager_fields::BUSY_COUNT` busy bytes at
/// `officials_manager_fields::BUSY_FLAGS` (the count and the vector re-read at each step). Returns the count (0 if not
/// positive), like the original's eax.
/// Original: `OfficialsManager::clear_busy_flags` (0x79bf40, officials_manager.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn clear_busy_flags(this: usize) -> u32 {
    let mut i = 0i32;
    while i < read_i32(this + officials_manager_fields::BUSY_COUNT) {
        write_u8(read_usize(this + officials_manager_fields::BUSY_FLAGS).wrapping_add(i as usize), 0);
        i += 1;
    }
    i as u32
}

/// At each league's season start, replaces the referees of its range over 45 (or over 40, one in three) with new random
/// ones and clears the range's statistics rows. `OfficialsManager::renew_officials(comp)`, at the start of each
/// league's season (83 callers). Without a competition, without an object (`G_COMP_OBJECT_TABLE`), of types 4 and 2
/// (`club_sides()`), or without `exe::comp_util_is_league_division`: 0. The competition's range in its nation's block
/// (`nation()`, or a random one), the first that matches, or the whole block. Each referee of the range (0x2b-byte
/// records in `G_OFFICIAL_TABLE`; null record: the "Error" box): over 45 years old (the year as a byte, minus 1 before
/// his birthday), or over 40 and random(3) zero, becomes another: two names from his nation
/// (`exe::database_pick_first_name_for_nation`, `set_first_name` and `set_second_name`), `set_discipline` random(16) +
/// 5 (or, with random(10) zero, random(11) + random(11)), the year (`set_birth_year`) game year − 27 + random(5) and
/// the day (`set_birth_day`) random(340). Then it zeroes the statistics rows (17 bytes at [this]) of each referee of
/// the range (`official_stats::AVERAGE_GRADE`, `official_stats::FOULS`, `official_stats::GRADE_SUM`,
/// `official_stats::MATCHES`, `official_stats::CARDS`; the `add eax, 0x11` at 0x79d149 stays inside the loop). Returns
/// 1 (only al counts).
/// Original: `OfficialsManager::renew_officials` (0x79cee0, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn renew_officials(this: usize, comp: usize) -> u8 {
    let comp = Competition(comp);
    if comp.is_null() {
        return 0;
    }
    let c = Cup(read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(read_i32(comp.addr()).wrapping_mul(4) as usize)));
    if c.is_null() || c.club_sides() == 4 || c.club_sides() == 2 {
        return 0;
    }
    if exe::comp_util_is_league_division(read_i32(comp.addr())) == 0 {
        return 0;
    }
    let nation_id = if !comp.nation().is_null() { read_i32(comp.nation().addr()) } else { random(read_i32(G_NATION_COUNT)) };
    let b = nation_officials_block(this, nation_id);
    let mut band = None;
    for f in 0..read_i16(b + officials_nation_block::COMP_COUNT).max(0) as usize {
        let e = b + officials_nation_block::COMP_SLOTS + f * 0x10;
        if read_i32(e + officials_comp_slot::COMP_ID) == read_i32(comp.addr()) {
            band = Some((read_i32(e), read_i32(e + officials_comp_slot::SHARE)));
            break;
        }
    }
    let (ini, n) = band.unwrap_or((read_i32(b + officials_nation_block::FIRST_REFEREE), read_i32(b + officials_nation_block::REFEREE_COUNT)));
    for k in 0..n.max(0) {
        let referee = Official(read_usize(G_OFFICIAL_TABLE).wrapping_add(ini.wrapping_add(k).wrapping_mul(0x2b) as usize));
        if referee.is_null() {
            show_error_at(0xa6a22c, 0xa61);
            continue;
        }
        let year = read_u8(G_CURRENT_DATE_YEAR);
        let dif = (referee.birth_day() as i32).wrapping_sub(read_i16(G_CURRENT_DATE) as i32);
        let age = if dif > 0 { year.wrapping_sub(referee.birth_year() as u8).wrapping_sub(1) } else { year.wrapping_sub(referee.birth_year() as u8) } as i8;
        if age <= 0x28 || (age <= 0x2d && random(3) != 0) {
            continue;
        }
        covered!("cpy_8 referee renewed");
        let nation = referee.nation();
        let n1 = exe::database_pick_first_name_for_nation(nation);
        referee.set_first_name(n1);
        // fix (DEFEITOS_DO_ORIGINAL 0x79cee0): the original picks the second name with the first-name routine too
        let n2 = exe::database_pick_second_name_for_nation(referee.nation());
        fixed!("0x79cee0", "referee second name from the second-name table");
        referee.set_second_name(n2);
        referee.set_discipline(if random(10) != 0 {
            (random(0x10) as u8).wrapping_add(5)
        } else {
            let a = random(0xb) as u8;
            a.wrapping_add(random(0xb) as u8)
        });
        let r5 = random(5);
        let base = (read_i16(G_CURRENT_DATE_YEAR) as u16).wrapping_sub(0x1b);
        referee.set_birth_year(((r5 as u16).wrapping_add(base)) as i16);
        referee.set_birth_day((random(0x154) as u16) as i16);
    }
    for k in 0..n.max(0) {
        let row = read_usize(this).wrapping_add(ini.wrapping_add(k).wrapping_mul(0x11) as usize);
        write_u8(row + official_stats::CARDS, 0);
        write_u16(row + official_stats::FOULS, 0);
        write_u16(row + official_stats::GRADE_SUM, 0);
        write_u16(row + official_stats::MATCHES, 0);
        write_u32(row + official_stats::AVERAGE_GRADE, 0);
    }
    1
}

/// Random byte: random(n) + k.
pub(crate) unsafe fn random_byte_plus(n: i32, k: u8) -> u8 {
    (random(n) as u8).wrapping_add(k)
}

/// A new referee record in `r` (0x2b bytes) for nation `nacao`, in the order of `0x79c6aa`.
///
/// First and second name by weight (`0x539b90`, `0x53a0e0`), the nation (`+0x16`), the words `+0x22` random draw(80) +
/// 1, `+0x1e` and `+0x20` random draw(80) + 40 (the byte extended), bytes `+0x24`..`+0x26` random draw(10) + 5 and
/// `+0x27`..`+0x2a` random draw(10) + 7, `+0x1a` zero, the year (`+0xe`) 1960 + random draw(10) and the day (`+0xc`)
/// random draw(300) + 1.
///
/// It does not write `+0` and `+0x10`..`+0x15` (the original routine leaves whatever the realloc brought).
pub(crate) unsafe fn generate_official(r: usize, nation: Nation) {
    write_usize(r + 4, exe::database_pick_first_name_by_weight(nation));
    write_usize(r + 8, exe::database_pick_second_name_by_weight(nation));
    write_usize(r + official::NATION, nation.addr());
    write_i16(r + official::REPUTATION, random_byte_plus(0x50, 1) as i8 as i16); // cpy9: a nota +0x22
    write_i16(r + official::CURRENT_ABILITY, random_byte_plus(0x50, 0x28) as i8 as i16);
    write_i16(r + official::POTENTIAL_ABILITY, random_byte_plus(0x50, 0x28) as i8 as i16);
    for o in [official::ALLOWING_FLOW, official::DISCIPLINE, official::IMPORTANT_MATCHES] {
        write_u8(r + o, random_byte_plus(10, 5));
    }
    write_u8(r + official::PRESSURE, random_byte_plus(10, 7));
    write_u8(r + official::REFEREEING, random_byte_plus(10, 7)); // cpy9: o atributo +0x28
    write_u8(r + official::RUNNING_LINE, random_byte_plus(10, 7));
    write_u8(r + official::TIMEKEEPING, random_byte_plus(10, 7));
    write_usize(r + official::CITY, 0);
    write_i16(r + official::BIRTH_YEAR, random(10).wrapping_add(0x7a8) as i16);
    write_i16(r + official::BIRTH_DAY, random(0x12c).wrapping_add(1) as i16);
}

/// Reallocates the referee table, generates `count` new referees of the nation and sorts the table by nation and
/// quality. `officials_manager_add_random_officials(count, nation)` (thiscall with this unused, ret 8), from setting up
/// the referees of a new game (`set_up_officials`, in nations with few referees). A nation without a continent
/// (`continent()`): nothing. It reallocates the table (`G_OFFICIAL_TABLE`, `exe::crt_realloc`) to `G_OFFICIAL_COUNT` +
/// count records (out of memory: error and the game stops), generates `count` new records at the end
/// (generate_official: names by weight, random ratings and attributes, born in the 1960s), adds the count to
/// `G_OFFICIAL_COUNT` and sorts the whole table (qsort `exe::crt_qsort` with
/// `officials_manager_compare_nation_then_quality_asc`: nation, +0x28 × 50 + +0x22, id).
/// Original: `officials_manager_add_random_officials` (0x79c5c0, officials_manager.cpp, thiscall (this sem uso), ret 8).
pub(crate) unsafe extern "thiscall" fn officials_manager_add_random_officials(_this: usize, count: i32, nation: usize) {
    let nation = Nation(nation);
    if !nation.is_null() && nation.continent() == 0 {
        return;
    }
    let before = read_i32(G_OFFICIAL_COUNT);
    let t = exe::crt_realloc(read_usize(G_OFFICIAL_TABLE), (before.wrapping_add(count).wrapping_mul(0x2b)) as u32);
    write_usize(G_OFFICIAL_TABLE, t);
    if t == 0 {
        fatal_error_at(0xa6a22c, 0x342);
    }
    let mut r = t.wrapping_add(before.wrapping_mul(0x2b) as usize);
    for _ in 0..count.max(0) {
        covered!("cpy_9 new referee");
        generate_official(r, nation);
        r += 0x2b;
    }
    let n = read_i32(G_OFFICIAL_COUNT).wrapping_add(count);
    write_i32(G_OFFICIAL_COUNT, n);
    covered!("cpy_9 sort");
    exe::crt_qsort(read_usize(G_OFFICIAL_TABLE), (n) as u32, 0x2b, 0x79d480); // cpy9: ordenar a tabela
}

/// Does the dry-run generated record match the table record in the fields `officials_manager_add_random_officials` writes (+4..+0x10, +0x16..+0x2b)?
pub(crate) unsafe fn same_official_record(g: &[u8; 0x2b], f: usize) -> bool {
    let t = core::slice::from_raw_parts(f as *const u8, 0x2b);
    g[4..0x10] == t[4..0x10] && g[0x16..] == t[0x16..]
}

/// If an attribute byte is outside 1..20, replaces it with the value from f.
pub(crate) unsafe fn fix_official_attribute(e: usize, o: usize, f: impl FnOnce() -> u8) {
    let v = read_u8(e + o) as i8;
    if v <= 0 || v > 0x14 {
        write_u8(e + o, f());
    }
}

/// Repairs each referee record: the nation from the names, out-of-range ratings and attributes drawn again, and a
/// too-old birth date. `officials_manager_validate_officials()` (cdecl), at the start of setting up the referees of a
/// new game (`set_up_officials`). For each of the `G_OFFICIAL_COUNT` records (0x2b bytes in `G_OFFICIAL_TABLE`):
/// without a nation (`official::NATION`), the one from the nation table by the index (`names::NATION`) of the first
/// name (+4), of the second (+8), or a random one; the words `official::REPUTATION`, `official::CURRENT_ABILITY` and
/// `official::POTENTIAL_ABILITY` outside 1..200: random(80) + 1 plus the nation's byte `nation::REPUTATION`
/// (`official::REPUTATION`) or 4 times it (`official::CURRENT_ABILITY`, `official::POTENTIAL_ABILITY`; the redone
/// `official::POTENTIAL_ABILITY` is at least `official::CURRENT_ABILITY`); the bytes +0x24..+0x2a outside 1..20 drawn
/// by the bands of `official::CURRENT_ABILITY` (above 120, above 80); born before the date `exe::date_date_549f70`(1,
/// 1, 1910, −1) (year unsigned, then the day signed), year 1960 + random(10) and day random(300) + 1.
/// Original: `officials_manager_validate_officials` (0x79caa0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn officials_manager_validate_officials() {
    let base = read_usize(G_OFFICIAL_TABLE);
    let mut i = 0i32;
    while i < read_i32(G_OFFICIAL_COUNT) {
        let e = base.wrapping_add((i as usize).wrapping_mul(0x2b));
        if read_usize(e + official::NATION) == 0 {
            let (n1, n2) = (read_usize(e + 4), read_usize(e + 8));
            let k = if read_i32(n1 + names::NATION) >= 0 {
                read_i32(n1 + names::NATION)
            } else if read_i32(n2 + names::NATION) >= 0 {
                read_i32(n2 + names::NATION)
            } else {
                random(read_i32(G_NATION_COUNT))
            };
            write_usize(e + official::NATION, read_usize(G_NATION_TABLE).wrapping_add(k.wrapping_mul(0x122) as usize));
        }
        let away = |o: usize| {
            let v = read_i16(e + o);
            v <= 0 || v > 0xc8
        };
        if away(0x22) {
            let nation = read_usize(e + official::NATION);
            let v = if nation != 0 {
                let s = random(0x50) as u8;
                s.wrapping_add(read_u8(read_usize(e + official::NATION) + nation::REPUTATION)).wrapping_add(1)
            } else {
                (random(0x50) as u8).wrapping_add(1)
            };
            write_i16(e + official::REPUTATION, v as i8 as i16);
        }
        for o in [0x1eusize, 0x20] {
            if away(o) {
                covered!("cpy_9 rating fixed");
                let nation = read_usize(e + official::NATION);
                let v = if nation != 0 {
                    let s = random(0x50) as u8;
                    s.wrapping_add(read_u8(read_usize(e + official::NATION) + nation::REPUTATION) << 2).wrapping_add(1)
                } else {
                    (random(0x50) as u8).wrapping_add(1)
                };
                write_i16(e + o, v as i8 as i16);
                if o == 0x20 && read_i16(e + official::POTENTIAL_ABILITY) < read_i16(e + official::CURRENT_ABILITY) {
                    write_i16(e + official::POTENTIAL_ABILITY, read_i16(e + official::CURRENT_ABILITY));
                }
            }
        }
        let band = |high: (i32, u8), medio: (i32, u8), low: (i32, u8)| {
            let w = read_i16(e + official::CURRENT_ABILITY);
            let (n, k) = if w > 0x78 { high } else if w > 0x50 { medio } else { low };
            random_byte_plus(n, k)
        };
        fix_official_attribute(e, 0x24, || if read_i16(e + official::CURRENT_ABILITY) > 0x64 { random_byte_plus(0xc, 7) } else { random_byte_plus(0xa, 5) });
        fix_official_attribute(e, 0x25, || band((0xe, 7), (0xf, 5), (0xa, 5)));
        fix_official_attribute(e, 0x26, || band((0xb, 0xa), (0xf, 5), (0xa, 5)));
        fix_official_attribute(e, 0x27, || if read_i16(e + official::CURRENT_ABILITY) > 0x50 { random_byte_plus(0xf, 6) } else { random_byte_plus(0x14, 1) });
        fix_official_attribute(e, 0x28, || band((0xa, 0xb), (0xf, 5), (0xa, 7)));
        fix_official_attribute(e, 0x29, || band((0xd, 8), (0xe, 7), (0xf, 6)));
        fix_official_attribute(e, 0x2a, || if random(0x64) != 0 { random_byte_plus(0xa, 0xb) } else { random_byte_plus(0xa, 5) });
        let mut limit = [0u8; 8];
        let d = exe::date_date_549f70((limit.as_mut_ptr()) as *mut u8 as *mut [u16; 4], 1, 1, 0x776, (-1) as i32 as u32) as *const u8;
        let (day, year) = (read_i16(d as usize), read_i16(d as usize + 2) as u16);
        let year_and = read_i16(e + official::BIRTH_YEAR) as u16;
        if year > year_and || (year == year_and && day > read_i16(e + official::BIRTH_DAY)) {
            write_i16(e + official::BIRTH_YEAR, random(10).wrapping_add(0x7a8) as i16);
            write_i16(e + official::BIRTH_DAY, random(0x12c).wrapping_add(1) as i16);
        }
        i += 1;
    }
}

/// Copies a 0x2b-byte referee record field by field, the date through the date copy. `Official::operator=(src)`, from
/// setting up the referees of a new game (`set_up_officials`, the records that are kept). Copies the 0x2b-byte record
/// field by field (+0, +4, +8; the date at `official::BIRTH_DAY` through `exe::date_operator_3d`;
/// `official::YEAR_OF_BIRTH`, `official::NATION`, `official::CITY`, +0x1e, +0x20, +0x22, the bytes +0x24..+0x2a).
/// Returns `this`.
/// Original: `Official::operator=` (0x79c530, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn officials_manager_operator(this: usize, src: usize) -> usize {
    for o in [0usize, 4, 8] {
        write_usize(this + o, read_usize(src + o));
    }
    let mut t = [0u8; 8];
    exe::date_operator_3d(this + official::BIRTH_DAY, (t.as_mut_ptr()) as usize, src + official::BIRTH_DAY);
    write_i16(this + official::YEAR_OF_BIRTH, read_i16(src + official::YEAR_OF_BIRTH));
    write_usize(this + official::NATION, read_usize(src + official::NATION));
    write_usize(this + official::CITY, read_usize(src + official::CITY));
    for o in [0x1eusize, 0x20, 0x22] {
        write_i16(this + o, read_i16(src + o));
    }
    for o in 0x24usize..0x2b {
        write_u8(this + o, read_u8(src + o));
    }
    this
}

/// Writes the referees and their statistics into the off.dat item of the save.
/// `OfficialsManager::save_official_stats(save)`: writes into the `off.dat` item the number of referees
/// `G_OFFICIAL_COUNT`, the 0x11-byte records from [+0] (one per referee), the number of nations `G_NATION_COUNT`, the
/// 0x102-byte records from `officials_manager_fields::NATION_BLOCKS` (one per nation) and one byte per referee from
/// `officials_manager_fields::BUSY_FLAGS`; returns 1 (in the low byte). No container or an error on opening: the
/// "Error" box (officials_manager.cpp 0x142, 0x14a) and 0; no referees or an error on writing: the box (0x150, 0x156,
/// 0x15c, 0x164, 0x16c, 0x174), it closes the item and 0.
/// Original: `OfficialsManager::save_official_stats` (0x79bb80, officials_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn save_official_stats(this: usize, save: usize) -> u8 {
    const FONTE: usize = 0xa6a22c;
    let arbitros = || read_u32(G_OFFICIAL_COUNT);
    let nations = || read_u32(G_NATION_COUNT);
    covered!("cpx_7 save referee stats");
    if save == 0 {
        show_error_at(FONTE, 0x142);
        return 0;
    }
    let mut z = zip_open_item(save, 0xa6a260);
    if z == 0 {
        show_error_at(FONTE, 0x14a);
        return 0;
    }
    if zip_write(G_OFFICIAL_COUNT, 4, 1, z) != 1 {
        return officials_save_error(0x150, &mut z);
    }
    if arbitros() == 0 {
        return officials_save_error(0x156, &mut z);
    }
    if zip_write(read_usize(this), 0x11, arbitros(), z) != arbitros() {
        return officials_save_error(0x15c, &mut z);
    }
    if zip_write(G_NATION_COUNT, 4, 1, z) != 1 {
        return officials_save_error(0x164, &mut z);
    }
    if zip_write(read_usize(this + officials_manager_fields::NATION_BLOCKS), 0x102, nations(), z) != nations() { // cpx7: the records of the nations
        return officials_save_error(0x16c, &mut z);
    }
    if zip_write(read_usize(this + officials_manager_fields::BUSY_FLAGS), 1, arbitros(), z) != arbitros() {
        return officials_save_error(0x174, &mut z);
    }
    zip_close(&mut z);
    1
}

/// Rule: a competition's official stats tab lists its referees (sorted by games), with their games, red and yellow
/// cards, harshness and average rating, or says there are none.
///
/// `show_comp_official_stats_screen(&comp_id, top, bottom)`: the list of parameter 0x2e and its count (0x2f, a short).
/// `background_set_random_picture`, the menu bar (4, 0) and the heading "Official Stats" as a text item (0x6e, top)-
/// (0x30c, top + 0x23) (font 3, `JOB_COLOUR_BDEC`); the content starts at top + 0x28. With no list: the competition
/// (`competition` record `comp_id`), its count (`OfficialsManager::get_comp_official_count` on `G_OFFICIALS_MANAGER`)
/// and, with any, a `malloc`ed list of count × 0x11 bytes filled by `copy_comp_official_stats` and `qsort`ed by
/// `official_stats_compare_games_desc`; parameters 0x2e and 0x2f get the list (or 0) and the count. With a list and a
/// count: rows = (bottom − start − 0x10) / the height of font 3; area (0x6e, start)-(0x30c, bottom), seven columns (3,
/// 10, 4, 4, 4, 5, 3), kind 2; the headers "Name", "Games", "Red", "Yellow", "Harshness", "Rating" as buttons ids
/// 0x1389..0x138e (Harshness 0x138e, Rating 0x138d) on row 0; then one row per record from row 1: the ordinal of the
/// row, the name ("  <second>" without a first name, "  <i>.<second>" for a one-letter first name, else "  <first>
/// <second>"), the games, the reds, the yellows, the harshness (1 Harsh, 2 Strict, 4 Lenient, otherwise Fair) and the
/// rating ("  %1.2f", or "  ----" when it is 0.0); the area scrolls back to row parameter 0x2c and parameter 0x30 keeps
/// the area. Otherwise the text "There are no official stats available." as a text area. Then the Back / Next
/// buttons.
/// Original: `show_comp_official_stats_screen` (0x79a530, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn show_comp_official_stats_screen(comp_id: usize, top: i32, bottom: i32) {
    let text = tel36_langlib();
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let columns: [u8; 7] = [3, 0xa, 4, 4, 4, 5, 3];
    let id = read_u32(comp_id);
    let _scroll = get_screen_param(0x2c);
    let mut list = get_screen_param(0x2e);
    let mut count = get_screen_param(0x2f) as i16;
    exe::background_set_random_picture();
    exe::menubar_build(4, 0);
    text(JOB_TEXT, 0xa6a21c);
    type AddTextItem = unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize, u32) -> u32;
    let add_text_item: AddTextItem = core::mem::transmute(FN_SCREENMANAGER_ADD_TEXT_ITEM);
    add_text_item(G_SCREEN_MANAGER, 0x6e, top as u32, 0x30c, (top + 0x23) as u32, 2, 0, 0xc, 3, job_colour(JOB_COLOUR_BDEC), JOB_TEXT, 1);
    let start = top + 0x28;
    if list == 0 {
        covered!("tel36_8 official stats list built");
        let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add(id.wrapping_mul(TEL36_CLUB_COMP_SIZE) as usize);
        count = exe::officialsmanager_get_comp_official_count(read_usize(G_OFFICIALS_MANAGER), comp);
        if count != 0 {
            let n = count as i32;
            list = exe::crt_malloc((n * OFFICIAL_STATS_SIZE as i32) as u32);
            exe::officialsmanager_copy_comp_official_stats(read_usize(G_OFFICIALS_MANAGER), comp, list);
            exe::crt_qsort(list, n as u32, OFFICIAL_STATS_SIZE as u32, 0x79b150usize);
        } else {
            list = 0;
        }
        set_screen_param(0x2e, list);
        set_screen_param(0x2f, count as isize as usize);
    }
    if list != 0 && count != 0 {
        covered!("tel36_8 official stats table");
        let rows = ((bottom - start - 0x10) / exe::font_get_height(3)) as u8 as u32;
        let area = tel26_add_area(current_human_display(), [0x6e, start as u32, 0x30c, bottom as u32, 7, columns.as_ptr() as u32, rows, 0, 2, 0, u32::MAX]);
        let pale = job_colour(JOB_COLOUR_3184);
        let grey = job_colour(JOB_COLOUR_317E);
        for (k, (title, id)) in [(0xa6a214usize, 0x1389u32), (0xa6a20c, 0x138a), (0xa6a204, 0x138b), (0xa6a1f8, 0x138c), (0xa6a1ec, 0x138e), (0xa6a1e0, 0x138d)]
            .into_iter().enumerate() {
            text(JOB_TEXT, title);
            tel26_area_button([area, k as u32 + 1, 0, 0x30, grey, 1, 1, pale, JOB_TEXT as u32, id, 0]);
        }
        let zero = read_f64(rdata::F64_0);
        for k in 0..count as i32 {
            let row = (k + 1) as u32;
            let record = list + k as usize * OFFICIAL_STATS_SIZE;
            let official = read_usize(G_OFFICIAL_TABLE).wrapping_add(read_u32(record).wrapping_mul(OFFICIAL_SIZE) as usize);
            let ordinal = exe::utils_format_ordinal(row as i32, -1);
            tel26_area_text([area, 0, row, 0x30, job_colour(JOB_COLOUR_BE04), 0xc, 1, pale, ordinal as u32]);
            let first = read_usize(official + official::FIRST_NAME);
            let second = read_usize(official + official::SECOND_NAME);
            if read_u8(first) == 0 {
                format(JOB_TEXT, 0x987ff0, second);
            } else if read_u8(first + 1) == 0 {
                format(JOB_TEXT, 0xa6a1d8, read_u8(first) as i8 as i32, second);
            } else {
                format(JOB_TEXT, 0xa6a1d0, first, second);
            }
            tel26_area_text([area, 1, row, 1, 0, 1, 2, pale, JOB_TEXT as u32]);
            for (column, value) in [(2u32, read_i16(record + OFFICIAL_STATS_GAMES) as i32), (3, read_u8(record + OFFICIAL_STATS_RED) as i32),
                (4, read_i16(record + OFFICIAL_STATS_YELLOW) as i32)] {
                format(JOB_TEXT, 0x990b48, value);
                tel26_area_text([area, column, row, 1, 0, 1, 2, pale, JOB_TEXT as u32]);
            }
            let harshness = match read_u8(record + OFFICIAL_STATS_HARSHNESS) as i8 {
                1 => 0xa6a1a8,
                2 => 0xa6a1b0,
                4 => 0xa6a1bc,
                _ => 0xa6a1c8,
            };
            text(JOB_TEXT, harshness);
            tel26_area_text([area, 5, row, 1, 0, 1, 2, pale, JOB_TEXT as u32]);
            let rating = read_f32(record + OFFICIAL_STATS_RATING) as f64;
            if rating == zero || rating.is_nan() {
                format(JOB_TEXT, 0xa6a198);
            } else {
                format(JOB_TEXT, 0xa6a1a0, rating);
            }
            tel26_area_text([area, 6, row, 0x30, job_colour(JOB_COLOUR_3192), 0xc, 1, job_colour(JOB_COLOUR_BDEC), JOB_TEXT as u32]);
        }
        let scroll = get_screen_param(0x2c);
        if area as i16 != -1 {
            exe::area_set_scroll_row(display_area_at(current_human_display(), area as i16), scroll);
        }
        set_screen_param(0x30, area as i16 as isize as usize);
    } else {
        let rows = ((bottom - start - 0x10) / exe::font_get_height(3)) as u8 as u32;
        text(JOB_TEXT, 0xa6a170);
        tel26_text_area([0x6e, start as u32, 0x30c, bottom as u32, 2, 0, rows, 3, job_colour(JOB_COLOUR_3184), JOB_TEXT as u32, 0]);
    }
    tel26_back_next();
}

/// Comparer for `show_comp_official_stats_screen`: the tab side by side over the display list when the list already
/// exists; building the list (`malloc`) only the original.
pub(crate) unsafe extern "C" fn compare_show_comp_official_stats_screen(comp_id: usize, top: i32, bottom: i32) {
    let o = original_fn::<unsafe extern "C" fn(usize, i32, i32)>(IDX_SHOW_COMP_OFFICIAL_STATS_SCREEN);
    if get_screen_param(0x2e) == 0 {
        // simplification: the allocation of the list does not run twice; proven in Rust mode
        return o(comp_id, top, bottom);
    }
    compare_by_display_list_with("official stats tab (show_comp_official_stats_screen)", &[], || o(comp_id, top, bottom), || show_comp_official_stats_screen(comp_id, top, bottom));
}

/// One official stats record of the list (`OfficialsManager::copy_comp_official_stats`, 0x11 bytes): the official's id
/// (+0), the average rating (f32, +4), the yellow cards (i16, +8), the games (i16, +0xc), the harshness (i8, +0xe) and
/// the red cards (u8, +0xf).
pub(crate) const OFFICIAL_STATS_SIZE: usize = 0x11;

pub(crate) const OFFICIAL_STATS_RATING: usize = 0x4;

pub(crate) const OFFICIAL_STATS_YELLOW: usize = 0x8;

pub(crate) const OFFICIAL_STATS_GAMES: usize = 0xc;

pub(crate) const OFFICIAL_STATS_HARSHNESS: usize = 0xe;

pub(crate) const OFFICIAL_STATS_RED: usize = 0xf;

/// The officials.dat record size.
pub(crate) const OFFICIAL_SIZE: u32 = 0x2b;

/// Builds the officials manager: first the game CD (`game_cd_check`, item sx16_7); with a save whose off.dat reads
/// (`OfficialsManager::load_official_stats` through the exe), that is all. Otherwise the officials are set up
/// (`OfficialsManager::set_up_officials` through the exe) and a fresh 17-byte statistics row is made for each official
/// (`malloc`, `G_OFFICIAL_COUNT` rows): his id, the average grade, fouls, grade sum, matches and cards 0, the harshness
/// by his discipline (`official_harshness`) and, without a save, the last grade 0xff (none).
/// Defect of the original: when a save is given but its off.dat does not read, the rows are made without the last
/// grade (`official_stats::LAST_GRADE` keeps what `malloc` left).
/// Original: `OfficialsManager::OfficialsManager` (0x79b580, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_officials_manager(this: usize, save: usize) -> usize {
    game_cd_check(0x79b5c2, 0x79b604);
    if save != 0 {
        let load: unsafe extern "thiscall" fn(usize, usize) -> u8 = core::mem::transmute(FN_OFFICIALSMANAGER_LOAD_OFFICIAL_STATS); // load_official_stats
        if load(this, save) != 0 {
            covered!("sx16_10 officials from the save");
            return this;
        }
    }
    covered!("sx16_10 fresh officials");
    let set_up: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_OFFICIALSMANAGER_SET_UP_OFFICIALS); // set_up_officials
    set_up(this);
    let count = read_i32(G_OFFICIAL_COUNT);
    let rows = exe::crt_malloc((count as u32).wrapping_mul(OFFICIAL_STATS_SIZE as u32));
    write_usize(this + officials_manager_fields::GRADE_ROWS, rows);
    for k in 0..count.max(0) {
        let row = read_usize(this + officials_manager_fields::GRADE_ROWS) + k as usize * OFFICIAL_STATS_SIZE;
        write_i32(row, k); // the official's id
        write_u32(row + official_stats::AVERAGE_GRADE, 0);
        write_u16(row + official_stats::MATCHES, 0);
        write_u8(row + official_stats::CARDS, 0);
        write_u16(row + official_stats::GRADE_SUM, 0);
        write_u16(row + official_stats::FOULS, 0);
        if save == 0 {
            write_u8(row + official_stats::LAST_GRADE, 0xff);
        }
        write_u8(row + official_stats::HARSHNESS, official_harshness(official_record(k))); // the harshness code
    }
    this
}

/// Comparer for `new_officials_manager`: it asks for the CD, allocates and may read the save; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_new_officials_manager(this: usize, save: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_OFFICIALS_MANAGER)(this, save)
}

/// Frees the officials manager's buffers: the busy flags, the nation blocks and the statistics rows, each present one
/// freed and its pointer zeroed.
/// Original: `OfficialsManager::~OfficialsManager` (0x79b800, officials_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn drop_officials_manager(this: usize) {
    for field in [officials_manager_fields::BUSY_FLAGS, officials_manager_fields::NATION_BLOCKS, officials_manager_fields::GRADE_ROWS] {
        let p = read_usize(this + field);
        if p != 0 {
            exe::crt_free(p);
            write_usize(this + field, 0);
        }
    }
}

/// Comparer for `drop_officials_manager`: it frees, so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_officials_manager(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_OFFICIALS_MANAGER)(this)
}

/// Reads off.dat from a saved game: nothing (0) without a save or without the item. The official count
/// (`officials_manager_fields::BUSY_COUNT`; 0 answers 0); the statistics rows: 17 bytes from game data version 0x3e043
/// (absolute `G_GAME_DATA_VERSION`), before it 16-byte rows converted (`officials_convert_old_rows`); the nation count
/// and the 0x102-byte nation blocks; the busy flags (`calloc`, one byte per official; no memory: the fatal box at
/// line 0x125). Closes the item and answers 1; a short read or a failed allocation closes it and answers 0 (no box).
/// Defects of the original: the 17-byte rows' allocation and the nation blocks' are not checked; the old rows' buffer
/// leaks when their read fails.
/// Original: `OfficialsManager::load_official_stats` (0x79b850, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_official_stats(this: usize, save: usize) -> u8 {
    if save == 0 {
        return 0;
    }
    let mut z = exe::zopen(save, OFF_DAT, 0, 0x16, 4);
    if z == 0 {
        return 0;
    }
    covered!("sx16_10 load off.dat");
    let fail = |z: &mut usize| {
        exe::zclose(z);
        0u8
    };
    let mut count = 0i32;
    if exe::zread(&mut count as *mut i32 as usize, 4, 1, z) != 1 {
        return fail(&mut z);
    }
    write_i32(this + officials_manager_fields::BUSY_COUNT, count);
    if count == 0 {
        return fail(&mut z);
    }
    let n = count as u32;
    if read_i32(G_GAME_DATA_VERSION).wrapping_abs() < OFF_DAT_17_BYTES_VERSION {
        covered!("sx16_10 old off.dat rows");
        let old = exe::crt_malloc(n.wrapping_mul(0x10));
        if old == 0 || exe::zread(old, 0x10, n, z) != n {
            return fail(&mut z);
        }
        let rows = exe::crt_malloc(n.wrapping_mul(OFFICIAL_STATS_SIZE as u32));
        write_usize(this + officials_manager_fields::GRADE_ROWS, rows);
        if rows == 0 {
            return fail(&mut z);
        }
        officials_convert_old_rows(this, old, count);
        exe::crt_free(old);
    } else {
        let rows = exe::crt_malloc(n.wrapping_mul(OFFICIAL_STATS_SIZE as u32));
        write_usize(this + officials_manager_fields::GRADE_ROWS, rows);
        if exe::zread(rows, OFFICIAL_STATS_SIZE as u32, n, z) != n {
            return fail(&mut z);
        }
    }
    let mut nations = 0u32;
    if exe::zread(&mut nations as *mut u32 as usize, 4, 1, z) != 1 {
        return fail(&mut z);
    }
    let blocks = exe::crt_malloc(nations.wrapping_mul(0x102));
    write_usize(this + officials_manager_fields::NATION_BLOCKS, blocks);
    if exe::zread(blocks, 0x102, nations, z) != nations {
        return fail(&mut z);
    }
    let busy = crt_calloc(read_u32(this + officials_manager_fields::BUSY_COUNT), 1);
    write_usize(this + officials_manager_fields::BUSY_FLAGS, busy);
    if busy == 0 {
        officials_out_of_memory(0x125);
    }
    if exe::zread(busy, 1, n, z) != n {
        return fail(&mut z);
    }
    exe::zclose(&mut z);
    1
}

/// Comparer for `load_official_stats`: it reads the save item and allocates, so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_load_official_stats(this: usize, save: usize) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_LOAD_OFFICIAL_STATS)(this, save)
}

/// The harshness code of an official from his discipline (`official::DISCIPLINE`, signed): above 18 harsh (1), above 12
/// strict (2), above 5 fair (3), otherwise lenient (4).
pub(crate) unsafe fn official_harshness(official: usize) -> u8 {
    match read_i8(official + official::DISCIPLINE) {
        d if d > 0x12 => 1,
        d if d > 0xc => 2,
        d if d > 5 => 3,
        _ => 4,
    }
}

/// Converts the 16-byte statistics rows of an old off.dat into the 17-byte rows: the id, the average grade, the fouls,
/// the grade sum, the matches, the harshness and the cards copied, the last grade 0xff.
pub(crate) unsafe fn officials_convert_old_rows(this: usize, old: usize, count: i32) {
    let rows = read_usize(this + officials_manager_fields::GRADE_ROWS);
    for k in 0..count.max(0) as usize {
        let (o, n) = (old + k * 0x10, rows + k * OFFICIAL_STATS_SIZE);
        write_u32(n, read_u32(o));
        write_u32(n + official_stats::AVERAGE_GRADE, read_u32(o + 4));
        write_u16(n + official_stats::GRADE_SUM, read_u16(o + official_stats::GRADE_SUM));
        write_u16(n + official_stats::MATCHES, read_u16(o + official_stats::MATCHES));
        write_u8(n + official_stats::HARSHNESS, read_u8(o + official_stats::HARSHNESS)); // the harshness code
        write_u8(n + official_stats::CARDS, read_u8(o + official_stats::CARDS));
        write_u16(n + official_stats::FOULS, read_u16(o + 8));
        write_u8(n + official_stats::LAST_GRADE, 0xff);
    }
}

/// The save item "off.dat".
pub(crate) const OFF_DAT: usize = 0xa6a260;

/// The game data version from which off.dat holds the 17-byte statistics rows (before it, 16-byte rows).
pub(crate) const OFF_DAT_17_BYTES_VERSION: i32 = 0x3e043;

/// Orders two official stats rows by the officials' second names, ascending.
/// Original: `official_stats_compare_surname_asc` (0x79b040, officials_manager.cpp, cdecl qsort callback).
pub(crate) unsafe extern "C" fn official_stats_compare_surname_asc(a: usize, b: usize) -> i32 {
    official_stats_by_surname(a, b)
}

/// Orders two official stats rows by the officials' second names, descending.
/// Original: `official_stats_compare_surname_desc` (0x79b090, officials_manager.cpp, cdecl qsort callback).
pub(crate) unsafe extern "C" fn official_stats_compare_surname_desc(a: usize, b: usize) -> i32 {
    official_stats_by_surname(b, a)
}

/// Orders two rows by games (`official_stats::MATCHES`, signed word), ascending, then by second name.
/// Original: `official_stats_compare_games_asc` (0x79b0e0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_games_asc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_i16(r + official_stats::MATCHES) as i32, true)
}

/// Orders two rows by games, descending, then by second name (the screen's first order).
/// Original: `official_stats_compare_games_desc` (0x79b150, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_games_desc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_i16(r + official_stats::MATCHES) as i32, false)
}

/// Orders two rows by red cards (`official_stats::CARDS`, unsigned byte), ascending, then by second name.
/// Original: `official_stats_compare_red_cards_asc` (0x79b1c0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_red_cards_asc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_u8(r + official_stats::CARDS) as i32, true)
}

/// Orders two rows by red cards, descending, then by second name.
/// Original: `official_stats_compare_red_cards_desc` (0x79b230, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_red_cards_desc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_u8(r + official_stats::CARDS) as i32, false)
}

/// Orders two rows by yellow cards (`official_stats::FOULS`, signed word), ascending, then by second name.
/// Original: `official_stats_compare_yellow_cards_asc` (0x79b2a0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_yellow_cards_asc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_i16(r + official_stats::FOULS) as i32, true)
}

/// Orders two rows by yellow cards, descending, then by second name.
/// Original: `official_stats_compare_yellow_cards_desc` (0x79b310, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_yellow_cards_desc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_i16(r + official_stats::FOULS) as i32, false)
}

/// Orders two rows by rating, the higher first, then by second name.
/// Original: `official_stats_compare_rating_desc` (0x79b380, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_rating_desc(a: usize, b: usize) -> i32 {
    official_stats_by_rating(a, b, true)
}

/// Orders two rows by rating, the lower first, then by second name.
/// Original: `official_stats_compare_rating_asc` (0x79b410, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_rating_asc(a: usize, b: usize) -> i32 {
    official_stats_by_rating(a, b, false)
}

/// Orders two rows by the harshness code (+0xe, signed byte), ascending, then by second name.
/// Original: `official_stats_compare_harshness_asc` (0x79b4a0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_harshness_asc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_i8(r + OFFICIAL_STATS_HARSHNESS) as i32, true)
}

/// Orders two rows by the harshness code, descending, then by second name.
/// Original: `official_stats_compare_harshness_desc` (0x79b510, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_compare_harshness_desc(a: usize, b: usize) -> i32 {
    official_stats_by_value(a, b, |r| read_i8(r + OFFICIAL_STATS_HARSHNESS) as i32, false)
}

/// Handles a click on the Official Stats screen: a column header sorts the table, a second click on the same column
/// reverses it; anything else goes to the menu bar.
///
/// The parameters: 0x2d the sorted column, 0x2e the rows (17 bytes each), 0x2f their count, 0x31 the reversed flag (a
/// byte). Without rows, the menu bar. With a widget, parameter 0x2c keeps the scroll row of the area in parameter 0x30
/// (`ScreenManager::get_area_scroll_row`). The id is the widget's (`item_id_or_default`, the default command id for 0
/// and −1). A header (`OFFICIAL_STATS_COLUMNS`): the same column not reversed sorts by its second order and sets the
/// flag; otherwise its first order and the flag cleared (`qsort`, 17 bytes); the flag and the column stored; −11 (redraw).
/// Otherwise `menubar_handle_command(widget)` and, when it answers 0, `menubar_handle_object_link(widget)`.
/// Original: `official_stats_screen_handle_click` (0x79aba0, officials_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn official_stats_screen_handle_click(widget: u32) -> i32 {
    let w = widget as i16;
    let column = get_screen_param(0x2d) as u16;
    let rows = get_screen_param(0x2e);
    let count = get_screen_param(0x2f) as i16;
    let reversed = get_screen_param(0x31) as u8;
    if rows != 0 {
        if w != -1 {
            let area = get_screen_param(0x30);
            set_screen_param(0x2c, exe::screenmanager_get_area_scroll_row(G_SCREEN_MANAGER, area));
        }
        let id = item_id_or_default(w);
        if let Some(&(_, number, first, second)) = OFFICIAL_STATS_COLUMNS.iter().find(|c| c.0 == id) {
            covered!("sx16_4 official stats sort");
            let again = column == number && reversed == 0;
            exe::crt_qsort(rows, count as i32 as u32, OFFICIAL_STATS_SIZE as u32, if again { second } else { first });
            set_screen_param(0x31, again as usize);
            set_screen_param(0x2d, number as usize);
            return -11;
        }
    }
    let r = exe::menubar_handle_command(widget);
    if r != 0 { r } else { exe::menubar_handle_object_link(widget) }
}

/// Comparer for `official_stats_screen_handle_click`: a header sort side by side over the screen parameters, the
/// screen manager block and the rows; the menu bar only through the original.
pub(crate) unsafe extern "C" fn compare_official_stats_screen_handle_click(widget: u32) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> i32>(IDX_OFFICIAL_STATS_SCREEN_HANDLE_CLICK);
    let rows = get_screen_param(0x2e);
    let sorts = rows != 0 && OFFICIAL_STATS_COLUMNS.iter().any(|c| c.0 == item_id_or_default(widget as i16));
    if !sorts {
        return o(widget);
    }
    let mut regions = screen_param_regions();
    regions.push((G_SCREEN_MANAGER, 0x3840));
    regions.push((rows, (get_screen_param(0x2f) as i16).max(0) as usize * OFFICIAL_STATS_SIZE));
    let (ro, rr, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(widget), || official_stats_screen_handle_click(widget));
    SCOREBOARD.record(same && ro == rr, || format!("Official Stats screen click(widget {}): return {} x {}, differences {:?}", widget as i16, ro, rr, first_differences(&mo, &mr)));
    ro
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_surname_asc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_surname_asc", IDX_OFFICIAL_STATS_COMPARE_SURNAME_ASC, a, b, official_stats_compare_surname_asc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_surname_desc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_surname_desc", IDX_OFFICIAL_STATS_COMPARE_SURNAME_DESC, a, b, official_stats_compare_surname_desc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_games_asc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_games_asc", IDX_OFFICIAL_STATS_COMPARE_GAMES_ASC, a, b, official_stats_compare_games_asc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_games_desc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_games_desc", IDX_OFFICIAL_STATS_COMPARE_GAMES_DESC, a, b, official_stats_compare_games_desc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_red_cards_asc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_red_cards_asc", IDX_OFFICIAL_STATS_COMPARE_RED_CARDS_ASC, a, b, official_stats_compare_red_cards_asc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_red_cards_desc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_red_cards_desc", IDX_OFFICIAL_STATS_COMPARE_RED_CARDS_DESC, a, b, official_stats_compare_red_cards_desc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_yellow_cards_asc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_yellow_cards_asc", IDX_OFFICIAL_STATS_COMPARE_YELLOW_CARDS_ASC, a, b, official_stats_compare_yellow_cards_asc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_yellow_cards_desc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_yellow_cards_desc", IDX_OFFICIAL_STATS_COMPARE_YELLOW_CARDS_DESC, a, b, official_stats_compare_yellow_cards_desc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_rating_desc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_rating_desc", IDX_OFFICIAL_STATS_COMPARE_RATING_DESC, a, b, official_stats_compare_rating_desc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_rating_asc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_rating_asc", IDX_OFFICIAL_STATS_COMPARE_RATING_ASC, a, b, official_stats_compare_rating_asc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_harshness_asc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_harshness_asc", IDX_OFFICIAL_STATS_COMPARE_HARSHNESS_ASC, a, b, official_stats_compare_harshness_asc)
}

pub(crate) unsafe extern "C" fn compare_official_stats_compare_harshness_desc(a: usize, b: usize) -> i32 {
    compare_official_stats_order("official_stats_compare_harshness_desc", IDX_OFFICIAL_STATS_COMPARE_HARSHNESS_DESC, a, b, official_stats_compare_harshness_desc)
}

/// Clears the statistics row of one official: the cards (`official_stats::CARDS`), the fouls, the grade sum, the
/// matches and the average grade; the last grade stays. Nothing without an official.
/// Original: `OfficialsManager::reset_official_stats` (0x79d190, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn reset_official_stats(this: usize, official: usize) {
    if official == 0 {
        return;
    }
    let row = official_stats_row(this, official);
    write_u8(row + official_stats::CARDS, 0);
    write_u16(row + official_stats::FOULS, 0);
    write_u16(row + official_stats::GRADE_SUM, 0);
    write_u16(row + official_stats::MATCHES, 0);
    write_u32(row + official_stats::AVERAGE_GRADE, 0);
}

/// Comparer for `reset_official_stats`: side by side over the official's row.
pub(crate) unsafe extern "thiscall" fn compare_reset_official_stats(this: usize, official: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_RESET_OFFICIAL_STATS);
    if official == 0 {
        return o(this, official);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(official_stats_row(this, official), OFFICIAL_STATS_SIZE)], || o(this, official), || reset_official_stats(this, official));
    SCOREBOARD.record(same, || format!("OfficialsManager::reset_official_stats(official {}): differences {:?}", read_i32(official), first_differences(&mo, &mr)));
}

/// Copies the statistics rows of the officials who referee a league competition (`comp_officials_range`) into `out`
/// (17 bytes each), at most 100 of them (as many as `get_comp_official_count` says and its caller makes room for), and
/// returns how many (a word; 0 for no competition or a non-positive count).
/// Original: `OfficialsManager::copy_comp_official_stats` (0x79d1f0, officials_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn copy_comp_official_stats(this: usize, comp: usize, out: usize) -> i16 {
    let Some((first, count)) = comp_officials_range(this, comp) else { return 0 };
    covered!("sx16_5 copy the officials' rows");
    // fix (DEFEITOS_DO_ORIGINAL 0x79d1f0): the original copies them all, and a nation with more than 100 closes the game at the
    // Referee Stats of a competition with no officials of its own
    if count > 0x64 {
        fixed!("0x79d1f0", "{} officials, with room for 100", count);
    }
    let count = count.min(0x64);
    let rows = read_usize(this + officials_manager_fields::GRADE_ROWS);
    for k in 0..count.max(0) as usize {
        let from = rows + (first as usize + k) * OFFICIAL_STATS_SIZE;
        core::ptr::copy_nonoverlapping(from as *const u8, (out + k * OFFICIAL_STATS_SIZE) as *mut u8, OFFICIAL_STATS_SIZE);
    }
    count as i16
}

/// Comparer for `copy_comp_official_stats`: side by side over the output (the count the copy gives, 17 bytes each) and
/// the generator (a competition without a nation draws one).
pub(crate) unsafe extern "thiscall" fn compare_copy_comp_official_stats(this: usize, comp: usize, out: usize) -> i16 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> i16>(IDX_COPY_COMP_OFFICIAL_STATS);
    // the row count, without leaving a trace on the generator (a competition without a nation draws one)
    let rng = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    let n = crate::rng::without_counting(|| comp_officials_range(this, comp)).map(|(_, c)| c.max(0) as usize).unwrap_or(0);
    rng.write_back();
    if n > 0x64 {
        return copy_comp_official_stats(this, comp, out); // (the original writes past the room there is: 0x79d1f0)
    }
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    regions.push((out, n.max(1) * OFFICIAL_STATS_SIZE));
    let (r, c, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, comp, out), || copy_comp_official_stats(this, comp, out));
    SCOREBOARD.record(same && r == c, || format!("OfficialsManager::copy_comp_official_stats: {} x {}, differences {:?}", r, c, first_differences(&mo, &mr)));
    r
}

/// How many officials referee a league competition (`comp_officials_range`), at most 100; 0 for no competition.
/// Original: `OfficialsManager::get_comp_official_count` (0x79d300, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn get_comp_official_count(this: usize, comp: usize) -> i16 {
    match comp_officials_range(this, comp) {
        Some((_, count)) => count.min(0x64) as i16,
        None => 0,
    }
}

/// Comparer for `get_comp_official_count`: the same count and the same generator state.
pub(crate) unsafe extern "thiscall" fn compare_get_comp_official_count(this: usize, comp: usize) -> i16 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> i16>(IDX_GET_COMP_OFFICIAL_COUNT);
    let (r, n, same, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, comp), || get_comp_official_count(this, comp));
    SCOREBOARD.record(same && r == n, || format!("OfficialsManager::get_comp_official_count: original={} rust={}", r, n));
    r
}

/// An official's last match grade (`official_stats::LAST_GRADE`), 7 when none is recorded (0xff), 6 without an
/// official.
/// Original: `OfficialsManager::get_last_match_rating` (0x79d3b0, officials_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn official_last_match_rating(this: usize, official: usize) -> u8 {
    if official == 0 {
        return 6;
    }
    match read_u8(official_stats_row(this, official) + official_stats::LAST_GRADE) {
        0xff => 7,
        g => g,
    }
}

/// Comparer for `official_last_match_rating`: the same grade.
pub(crate) unsafe extern "thiscall" fn compare_official_last_match_rating(this: usize, official: usize) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_OFFICIAL_LAST_MATCH_RATING)(this, official);
    let n = official_last_match_rating(this, official);
    SCOREBOARD.record(r == n, || format!("OfficialsManager::get_last_match_rating: original={} rust={}", r, n));
    r
}

/// An official's average grade (`official_stats::AVERAGE_GRADE`), 6.0 (`rdata::F32_6`) without an official.
/// Original: `OfficialsManager::get_average_rating` (0x79d3e0, officials_manager.cpp, thiscall, ret 4, the answer in
/// st(0)).
pub(crate) unsafe extern "thiscall" fn official_average_rating(this: usize, official: usize) -> f32 {
    if official == 0 {
        return read_f32(rdata::F32_6);
    }
    read_f32(official_stats_row(this, official) + official_stats::AVERAGE_GRADE)
}

/// Comparer for `official_average_rating`: the same value, bit for bit.
pub(crate) unsafe extern "thiscall" fn compare_official_average_rating(this: usize, official: usize) -> f32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> f32>(IDX_OFFICIAL_AVERAGE_RATING)(this, official);
    let n = official_average_rating(this, official);
    SCOREBOARD.record(r.to_bits() == n.to_bits(), || format!("OfficialsManager::get_average_rating: original={} rust={}", r, n));
    r
}

/// The tie-break of every order: the two officials' second names (`official::SECOND_NAME`) by `utils_string_compare(a,
/// b, 1, 0)`, ascending.
pub(crate) unsafe fn official_stats_by_surname(a: usize, b: usize) -> i32 {
    exe::utils_string_compare(read_usize(official_of_row(a) + official::SECOND_NAME) as *const u8,
        read_usize(official_of_row(b) + official::SECOND_NAME) as *const u8, 1, 0)
}

/// The order by one value: different values by `a − b` (ascending) or `b − a`, equal ones by the second name.
pub(crate) unsafe fn official_stats_by_value(a: usize, b: usize, value: impl Fn(usize) -> i32, ascending: bool) -> i32 {
    let (va, vb) = (value(a), value(b));
    if va == vb {
        official_stats_by_surname(a, b)
    } else if ascending {
        va - vb
    } else {
        vb - va
    }
}

/// The order by the average rating (`official_stats::AVERAGE_GRADE`, f32): equal by second name; the higher first
/// (`descending`) or the lower first; unordered (NaN) 0.
pub(crate) unsafe fn official_stats_by_rating(a: usize, b: usize, descending: bool) -> i32 {
    let (ra, rb) = (read_f32(a + official_stats::AVERAGE_GRADE), read_f32(b + official_stats::AVERAGE_GRADE));
    if ra == rb {
        official_stats_by_surname(a, b)
    } else if ra > rb {
        if descending { -1 } else { 1 }
    } else if ra < rb {
        if descending { 1 } else { -1 }
    } else {
        0
    }
}

/// The comparer of a row order: the same answer for the same two rows.
pub(crate) unsafe fn compare_official_stats_order(name: &str, k: usize, a: usize, b: usize, rust: unsafe extern "C" fn(usize, usize) -> i32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(k)(a, b);
    let n = rust(a, b);
    SCOREBOARD.record(r == n, || format!("{}(official {} x {}): original={} rust={}", name, read_i32(a), read_i32(b), r, n));
    r
}

/// The 17-byte statistics row of an official (`officials_manager_fields::GRADE_ROWS` + id × 17).
pub(crate) unsafe fn official_stats_row(this: usize, official: usize) -> usize {
    read_usize(this + officials_manager_fields::GRADE_ROWS) + read_i32(official) as usize * OFFICIAL_STATS_SIZE
}

/// The officials' range of a league competition in its nation's block: the competition's object
/// (`G_COMP_OBJECT_TABLE`) must exist, not be of types 2 or 4 (`cup::CLUB_SIDES`) and be a league division
/// (`comp_util_is_league_division`). The block of the competition's nation (`competition::NATION`; without one, a
/// random nation: `utils_random(G_NATION_COUNT)`); the first of its competition slots (`COMP_COUNT` of them) with the
/// competition's id, else the whole block (`FIRST_REFEREE`, `REFEREE_COUNT`): (first, count). None for no competition.
pub(crate) unsafe fn comp_officials_range(this: usize, comp: usize) -> Option<(i32, i32)> {
    if comp == 0 {
        return None;
    }
    let id = read_i32(comp);
    let object = read_usize(read_usize(G_COMP_OBJECT_TABLE) + id as usize * 4);
    if object == 0 {
        return None;
    }
    let kind = read_u8(object + cup::CLUB_SIDES);
    if kind == 4 || kind == 2 || exe::comp_util_is_league_division(id) == 0 {
        return None;
    }
    let nation = read_usize(comp + competition::NATION);
    let nation_id = if nation != 0 { read_i32(nation) } else { friendly_random(read_i32(G_NATION_COUNT)) };
    let block = nation_officials_block(this, nation_id);
    let slots = read_i16(block + officials_nation_block::COMP_COUNT) as i32;
    let slot = (0..slots.max(0) as usize).map(|k| block + officials_nation_block::COMP_SLOTS + k * 0x10)
        .find(|&s| read_i32(s + 0xc) == id); // the slot's competition id at +0xc
    Some(match slot {
        Some(s) => (read_i32(s + officials_comp_slot::FIRST), read_i32(s + officials_comp_slot::SHARE)),
        None => (read_i32(block + officials_nation_block::FIRST_REFEREE), read_i32(block + officials_nation_block::REFEREE_COUNT)),
    })
}

/// The official of a stats row (its +0 is the official's id in `G_OFFICIAL_TABLE`).
pub(crate) unsafe fn official_of_row(row: usize) -> usize {
    official_record(read_i32(row))
}

/// The column headers of the Official Stats table: (button id, column number kept in parameter 0x2d, first order,
/// order on a second click of the same column).
pub(crate) const OFFICIAL_STATS_COLUMNS: [(u16, u16, usize, usize); 6] = [
    (0x1389, 5, 0x79b040, 0x79b090), // Name: surname ascending, then descending
    (0x138a, 6, 0x79b150, 0x79b0e0), // Games: descending, then ascending
    (0x138b, 3, 0x79b230, 0x79b1c0), // Red
    (0x138c, 2, 0x79b310, 0x79b2a0), // Yellow
    (0x138d, 4, 0x79b380, 0x79b410), // Rating
    (0x138e, 1, 0x79b510, 0x79b4a0), // Harshness
];
