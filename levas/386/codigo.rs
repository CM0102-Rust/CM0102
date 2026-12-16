// ---------- rx10_11: the Club World Championship constructor, season turnover and next stage (world_club_champ.cpp) ----------

/// The Club World Championship's vtable.
pub(crate) const WORLD_CLUB_CHAMP_VTABLE: usize = 0x97119c;

/// The first edition year of the Club World Championship from `year` on: the first odd year that is 2003 or later
/// (signed words).
pub(crate) fn world_club_champ_first_year(mut year: i16) -> i16 {
    while year % 2 == 0 || year < 0x7d3 {
        year = year.wrapping_add(1);
    }
    year
}

/// Rule: the FIFA Club World Championship is played every two years, the first edition in the first odd year from 2003
/// on; it has three stages (two group rounds and the knockout), international club sides, no division above or below,
/// importance 15 and no discipline rule of its own (−1).
///
/// League::League (`exe::new_league`), the vtable 0x97119c, the year (word) and the competition record,
/// `league::CLUB_SIDES` = 2, `league::UPPER_DIVISION_ID` = `league::LOWER_DIVISION_ID` = −1; the year moved up to
/// `world_club_champ_first_year`; `league::DISCIPLINE_RULE` = 0xff and `league::IMPORTANCE` = 15; the saved state
/// (`exe::league_load_from_temp_file`(this, 1)) ends it. Otherwise the dword at `league::ACTIVE` = 0, the main stage
/// index, `league::CURRENT_STAGE` = −1, `league::STAGE_COUNT` = 3 and the stage vector (`exe::crt_malloc`(0xc),
/// unchecked); the statistics (`exe::crt_operator_new`(0x5ce), `exe::new_comp_stats`; none: the world_club_champ.cpp box
/// at line 0x54 and the constructor returns) and the rules (WorldClubChamp::set_up_rules 0x929bb0, called directly,
/// its result not read). The SEH frame only covers the new. Returns this.
/// Original: `WorldClubChamp::WorldClubChamp` (0x929140, world_club_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_world_club_champ(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this, WORLD_CLUB_CHAMP_VTABLE);
    l.set_year(year as u16 as i16);
    write_usize(this + league::COMPETITION, record);
    write_u8(this + league::CLUB_SIDES, 2);
    write_i32(this + league::UPPER_DIVISION_ID, -1);
    write_i32(this + league::LOWER_DIVISION_ID, -1);
    l.set_year(world_club_champ_first_year(l.year())); // rx10_11: the first odd year from 2003
    l.set_discipline_rule(0xff);
    write_u8(this + league::IMPORTANCE, 0xf);
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this;
    }
    covered!("rx10_11 new club world championship");
    write_u32(this + league::ACTIVE, 0); // the original writes a dword over ACTIVE and the next three bytes
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(3);
    l.set_stages(exe::crt_malloc(0xc));
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, l) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(0xad5764, 0x54);
        return this;
    }
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(0x929bb0usize); // WorldClubChamp::set_up_rules
    set_up_rules(this);
    this
}

/// Comparer for `construct_world_club_champ`: only the original (it allocates and loads), then the plan: the vtable,
/// the record, the first odd year from 2003, the discipline rule 0xff and importance 15; when built, the 3 stages and
/// the statistics.
pub(crate) unsafe extern "thiscall" fn compare_construct_world_club_champ(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_WORLD_CLUB_CHAMP);
    let l = League(this);
    let loaded = league_will_load_saved_state(record);
    let r = o(this, year, record);
    let mut ok = r == this && read_usize(this) == WORLD_CLUB_CHAMP_VTABLE && l.competition().addr() == record && l.discipline_rule() == 0xff
        && read_u8(this + league::IMPORTANCE) == 0xf;
    if !loaded {
        ok = ok && l.year() == world_club_champ_first_year(year as u16 as i16) && (l.comp_stats() == 0 || (l.stage_count() == 3 && l.stages() != 0));
    }
    SCOREBOARD.record(ok, || format!("construct_world_club_champ({:#x}, {}): year {}, vtable {:#x}, stages {}", this, year as u16 as i16, l.year(), read_usize(this), l.stage_count()));
    r
}

/// Rule: when the Club World Championship ends, the table and stages are undone, the season goes to the statistics
/// history, the year goes up 2, new hosts are drawn (for it and the Confederations Cup) and the rules are set up
/// again.
///
/// `WorldClubChamp::start_new_season()` (virtual +8), the Oceania Club Championship's mould with its own order:
/// `league::SEASON_CLOSED` = 0, the table freed (`exe::league_free_table`(this, 0)), `league::ROUND_DATES` freed and
/// zeroed, the season archived (`exe::comp_stats_archive_season_and_reset`(stats, 1)), the stages 0..=current (signed,
/// read again on each pass) destroyed (virtual 0 with 1), the year up 2, `league::CURRENT_STAGE` = −1, the hosts
/// redrawn (HostCountry::redraw_world_club_and_confed_hosts 0x5fab70 on [`G_HOST_COUNTRY`], thiscall, ret 0), the dword
/// at `league::ACTIVE` = 0 and the rules (virtual `comp_vtable::SET_UP_RULES`, no box), whose eax it returns.
/// Original: `WorldClubChamp::start_new_season` (0x929d40, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_start_new_season(this: usize) -> u32 {
    let l = League(this);
    l.set_season_closed(0);
    exe::league_free_table(l, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    let mut i = 0i32;
    while (l.current_stage() as i32) >= 0 && i <= l.current_stage() as i32 {
        let f = read_usize(l.stages() + i as usize * 4);
        if f != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(f, 1);
        }
        i += 1;
    }
    covered!("rx10_11 club world championship turnover");
    l.set_year(l.year().wrapping_add(2)); // rx10_11: every two years
    l.set_current_stage(usize::MAX);
    let redraw: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x5fab70usize); // HostCountry::redraw_world_club_and_confed_hosts
    redraw(read_usize(G_HOST_COUNTRY));
    write_u32(this + league::ACTIVE, 0);
    bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_UP_RULES)
}

/// Comparer for `world_club_champ_start_new_season`: only the original (it frees, draws hosts and rebuilds); the year
/// must go up 2 and the season be open.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_START_NEW_SEASON);
    let l = League(this);
    let year = l.year();
    let r = o(this);
    let ok = l.year() == year.wrapping_add(2) && l.season_closed() == 0 && l.current_stage() as i32 == -1;
    SCOREBOARD.record(ok, || format!("world_club_champ_start_new_season({:#x}): year {} -> {}", this, year, l.year()));
    r
}

/// Rule: the Club World Championship moves on one stage when the current one ends; on reaching stage 2 (after the two
/// group rounds) it builds the knockout; going past the last stage is an error.
///
/// `WorldClubChamp::advance_stage()`: `league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1: the world_club_champ.cpp
/// box at line 0x2df and nothing else; otherwise the stage up one and, at 2, WorldClubChamp::create_knockout_stage
/// (0x92a140, thiscall, ret 0, called directly).
/// Original: `WorldClubChamp::advance_stage` (0x929dd0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_advance_stage(this: usize) {
    let l = League(this);
    let f = l.current_stage() as i32;
    if f >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0xad5764, 0x2df);
    }
    let f = f + 1;
    l.set_current_stage(f as usize);
    if f == 2 {
        covered!("rx10_11 club world championship knockout");
        let knockout: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x92a140usize); // WorldClubChamp::create_knockout_stage
        knockout(this);
    }
}

/// Comparer for `world_club_champ_advance_stage`: only the original (the knockout allocates and draws), with the plan
/// (`compare_state_league_advance_stage`: the stage up one, or unchanged at the last).
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WORLD_CLUB_CHAMP_ADVANCE_STAGE);
    compare_state_league_advance_stage("world_club_champ_advance_stage", League(this), || o(this))
}

// ---------- cx07_8: the draw of the Olympic football finalists (olympics.cpp) ----------

/// The 16 finalists of the 2000 Olympic football, in list order (the globals of the nations' ids; the list is then
/// cut into the four groups in order).
const OLYMPICS_2000_NATIONS: [usize; 16] = [
    KEY_NATION_AUSTRALIA, KEY_NATION_ITALY, KEY_NATION_NIGERIA, KEY_NATION_HONDURAS,
    KEY_NATION_UNITED_STATES, KEY_NATION_CZECH_REPUBLIC, KEY_NATION_CAMEROON, KEY_NATION_KUWAIT,
    KEY_NATION_SOUTH_AFRICA, KEY_NATION_JAPAN, KEY_NATION_BRAZIL, KEY_NATION_SLOVAKIA,
    KEY_NATION_CHILE, KEY_NATION_MOROCCO, KEY_NATION_SOUTH_KOREA, KEY_NATION_SPAIN,
];

/// The nations that never enter the Olympic football: the four British associations and Northern Ireland, Norway and
/// Sweden (the nations of region 6 are left out too).
const OLYMPICS_EXCLUDED_NATIONS: [usize; 7] = [
    KEY_NATION_SCOTLAND, KEY_NATION_ENGLAND, KEY_NATION_WALES, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_NORTHERN_IRELAND,
    KEY_NATION_NORWAY, KEY_NATION_SWEDEN,
];

/// The continental quotas, in the order they are filled: each continent takes the best-ranked nations of the pool
/// until the list reaches its mark (Europe 5, Africa 3, North America 2, South America 2, Asia 3, Oceania 1).
const OLYMPICS_QUOTAS: [(usize, i16); 6] = [
    (KEY_CONTINENT_EUROPE, 5), (KEY_CONTINENT_AFRICA, 8), (KEY_CONTINENT_NORTH_AMERICA, 0xa),
    (KEY_CONTINENT_SOUTH_AMERICA, 0xc), (KEY_CONTINENT_ASIA, 0xf), (KEY_CONTINENT_OCEANIA, 0x10),
]; // cx07_8: the continental quotas

/// The seeding of the 16 into the four groups: group slot k takes entry `OLYMPICS_GROUP_SEEDING[k]` of the
/// continental list.
const OLYMPICS_GROUP_SEEDING: [usize; 16] = [0, 5, 9, 13, 1, 6, 10, 14, 2, 7, 11, 15, 3, 8, 12, 4];

/// The under-21 national team of the nation with the id held by the global `key` (`exe::database_get_national_u21_team`
/// on [`G_NATION_TABLE`] + `nation::SIZE` × id, cdecl).
unsafe fn u21_team_of_key(key: usize) -> usize {
    exe::database_get_national_u21_team(read_usize(G_NATION_TABLE).wrapping_add(read_usize(key).wrapping_mul(nation::SIZE)))
}

/// Whether the club `club` belongs to the continent whose id is held by the global `key` (its nation +0x53 and the
/// nation's continent, both checked).
unsafe fn olympic_team_of_continent(club: usize, key: usize) -> bool {
    let nation = read_usize(club + club::NATION);
    if nation == 0 {
        return false;
    }
    let continent = read_usize(nation + nation::CONTINENT);
    continent != 0 && read_usize(continent) == read_usize(key)
}

/// Rule: the Olympic football has 16 under-21 national teams. In 2000 a fixed list (the Sydney finalists). In other
/// years the hosts first, then every nation except the British associations, Norway, Sweden and the nations of region 6,
/// ranked by reputation after the first host; the list takes 5 from Europe, 3 from Africa, 2 from North America, 2 from
/// South America, 3 from Asia and 1 from Oceania, in that order, and is cut into four groups (slots 0, 5, 9, 13 to group
/// A; 1, 6, 10, 14 to B; 2, 7, 11, 15 to C; 3, 8, 12, 4 to D).
///
/// `OLYMPICS_DRAWN_COUNT` = 16. In 2000 (`.year()` 0x7d0): the list `OLYMPICS_DRAWN_CLUBS` (`exe::crt_malloc`(0x40);
/// out of memory, the box at line 0x337 and 0) with `OLYMPICS_2000_NATIONS` and returns 1.
///
/// Otherwise a pool of [`G_NATION_COUNT`] pointers (`exe::crt_malloc`; out of memory: the box at line 0x356 and 0). The
/// hosts of the year (`exe::hostcountry_find_hosts` on [`G_HOST_COUNTRY`] with
/// [`KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES`]: push 1; push &second; push &first; push year; push
/// competition -> thiscall, ret 0x14; returns how many, a signed byte) enter the pool first; then every nation in table
/// order not excluded (`OLYMPICS_EXCLUDED_NATIONS` and `nation::REGION` 6) and not the nation of a host (+0x53 of the
/// host team), all as under-21 teams (`exe::database_get_national_u21_team`). The pool after its first entry is sorted
/// by reputation (`exe::crt_qsort` with 0x4b07d0, cdecl). The continental list (`exe::crt_malloc`(16 × 4) into
/// `OLYMPICS_DRAWN_CLUBS`; out of memory: the box at line 0x38f and 0, the pool not freed) takes the pool's nations of
/// each continent in `OLYMPICS_QUOTAS` order up to each mark. The pool is freed; the list is reordered into the groups
/// (`OLYMPICS_GROUP_SEEDING`, a new list of 16 × 4; out of memory: the box at line 0x3dd and 0), the old one freed, and
/// returns 1.
/// Original: `Olympics::draw_finalists` (0x7a09e0, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_draw_finalists(this: usize) -> u32 {
    let league = League(this);
    write_u32(this + OLYMPICS_DRAWN_COUNT, 0x10);
    let drawn = || read_usize(this + OLYMPICS_DRAWN_CLUBS);
    if league.year() == 0x7d0 {
        let list = exe::crt_malloc(0x40);
        write_usize(this + OLYMPICS_DRAWN_CLUBS, list);
        if list == 0 {
            show_error_at(OLYMPICS_SOURCE, 0x337);
            return 0;
        }
        covered!("cx07_8 olympics 2000 finalists");
        for (k, &key) in OLYMPICS_2000_NATIONS.iter().enumerate() {
            let team = u21_team_of_key(key);
            write_usize(drawn() + k * 4, team);
        }
        return 1;
    }
    let pool = exe::crt_malloc((read_i32(G_NATION_COUNT) as u32).wrapping_mul(4));
    if pool == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x356);
        return 0;
    }
    let mut ids = [-1i32; 2]; // the original leaves the two locals unset: find_hosts writes those it returns
    let (first, second) = ids.split_at_mut(1);
    let hosts = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES),
        league.year() as u16 as u32, first.as_mut_ptr(), second.as_mut_ptr(), 1) as i8;
    let mut count = 0i16;
    while count < hosts as i16 {
        let nation = read_usize(G_NATION_TABLE).wrapping_add((ids[count as usize] as usize).wrapping_mul(nation::SIZE));
        write_usize(pool + count as usize * 4, exe::database_get_national_u21_team(nation));
        count += 1;
    }
    let mut i = 0i16;
    let mut nation = read_usize(G_NATION_TABLE);
    while (i as i32) < read_i32(G_NATION_COUNT) {
        let id = read_usize(nation);
        let excluded = OLYMPICS_EXCLUDED_NATIONS.iter().any(|&k| id == read_usize(k)) || read_u8(nation + nation::REGION) == 6;
        let host = (0..hosts.max(0) as usize).any(|j| read_usize(read_usize(pool + j * 4) + club::NATION) == nation);
        if !excluded && !host {
            write_usize(pool + count as usize * 4, exe::database_get_national_u21_team(nation));
            count += 1;
        }
        i = i.wrapping_add(1);
        nation += nation::SIZE;
    }
    exe::crt_qsort(pool + 4, (count as i32 - 1) as u32, 4, 0x4b07d0);
    let list = exe::crt_malloc((read_u32(this + OLYMPICS_DRAWN_COUNT)).wrapping_mul(4));
    write_usize(this + OLYMPICS_DRAWN_CLUBS, list);
    if list == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x38f);
        return 0;
    }
    covered!("cx07_8 olympics finalists by continent");
    let mut k = 0i16;
    for &(continent, mark) in OLYMPICS_QUOTAS.iter() {
        let mut j = 0i16;
        while j < count && k < mark {
            let team = read_usize(pool + j as usize * 4);
            if olympic_team_of_continent(team, continent) {
                write_usize(drawn() + k as usize * 4, team);
                k += 1;
            }
            j += 1;
        }
    }
    exe::crt_free(pool);
    let groups = exe::crt_malloc((read_u32(this + OLYMPICS_DRAWN_COUNT)).wrapping_mul(4));
    if groups == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x3dd);
        return 0;
    }
    for (slot, &entry) in OLYMPICS_GROUP_SEEDING.iter().enumerate() {
        write_usize(groups + slot * 4, read_usize(drawn() + entry * 4));
    }
    exe::crt_free(drawn());
    write_usize(this + OLYMPICS_DRAWN_CLUBS, groups);
    1
}

/// Comparer for `olympics_draw_finalists`, side by side: the original draws first; then the copy draws again over the
/// same competition (the draw is a pure function of the database: no random numbers) and the two lists of 16 and the
/// returns must match. The copy's list is freed and the original's put back. When the original returns 0 (out of
/// memory) only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_olympics_draw_finalists(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_OLYMPICS_DRAW_FINALISTS)(this);
    if r == 0 {
        return r;
    }
    let kept = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    let original: Vec<usize> = (0..16).map(|k| read_usize(kept + k * 4)).collect();
    let c = olympics_draw_finalists(this);
    let list = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    let copy: Vec<usize> = if c == 1 && list != 0 { (0..16).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
    if list != 0 && list != kept {
        exe::crt_free(list);
    }
    write_usize(this + OLYMPICS_DRAWN_CLUBS, kept);
    SCOREBOARD.record(c == r && copy == original, || format!("olympics_draw_finalists({:#x}): original {} {:x?}, copy {} {:x?}", this, r, original, c, copy));
    r
}

// ---------- rx10_12: the Club World Championship records, seeding order and first group (world_club_champ.cpp) ----------

/// Rule: the Club World Championship records: in the group rounds (stage below 2) the club going through gets the
/// record of round 0x96 and the club going out the failed record (weight 0x19 both); in the knockout (stage 2) the
/// winner, the runner-up and the third get the final records.
///
/// `WorldClubChamp::update_staff_records_for_status(club, outcome, stage, _, fixture, final)` (the virtual +0x44).
/// Stage (signed byte) below 2: outcome 6, `european_cup_add_qualified_record`(club, the competition, 0, 0x96, 0x19);
/// 0xfe, `european_cup_add_failed_to_qualify_record`(club, the competition, 0x41c, 0x19); returns 0. Stage 2: outcome 1
/// the winner (Staff_Records 0x86a800), 2 the runner-up (0x86b0b0), 3 the third (0x86b710), each with the fixture and
/// `final`, and 0; any other outcome returns −1 (unlike the Oceania championship). Stage above 2: 0.
/// Original: `WorldClubChamp::update_staff_records_for_status` (0x929c70, world_club_champ.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn world_club_champ_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> i32 {
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + league::COMPETITION);
    if f < 2 {
        if d == 6 {
            covered!("rx10_12 club world championship group qualified");
            european_cup_add_qualified_record(club, comp, 0, 0x96, 0x19); // rx10_12: round 0x96
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x19);
        }
        return 0;
    }
    if f > 2 {
        return 0;
    }
    covered!("rx10_12 club world championship final records");
    match d {
        1 => cup_record_final_result(0x86a800, club, Fixture(game), final_),
        2 => cup_record_final_result(0x86b0b0, club, Fixture(game), final_),
        3 => cup_record_final_result(0x86b710, club, Fixture(game), final_),
        _ => return -1,
    }
    0
}

/// Comparer for `world_club_champ_update_staff_records_for_status`: only the original (the records write the history
/// and may draw), with the plan: −1 only for stage 2 with an outcome other than 1 to 3, else 0.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> i32>(IDX_WORLD_CLUB_CHAMP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    let plan = if stage as u8 as i8 == 2 && !(1..=3).contains(&(outcome as u8)) { -1 } else { 0 };
    SCOREBOARD.record(r == plan, || format!("world_club_champ_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8 as i8, r));
    r
}

/// Rule: the Club World Championship seeds its entrants by their continent's strength, the stronger first; then by
/// their nation's reputation, then by the nation id (lower first) and last by the club's reputation; a club without a
/// nation sorts before one with.
///
/// `compare_entrants_by_continent_strength(&a, &b)` (cdecl, the qsort comparison of WorldClubChamp::draw_first_group):
/// no nation (`club::NATION`) on either side: 0; only a's missing: −1; only b's missing: 1. Otherwise d = the strength
/// of b's continent − a's (the f64 at +0xbe of the `nation::CONTINENT` record, in x87): d > 0.0 (`rdata::F64_0`): 1; d <
/// 0.0: −1; equal: b's nation reputation − a's (`nation::REPUTATION`, words), else a's nation id − b's, else b's club
/// reputation − a's (`club::REPUTATION`, words). The x87 difference keeps the sign of the f64 one (a NaN strength,
/// which the database does not hold, would take the equal path here and −1 in the original).
/// Original: `compare_entrants_by_continent_strength` (0x92b400, world_club_champ.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_entrants_by_continent_strength(a: *const usize, b: *const usize) -> i32 {
    let (ca, cb) = (*a, *b);
    let (na, nb) = (read_usize(ca + club::NATION), read_usize(cb + club::NATION));
    if na == 0 {
        return if nb == 0 { 0 } else { -1 };
    }
    if nb == 0 {
        return 1;
    }
    let strength = |n: usize| read_f64(read_usize(n + nation::CONTINENT) + 0xbe); // the continent's strength [inference]
    let d = strength(nb) - strength(na);
    let zero = read_f64(rdata::F64_0);
    if d > zero {
        return 1;
    }
    if d < zero {
        return -1;
    }
    let r = read_i16(nb + nation::REPUTATION) as i32 - read_i16(na + nation::REPUTATION) as i32;
    if r != 0 {
        return r;
    }
    let id = (read_u32(na) as i32).wrapping_sub(read_u32(nb) as i32); // rx10_12: the lower nation id first
    if id != 0 {
        return id;
    }
    read_i16(cb + club::REPUTATION) as i32 - read_i16(ca + club::REPUTATION) as i32
}

/// Comparer for `compare_entrants_by_continent_strength`: side by side (it only reads): the same value.
pub(crate) unsafe extern "C" fn compare_compare_entrants_by_continent_strength(a: *const usize, b: *const usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(*const usize, *const usize) -> i32>(IDX_COMPARE_ENTRANTS_BY_CONTINENT_STRENGTH)(a, b);
    let c = compare_entrants_by_continent_strength(a, b);
    SCOREBOARD.record(r == c, || format!("compare_entrants_by_continent_strength({:#x}, {:#x}): original {} copy {}", *a, *b, r, c));
    r
}

/// Rule: the Club World Championship's first group is the top club of each of the four pots of three: the twelve
/// entrants seeded by continent strength (`compare_entrants_by_continent_strength`), the 1st, 4th, 7th and 10th go to
/// the championship's own four-club table, and the group draw news is sent.
///
/// `WorldClubChamp::draw_first_group()`: `league::CLUB_COUNT` = 4; the table (`exe::crt_malloc`(0xec); none: the
/// world_club_champ.cpp box at line 0x220 and 0); the entrant list (+0xee, its count the dword +0xf2) sorted
/// (`exe::crt_qsort`(list, count, 4, 0x92b400)); row r (byte) gets entrant 3r (`exe::league_init_table_row`(this, r,
/// club, 0, 0)); League::send_group_draw_news (`exe::league_send_group_draw_news`). Returns 1.
/// Original: `WorldClubChamp::draw_first_group` (0x929aa0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_draw_first_group(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    l.set_table(t);
    if t == 0 {
        show_error_at(0xad5764, 0x220);
        return 0;
    }
    covered!("rx10_12 club world championship first group");
    exe::crt_qsort(read_usize(this + 0xee), read_u32(this + 0xf2), 4, 0x92b400usize); // rx10_12: seeded by continent strength
    let mut r: i8 = 0;
    while (r as i16) < l.club_count() {
        exe::league_init_table_row(l, r as u8 as u32, read_usize(read_usize(this + 0xee) + 12 * r as usize), 0, 0);
        r += 1;
    }
    exe::league_send_group_draw_news(l);
    1
}

/// Comparer for `world_club_champ_draw_first_group`: only the original (it allocates and sends news), with the plan:
/// 1 and the four rows hold entrants 0, 3, 6 and 9 of the sorted list.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_draw_first_group(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_DRAW_FIRST_GROUP)(this);
    let l = League(this);
    let list = read_usize(this + 0xee);
    let ok = r == 0 || (l.club_count() == 4 && (0..4).all(|k| read_usize(l.table() + k * league_table_row::SIZE) == read_usize(list + 12 * k)));
    SCOREBOARD.record(ok, || format!("world_club_champ_draw_first_group({:#x}): returned {}", this, r));
    r
}

// ---------- rx10_13: the Club World Championship predicted positions (world_club_champ.cpp) ----------

/// The predicted positions of the twelve Club World Championship entrants, by reputation.
pub(crate) const WORLD_CLUB_CHAMP_POSITIONS: [u32; 12] = [1, 2, 3, 4, 5, 5, 7, 7, 7, 10, 10, 10];

/// Rule: the Club World Championship's predicted positions: the twelve entrants by reputation, the best first, in
/// places 1, 2, 3, 4, 5, 5, 7, 7, 7, 10, 10, 10; then the entrant order is shuffled.
///
/// The Oceania Club Championship's mould (`oceania_club_champ_set_predicted_positions`): no statistics: the
/// world_club_champ.cpp box at line 0x429; the list (+0xee) sorted by reputation (`predicted_by_reputation_sort`, the
/// count the dword +0xf2), the places written (`predicted_by_reputation_write`) and the list shuffled
/// (`exe::comp_util_shuffle_pointer_array`(list, the count as a word)).
/// Original: `WorldClubChamp::set_predicted_positions` (0x92aba0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(0xad5764, 0x429);
    }
    covered!("rx10_13 club world championship predicted");
    predicted_by_reputation_sort(read_usize(this + 0xee), read_u32(this + 0xf2)); // rx10_13: the twelve by reputation
    predicted_by_reputation_write(this, read_usize(this + 0xee), &WORLD_CLUB_CHAMP_POSITIONS);
    exe::comp_util_shuffle_pointer_array(read_usize(this + 0xee), read_i16(this + 0xf2) as u16 as u32);
}

/// Comparer for `world_club_champ_set_predicted_positions`: only the original (it shuffles), with the plan
/// (`predicted_by_reputation_check`) and the same entrants after the shuffle.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WORLD_CLUB_CHAMP_SET_PREDICTED_POSITIONS);
    let list = read_usize(this + 0xee);
    let n = read_i16(this + 0xf2);
    if list == 0 || !(0..=64).contains(&n) {
        return o(this);
    }
    let mut before: Vec<usize> = (0..n as usize).map(|k| read_usize(list + k * 4)).collect();
    o(this);
    let mut after: Vec<usize> = (0..n as usize).map(|k| read_usize(read_usize(this + 0xee) + k * 4)).collect();
    predicted_by_reputation_check("world_club_champ_set_predicted_positions", this, &before, &WORLD_CLUB_CHAMP_POSITIONS);
    before.sort_unstable();
    after.sort_unstable();
    SCOREBOARD.record(before == after, || format!("world_club_champ_set_predicted_positions({:#x}): the shuffled list is not the same", this));
}

// ---------- rx10_14: the Club World Championship second and third groups (world_club_champ.cpp) ----------

/// Builds group stage `k` (0 or 1) of the Club World Championship from the four clubs in `list`: the round table
/// (virtual `comp_vtable::CREATE_SCHEDULE`(k, &rounds, &extra, 0)), a League_Stage (`exe::crt_operator_new`(0xee);
/// League_Stage::League_Stage: the championship, 4, the list, 1 leg, the competition, the round table and its rounds,
/// the win, draw and category bytes, the tie-breaks, the places (`league::PROMOTED_COUNT`), the year, stage k, the
/// extra as its label, the importance, 2, 0, the rule bits `league::LEAGUE_FLAGS`, −1, 0 and 2) into stage slot k, and
/// the round table freed. Returns the stage (0 when none).
pub(crate) unsafe fn world_club_champ_group_stage(this: usize, k: u32, list: usize) -> usize {
    let l = League(this);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, k, &mut rounds, &mut extra, 0);
    let e = exe::crt_operator_new(0xee);
    let s = if e != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(e, this, 4, list, 1, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32, l.match_category() as u32,
            this + league::TIEBREAKS, this + league::PROMOTED_COUNT, l.year() as u16 as u32, k, extra as u16 as u32, l.importance() as u32, 2, 0,
            l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * k as usize, s);
    exe::crt_free(table);
    s
}

/// Rule: the Club World Championship's second and third groups are the second and the third club of each of the four
/// seeding pots (entrants 1, 4, 7, 10 and 2, 5, 8, 11), single round robin, each with its draw news.
///
/// `WorldClubChamp::create_second_and_third_groups()` (SEH frame only for the stages' new). The list
/// (`exe::crt_malloc`(0x10); none: the world_club_champ.cpp box at line 0x302 and 0) with entrants 3k + 1 of the list
/// +0xee; group stage 0 (`world_club_champ_group_stage`); none: the box at line 0x318 and 0 (the list is not freed);
/// otherwise `league::CURRENT_STAGE` = 0 and League::send_group_draw_news on the stage
/// (`exe::league_send_group_draw_news`). Then the same list with entrants 3k + 2 and group stage 1 (box at line 0x332),
/// `league::CURRENT_STAGE` = 1, its news, the list freed and 1. (The first group is the championship's own table:
/// WorldClubChamp::draw_first_group, 0x929aa0.)
/// Original: `WorldClubChamp::create_second_and_third_groups` (0x929e60, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_create_second_and_third_groups(this: usize) -> u32 {
    let l = League(this);
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(0xad5764, 0x302);
        return 0;
    }
    covered!("rx10_14 club world championship other groups");
    for (k, line) in [(0u32, 0x318u32), (1, 0x332)] {
        for pot in 0..4usize {
            write_usize(list + 4 * pot, read_usize(read_usize(this + 0xee) + 4 * (3 * pot + 1 + k as usize))); // rx10_14: the k-th next club of each pot
        }
        let s = world_club_champ_group_stage(this, k, list);
        if s == 0 {
            show_error_at(0xad5764, line);
            return 0;
        }
        l.set_current_stage(k as usize);
        exe::league_send_group_draw_news(s);
    }
    exe::crt_free(list);
    1
}

/// Comparer for `world_club_champ_create_second_and_third_groups`: only the original (it allocates the stages and sends
/// news), with the plan: 1, stage slots 0 and 1 hold four clubs each, entrants 3k + 1 and 3k + 2 of the list (in any
/// order), and the current stage is 1.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_create_second_and_third_groups(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_CREATE_SECOND_AND_THIRD_GROUPS)(this);
    let l = League(this);
    let list = read_usize(this + 0xee);
    let group = |k: usize| -> bool {
        let s = read_usize(l.stages() + 4 * k);
        if s == 0 || League(s).club_count() != 4 {
            return false;
        }
        let mut got: Vec<usize> = (0..4).map(|row| read_usize(League(s).table() + row * league_table_row::SIZE)).collect();
        let mut plan: Vec<usize> = (0..4).map(|pot| read_usize(list + 4 * (3 * pot + 1 + k))).collect();
        got.sort_unstable();
        plan.sort_unstable();
        got == plan
    };
    let ok = r == 0 || (group(0) && group(1) && l.current_stage() as i32 == 1);
    SCOREBOARD.record(ok, || format!("world_club_champ_create_second_and_third_groups({:#x}): returned {}, current {}", this, r, l.current_stage() as i32));
    r
}

// ---------- rx12_14: the Serie A and Serie B tie-break play-off: the next stage and the Serie A play-off (ita_ser_a.cpp, ita_ser_b.cpp) ----------

/// The next stage of an Italian league (Serie A or B, as `state_league_advance_stage`): past the last stage the error
/// box of `ita_ser_a.cpp` line 0x328; otherwise the current stage goes up by one and, on reaching 0 (the league just
/// closed with clubs level on points across a band boundary), the tie-break play-off is built
/// (`ItaSerA::create_tiebreak_playoffs`, called with the league's ecx).
/// Original: `ItaSerA::advance_stage` (0x6419e0, ita_ser_a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_a_advance_stage(this: usize) {
    covered!("rx12_14 serie a next stage");
    state_league_advance_stage(League(this), 0x9ea2a8, 0x328, 0x641a70);
}

/// Comparer for `ita_ser_a_advance_stage`: side by side on the current stage when no play-off is built; else only the
/// original.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_a_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_A_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_a_advance_stage", League(this), || o(this), || ita_ser_a_advance_stage(this))
}

/// Whether rows `i` and `i + 1` of an Italian league table are a tie-break pair: level on points
/// (`league_table_row::POINTS`, as words) and in different bands (`zones`, see `serie_a_zones`/`serie_b_zones`).
unsafe fn is_italian_tiebreak_pair(this: League, zones: &[u8; 64], i: i16) -> bool {
    let row = this.table() + (i as i32 as usize).wrapping_mul(league_table_row::SIZE);
    (i as i32) < this.club_count() as i32 - 1
        && read_u16(row + league_table_row::POINTS) == read_u16(row + league_table_row::SIZE + league_table_row::POINTS)
        && zones[(i as usize).min(63)] != zones[(i as usize + 1).min(63)] // rx12_14: only across a band boundary
}

/// The body of the Serie A and Serie B tie-break play-offs (`create_tiebreak_playoffs`, thiscall, ret 0).
///
/// The table scan (16-bit row index i, while i < `club_count`): when rows i and i + 1 are a pair
/// (`is_italian_tiebreak_pair`), both clubs go into the list (a local array), row i's worst possible position
/// (`league_table_row::WORST_POSSIBLE_POSITION`) becomes i + 2 and row i + 1's best (`BEST_POSSIBLE_POSITION`) i + 1,
/// both statuses 1, and the scan skips row i + 1; otherwise, when i > 0 and row i is level on points with row i − 1, its
/// worst and best possible positions become i + 1. The tie count (the list count / 2, truncated) goes into
/// `italian_league::TIEBREAK_TIE_COUNT`.
///
/// No tie: no extra stage (`league::STAGE_COUNT` = 0, current stage −1), no tie-break matches
/// (`league::TIEBREAK_MATCHES` = 0) and, when `recompute` (Serie A only), the positions and statuses recomputed (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`). Otherwise: the stage 0 round (virtual `comp_vtable::CREATE_SCHEDULE`
/// (0, &rounds, &extra, 0): the play-off match of `italian_schedule`), the stage (`exe::crt_operator_new`(0xb2) and
/// Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`(league, count, list, rounds, competition, round, year, 0, 1, extra,
/// 0x14, 0, 0, 0, 0), thiscall, ret 0x3c; the rounds, extra and year pushed as dwords with stack garbage above the
/// words, which the constructor does not read) into the first slot of the stage vector; no stage: the error box of
/// `file` at `row` and return; otherwise the round freed, the first round set up (`exe::cup_set_up_round`(stage, 0)),
/// current stage 0 and the first tie-break code 6 (`league::TIEBREAKS`, sort only).
pub(crate) unsafe fn create_italian_tiebreak_playoff(this: League, zones: &[u8; 64], file: usize, row: u32, recompute: bool) {
    let mut list = [0usize; 0x40];
    let mut count: u32 = 0;
    let n = this.club_count();
    let mut i: i16 = 0;
    while i < n {
        let r = this.table() + (i as i32 as usize).wrapping_mul(league_table_row::SIZE);
        let next = r + league_table_row::SIZE;
        if is_italian_tiebreak_pair(this, zones, i) {
            list[(count as u16 as i16 as usize) & 0x3f] = read_usize(r);
            list[((count + 1) as u16 as i16 as usize) & 0x3f] = read_usize(next);
            count += 2;
            write_u8(r + league_table_row::WORST_POSSIBLE_POSITION, (i as u8).wrapping_add(2));
            write_u8(next + league_table_row::BEST_POSSIBLE_POSITION, (i as u8).wrapping_add(1));
            write_u8(r + league_table_row::STATUS, 1); // rx12_14: the pair waits for the play-off
            write_u8(next + league_table_row::STATUS, 1);
            i += 1;
        } else if i > 0 && read_u16(r + league_table_row::POINTS) == read_u16(r - league_table_row::SIZE + league_table_row::POINTS) {
            write_u8(r + league_table_row::WORST_POSSIBLE_POSITION, (i as u8).wrapping_add(1));
            write_u8(r + league_table_row::BEST_POSSIBLE_POSITION, (i as u8).wrapping_add(1));
        }
        i += 1;
    }
    let ties = ((count as u16 as i16 as i32) / 2) as u8;
    write_u8(this.addr() + italian_league::TIEBREAK_TIE_COUNT, ties);
    if ties == 0 {
        this.set_stage_count(0);
        this.set_current_stage(0xffff_ffff);
        this.set_tiebreak_matches(0);
        if recompute {
            bra_nat_first_call_virtual_no_args(this.addr(), league_vtable::UPDATE_POSITIONS_AND_STATUS);
        }
        return;
    }
    covered!("rx12_14 italian tie-break play-off");
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let t = schedule(this.addr(), 0, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, *const usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), count, list.as_ptr(), rounds as u16 as u32, this.competition().addr(), t, this.year() as u16 as u32, 0, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(this.stages(), stage);
    if read_usize(this.stages()) == 0 {
        show_error_at(file, row);
        return;
    }
    exe::crt_free(t);
    exe::cup_set_up_round(read_usize(this.stages()), 0);
    this.set_current_stage(0);
    write_u8(this.addr() + league::TIEBREAKS, 6);
}

/// The clubs of an Italian tie-break play-off, in the order of the stage's list (the scan of
/// `create_italian_tiebreak_playoff` without its writes).
pub(crate) unsafe fn italian_tiebreak_plan(this: League, zones: &[u8; 64]) -> Vec<usize> {
    let mut v = Vec::new();
    let mut i: i16 = 0;
    while i < this.club_count() {
        if is_italian_tiebreak_pair(this, zones, i) {
            let row = this.table() + i as usize * league_table_row::SIZE;
            v.push(read_usize(row));
            v.push(read_usize(row + league_table_row::SIZE));
            i += 1;
        }
        i += 1;
    }
    v
}

/// Comparer for the Italian tie-break play-offs: only the original runs (it builds a stage); the tie count must be
/// half the planned clubs (`italian_tiebreak_plan`) and, with ties, the stage's team list must hold the planned clubs.
pub(crate) unsafe fn compare_italian_tiebreak_playoff(name: &str, this: League, zones: &[u8; 64], original: impl FnOnce()) {
    let plan = if this.table() != 0 { italian_tiebreak_plan(this, zones) } else { Vec::new() };
    original();
    let ties = read_u8(this.addr() + italian_league::TIEBREAK_TIE_COUNT);
    let mut ok = ties as usize == plan.len() / 2;
    let mut found: Vec<usize> = Vec::new();
    if ok && ties != 0 {
        let stage = if this.stages() != 0 { Cup(read_usize(this.stages())) } else { Cup(0) };
        ok = !stage.is_null() && stage.team_table() != 0;
        if ok {
            found = (0..plan.len()).map(|k| read_usize(stage.team_table() + 6 * k)).collect();
            let (mut a, mut b) = (plan.clone(), found.clone());
            a.sort_unstable();
            b.sort_unstable();
            ok = a == b;
        }
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}): ties {} plan {:x?} stage list {:x?}", name, this.addr(), ties, plan, found));
}

/// The Serie A tie-break play-off (spareggio): two clubs level on points in different bands (the title, Italy's
/// Champions League places, the UEFA Cup places, the next two, relegation: `serie_a_zones`) play off for the place,
/// as `create_italian_tiebreak_playoff` (the box at line 0x38e; with no tie, the positions recomputed).
/// Original: `ItaSerA::create_tiebreak_playoffs` (0x641a70, ita_ser_a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_a_create_tiebreak_playoffs(this: usize) {
    let this = League(this);
    create_italian_tiebreak_playoff(this, &serie_a_zones(this), 0x9ea2a8, 0x38e, true);
}

/// Comparer for `ita_ser_a_create_tiebreak_playoffs` (`compare_italian_tiebreak_playoff` with the Serie A bands).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_a_create_tiebreak_playoffs(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_A_CREATE_TIEBREAK_PLAYOFFS);
    let league = League(this);
    compare_italian_tiebreak_playoff("ita_ser_a_create_tiebreak_playoffs", league, &serie_a_zones(league), || o(this));
}

/// The next stage of Serie B: as Serie A's (`state_league_advance_stage`), with the box of `ita_ser_b.cpp` line 0x23d
/// and the Serie B play-off (`ItaSerB::create_tiebreak_playoff_stage`).
/// Original: `ItaSerB::advance_stage` (0x646b20, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_advance_stage(this: usize) {
    covered!("rx12_14 serie b next stage");
    state_league_advance_stage(League(this), 0x9ea384, 0x23d, 0x646bb0);
}

/// Comparer for `ita_ser_b_advance_stage`: side by side on the current stage when no play-off is built; else only the
/// original.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_B_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_b_advance_stage", League(this), || o(this), || ita_ser_b_advance_stage(this))
}

// ---------- rx12_15: the Serie B tie-break play-off and its result (ita_ser_b.cpp) ----------

/// The Serie B tie-break play-off: two clubs level on points in different bands (the title, the promotion places, the
/// four relegated: `serie_b_zones`) play off for the place, as `create_italian_tiebreak_playoff` (the box at line
/// 0x28e). Unlike Serie A's, with no tie the positions are not recomputed (the play-off is only built after a tie was
/// found, so the branch does not run).
/// Original: `ItaSerB::create_tiebreak_playoff_stage` (0x646bb0, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_create_tiebreak_playoff_stage(this: usize) {
    create_italian_tiebreak_playoff(League(this), &serie_b_zones(), 0x9ea384, 0x28e, false); // rx12_15: the Serie B bands
}

/// Comparer for `ita_ser_b_create_tiebreak_playoff_stage` (`compare_italian_tiebreak_playoff` with the Serie B bands).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_create_tiebreak_playoff_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_B_CREATE_TIEBREAK_PLAYOFF_STAGE);
    compare_italian_tiebreak_playoff("ita_ser_b_create_tiebreak_playoff_stage", League(this), &serie_b_zones(), || o(this));
}

/// The staff records by a club's status in Serie B. In the league (stage 0xff) the common routine
/// (`exe::league_update_staff_records_for_status` with the stage −1, the other arguments as they came), whose result it
/// returns.
///
/// In the tie-break play-off the winner (status 1) is put at the top of the pair: going down the table (a signed word
/// count) to the club's row k, when the row above (k − 1, only for k > 0) holds one of the game's clubs
/// (`fixture::HOME_CLUB`, `fixture::AWAY_CLUB` of `game`), rows k and k − 1 are swapped (`swap_table_rows`) and given
/// their positions (`league_table_row::POSITION` k and k − 1); otherwise, when the row below (k + 1, read even past the
/// last row, a defect of the original) holds one of them, rows k and k + 1 keep their places with the positions k and k
/// + 1; either way both rows get the status 0xff (not decided) and the search ends. Then, once no row has the status 1,
/// the season closes: no tie-break matches (`league::TIEBREAK_MATCHES` = 0), the stage reopened (`league::COMPLETE` =
/// 0) for the positions and statuses (virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`) and the completion check
/// (virtual `comp_vtable::CHECK_COMPLETE`(0, 0)), then closed again (1). The play-off always returns −1; a loser (any
/// other status) changes nothing. Unlike Serie A's, the table is not sorted first.
/// Original: `ItaSerB::update_staff_records_for_status` (0x646e70, ita_ser_b.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    if stage as u8 == 0xff {
        covered!("rx12_15 serie b staff records");
        return exe::league_update_staff_records_for_status(this, club, status, 0xffff_ffff, a4, game, a6);
    }
    if status as u8 != 1 {
        return 0xffff_ffff;
    }
    covered!("rx12_15 serie b play-off winner");
    let l = League(this);
    let in_game = |c: usize| c == read_usize(game + fixture::HOME_CLUB) || c == read_usize(game + fixture::AWAY_CLUB);
    let row = |k: i16| l.table() + (k as isize as usize).wrapping_mul(league_table_row::SIZE);
    let mut k: i16 = 0;
    while k < l.club_count() {
        if read_usize(row(k)) == club {
            if k > 0 && in_game(read_usize(row(k - 1))) {
                swap_table_rows(row(k), row(k - 1)); // rx12_15: the winner goes above
                write_u8(row(k) + league_table_row::POSITION, k as u8);
                write_u8(row(k - 1) + league_table_row::POSITION, (k as u8).wrapping_sub(1));
                write_u8(row(k) + league_table_row::STATUS, 0xff);
                write_u8(row(k - 1) + league_table_row::STATUS, 0xff);
                break;
            }
            if in_game(read_usize(row(k + 1))) {
                write_u8(row(k) + league_table_row::POSITION, k as u8);
                write_u8(row(k + 1) + league_table_row::POSITION, (k as u8).wrapping_add(1));
                write_u8(row(k) + league_table_row::STATUS, 0xff);
                write_u8(row(k + 1) + league_table_row::STATUS, 0xff);
                break;
            }
        }
        k += 1;
    }
    let n = l.club_count();
    if (0..n.max(0)).any(|k| read_u8(row(k) + league_table_row::STATUS) == 1) {
        return 0xffff_ffff;
    }
    l.set_tiebreak_matches(0);
    l.set_complete(0);
    bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
    let check: unsafe extern "thiscall" fn(usize, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CHECK_COMPLETE));
    check(this, 0, 0);
    l.set_complete(1);
    0xffff_ffff
}

/// Comparer for `ita_ser_b_update_staff_records_for_status`: only the original (it adds records, or reorders the table
/// and recomputes the statuses); in the play-off the result must be −1.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_ITA_SER_B_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, game, a6);
    SCOREBOARD.record(stage as u8 == 0xff || r == 0xffff_ffff, || format!("ita_ser_b_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={}", this, club, status as u8, stage as u8 as i8, r as i32));
    r
}

// ---------- batch 386: the Club World Championship's entrants (world_club_champ.cpp) ----------

/// The Club World Championship's drawn entrant list (+0xee, 12 club pointers) and its size (+0xf2), as
/// `world_club_champ_update_for_date` frees them after the draw.
pub(crate) const WORLD_CLUB_CHAMP_ENTRANTS: usize = 0xee;
pub(crate) const WORLD_CLUB_CHAMP_ENTRANT_COUNT: usize = 0xf2;

/// `WorldClubChamp::pick_entrant(continent, nation, list, slot, club comp)` (0x92ae60, thiscall, ret 0x14).
pub(crate) const FN_WORLD_CLUB_CHAMP_PICK_ENTRANT: usize = 0x92ae60;

/// The continent key of each of the first 11 entrants: two from Africa, two from Asia, two from Europe (the second
/// one passing the UEFA Cup), two from North America, one from Oceania and two from South America.
pub(crate) const WORLD_CLUB_CHAMP_CONTINENTS: [usize; 11] = [
    KEY_CONTINENT_AFRICA, KEY_CONTINENT_AFRICA, KEY_CONTINENT_ASIA, KEY_CONTINENT_ASIA, KEY_CONTINENT_EUROPE,
    KEY_CONTINENT_EUROPE, KEY_CONTINENT_NORTH_AMERICA, KEY_CONTINENT_NORTH_AMERICA, KEY_CONTINENT_OCEANIA,
    KEY_CONTINENT_SOUTH_AMERICA, KEY_CONTINENT_SOUTH_AMERICA,
];

/// Rule: the Club World Championship has 12 entrants: two clubs each from Africa, Asia, Europe, North America and
/// South America, one from Oceania and one from the host nation; Europe's second place goes through the UEFA Cup.
///
/// `WorldClubChamp::pick_entrants()`: the size (`WORLD_CLUB_CHAMP_ENTRANT_COUNT`) = 12 and the list
/// (`WORLD_CLUB_CHAMP_ENTRANTS`, `malloc(0x30)`; none: the world_club_champ.cpp box at line 0x3fb and 0). The host
/// nation of this edition (`HostCountry::find_hosts` on `G_HOST_COUNTRY` with the competition's id and the year; none:
/// the box at line 0x402 and a random nation, `utils_random(G_NATION_COUNT)`). Slots 0..10 by continent
/// (`WORLD_CLUB_CHAMP_CONTINENTS`; `pick_entrant(continent, -1, list, slot, -1)`, slot 5 with the UEFA Cup's id
/// instead of -1) and slot 11 the host's (`pick_entrant(-1, host, list, 11, -1)`), each answer stored in its slot.
/// Returns 1.
/// Original: `WorldClubChamp::pick_entrants` (0x92a8b0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_pick_entrants(this: usize) -> u32 {
    write_u32(this + WORLD_CLUB_CHAMP_ENTRANT_COUNT, 0xc);
    let list = exe::crt_malloc(0x30);
    write_usize(this + WORLD_CLUB_CHAMP_ENTRANTS, list);
    if list == 0 {
        show_error_at(0xad5764, 0x3fb);
        return 0;
    }
    let l = League(this);
    let (mut host, mut second) = (0i32, 0i32);
    if exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_i32(read_usize(this + league::COMPETITION)) as usize, l.year() as u16 as u32, &mut host, &mut second, 1) == 0 {
        show_error_at(0xad5764, 0x402);
        host = exe::utils_random(read_i32(G_NATION_COUNT));
    }
    covered!("rxf_6 world club championship entrants");
    let pick: unsafe extern "thiscall" fn(usize, i32, i32, usize, u32, i32) -> usize = core::mem::transmute(FN_WORLD_CLUB_CHAMP_PICK_ENTRANT);
    for (slot, &key) in WORLD_CLUB_CHAMP_CONTINENTS.iter().enumerate() {
        let comp = if slot == 5 { read_i32(KEY_CLUB_COMP_UEFA_CUP) } else { -1 }; // rxf_6: Europe's second through the UEFA Cup
        let club = pick(this, read_i32(key), -1, read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS), slot as u32, comp);
        write_usize(read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS) + 4 * slot, club);
    }
    let club = pick(this, -1, host, read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS), 0xb, -1);
    write_usize(read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS) + 4 * 0xb, club);
    1
}

/// Comparer for `world_club_champ_pick_entrants`: it allocates and draws, so only the original runs, with the plan: on 1
/// the size is 12 and the list exists.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_pick_entrants(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_PICK_ENTRANTS)(this);
    if r == 1 {
        let ok = read_u32(this + WORLD_CLUB_CHAMP_ENTRANT_COUNT) == 0xc && read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS) != 0;
        SCOREBOARD.record(ok, || format!("world_club_champ_pick_entrants({:#x}): size {} list {:#x}", this, read_u32(this + WORLD_CLUB_CHAMP_ENTRANT_COUNT), read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS)));
    }
    r
}

// ---------- rxg_3: the Club World Championship: one entrant and the knockout stage (world_club_champ.cpp) ----------

/// world_club_champ.cpp (the error boxes).
const WORLD_CLUB_CHAMP_SOURCE: usize = 0xad5764;

/// The league table's records (`G_LEAGUE_TABLE`, 0x48 bytes each, up to 0xb64738): +0 the nation, +4 the continent,
/// +0xc the division count, +0x10 the division array (+4 of each the division's competition), +0x1e the cup.
const LEAGUE_TABLE_RECORD: usize = 0x48;
const LEAGUE_TABLE_END: usize = 0xb64738;

/// The competition record of a club competition id (`G_CLUB_COMP_TABLE`, 0x6b bytes each).
unsafe fn world_club_comp_record(id: i32) -> usize {
    read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b))
}

/// Whether `club` is among the first `count` entries of `list` (a signed word count, as the original's loops).
unsafe fn world_club_champ_listed(list: usize, count: i16, club: usize) -> bool {
    (0..count.max(0) as usize).any(|k| read_usize(list + 4 * k) == club)
}

/// The latest placed club of `comp` (`exe::comp_util_get_latest_placed_club`) at `place`, moving to the next place
/// when it is already in the list, for each of `places` in turn.
unsafe fn world_club_champ_placed_club(comp: usize, list: usize, count: i16, places: &[u32]) -> usize {
    let mut club = exe::comp_util_get_latest_placed_club(comp, places[0]);
    for &place in &places[1..] {
        if world_club_champ_listed(list, count, club) {
            club = exe::comp_util_get_latest_placed_club(comp, place);
        }
    }
    club
}

/// A random entrant: the clubs (of the first club count − 2 × nation count) that `belongs` accepts with reputation at
/// least 5000, then 3500, 2000... (1500 lower each pass) until there are 6 (at most `cap`; the continent's search
/// stops below -2000, the nation's does not), shuffled at the top (`exe::comp_util_sort_and_shuffle_top_clubs`, the
/// first 4 or fewer); the first not yet in the list. None: the "Error" box at `line` and a random club of all.
unsafe fn world_club_champ_random_entrant(list: usize, count: i16, belongs: &dyn Fn(Club) -> bool, cap: i16, floor: bool, line: u32) -> usize {
    let mut candidates: Vec<usize> = Vec::with_capacity(cap as usize);
    let clubs = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
    let mut threshold: i16 = 5000;
    loop {
        if floor && threshold <= -2000 {
            break;
        }
        candidates.clear();
        for k in 0..clubs.max(0) as isize {
            let club = club_at(k);
            if belongs(club) && club.reputation() >= threshold {
                candidates.push(club.addr());
                if candidates.len() >= cap as usize {
                    break;
                }
            }
        }
        threshold = threshold.wrapping_sub(1500); // rxg_3: the next reputation band
        if candidates.len() >= 6 {
            break;
        }
    }
    let n = candidates.len() as u32;
    exe::comp_util_sort_and_shuffle_top_clubs(candidates.as_mut_ptr() as usize, n, n.min(4));
    if let Some(&club) = candidates.iter().find(|&&c| !world_club_champ_listed(list, count, c)) {
        return club;
    }
    show_error_at(WORLD_CLUB_CHAMP_SOURCE, line);
    club_at(exe::utils_random(clubs) as isize).addr()
}

/// Rule: a continent's Club World Championship entrant is the winner of its club championship (the runner-up when the
/// winner is already in), when the continent has a selected nation or it is 2001; otherwise a random club of the
/// continent with high reputation. The host's entrant is its first league division's champion (then the second and the
/// third placed when already in), when that league is selected or it is 2001; otherwise a random club of the nation.
///
/// `WorldClubChamp::pick_entrant(continent, nation, list, count, club comp)`. With a continent (not -1): the
/// competition is the cup of the league table record (`G_LEAGUE_TABLE`) whose continent is that one and whose nation
/// is 0; none or no cup, Asia's Super Cup, Oceania's Club Championship or the CONCACAF Champions' Cup for those three;
/// a `club comp` other than -1 replaces it. With a competition, and the continent has a selected nation
/// (`exe::key_nation_continent_has_selected_nation`) or the year (+0x40) is 2001: its latest winner
/// (`exe::comp_util_get_latest_placed_club` place 0, place 1 when already listed); a club (not 0) not in the list is
/// the answer. Otherwise `world_club_champ_random_entrant` of the continent's clubs (at most 2000, the error line
/// 0x4fc). With continent -1, the nation's league table record: its first division that is a league division
/// (`exe::comp_util_is_league_division`); with it, and the division's nation selected (+0x11c) or 2001: places 0, 1
/// and 2 in turn; the club not in the list is the answer (a 0 club too). Otherwise the random entrant of the nation's
/// clubs (at most 1000, the error line 0x556).
///
/// Defects of the original: the nation's random search has no reputation floor, so a host nation with fewer than 6
/// clubs makes it loop forever (the 16-bit threshold wraps around); the host's champion is not checked for 0. The copy
/// does the same.
/// Original: `WorldClubChamp::pick_entrant` (0x92ae60, world_club_champ.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn world_club_champ_pick_entrant(this: usize, continent: i32, nation: i32, list: usize, count: u32, club_comp: i32) -> usize {
    let count = count as i16;
    if continent != -1 {
        covered!("rxg_3 continental entrant");
        let mut comp = 0usize;
        let mut record = G_LEAGUE_TABLE;
        while record < LEAGUE_TABLE_END {
            let c = read_usize(record + 4); // the record's continent
            if c != 0 && read_i32(c) == continent && read_usize(record) == 0 {
                comp = read_usize(record + 0x1e); // the continent's club championship
                break;
            }
            record += LEAGUE_TABLE_RECORD;
        }
        if comp == 0 {
            for (key, cup) in [(KEY_CONTINENT_ASIA, KEY_CLUB_COMP_ASIAN_SUPER_CUP), (KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_OCEANIA_CLUB_CHAMPIONSHIP), (KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_CONCACAF_CHAMPIONS_CUP)] {
                if continent == read_i32(key) {
                    comp = world_club_comp_record(read_i32(cup));
                    break;
                }
            }
        }
        if club_comp != -1 {
            comp = world_club_comp_record(club_comp);
        }
        if comp != 0 {
            let selected = exe::key_nation_continent_has_selected_nation(read_usize(G_CONTINENT_TABLE).wrapping_add((continent as usize).wrapping_mul(0xc6))) != 0;
            if selected || read_u16(this + 0x40) == 2001 { // +0x40: the season year
                let mut club = exe::comp_util_get_latest_placed_club(comp, 0);
                if club != 0 {
                    if world_club_champ_listed(list, count, club) {
                        club = exe::comp_util_get_latest_placed_club(comp, 1); // the runner-up
                    }
                    if !world_club_champ_listed(list, count, club) {
                        return club;
                    }
                }
            }
        }
        let belongs = |club: Club| {
            let n = club.nation();
            !n.is_null() && n.continent() != 0 && read_i32(n.continent()) == continent
        };
        return world_club_champ_random_entrant(list, count, &belongs, 2000, true, 0x4fc);
    }
    covered!("rxg_3 host entrant");
    let mut record = G_LEAGUE_TABLE;
    while record < LEAGUE_TABLE_END {
        let n = read_usize(record);
        if n != 0 && read_i32(n) == nation {
            break;
        }
        record += LEAGUE_TABLE_RECORD;
    }
    if record < LEAGUE_TABLE_END {
        let divisions = read_i32(record + 0xc);
        let mut k: i16 = 0;
        while (k as i32) < divisions {
            let entry = read_usize(read_usize(record + 0x10) + 4 * k as usize);
            if exe::comp_util_is_league_division(read_i32(read_usize(entry + 4))) != 0 {
                let comp = read_usize(read_usize(read_usize(record + 0x10) + 4 * k as usize) + 4);
                if comp != 0 && (Nation(read_usize(comp + competition::NATION)).league_selected() != 0 || read_u16(this + 0x40) == 2001) {
                    let club = world_club_champ_placed_club(comp, list, count, &[0, 1, 2]);
                    if !world_club_champ_listed(list, count, club) {
                        return club;
                    }
                }
                break;
            }
            k += 1;
        }
    }
    let belongs = |club: Club| !club.nation().is_null() && read_i32(club.nation().addr()) == nation;
    world_club_champ_random_entrant(list, count, &belongs, 1000, false, 0x556)
}

/// Comparer for `world_club_champ_pick_entrant`: the original only, with the plan: the answer is a club of the table.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_pick_entrant(this: usize, continent: i32, nation: i32, list: usize, count: u32, club_comp: i32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, i32, i32, usize, u32, i32) -> usize>(IDX_WORLD_CLUB_CHAMP_PICK_ENTRANT)(this, continent, nation, list, count, club_comp);
    let first = read_usize(G_CLUB_TABLE);
    let ok = r >= first && (r - first) % club::SIZE == 0 && (r - first) / club::SIZE < read_u32(G_CLUB_COUNT) as usize;
    SCOREBOARD.record(ok, || format!("world_club_champ_pick_entrant({}, {}, count {}): {:#x} is not a club", continent, nation, count, r));
    r
}

/// The prize of a club knocked out of the Club World Championship: 2,500,000 to its finances (`exe::
/// financetable_get_club_finance` on `G_FINANCE_TABLE`, asked twice as the original does; none, nothing).
unsafe fn world_club_champ_pay_knockout_prize(club: usize) {
    if exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club) != 0 {
        exe::finance_add_prize_money(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club), 2_500_000);
    }
}

/// Rule: the three group winners and the best runner-up (the three runners-up ranked in a table of their own) go to a
/// four-club knockout stage; every other club gets 2,500,000 as it goes out.
///
/// `WorldClubChamp::create_knockout_stage()`: the list of 4 (`exe::crt_malloc`(0x10); none: the "Error" box at line
/// 0x354 and nothing else) with the winners of the championship's own table and of its two group stages; a scratch
/// League_Stage of 3 (`FN_LEAGUE_STAGE_LEAGUE_STAGE` with this, 3, no list, the competition, the win and draw points,
/// the tie-breaks, the promoted count, the year, stage -2, flags 2) whose table rows take the three runners-up's rows
/// (0x3b bytes, its head-to-head and position history pointers cleared), sorted (`exe::league_sort_table`); its first is the fourth
/// entrant and the scratch stage is deleted (its vtable's first slot with 1). Then the cup's rounds
/// (`comp_vtable::CREATE_SCHEDULE` with 2) and a Cup_Stage of 4 (`FN_CUP_STAGE_CUP_STAGE`: the list, the rounds, the
/// competition, the table, the year, 2, 2, the id, 0x14) into stage 2; the rounds and the list freed. No stage: the
/// box at line 0x387. Otherwise the first round set up (`exe::cup_set_up_round`), `league::CURRENT_STAGE` = 2 and the
/// prize (`world_club_champ_pay_knockout_prize`) for the third and the fourth of the three groups and for the
/// runners-up other than the fourth entrant.
///
/// Defects of the original: the fourth entrant is read from the list after it is freed (the copy reads it before);
/// a failed `new` of the scratch stage writes through a null pointer.
/// Original: `WorldClubChamp::create_knockout_stage` (0x92a140, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_create_knockout_stage(this: usize) {
    let l = League(this);
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(WORLD_CLUB_CHAMP_SOURCE, 0x354);
        return;
    }
    covered!("rxg_3 club world championship knockout stage");
    // the three group tables: the championship's own and its stages 0 and 1
    let tables = [l.table(), read_usize(read_usize(l.stages()) + league::TABLE), read_usize(read_usize(l.stages() + 4) + league::TABLE)];
    for (k, &t) in tables.iter().enumerate() {
        write_usize(list + 4 * k, read_usize(t)); // the group winner
    }
    let e = exe::crt_operator_new(0xee);
    let runners_up = if e != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(e, this, 3, 0, 0, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32, 0,
            this + league::TIEBREAKS, this + league::PROMOTED_COUNT, l.year() as u16 as u32, -2i32 as u32, 0, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    };
    for (k, &t) in tables.iter().enumerate() {
        let row = read_usize(runners_up + league::TABLE) + k * league_table_row::SIZE;
        for b in 0..league_table_row::SIZE {
            write_u8(row + b, read_u8(t + league_table_row::SIZE + b)); // the group's second row
        }
        write_u32(row + league_table_row::POSITION_HISTORY, 0);
        write_u32(row + league_table_row::H2H_ENTRIES, 0);
    }
    exe::league_sort_table(runners_up, 0usize);
    let best_second = read_usize(read_usize(runners_up + league::TABLE));
    write_usize(list + 0xc, best_second);
    if runners_up != 0 {
        let delete: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(runners_up)));
        delete(runners_up, 1);
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = schedule(this, 2, &mut rounds, &mut id, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 4, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 2, 2, id as u16 as u32, 0x14, 0, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(l.stages() + 8, stage);
    exe::crt_free(table);
    exe::crt_free(list);
    if read_usize(l.stages() + 8) == 0 {
        show_error_at(WORLD_CLUB_CHAMP_SOURCE, 0x387);
        return;
    }
    exe::cup_set_up_round(read_usize(l.stages() + 8), 0);
    write_u32(this + league::CURRENT_STAGE, 2);
    let tables = [l.table(), read_usize(read_usize(l.stages()) + league::TABLE), read_usize(read_usize(l.stages() + 4) + league::TABLE)];
    for &t in &tables {
        world_club_champ_pay_knockout_prize(read_usize(t + 2 * league_table_row::SIZE)); // third
        world_club_champ_pay_knockout_prize(read_usize(t + 3 * league_table_row::SIZE)); // fourth
    }
    for &t in &tables {
        let second = read_usize(t + league_table_row::SIZE);
        if best_second != second {
            world_club_champ_pay_knockout_prize(second); // rxg_3: a runner-up that goes out
        }
    }
}

/// Comparer for `world_club_champ_create_knockout_stage`: it allocates, builds the stage and pays: the original only,
/// with the plan: with a stage 2, the current stage is 2.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_create_knockout_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WORLD_CLUB_CHAMP_CREATE_KNOCKOUT_STAGE)(this);
    let stage = read_usize(League(this).stages() + 8);
    SCOREBOARD.record(stage == 0 || read_i32(this + league::CURRENT_STAGE) == 2, || format!("world_club_champ_create_knockout_stage({:#x}): stage {:#x}, current {}", this, stage, read_i32(this + league::CURRENT_STAGE)));
}
