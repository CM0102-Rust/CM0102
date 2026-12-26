use super::*;

/// Address of entry `i` in the UEFA seeding nation table (records of 0x12 bytes from the object).
///
/// +0 nation id, +4 the nation, +8 the 5-season coefficient (float), +0xc Champions League slots, +0xd UEFA Cup slots,
/// +0xe Intertoto slots, +0xf the season's points (short), +0x11 the nation's clubs in the cups (char).
pub(crate) fn seeding_nation_entry(this: usize, i: i32) -> usize {
    this.wrapping_add((i * 0x12) as usize)
}

/// the UEFA coefficient rule: a nation adds up its last 5 seasons (each season = its clubs' points in the European cups
/// ÷ the number of clubs); at the turn of the year the seasons shift by one (in 2001 the game uses the database ones,
/// without shifting); the table is sorted from the highest coefficient down and the position is stored in the nation's
/// national team
/// Original: `UefaSeeding::roll_coefficients` (0x903b50, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn roll_coefficients(this: usize) {
    let count = || read_i8(this + uefa_seeding::NATION_COUNT);
    let year = read_i16(G_CURRENT_DATE_YEAR);
    let mut i = 0i8;
    while i < count() {
        let e = seeding_nation_entry(this, i as i32);
        let p = Nation(read_u32(e + 4) as usize);
        if year != 0x7d1 {
            for k in 0..10usize {
                write_u32(p.addr() + nation::UEFACOEFFICIENT91 + k * 4, read_u32(p.addr() + nation::UEFACOEFFICIENT92 + k * 4));
            }
            let clubs = read_i8(e + uefa_seeding_nation::CLUBS_IN_CUPS);
            if clubs != 0 {
                let points = read_i16(e + uefa_seeding_nation::SEASON_POINTS) as i32;
                p.set_uefacoefficient96(points as f64 / clubs as i32 as f64);
            } else {
                write_u64(p.addr() + nation::UEFACOEFFICIENT96, 0);
            }
        }
        covered!("cqi_1 coefficient sum");
        let sum = p.uefacoefficient95() + p.uefacoefficient94() + p.uefacoefficient93() + p.uefacoefficient92() + p.uefacoefficient91(); // cqi1: as 5 temporadas
        write_f32(e + 8, sum as f32);
        write_u8(e + uefa_seeding_nation::CLUBS_IN_CUPS, 0);
        write_u16(e + uefa_seeding_nation::SEASON_POINTS, 0);
        i += 1;
    }
    exe::crt_qsort(this, count() as i32 as u32, 0x12, 0x905cb0);
    let mut i = 0i8;
    while i < count() {
        let s = Club(exe::database_get_national_team(read_u32(seeding_nation_entry(this, i as i32) + 4) as usize));
        s.set_euro_seeding((i) as u8);
        i += 1;
    }
}

/// Up to 16 differing addresses between two memory snapshots.
pub(crate) fn memory_diff_addresses(mo: &crate::comparison::MemorySnapshot, mr: &crate::comparison::MemorySnapshot) -> Vec<usize> {
    let (a, b) = (&mo.0, &mr.0);
    (0..a.len()).flat_map(|q| (0..a[q].1.len()).filter(move |&i| a[q].1[i] != b[q].1[i]).map(move |i| a[q].0 + i)).take(16).collect()
}

/// Comparer regions: the nation table and each nation's 5 seasons (+0xe0..+0x110) and national team +0x1df.
pub(crate) unsafe fn seeding_regions(this: usize) -> Vec<(usize, usize)> {
    let n = read_i8(this + uefa_seeding::NATION_COUNT).max(0) as i32;
    let mut reg = vec![(this, 0x43b)];
    for i in 0..n {
        let p = Nation(read_u32(seeding_nation_entry(this, i) + 4) as usize);
        reg.push((p.addr() + nation::UEFACOEFFICIENT91, 0x30));
        reg.push((exe::database_get_national_team(p) + club::EURO_SEEDING, 1));
    }
    reg
}

/// places by coefficient position. Champions League: 1st to 3rd 4 places, 4th to 6th 3, 7th to 15th 2, 16th to 48th 1.
/// UEFA Cup: 1st to 6th 3, 7th and 8th 4, 9th to 15th 2, 16th to 21st 3, 22nd to 48th 2, 49th and 50th 1 (Liechtenstein
/// and San Marino none). Intertoto: Moldova, San Marino, Andorra, Bosnia and Liechtenstein 0, Scotland 1; in 2001
/// France 4, Germany 3, Italy 1, Portugal, Norway, Spain and Russia 0; outside 2001 England 1; the others, in
/// coefficient order, 2 places up to the 16th of them, 1 up to the 43rd, then 0. Fair play: three nations get one extra
/// UEFA Cup place (2001: Finland, Slovakia and Belarus; later, three drawn at random, never Italy). Only the Intertoto
/// places are read by the distribution (`assign_intertoto_places`); the Champions League and UEFA Cup ones (and fair play) are stored,
/// but the distribution uses fixed bands by position [inference: they feed the screens]
/// Original: `UefaSeeding::set_place_counts` (0x903cc0, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn set_place_counts(this: usize) {
    let g = |a: usize| read_u32(a);
    let count = || read_i8(this + uefa_seeding::NATION_COUNT);
    let year = read_i16(G_CURRENT_DATE_YEAR);
    let (mut fa, mut fb, mut fc, mut cont) = (-1i8, -1i8, -1i8, 0i8);
    let mut i = 0i8;
    while i < count() {
        let e = seeding_nation_entry(this, i as i32);
        let id = read_u32(e);
        if id == g(KEY_NATION_FINLAND) {
            fa = i;
        } else if id == g(KEY_NATION_SLOVAKIA) {
            fb = i;
        } else if id == g(KEY_NATION_BELARUS) {
            fc = i;
        }
        if id == g(KEY_NATION_LIECHTENSTEIN) {
            write_u8(e + uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES, 0);
        }
        write_u8(e + uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES, if i < 3 {
            4
        } else if i < 6 {
            3
        } else if i < 0xf {
            2
        } else if i < 0x30 {
            1
        } else {
            0
        });
        let id = read_u32(e);
        if id == g(KEY_NATION_LIECHTENSTEIN) || id == g(KEY_NATION_SAN_MARINO) {
            write_u8(e + uefa_seeding_nation::UEFA_CUP_PLACES, 0);
        }
        let uefa = if i < 6 {
            Some(3)
        } else if i < 8 {
            Some(4)
        } else if i < 0xf {
            Some(2)
        } else if i < 0x15 {
            Some(3)
        } else if i < 0x30 {
            Some(2)
        } else if i < 0x32 {
            Some(1)
        } else {
            None
        };
        if let Some(v) = uefa {
            write_u8(e + uefa_seeding_nation::UEFA_CUP_PLACES, v);
        }
        let id = read_u32(e);
        let intertoto = if id == g(KEY_NATION_MOLDOVA) || id == g(KEY_NATION_SAN_MARINO) || id == g(KEY_NATION_ANDORRA) || id == g(KEY_NATION_BOSNIA_HERZEGOVINA) || id == g(KEY_NATION_LIECHTENSTEIN) {
            0
        } else if id == g(KEY_NATION_SCOTLAND) {
            1
        } else if id == g(KEY_NATION_FRANCE) && year == 0x7d1 {
            covered!("cqi_1 france intertoto");
            4 // cqi1: France in the Intertoto in 2001
        } else if id == g(KEY_NATION_GERMANY) && year == 0x7d1 {
            3
        } else if (id == g(KEY_NATION_PORTUGAL) || id == g(KEY_NATION_NORWAY) || id == g(KEY_NATION_SPAIN) || id == g(KEY_NATION_RUSSIA)) && year == 0x7d1 {
            0
        } else if id == g(KEY_NATION_ENGLAND) && year != 0x7d1 {
            1
        } else if (id == g(KEY_NATION_ITALY) || id == g(KEY_NATION_PORTUGAL)) && year == 0x7d1 {
            1
        } else if cont < 0x10 || (id == g(KEY_NATION_BELGIUM) && year == 0x7d0) {
            cont += 1;
            2
        } else if cont < 0x2b {
            cont += 1;
            1
        } else {
            cont += 1;
            0
        };
        write_u8(e + uefa_seeding_nation::INTERTOTO_PLACES, intertoto);
        i += 1;
    }
    let italia = |k: i8| read_u32(seeding_nation_entry(this, k as i32)) == g(KEY_NATION_ITALY);
    if year == 0x7d1 {
        if fa == -1 || fb == -1 || fc == -1 {
            show_error_at(0xaa1a1c, 0x285);
        }
    } else {
        fa = -1;
    }
    while fa == -1 || fb == -1 || fc == -1 || fa == fb || fa == fc || fb == fc || italia(fa) || italia(fb) || italia(fc) {
        fa = exe::utils_random(count() as i32) as u8 as i8;
        fb = exe::utils_random(count() as i32) as u8 as i8;
        fc = exe::utils_random(count() as i32) as u8 as i8;
    }
    for k in [fa, fb, fc] {
        let p = seeding_nation_entry(this, k as i32) + uefa_seeding_nation::UEFA_CUP_PLACES;
        write_u8(p, read_u8(p).wrapping_add(1));
    }
}

/// `uefa_find_nth_unplaced_club_of_nation` (`this` is not read): in the European club table sorted by nation, returns
/// the nth club of the nation, skipping on request those already holding a European place and those with a human
/// manager; this is how each place goes to the nation's next club (the order within the nation comes from
/// `collect_european_clubs`).
///
/// In the European clubs table (12-byte records sorted by nation, `collect_european_clubs`: +0 the club, +4 the nation
/// id, +8, +9, +0xb), the binary search (bsearch `FN_CRT_BSEARCH` with 0x905ce0; the key has only the nation and +8 =
/// 0xff, so only the nation counts) finds a club of the nation; it steps back to the nation's first one; it walks to
/// the `n`th (char, 1 = the first) that counts, skipping, if asked (`without_slot`), those that already have a place in
/// the European cups (`.continental_comp_id()` ≠ −1) and (`without_human`) those with a human manager
/// (`exe::human_manager_is_human_club`(club, 0, 1, 0, 0)). The last record of the table is never examined by the loop:
/// if it gets there with the count at zero, that one is chosen without the tests. Returns the club if it belongs to the
/// nation, otherwise 0.
/// Original: `uefa_find_nth_unplaced_club_of_nation` (0x9050d0, uefa_seeding.cpp, thiscall, ret 0x18 (this não lido)).
pub(crate) unsafe extern "thiscall" fn uefa_find_nth_unplaced_club_of_nation(_this: usize, clubs: usize, count: u32, nation: u32, n: u32, without_slot: u32, without_human: u32) -> usize {
    let search: unsafe extern "C" fn(*const u8, usize, i32, u32, usize) -> usize = core::mem::transmute(FN_CRT_BSEARCH);
    let k = count as u16 as i16 as i32;
    let last = clubs.wrapping_add((k * 12 - 12) as usize);
    let mut key = [0u8; 12];
    key[4..8].copy_from_slice(&nation.to_le_bytes());
    key[8] = 0xff;
    let mut p = search(key.as_ptr(), clubs, k, 0xc, 0x905ce0);
    if p == 0 {
        return 0;
    }
    while p > clubs && read_u32(p - 8) == nation {
        p -= 12;
    }
    let mut foul = (n as u8).wrapping_sub(1);
    let mut found = false;
    if p < last {
        loop {
            let c = Club(read_u32(p) as usize);
            if without_slot != 0 && !c.is_null() && c.continental_comp_id() != u32::MAX {
                covered!("cqi_1 already with a place");
                p += 12; // cqi1: skips the club that already has a place
            } else if without_human != 0 && !c.is_null() && exe::human_manager_is_human_club(c, 0, 1, 0, 0) != 0 {
                p += 12;
            } else {
                if foul == 0 {
                    found = true;
                    break;
                }
                p += 12;
                foul = foul.wrapping_sub(1);
            }
            if p >= last {
                break;
            }
        }
    }
    if !found && foul != 0 {
        return 0;
    }
    if read_u32(p + 4) == nation {
        return read_u32(p) as usize;
    }
    0
}

/// Increments the byte at an address.
pub(crate) unsafe fn increment_byte(a: usize) {
    write_u8(a, read_u8(a).wrapping_add(1));
}

/// Club `c` gets the place in competition `comp`, at phase `fase`, if it has a nation and has no place yet (+0x1db =
/// −1).
///
/// Sets +0x1db = comp, +0x1df = fase and counts one more club for nation `i` (+0x11). Returns whether it got the place.
/// (The case of a nation with no entry, −1, which the original looks up by the club's nation, does not happen: `i`
/// always comes from the loop over the nations.)
pub(crate) unsafe fn assign_comp_place(this: usize, c: Club, comp: u32, stage: u8, i: i32) -> bool {
    if c.is_null() || (c.nation().addr() as u32) == 0 || c.continental_comp_id() != u32::MAX {
        return false;
    }
    c.set_euro_seeding(stage);
    c.set_continental_comp_id(comp);
    increment_byte(seeding_nation_entry(this, i) + uefa_seeding_nation::CLUBS_IN_CUPS);
    true
}

/// `UefaSeeding::collect_european_clubs`: builds the table of European clubs (national teams excluded), each without a
/// European place, sorted by nation and, within it, by division, position and reputation; in 2001 euro.cfg can move
/// clubs to the front of their nation.
///
/// It allocates 12 bytes per club in the game (`exe::crt_malloc`; without memory, the box of line 0x2ed and returns 0)
/// and stores the pointer in `*out`; for each club (`club::SIZE`-byte records in `G_CLUB_TABLE`, `G_CLUB_COUNT` clubs)
/// with a nation (`club::NATION`), that is not a national side (`exe::database_is_national_team`) and whose nation is
/// in Europe (`.continent()` with the id of `KEY_CONTINENT_EUROPE`): it clears the European place
/// (`club::CONTINENTAL_COMP_ID` = −1 and the dword of the club's row in `G_CLUB_STATE_TABLE`, 6 bytes per club, = −1)
/// and writes the record (+0 the club, +4 the nation id, +8 the reputation `club::REPUTATION` / 500, +9 the
/// `.reputation()` of the division `club::LAST_DIVISION` [inference: the division's level],
/// `european_club_entry::LAST_POSITION` the `club::LAST_POSITION` [inference: the position in it]; without a division,
/// −1 and 0x7f; with the row of a competition without `.league_selected()`, the row and the club's
/// `club::LAST_POSITION` are zeroed). Sorts by nation (qsort `exe::crt_qsort` with 0x905ce0) and, in 2001
/// (`uefa_seeding::SEASON_YEAR`), applies the euro.cfg order (`exe::uefaseeding_apply_euro_cfg_order`, original).
/// Returns the number of clubs (only the low 16 bits count: the caller reads si).
/// Original: `UefaSeeding::collect_european_clubs` (0x904040, uefa_seeding.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn collect_european_clubs(this: usize, out: *mut usize) -> u32 {
    let t = exe::crt_malloc((read_u32(G_CLUB_COUNT) as i32).wrapping_mul(12) as u32);
    *out = t;
    if t == 0 {
        show_error_at(0xaa1a1c, 0x2ed);
        return 0;
    }
    let mut k = 0u32;
    let mut c = read_u32(G_CLUB_TABLE) as usize;
    let mut i = 0u32;
    if read_u32(G_CLUB_COUNT) as i32 > 0 {
        loop {
            let nation = Nation(read_u32(c + club::NATION) as usize);
            if !nation.is_null() && exe::database_is_national_team(c) == 0 {
                let count = (nation.continent() as u32) as usize;
                if count != 0 && read_u32(count) == read_u32(KEY_CONTINENT_EUROPE) {
                    write_u32(c + club::CONTINENTAL_COMP_ID, u32::MAX);
                    write_u32((read_u32(G_CLUB_STATE_TABLE) as usize).wrapping_add((read_u32(c) as usize).wrapping_mul(6)), u32::MAX);
                    let r = t.wrapping_add((k as u16 as i16 as i32 * 12) as usize);
                    write_u32(r, c as u32);
                    write_u32(r + 4, read_u32(nation.addr()));
                    write_u8(r + 8, (read_i16(c + club::REPUTATION) as i32 / 500) as u8);
                    let row = Competition(read_u32(c + club::LAST_DIVISION) as usize);
                    if !row.is_null() {
                        covered!("cqi_2 division level");
                        write_u16(r + 9, row.reputation() as u16); // cqi2: the division level
                        write_u8(r + european_club_entry::LAST_POSITION, read_u8(c + club::LAST_POSITION));
                        let comp = Nation(read_u32(read_u32(c + club::LAST_DIVISION) as usize + competition::NATION) as usize);
                        if comp.is_null() || comp.league_selected() == 0 {
                            write_u32(c + club::LAST_DIVISION, 0);
                            write_u8(c + club::LAST_POSITION, 0);
                        }
                    } else {
                        write_u16(r + 9, 0xffff);
                        write_u8(r + european_club_entry::LAST_POSITION, 0x7f);
                    }
                    k += 1;
                }
            }
            c += club::SIZE;
            i += 1;
            if (i as u16 as i16 as i32) >= read_u32(G_CLUB_COUNT) as i32 {
                break;
            }
        }
    }
    exe::crt_qsort(t, (k as u16 as i16 as i32) as u32, 0xc, 0x905ce0);
    if read_i16(this + uefa_seeding::SEASON_YEAR) == 0x7d1 {
        exe::uefaseeding_apply_euro_cfg_order(this, t, k);
    }
    // simplification: the original returns ax with the leftover high bytes of eax (the caller reads only si); the copy, zero
    k as u16 as u32
}

/// Comparer regions: club table, club state table, random seed and competition history table.
pub(crate) unsafe fn club_regions() -> Vec<(usize, usize)> {
    let n = (read_u32(G_CLUB_COUNT) as i32).max(0) as usize;
    vec![(read_u32(G_CLUB_TABLE) as usize, n * club::SIZE), (read_u32(G_CLUB_STATE_TABLE) as usize, n * 6), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (read_u32(G_CLUB_COMP_HISTORY_TABLE) as usize, (read_u32(G_CLUB_COMP_HISTORY_COUNT) as i32).max(0) as usize * 0x1a)]
}

/// the Champions League rule (the game's rounds 1 to 4 read as groups, third, second and first qualifying round
/// [inference]): the last winner goes straight to the groups; nations, by coefficient position: 1st to 3rd 2 clubs in
/// the groups and 2 in the third qualifying round; 4th to 6th 2 and 1; 7th to 9th 1 and 1; 10th 1 in the groups and 1
/// in the second qualifying round; 11th to 15th 1 in the third and 1 in the second; 16th 1 in the third; 17th to 29th 1
/// in the second; 30th onwards the champion in the first qualifying round. Clubs go in the nation's table order
/// (champion, runner-up...); each round has a capacity (groups 16, or 15 with the holder; third 18, second 19, first
/// 18) and a place in a full round moves to the next one; a club that already has a place loses its own
/// Original: `UefaSeeding::assign_champions_league_places` (0x904210, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn assign_champions_league_places(this: usize, clubs: usize, count: u32) {
    let lc = read_u32(KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE);
    let mut cap: [u8; 5] = [0, 0x10, 0x12, 0x13, 0x12];
    let h = Club(exe::comp_util_get_latest_placed_club((read_u32(G_CLUB_COMP_TABLE) as usize).wrapping_add(lc.wrapping_mul(0x6b) as usize), 0));
    if !h.is_null() && (h.nation().addr() as u32) != 0 && h.continental_comp_id() == u32::MAX {
        h.set_euro_seeding(1);
        h.set_continental_comp_id(lc);
        let id = read_u32((h.nation().addr() as u32) as usize);
        let n = read_i8(this + uefa_seeding::NATION_COUNT) as i32;
        let mut i = -1i32;
        for k in 0..n {
            if read_u32(seeding_nation_entry(this, k)) == id {
                i = k;
                break;
            }
        }
        increment_byte(seeding_nation_entry(this, i) + uefa_seeding_nation::CLUBS_IN_CUPS);
        cap[1] = 0xf;
    } else {
        show_error_at(0xaa1a1c, 0x35d);
    }
    let mut r = 0i8;
    while r < read_i8(this + uefa_seeding::NATION_COUNT) {
        let (band, ultima): ([u8; 4], u8) = if r < 3 {
            covered!("cqi_2 two in the groups");
            ([0, 2, 2, 0], 0) // cqi2: 1st to 3rd nation
        } else if r < 6 {
            ([0, 2, 1, 0], 0)
        } else if r < 9 {
            ([0, 1, 1, 0], 0)
        } else if r < 0xa {
            ([0, 1, 0, 1], 0)
        } else if r < 0xf {
            ([0, 0, 1, 1], 0)
        } else if r < 0x10 {
            ([0, 0, 1, 0], 0)
        } else if r < 0x1d {
            ([0, 0, 0, 1], 0)
        } else {
            ([0, 0, 0, 0], 1)
        };
        let mut slots = [band[0], band[1], band[2], band[3], ultima];
        let e = seeding_nation_entry(this, r as i32);
        let mut k = 1u8;
        while k < 8 {
            let c = exe::uefa_find_nth_unplaced_club_of_nation(this, clubs, count, read_u32(e), k as u32, 0, 0);
            let mut f = 1usize;
            while f < 5 {
                if slots[f] != 0 {
                    if cap[f] != 0 {
                        break;
                    }
                    covered!("cqi_2 full stage");
                    if f + 1 < 5 {
                        slots[f + 1] = slots[f + 1].wrapping_add(1); // cqi2: the place moves to the next stage
                    }
                    slots[f] = slots[f].wrapping_sub(1);
                }
                f += 1;
            }
            if f < 5 {
                if assign_comp_place(this, Club(c), lc, f as u8, r as i32) {
                    cap[f] = cap[f].wrapping_sub(1);
                }
                slots[f] = slots[f].wrapping_sub(1);
            }
            k += 1;
        }
        r += 1;
    }
}

/// the Intertoto rule: 60 clubs; it cycles through the nations in coefficient order, each nation with its places (from
/// `set_place_counts`) and its first clubs still without a European place; the first 8 nations enter round 1, the 9th to 12th
/// round 2, then round 3 (a nation's second club one round later). England puts in the volunteer club (`pick_english_intertoto_club`) or the
/// first one without a place and without a human manager, and a second one when it has 2 places
/// Original: `UefaSeeding::assign_intertoto_places` (0x904e30, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn assign_intertoto_places(this: usize, clubs: usize, count: u32) {
    let it = read_u32(KEY_CLUB_COMP_INTER_TOTO_CUP);
    let mut colocados = 0i32;
    let mut cl = 0u8;
    loop {
        let stage: u8 = if (cl as i8) < 8 { 1 } else if (cl as i8) >= 0xc { 3 } else { 2 };
        let mut i = cl;
        if cl == read_u8(this + uefa_seeding::NATION_COUNT) {
            i = 0;
        }
        let e = seeding_nation_entry(this, i as i8 as i32);
        if read_u32(e) == read_u32(KEY_NATION_ENGLAND) {
            let mut c = exe::uefaseeding_pick_english_intertoto_club(this);
            if c == 0 {
                c = exe::uefa_find_nth_unplaced_club_of_nation(this, clubs, count, read_u32(e), 1, 1, 1);
            }
            if assign_comp_place(this, Club(c), it, stage, i as i8 as i32) {
                colocados += 1;
            }
            if read_u8(e + uefa_seeding_nation::INTERTOTO_PLACES) == 2 {
                let mut c = exe::uefaseeding_pick_english_intertoto_club(this);
                if c == 0 {
                    c = exe::uefa_find_nth_unplaced_club_of_nation(this, clubs, count, read_u32(e), 1, 1, 1);
                }
                if assign_comp_place(this, Club(c), it, stage.wrapping_add(1), i as i8 as i32) {
                    colocados += 1;
                }
            }
            let list = read_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS) as usize;
            if list != 0 {
                exe::crt_free(list);
                write_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS, 0);
                write_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, 0);
            }
        } else if (read_u8(e + uefa_seeding_nation::INTERTOTO_PLACES) as i8) > 0 {
            let mut j = 0i8;
            loop {
                if colocados as i16 >= 0x3c {
                    break;
                }
                let c = exe::uefa_find_nth_unplaced_club_of_nation(this, clubs, count, read_u32(e), 1, 1, 0);
                if assign_comp_place(this, Club(c), it, (j as u8).wrapping_add(stage), i as i8 as i32) {
                    covered!("cqi_2 club in intertoto");
                    colocados += 1; // cqi2: mais um na Intertoto
                }
                j += 1;
                if j >= read_u8(e + uefa_seeding_nation::INTERTOTO_PLACES) as i8 {
                    break;
                }
            }
        }
        cl = i.wrapping_add(1);
        if colocados as i16 >= 0x3c {
            break;
        }
    }
}

/// Club c (with nation, no place) enters the UEFA Cup at a phase; counts it for nation r.
pub(crate) unsafe fn enter_uefa_cup(this: usize, c: Club, stage: u8, r: i32, colocados: &mut i32) -> bool {
    if (c.nation().addr() as u32) == 0 || c.continental_comp_id() != u32::MAX {
        return false;
    }
    c.set_continental_comp_id(read_u32(KEY_CLUB_COMP_UEFA_CUP));
    c.set_euro_seeding(stage);
    *colocados += 1;
    let p = seeding_nation_entry(this, r) + uefa_seeding_nation::CLUBS_IN_CUPS;
    write_u8(p, read_u8(p).wrapping_add(1));
    true
}

/// the UEFA Cup rule (the game's round 1 = the first round, round 2 = the qualifying round [inference]): the last
/// winner enters the first round and its nation loses one place in that round; three nations drawn at random (fair
/// play) get one place in the qualifying round; by coefficient position, places in the first round and the qualifying
/// round: 1st to 6th 3 and 0, 7th and 8th 4 and 0, 9th to 15th 1 and 1, 16th and 17th 1 and 2, 18th to 21st 0 and 3,
/// 22nd to 48th 0 and 2, 49th onwards 0 and 1. A nation's first place goes to the national cup winner (or the runner-up
/// if the winner is already in the Champions League; with both already qualified, to the finalists of the cup still to
/// be played stored in the seeding, except Spain and Belgium), the second to the league cup winner, the others to the
/// top clubs of the table still without a place
/// Original: `UefaSeeding::assign_uefa_cup_places` (0x904580, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn assign_uefa_cup_places(this: usize, clubs: usize, count: u32) {
    let n8 = || read_i8(this + uefa_seeding::NATION_COUNT);
    let uc = read_u32(KEY_CLUB_COMP_UEFA_CUP);
    let mut count_extra = 1i8;
    let mut colocados = 0i32;
    let mut nation_of_champion = 0usize;
    let h = Club(exe::comp_util_get_latest_placed_club((read_u32(G_CLUB_COMP_TABLE) as usize).wrapping_add(uc.wrapping_mul(0x6b) as usize), 0));
    if !h.is_null() && (h.nation().addr() as u32) != 0 && h.continental_comp_id() == u32::MAX {
        h.set_euro_seeding(1);
        h.set_continental_comp_id(uc);
        colocados = 1;
        let id = read_u32((h.nation().addr() as u32) as usize);
        let mut i = -1i32;
        for k in 0..n8() as i32 {
            if read_u32(seeding_nation_entry(this, k)) == id {
                i = k;
                break;
            }
        }
        let p = seeding_nation_entry(this, i) + uefa_seeding_nation::CLUBS_IN_CUPS;
        write_u8(p, read_u8(p).wrapping_add(1));
        nation_of_champion = (h.nation().addr() as u32) as usize;
    }
    let s1 = exe::utils_random(n8() as i32) as u8 as i8;
    let mut s2 = exe::utils_random(n8() as i32) as u8 as i8;
    let mut s3 = exe::utils_random(n8() as i32) as u8 as i8;
    while s1 == s2 || s1 == s3 || s2 == s3 {
        s2 = exe::utils_random(n8() as i32) as u8 as i8;
        s3 = exe::utils_random(n8() as i32) as u8 as i8;
    }
    let mut last_stage = 0u8;
    let mut r = 0i8;
    while r < n8() {
        let (f1, f2): (u8, u8) = if r < 6 {
            covered!("cqi_3 three in the first stage");
            (3, 0) // cqi3: 1st to 6th nation
        } else if r < 8 {
            (4, 0)
        } else if r < 0xf {
            (1, 1)
        } else if r < 0x11 {
            (1, 2)
        } else if r < 0x15 {
            (0, 3)
        } else if r < 0x30 {
            (0, 2)
        } else {
            (0, 1)
        };
        let mut slots = [0u8, f1, f2];
        let e = seeding_nation_entry(this, r as i32);
        let nation = Nation(read_u32(e + 4) as usize);
        if nation.addr() == nation_of_champion {
            slots[1] = slots[1].wrapping_sub(1);
        }
        if r == s1 || r == s2 || r == s3 {
            covered!("cqi_3 fair play");
            slots[2] = slots[2].wrapping_add(1); // cqi3: the fair play place
        }
        let um = || exe::uefa_find_nth_unplaced_club_of_nation(this, clubs, count, read_u32(e), 1, 1, 0);
        let mut chosen = 0u8;
        let (mut vencedor, mut vice) = (0usize, 0usize);
        let mut f = 1u8;
        while f < 3 {
            let lim = slots[f as usize] as i8;
            if lim > 0 {
                last_stage = f;
                let mut j = 0i8;
                loop {
                    let mut try_of_new = false;
                    let c = if chosen == 0 {
                        if nation.league_selected() == 0 {
                            um()
                        } else {
                            let cup = read_u32(G_LEAGUE_WORLD_CUP_CUP_COMP + (((exe::key_nation_index_of_nation(nation) as u32) as i8) as i32 * 0x48) as usize) as usize;
                            if cup == 0 {
                                show_error_at(0xaa1a1c, 0x418);
                                try_of_new = true;
                                0
                            } else {
                                let mut c = exe::comp_util_get_latest_placed_club(cup, 0);
                                if c == 0 || read_u32(c + club::NATION) == 0 {
                                    c = um();
                                }
                                if read_u32(c + club::CONTINENTAL_COMP_ID) == u32::MAX {
                                    c
                                } else {
                                    let mut c = exe::comp_util_get_latest_placed_club(cup, 1);
                                    if c == 0 || read_u32(c + club::NATION) == 0 || read_u32(nation.addr()) == read_u32(KEY_NATION_BELGIUM) {
                                        c = um();
                                    }
                                    if read_u32(c + club::CONTINENTAL_COMP_ID) == u32::MAX {
                                        c
                                    } else if read_u32(G_COMP_OBJECT_TABLE) == 0 {
                                        um()
                                    } else {
                                        let id = read_u32(cup);
                                        let year = read_u16(0xb63d7b + (((exe::key_nation_index_of_nation(nation) as u32) as i8) as i32 * 0x48) as usize) as i32;
                                        let comp = read_u32((read_u32(G_COMP_OBJECT_TABLE) as usize).wrapping_add(id as usize * 4)) as usize;
                                        if read_i16(comp + cup::YEAR) as i32 == year || read_u32(nation.addr()) == read_u32(KEY_NATION_SPAIN) || read_u32(nation.addr()) == read_u32(KEY_NATION_BELGIUM) {
                                            um()
                                        } else {
                                            let (mut v1, mut v2) = (-1i32, -1i32);
                                            for k in 0..0x32usize {
                                                if read_u32(this + uefa_seeding::CUP_FINALS + k * 12) == id {
                                                    v1 = read_u32(this + uefa_seeding::CUP_FINALS + 4 + k * 12) as i32;
                                                    v2 = read_u32(this + uefa_seeding::CUP_FINALS + 8 + k * 12) as i32;
                                                    break;
                                                }
                                            }
                                            let base = read_u32(G_CLUB_TABLE) as usize;
                                            vencedor = if v1 != -1 { base.wrapping_add((v1 as usize).wrapping_mul(club::SIZE)) } else { 0 };
                                            vice = if v2 != -1 { base.wrapping_add((v2 as usize).wrapping_mul(club::SIZE)) } else { 0 };
                                            if vencedor == 0 {
                                                um()
                                            } else if vice != 0 {
                                                0
                                            } else {
                                                c
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if chosen == 1 {
                        if nation.league_selected() == 0 {
                            um()
                        } else {
                            let cup = read_u32(G_LEAGUE_WORLD_CUP_SECOND_CUP_COMP + (((exe::key_nation_index_of_nation(nation) as u32) as i8) as i32 * 0x48) as usize) as usize;
                            if cup == 0 {
                                um()
                            } else {
                                let c = exe::comp_util_get_latest_placed_club(cup, 0);
                                if c == 0 || read_u32(c + club::NATION) == 0 || read_u32(c + club::CONTINENTAL_COMP_ID) != u32::MAX {
                                    um()
                                } else {
                                    c
                                }
                            }
                        }
                    } else {
                        um()
                    };
                    if try_of_new {
                        j -= 1;
                    } else {
                        chosen = chosen.wrapping_add(1);
                        if c != 0 {
                            enter_uefa_cup(this, Club(c), f, r as i32, &mut colocados);
                            if colocados as i16 as i32 - count_extra as i32 + 1 >= 0x76 {
                                return;
                            }
                        }
                    }
                    j += 1;
                    if j >= lim {
                        break;
                    }
                }
            }
            f += 1;
        }
        if vencedor != 0 && vice != 0 {
            count_extra += 1;
            let (a, b) = (read_u32(vencedor + club::CONTINENTAL_COMP_ID) == u32::MAX, read_u32(vice + club::CONTINENTAL_COMP_ID) == u32::MAX);
            if !a && !b {
                let c = um();
                if c != 0 {
                    enter_uefa_cup(this, Club(c), last_stage, r as i32, &mut colocados);
                }
            } else if a && b {
                let stage = (count_extra as u8).wrapping_mul(10).wrapping_add(3);
                last_stage = stage;
                if read_u32(vencedor + club::NATION) != 0 {
                    enter_uefa_cup(this, Club(vencedor), stage, r as i32, &mut colocados);
                }
                enter_uefa_cup(this, Club(vice), stage, r as i32, &mut colocados);
            } else {
                enter_uefa_cup(this, if a { Club(vencedor) } else { Club(vice) }, last_stage, r as i32, &mut colocados);
            }
        }
        r += 1;
    }
}

/// `UefaSeeding::pick_english_intertoto_club` (SEH frame for the local news item, no destructor on the normal path):
/// picks England's Intertoto club, with the news to the division. In 2001 England uses the table
/// (`assign_intertoto_places`).
///
/// In 2001 (`G_CURRENT_DATE_YEAR`), or without the Premier League (`G_COMP_OBJECT_TABLE` +
/// `KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION` × 4), returns 0. Otherwise it fills the volunteers list
/// (`uefa_seeding::INTERTOTO_VOLUNTEERS`, 30 ids, allocated with 0x78 bytes; `uefa_seeding::INTERTOTO_VOLUNTEER_COUNT`
/// the count) up to 6, drawing Premier clubs (`exe::utils_random` with `.club_count()`, up to 80 draws) without a human
/// manager and without a European place (`club::CONTINENTAL_COMP_ID`); it picks the volunteer without a place from the
/// highest division (the Premier's (`club::LAST_DIVISION` = `.competition()`) counts `club::LAST_POSITION`; the others
/// +30, i.e. the best placed [inference: `club::LAST_POSITION`]); with none, it draws Premier clubs until one without a
/// place. Delivers news item 0x17 with the club (`exe::new_newsitem`, `exe::newsitem_set_slot`,
/// `exe::news_send_to_division_managers` to the Premier division) and returns the club.
/// Original: `UefaSeeding::pick_english_intertoto_club` (0x903890, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pick_english_intertoto_club(this: usize) -> usize {
    if read_i16(G_CURRENT_DATE_YEAR) == 0x7d1 {
        return 0;
    }
    let table = read_u32(G_COMP_OBJECT_TABLE) as usize;
    if table == 0 {
        return 0;
    }
    let league = League(read_u32(table.wrapping_add(read_u32(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) as usize * 4)) as usize);
    if league.is_null() {
        return 0;
    }
    covered!("cqi_3 english volunteer");
    let club_drawn = || {
        let s = exe::utils_random(league.club_count() as i32) as i16 as i32;
        read_u32(((league.table() as u32) as usize).wrapping_add((s * (league_table_row::SIZE as i32)) as usize)) as usize
    };
    let mut attempts = 0i8;
    while (read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) as i8) < 6 && attempts < 0x50 {
        attempts += 1;
        let c = club_drawn();
        if exe::human_manager_is_human_club(c, 0, 1, 0, 0) == 0 && read_u32(c + club::CONTINENTAL_COMP_ID) == u32::MAX {
            if read_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS) == 0 {
                write_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, 0);
                let l = exe::crt_malloc(0x78);
                write_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS, l as u32);
                if l == 0 {
                    show_error_at(0xaa1a1c, 0xf9);
                    continue;
                }
            }
            let k = read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) as i8;
            if k < 0x1e {
                write_u32(read_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS) as usize + k as usize * 4, read_u32(c));
                write_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, (k as u8).wrapping_add(1));
            }
        }
    }
    let mut best = 0usize;
    let mut level = 0x64i8;
    let k = read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) as i8 as i32;
    if k > 0 {
        let list = read_u32(this + uefa_seeding::INTERTOTO_VOLUNTEERS) as usize;
        let base = read_u32(G_CLUB_TABLE) as usize;
        for q in 0..k as usize {
            let c = base.wrapping_add((read_u32(list + q * 4) as usize).wrapping_mul(club::SIZE));
            if read_u32(c + club::CONTINENTAL_COMP_ID) == u32::MAX {
                let v = read_u8(c + club::LAST_POSITION) as i8;
                if read_u32(c + club::LAST_DIVISION) == (league.competition().addr() as u32) {
                    if v < level {
                        best = c;
                        level = v;
                    }
                } else if v as i32 + 0x1e < level as i32 {
                    best = c;
                    level = v.wrapping_add(0x1e);
                }
            }
        }
    }
    while best == 0 {
        let c = club_drawn();
        if read_u32(c + club::CONTINENTAL_COMP_ID) == u32::MAX {
            best = c;
        }
    }
    let mut news = [0u8; 0xe8];
    let n = news.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x17, 0);
    exe::newsitem_set_slot(n, (0) as u32 as i8, read_u32(best));
    exe::news_send_to_division_managers(read_u32(G_NEWS) as usize, n, (league.competition().addr() as u32) as usize);
    best
}

/// `UefaSeeding::update_season` (SEH frame for the local news item, no destructor on the normal path), called by the
/// European cups: the seeding calendar.
///
/// Without `diario`: when the game year (`G_CURRENT_DATE_YEAR`) differs from `uefa_seeding::SEASON_YEAR`, it stores the
/// year and redoes the seeding: the coefficients (`exe::uefaseeding_roll_coefficients`), the places per nation
/// (`exe::uefaseeding_set_place_counts`), the clubs table (`exe::uefaseeding_collect_european_clubs`; empty, the box of
/// line 0x2b7), the Champions League (`exe::uefaseeding_assign_champions_league_places`), UEFA Cup
/// (`exe::uefaseeding_assign_uefa_cup_places`) and Intertoto (`exe::uefaseeding_assign_intertoto_places`) places, frees
/// the table and delivers the qualifiers news (`exe::uefa_post_qualifiers_news`). With `diario`: on day 100 of the year
/// (`G_CURRENT_DATE`), with the Premier League (`KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION`) and the Intertoto
/// (`KEY_CLUB_COMP_INTER_TOTO_CUP`) in the game (`G_COMP_OBJECT_TABLE`), news item 0x16 asking for volunteers (with the
/// year) to each human manager of a Premier club (`exe::news_club_has_human_manager`, `exe::news_send_to_club_manager`)
/// (without the Premier, it returns with nothing else); and the European registration deadline
/// (`exe::uefa_check_registration_deadlines`).
/// Original: `UefaSeeding::update_season` (0x9035a0, uefa_seeding.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn update_season(this: usize, diario: u32) {
    if diario == 0 {
        let year = read_i16(G_CURRENT_DATE_YEAR);
        if year == read_i16(this + uefa_seeding::SEASON_YEAR) {
            return;
        }
        covered!("cqi_3 qualification rollover");
        write_i16(this + uefa_seeding::SEASON_YEAR, year);
        exe::uefaseeding_roll_coefficients(this);
        exe::uefaseeding_set_place_counts(this);
        let mut t = 0usize;
        let n = exe::uefaseeding_collect_european_clubs(this, &mut t) as u32;
        if n as u16 == 0 {
            show_error_at(0xaa1a1c, 0x2b7);
        } else {
            exe::uefaseeding_assign_champions_league_places(this, t, n);
            exe::uefaseeding_assign_uefa_cup_places(this, t, n);
            exe::uefaseeding_assign_intertoto_places(this, t, n); // cqi3: the Intertoto places
            exe::crt_free(t);
        }
        exe::uefa_post_qualifiers_news(this);
        return;
    }
    if read_i16(G_CURRENT_DATE) == 100 {
        let table = read_u32(G_COMP_OBJECT_TABLE) as usize;
        let league = League(read_u32(table.wrapping_add(read_u32(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) as usize * 4)) as usize);
        if league.is_null() {
            return;
        }
        if read_u32(table.wrapping_add(read_u32(KEY_CLUB_COMP_INTER_TOTO_CUP) as usize * 4)) != 0 {
            let mut news = [0u8; 0xe8];
            let p = news.as_mut_ptr() as usize;
            exe::new_newsitem(p, 0x16, 0);
            exe::newsitem_set_slot(p, (0) as u32 as i8, 0);
            exe::newsitem_set_slot(p, (2) as u32 as i8, read_i16(this + uefa_seeding::SEASON_YEAR) as u16 as u32);
            let mut i = 0i16;
            while i < league.club_count() {
                let c = read_u32(((league.table() as u32) as usize).wrapping_add(i as i32 as usize * league_table_row::SIZE)) as usize;
                if exe::news_club_has_human_manager(read_u32(G_NEWS) as usize, c) != 0 {
                    exe::newsitem_set_slot(p, (1) as u32 as i8, read_u32(c));
                    exe::news_send_to_club_manager(read_u32(G_NEWS) as usize, p, c);
                }
                i += 1;
            }
        }
    }
    exe::uefa_check_registration_deadlines(this);
}

/// Reads a signed byte count as u32 (movsx).
pub(crate) unsafe fn signed_byte_count(a: usize) -> u32 {
    read_i8(a) as i32 as u32
}

/// Opens CM3_TEMP\<name> with "wb" through the game's path builder and fopen.
pub(crate) unsafe fn open_temp_file_for_write(name: usize) -> usize {
    exe::crt_fopen(exe::utils_build_file_path(0x987da0, name), 0x9a7f28)
}

/// Calls the exe's CRT fwrite.
pub(crate) unsafe fn crt_fwrite(data: usize, size: u32, how_many: u32, f: usize) -> u32 {
    exe::crt_fwrite(data, size, how_many, f)
}

/// Calls the exe's CRT fclose.
pub(crate) unsafe fn uefa_seeding_crt_fclose(f: usize) {
    exe::crt_fclose(f);
}

/// `UefaSeeding::save_to_temp_file`: writes `CM3_TEMP\uefa_seeding.tmp`.
///
/// The country count (`uefa_seeding::NATION_COUNT`, i8), the 0x12-byte records from +0, `uefa_seeding::SEASON_YEAR`
/// (u16), the count `uefa_seeding::INTERTOTO_VOLUNTEER_COUNT` (i8) and, if not zero, that many u32 from
/// [`uefa_seeding::INTERTOTO_VOLUNTEERS`], and the 50 fixed 0xc-byte records from `uefa_seeding::CUP_FINALS`. An error
/// opening or writing: the "Error" box (uefa_seeding.cpp 0x64f, 0x657, 0x660, 0x668, 0x66f, 0x679, 0x682), without
/// closing the file (as the original does).
/// Original: `UefaSeeding::save_to_temp_file` (0x905510, uefa_seeding.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_save_to_temp_file(this: usize) {
    const FONTE: usize = 0xaa1a1c;
    covered!("cpx_6 save UEFA seeds");
    let f = open_temp_file_for_write(0xaa1a50);
    if f == 0 {
        show_error_at(FONTE, 0x64f);
        return;
    }
    if crt_fwrite(this + uefa_seeding::NATION_COUNT, 1, 1, f) != 1 {
        show_error_at(FONTE, 0x657);
        return;
    }
    if crt_fwrite(this, 0x12, signed_byte_count(this + uefa_seeding::NATION_COUNT), f) != signed_byte_count(this + uefa_seeding::NATION_COUNT) {
        show_error_at(FONTE, 0x660);
        return;
    }
    if crt_fwrite(this + uefa_seeding::SEASON_YEAR, 2, 1, f) != 1 {
        show_error_at(FONTE, 0x668);
        return;
    }
    if crt_fwrite(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, 1, 1, f) != 1 {
        show_error_at(FONTE, 0x66f);
        return;
    }
    if read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) != 0 && crt_fwrite(read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS), 4, signed_byte_count(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT), f) != signed_byte_count(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) {
        show_error_at(FONTE, 0x679);
        return;
    }
    if crt_fwrite(this + uefa_seeding::CUP_FINALS, 0xc, 0x32, f) != 0x32 { // cpx6: os 50 registros fixos
        show_error_at(FONTE, 0x682);
        return;
    }
    uefa_seeding_crt_fclose(f);
}

/// Rule: loading a saved game reads back the UEFA seeding: each nation's coefficients, the season year, the extra
/// list of up to 30 values and the 50 domestic cup semi-final slots.
///
/// `UefaSeeding::load_from_temp_file()`. Without CM3_TEMP\uefa_seeding.tmp (a new game): 0. Otherwise, with fread
/// (`exe::crt_fread`, cdecl): the nation count (+0x438, 1 byte; short: the error box at line 0x5f4), that many
/// 0x12-byte nation records from +0 (the count as a signed byte; the box at line 0x5fd), the year (+0x439, 2 bytes; the
/// box at line 0x605); each record's nation pointer (+4) rebuilt from its id (+0): [`G_NATION_TABLE`] + `nation::SIZE`
/// × id; the extra count (+0x43f, 1 byte; the box at line 0x613); with it nonzero, the list +0x43b freed (when there,
/// `exe::crt_free`) and made again (`exe::crt_malloc`(0x78); out of memory: the box at line 0x623) and that many dwords
/// read into it (the box at line 0x62b); the 50 slots of 12 bytes at +0x440 (the box at line 0x634). The file closed
/// (`exe::crt_fclose`) and 1. On the boxes the file stays open and it returns 0 (a defect of the original: the handle
/// leaks).
/// Original: `UefaSeeding::load_from_temp_file` (0x905230, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_load_from_temp_file(this: usize) -> u32 {
    let f = temp_file_open_for_read(0xaa1a50);
    if f == 0 {
        covered!("cqx_13 uefa seeding without the file");
        return 0;
    }
    if exe::crt_fread(this + uefa_seeding::NATION_COUNT, 1, 1, f) != 1 {
        show_error_at(0xaa1a1c, 0x5f4);
        return 0;
    }
    if exe::crt_fread(this, 0x12, read_u8(this + uefa_seeding::NATION_COUNT) as i8 as i32 as u32, f) as i32 != read_u8(this + uefa_seeding::NATION_COUNT) as i8 as i32 {
        show_error_at(0xaa1a1c, 0x5fd);
        return 0;
    }
    if exe::crt_fread(this + uefa_seeding::SEASON_YEAR, 2, 1, f) != 1 {
        show_error_at(0xaa1a1c, 0x605);
        return 0;
    }
    covered!("cqx_13 uefa seeding read");
    let mut k = 0i8;
    while k < read_u8(this + uefa_seeding::NATION_COUNT) as i8 {
        let e = this + 0x12 * k as usize;
        write_usize(e + 4, read_usize(G_NATION_TABLE).wrapping_add(read_usize(e).wrapping_mul(nation::SIZE))); // cqx13: the nation of the UEFA record
        k += 1;
    }
    if exe::crt_fread(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, 1, 1, f) != 1 {
        show_error_at(0xaa1a1c, 0x613);
        return 0;
    }
    if read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) != 0 {
        if read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS) != 0 {
            exe::crt_free(read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS));
        }
        let l = exe::crt_malloc(0x78);
        write_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS, l);
        if l == 0 {
            show_error_at(0xaa1a1c, 0x623);
            return 0;
        }
        if exe::crt_fread(l, 4, read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) as i8 as i32 as u32, f) as i32 != read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) as i8 as i32 {
            show_error_at(0xaa1a1c, 0x62b);
            return 0;
        }
    }
    if exe::crt_fread(this + uefa_seeding::CUP_FINALS, 0xc, 0x32, f) != 0x32 {
        show_error_at(0xaa1a1c, 0x634);
        return 0;
    }
    exe::crt_fclose(f);
    1
}

/// Comparer for `uefa_seeding_load_from_temp_file`, side by side over the same object: the original first, then the
/// copy, which reads the same file again (freeing the extra list the original made and making its own); the 0x698
/// bytes of the seeding (without the list pointer +0x43b) and the list's dwords (+0x43f of them) must be equal, and the
/// return.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_load_from_temp_file(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_UEFA_SEEDING_LOAD_FROM_TEMP_FILE)(this);
    let read = |this: usize| -> Vec<u8> {
        let mut v: Vec<u8> = (0..0x698usize).filter(|k| !(0x43b..0x43f).contains(k)).map(|k| read_u8(this + k)).collect();
        let l = read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS);
        if l != 0 {
            v.extend((0..4 * (read_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT) as i8).max(0) as usize).map(|k| read_u8(l + k)));
        }
        v
    };
    let original = read(this);
    let c = uefa_seeding_load_from_temp_file(this);
    let copy = read(this);
    SCOREBOARD.record(r == c && copy == original, || format!("uefa_seeding_load_from_temp_file({:#x}): original {} copy {}, bytes equal {}", this, r, c, copy == original));
    r
}

/// Rule: the two losing semi-finalists of a European nation's domestic cup are kept in the UEFA seeding (in the cup's
/// slot, or the first free of 50), for the UEFA Cup places of the next season; a cup of another continent is left out.
///
/// `UefaSeeding::record_cup_semi_final_losers(comp_id, club_a, club_b)`. The competition (`comp_record_of_key`'s
/// arithmetic: [`G_CLUB_COMP_TABLE`] + 0x6b × id) must have a continent (`competition::CONTINENT`) and it must be
/// Europe ([`KEY_CONTINENT_EUROPE`]); otherwise nothing. Among the 50 slots of 12 bytes at +0x440 (the cup id, then the
/// two clubs' dwords), the one with this id, or else the first with −1; none: the error box at line 0x6b2. The slot
/// gets the id, `club_a` (+4) and `club_b` (+8).
/// Original: `UefaSeeding::record_cup_semi_final_losers` (0x905790, uefa_seeding.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_record_cup_semi_final_losers(this: usize, comp_id: u32, club_a: u32, club_b: u32) {
    let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp_id as usize).wrapping_mul(0x6b));
    let continent = read_usize(comp + competition::CONTINENT);
    if continent == 0 || read_u32(continent) != read_u32(KEY_CONTINENT_EUROPE) {
        return;
    }
    let mut slot: i8 = -1;
    for k in 0..0x32i8 {
        let e = read_u32(this + uefa_seeding::CUP_FINALS + 12 * k as usize);
        if e == comp_id {
            slot = k;
            break;
        }
        if slot == -1 && e == u32::MAX {
            slot = k;
        }
    }
    if slot == -1 {
        return show_error_at(0xaa1a1c, 0x6b2);
    }
    covered!("cqx_12 semi-final losers");
    let e = this + uefa_seeding::CUP_FINALS + 12 * slot as usize;
    write_u32(e, comp_id);
    write_u32(e + 4, club_a); // cqx12: the first semi-final loser
    write_u32(e + 8, club_b);
}

/// Comparer for `uefa_seeding_record_cup_semi_final_losers`, side by side over the same object: the original first,
/// then the copy, which finds the cup's slot the original filled and writes it again; the 50 slots after the copy must
/// equal the original's.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_record_cup_semi_final_losers(this: usize, comp_id: u32, club_a: u32, club_b: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(IDX_UEFA_SEEDING_RECORD_CUP_SEMI_FINAL_LOSERS)(this, comp_id, club_a, club_b);
    let original = crate::comparison::MemorySnapshot::read(&[(this + uefa_seeding::CUP_FINALS, 0x258)]);
    uefa_seeding_record_cup_semi_final_losers(this, comp_id, club_a, club_b);
    let copy = crate::comparison::MemorySnapshot::read(&[(this + uefa_seeding::CUP_FINALS, 0x258)]);
    SCOREBOARD.record(copy == original, || format!("uefa_seeding_record_cup_semi_final_losers({}, {:#x}, {:#x}): the slots differ", comp_id, club_a, club_b));
}

/// Destroys the UEFA seeding: the Intertoto volunteer list (`uefa_seeding::INTERTOTO_VOLUNTEERS`) freed when there is
/// one, left as it is.
/// Original: `UefaSeeding::~UefaSeeding` (0x903570, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_uefa_seeding(this: usize) {
    let volunteers = read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS);
    if volunteers != 0 {
        exe::crt_free(volunteers);
    }
}

pub(crate) unsafe extern "thiscall" fn compare_drop_uefa_seeding(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_UEFA_SEEDING)(this)
}

/// The seeding table for a screen: `*table` = the seeding object (its 0x12-byte nation entries start at +0) and the
/// number of entries (`uefa_seeding::NATION_COUNT`, a signed byte, in al only) returned.
/// Original: `UefaSeeding::get_nation_table` (0x903590, uefa_seeding.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_get_nation_table(this: usize, table: *mut usize) -> i8 {
    *table = this;
    read_i8(this + uefa_seeding::NATION_COUNT)
}

/// Adds a club's id to the English Intertoto volunteers (`uefa_seeding::INTERTOTO_VOLUNTEERS`, up to 30 ids). Without a
/// list, the count (`uefa_seeding::INTERTOTO_VOLUNTEER_COUNT`) goes to 0 and the 0x78-byte list is allocated
/// (`exe::crt_malloc`; out of memory, the error box of uefa_seeding.cpp line 0xf9 and nothing more); then, below 30
/// (signed byte), the id goes to the next slot and the count goes up; a full list ignores the club.
///
/// Called by the Intertoto volunteer screen (the human manager of a Premier League club answering the request news).
/// Original: `UefaSeeding::add_intertoto_volunteer` (0x9037b0, uefa_seeding.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_add_intertoto_volunteer(this: usize, club: usize) {
    if read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS) == 0 {
        write_u8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, 0);
        let list = exe::crt_malloc(0x78);
        write_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS, list);
        if list == 0 {
            show_error_at(0xaa1a1c, 0xf9); // "...\comp\uefa_seeding.cpp"
            return;
        }
    }
    let count = read_i8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT);
    if count < 0x1e {
        covered!("cx15_11 intertoto volunteer added");
        write_u32(read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS) + 4 * count as usize, read_u32(club));
        write_i8(this + uefa_seeding::INTERTOTO_VOLUNTEER_COUNT, count.wrapping_add(1));
    }
}

/// Comparer for `uefa_seeding_get_nation_table`: both run, the out pointer and the count must be equal.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_get_nation_table(this: usize, table: *mut usize) -> i8 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, *mut usize) -> i8>(IDX_UEFA_SEEDING_GET_NATION_TABLE)(this, table);
    let mut t = 0usize;
    let n = uefa_seeding_get_nation_table(this, &mut t);
    SCOREBOARD.record(r == n && *table == t, || format!("uefa_seeding_get_nation_table({:#x}): original {:#x} {} rust {:#x} {}", this, *table, r, t, n));
    r
}

/// Comparer for `uefa_seeding_add_intertoto_volunteer`: with the list already made, side by side on the list field, the
/// count and the list; without it (the routine allocates), only the original.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_add_intertoto_volunteer(this: usize, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_UEFA_SEEDING_ADD_INTERTOTO_VOLUNTEER);
    let list = read_usize(this + uefa_seeding::INTERTOTO_VOLUNTEERS);
    if list == 0 {
        return o(this, club);
    }
    let reg = [(this + uefa_seeding::INTERTOTO_VOLUNTEERS, 5), (list, 0x78)];
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, club), || uefa_seeding_add_intertoto_volunteer(this, club));
    SCOREBOARD.record(same, || format!("uefa_seeding_add_intertoto_volunteer(club {:#x}): differences at {:x?}", club, memory_diff_addresses(&mo, &mr)));
}

/// Adds `points` (a signed byte) to the season points (`uefa_seeding_nation::SEASON_POINTS`, a word) of a nation's
/// seeding entry. The entry is found through the nation's national team (`exe::database_get_national_team`, cdecl):
/// its seeding rank (`club::EURO_SEEDING`, a signed byte, the position written by `roll_coefficients`) indexes the
/// 0x12-byte entries from `this`. Returns the address of the points word.
///
/// Called by the European cups for each club result (`exe::uefaseeding_add_nation_points` on `G_UEFA_SEEDING`).
/// Original: `UefaSeeding::add_nation_points` (0x9058b0, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_add_nation_points(this: usize, nation: usize, points: u32) -> usize {
    covered!("cx15_2 nation points");
    let team = Club(exe::database_get_national_team(nation));
    let at = seeding_nation_entry(this, team.euro_seeding() as i8 as i32) + uefa_seeding_nation::SEASON_POINTS;
    write_i16(at, read_i16(at).wrapping_add(points as u8 as i8 as i16));
    at
}

/// A nation's Champions League and UEFA Cup places: both 1 first (the UEFA Cup one written first), then every seeding
/// entry (the count, `uefa_seeding::NATION_COUNT`, a signed byte read again on each pass) whose nation (+4) is `nation`
/// overwrites them with its `uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES` and `uefa_seeding_nation::UEFA_CUP_PLACES`
/// (the last match wins; a nation outside the table keeps 1 and 1).
/// Original: `UefaSeeding::get_nation_places` (0x905c60, uefa_seeding.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_get_nation_places(this: usize, nation: usize, champions_league: *mut i8, uefa_cup: *mut i8) {
    *uefa_cup = 1;
    *champions_league = 1;
    let mut i = 0i32;
    while i < read_i8(this + uefa_seeding::NATION_COUNT) as i32 {
        let e = seeding_nation_entry(this, i);
        if read_usize(e + 4) == nation {
            covered!("cx15_2 nation places");
            *champions_league = read_i8(e + uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES);
            *uefa_cup = read_i8(e + uefa_seeding_nation::UEFA_CUP_PLACES);
        }
        i += 1;
    }
}

/// The European squad registration deadlines: on each of the three dates of `registration_deadline_step` the squad
/// manager (`G_SQUAD_MANAGER`) runs the registration of that step (`SQUAD_MANAGER::process_euro_registration`, which
/// picks the registered players of every club in the Champions League, the UEFA Cup and the Intertoto and sends the
/// human managers the registration news). Any other day, nothing. `this` is not read.
///
/// Called by the daily pass of the UEFA seeding (`update_season` with `diario`). SEH frame only for the three local
/// dates.
/// Original: `uefa_check_registration_deadlines` (0x9058e0, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn uefa_check_registration_deadlines(_this: usize) {
    if let Some(step) = registration_deadline_step() {
        covered!("cx15_2 registration deadline");
        let register: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_SQUAD_MANAGER_PROCESS_EURO_REGISTRATION);
        register(read_usize(G_SQUAD_MANAGER), step);
    }
}

/// Comparer for `uefa_seeding_add_nation_points`: side by side on the seeding table, and the returned address.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_add_nation_points(this: usize, nation: usize, points: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_UEFA_SEEDING_ADD_NATION_POINTS);
    let reg = [(this, uefa_seeding::NATION_COUNT)];
    let (a, b, same, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, nation, points), || uefa_seeding_add_nation_points(this, nation, points));
    SCOREBOARD.record(same && a == b, || format!("uefa_seeding_add_nation_points(nation {:#x}, {}): {:#x}/{:#x}, differences at {:x?}", nation, points as u8 as i8, a, b,
        memory_diff_addresses(&mo, &mr)));
    a
}

/// Comparer for `uefa_seeding_get_nation_places`: the original writes the caller's bytes, the copy two locals.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_get_nation_places(this: usize, nation: usize, champions_league: *mut i8, uefa_cup: *mut i8) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, *mut i8, *mut i8)>(IDX_UEFA_SEEDING_GET_NATION_PLACES)(this, nation, champions_league, uefa_cup);
    let (mut cl, mut uefa) = (0i8, 0i8);
    uefa_seeding_get_nation_places(this, nation, &mut cl, &mut uefa);
    SCOREBOARD.record(*champions_league == cl && *uefa_cup == uefa, || format!("uefa_seeding_get_nation_places(nation {:#x}): original {} {} rust {} {}", nation,
        *champions_league, *uefa_cup, cl, uefa));
}

/// Comparer for `uefa_check_registration_deadlines`: the registration sends news (it cannot run twice), so only the
/// original runs (the copy's rule is proved by the career mutations).
pub(crate) unsafe extern "thiscall" fn compare_uefa_check_registration_deadlines(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_UEFA_CHECK_REGISTRATION_DEADLINES)(this)
}

/// qsort order of the seeding nation entries (0x12 bytes) by the five-season coefficient (the float at +8), highest
/// first: -1 when `a`'s is greater, 0 when equal, otherwise 1 (also when either is not a number: the x87 compare is
/// unordered, as in the original).
/// Original: `uefa_compare_nations_by_coefficient` (0x905cb0, uefa_seeding.cpp, cdecl).
pub(crate) unsafe extern "C" fn uefa_compare_nations_by_coefficient(a: usize, b: usize) -> i32 {
    covered!("cx15_3 nations by coefficient");
    let (x, y) = (read_f32(a + 8), read_f32(b + 8)); // the coefficient total written by roll_coefficients
    if x > y {
        -1
    } else if !(x >= y) {
        1
    } else {
        0
    }
}

/// qsort and bsearch order of the 12-byte European club entries (`european_club_entry`): by nation id (+4, ascending,
/// the dword difference); in the same nation, 0 when either reputation band (+8) is 0xff (an entry used as a search key
/// for the nation only); otherwise by division reputation (+9, a signed word, highest first), then by last league
/// position (`european_club_entry::LAST_POSITION`, signed byte, lowest first), then by reputation band (+8, signed
/// byte, highest first).
/// Original: `uefa_compare_seed_clubs` (0x905ce0, uefa_seeding.cpp, cdecl).
pub(crate) unsafe extern "C" fn uefa_compare_seed_clubs(a: usize, b: usize) -> i32 {
    let nation = read_u32(a + 4).wrapping_sub(read_u32(b + 4)) as i32;
    if nation != 0 {
        return nation;
    }
    let (band_a, band_b) = (read_u8(a + 8), read_u8(b + 8)); // the club's reputation / 500
    if band_a == 0xff || band_b == 0xff {
        return 0;
    }
    let division = read_i16(b + 9) as i32 - read_i16(a + 9) as i32; // the reputation of the club's division
    if division != 0 {
        return division;
    }
    let position = read_i8(a + european_club_entry::LAST_POSITION) as i32 - read_i8(b + european_club_entry::LAST_POSITION) as i32;
    if position != 0 {
        return position;
    }
    covered!("cx15_3 seed clubs by reputation");
    band_b as i8 as i32 - band_a as i8 as i32
}

/// qsort order of the qualified clubs of the European qualifiers news (entries that start with the club pointer): by
/// the nation id of the clubs' nations (`club::NATION`, only when the nation records differ, ascending); then by the
/// reputation of the club's European competition (`club::CONTINENTAL_COMP_ID`, `competition_reputation`, highest first,
/// only when the ids differ); then by the entry round (`club::EURO_SEEDING`, signed byte, lowest first); then by name
/// (`FN_DATABASE_COMPARE_CLUBS_BY_NAME` with the two entries).
/// Original: `uefa_compare_qualified_clubs` (0x906410, uefa_seeding.cpp, cdecl).
pub(crate) unsafe extern "C" fn uefa_compare_qualified_clubs(a: usize, b: usize) -> i32 {
    let (ca, cb) = (Club(read_usize(a)), Club(read_usize(b)));
    let (na, nb) = (ca.nation(), cb.nation());
    if na != nb {
        return read_u32(na.addr()).wrapping_sub(read_u32(nb.addr())) as i32;
    }
    let (ka, kb) = (ca.continental_comp_id(), cb.continental_comp_id());
    if ka != kb {
        covered!("cx15_3 qualified clubs by competition");
        return competition_reputation(kb as i32) as i32 - competition_reputation(ka as i32) as i32;
    }
    let (ra, rb) = (ca.euro_seeding(), cb.euro_seeding());
    if ra != rb {
        return ra as i8 as i32 - rb as i8 as i32;
    }
    let by_name: unsafe extern "C" fn(usize, usize) -> i32 = core::mem::transmute(FN_DATABASE_COMPARE_CLUBS_BY_NAME);
    by_name(a, b)
}

/// Comparers of the three sort orders: both run on the same pair and the results must be equal.
pub(crate) unsafe extern "C" fn compare_uefa_compare_nations_by_coefficient(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_UEFA_COMPARE_NATIONS_BY_COEFFICIENT)(a, b);
    let n = uefa_compare_nations_by_coefficient(a, b);
    SCOREBOARD.record(r == n, || format!("uefa_compare_nations_by_coefficient({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

pub(crate) unsafe extern "C" fn compare_uefa_compare_seed_clubs(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_UEFA_COMPARE_SEED_CLUBS)(a, b);
    let n = uefa_compare_seed_clubs(a, b);
    SCOREBOARD.record(r == n, || format!("uefa_compare_seed_clubs({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

pub(crate) unsafe extern "C" fn compare_uefa_compare_qualified_clubs(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_UEFA_COMPARE_QUALIFIED_CLUBS)(a, b);
    let n = uefa_compare_qualified_clubs(a, b);
    SCOREBOARD.record(r == n, || format!("uefa_compare_qualified_clubs({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

/// Posts the European qualifiers news (0x2f): one news item, built once (the season year in `QUALIFIERS_YEAR_SLOT`),
/// sent nation by nation to the managers of that nation's clubs. The clubs with a European place
/// (`european_qualified_clubs`) are sorted by `uefa_compare_qualified_clubs` (`exe::crt_qsort`, 4-byte entries); on each
/// new nation the previous one's lists are closed and sent (`send_nation_qualifiers`), the counters go back to the
/// first slots and the nation id goes into `QUALIFIERS_NATION_SLOT`; each club's id goes to the next slot of the list of
/// its competition (the Champions League, the UEFA Cup and the Intertoto keys; a club of another competition is not
/// listed). The last nation is sent at the end. The same item is reused, so a nation's slots beyond its −1 keep the
/// previous nation's clubs (never read). The club list is a 600-entry stack array in the original, without a bound.
/// `this` is not read.
///
/// SEH frame only for the local news item. Called by `update_season` when the seeding is redone.
/// Original: `uefa_post_qualifiers_news` (0x905f00, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn uefa_post_qualifiers_news(_this: usize) {
    let mut clubs = european_qualified_clubs();
    exe::crt_qsort(clubs.as_mut_ptr() as usize, clubs.len() as i16 as i32 as u32, 4, 0x906410); // uefa_compare_qualified_clubs
    let mut n = [0u8; 0xe0];
    let news = n.as_mut_ptr() as usize;
    exe::new_newsitem(news, 0x2f, 0);
    exe::newsitem_set_slot(news, QUALIFIERS_YEAR_SLOT, read_u16(G_CURRENT_DATE_YEAR) as u32);
    let keys = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_INTER_TOTO_CUP];
    let mut next = QUALIFIERS_LIST_SLOTS;
    let mut nation = 0usize;
    for &c in clubs.iter() {
        let c = Club(c);
        if c.nation().addr() != nation {
            if nation != 0 {
                covered!("cx15_8 qualifiers of a nation sent");
                send_nation_qualifiers(news, nation, next);
                next = QUALIFIERS_LIST_SLOTS;
            }
            nation = c.nation().addr();
            exe::newsitem_set_slot(news, QUALIFIERS_NATION_SLOT, read_u32(nation));
        }
        if let Some(k) = keys.iter().position(|&key| c.continental_comp_id() == read_u32(key)) {
            exe::newsitem_set_slot(news, next[k], read_u32(c.addr()));
            next[k] = next[k].wrapping_add(1);
        }
    }
    if nation != 0 {
        send_nation_qualifiers(news, nation, next);
    }
}

/// Comparer for `uefa_post_qualifiers_news`: it sends news (it cannot run twice), so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_uefa_post_qualifiers_news(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_UEFA_POST_QUALIFIERS_NEWS)(this)
}

/// Builds the UEFA seeding object, for a new game or from UefaSeeding.tmp.
///
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x9033a2 and 0x9033e4).
/// - `intertoto_volunteers()` 0, `intertoto_volunteer_count()` 0 and the 50 national cup finals (`cup_finals_addr()`,
/// 600 bytes) all −1.
/// - When `uefa_seeding_load_from_temp_file` reads the temporary file, nothing else.
/// - Otherwise `season_year()` 0 and the nation table rebuilt: each nation of `G_NATION_TABLE` (in table order) whose
/// continent is Europe (`KEY_CONTINENT_EUROPE`) gets the next entry (`seeding_nation_entry`): its id, the nation, the
/// coefficient 0, the Champions League, UEFA Cup and Intertoto places 0, the season points 0 and the clubs in the cups
/// 0; `nation_count()` counts them.
///
/// Returns this.
///
/// Defect of the original: the table has room for 60 entries (up to `uefa_seeding::NATION_COUNT`) and the count is
/// a signed byte, with no bound: a database with more European nations writes over the count and what follows.
/// Original: `UefaSeeding::UefaSeeding` (0x903360, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_uefa_seeding(this: usize) -> usize {
    let seeding = UefaSeeding(this);
    find_game_cd(0x9033a2, 0x9033e4);
    seeding.set_intertoto_volunteers(0);
    seeding.set_intertoto_volunteer_count(0);
    for k in 0..0x96 {
        write_i32(seeding.cup_finals_addr() + 4 * k, -1);
    }
    if uefa_seeding_load_from_temp_file(this) != 0 {
        covered!("sbI_1 seeding from the temporary file");
        return this;
    }
    covered!("sbI_1 new seeding table");
    seeding.set_season_year(0);
    seeding.set_nation_count(0);
    for nation in european_nations().into_iter().take(60) { // fix (DEFEITOS_DO_ORIGINAL 0x903360): the table has 60 places
        let e = seeding_nation_entry(this, seeding.nation_count() as i32);
        write_u32(e, read_u32(nation.addr())); // +0: the nation id
        write_usize(e + 4, nation.addr()); // +4: the nation
        write_u32(e + 8, 0); // +8: the coefficient (float)
        write_u8(e + uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES, 0);
        write_u8(e + uefa_seeding_nation::UEFA_CUP_PLACES, 0);
        write_u8(e + uefa_seeding_nation::INTERTOTO_PLACES, 0);
        write_i16(e + uefa_seeding_nation::SEASON_POINTS, 0);
        write_u8(e + uefa_seeding_nation::CLUBS_IN_CUPS, 0);
        seeding.set_nation_count(seeding.nation_count().wrapping_add(1)); // sbI_1: one more European nation
    }
    this
}

/// Comparer for `new_uefa_seeding`: only the original runs (it waits for the CD and reads the temporary file). The 50
/// cup finals must be empty when the table is new (`season_year()` 0, which the saved games never have) and the nation
/// table must hold the European nations in order, with everything else 0.
pub(crate) unsafe extern "thiscall" fn compare_new_uefa_seeding(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_UEFA_SEEDING)(this);
    let seeding = UefaSeeding(this);
    if seeding.season_year() != 0 {
        SCOREBOARD.record(r == this, || format!("new_uefa_seeding (from the file): returned {:#x}, this {:#x}", r, this));
        return r;
    }
    let plan = european_nations();
    let finals_empty = (0..0x96).all(|k| read_i32(seeding.cup_finals_addr() + 4 * k) == -1);
    let wrong = (0..plan.len()).find(|&k| {
        let e = seeding_nation_entry(this, k as i32);
        read_u32(e) != read_u32(plan[k].addr()) || read_usize(e + 4) != plan[k].addr()
            || core::slice::from_raw_parts((e + 8) as *const u8, 10).iter().any(|&b| b != 0)
    });
    SCOREBOARD.record(r == this && finals_empty && seeding.nation_count() as usize == plan.len() && wrong.is_none()
        && seeding.intertoto_volunteers() == 0 && seeding.intertoto_volunteer_count() == 0,
        || format!("new_uefa_seeding: {} nations (plan {}), cup finals empty {}, first wrong entry {:?}, volunteers {:#x}/{}",
            seeding.nation_count(), plan.len(), finals_empty, wrong, seeding.intertoto_volunteers(), seeding.intertoto_volunteer_count()));
    r
}

/// Puts the clubs listed in euro.cfg at the front of their nation's block in the European clubs table.
///
/// - `table` holds `count` (short) 12-byte entries (`european_club_entry`: +0 the club, +4 the nation id), sorted by
/// nation. CM3_DATA\euro.cfg ("r") is read line by line (`exe::utils_read_config_line` into the text buffer 0xde1f64);
/// without the file, nothing.
/// - A header "*<nation>": the first seeding entry (`seeding_nation_entry`, up to `nation_count()`) whose nation's
/// English name is in the line (`exe::crt_strstr`). None, or a null nation: the next line is read and taken as a header.
/// - The nation's first entry in the table: `exe::crt_bsearch` with the key (nation id at +4, 0xff at +8) and the game's
/// comparer 0x905ce0, then back while the entry before has the same nation id. Not found: the next line is read and
/// taken as a header.
/// - Each following line up to the next header: from the cursor (the nation's first entry at the start), the first
/// entry of the nation (the scan stops at an entry of another nation, `club::NATION`) whose club's English name is in
/// the line is swapped with the cursor's entry and the cursor moves on one.
/// - The file is closed when the lines end.
///
/// Repaired: a line that is not a header where a header is expected (the first line, or the line after a header whose nation
/// is not found) makes the original spin forever on that line: it is passed over. Defect of the original: the table's last
/// entry is never looked at.
/// Original: `UefaSeeding::apply_euro_cfg_order` (0x9059e0, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn apply_euro_cfg_order(this: usize, table: usize, count: u32) {
    let seeding = UefaSeeding(this);
    let n = count as i16 as i32;
    let last = (table as isize + (n as isize - 1) * 12) as usize;
    let f = exe::crt_fopen(exe::utils_build_file_path(0x9b5348, 0xaa1a64), 0x9899fc); // "CM3_DATA", "euro.cfg", "r"
    if f == 0 {
        return;
    }
    let line = 0xde1f64usize; // the shared text buffer
    let read = || exe::utils_read_config_line(f, line as *mut u8) != 0;
    if !read() {
        exe::crt_fclose(f);
        return;
    }
    'header: loop {
        if read_u8(line) != b'*' {
            fixed!("0x9059e0", "a line of euro.cfg under a nation this database does not have is passed over (the original tests it forever)");
            if !read() {
                break;
            }
            continue 'header;
        }
        let mut found = 0usize;
        let mut k = 0i8;
        while k < seeding.nation_count() {
            let e = seeding_nation_entry(this, k as i32);
            if exe::crt_strstr(line, english_nation_name(read_usize(e + 4))) != 0 {
                found = e;
                break;
            }
            k += 1;
        }
        let nation = if found != 0 { read_usize(found + 4) } else { 0 };
        let mut first = 0usize;
        if nation != 0 {
            let mut key = [0u8; 12];
            key[4..8].copy_from_slice(&read_u32(nation).to_le_bytes()); // the nation id
            key[8] = 0xff;
            first = exe::crt_bsearch(key.as_ptr() as usize, table, n as u32, 12, 0x905ce0usize);
        }
        if first == 0 {
            if !read() {
                break;
            }
            continue 'header;
        }
        covered!("sbI_1 euro.cfg nation");
        let id = read_u32(nation);
        while first > table && read_u32(first - 12 + 4) == id {
            first -= 12;
        }
        let mut cursor = first;
        loop {
            if !read() {
                break 'header;
            }
            if read_u8(line) == b'*' {
                continue 'header;
            }
            let mut q = cursor;
            while q < last {
                if exe::crt_strstr(line, exe::club_get_english_name(read_usize(q))) != 0 {
                    covered!("sbI_1 euro.cfg club moved up");
                    for b in 0..12 {
                        let (x, y) = (read_u8(cursor + b), read_u8(q + b));
                        write_u8(cursor + b, y); // sbI_1: the listed club to the cursor
                        write_u8(q + b, x);
                    }
                    cursor += 12;
                    break;
                }
                q += 12;
                if Club(read_usize(q)).nation().addr() != nation {
                    break;
                }
            }
        }
    }
    exe::crt_fclose(f);
}

/// Comparer for `apply_euro_cfg_order`: both run side by side on the table (they read the same file).
pub(crate) unsafe extern "thiscall" fn compare_apply_euro_cfg_order(this: usize, table: usize, count: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_APPLY_EURO_CFG_ORDER);
    let n = (count as i16 as i32).max(0) as usize;
    let regions = [(table, n * 12)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, table, count), || apply_euro_cfg_order(this, table, count));
    SCOREBOARD.record(equal, || format!("apply_euro_cfg_order({} entries) original={:x?} rust={:x?}", n, mo, mr));
}

/// Checks euro.cfg against the database ("-verifyeurocfg" on the command line, at game creation): for each "*<nation>"
/// header whose nation is not found, the "Error" box "Euro config, nation %s not found" (formatted into 0xde1f64); for
/// the club lines, the box "Euro config, club %s not found" only when there are no clubs (`scan_euro_cfg`).
///
/// Defects of the original: see `scan_euro_cfg` (it spins forever on a line that is not a header where one is expected,
/// and never reports an unknown club).
/// Original: `validate_euro_cfg` (0x905d40, uefa_seeding.cpp [inference: between the UefaSeeding routines], cdecl).
pub(crate) unsafe extern "C" fn validate_euro_cfg() {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let ends = scan_euro_cfg(&mut |text, line| {
        format(0xde1f64, text, line);
        exe::gui_show_message_box(0x9870e0, 0xde1f64usize, 0); // "Error"
    });
    if !ends {
        covered!("sbI_1 euro.cfg check stuck");
        loop {
            core::hint::spin_loop(); // the original tests the same line forever
        }
    }
}

/// Comparer for `validate_euro_cfg`: only the original runs (it shows the boxes). Each box formats its text into the
/// text buffer 0xde1f64 first, so its first byte is cleared before and, afterwards, the buffer must still be empty when
/// the copy (without boxes) finds nothing, or hold the copy's last text.
pub(crate) unsafe extern "C" fn compare_validate_euro_cfg() {
    let first = read_u8(0xde1f64);
    write_u8(0xde1f64, 0);
    original_fn::<unsafe extern "C" fn()>(IDX_VALIDATE_EURO_CFG)();
    let shown = c_string_bytes(0xde1f64);
    if shown.is_empty() {
        write_u8(0xde1f64, first);
    }
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let mut last = Vec::new();
    let mut boxes = 0;
    let ends = scan_euro_cfg(&mut |text, line| {
        let mut b = [0u8; 0x900];
        format(b.as_mut_ptr() as usize, text, line);
        last = c_string_bytes(b.as_ptr() as usize);
        boxes += 1;
    });
    SCOREBOARD.record(ends && shown == last, || format!("validate_euro_cfg: original's last box {:?}, the copy's {} boxes, last {:?}, ends {}",
        String::from_utf8_lossy(&shown), boxes, String::from_utf8_lossy(&last), ends));
}

/// The European registration step of today, if any: 1 on 4 July, 2 on 1 August, 3 on 2 January except in 2001. Each
/// date is built with `make_date_dword` (Date::Date) in the game's year (`G_CURRENT_DATE_YEAR`) with the weekday the
/// original passes (4, 4 and 1), all three before any test, and compared with today (`G_CURRENT_DATE`) by year and day.
pub(crate) unsafe fn registration_deadline_step() -> Option<u32> {
    let year = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let qualifying = make_date_dword(4, 7, year, 4);
    let group_stage = make_date_dword(1, 8, year, 4);
    let knockout = make_date_dword(2, 1, year, 1);
    if is_date_today(qualifying, G_CURRENT_DATE) {
        Some(1)
    } else if is_date_today(group_stage, G_CURRENT_DATE) {
        Some(2)
    } else if is_date_today(knockout, G_CURRENT_DATE) && read_i16(G_CURRENT_DATE_YEAR) != 0x7d1 {
        Some(3)
    } else {
        None
    }
}

/// The clubs with a European place: every club of the club table except the last 2 × nation count records (the
/// national teams), with a nation, a European competition (`club::CONTINENTAL_COMP_ID` not −1), the nation selected for
/// the game (`league_selected()` not 0) and in Europe (`continent()` with the id of `KEY_CONTINENT_EUROPE`), in table
/// order (the count is a 16-bit word, as in the original).
pub(crate) unsafe fn european_qualified_clubs() -> Vec<usize> {
    let mut list = Vec::new();
    let count = read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT);
    let europe = read_u32(KEY_CONTINENT_EUROPE);
    for i in 0..count.max(0) {
        let c = club_at(i as isize);
        let nation = c.nation();
        if nation.is_null() || c.continental_comp_id() == u32::MAX || nation.league_selected() == 0 {
            continue;
        }
        let continent = nation.continent();
        if continent != 0 && read_u32(continent) == europe {
            list.push(c.addr());
        }
    }
    list
}

/// Ends a nation's three lists with −1 (at the next free slot of each) and sends the news to the managers of the
/// nation's clubs (`exe::news_send_to_nation_club_managers`, ecx = [`G_NEWS`]; push nation; push news -> thiscall, ret 8).
pub(crate) unsafe fn send_nation_qualifiers(news: usize, nation: usize, next: [i8; 3]) {
    for slot in next {
        exe::newsitem_set_slot(news, slot, u32::MAX);
    }
    exe::news_send_to_nation_club_managers(read_usize(G_NEWS), news, nation);
}

/// The nations of `G_NATION_TABLE` whose continent is Europe (`KEY_CONTINENT_EUROPE`), in table order.
pub(crate) unsafe fn european_nations() -> Vec<Nation> {
    (0..read_i32(G_NATION_COUNT).max(0) as usize)
        .map(|i| Nation(read_usize(G_NATION_TABLE) + i * nation::SIZE))
        .filter(|n| n.continent() != 0 && read_u32(n.continent()) == read_u32(KEY_CONTINENT_EUROPE))
        .collect()
}

/// The English name of a nation (`nation_get_english_name`).
pub(crate) unsafe fn english_nation_name(nation: usize) -> usize {
    let name: unsafe extern "C" fn(usize) -> usize = core::mem::transmute(FN_NATION_GET_ENGLISH_NAME_SBI);
    name(nation)
}

/// Walks euro.cfg as `validate_euro_cfg` does and calls `report` with the format and the line of each box it shows;
/// returns false where the original spins forever. The line buffer is local.
///
/// - CM3_DATA\euro.cfg ("r"; none: nothing), line by line (`exe::utils_read_config_line`).
/// - A header "*<nation>": the first nation of `G_NATION_TABLE` whose English name is in the line (`exe::crt_strstr`);
/// none: the box "Euro config, nation %s not found" (0xaa1a90) and the next line is taken as a header.
/// - The lines up to the next header: the first club of `G_CLUB_TABLE` whose English name is in the line; the box
/// "Euro config, club %s not found" (0xaa1a70) only with no clubs at all.
///
/// Defects of the original: a line that is not a header where a header is expected (the first one, or the line after
/// a nation not found) makes it spin forever on that line; a club not found shows no box (the pointer it tests is
/// the club count × the record size, not 0).
pub(crate) unsafe fn scan_euro_cfg(report: &mut dyn FnMut(usize, usize)) -> bool {
    let f = exe::crt_fopen(exe::utils_build_file_path(0x9b5348, 0xaa1a64), 0x9899fc); // "CM3_DATA", "euro.cfg", "r"
    if f == 0 {
        return true;
    }
    // simplification: a bigger line buffer; the original's 200 bytes would overflow its frame with a longer line
    let mut buffer = [0u8; 0x800];
    let line = buffer.as_mut_ptr() as usize;
    let read = || exe::utils_read_config_line(f, line as *mut u8) != 0;
    let mut more = read();
    let mut ends = true;
    'header: while more {
        if read_u8(line) != b'*' {
            ends = false;
            break;
        }
        let nation = (0..read_i32(G_NATION_COUNT).max(0) as usize)
            .map(|i| read_usize(G_NATION_TABLE) + i * nation::SIZE)
            .find(|&p| exe::crt_strstr(line, english_nation_name(p)) != 0)
            .unwrap_or(0);
        if nation == 0 {
            covered!("sbI_1 euro.cfg unknown nation");
            report(0xaa1a90, line); // "Euro config, nation %s not found"
            more = read();
            continue;
        }
        loop {
            if !read() {
                break 'header;
            }
            if read_u8(line) == b'*' {
                continue 'header;
            }
            let clubs = read_i32(G_CLUB_COUNT);
            let known = (0..clubs.max(0) as isize).any(|i| exe::crt_strstr(line, exe::club_get_english_name(club_at(i))) != 0);
            if !known && clubs <= 0 {
                report(0xaa1a70, line); // "Euro config, club %s not found"
            }
        }
    }
    exe::crt_fclose(f);
    ends
}

/// `SQUAD_MANAGER::process_euro_registration` (thiscall(step), ret 4; already Rust, called through the exe).
pub(crate) const FN_SQUAD_MANAGER_PROCESS_EURO_REGISTRATION: usize = 0x85a9b0;

/// The database's order of two clubs by name (qsort comparer over club pointers, cdecl(a, b)).
pub(crate) const FN_DATABASE_COMPARE_CLUBS_BY_NAME: usize = 0x540080;

/// Slot of the nation id in the European qualifiers news.
pub(crate) const QUALIFIERS_NATION_SLOT: i8 = 0x1f;

pub(crate) const FN_NATION_GET_ENGLISH_NAME_SBI: usize = 0x5453f0; // nation_get_english_name cdecl(nation) -> text

/// Writes the text of the European qualifiers news (0x2f) into Text `text`. `this` is not read.
///
/// The headline (`body` 0): "<year>/<year + 1 mod 100> European qualifiers decided" (0xaa1b50, the year slot as an
/// unsigned word). The body: "The following teams have qualified for European competitions next season." (0xaa1b04);
/// then for each competition (the Champions League, the UEFA Cup and the Intertoto keys, from their first slot
/// `QUALIFIERS_LIST_SLOTS`) with a first club (slot not −1): "<competition>: " (0xaa1ae4, the competition's short name
/// and gender, link 0x7d0) and up to ten clubs, each "<club>, " (0xaa1ab4) or, when the next slot is −1, "<club>.\n"
/// (0xaa1acc), with the club link (0x7d5). Each line goes to the global text buffer 0xde1f64 (`FN_LANGLIB_SPRINTF`,
/// cdecl, the gender twice first), the heading by `exe::text_set_string`, the rest by `exe::text_append_string`.
///
/// Called by the news text dispatcher (`NewsItem::write_text`, type 0x2f).
/// Original: `uefa_write_qualifiers_news_text` (0x906130, uefa_seeding.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn uefa_write_qualifiers_news_text(_this: usize, news: usize, body: u32, text: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if body == 0 {
        let year = exe::newsitem_get_slot(news, QUALIFIERS_YEAR_SLOT as u32) & 0xffff;
        lang_sprintf(0xde1f64, 0xaa1b50, year, (year as i32 + 1) % 100);
        exe::text_set_string(text, 0xde1f64 as *const u8);
        return;
    }
    let keys = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_INTER_TOTO_CUP].map(|k| read_u32(k));
    lang_sprintf(0xde1f64, 0xaa1b04);
    exe::text_set_string(text, 0xde1f64 as *const u8);
    for (id, first) in keys.into_iter().zip(QUALIFIERS_LIST_SLOTS) {
        let slot = |k: i8| exe::newsitem_get_slot(news, k as u8 as u32);
        if slot(first) == u32::MAX {
            continue;
        }
        let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b)));
        let g = comp.short_gender_name() as i8 as i32;
        lang_sprintf(0xde1f64, 0xaa1ae4, g, g, comp.short_name_addr());
        exe::text_append_string(text, 0xde1f64);
        exe::text_add_link(text, comp.short_name_addr() as *const u8, 0x7d0, comp);
        let mut k = first;
        while (k as i32) < first as i32 + 10 {
            if slot(k) == u32::MAX {
                break;
            }
            let last = slot(k.wrapping_add(1)) == u32::MAX;
            let c = club_at(slot(k) as i32 as isize);
            let cg = c.short_gender_name() as i8 as i32;
            let name = c.addr() + club::SHORT_NAME;
            if last {
                covered!("cx15_8 last qualified club");
            }
            lang_sprintf(0xde1f64, if last { 0xaa1acc } else { 0xaa1ab4 }, cg, cg, name);
            exe::text_append_string(text, 0xde1f64);
            exe::text_add_link(text, name as *const u8, 0x7d5, c);
            k = k.wrapping_add(1);
        }
    }
}

/// Comparer for `uefa_write_qualifiers_news_text`: side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_uefa_write_qualifiers_news_text(this: usize, news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_UEFA_WRITE_QUALIFIERS_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, body, text), |t| uefa_write_qualifiers_news_text(this, news, body, t),
        || format!("uefa_write_qualifiers_news_text(news {:#x}, body {})", news, body));
}

/// The first slot of each list in the European qualifiers news 0x2f: the Champions League from 0, the UEFA Cup from 10
/// and the Intertoto from 20 (each list ends with −1).
pub(crate) const QUALIFIERS_LIST_SLOTS: [i8; 3] = [0, 10, 20];

/// Slot of the season year in the European qualifiers news.
pub(crate) const QUALIFIERS_YEAR_SLOT: i8 = 0x1e;
