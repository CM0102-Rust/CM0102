// ---------- sx04c_20: the old international awards: the object, its five awards and their days (award/old_international_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\old_international_awards.cpp" (the error box).
const OLD_INTERNATIONAL_AWARDS_CPP: usize = 0xa6a2e0;
/// `OldInternationalAwards::init_awards(file)` (0x79e5f0, thiscall, ret 4), through its hook.
const FN_OLD_INTERNATIONAL_AWARDS_INIT: usize = 0x79e5f0;
/// `nation_awards_award_from_shortlist` (0x768b20, thiscall(today, award), ret 8).
const FN_NATION_AWARDS_WINNER_FROM_SHORTLIST: usize = 0x768b20;
/// `nation_awards_award_top_three_from_ratings` (0x768720, thiscall(today, award, year ratings, continent, a, b, c), ret
/// 0x1c).
const FN_NATION_AWARDS_CONTINENT_TOP_THREE: usize = 0x768720;

/// The old international awards' class: the vtable 0x96e1a8, no nation (id 1), type 4, no month ratings.
const OLD_INTERNATIONAL_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96e1a8, nation_key: None, nation_id: 1, kind: 4, month_ratings: None };

/// Builds the old international awards (`nation_awards_construct` with `OLD_INTERNATIONAL_AWARDS`): the saved awards
/// with a file, else `OldInternationalAwards::init_awards(file)`. Returns this. The award manager builds this class
/// instead of the current international one only with a database whose newer award keys are missing (−1).
/// Original: `OldInternationalAwards::OldInternationalAwards` (0x79e580, old_international_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn old_international_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &OLD_INTERNATIONAL_AWARDS, file, core::mem::transmute(FN_OLD_INTERNATIONAL_AWARDS_INIT))
}

/// Builds the five old international year awards (`nation_awards_build`, the error box at line 0x62), no competition,
/// kind 1: the FIFA world player of the year (national and world reputations 9000/8000), with a shortlist of the scope
/// the original keeps on its stack (a 14-byte record: kind 5, three −1 dwords, 0xa); the world (9000/8000), African
/// (7000/5250), European (9000/8000) and South American footballers of the year (7000/6000).
/// Original: `OldInternationalAwards::init_awards` (0x79e5f0, old_international_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn old_international_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let mut scope = [0u8; 14];
    scope[0] = 5;
    scope[1..13].fill(0xff);
    scope[13] = 0xa;
    let year = |i: u32, key: usize, national: u32, world: u32, scope: u32| AwardSpec::Year([n, i, k(key), national, world, u32::MAX, 1, scope, 0, f, 1]);
    let specs = [
        year(0, KEY_STAFF_COMP_FIFA_WORLD_PLAYER_OF_THE_YEAR, 9000, 8000, scope.as_ptr() as u32),
        year(1, KEY_STAFF_COMP_WORLD_FOOTBALLER_OF_THE_YEAR, 9000, 8000, 0),
        year(2, KEY_STAFF_COMP_AFRICAN_FOOTBALLER_OF_THE_YEAR, 7000, 5250, 0),
        year(3, KEY_STAFF_COMP_EUROPEAN_FOOTBALLER_OF_THE_YEAR, 9000, 8000, 0),
        year(4, KEY_STAFF_COMP_SOUTH_AMERICAN_FOOTBALLER_OF_THE_YEAR, 7000, 6000, 0),
    ];
    covered!("sx04c_20 old international awards built");
    nation_awards_build(this, &specs, OLD_INTERNATIONAL_AWARDS_CPP, 0x62);
}

/// The old international awards' days, outside 2001: on 6 May, the FIFA world player of the year (award 0) from the
/// award manager's world ratings (`award_player_of_year_from_world_ratings`, mode 2); on 6 June, award 0's winner from
/// its shortlist (`nation_awards_award_from_shortlist`) and the world footballer of the year (award 1, mode 3); on 16
/// June, the best three of Africa, Europe and South America (awards 2 to 4, `nation_awards_award_top_three_from_ratings`
/// with the world ratings, the continent key and 0, 1, 0). No base month check.
/// Original: `OldInternationalAwards::daily_update` (0x79e890, old_international_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn old_international_awards_daily_update(this: usize, today: usize) {
    if read_u16(today + cm_date::YEAR) == 0x7d1 {
        return;
    }
    if awards_day_is(today, 6, 4) {
        covered!("sx04c_20 old world player of the year");
        award_player_of_year_from_world_ratings(this, today, nation_award(this, 0), [-1, -1, -1, -1, -1, 2, -1]);
    }
    if awards_day_is(today, 6, 5) {
        let shortlist: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_NATION_AWARDS_WINNER_FROM_SHORTLIST);
        shortlist(this, today, nation_award(this, 0));
        award_player_of_year_from_world_ratings(this, today, nation_award(this, 1), [-1, -1, -1, -1, -1, 3, -1]);
    }
    if awards_day_is(today, 0x10, 5) {
        let top_three: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, u32, u32) = core::mem::transmute(FN_NATION_AWARDS_CONTINENT_TOP_THREE);
        let ratings = read_usize(read_usize(G_AWARD_MANAGER) + AWARD_MANAGER_WORLD_RATINGS);
        for (k, continent) in [KEY_CONTINENT_AFRICA, KEY_CONTINENT_EUROPE, KEY_CONTINENT_SOUTH_AMERICA].iter().enumerate() {
            top_three(this, today, nation_award(this, 2 + k), ratings, read_u32(*continent), 0, 1, 0);
        }
    }
}

pub(crate) unsafe extern "thiscall" fn compare_old_international_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_OLD_INTERNATIONAL_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &OLD_INTERNATIONAL_AWARDS, 5, "old_international_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_old_international_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_OLD_INTERNATIONAL_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "old_international_awards_init");
}

/// Comparer for `old_international_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_old_international_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_OLD_INTERNATIONAL_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- sx04c_21: the old Irish awards: the object, its seventeen awards and the season's end (award/old_ireland_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\old_ireland_awards.cpp" (the error boxes).
const OLD_IRELAND_AWARDS_CPP: usize = 0xa6a324;
/// `OldIrelandAwards::init_awards(file)` (0x79eb40, thiscall, ret 4), through its hook.
const FN_OLD_IRELAND_AWARDS_INIT: usize = 0x79eb40;

/// The old Irish awards' class: the vtable 0x96e1bc, the Republic of Ireland (`KEY_NATION_REPUBLIC_OF_IRELAND`), nation
/// id 0xc, type 1, with month ratings (the error box at line 0x56 when they cannot be built).
const OLD_IRELAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96e1bc, nation_key: Some(KEY_NATION_REPUBLIC_OF_IRELAND), nation_id: 0xc, kind: 1,
    month_ratings: Some((OLD_IRELAND_AWARDS_CPP, 0x56)) };

/// Builds the old Irish awards (`nation_awards_construct` with `OLD_IRELAND_AWARDS`): the saved awards with a file,
/// else the month ratings and `OldIrelandAwards::init_awards(file)`. Returns this. The award manager builds this class
/// instead of the current Irish one only with a database whose newer award keys are missing (−1).
/// Original: `OldIrelandAwards::OldIrelandAwards` (0x79ea00, old_ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn old_ireland_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &OLD_IRELAND_AWARDS, file, core::mem::transmute(FN_OLD_IRELAND_AWARDS_INIT))
}

/// Builds the seventeen old Irish awards (`nation_awards_build`, the error box at line 0x7e), kind 1, no scope: the
/// Irish player (national and world reputations 3000/1500), young player (1500/750) and personality of the year (0/0),
/// no competition; then for the Premier Division the team of the week (team award, 1000/500, span 1), the player
/// (1500/750) and young player of the year (500/250), the golden boot (500/250, option 1), the team of the year
/// (1500/750), the manager of the year (2500/1200, not for players) and the manager of the month (a month award from
/// September of the current year to April of the next, 2000/1000); and the same for the First Division (500/250,
/// 750/400, 300/150, the bronze boot 500/250, 500/250, 1000/500, 1000/500).
/// Original: `OldIrelandAwards::init_awards` (0x79eb40, old_ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn old_ireland_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION), k(KEY_CLUB_COMP_IRISH_FIRST_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, players]);
    let team = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Team([n, i, k(key), national, world, comp, 1, 0, f, 1]);
    let month = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Month([n, i, k(key), national, world, comp, 8, y, 3, y + 1, f, 0]);
    let none = u32::MAX;
    let specs = [
        year(0, KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_YEAR, 3000, 1500, none, 0, 1),
        year(1, KEY_STAFF_COMP_IRISH_YOUNG_PLAYER_OF_THE_YEAR, 1500, 750, none, 0, 1),
        year(2, KEY_STAFF_COMP_IRISH_PERSONALITY_OF_THE_YEAR, 0, 0, none, 0, 1),
        team(3, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_TEAM_OF_THE_WEEK, 1000, 500, d1),
        year(4, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_PLAYER_OF_THE_YEA, 1500, 750, d1, 0, 1),
        year(5, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_YOUNG_PLAYER_OF_T, 500, 250, d1, 0, 1),
        year(6, KEY_STAFF_COMP_IRISH_LEAGUE_GOLDEN_BOOT, 500, 250, d1, 1, 1),
        team(7, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_TEAM_OF_THE_YEAR, 1500, 750, d1),
        year(8, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_MANAGER_OF_THE_YE, 2500, 1200, d1, 0, 0),
        month(9, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_MANAGER_OF_THE_MO, 2000, 1000, d1),
        team(10, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, 500, 250, d2),
        year(11, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_PLAYER_OF_THE_YEAR, 750, 400, d2, 0, 1),
        year(12, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_YOUNG_PLAYER_OF_THE, 300, 150, d2, 0, 1),
        year(13, KEY_STAFF_COMP_IRISH_LEAGUE_BRONZE_BOOT, 500, 250, d2, 1, 1),
        team(14, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_TEAM_OF_THE_YEAR, 500, 250, d2),
        year(15, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_MANAGER_OF_THE_YEAR, 1000, 500, d2, 0, 0),
        month(16, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_MANAGER_OF_THE_MONT, 1000, 500, d2),
    ];
    covered!("sx04c_21 old irish awards built");
    nation_awards_build(this, &specs, OLD_IRELAND_AWARDS_CPP, 0x7e);
}

/// The old Irish awards' day: on 1 May (`awards_day_is`), the Irish player, young player (filters as the original passes
/// them, the last 0x17) and personality of the year (mode 5) from the award manager's world ratings
/// (`award_player_of_year_from_world_ratings`); then, for each division, the player (statistic 0x11), the young player
/// (up to 23) and the top goalscorer (2) of the year from its stats, its team of the season and its manager of the
/// year, both managers of the year from the Premier Division (defect of the original: the First Division award goes to
/// a Premier Division manager). Every day, on the nation's season end day (`is_season_end_day`), the two managers of
/// the month move on (with today's year); then the base daily update.
/// Original: `OldIrelandAwards::daily_update` (0x79f250, old_ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn old_ireland_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 1, 4) {
        covered!("sx04c_21 old irish awards day");
        let irl = read_i32(KEY_NATION_REPUBLIC_OF_IRELAND);
        for (k, filters) in [(0, [irl, -1, -1, -1, -1, 0, -1]), (1, [irl, -1, -1, -1, -1, 0, 0x17]), (2, [-1, irl, -1, -1, -1, 5, -1])] {
            award_player_of_year_from_world_ratings(this, today, nation_award(this, k), filters);
        }
        for (key, first) in [(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION, 4), (KEY_CLUB_COMP_IRISH_FIRST_DIVISION, 11)] {
            for (k, age, stat) in [(0, -1, 0x11), (1, 0x17, 0x11), (2, -1, 2)] {
                award_player_of_year(this, key, today, nation_award(this, first + k), [age, 0, stat, -1, -1, -1, -1]);
            }
            award_team_of_season(this, key, nation_award(this, first + 3));
            award_manager_of_year(this, today, nation_award(this, first + 4), KEY_CLUB_COMP_IRISH_PREMIER_DIVISION);
        }
    }
    if is_season_end_day(read_usize(this + nation_awards_fields::NATION), today) {
        covered!("sx04c_21 month awards move on");
        month_award_start_new_season(nation_award(this, 9), read_u16(today + cm_date::YEAR));
        month_award_start_new_season(nation_award(this, 16), read_u16(today + cm_date::YEAR));
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_old_ireland_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_OLD_IRELAND_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &OLD_IRELAND_AWARDS, 17, "old_ireland_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_old_ireland_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_OLD_IRELAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "old_ireland_awards_init");
}

/// Comparer for `old_ireland_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_old_ireland_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_OLD_IRELAND_AWARDS_DAILY_UPDATE)(this, today)
}

// --- sx20_3: a person's name against a text (staff_name_equals 0x84b8b0) and two orders of the shortlist manager:
// the open slots first (0x83b690) and the id pairs by their second id (0x844740) (shortlist_manager.cpp) ---

/// Whether the name of `person` (`database_format_staff_name` into a local of 500 bytes, style 1) is exactly `text`;
/// false without a person.
/// Original: `staff_name_equals` (0x84b8b0, shortlist_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn staff_name_equals(person: usize, text: usize) -> u32 {
    if person == 0 {
        return 0;
    }
    covered!("sx20_3 staff name compared");
    let mut name = [0u8; 0x1f4];
    exe::database_format_staff_name(person, name.as_mut_ptr() as usize, 0x1f4, 1); // sx20_3: the name style
    guio_same_c_string(name.as_ptr() as usize, text) as u32 // sx20_3: the names match
}

/// The qsort order of a club's shortlist slots: a slot with a target (`shortlist_slot::TARGET_STAFF_ID`) or an offer
/// (`shortlist_slot::OFFER_REF`) above -1 goes after one without; two open slots by price
/// (`shortlist_slot::PRICE`), highest first; equal prices answer 1 (the order is never 0).
/// Original: `shortlist_compare_slots_open_first` (0x83b690, shortlist_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn shortlist_compare_slots_open_first(a: usize, b: usize) -> i32 {
    if read_i32(a + shortlist_slot::TARGET_STAFF_ID) > -1 {
        return 1;
    }
    if read_i32(b + shortlist_slot::TARGET_STAFF_ID) > -1 {
        return -1;
    }
    if read_i32(a + shortlist_slot::OFFER_REF) > -1 {
        return 1;
    }
    if read_i32(b + shortlist_slot::OFFER_REF) > -1 {
        return -1;
    }
    covered!("sx20_3 open slots by price");
    let by_price = read_i32(b + shortlist_slot::PRICE).wrapping_sub(read_i32(a + shortlist_slot::PRICE)); // sx20_3: highest price first
    if by_price != 0 { by_price } else { 1 }
}

/// The bsearch / qsort order of the shortlist manager's id pairs (two dwords: +0 the first id, +4 the second): a
/// null pair before everything; by the second id; with the same second id, a pair whose first id is -1 (on either
/// side) matches (0), otherwise by the first id.
/// Original: `compare_id_pair_keys_by_second_id` (0x844740, shortlist_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_id_pair_keys_by_second_id(a: usize, b: usize) -> i32 {
    if a == 0 {
        return -1;
    }
    if b == 0 {
        return 1;
    }
    if read_i32(a + 4) != read_i32(b + 4) {
        return read_i32(a + 4).wrapping_sub(read_i32(b + 4));
    }
    covered!("sx20_3 same second id");
    if read_i32(a) == -1 || read_i32(b) == -1 { // sx20_3: -1 matches any first id
        return 0;
    }
    read_i32(a).wrapping_sub(read_i32(b))
}

/// Runs a two-argument cdecl routine that only reads side by side: the answers must match.
unsafe fn sx20_compare_pure(name: &str, a: usize, b: usize, original: unsafe extern "C" fn(usize, usize) -> i32,
                            copy: unsafe extern "C" fn(usize, usize) -> i32) -> i32 {
    let r = original(a, b);
    let n = copy(a, b);
    SCOREBOARD.record(r == n, || format!("{}({:#x}, {:#x}) original={} rust={}", name, a, b, r, n));
    r
}

/// Comparer for `staff_name_equals`.
pub(crate) unsafe extern "C" fn compare_staff_name_equals(person: usize, text: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_STAFF_NAME_EQUALS)(person, text);
    let n = staff_name_equals(person, text);
    SCOREBOARD.record(r == n, || format!("staff_name_equals({:#x}, {:?}) original={} rust={}", person,
        if text == 0 { Vec::new() } else { c_string_bytes(text) }, r, n));
    r
}

/// Comparer for `shortlist_compare_slots_open_first`.
pub(crate) unsafe extern "C" fn compare_shortlist_compare_slots_open_first(a: usize, b: usize) -> i32 {
    sx20_compare_pure("shortlist_compare_slots_open_first", a, b,
        original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_SHORTLIST_COMPARE_SLOTS_OPEN_FIRST), shortlist_compare_slots_open_first)
}

/// Comparer for `compare_id_pair_keys_by_second_id`.
pub(crate) unsafe extern "C" fn compare_compare_id_pair_keys_by_second_id(a: usize, b: usize) -> i32 {
    sx20_compare_pure("compare_id_pair_keys_by_second_id", a, b,
        original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_COMPARE_ID_PAIR_KEYS_BY_SECOND_ID), compare_id_pair_keys_by_second_id)
}

// --- sx20_4: clearing a contract's bonuses and release clauses (staff_contracts.cpp, 0x85f800) and the order of the
// shortlist position lists (shortlist_manager.cpp, 0x83b670) ---

/// Removes every bonus and release clause of a contract: the goal, assist and clean sheet bonuses become -1, the
/// non-promotion, minimum fee, 0x1e, relegation and manager job clause flags 0, and it is no longer leaving on a
/// Bosman nor has a transfer arranged (-1).
/// Original: `STAFF_CONTRACT::clear_bonuses_and_clauses` (0x85f800, staff_contracts.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn staff_contract_clear_bonuses_and_clauses(this: Contract) {
    covered!("sx20_4 contract bonuses cleared");
    this.set_leaving_on_bosman(0);
    this.set_transfer_arranged_for(usize::MAX);
    this.set_non_promotion_rc(0);
    this.set_minimum_fee_rc(0);
    write_u8(this.addr() + 0x1e, 0); // a release clause flag between minimum fee and relegation
    this.set_relegation_rc(0);
    this.set_manager_job_rc(0);
    this.set_goal_bonus(-1); // sx20_4: no goal bonus
    write_i32(this.addr() + contract::ASSIST_BONUS, -1);
    write_i32(this.addr() + contract::CLEAN_SHEET_BONUS, -1);
}

/// The qsort order of the shortlist position lists (12-byte entries): by the value at +8, lowest first, then by the
/// key at +4.
/// Original: `shortlist_compare_by_value_then_key` (0x83b670, shortlist_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn shortlist_compare_by_value_then_key(a: usize, b: usize) -> i32 {
    covered!("sx20_4 position list order");
    let by_value = read_i32(a + 8).wrapping_sub(read_i32(b + 8)); // sx20_4: lowest value first
    if by_value != 0 {
        return by_value;
    }
    read_i32(a + 4).wrapping_sub(read_i32(b + 4))
}

/// Comparer for `staff_contract_clear_bonuses_and_clauses`: side by side over the contract (+0x10..+0x4e).
pub(crate) unsafe extern "thiscall" fn compare_staff_contract_clear_bonuses_and_clauses(this: Contract) {
    let original = original_fn::<unsafe extern "thiscall" fn(Contract)>(IDX_STAFF_CONTRACT_CLEAR_BONUSES_AND_CLAUSES);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(this.addr() + contract::GOAL_BONUS, 0x3e)],
        || original(this), || staff_contract_clear_bonuses_and_clauses(this));
    SCOREBOARD.record(same, || format!("staff_contract_clear_bonuses_and_clauses({:#x}) {:?}", this.addr(), first_differences(&mo, &mr)));
}

/// Comparer for `shortlist_compare_by_value_then_key`.
pub(crate) unsafe extern "C" fn compare_shortlist_compare_by_value_then_key(a: usize, b: usize) -> i32 {
    sx20_compare_pure("shortlist_compare_by_value_then_key", a, b,
        original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_SHORTLIST_COMPARE_BY_VALUE_THEN_KEY), shortlist_compare_by_value_then_key)
}

// --- sx20_5: building the shortlist manager, the initial shortlists and rebuilding one club's shortlist
// (shortlist_manager.cpp: Shortlist_Manager::Shortlist_Manager 0x839a80, create_initial_shortlists 0x83a1b0,
// rebuild_club_shortlist 0x84abe0) ---

/// shortlist_manager.cpp, the source path of the error boxes.
pub(crate) const SHORTLIST_MANAGER_SOURCE: usize = 0xa825a4;
/// A club's shortlist: `SHORTLIST_SLOTS` slots of `SHORTLIST_SLOT_SIZE` bytes; the club entries are 9 bytes (+0 the
/// slots, `club_shortlist::ACTIVE`, +5 a copy of the club reputation, `club_shortlist::DAYS`).
pub(crate) const SHORTLIST_SLOT_SIZE: usize = 0x25;
pub(crate) const SHORTLIST_SLOTS: usize = 40;
pub(crate) const SHORTLIST_CLUB_ENTRY_SIZE: usize = 9;
/// Shortlist_Manager::build_position_lists and Shortlist_Manager::sort_position_lists, called through the exe.
pub(crate) const SHORTLIST_BUILD_POSITION_LISTS: usize = 0x839e60;
const SHORTLIST_SORT_POSITION_LISTS: usize = 0x83a780;
/// Shortlist_Manager::load, called through the exe.
const SHORTLIST_LOAD: usize = 0x83a9d0;

/// Empties a shortlist slot: +0 = 0xb, no position, valuation, price ceiling or price, no target, replacement or
/// offer (-1), flag bits 1-4 set and bits 0 and 5 cleared (bits 6-7 keep what the memory held), index -1 and the date
/// 1/1997.
pub(crate) unsafe fn shortlist_slot_reset(slot: ShortlistSlot) {
    write_u8(slot.addr(), 0xb); // the slot's +0 byte
    slot.set_position(0);
    slot.set_valuation(0);
    slot.set_max_price(0);
    slot.set_price(0);
    slot.set_target_staff_id(usize::MAX);
    slot.set_replacement_staff_id(u32::MAX);
    slot.set_flags(slot.flags() | 0x1e);
    slot.set_offer_ref(-1);
    slot.set_flags(slot.flags() & 0xfe);
    slot.set_index(-1);
    slot.set_flags(slot.flags() & 0xdf);
    let (mut date, mut scratch) = ([0u8; 8], [0u8; 8]);
    exe::new_date(date.as_mut_ptr() as usize, 1, 0x7cd);
    exe::date_operator_3d(slot.date_addr(), scratch.as_mut_ptr() as usize, date.as_ptr() as usize);
}

/// Builds the shortlist manager: the 9-byte club entry table at `shortlist_manager_fields::CLUB_SHORTLISTS` (out of
/// memory: the error box, line 0x54, and the game stops) and the 32 position lists cleared. With a saved game `save`,
/// loads everything from it (`Shortlist_Manager::load`). Otherwise each club gets its 40 empty slots
/// (`shortlist_slot_reset`; out of memory: line 0x6f and the game stops), inactive, its reputation copied and the
/// day counter 0; the pair arrays and their counts are cleared and the position lists built
/// (`Shortlist_Manager::build_position_lists`). Returns `this`.
/// Defect of the original: bits 6-7 of each slot's flags are never set (what `malloc` left there).
/// Original: `Shortlist_Manager::Shortlist_Manager` (0x839a80, shortlist_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn shortlist_manager_shortlist_manager(this: usize, save: usize) -> usize {
    use shortlist_manager_fields as f;
    let table = exe::crt_malloc(read_u32(G_CLUB_COUNT).wrapping_mul(SHORTLIST_CLUB_ENTRY_SIZE as u32));
    write_usize(this + f::CLUB_SHORTLISTS, table);
    if table == 0 {
        fatal_error_at(SHORTLIST_MANAGER_SOURCE, 0x54);
    }
    for k in 0..32 {
        write_usize(this + f::POSITION_LISTS_BY_PERSON + 4 * k, 0);
    }
    if save != 0 {
        let load: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(SHORTLIST_LOAD);
        load(this, save);
        return this;
    }
    for i in 0..read_i32(G_CLUB_COUNT) {
        let entry = read_usize(this + f::CLUB_SHORTLISTS) + SHORTLIST_CLUB_ENTRY_SIZE * i as usize;
        write_usize(entry, exe::crt_malloc((SHORTLIST_SLOTS * SHORTLIST_SLOT_SIZE) as u32));
        if read_usize(entry) == 0 {
            fatal_error_at(SHORTLIST_MANAGER_SOURCE, 0x6f);
        }
        write_u8(entry + club_shortlist::ACTIVE, 0);
        write_i16(entry + 5, club_at(i as isize).reputation()); // the club reputation copy
        write_u8(entry + club_shortlist::DAYS, 0);
        for s in 0..SHORTLIST_SLOTS {
            shortlist_slot_reset(ShortlistSlot(read_usize(entry) + s * SHORTLIST_SLOT_SIZE));
        }
    }
    covered!("sx20_5 shortlist manager built");
    for o in [f::PAIRS_BY_PERSON_CAPACITY, f::PAIRS_BY_CLUB_CAPACITY, f::PAIRS_BY_PERSON_COUNT, f::PAIRS_BY_CLUB_COUNT, 0, f::PAIRS_BY_CLUB] {
        write_usize(this + o, 0);
    }
    let build: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(SHORTLIST_BUILD_POSITION_LISTS);
    build(this, 1); // sx20_5: the position lists
    this
}

/// `(value − threshold) × factor + threshold` truncated, when the value is above the threshold.
unsafe fn shortlist_wage_above(value: i32, threshold: usize, factor: usize) -> Option<i32> {
    let t = read_f64(threshold);
    if value as f64 > t { Some(ftol((value as f64 - t) * read_f64(factor) + t)) } else { None }
}

/// The wage limits of a foreigner (someone whose nation is not the club's) on a fresh contract, by the club's nation:
/// South Korea halves what passes 1000 and then what passes 2500; Germany, France, Scotland and Holland take a quarter
/// past 20000; Sweden a quarter past 250 (500 for a professional club); Wales, Finland, the Republic of Ireland and
/// Northern Ireland 0.15 past 100 (200); Denmark and Norway 0.1 past 250 (350); Belgium and Portugal raise it to
/// 5 × (club reputation / 500 + 1)² first and then take 0.2 past 250 (500); England, Italy, Spain, Japan and the
/// United States none; any other nation a quarter past 25000.
unsafe fn shortlist_cap_foreign_wage(contract: Contract, club: Club, value: i32) {
    let nation = read_i32(club.nation().addr());
    let is = |keys: &[usize]| keys.iter().any(|&k| read_i32(k) == nation);
    let professional = club.professional_status() == professional_status::PROFESSIONAL;
    let by_status = |amateur: usize, pro: usize| if professional { pro } else { amateur };
    let cap = |v: i32, threshold: usize, factor: usize| {
        if let Some(w) = shortlist_wage_above(v, threshold, factor) {
            contract.set_wage(w);
        }
    };
    if is(&[KEY_NATION_SOUTH_KOREA]) {
        cap(value, rdata::F64_1000, rdata::F64_0_5);
        cap(contract.wage(), 0x9690b0, rdata::F64_0_5); // f64 = 2500.0
    } else if is(&[KEY_NATION_GERMANY, KEY_NATION_FRANCE, KEY_NATION_SCOTLAND, KEY_NATION_HOLLAND]) {
        cap(value, 0x968888, rdata::F64_0_25); // f64 = 20000.0
    } else if is(&[KEY_NATION_SWEDEN]) {
        cap(value, by_status(0x968898, rdata::F64_500), rdata::F64_0_25); // 0x968898: f64 = 250.0
    } else if is(&[KEY_NATION_WALES, KEY_NATION_FINLAND, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_NORTHERN_IRELAND]) {
        cap(value, by_status(rdata::F64_100, rdata::F64_200), rdata::F64_0_15);
    } else if is(&[KEY_NATION_DENMARK, KEY_NATION_NORWAY]) {
        cap(value, by_status(0x968898, 0x96f870), rdata::F64_0_1); // f64 = 250.0, 350.0
    } else if is(&[KEY_NATION_BELGIUM, KEY_NATION_PORTUGAL]) {
        let band = (club.reputation() as i32 / 500 + 1) as i8 as i32;
        let floor = band * band * 5;
        if floor as f64 > value as f64 {
            contract.set_wage(floor);
        }
        cap(contract.wage(), by_status(0x968898, rdata::F64_500), rdata::F64_0_2); // f64 = 250.0
    } else if !is(&[KEY_NATION_ENGLAND, KEY_NATION_ITALY, KEY_NATION_SPAIN, KEY_NATION_JAPAN, KEY_NATION_UNITED_STATES]) {
        cap(value, 0x9688d0, rdata::F64_0_25); // f64 = 25000.0
    }
}

/// The initial shortlists of a new game: every club's squad assessed (`assess_club_squad`, in reputation order, with
/// the progress text "Assessing Club Squads"); then, for each person ("Creating Shortlists"), his club (its B team
/// when it is a linked team of the main club), and, when his contract with it has no wage yet (-1), the default wage
/// (`staff_contract_calc_unset_default_wage` with his squad status) capped for a foreigner by the club's nation
/// (`shortlist_cap_foreign_wage`); a player gets his value (`contract_manager_calc_player_value`, human clubs flagged).
/// Then the position lists are sorted and every club's transfer budget shared across its slots
/// (`allocate_transfer_budget`, in reputation order). The progress goes out every 100 clubs and at the end.
/// Original: `Shortlist_Manager::create_initial_shortlists` (0x83a1b0, shortlist_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn shortlist_manager_create_initial_shortlists(this: usize) {
    let mut text = [0u8; 0x64];
    let say = |text: &mut [u8; 0x64], s: usize| {
        let f: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        f(text.as_mut_ptr() as usize, s);
    };
    let progress = |text: &[u8; 0x64], i: i32| {
        if i % 100 == 0 {
            exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, text.as_ptr() as usize, i, read_u32(G_CLUB_COUNT), -1);
        }
    };
    let by_reputation = |i: i32| club_at(read_i32(read_usize(G_CLUB_REPUTATION_ORDER) + 4 * i as usize) as isize);
    say(&mut text, 0xa825ec); // "Assessing Club Squads"
    for i in 0..read_i32(G_CLUB_COUNT) {
        progress(&text, i);
        let club = by_reputation(i);
        exe::shortlist_manager_assess_club_squad(this, shortlist_club_entry(this, club.addr()), club, 0, 1);
    }
    say(&mut text, 0xa825d8); // "Creating Shortlists"
    for k in 0..read_i32(G_STAFF_COUNT) {
        let person = staff_at(k as isize);
        let mut club = person.club_job();
        if !club.is_null() {
            let mut reserve = 0u32;
            let b = exe::club_get_linked_b_team(club, &mut reserve, 1);
            if b != 0 && reserve == 0 {
                club = Club(b);
            }
        }
        let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), person, club));
        if !club.is_null() && !contract.is_null() && contract.wage() == -1 {
            covered!("sx20_5 default wage");
            // simplification: the original pushes the status in a register whose high bytes are leftovers (read as a byte)
            let status = (contract.squad_status() >> 4) as i32; // sx20_5: the squad status
            let value = ftol(exe::staff_contract_calc_unset_default_wage(contract, person, club, 1, status, 0xb, 0));
            contract.set_wage(value);
            if !club.nation().is_null() && person.nation() != club.nation() {
                shortlist_cap_foreign_wage(contract, club, value);
            }
        }
        if !person.player().is_null() {
            let human = !club.is_null() && exe::human_manager_is_human_club(club, 0, 1, 0, 0) != 0;
            person.set_value(exe::contract_manager_calc_player_value(read_usize(G_CONTRACT_MANAGER), person, club, 0, -1, human as u32) as usize);
        }
    }
    let sort: unsafe extern "thiscall" fn(usize) = core::mem::transmute(SHORTLIST_SORT_POSITION_LISTS);
    sort(this);
    for i in 0..read_i32(G_CLUB_COUNT) {
        progress(&text, i);
        exe::shortlist_manager_allocate_transfer_budget(this, by_reputation(i)); // sx20_5: the transfer budgets
    }
    exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, text.as_ptr() as usize, read_i32(G_CLUB_COUNT), read_u32(G_CLUB_COUNT), -1);
}

/// Rebuilds one club's shortlist (nothing for a national team): its slot targets released
/// (`shortlist_manager_release_club_slot_targets`), each of its shortlist pairs taken out of both sorted pair arrays
/// (`collect_club_shortlist_entries`, `remove_sorted_pair`), its squad assessed again (`assess_club_squad`) and,
/// for a computer club, its transfer budget shared again (`allocate_transfer_budget`). Then the value of each of its
/// 50 squad players with a valid id (`contract_manager_calc_player_value`): for a human club (`human_manager_is_human_club`
/// with 1, 1) flagged as human, except when its manager is on holiday with the holiday option and the player's
/// contract lacks transfer status bit 4.
/// Original: `Shortlist_Manager::rebuild_club_shortlist` (0x84abe0, shortlist_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn shortlist_manager_rebuild_club_shortlist(this: usize, club: Club) {
    let mut list = [0u8; 0xe];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    if exe::database_is_national_team(club) != 0 {
        exe::drop_llist(l);
        return;
    }
    exe::shortlist_manager_release_club_slot_targets(this, club, shortlist_club_entry(this, club.addr()));
    exe::shortlist_manager_collect_club_shortlist_entries(this, club, l);
    write_u32(l + llist::CURSOR, read_u32(l + llist::HEAD));
    loop {
        let pair = exe::llist_get_next(l);
        if pair == 0 {
            break;
        }
        let key = [read_u32(pair), read_u32(pair + 4)];
        remove_sorted_pair(this, &key, 0x757ea0);
        remove_sorted_pair(this + shortlist_manager_fields::PAIRS_BY_CLUB, &key, 0x844740);
    }
    covered!("sx20_5 club shortlist rebuilt");
    exe::shortlist_manager_assess_club_squad(this, shortlist_club_entry(this, club.addr()), club, 0, 1);
    if exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
        exe::shortlist_manager_allocate_transfer_budget(this, club);
    }
    let human = exe::human_manager_is_human_club(club, 1, 1, 0, 0) != 0;
    for k in 0..50 {
        let person = Staff(club.squad(k));
        if person.is_null() || read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
            continue;
        }
        let mut flag = 0u32; // sx20_5: a computer club
        if human {
            let contract = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), person));
            let away = exe::human_manager_is_on_holiday(read_usize(G_HUMAN_MANAGER), exe::database_get_club_manager(club)) != 0
                && exe::human_manager_get_holiday_option(read_usize(G_HUMAN_MANAGER), 0, exe::database_get_club_manager(club)) != 0
                && !contract.is_null();
            if away && contract.transfer_status() & 4 == 0 {
                continue;
            }
            flag = 1;
        }
        person.set_value(exe::contract_manager_calc_player_value(read_usize(G_CONTRACT_MANAGER), person, club, 0, -1, flag) as usize);
    }
    exe::drop_llist(l);
}

/// Comparer for `shortlist_manager_shortlist_manager`.
pub(crate) unsafe extern "thiscall" fn compare_shortlist_manager_shortlist_manager(this: usize, save: usize) -> usize {
    // simplification: allocates the tables and loads the save (cannot run twice); the copy is proven by the career
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_SHORTLIST_MANAGER_SHORTLIST_MANAGER)(this, save)
}

/// Comparer for `shortlist_manager_create_initial_shortlists`.
pub(crate) unsafe extern "thiscall" fn compare_shortlist_manager_create_initial_shortlists(this: usize) {
    // simplification: assesses every squad and shares every budget (cannot run twice); the copy is proven by the career
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SHORTLIST_MANAGER_CREATE_INITIAL_SHORTLISTS)(this)
}

/// Comparer for `shortlist_manager_rebuild_club_shortlist`.
pub(crate) unsafe extern "thiscall" fn compare_shortlist_manager_rebuild_club_shortlist(this: usize, club: Club) {
    // simplification: rebuilds the shortlist and the sorted pair arrays (cannot run twice); the copy is proven by the career
    original_fn::<unsafe extern "thiscall" fn(usize, Club)>(IDX_SHORTLIST_MANAGER_REBUILD_CLUB_SHORTLIST)(this, club)
}

// --- sx20_6: building the staff records (staff_records.cpp, Staff_Records::Staff_Records 0x868390) ---

/// staff_records.cpp, the source path of the error boxes.
pub(crate) const STAFF_RECORDS_SOURCE: usize = 0xa83b78;
/// The size of a manager record (`manager_record`) and the records beyond the non-player count (16 humans).
pub(crate) const MANAGER_RECORD_SIZE: usize = 0xd2;
const STAFF_RECORDS_CD_DRIVE_TYPE_JUMP: usize = 0x86840b;
const STAFF_RECORDS_CD_FOUND_TEST: usize = 0x86844e;

/// The manager record of a non-player (its index is the first dword of the non-player record).
unsafe fn staff_records_record_of_non_player(this: usize, non_player: usize) -> usize {
    read_usize(this + staff_records_fields::MANAGER_RECORDS).wrapping_add((read_i32(non_player) as usize).wrapping_mul(MANAGER_RECORD_SIZE))
}

/// Builds the staff records: waits for the game CD (`wait_for_game_cd`), clears the stored month and year, opens the
/// person and club history temporary lists ("staff history.tmp" with 0x35-byte records, "club history.tmp" with 0x31;
/// `club_history_new_file_list`), and allocates the manager records (non-player count + 16, zeroed) and the history
/// list heads (8 bytes per person and per club); out of memory, the error box (lines 0x87, 0x8f, 0x97) and the
/// records stay half built. With a saved game `save`, loads them (`Staff_Records::load`); without one, or when the
/// load fails, every manager record gets no owner, season nation, national nation, current, longest or shortest club
/// (-1), each club or national team manager (job 5 or 12) with a non-player record owns his record with one club or
/// national job, and every list head is empty (-1). Returns `this`.
/// Original: `Staff_Records::Staff_Records` (0x868390, staff_records.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn staff_records_staff_records(this: usize, save: usize) -> usize {
    use staff_records_fields as f;
    // simplification: the original also builds a local Date (13/11/1975) that nothing reads
    wait_for_game_cd(STAFF_RECORDS_CD_DRIVE_TYPE_JUMP, STAFF_RECORDS_CD_FOUND_TEST);
    write_u16(this + f::CURRENT_YEAR, 0);
    write_u16(this + f::CURRENT_MONTH, 0);
    write_usize(this + f::PERSON_HISTORY_FILE, club_history_new_file_list(0xa83bbc, 0x35)); // "staff history.tmp"
    write_usize(this + f::CLUB_HISTORY_FILE, club_history_new_file_list(0xa83ba8, 0x31)); // "club history.tmp"
    let records = exe::crt_calloc(read_u32(G_NON_PLAYER_COUNT).wrapping_add(16), MANAGER_RECORD_SIZE as u32);
    write_usize(this + f::MANAGER_RECORDS, records);
    if records == 0 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x87);
        return this;
    }
    write_usize(this + f::PERSON_HISTORY_LISTS, exe::crt_malloc(read_u32(G_STAFF_COUNT).wrapping_mul(8)));
    if read_usize(this + f::PERSON_HISTORY_LISTS) == 0 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x8f);
        return this;
    }
    write_usize(this + f::CLUB_HISTORY_LISTS, exe::crt_malloc(read_u32(G_CLUB_COUNT).wrapping_mul(8)));
    if read_usize(this + f::CLUB_HISTORY_LISTS) == 0 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x97);
        return this;
    }
    if save != 0 {
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(0x86fce0usize); // Staff_Records::load
        if load(this, save) != 0 {
            return this;
        }
    }
    covered!("sx20_6 staff records built");
    let mut k = 0i32;
    while k < read_i32(G_NON_PLAYER_COUNT) + 16 {
        let r = records + k as usize * MANAGER_RECORD_SIZE;
        for o in [manager_record::OWNER, manager_record::SEASON_NATION, manager_record::NATIONAL_NATION, manager_record::CURRENT_CLUB,
                  manager_record::LONGEST_CLUB, manager_record::SHORTEST_CLUB] {
            write_i32(r + o, -1);
        }
        k += 1;
    }
    for i in 0..read_i32(G_STAFF_COUNT) {
        let person = staff_at(i as isize);
        let manager = |job: u8| job == 5 || job == 12; // sx20_6: the manager jobs
        if manager(person.job_for_club()) && !person.club_job().is_null() && read_usize(person.addr() + staff::NON_PLAYER) != 0 {
            let r = staff_records_record_of_non_player(this, read_usize(person.addr() + staff::NON_PLAYER));
            write_i32(r + manager_record::OWNER, read_i32(person.addr()));
            write_u8(r + manager_record::CLUB_JOBS, 1);
        }
        if manager(person.job_for_nation()) && !person.national_job().is_null() && read_usize(person.addr() + staff::NON_PLAYER) != 0 {
            let r = staff_records_record_of_non_player(this, read_usize(person.addr() + staff::NON_PLAYER));
            write_i32(r + manager_record::OWNER, read_i32(person.addr()));
            write_u8(r + manager_record::NATIONAL_JOBS, 1);
        }
    }
    core::ptr::write_bytes(read_usize(this + f::PERSON_HISTORY_LISTS) as *mut u8, 0xff, read_u32(G_STAFF_COUNT).wrapping_mul(8) as usize);
    core::ptr::write_bytes(read_usize(this + f::CLUB_HISTORY_LISTS) as *mut u8, 0xff, read_u32(G_CLUB_COUNT).wrapping_mul(8) as usize);
    this
}

/// Comparer for `staff_records_staff_records`.
pub(crate) unsafe extern "thiscall" fn compare_staff_records_staff_records(this: usize, save: usize) -> usize {
    // simplification: opens the temporary lists and allocates the tables (cannot run twice); the copy is proven by the career
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_STAFF_RECORDS_STAFF_RECORDS)(this, save)
}

// ---------- sx19b_1: a ruling body's match and its destructor (ruling_body/ruling_body.cpp) ----------

/// `RulingBody::process_match_cards` (vtable +8 of every ruling body; thiscall(body, match record row, fixture), ret 8).
unsafe fn ruling_body_process_match_cards(this: usize, row: usize, fixture: usize) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(read_usize(read_usize(this) + 8));
    f(this, row, fixture);
}

/// `Discipline::handle_referee_assault` (0x55e300, discipline.cpp; thiscall(discipline, row, fixture, body), ret 0xc).
const FN_DISCIPLINE_HANDLE_REFEREE_ASSAULT: usize = 0x55e300;

/// Whether the person is on a contract of type 5 (`contract_type() & 0x3f`), whose matches the ruling body skips.
unsafe fn on_contract_type_5(person: usize) -> bool {
    let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), person));
    !c.is_null() && c.contract_type() & 0x3f == 5
}

/// One served match on the bans of each of the club's 50 squad players under this body's rule set, or, for a national
/// side that is not a club side and has the fixture's side mark set, the national team bans served at once.
unsafe fn ruling_body_serve_squad(this: usize, club: Club, side_mark: u8) {
    let d = read_usize(G_DISCIPLINE);
    if exe::database_is_national_team(club) != 0 && exe::club_is_national_team(club) == 0 && side_mark != 0 {
        covered!("sx19b_1 national side served");
        serve_international_bans(d, club.addr());
        return;
    }
    for i in 0..50 {
        let p = club.squad(i);
        if p == 0 || read_i32(p) >= read_i32(G_STAFF_COUNT) || on_contract_type_5(p) {
            continue;
        }
        exe::discipline_update_ban_progress(d, read_u32(p), read_u8(this + ruling_body::RULE_SET_INDEX) as u32, 1); // sx19b_1: one match served
    }
}

/// Counts a served match on each squad player's bans, then passes each player's match record to the body's card rules.
///
/// `RulingBody::process_match(fixture, record, home, away, serve)`, from `Discipline::process_match` (each body that
/// applies to the fixture, with the home and away flags of the sides it covers). In a friendly
/// (`Friendly::is_friendly_competition` of the fixture's competition) or a match of the reserve competition
/// (`fixture::COMP_ID` = `[KEY_CLUB_COMP_RESERVE]`) only some cards count (below). With `serve`, each covered side
/// (home: `fixture::HOME_CLUB` with `home_side_mark()`, away: `fixture::AWAY_CLUB` with `away_side_mark()`) serves one
/// match (`ruling_body_serve_squad`). Then, for each covered side, the 20 rows of its team block in the match record
/// (`record` + 0x625 × side + 0x190, 0x49 bytes each): a row with a person (`staff_id`) and a player (`player_id`), a
/// substitute (row 11 on) only when he came on (`minute_on` ≠ 0xff), a person below `G_STAFF_COUNT`, without a referee
/// assault ban (`Discipline::handle_referee_assault` with the row, the fixture and the body; 1 ends the row), not on a
/// contract of type 5 unless the home club is a national side, and, in a friendly or reserve match, only a red card
/// (`red_card` ≠ 0 with fewer than 2 bookings) whose offence code (`first_card_offence` or `second_card_offence`) is 10
/// or more, and only in the reserve competition, goes to the body's card rules (vtable +8, `process_match_cards`).
/// Original: `RulingBody::process_match` (0x7e7ff0, ruling_body.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ruling_body_process_match(this: usize, fixture: usize, record: usize, home: u32, away: u32, serve: u32) {
    let f = Fixture(fixture);
    let reserve = read_u32(KEY_CLUB_COMP_RESERVE);
    let friendly = exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), f.competition()) != 0 || f.comp_id() as u32 == reserve;
    let national_home = exe::database_is_national_team(f.home_club()) != 0;
    if home != 0 && serve != 0 {
        ruling_body_serve_squad(this, f.home_club(), f.home_side_mark());
    }
    if away != 0 && serve != 0 {
        ruling_body_serve_squad(this, f.away_club(), f.away_side_mark() as u8);
    }
    let assault: unsafe extern "thiscall" fn(usize, usize, usize, usize) -> u32 = core::mem::transmute(FN_DISCIPLINE_HANDLE_REFEREE_ASSAULT);
    for side in 0..2usize {
        if (side == 0 && home == 0) || (side == 1 && away == 0) {
            continue;
        }
        for k in 0..20usize {
            let row = MatchRecordRow(record + side * 0x625 + 0x190 + k * 0x49);
            if row.staff_id() == -1 || row.player_id() == u32::MAX || (k > 10 && row.minute_on() as u8 == 0xff) {
                continue;
            }
            let person = staff_at(row.staff_id() as isize);
            if !person.is_null() && read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
                continue;
            }
            if assault(read_usize(G_DISCIPLINE), row.addr(), fixture, this) != 0 {
                continue;
            }
            if !national_home && on_contract_type_5(person.addr()) {
                continue;
            }
            if friendly {
                if f.comp_id() as u32 != reserve || row.red_card() == 0 || row.yellow_cards() >= 2
                    || ((row.first_card_offence() as u8) < 10 && (row.second_card_offence() as u8) < 10) {
                    continue;
                }
                covered!("sx19b_1 reserve red card");
            }
            covered!("sx19b_1 card rules");
            ruling_body_process_match_cards(this, row.addr(), fixture); // sx19b_1: the body's card rules
        }
    }
}

/// Comparer for `ruling_body_process_match`: the served matches, the assault bans, the card bans and their news
/// cannot be handed out twice, so only the original runs (the career and the mutations prove the copy).
pub(crate) unsafe extern "thiscall" fn compare_ruling_body_process_match(this: usize, fixture: usize, record: usize, home: u32, away: u32, serve: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32)>(IDX_RULING_BODY_PROCESS_MATCH)(this, fixture, record, home, away, serve);
}

/// Destroys a ruling body: its vtable back to `RULING_BODY_VTABLE`, its pending ban list (`RULING_BODY_LIST`)
/// destroyed (`LLIST::~LLIST`) and deleted, and its entry array (`ruling_body::ENTRIES`) freed. The fields keep their
/// values.
/// Original: `RulingBody::~RulingBody` (0x7e7860, ruling_body.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn ruling_body_destructor(this: usize) {
    write_u32(this, RULING_BODY_VTABLE);
    let list = read_usize(this + RULING_BODY_LIST);
    if list != 0 {
        exe::drop_llist(list);
        exe::crt_operator_delete(list);
    }
    let entries = read_usize(this + ruling_body::ENTRIES);
    if entries != 0 {
        exe::crt_free(entries);
    }
}

/// Comparer for `ruling_body_destructor`: it frees memory, so only the original runs; checked afterwards: the vtable.
pub(crate) unsafe extern "thiscall" fn compare_ruling_body_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RULING_BODY_DESTRUCTOR)(this);
    SCOREBOARD.record(read_u32(this) == RULING_BODY_VTABLE, || format!("ruling_body_destructor({:#x}): vtable {:#x}", this, read_u32(this)));
}

// ---------- sx19b_2: the scout manager's static list and its destructor (scout_manager.cpp) ----------

/// `scout_manager_static_destroy_list_b74438` (0x7f6750): the atexit destructor of `G_SCOUT_CLUB_TABLE_LIST`.
const FN_SCOUT_CLUB_TABLE_LIST_DESTROY: usize = 0x7f6750;
/// `PLAYER_SEARCH::~PLAYER_SEARCH` (0x7ae4f0, player_search.cpp; thiscall).
const FN_PLAYER_SEARCH_DESTRUCTOR: usize = 0x7ae4f0;

/// Static initialiser of the exe (in the CRT start-up, before WinMain, with the detours already installed by the DLL
/// load): builds the global list of scouted club records `G_SCOUT_CLUB_TABLE_LIST` empty (`LLIST::LLIST`) and registers
/// its destructor (`scout_manager_static_destroy_list_b74438`, a jump to `LLIST::~LLIST`) with `exe::crt_atexit`.
/// Original: `scout_manager_static_init_list_b74438` (0x7f6730, scout_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn scout_manager_static_init_list() {
    exe::new_llist(G_SCOUT_CLUB_TABLE_LIST);
    exe::crt_atexit(FN_SCOUT_CLUB_TABLE_LIST_DESTROY);
}

/// Comparer for `scout_manager_static_init_list`: the original runs (it registers the destructor once); the copy builds
/// an empty list into a local and its 14 bytes are compared with the global's.
pub(crate) unsafe extern "C" fn compare_scout_manager_static_init_list() {
    original_fn::<unsafe extern "C" fn()>(IDX_SCOUT_MANAGER_STATIC_INIT_LIST)();
    let mut copy = [0xa5u8; 14];
    exe::new_llist(copy.as_mut_ptr() as usize);
    let orig: [u8; 14] = core::array::from_fn(|k| read_u8(G_SCOUT_CLUB_TABLE_LIST + k));
    SCOREBOARD.record(copy == orig, || format!("scout_manager_static_init_list: original={:02x?} rust={:02x?}", orig, copy));
}

/// Destroys the scout manager: the 0x2b0-byte player searches at +0 (their count in the dword before the array) go
/// through `PLAYER_SEARCH::~PLAYER_SEARCH` (`exe::crt_vector_destructor_iterator`) and the block is deleted, +0 = 0;
/// the scout request array (`scout_manager_fields::SCOUT_REQUESTS`) is freed and zeroed.
/// Original: `SCOUT_MANAGER::~SCOUT_MANAGER` (0x7f6aa0, scout_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn scout_manager_destructor(this: usize) {
    let searches = read_usize(this);
    if searches != 0 {
        exe::crt_vector_destructor_iterator(searches, 0x2b0, read_u32(searches - 4), FN_PLAYER_SEARCH_DESTRUCTOR);
        exe::crt_operator_delete(searches - 4);
        write_usize(this, 0);
    }
    let requests = read_usize(this + scout_manager_fields::SCOUT_REQUESTS);
    if requests != 0 {
        exe::crt_free(requests);
        write_usize(this + scout_manager_fields::SCOUT_REQUESTS, 0);
    }
}

/// Comparer for `scout_manager_destructor`: it frees memory, so only the original runs; checked afterwards: both
/// pointers zeroed.
pub(crate) unsafe extern "thiscall" fn compare_scout_manager_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SCOUT_MANAGER_DESTRUCTOR)(this);
    let (s, r) = (read_usize(this), read_usize(this + scout_manager_fields::SCOUT_REQUESTS));
    SCOREBOARD.record(s == 0 && r == 0, || format!("scout_manager_destructor({:#x}): searches {:#x} requests {:#x}", this, s, r));
}

// ---------- batch 353: the automatic reply to a news item (news.cpp) ----------

/// The automatic reply's answer to a news item: `News::set_item_slot` (on `G_NEWS`) for `manager`, the item's id, the
/// reply slot and its value, with the item itself as the copy (or 0, as the original passes for 0xfab).
unsafe fn auto_reply_slot(news: usize, manager: usize, slot: i32, value: i32, copy: usize) {
    exe::news_set_item_slot(read_usize(G_NEWS), manager, read_usize(news + news_item::ID), slot as u32, value as u32, copy as u32);
}

/// Data slot `k` of a news item (a dword at `news_item::DATA` + 4 × k).
unsafe fn auto_reply_data(news: usize, k: usize) -> u32 {
    read_u32(action_slot(news, k))
}

/// The date built from the low words of slots `day_slot` and `day_slot + 1` (`date_from_day_year`, then
/// `date_assign` onto a default date, as the original does).
unsafe fn auto_reply_date(news: usize, day_slot: usize) -> RawDate {
    let (mut d, mut t): (RawDate, RawDate) = ([0; 8], [0; 8]);
    date_default(&mut d);
    let r = date_from_day_year(&mut t, auto_reply_data(news, day_slot) as u16, auto_reply_data(news, day_slot + 1) as u16);
    date_assign(&mut d, r);
    d
}

/// Category 6, type 0x1774 (a job offer): with the human on holiday (`exe::human_manager_is_on_holiday`) and either
/// without a club or with holiday option 1 on (`exe::human_manager_get_holiday_option`), the offer of the club in slot
/// 0 is declined (slot 1 = 2) when that club's reputation is below his club's, and that ends the reply; otherwise it is
/// accepted (slot 1 = 1) and he is appointed (`exe::manager_manager_appoint_manager_to_club`). Not on holiday or
/// without the option: declined. Returns false when the reply ends here.
unsafe fn auto_reply_job_offer(news: usize, manager: usize) -> bool {
    let hm = read_usize(G_HUMAN_MANAGER);
    let current = Staff(manager).club_job();
    if exe::human_manager_is_on_holiday(hm, manager) == 0 || (!current.is_null() && exe::human_manager_get_holiday_option(hm, 1, manager) == 0) {
        auto_reply_slot(news, manager, 1, 2, news);
        return true;
    }
    let club = club_at(auto_reply_data(news, 0) as isize);
    if !current.is_null() && club.reputation() < current.reputation() {
        covered!("sxA_1 job offer declined");
        auto_reply_slot(news, manager, 1, 2, news); // sxA_1: a club below his own is declined
        return false;
    }
    covered!("sxA_1 job offer accepted");
    auto_reply_slot(news, manager, 1, 1, news);
    exe::manager_manager_appoint_manager_to_club(read_usize(G_MANAGER_MANAGER), club, manager);
    true
}

/// Category 2, type 6 (a friendly request, club teams only): the friendly of the club in slot 2 on the date of slots
/// 3 and 4 (`exe::friendly_find_friendly_match`) is accepted (status 1, `exe::friendly_process_friendly_reply`).
unsafe fn auto_reply_friendly(news: usize) {
    let d = auto_reply_date(news, 3);
    let fr = read_usize(G_FRIENDLY);
    let m = exe::friendly_find_friendly_match(fr, d.as_ptr() as usize, club_at(auto_reply_data(news, 2) as isize));
    write_u8(m + friendly_match::STATUS, 1); // sxA_1: the friendly accepted
    exe::friendly_process_friendly_reply(fr, m, 1);
}

/// Category 2, type 9 (a tournament invitation, club teams only): the tournament of kind slot 2 (its low byte) on the
/// date of slots 5 and 6 (`exe::friendly_get_tournament`); the club of slot 1 is looked for among its invited clubs
/// from the second on and, when found, its invitation is marked accepted; then `exe::friendly_process_tournament_replies`
/// for that club and the reply (slot 3 = the invitation mark). Not found: the original reads an uninitialised stack
/// byte as the index, so the original routine runs instead (see the header). Returns false in that case.
unsafe fn auto_reply_tournament(news: usize, manager: usize) -> bool {
    let club = club_at(auto_reply_data(news, 1) as isize).addr();
    let d = auto_reply_date(news, 5);
    let fr = read_usize(G_FRIENDLY);
    let t = exe::friendly_get_tournament(fr, read_u8(action_slot(news, 2)) as u32, d.as_ptr() as usize);
    let count = read_i16(t + tournament_slot::TEAM_COUNT);
    let mut k: i8 = 1;
    let mut found = None;
    while (k as i16) < count {
        if read_usize(t + tournament_slot::INVITED_CLUBS + 4 * k as isize as usize) == club {
            found = Some(k);
            break;
        }
        k = k.wrapping_add(1);
    }
    let Some(k) = found else { return false };
    let pending = t + tournament_slot::INVITE_PENDING + k as isize as usize;
    write_u8(pending, 1); // sxA_1: the invitation accepted
    exe::friendly_process_tournament_replies(fr, t, 0, club as u32);
    auto_reply_slot(news, manager, 3, read_i8(pending) as i32, news);
    true
}

/// Category 2, type 0x1e (a national squad call-up, national teams only): the next match of the national side of slot 0
/// from the date of slots 6 (day) and 7 (year) (`FIXTURE_MANAGER::scan_fixtures`, one match into a local list; none:
/// the box at line 0x198b and no reply). If that match is not an international one (`fixture::FLAGS` & 3) or the side
/// is not a national team, squad 0 is picked (`select_squad`) unless already picked; then, if the side has a squad
/// slot for slot 1 (`national_teams_get_squad_slot`), that squad too. The reply: slot 2 = 1.
unsafe fn auto_reply_call_up(news: usize, manager: usize) {
    let mut list = [0u8; 14];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    let index = auto_reply_data(news, 0);
    let side = club_at(index as isize);
    // the original passes the day and the year in registers whose upper words keep the club index arithmetic
    let mut day = (index & 0xffff_0000) | (auto_reply_data(news, 6) & 0xffff);
    let mut year = (index.wrapping_mul(0x91) & 0xffff_0000) | (auto_reply_data(news, 7) & 0xffff);
    let mut slot: u8 = 0;
    let squad = auto_reply_data(news, 1);
    type Scan = unsafe extern "thiscall" fn(usize, *mut u32, *mut u32, *mut u8, u32, i32, i32, i32, u32, i32, i32, i32, i32,
                                            i32, usize, u32, i32, i32, u32) -> u32;
    let scan: Scan = core::mem::transmute(FN_FIXTURE_MANAGER_SCAN_FIXTURES);
    scan(read_usize(G_FIXTURE_MANAGER), &mut year, &mut day, &mut slot, 1, -1, -1, -1, read_u32(side.addr()), -1, 0, -1, -1, 1, l, 2, -2, 1, 1);
    if read_u16(l + llist::COUNT) == 0 {
        show_error_at(0xa693ec, 0x198b);
        exe::drop_llist(l);
        return;
    }
    list_rewind(l);
    let fixture = exe::llist_get_next(l);
    let nt = read_usize(G_NATIONAL_TEAMS);
    let nation = side.nation().addr();
    if read_u8(fixture + fixture::FLAGS) & 3 != 0 || exe::club_is_national_team(side) == 0 {
        if exe::nationalteams_is_squad_selected(nt, nation, 0) == 0 {
            exe::nationalteams_select_squad(nt, nation, 0, G_CURRENT_DATE, fixture, 1);
            exe::nationalteams_set_squad_selected(nt, nation, 0);
        }
    }
    let k = exe::national_teams_get_squad_slot(side, squad) as u32;
    if k != 0 && exe::nationalteams_is_squad_selected(read_usize(G_NATIONAL_TEAMS), nation, k) == 0 {
        covered!("sxA_1 call-up squad");
        exe::nationalteams_select_squad(read_usize(G_NATIONAL_TEAMS), nation, k, G_CURRENT_DATE, fixture, 1); // sxA_1: the slot's squad
        exe::nationalteams_set_squad_selected(read_usize(G_NATIONAL_TEAMS), nation, k);
    }
    auto_reply_slot(news, manager, 2, 1, news);
    exe::drop_llist(l);
}

/// Category 2 (club and squad items). Returns false when the original must run instead (`auto_reply_tournament`).
unsafe fn auto_reply_club_items(news: usize, manager: usize, national: bool) -> bool {
    let kind = read_u32(news);
    let staff = || staff_at(auto_reply_data(news, 0) as isize);
    match kind {
        6 if !national => auto_reply_friendly(news),
        9 if !national => return auto_reply_tournament(news, manager),
        0x16 if !national => auto_reply_slot(news, manager, 0, 1, news),
        0x18 if !national => {
            let comp = read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_u32(club_at(auto_reply_data(news, 0) as isize).division().addr()) as usize * 4);
            exe::squad_manager_assign_league_squad_numbers(read_usize(G_SQUAD_MANAGER), comp, 0, 1);
            auto_reply_slot(news, manager, 1, 1, news);
        }
        0x19 if !national => {
            exe::squad_manager_select_euro_registered_players(read_usize(G_SQUAD_MANAGER), club_at(auto_reply_data(news, 0) as isize),
                read_u8(action_slot(news, 2)) as u32, 0);
            auto_reply_slot(news, manager, 3, 1, news);
            auto_reply_slot(news, manager, 6, -1, news);
        }
        0x1e if national => auto_reply_call_up(news, manager),
        0x22 if national => {
            covered!("sxA_1 call-up replacement");
            let nation = read_usize(G_NATION_TABLE).wrapping_add((auto_reply_data(news, 11) as usize).wrapping_mul(nation::SIZE));
            exe::nationalteams_call_up_replacement(read_usize(G_NATIONAL_TEAMS), nation, read_u8(action_slot(news, 10)) as u32,
                read_u8(action_slot(news, 9)) as u32, staff());
            auto_reply_slot(news, manager, 7, 1, news);
            if read_u32(news) == 0x28 {
                auto_reply_slot(news, manager, 0, 3, news);
            }
        }
        _ => {
            if kind == 0x28 {
                auto_reply_slot(news, manager, 0, 3, news);
            }
        }
    }
    true
}

/// Category 4, type 0xbbf (the player asks to be listed): with a contract (`exe::contract_manager_get_contract`), the
/// asking price of his club and his value (`exe::contract_manager_calc_player_value`); value × 1.5 above the price:
/// the request is accepted (slot 8 = 1): off the loan list (bit 2 of `contract::TRANSFER_STATUS`), on the transfer list
/// (bit 8), morale +12, on the clubs' shortlists and the listed news. Otherwise refused (slot 8 = 0): the contract's
/// morale goes up by loyalty × 5 + 0x38 (byte arithmetic, within −100..100), morale −12, and if random((the manager's
/// loyalty + 10) × 20 + the contract's morale) < random(50) the contract gets event flag 0x10000. No player sheet or no
/// contract: nothing of that. Then slot 7 = 1.
unsafe fn auto_reply_transfer_request(news: usize, manager: usize) {
    let player = staff_at(auto_reply_data(news, 2) as isize);
    if !player.player().is_null() {
        let cm = read_usize(G_CONTRACT_MANAGER);
        let contract = Contract(exe::contract_manager_get_contract(cm, player));
        if !contract.is_null() {
            let club = club_at(contract.club() as isize);
            let asking = exe::contract_manager_calc_asking_price(cm, club, 0usize, player, 0, 1, 1);
            let value = exe::contract_manager_calc_player_value(cm, player, club_at(contract.club() as isize), 0, -1, 0);
            if value as f64 * read_f64(rdata::F64_1_5) > asking as f64 {
                covered!("sxA_1 transfer request accepted");
                auto_reply_slot(news, manager, 8, 1, news); // sxA_1: the request accepted
                if contract.transfer_status() & 2 != 0 {
                    contract.set_transfer_status(contract.transfer_status() & !2);
                }
                contract.set_transfer_status(contract.transfer_status() | 8);
                exe::staff_adjust_morale(player, 0xc, 0);
                exe::shortlist_manager_add_player_to_club_shortlists(TransferManagerFields(read_usize(G_TRANSFER_MANAGER)).shortlist_manager(), player, 1);
                exe::contract_manager_post_transfer_listed_news(cm, player, club_at(contract.club() as isize));
            } else {
                covered!("sxA_1 transfer request refused");
                auto_reply_slot(news, manager, 8, 0, news);
                let rise = (player.loyalty() as u8).wrapping_mul(5).wrapping_add(0x38) as i8;
                let sum = rise as i32 + contract.morale() as i32;
                contract.set_morale(if sum > 100 { 100 } else if sum < -100 { -100 } else { rise.wrapping_add(contract.morale()) });
                exe::staff_adjust_morale(player, -12i32 as u32, 0);
                let chance = (Staff(manager).loyalty() as i32 + 10) * 20 + contract.morale() as i32;
                let r = exe::utils_random(chance);
                if r < exe::utils_random(0x32) {
                    exe::staff_contract_apply_event_flags(contract.addr(), 0x10000, 0); // sxA_1: the unsettled flag
                }
            }
        }
    }
    auto_reply_slot(news, manager, 7, 1, news);
}

/// Category 4, type 0xbb8 (a contract offer to a player): with an offer in slot 8, the offer's contract goes to its
/// player (`exe::transfer_manager_offer_contract_to_offer_player`, the club of slot 4 and the person of slot 0); else,
/// with kind 5 in slot 10, a squad number at the club of slot 4 and the reply slot 0xb = 1; otherwise the person of
/// slot 0 is offered a contract (`exe::contract_manager_offer_contract`, 1.05, mode 2).
unsafe fn auto_reply_contract_offer(news: usize, manager: usize) {
    let person = staff_at(auto_reply_data(news, 0) as isize);
    let club = club_at(auto_reply_data(news, 4) as isize);
    let offer = auto_reply_data(news, 8) as i32;
    if offer != -1 {
        let tm = read_usize(G_TRANSFER_MANAGER);
        let slot = exe::transfer_manager_get_offer_slot(tm, offer);
        exe::transfer_manager_offer_contract_to_offer_player(tm, club, person, read_usize(slot));
    } else if read_u8(action_slot(news, 10)) == 5 {
        exe::squad_manager_allocate_squad_number(read_usize(G_SQUAD_MANAGER), club, 0usize);
        auto_reply_slot(news, manager, 0xb, 1, news);
    } else {
        exe::contract_manager_offer_contract(read_usize(G_CONTRACT_MANAGER), person, 0, 0, -1, 1.05, 2); // sxA_1: the 1.05 contract
    }
}

/// Category 4 (players and staff).
unsafe fn auto_reply_player_items(news: usize, manager: usize, national: bool) {
    let kind = read_u32(news);
    if kind == 0xbbf && !national {
        auto_reply_transfer_request(news, manager);
    } else if kind == 0xbc1 && !national {
        let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), staff_at(auto_reply_data(news, 2) as isize));
        if contract != 0 {
            let c = Contract(contract);
            c.set_squad_status((c.squad_status() & 0xf) | 0x30);
        }
        auto_reply_slot(news, manager, 6, 1, news);
        auto_reply_slot(news, manager, 9, -1, news);
    } else if kind == 0xbc2 && !national {
        auto_reply_slot(news, manager, 7, 1, news);
    }
    if read_u32(news) == 0xbb8 && !national {
        auto_reply_contract_offer(news, manager);
    }
}

/// `TRANSFER_MANAGER::accept_loan_offer` (thiscall(slot, mark), ret 8).
const FN_TRANSFER_MANAGER_ACCEPT_LOAN_OFFER: usize = 0x8c0660;

/// A loan bid answered by the selling club's prediction (`shortlist_manager_predict_selling_club_response` of seller,
/// player, no fee, buyer, no request, loan): 0 accepts (`accept_loan_offer`), otherwise rejected.
unsafe fn auto_reply_loan_bid(slot: usize, seller: usize, player: usize, buyer: usize) {
    let tm = read_usize(G_TRANSFER_MANAGER);
    if exe::shortlist_manager_predict_selling_club_response(seller, player, 0, buyer, -1, 1) == 0 {
        covered!("sxA_1 loan accepted");
        let accept: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(FN_TRANSFER_MANAGER_ACCEPT_LOAN_OFFER);
        accept(tm, slot, 0); // sxA_1: the loan accepted
    } else {
        exe::transfer_manager_reject_loan_offer(tm, slot, 0, 0);
    }
}

/// Category 5 (transfer offers).
unsafe fn auto_reply_transfer_items(news: usize, manager: usize, club: usize, national: bool) {
    let tm = read_usize(G_TRANSFER_MANAGER);
    let offer_slot = |k: usize| exe::transfer_manager_get_offer_slot(tm, auto_reply_data(news, k) as i32);
    let kind = read_u32(news);
    match kind {
        0xfa0 if !national => {
            let slot = offer_slot(6);
            let offer = Offer(read_usize(slot));
            if offer.offer_type() == 1 {
                let buyer = club_at(offer.buyer_club_id() as isize).addr();
                let player = staff_at(offer.target_staff_id() as isize);
                let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
                write_usize(G_CONTRACT_LOOKUP_RESULT, contract);
                let seller = if contract == 0 { 0 } else { club_at(Contract(contract).club() as isize).addr() };
                auto_reply_loan_bid(slot, seller, player.addr(), buyer);
            } else {
                exe::transfer_manager_ai_respond_to_bid(tm, slot, 0);
            }
            return;
        }
        0xfa2 if !national => {
            exe::transfer_manager_review_ai_club_bid(tm, offer_slot(6), 0);
            return;
        }
        0xfac if !national => {
            let slot = offer_slot(7);
            exe::transfer_manager_offer_contract_to_offer_player(tm, club_at(auto_reply_data(news, 5) as isize), staff_at(auto_reply_data(news, 0) as isize), read_usize(slot));
            return;
        }
        0xfa4 if !national => {
            Offer(read_usize(offer_slot(7))).set_response_round(3);
            return;
        }
        0xfa5 if !national => {
            let buyer = club_at(auto_reply_data(news, 16) as isize);
            let offer = read_usize(offer_slot(6));
            let mut reason = 0u32;
            if exe::transfer_manager_check_offer_restrictions(tm, offer, buyer, &mut reason, 1) == 1 {
                exe::transfer_manager_club_rejects_offer(tm, offer, buyer, reason);
            } else {
                exe::transfer_manager_confirm_offer_by_club(tm, offer, buyer);
            }
            return;
        }
        0xfa8 if !national => {
            exe::squad_manager_allocate_squad_number(read_usize(G_SQUAD_MANAGER), club, 0usize);
            auto_reply_slot(news, manager, 7, 1, news);
        }
        _ => {}
    }
    if read_u32(news) == 0xfab && !national {
        let slot = offer_slot(9);
        auto_reply_slot(news, manager, 7, 1, 0);
        auto_reply_slot(news, manager, 8, 0, 0);
        if Offer(read_usize(slot)).status() == 0x11 {
            exe::transfer_manager_withdraw_transfer_offer(tm, slot as *mut usize, 0, 6);
        } else {
            exe::transfer_manager_reject_transfer_offer(tm, slot as *mut usize, 0, 6);
        }
    }
    match read_u32(news) {
        0xfb4 if !national => {
            exe::transfer_manager_withdraw_transfer_offer(tm, offer_slot(0xb) as *mut usize, 0, 0);
        }
        0xfb5 if !national => {
            let seller = club_at(auto_reply_data(news, 5) as isize).addr();
            let slot = offer_slot(6);
            let offer = Offer(read_usize(slot));
            auto_reply_loan_bid(slot, seller, staff_at(offer.target_staff_id() as isize).addr(), club_at(offer.buyer_club_id() as isize).addr());
        }
        0xfb6 if !national => {
            exe::squad_manager_allocate_squad_number(read_usize(G_SQUAD_MANAGER), club_at(auto_reply_data(news, 4) as isize), 0usize);
            auto_reply_slot(news, manager, 7, 1, news);
        }
        0xfc0 => {
            let slot = offer_slot(6);
            if slot != 0 {
                exe::transfer_manager_submit_loan_contract_offer(tm, slot);
            }
        }
        _ => {}
    }
}

/// The automatic reply to one news item of the human's inbox, given for him while on holiday, sacked or hired.
///
/// `NewsItem::auto_respond(manager, club)`: without a manager, the "Error" box (line 0x18d3) and nothing. The item is
/// answered only when its action button (`exe::newsitem_get_action_button` into the shared text 0xde1f64) is the reply
/// button (2). `club` being a national team (`exe::database_is_national_team`) limits the answers to the national
/// ones. By category (`exe::newsitem_get_category`):
/// - 6, type 0x1774: a job offer (`auto_reply_job_offer`); then the category is read again;
/// - 2: a friendly request (6) accepted, a tournament invitation (9) accepted, 0x16 answered 1, the league squad
///   numbers (0x18), the European registration (0x19), a national call-up (0x1e), a call-up replacement (0x22) and
///   0x28 answered 3;
/// - 4: a transfer request (0xbbf), the squad status (0xbc1: +0x4f upper nibble 3), 0xbc2 answered, and a contract
///   offer (0xbb8);
/// - 5: loan bids (0xfa0, 0xfb5) by the seller's prediction, bids reviewed (0xfa2), the offer's contract (0xfac),
///   response round 3 (0xfa4), offer restrictions (0xfa5), a squad number (0xfa8, 0xfb6), withdrawn or rejected bids
///   (0xfab, 0xfb4) and the loan contract (0xfc0).
///
/// Defects of the original: in the tournament invitation, a club not among the invited ones leaves the index byte
/// uninitialised and the original reads the invitation mark through it; the copy runs the original routine in that
/// case instead of inventing the byte. The answer to 0xfab passes no copy (0) to `News::set_item_slot`. The national
/// call-up passes the date words in registers whose upper words keep the club index arithmetic (kept as is).
/// Original: `NewsItem::auto_respond` (0x784100, news.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn auto_respond(news: usize, manager: usize, club: usize) {
    let national = club != 0 && exe::database_is_national_team(club) != 0;
    if manager == 0 {
        show_error_at(0xa693ec, 0x18d3);
        return;
    }
    let mut button = 0u32;
    if exe::newsitem_get_action_button(news, manager, 0xde1f64, 0x7d0, &mut button) != 2 {
        return;
    }
    covered!("sxA_1 automatic reply");
    if exe::newsitem_get_category(news) == 6 && read_u32(news) == 0x1774 && !auto_reply_job_offer(news, manager) {
        return;
    }
    match exe::newsitem_get_category(news) {
        2 => {
            if !auto_reply_club_items(news, manager, national) {
                original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_AUTO_RESPOND)(news, manager, club);
            }
        }
        4 => auto_reply_player_items(news, manager, national),
        5 => auto_reply_transfer_items(news, manager, club, national),
        _ => {}
    }
}

/// Comparer for `auto_respond`: only the original runs (the replies move friendlies, jobs and transfers, too much state
/// to set side by side); the item's type and id must not change.
pub(crate) unsafe extern "thiscall" fn compare_auto_respond(news: usize, manager: usize, club: usize) {
    let (kind, id) = (read_u32(news), read_usize(news + news_item::ID));
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_AUTO_RESPOND)(news, manager, club);
    SCOREBOARD.record(read_u32(news) == kind && read_usize(news + news_item::ID) == id,
        || format!("auto_respond: item type {:#x} id {} became {:#x} {}", kind, id, read_u32(news), read_usize(news + news_item::ID)));
}

// ---------- batch 353: whether a fine is justified (Fine.cpp) ----------

/// `Media::get_finable_story_kind(player)` (thiscall on `G_MEDIA`, ret 4 -> ax).
const FN_MEDIA_GET_FINABLE_STORY_KIND: usize = 0x7357c0;
/// `AWOL::has_fitness_incident(player)` (thiscall on `G_AWOL`, ret 4 -> al).
const FN_AWOL_HAS_FITNESS_INCIDENT: usize = 0x419070;

/// The size of a team block of the match record (`match_record::HOME_TEAM`, the away one right after it).
const FINE_MATCH_TEAM_SIZE: usize = 0x625;

/// The player's last match in the 8 weeks up to today: the club's fixtures from 8 weeks ago (`exe::date_sub_weeks`,
/// called twice as the original does: the year of the first, the day of the second) to today
/// (`exe::fixture_manager_find_fixtures` into `list`), walked back from the newest to the first played one
/// (`fixture` +0x43 not negative), its match record read (`exe::match_stats_read_match_record`) into `record`, and the
/// team block of the player's club (home or away). None when no match was played or the club played neither side.
unsafe fn fine_last_match_team(club: Club, contract: usize, list: usize, record: MatchRecord) -> Option<usize> {
    let (mut a, mut b) = ([0u8; 8], [0u8; 8]);
    let year_from = read_u16(exe::date_sub_weeks(G_CURRENT_DATE, &mut a, 8) + 2) as u32;
    let day_from = read_u16(exe::date_sub_weeks(G_CURRENT_DATE, &mut b, 8)) as u32;
    // the original pushes today's year in a dword whose upper word is the contract pointer's
    let year_to = (contract as u32 & 0xffff_0000) | read_u16(G_CURRENT_DATE_YEAR) as u32;
    exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), day_from, year_from, read_u16(G_CURRENT_DATE) as u32, year_to,
        read_u32(club.addr()), list, u32::MAX, u32::MAX, u32::MAX);
    if read_u16(list + llist::COUNT) == 0 {
        return None;
    }
    write_u32(list + llist::CURSOR, read_u32(list + llist::TAIL));
    let mut fixture = exe::llist_get_prev(list);
    while fixture != 0 && read_i8(fixture + 0x43) <= -1 {
        // +0x43: negative until the match is played
        fixture = exe::llist_get_prev(list);
    }
    if fixture == 0 {
        return None;
    }
    covered!("sx09c_8 last match read");
    exe::match_stats_read_match_record(read_usize(G_MATCH_STATS), read_u32(fixture + 8), record);
    let id = read_u32(club.addr());
    let side = if read_u32(record.addr() + match_record::HOME_CLUB_ID) == id {
        0
    } else if read_u32(record.addr() + match_record::AWAY_CLUB_ID) == id {
        1
    } else {
        return Some(0);
    };
    Some(record.addr() + match_record::HOME_TEAM + side * FINE_MATCH_TEAM_SIZE)
}

/// The row of `player` among the 20 of a team block, if any (the first that matches each time `rows` is walked).
unsafe fn fine_card_rows(team: usize, player: Staff) -> impl Iterator<Item = MatchRecordRow> {
    let id = read_u32(player.addr());
    (0..20usize).map(move |k| MatchRecordRow(team + match_record_team::ROWS + k * match_record_row::SIZE))
        .filter(move |r| read_u32(r.addr()) == id)
}

/// Whether an offence code is a sending-off for violence (0xb, 0xc).
fn fine_violent_offence(code: i8) -> bool {
    code == 0xb || code == 0xc
}

/// Reason 1 (and 5): misconduct on and off the pitch. Some(justified) when decided, None to go on to the draws.
unsafe fn fine_conduct_justified(player: Staff, contract: usize, reason: i8, list: usize, record: MatchRecord) -> Option<bool> {
    let story: unsafe extern "thiscall" fn(usize, usize) -> u16 = core::mem::transmute(FN_MEDIA_GET_FINABLE_STORY_KIND);
    if story(read_usize(G_MEDIA), player.addr()) != 0 {
        return Some(true); // a story in the press
    }
    let awol = read_usize(G_AWOL);
    if exe::awol_is_player_awol(awol, player, 0) != 0 {
        return Some(true); // sx09c_8: absent without leave
    }
    if exe::awol_has_missed_training(awol, player) != 0 && reason <= 3 {
        return Some(true);
    }
    let incident: unsafe extern "thiscall" fn(usize, usize) -> u8 = core::mem::transmute(FN_AWOL_HAS_FITNESS_INCIDENT);
    if incident(awol, player.addr()) != 0 && (reason == 1 || reason == 2) {
        return Some(true);
    }
    let sheet = player.player();
    if !sheet.is_null() && Contract(contract).morale() < -25 && sheet.work_rate() < 10 && player.professionalism() < 10
        && sheet.current_reputation() as i32 > player.club_job().reputation() as i32 + 250 {
        return Some(true); // a star sulking
    }
    let team = fine_last_match_team(player.club_job(), contract, list, record)?;
    if team == 0 {
        return Some(false);
    }
    for row in fine_card_rows(team, player) {
        let yellow = row.yellow_cards();
        if yellow == 1 {
            if matches!(row.first_card_offence(), 1 | 2 | 4 | 5 | 6 | 8) && reason == 1 {
                return Some(true);
            }
            continue;
        }
        if fine_violent_offence(row.first_card_offence()) || fine_violent_offence(row.second_card_offence()) {
            return Some(true);
        }
        if yellow == 2 {
            if reason <= 2 {
                return Some(true); // sx09c_8: two bookings
            }
        } else if row.red_card() == 1 && yellow < 2 && reason <= 3 {
            return Some(true);
        }
    }
    None
}

/// Reasons 2 and 3: the last match's cards (2: also a straight red with up to reason 2; a second booking only counts
/// for reason 1, which never reaches here).
unsafe fn fine_cards_justified(player: Staff, contract: usize, reason: i8, list: usize, record: MatchRecord) -> bool {
    let Some(team) = fine_last_match_team(player.club_job(), contract, list, record) else { return false };
    if team == 0 {
        return false;
    }
    for row in fine_card_rows(team, player) {
        if fine_violent_offence(row.first_card_offence()) || fine_violent_offence(row.second_card_offence()) {
            return true; // sx09c_8: a violent sending-off
        }
        if reason != 2 {
            continue; // reason 3: only the violent ones
        }
        let yellow = row.yellow_cards();
        if yellow == 2 {
            if reason == 1 {
                return true;
            }
        } else if row.red_card() == 1 && yellow < 2 && reason <= 2 {
            return true;
        }
    }
    false
}

/// Reason 4: the last match rating (`player_stats_entry::LAST_RATING` & 0xf of the player's stats row): none, not
/// justified; below 4, justified; 4 with up to reason 2 and 5 with up to reason 1, justified; otherwise not.
unsafe fn fine_rating_justified(player: Staff, reason: i8) -> bool {
    let sheet = player.player();
    if sheet.is_null() {
        return false;
    }
    let stats = read_usize(read_usize(G_PLAYER_STATS) + 0x30).wrapping_add((read_u32(sheet.addr()) as usize).wrapping_mul(0x27)); // the stats rows
    if stats == 0 {
        return false;
    }
    let rating = read_u8(stats + player_stats_entry::LAST_RATING) & 0xf;
    if rating == 0 {
        return false;
    }
    rating < 4 || (rating == 4 && reason <= 2) || (rating == 5 && reason <= 1) // sx09c_8: a poor rating
}

/// Whether the fined player accepts the fine as fair (1) or contests it (0).
///
/// `Fine::is_fine_justified(player, period, reason)`, from `fine_player` only. Without a club or a contract: 1. A fine
/// still running for the same player (`[this]` list, the date at +6 after today): one he did not accept (+5 = 0) makes
/// this one unfair (0); one he accepted, unfair when random(professionalism) is 0. Then by reason:
/// - 1 and 5: a press story, AWOL, missed training (reason up to 3), a fitness incident (1, 2) or a sulking star
///   (contract morale below −25, work rate and professionalism below 10, reputation over his club's + 250): fair. Else
///   the last match in 8 weeks: a booking for an offence 1, 2, 4, 5, 6 or 8 (reason 1), a violent sending-off
///   (0xb, 0xc), two bookings (up to reason 2) or a straight red (up to reason 3): fair; a match of other clubs:
///   unfair. Then reason 1 with temperament + pressure above random(50): fair; finally random(100) = 0: fair.
/// - 2: the last match's violent sending-off or straight red: fair; otherwise unfair.
/// - 3: the last match's violent sending-off: fair; otherwise unfair.
/// - 4: the last match rating (`fine_rating_justified`).
/// - other: unfair.
///
/// The two team blocks of the local match record are built and destroyed as the original does
/// (`exe::crt_vector_constructor_iterator`), and the local fixture list emptied (`exe::drop_llist`).
/// Defects of the original: the fixture search gets today's year in a dword whose upper word is the contract pointer's
/// (kept), and the start day and year in registers with leftover upper words (the copy passes the words; the search
/// reads only them); the match record is read without checking the result.
/// Original: `Fine::is_fine_justified` (0x5a69b0, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn is_fine_justified(this: usize, player: usize, period: u32, reason: u32) -> u8 {
    let _ = period;
    let player = Staff(player);
    let reason = reason as u8 as i8;
    let mut record = [0u32; 0x360]; // the 0xd7a-byte match record
    let record = MatchRecord(record.as_mut_ptr() as usize);
    let sides = record.addr() + match_record::HOME_TEAM;
    exe::crt_vector_constructor_iterator(sides, FINE_MATCH_TEAM_SIZE as u32, 2, 0x453c30usize, 0x453c10usize);
    let mut list = [0u8; 14];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    let verdict = fine_verdict(this, player, reason, l, record);
    exe::drop_llist(l);
    exe::crt_vector_destructor_iterator(sides, FINE_MATCH_TEAM_SIZE as u32, 2, 0x453c10usize);
    verdict as u8
}

/// The body of `is_fine_justified` between the construction and the destruction of its locals.
unsafe fn fine_verdict(this: usize, player: Staff, reason: i8, list: usize, record: MatchRecord) -> bool {
    if player.club_job().is_null() {
        return true;
    }
    let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    if contract == 0 {
        return true;
    }
    covered!("sx09c_8 fine verdict");
    let fines = read_usize(this);
    list_rewind(fines);
    let mut k = 0i32;
    while k < read_i16(fines + llist::COUNT) as i32 {
        let e = exe::llist_get_next(fines);
        if e == 0 {
            break;
        }
        if read_u32(e) == read_u32(player.addr()) {
            let (day, year) = (read_i16(e + 6), read_u16(e + 8));
            let today_year = read_u16(G_CURRENT_DATE_YEAR);
            if year > today_year || (year == today_year && day > read_i16(G_CURRENT_DATE)) {
                if read_u8(e + 5) == 0 {
                    return false; // sx09c_8: a running fine he contested
                }
                if exe::utils_random(player.professionalism() as i32) == 0 {
                    return false;
                }
            }
        }
        k += 1;
    }
    match reason {
        1 | 5 => {
            if let Some(v) = fine_conduct_justified(player, contract, reason, list, record) {
                return v;
            }
            if reason == 1 && player.temperament() as i32 + player.pressure() as i32 > exe::utils_random(0x32) {
                return true;
            }
            exe::utils_random(100) == 0
        }
        2 | 3 => fine_cards_justified(player, contract, reason, list, record),
        4 => fine_rating_justified(player, reason),
        _ => false,
    }
}

/// Comparer for `is_fine_justified`: side by side (the random generator restored between the two, the copy's draws not
/// counted); the answer and the generator's state must match.
pub(crate) unsafe extern "thiscall" fn compare_is_fine_justified(this: usize, player: usize, period: u32, reason: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32) -> u8>(IDX_IS_FINE_JUSTIFIED);
    let (r, n, same, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, player, period, reason),
        || crate::rng::without_counting(|| is_fine_justified(this, player, period, reason)));
    SCOREBOARD.record(same && r == n, || format!("is_fine_justified(reason {}) original {} rust {} rng equal {}", reason as u8 as i8, r, n, same));
    r
}

// ---------- batch 353: fining a player (Fine.cpp) ----------

/// `Fine::is_fine_justified(player, period, reason)` (thiscall, ret 0xc -> al).
const FN_FINE_IS_FINE_JUSTIFIED: usize = 0x5a69b0;
/// `post_fine_reaction_news(player, reason, reaction, period, effects)` (stdcall, ret 0x14).
const FN_POST_FINE_REACTION_NEWS: usize = 0x5a74b0;
/// `DISPUTE::file_complaint(person, club, a, b)` (thiscall on `G_DISPUTE`, ret 0x10).
const FN_DISPUTE_FILE_COMPLAINT: usize = 0x56a100;

/// The news of the player's reaction to the fine, through the exe address (the hook routes it).
unsafe fn fine_reaction_news(player: Staff, reason: u32, reaction: u32, period: u32, effects: u32) {
    let post: unsafe extern "stdcall" fn(usize, u32, u32, u32, u32) = core::mem::transmute(FN_POST_FINE_REACTION_NEWS);
    post(player.addr(), reason, reaction, period, effects);
}

/// The player complains to the Player Status Committee (`DISPUTE::file_complaint` on `G_DISPUTE`).
unsafe fn fine_complaint(player: Staff, club: Club, a: u32, b: u32) {
    let file: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32) = core::mem::transmute(FN_DISPUTE_FILE_COMPLAINT);
    file(read_usize(G_DISPUTE), player.addr(), club.addr(), a, b);
}

/// The contract's morale moved by `delta` (signed byte sums), kept within −100..100.
unsafe fn fine_move_morale(contract: Contract, delta: i8) {
    let sum = contract.morale() as i32 + delta as i32;
    contract.set_morale(if sum > 100 { 100 } else if sum < -100 { -100 } else { contract.morale().wrapping_add(delta) });
}

/// A board confidence word moved by `delta` (16-bit sum), kept within 1..10000.
unsafe fn fine_move_confidence(at: usize, delta: i16) {
    let v = read_i16(at).wrapping_add(delta);
    write_i16(at, if v < 1 { 1 } else if v > 10000 { 10000 } else { v });
}

/// The board's fine news (0x1784, slot 0 = `slot0`) to the club's manager, from a local news item.
unsafe fn fine_board_news(club: Club, slot0: u32) {
    let mut item = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = item.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x1784, 0);
    exe::newsitem_set_slot(n, 0, slot0);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// Whether the player's profile can take the fine to the committee: a player sheet with current reputation above
/// 6750, world reputation above `world` and ability above 120, aged 20..33.
unsafe fn fine_star_profile(player: Staff, world: i16) -> bool {
    let sheet = player.player();
    !sheet.is_null() && sheet.current_reputation() as i16 > 0x1a5e && sheet.world_reputation() > world && sheet.current_ability() > 0x78
        && (player.age() as i8) > 0x13 && (player.age() as i8) < 0x22
}

/// Whether an unsettled contract (flags or grievances, morale below −25, wanting to leave) backs a complaint.
unsafe fn fine_unsettled(contract: Contract) -> bool {
    (exe::staff_contract_get_flags(contract) != 0 || contract.grievances() != 0) && contract.morale() < -25
        && exe::staff_contract_wants_to_leave(contract) != 0
}

/// A fair fine with no effect: the news (reaction 0), event flag 0x200 on the contract; a star with the profile
/// (`fine_star_profile`, world reputation above 3750), ambition above 15, professionalism, loyalty and temperament below
/// 6, unsettled and random(loyalty + 2) = 0 complains (4, 0); otherwise grievance 0x20 with random(pressure) = 0,
/// loyalty below 5 and random(temperament × (temperament + 5)) = 0 goes absent (`exe::awol_start_absence`).
unsafe fn fine_shrugged_off(player: Staff, club: Club, contract: Contract, period: u32, reason: u32) {
    fine_reaction_news(player, reason, 0, period, 0);
    exe::staff_contract_apply_event_flags(contract.addr(), 0x200, 0);
    if fine_star_profile(player, 0xea6) {
        if player.ambition() > 15 && player.professionalism() < 6 && player.loyalty() < 6 && player.temperament() < 6
            && fine_unsettled(contract) && exe::utils_random(player.loyalty() as i32 + 2) == 0 {
            covered!("sx09c_7 shrugged off complaint");
            fine_complaint(player, club, 4, 0);
        }
    } else if contract.grievances() & 0x20 != 0 && exe::utils_random(player.pressure() as i32) == 0 && player.loyalty() < 5 {
        let t = player.temperament() as i32;
        if exe::utils_random((t + 5) * t) == 0 {
            exe::awol_start_absence(read_usize(G_AWOL), player, 0usize, 0);
        }
    }
}

/// The effect of a fair fine, by reason (`period` the signed byte): returns (effects bits, the training-state change).
/// 1: professionalism +1 (bit 1) below period + 8 when random(professionalism) ≠ 0, and a sulking star (contract morale
/// below −25, work rate and professionalism below 10, reputation over the club's + 250) works harder (bit 2, morale 0)
/// when random(professionalism) ≠ 0 or bit 1 was set. 2: temperament +1 (bit 4) below period + 8 when
/// random(temperament) = 0. 3: aggression −1 (bit 8) above 14 − period when random(aggression) > random(21), then
/// temperament as in 2 below period + 10. 4: determination +1 (0x10) and work rate +1 (bit 2) below period + 14 by
/// draws, then byte +0xa of the player's training state row halved (above 12, when pressure > random(30): change 1)
/// or raised by random(10) + 1 (below 30, when pressure < random(10): change 2).
unsafe fn fine_effects(player: Staff, club: Club, contract: Contract, period: i32, reason: u8) -> (u8, u8) {
    let sheet = player.player();
    let mut effects = 0u8;
    let mut change = 0u8;
    match reason {
        1 => {
            if (player.professionalism() as i32) < period + 8 && exe::utils_random(player.professionalism() as i32) != 0 {
                effects = 1;
                player.set_professionalism(player.professionalism().wrapping_add(1)); // sx09c_7: professionalism up
            }
            if !sheet.is_null() && contract.morale() < -25 && sheet.work_rate() < 10 && player.professionalism() < 10
                && sheet.current_reputation() as i16 as i32 > club.reputation() as i32 + 250
                && (exe::utils_random(player.professionalism() as i32) != 0 || effects != 0) {
                sheet.set_work_rate(sheet.work_rate().wrapping_add(1));
                effects |= 2;
                contract.set_morale(0);
            }
        }
        2 => {
            if (player.temperament() as i32) < period + 8 && exe::utils_random(player.temperament() as i32) == 0 {
                effects = 4;
                player.set_temperament(player.temperament().wrapping_add(1));
            }
        }
        3 => {
            if !sheet.is_null() && sheet.aggression() as i32 > 0xe - period {
                let r = exe::utils_random(sheet.aggression() as i32);
                if r > exe::utils_random(0x15) {
                    effects = 8;
                    sheet.set_aggression(sheet.aggression().wrapping_sub(1));
                }
            }
            if (player.temperament() as i32) < period + 10 && exe::utils_random(player.temperament() as i32) == 0 {
                player.set_temperament(player.temperament().wrapping_add(1));
                effects |= 4;
            }
        }
        4 => {
            let limit = period + 0xe;
            if (player.determination() as i32) < limit {
                let r = exe::utils_random(player.determination() as i32);
                if r < exe::utils_random(0x15) {
                    let r = exe::utils_random(player.professionalism() as i32);
                    if r > exe::utils_random(10) {
                        effects = 0x10;
                        player.set_determination(player.determination().wrapping_add(1));
                    }
                }
            }
            if !sheet.is_null() && (sheet.work_rate() as i32) < limit && (sheet.work_rate() as i32) < exe::utils_random(0x15) {
                let r = exe::utils_random(player.professionalism() as i32);
                if r > exe::utils_random(10) {
                    sheet.set_work_rate(sheet.work_rate().wrapping_add(1));
                    effects |= 2;
                }
            }
            let row = read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_u32(player.addr()) as usize).wrapping_mul(staff_state::SIZE)) + 0xa;
            let r = exe::utils_random(0x1e);
            if player.pressure() as i32 > r && read_u8(row) > 0xc {
                write_u8(row, ftol(read_u8(row) as f64 * read_f64(rdata::F64_0_5)) as u8);
                change = 1;
            } else if (player.pressure() as i32) < exe::utils_random(10) && read_u8(row) < 0x1e {
                let r = exe::utils_random(10);
                write_u8(row, read_u8(row).wrapping_add((r as u8).wrapping_add(1)));
                change = 2;
            }
        }
        _ => {}
    }
    (effects, change)
}

/// A fair fine: the players of the squad lose contract flag 2 (random(professionalism) ≠ 0); unless the player's
/// professionalism and the reason make it certain (above 2 with reason 2 or 3, above 4 with reason 1) and
/// random(professionalism) = 0, he shrugs it off (`fine_shrugged_off`); otherwise the effects (`fine_effects`), the news
/// (reaction 2, the effects) and, after a training-state change at a human club with an assistant whose rating
/// random() beats random(6) + 5, a 17-byte record in the list at `this` + 4: the assistant, the player, the change and
/// today + random(5) + 2 days.
unsafe fn fine_fair(this: usize, player: Staff, club: Club, contract: Contract, period: u32, reason: u32) {
    let cm = read_usize(G_CONTRACT_MANAGER);
    for k in 0..50 {
        let q = club.squad(k);
        if q != 0 && q != player.addr() {
            let qc = exe::contract_manager_get_contract_for_club(cm, q, club);
            if qc != 0 && exe::staff_contract_get_flags(qc) & 2 != 0 && exe::utils_random(player.professionalism() as i32) != 0 {
                exe::staff_contract_clear_flags(qc, 2);
            }
        }
    }
    let prof = player.professionalism();
    let r = reason as u8;
    let certain = (prof > 2 && r == 2) || (prof > 4 && r == 1) || (prof > 2 && r == 3);
    if !certain && exe::utils_random(prof as i32) == 0 {
        fine_shrugged_off(player, club, contract, period, reason);
        return;
    }
    covered!("sx09c_7 fair fine effects");
    let (effects, change) = fine_effects(player, club, contract, period as u8 as i8 as i32, r);
    fine_reaction_news(player, reason, 2, period, effects as u32);
    if change == 0 || exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
        return;
    }
    let assistant = club.assistant_manager();
    if assistant == 0 {
        return;
    }
    let np = Staff(assistant).non_player();
    if np.is_null() {
        return;
    }
    let r = exe::utils_random(exe::non_player_attribute_rating(np, np.man_handling() as i8) as i32);
    if r <= exe::utils_random(6) + 5 {
        return;
    }
    let mut rec = [0u8; 0x11];
    let p = rec.as_mut_ptr() as usize;
    let mut date: RawDate = [0; 8];
    date_default(&mut date);
    write_u32(p, read_u32(assistant));
    write_u32(p + 4, read_u32(player.addr()));
    write_u8(p + 8, change);
    let mut t = [0u8; 8];
    let d = exe::date_add_days(G_CURRENT_DATE, t.as_mut_ptr() as usize, (exe::utils_random(5) + 2) as u32);
    date_assign(&mut date, d);
    rec[9..].copy_from_slice(&date);
    exe::llist_add_tail(read_usize(this + 4), p, 0x11);
}

/// An unfair fine, the board's side: the club's fine count (byte per club in the array at `this` + 8, up to 100, never
/// negative) goes up; at a human club with random(3) ≠ 0 the manager's loyalty drops by random(period + 1) (at least 1).
/// With the board's confidence below 4250: above the chairman's threshold (patience / 4 + 5, or 8) the board acts and
/// the fine stops here (false): with a chairman, for reason 0 one fine over the threshold queues the departure record
/// (6 bytes: 1, 8, the club, in the list at manager manager + 4, flag 2 on the board row) and posts the news (0);
/// otherwise confidence −100 × the chairman's discipline (no chairman: −500), staff and fourth confidence −250 and the
/// news (0). At the threshold: −100 on the two and the news (1). Below it (or with confidence 4250 or more): −50.
unsafe fn fine_unfair_board(club: Club, club_id: u32, period: u32, reason: u32, counts: usize) -> bool {
    let chairman = club.chairman();
    let threshold: i8 = if !chairman.is_null() && !chairman.non_player().is_null() {
        (chairman.non_player().patience() as i8 >> 2).wrapping_add(5)
    } else {
        8
    };
    let count = counts + club_id as usize;
    if read_i8(count) < 100 {
        write_u8(count, read_u8(count).wrapping_add(1));
    }
    if read_i8(count) < 0 {
        write_u8(count, 0);
    }
    if exe::human_manager_is_human_club(club, 0, 1, 0, 0) != 0 && exe::utils_random(3) != 0 {
        let manager = club.manager();
        let r = exe::utils_random(period as u8 as i8 as i32 + 1);
        manager.set_loyalty(manager.loyalty().wrapping_sub(r as i8));
        if club.manager().loyalty() < 1 {
            club.manager().set_loyalty(1);
        }
    }
    let mm = read_usize(G_MANAGER_MANAGER);
    let board = || read_usize(mm).wrapping_add((read_u32(club.addr()) as usize).wrapping_mul(0x49)); // the board rows
    let confidence = read_i16(board() + board_record::CONFIDENCE);
    let n = read_i8(count);
    if mm != 0 && confidence < 0x109a && n > threshold {
        let np = if chairman.is_null() { NonPlayer(0) } else { chairman.non_player() };
        if !np.is_null() {
            if reason as u8 == 0 && n as i32 == threshold as i32 + 1 {
                covered!("sx09c_7 board departure queued");
                let mut rec = [0u8; 6];
                rec[0] = 1;
                rec[1] = 8;
                rec[2..].copy_from_slice(&club_id.to_le_bytes());
                let list = read_usize(mm + 4);
                if list != 0 {
                    exe::llist_add_tail(list, rec.as_ptr() as usize, 6);
                    let row = read_usize(mm).wrapping_add((club_id as usize).wrapping_mul(0x49));
                    write_u8(row + board_record::FLAGS, read_u8(row + board_record::FLAGS) | 2);
                }
                fine_board_news(club, 0);
                return false;
            }
            fine_move_confidence(board() + board_record::CONFIDENCE, (np.discipline() as i8 as i16).wrapping_mul(-100));
        } else {
            fine_move_confidence(board() + board_record::CONFIDENCE, -500);
        }
        fine_move_confidence(board() + board_record::STAFF_CONFIDENCE, -250); // sx09c_7: the staff lose confidence
        fine_move_confidence(board() + board_record::CONFIDENCE_4, -250);
        fine_board_news(club, 0);
        return false;
    }
    if mm != 0 && confidence < 0x109a && n == threshold {
        fine_move_confidence(board() + board_record::STAFF_CONFIDENCE, -100);
        fine_move_confidence(board() + board_record::CONFIDENCE_4, -100);
        fine_board_news(club, 1);
        return true;
    }
    fine_move_confidence(board() + board_record::STAFF_CONFIDENCE, -50);
    fine_move_confidence(board() + board_record::CONFIDENCE_4, -50);
    true
}

/// The squad's reaction to an unfair fine: each team-mate with a sheet (not the player) whose loyalty, lowered for a
/// player far above him (reputation + 1250 below the player's) and for a star (over 3250 and over the club's),
/// and lowered again (or left above 15) when the player is favoured by him (`exe::staff_is_favoured_by`), is 0 or
/// wins random(loyalty) = 0, takes his side: contract event flag 0x400, the first one posts the news (reaction 1), and
/// with random(professionalism) = 0 he dislikes the manager.
unsafe fn fine_squad_reaction(player: Staff, club: Club, period: u32, reason: u32) {
    let cm = read_usize(G_CONTRACT_MANAGER);
    let mut first = true;
    for k in 0..50 {
        let q = Staff(club.squad(k));
        if q.is_null() || q.player().is_null() || q.addr() == player.addr() {
            continue;
        }
        let mut l = q.loyalty();
        let own = player.player().current_reputation() as i16;
        if (q.player().current_reputation() as i16 as i32) + 0x4e2 < own as i32 {
            l = if l > 5 { l.wrapping_sub(2) } else { l.wrapping_sub(1) };
        }
        if own > 0xcb2 && own > club.reputation() {
            l = if l > 5 { l - 2 } else if l != 0 { l.wrapping_sub(1) } else { l };
        }
        let mut sides = false;
        if exe::staff_is_favoured_by(player, q) != 0 {
            if l > 15 {
                sides = true;
            } else if l > 5 {
                l -= 2;
            } else if l == 0 {
                sides = true;
            } else {
                l = l.wrapping_sub(1);
            }
        }
        if !sides && l != 0 && exe::utils_random(l as i32) != 0 {
            continue;
        }
        covered!("sx09c_7 team-mate takes sides");
        let qc = exe::contract_manager_get_contract_for_club(cm, q, club);
        if qc != 0 {
            exe::staff_contract_apply_event_flags(qc, 0x400, 0);
        }
        if first {
            fine_reaction_news(player, reason, 1, period, 0);
            first = false;
        }
        if exe::utils_random(q.professionalism() as i32) == 0 {
            exe::staff_add_disliked_staff(q, club.manager(), 1);
        }
    }
}

/// An unfair fine, the player's side. Returns false when the fine stops before its record (a one-week fine that the
/// player lets go: random(professionalism) ≠ 0 or random(2) ≠ 0).
unsafe fn fine_unfair_player(player: Staff, club: Club, period: u32, reason: u32) -> bool {
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if contract.is_null() {
        return true;
    }
    let p = period as u8;
    let sheet = player.player();
    if contract.grievances() == 0 && (sheet.is_null() || sheet.current_reputation() as i16 <= player.club_job().reputation()) {
        // he takes it: morale −15 or −5 per week
        fine_reaction_news(player, reason, 0, period, 0);
        exe::staff_contract_apply_event_flags(contract.addr(), 0x200, 0);
        let per = if exe::utils_random(player.loyalty() as i32) == 0 { 0xf1u8 } else { 0xfb };
        fine_move_morale(contract, p.wrapping_mul(per) as i8);
    } else {
        fine_move_morale(contract, p.wrapping_mul(0xec) as i8); // sx09c_7: morale −20 per week
        if exe::utils_random(player.loyalty() as i32) == 0 {
            covered!("sx09c_7 player resents the fine");
            exe::staff_contract_apply_event_flags(contract.addr(), 0x200, 0);
            if exe::utils_random(player.professionalism() as i32 / 2) == 0 {
                exe::staff_add_disliked_club(player, club, 1);
            }
            if exe::utils_random(player.professionalism() as i32 / 2) == 0 {
                exe::staff_add_disliked_staff(player, club.manager(), 1);
            }
            let chairman = club.chairman();
            if !chairman.is_null() && exe::utils_random(chairman.temperament() as i32) == 0 {
                exe::staff_add_disliked_staff(chairman, player, 1);
            }
            if p == 1 && (exe::utils_random(player.professionalism() as i32) != 0 || exe::utils_random(2) != 0) {
                return false;
            }
            fine_squad_reaction(player, club, period, reason);
        } else {
            fine_reaction_news(player, reason, 0, period, 0);
            exe::staff_contract_apply_event_flags(contract.addr(), 0x200, 0);
            let per = if exe::utils_random(player.loyalty() as i32) == 0 { 0xf1u8 } else { 0xfb };
            fine_move_morale(contract, p.wrapping_mul(per) as i8);
        }
        if contract.grievances() & 0x20 != 0 && exe::utils_random(player.pressure() as i32) == 0 && player.loyalty() < 10 {
            exe::awol_start_absence(read_usize(G_AWOL), player, 0usize, 0);
        }
    }
    if fine_star_profile(player, 0xcb2) && player.ambition() > 10 && player.professionalism() < 10 && player.loyalty() < 10
        && player.temperament() < 10 && fine_unsettled(contract)
        && (reason as u8 == 0 || exe::utils_random(player.loyalty() as i32) == 0) {
        covered!("sx09c_7 unfair fine complaint");
        fine_complaint(player, club, 3, 1);
    }
    true
}

/// Fines a player of a club for `period` weeks for `reason`, from the AI manager's discipline (AWOL) and the
/// Discipline screen.
///
/// `Fine::fine_player(player, period, reason)`: a player with a sheet, a valid id, a contract
/// (`exe::contract_manager_get_contract`, on `G_CONTRACT_LOOKUP_RESULT`) and a club contract
/// (`exe::contract_manager_get_contract_for_club`); reason 0 or 1 for a player absent without leave
/// (`exe::awol_is_player_awol`) becomes 5 (its low byte). Whether he finds it fair (`Fine::is_fine_justified`):
/// - fair: `fine_fair`;
/// - unfair: the board (`fine_unfair_board`; when it acts the fine stops there) and the player (`fine_unfair_player`).
/// Finally a 14-byte record in the list at `this`: the player, the reason, the verdict and today + `period` weeks.
///
/// Defects of the original: the effects byte goes to the news in a dword whose upper bytes are never set (the news
/// reads the byte); with no manager manager the original reads address 0 (never happens).
/// Original: `Fine::fine_player` (0x5a5980, Fine.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn fine_player(this: usize, player: usize, period: u32, reason: u32) {
    let mut date: RawDate = [0; 8];
    date_default(&mut date);
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || read_i32(player.addr()) >= read_i32(G_STAFF_COUNT) {
        return;
    }
    let cm = read_usize(G_CONTRACT_MANAGER);
    let k = exe::contract_manager_get_contract(cm, player);
    write_usize(G_CONTRACT_LOOKUP_RESULT, k);
    if k == 0 {
        return;
    }
    let club = club_at(Contract(k).club() as isize);
    if club.is_null() {
        return;
    }
    let k = exe::contract_manager_get_contract(cm, player); // looked up again, as the original
    write_usize(G_CONTRACT_LOOKUP_RESULT, k);
    let club_id = read_u32(club_at(Contract(k).club() as isize).addr());
    let contract = Contract(exe::contract_manager_get_contract_for_club(cm, player, club));
    if contract.is_null() {
        return;
    }
    let mut reason = reason;
    if reason as u8 <= 1 && exe::awol_is_player_awol(read_usize(G_AWOL), player, 0) != 0 {
        reason = (reason & !0xff) | 5; // sx09c_7: absent without leave
    }
    let justified: unsafe extern "thiscall" fn(usize, usize, u32, u32) -> u8 = core::mem::transmute(FN_FINE_IS_FINE_JUSTIFIED);
    let fair = justified(this, player.addr(), period, reason);
    covered!("sx09c_7 fine");
    if fair != 0 {
        fine_fair(this, player, club, contract, period, reason);
    } else if !fine_unfair_board(club, club_id, period, reason, read_usize(this + 8)) || !fine_unfair_player(player, club, period, reason) {
        return;
    }
    let mut t = [0u8; 8];
    let d = exe::date_add_weeks(G_CURRENT_DATE, &mut t, period);
    date_assign(&mut date, d);
    let mut rec = [0u8; 0xe];
    rec[..4].copy_from_slice(&read_u32(player.addr()).to_le_bytes());
    rec[4] = reason as u8;
    rec[5] = fair;
    rec[6..].copy_from_slice(&date);
    exe::llist_add_tail(read_usize(this), rec.as_ptr() as usize, 0xe); // sx09c_7: the fine recorded
}

/// Comparer for `fine_player`: only the original runs (the fine moves the squad, the board, the news and the
/// disputes); its list at `this` must grow by at most one record.
pub(crate) unsafe extern "thiscall" fn compare_fine_player(this: usize, player: usize, period: u32, reason: u32) {
    let fines = read_usize(this);
    let before = read_i16(fines + llist::COUNT);
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_FINE_PLAYER)(this, player, period, reason);
    let after = read_i16(fines + llist::COUNT);
    SCOREBOARD.record(after == before || after == before.wrapping_add(1), || format!("fine_player: fines {} -> {}", before, after));
}

// ---------- sx21_1: the base transfer rules: building them, who a club may sign and which offers it may make (transfer_offer.cpp) ----------

/// Builds the base transfer rules of a nation, a continent or the whole world.
///
/// `TRANSFER_RULES::TRANSFER_RULES(rule, nation, continent, _a4, _a5)`, from every country's constructor and from the
/// transfer manager's set-up. The vtable 0x970458, the rule number (+9, a byte). With a nation index (above -1): the
/// nation record (`G_NATION_TABLE` + index x `nation::SIZE`) in `transfer_rules::NATION_ID`, its continent
/// (`nation::CONTINENT`) in `transfer_rules::CONTINENT_ID` and `transfer_rules::SCOPE` 1. Otherwise, with a continent
/// index (above -1): no nation, the continent record (`G_CONTINENT_TABLE` + index x 0xc6) and scope 2. Otherwise
/// neither, scope 4. Always: the window table (+4) and `transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY` cleared,
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` 50 and `transfer_rules::NON_EU_PLAYER_LIMIT` 30. The window count (+8) is left
/// for the country to set; the last two arguments are not read. Returns the object.
/// Original: `TRANSFER_RULES::TRANSFER_RULES` (0x8e84a0, transfer_offer.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_transfer_rules(this: usize, rule: u32, nation: i32, continent: i32, _a4: u32, _a5: u32) -> usize {
    covered!("sx21_1 base rules");
    write_u8(this + 9, rule as u8);
    write_u32(this, 0x970458); // the TRANSFER_RULES vtable
    let scope;
    if nation > -1 {
        let n = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
        write_usize(this + transfer_rules::NATION_ID, n);
        write_usize(this + transfer_rules::CONTINENT_ID, read_usize(n + nation::CONTINENT));
        scope = 1;
    } else {
        write_usize(this + transfer_rules::NATION_ID, 0);
        if continent > -1 {
            write_usize(this + transfer_rules::CONTINENT_ID, read_usize(G_CONTINENT_TABLE).wrapping_add((continent as usize).wrapping_mul(0xc6))); // the 198-byte continent record
            scope = 2;
        } else {
            write_usize(this + transfer_rules::CONTINENT_ID, 0);
            scope = 4;
        }
    }
    write_u32(this + 4, 0);
    write_u32(this + transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY, 0);
    write_u8(this + transfer_rules::SCOPE, scope);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 0x32); // sx21_1: 50 foreign players
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 0x1e);
    this
}

/// Comparer for `construct_transfer_rules` (`compare_transfer_rules_ctor`: the original on the object, the copy on a
/// copy of its first bytes).
pub(crate) unsafe extern "thiscall" fn compare_construct_transfer_rules(this: usize, rule: u32, nation: i32, continent: i32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, i32, i32, u32, u32) -> usize>(IDX_CONSTRUCT_TRANSFER_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_transfer_rules", this, || r = o(this, rule, nation, continent, a4, a5), |s| {
        construct_transfer_rules(s, rule, nation, continent, a4, a5);
    });
    r
}

/// Whether `date` falls inside one of the rule set's transfer windows (`exe::transfer_window_contains_date` on each
/// 12-byte window of the table at +4, count at +8). A rule set without windows (count 0) allows any date; a negative
/// count (never seen) refuses.
pub(crate) unsafe fn date_in_transfer_window(this: usize, date: usize) -> bool {
    let n = read_u8(this + 8) as i8;
    for k in 0..(n.max(0) as usize) {
        if exe::transfer_window_contains_date(this, date, read_usize(this + 4) + k * 12) != 0 {
            return true;
        }
    }
    n == 0
}

/// Counts the squad (the 50 slots of `club.squad()`) for `can_sign_player`: a player with an id below `G_STAFF_COUNT`
/// for whom `counted` holds adds to the count, anyone else to the others. True as soon as the count reaches `limit`;
/// the scan stops once the others pass 50 - `limit`.
unsafe fn squad_count_reaches(club: Club, limit: i8, counted: impl Fn(usize) -> bool) -> bool {
    let (mut count, mut others) = (0i8, 0i8);
    for k in 0..50usize {
        let p = club.squad(k);
        if p != 0 && read_i32(p) < read_i32(G_STAFF_COUNT) && counted(p) {
            count = count.wrapping_add(1);
        } else {
            others = others.wrapping_add(1);
        }
        if count == limit {
            return true;
        }
        if others as i32 > 0x32 - limit as i32 {
            break;
        }
    }
    count == limit
}

/// Whether a club may sign a player: refuses a foreign player when the squad already holds the foreign limit (0x14), a
/// non-EU player in a European nation when it holds the non-EU limit (0x15), and any signing outside the windows (9).
///
/// `TRANSFER_RULES::can_sign_player(club, player, _a3, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER`. The limits are `transfer_rules::FOREIGN_PLAYER_LIMIT` and
/// `transfer_rules::NON_EU_PLAYER_LIMIT`, with two exceptions by the club: a Turkish club (`KEY_NATION_TURKEY`) outside
/// the Turkish Premier Division (`KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION`, or without a division) has a foreign limit
/// of 0; a Spanish club (`KEY_NATION_SPAIN`) has a non-EU limit of 4 in the First Division, 3 in the Second and 0
/// elsewhere. A player foreign to the club's nation (`exe::database_is_staff_foreign(player, nation, 1)`), with a limit
/// other than 0xff: when the squad's foreign players reach the limit (`squad_count_reaches`), reason 0x14 and 0. In a
/// rule set whose nation (`transfer_rules::NATION_ID`) is in Europe (`KEY_CONTINENT_EUROPE`), a foreign player who is
/// not an EU national (`exe::database_is_staff_eu_national(player, club nation)`), with a non-EU limit other than
/// 0xff: when the squad's foreign non-EU players reach it, reason 0x15 and 0. Then the windows
/// (`date_in_transfer_window`): outside them, reason 9 and 0; otherwise 1. `_a3` is not read.
/// Defect of the original: the squad count asks `database_is_staff_eu_national` with nation 0 instead of the club's
/// nation, unlike the check of the player being signed.
/// Original: `TRANSFER_RULES::can_sign_player` (0x8e8560, transfer_offer.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_sign_player(this: usize, club: usize, player: usize, _a3: u32, date: usize, reason: *mut u16) -> u32 {
    let club = Club(club);
    let mut non_eu_limit = read_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT) as i8;
    let mut foreign_limit = read_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT) as i8;
    let nation = read_u32(club.nation().addr());
    let division = club.division().addr();
    let in_division = |key: usize| division != 0 && read_u32(division) == read_u32(key);
    if nation == read_u32(KEY_NATION_TURKEY) && !in_division(KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION) {
        foreign_limit = 0;
    } else if nation == read_u32(KEY_NATION_SPAIN) {
        non_eu_limit = if in_division(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) {
            4
        } else if in_division(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION) {
            3
        } else {
            0
        };
    }
    let foreign = |p: usize| exe::database_is_staff_foreign(p, club.nation().addr(), 1) != 0;
    if player != 0 && foreign(player) && foreign_limit != -1 && squad_count_reaches(club, foreign_limit, foreign) {
        covered!("sx21_1 foreign limit");
        if !reason.is_null() {
            *reason = 0x14; // sx21_1: the foreign limit
        }
        return 0;
    }
    let rules_nation = read_usize(this + transfer_rules::NATION_ID);
    let continent = if rules_nation != 0 { read_usize(rules_nation + nation::CONTINENT) } else { 0 };
    if continent != 0 && read_u32(continent) == read_u32(KEY_CONTINENT_EUROPE) && player != 0 && foreign(player)
        && exe::database_is_staff_eu_national(player, club.nation().addr()) == 0 && non_eu_limit != -1
        && squad_count_reaches(club, non_eu_limit, |p| foreign(p) && exe::database_is_staff_eu_national(p, 0usize) == 0) {
        covered!("sx21_1 non-EU limit");
        if !reason.is_null() {
            *reason = 0x15;
        }
        return 0;
    }
    if date_in_transfer_window(this, date) {
        return 1;
    }
    covered!("sx21_1 sign outside the window");
    if !reason.is_null() {
        *reason = 9;
    }
    0
}

/// Side-by-side comparer of a transfer rule check with a reason (`can_sign_player`, `can_make_offer`): the return,
/// the reason word and `G_CONTRACT_LOOKUP_RESULT`.
pub(crate) unsafe fn compare_rule_check(name: &str, reason: *mut u16, o: impl FnOnce() -> u32, r: impl FnOnce() -> u32, what: impl Fn() -> String) -> u32 {
    let mut regions = vec![(G_CONTRACT_LOOKUP_RESULT, 4usize)];
    if !reason.is_null() {
        regions.push((reason as usize, 2));
    }
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&regions, o, r);
    SCOREBOARD.record(equal && ro == rr, || format!("{}({}) original={} {:x?} rust={} {:x?}", name, what(), ro, mo, rr, mr));
    ro
}

/// Comparer for `transfer_rules_can_sign_player`.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_sign_player(this: usize, club: usize, player: usize, a3: u32, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, usize, *mut u16) -> u32>(IDX_TRANSFER_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("transfer_rules_can_sign_player", reason, || o(this, club, player, a3, date, reason), || transfer_rules_can_sign_player(this, club, player, a3, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}", this, club, player))
}

/// Whether a club may take part in an offer: refuses when the move would leave the club with more foreign players than
/// the foreign limit (0x14), and a buying club outside the windows (9).
///
/// `TRANSFER_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER`.
/// The limit is `transfer_rules::FOREIGN_PLAYER_LIMIT`, 0 for a Turkish club (`KEY_NATION_TURKEY`) outside the Turkish
/// Premier Division. The players the move brings in, foreign to the club's nation (`exe::database_is_staff_foreign(p,
/// nation, 1)`): as the buyer (`offer.buyer_club_id()` = the club's id), the target (`offer.target_staff_id()`) counts 1,
/// and any foreign exchange player in the offer (`offer.exchange_players()`, walked with `exe::llist_get_next` from its
/// head) skips the check; as the seller, the foreign exchange players count, less 1 when the target is foreign, and
/// none skips the check. With a positive count, the squad (`club.squad()`, no id check) is counted on top of it, the
/// others starting at minus the count: as soon as the total passes the limit, reason 0x14 and 0; the scan stops when
/// the others pass 50 - limit. Then, for the buyer only, the windows (`date_in_transfer_window`): outside them,
/// reason 9 and 0; otherwise 1.
/// Original: `TRANSFER_RULES::can_make_offer` (0x8e8800, transfer_offer.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let club = Club(club);
    let offer = Offer(offer);
    let mut limit = read_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT) as i8;
    let division = club.division().addr();
    if read_u32(club.nation().addr()) == read_u32(KEY_NATION_TURKEY) && (division == 0 || read_u32(division) != read_u32(KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION)) {
        limit = 0;
    }
    let foreign = |p: usize| exe::database_is_staff_foreign(p, club.nation().addr(), 1) != 0;
    let buyer = read_usize(club.addr()) == offer.buyer_club_id();
    let list = offer.exchange_players().addr();
    // the exchange players in the offer: Some(foreign) for each, from the head
    let next = || {
        let d = exe::llist_get_next(list);
        if d == 0 { None } else { Some(foreign(staff_at(read_i32(d) as isize).addr())) }
    };
    let mut count: i8 = 0;
    let mut check = true;
    if buyer {
        if foreign(staff_at(offer.target_staff_id() as isize).addr()) {
            count = 1;
        }
        if list != 0 {
            write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
            while let Some(f) = next() {
                if f {
                    check = false; // a foreign exchange player skips the limit
                    break;
                }
            }
        }
    } else if list == 0 {
        check = false;
    } else {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        while let Some(f) = next() {
            if f {
                count = count.wrapping_add(1);
            }
        }
        if count == 0 {
            check = false;
        } else if foreign(staff_at(offer.target_staff_id() as isize).addr()) {
            count = count.wrapping_sub(1);
        }
    }
    if check && count > 0 {
        let mut others = count.wrapping_neg();
        for k in 0..50usize {
            let p = club.squad(k);
            if p != 0 && foreign(p) {
                count = count.wrapping_add(1);
            } else {
                others = others.wrapping_add(1);
            }
            if count > limit || others as i32 > 0x32 - limit as i32 {
                break;
            }
        }
        if count > limit {
            covered!("sx21_1 offer over the foreign limit");
            if !reason.is_null() {
                *reason = 0x14; // sx21_1: offer over the foreign limit
            }
            return 0;
        }
    }
    if read_usize(club.addr()) != offer.buyer_club_id() || date_in_transfer_window(this, date) {
        return 1;
    }
    covered!("sx21_1 offer outside the window");
    if !reason.is_null() {
        *reason = 9;
    }
    0
}

/// Comparer for `transfer_rules_can_make_offer` (the walk of the exchange list moves only its cursor, reset first).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_TRANSFER_RULES_CAN_MAKE_OFFER);
    compare_rule_check("transfer_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || transfer_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

// ---------- sx21_2: the base transfer rules: who may not play a match, the days to the window's close and the destructor (transfer_offer.cpp) ----------

/// Why a player may not play a match under the base rules, or 0: a contract of type 5 (3) and the loan restrictions
/// against the clubs of the match (10 and 11).
///
/// `TRANSFER_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE`, and the base answer of the countries' own versions. Unless
/// `transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY` is set, a match that is neither reserve nor minor
/// (`exe::comp_is_reserve_or_minor_comp` on `G_RESERVE_COMP`) nor friendly (`exe::friendly_is_friendly_competition` on
/// `G_FRIENDLY`), with the fixture's `competition()`: a player whose contract (`exe::contract_manager_get_contract`)
/// has type 5 (`contract_type()` & 0x3f) gives 3. Then a player on loan (`exe::contract_manager_get_loan_contract`):
/// not in a national team's match (`exe::database_is_national_team` of the home club), and only when his current club
/// (`club_job()`) plays the match. When the loan's byte +0x1c is 0 [inference: may play in every competition], a
/// competition that is neither of the club's divisions (`division()`, `last_division()`) nor friendly nor reserve or
/// minor gives 10. When the loan's byte +0x1d is 0 [inference: may play against his own club], a match against the
/// club that owns him (the club of his contract, kept in `G_CONTRACT_LOOKUP_RESULT`) gives 11. Otherwise 0.
/// Original: `TRANSFER_RULES::get_ineligibility_code` (0x8e8a60, transfer_offer.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn transfer_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let game = Fixture(fixture);
    let comp = || game.competition().addr();
    let reserve = |c: usize| exe::comp_is_reserve_or_minor_comp(read_usize(G_RESERVE_COMP), c) != 0;
    let friendly = |c: usize| exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), c) != 0;
    let contract = || exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    if read_u32(this + transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY) == 0 && !reserve(comp()) && !friendly(comp())
        && contract() != 0 && Contract(contract()).contract_type() & 0x3f == 5 {
        covered!("sx21_2 contract type 5");
        return 3; // sx21_2: contract type 5
    }
    let lc = exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), player);
    if lc == 0 || exe::database_is_national_team(game.home_club().addr()) != 0 {
        return 0;
    }
    let club = Staff(player).club_job();
    if club.addr() != game.home_club().addr() && club.addr() != game.away_club().addr() {
        return 0;
    }
    if read_u8(lc + 0x1c) == 0 { // the loan may not play in other competitions [inference]
        let c = comp();
        if c != club.division().addr() && c != club.last_division().addr() && !friendly(c) && !reserve(comp()) {
            covered!("sx21_2 loan outside the club's leagues");
            return 0xa;
        }
    }
    if read_u8(lc + 0x1d) != 0 { // the loan may play against his own club [inference]
        return 0;
    }
    if game.home_club().addr() == game_club_of_contract(game_get_contract_and_store(player)).addr()
        || game.away_club().addr() == game_club_of_contract(game_get_contract_and_store(player)).addr() {
        covered!("sx21_2 loan against his own club");
        return 0xb; // sx21_2: against the owning club
    }
    0
}

/// Comparer for `transfer_rules_get_ineligibility_code`: the code (al) and `G_CONTRACT_LOOKUP_RESULT`, side by side.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_TRANSFER_RULES_GET_INELIGIBILITY_CODE);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(G_CONTRACT_LOOKUP_RESULT, 4)], || o(this, player, fixture), || transfer_rules_get_ineligibility_code(this, player, fixture));
    SCOREBOARD.record(equal && ro as u8 == rr as u8, || format!("transfer_rules_get_ineligibility_code(player {:#x}, fixture {:#x}) original={} {:x?} rust={} {:x?}", player, fixture, ro as u8, mo, rr as u8, mr));
    ro
}

/// Days from today to the close of the transfer window open today, or 365 when none is open.
///
/// `TRANSFER_RULES::get_days_until_window_closes()`, from the transfer window news of the transfer manager. The first
/// window of the table (+4, count +8) that holds today (`exe::transfer_window_contains_date` with `G_CURRENT_DATE`):
/// its closing date (the second 6-byte date of the window, `exe::transfer_window_get_date`) in this year
/// (`G_CURRENT_DATE_YEAR`); when that date is after yesterday (`exe::date_sub_days` of today by 1, compared by year,
/// then by day of the year), the closing date of this year, otherwise of next year; the days from today to it
/// (`exe::date_days_since` on the closing date). Without an open window, 365 (in ax).
/// Original: `TRANSFER_RULES::get_days_until_window_closes` (0x8e8ed0, transfer_offer.cpp, thiscall, ret 0, ax).
pub(crate) unsafe extern "thiscall" fn transfer_rules_get_days_until_window_closes(this: usize) -> u32 {
    let n = read_u8(this + 8) as i8;
    let window = (0..(n.max(0) as usize)).map(|k| read_usize(this + 4) + k * 12).find(|&w| exe::transfer_window_contains_date(this, G_CURRENT_DATE, w) != 0);
    let Some(w) = window else {
        return 0x16d; // sx21_2: no window open: 365
    };
    let year = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let (mut close, mut yesterday, mut target) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let c = exe::transfer_window_get_date(w + 6, close.as_mut_ptr() as usize, year);
    let (close_day, close_year) = (read_i16(c), read_u16(c + 2));
    let y = exe::date_sub_days(G_CURRENT_DATE, yesterday.as_mut_ptr() as usize, 1);
    let after = close_year > read_u16(y + 2) || (close_year == read_u16(y + 2) && close_day > read_i16(y));
    covered!("sx21_2 days to the close");
    let d = exe::transfer_window_get_date(w + 6, target.as_mut_ptr() as usize, if after { year } else { year + 1 }); // sx21_2: next year's close
    exe::date_days_since(d, read_u32(G_CURRENT_DATE), read_u32(G_CURRENT_DATE_LEAP)) as u32
}

/// Comparer for `transfer_rules_get_days_until_window_closes`: the days (ax) of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_get_days_until_window_closes(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_TRANSFER_RULES_GET_DAYS_UNTIL_WINDOW_CLOSES)(this);
    let c = transfer_rules_get_days_until_window_closes(this);
    SCOREBOARD.record(r as u16 == c as u16, || format!("transfer_rules_get_days_until_window_closes(rules {:#x}) original={} rust={}", this, r as u16, c as u16));
    r
}

/// Destroys a transfer rules object: the base vtable back and the window table freed.
///
/// `TRANSFER_RULES::~TRANSFER_RULES()`: the vtable 0x970458 and, when the window table (+4) exists, `exe::crt_free` of
/// it (the pointer is left as it was).
/// Original: `TRANSFER_RULES::~TRANSFER_RULES` (0x8e8540, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn destroy_transfer_rules(this: usize) {
    covered!("sx21_2 rules destroyed");
    write_u32(this, 0x970458);
    let t = read_usize(this + 4);
    if t != 0 {
        exe::crt_free(t);
    }
}

/// Comparer for `destroy_transfer_rules`: only the original (it frees memory).
pub(crate) unsafe extern "thiscall" fn compare_destroy_transfer_rules(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DESTROY_TRANSFER_RULES)(this)
}

// ---------- sx21_3: the base transfer rules: the transfer deadline news and its text (transfer_offer.cpp) ----------

/// Posts the transfer deadline news item (0xfb2) of a window to the managers the rule set covers.
///
/// `TRANSFER_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`,
/// from the transfer manager's window news. The window's date in `year` (`exe::transfer_window_get_date`); a local news
/// item 0xfb2 (`news_item_fns`) with slot 0 the rule number (+9), 1 the kind (the deadline state: 0 passed, 1 today, 2
/// in a week, 3 lifted), 2 the window number (+1 of the window), 3 the date's day of the year, 4 its year, 5 the nation
/// id (-1 without a nation). Sent to the managers of the nation's clubs (`exe::news_send_to_nation_club_managers`),
/// else of the continent (`exe::news_send_to_continent_managers`, `transfer_rules::CONTINENT_ID`), else to all
/// managers (`exe::news_send_to_all_managers`).
/// Original: `TRANSFER_RULES::post_deadline_news` (0x8e9080, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    covered!("sx21_3 deadline news");
    let mut date = [0u8; 8];
    exe::transfer_window_get_date(window, date.as_mut_ptr() as usize, year);
    let (build, set) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    build(n, 0xfb2, 0);
    set(n, 0, read_u8(this + 9) as i8 as u32);
    set(n, 1, kind as u8 as i8 as u32);
    set(n, 2, read_u8(window + 1) as i8 as u32);
    set(n, 3, read_i16(date.as_ptr() as usize) as u32);
    set(n, 4, read_u16(date.as_ptr() as usize + 2) as u32);
    let nation = read_usize(this + transfer_rules::NATION_ID);
    set(n, 5, if nation != 0 { read_u32(nation) } else { u32::MAX });
    send_rules_news(this, n);
}

/// Sends a rule set's news item: to the managers of its nation's clubs, else of its continent, else to all.
pub(crate) unsafe fn send_rules_news(this: usize, n: usize) {
    let nation = read_usize(this + transfer_rules::NATION_ID);
    let continent = read_usize(this + transfer_rules::CONTINENT_ID);
    if nation != 0 {
        exe::news_send_to_nation_club_managers(read_usize(G_NEWS), n, nation);
    } else if continent != 0 {
        exe::news_send_to_continent_managers(read_usize(G_NEWS), n, continent);
    } else {
        exe::news_send_to_all_managers(read_usize(G_NEWS), n);
    }
}

/// Comparer for `transfer_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_TRANSFER_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Writes into the shared buffer (0xde1f64) the format `fmt` with the nationality adjective (form 2, 100 bytes,
/// `exe::nation_get_nationality_adjective`) of the nation with index `nation` (`G_NATION_TABLE`).
pub(crate) unsafe fn format_with_nationality(fmt: usize, nation: u32) {
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut adjective = [0u8; 100];
    let record = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
    exe::nation_get_nationality_adjective(record, adjective.as_mut_ptr() as usize, 100, 2);
    text(BACKGROUND_TEXT, fmt, 100, 100, adjective.as_ptr());
}

/// Writes the transfer deadline headline, or with `story` the story naming the nation's clubs, into a news text.
///
/// `TRANSFER_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT`, and the base text of the countries' own versions. The deadline
/// state is the news item's slot 1 (`exe::newsitem_get_slot`). The story (`story` set): the format for the state (0
/// 0x98a020 passed, 1 0x989f20 today, 2 0x989e70 in a week, 3 0x98a148 lifted) with the nationality adjective of the
/// nation in slot 5 (`format_with_nationality`). The headline: "Transfer deadline" (0xa9e3a0), "Transfer deadline
/// today" (0xa9e388), "Transfer deadline in one week" (0xa9e368) or "Transfer deadline lifted" (0xa9e34c). Either goes
/// from the shared buffer into the text (`exe::text_set_string`); another state writes nothing. The rule set is not
/// read.
/// Original: `TRANSFER_RULES::write_deadline_news_text` (0x8e91b0, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_rules_write_deadline_news_text(_this: usize, news: usize, story: u32, text: usize) {
    let state = exe::newsitem_get_slot(news, 1) as u8;
    if story != 0 {
        let nation = exe::newsitem_get_slot(news, 5);
        let fmt = match state {
            0 => 0x98a020,
            1 => 0x989f20,
            2 => 0x989e70, // sx21_3: the story a week before
            3 => 0x98a148,
            _ => return,
        };
        covered!("sx21_3 deadline story");
        format_with_nationality(fmt, nation);
    } else {
        let fmt = match state {
            0 => 0xa9e3a0,
            1 => 0xa9e388,
            2 => 0xa9e368, // sx21_3: the headline a week before
            3 => 0xa9e34c,
            _ => return,
        };
        covered!("sx21_3 deadline headline");
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        sprintf(BACKGROUND_TEXT, fmt);
    }
    exe::text_set_string(text, BACKGROUND_TEXT as *const u8);
}

/// Comparer for `transfer_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_TRANSFER_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| transfer_rules_write_deadline_news_text(this, news, story, t), || format!("transfer_rules_write_deadline_news_text(rules {:#x}, story {})", this, story));
}

// ---------- sx21_4: the base transfer rules: the default answers of slots 0x14, 0x20 and 0x24 (argentina_rules.cpp) ----------

/// The base answer of vtable slot 0x14: always 1 (no country of 3.9.68 overrides it).
///
/// `TRANSFER_RULES::rule_slot_5(_a1, _a2, _a3)`: returns 1 without reading its arguments.
/// Original: `TRANSFER_RULES::rule_slot_5` (0x40a5f0, argentina_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_rules_rule_slot_5(_this: usize, _a1: u32, _a2: u32, _a3: u32) -> u32 {
    covered!("sx21_4 slot 5");
    1 // sx21_4: slot 5 allows
}

/// Comparer for `transfer_rules_rule_slot_5`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_rule_slot_5(this: usize, a1: u32, a2: u32, a3: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32) -> u32>(IDX_TRANSFER_RULES_RULE_SLOT_5)(this, a1, a2, a3);
    let c = transfer_rules_rule_slot_5(this, a1, a2, a3);
    SCOREBOARD.record(r == c, || format!("transfer_rules_rule_slot_5 original={} rust={}", r, c));
    r
}

/// The base loan check: every loan is allowed.
///
/// `TRANSFER_RULES::can_loan_player(_club, _player, _msg, _reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_LOAN_PLAYER` of the countries without a loan rule: returns 1, writing no message nor
/// reason.
/// Original: `TRANSFER_RULES::can_loan_player` (0x40a600, argentina_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_loan_player(_this: usize, _club: usize, _player: usize, _msg: usize, _reason: *mut u16) -> u32 {
    covered!("sx21_4 base loan check");
    1 // sx21_4: the loan is allowed
}

/// Comparer for `transfer_rules_can_loan_player`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_loan_player(this: usize, club: usize, player: usize, msg: usize, reason: *mut u16) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_TRANSFER_RULES_CAN_LOAN_PLAYER)(this, club, player, msg, reason);
    let c = transfer_rules_can_loan_player(this, club, player, msg, reason);
    SCOREBOARD.record(r == c, || format!("transfer_rules_can_loan_player(club {:#x}, player {:#x}) original={} rust={}", club, player, r, c));
    r
}

/// The base check of a loan's end: a loaned player may be recalled or sent back at any time.
///
/// `TRANSFER_RULES::can_end_loan(_club, _player, _msg, _date, _flag)`, the vtable slot
/// `transfer_rules_vtable::CAN_END_LOAN` of the countries without a loan deadline (England among them): returns 1.
/// Original: `TRANSFER_RULES::can_end_loan` (0x40a610, argentina_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_end_loan(_this: usize, _club: usize, _player: usize, _msg: usize, _date: usize, _flag: u32) -> u32 {
    covered!("sx21_4 base loan end");
    1 // sx21_4: the loan may end
}

/// Comparer for `transfer_rules_can_end_loan` (`rules_compare_can_end_loan`: the return and the message).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32>(IDX_TRANSFER_RULES_CAN_END_LOAN);
    rules_compare_can_end_loan(o, transfer_rules_can_end_loan, "transfer_rules_can_end_loan", this, club, player, msg, date, flag)
}

// ---------- sx21_5: England's squad limits and cup-tied players, and a transfer window's date (england_rules.cpp, argentina_rules.cpp) ----------

/// Fills a 42-byte match squad restriction record: every byte 0xff (no limit), then the given bytes.
pub(crate) unsafe fn fill_squad_restrictions_with(out: usize, limits: &[(usize, u8)]) {
    for k in 0..42 {
        write_u8(out + k, 0xff);
    }
    for &(at, v) in limits {
        write_u8(out + at, v);
    }
}

/// Side-by-side comparer of a `fill_squad_restrictions` over the 42 bytes.
pub(crate) unsafe fn compare_squad_restrictions(name: &str, o: unsafe extern "thiscall" fn(usize, usize, usize), r: unsafe extern "thiscall" fn(usize, usize, usize), this: usize, fixture: usize, out: usize) {
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(out, 42)], || o(this, fixture, out), || r(this, fixture, out));
    SCOREBOARD.record(equal, || format!("{}(fixture {:#x}) original={:x?} rust={:x?}", name, fixture, mo, mr));
}

/// England's squad limits of a match: three non-EU players (byte +5) in every competition.
///
/// `ENGLAND_RULES::fill_squad_restrictions(fixture, out)`, the vtable slot
/// `transfer_rules_vtable::FILL_SQUAD_RESTRICTIONS` of England: the 42-byte record `out` at 0xff (no limit) and byte
/// +5 [inference: the non-EU limit] 3. The fixture is not read.
/// Original: `ENGLAND_RULES::fill_squad_restrictions` (0x579c50, england_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn england_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_5 england squad limits");
    fill_squad_restrictions_with(out, &[(5, 3)]); // sx21_5: three non-EU players
}

/// Comparer for `england_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_england_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ENGLAND_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("england_rules_fill_squad_restrictions", o, england_rules_fill_squad_restrictions, this, fixture, out);
}

/// TRANSFER_RULES::get_ineligibility_code (0x8e8a60, thiscall(player, fixture), ret 8, al).
const FN_TRANSFER_RULES_GET_INELIGIBILITY_CODE: usize = 0x8e8a60;

/// The base eligibility (`TRANSFER_RULES::get_ineligibility_code`), the answer of every country's own version when
/// its rule does not apply.
pub(crate) unsafe fn base_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let f: unsafe extern "thiscall" fn(usize, usize, usize) -> u32 = core::mem::transmute(FN_TRANSFER_RULES_GET_INELIGIBILITY_CODE);
    f(this, player, fixture)
}

/// The player's statistics entry in the fixture's competition, when that competition is one of the `cups` keys and he
/// played in it for a club other than his current one (cup-tied); otherwise 0.
///
/// The fixture's `competition()` (none: 0), its id among `cups`; the player's sheet (`staff::PLAYER`, none: 0); his
/// entry in the competition's statistics (`exe::comp_stats_find_player_entry` on the Comp_Stats at +8 of the
/// competition's object in `G_COMP_OBJECT_TABLE`; none: 0); with a current club (`club_job()`; none: 0), the entry's
/// club id (+8) other than that club's.
pub(crate) unsafe fn cup_tied_entry(player: usize, fixture: usize, cups: &[usize]) -> usize {
    let comp = Fixture(fixture).competition().addr();
    if comp == 0 {
        return 0;
    }
    let id = read_u32(comp);
    if !cups.iter().any(|&k| read_u32(k) == id) {
        return 0;
    }
    let sheet = Staff(player).player().addr();
    if sheet == 0 {
        return 0;
    }
    let object = read_usize(read_usize(G_COMP_OBJECT_TABLE) + id as usize * 4);
    let entry = exe::comp_stats_find_player_entry(read_usize(object + league::COMP_STATS), sheet);
    let club = Staff(player).club_job().addr();
    if entry == 0 || club == 0 || read_u32(entry + 8) == read_u32(club) { // entry +8: the club he played for
        return 0;
    }
    entry
}

/// Why a player may not play an English match, or 0: cup-tied in the FA Cup or the League Cup (1), else the base
/// rules.
///
/// `ENGLAND_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of England: in `KEY_CLUB_COMP_ENGLISH_FA_CUP` or
/// `KEY_CLUB_COMP_ENGLISH_LEAGUE_CUP`, a player who already played that cup for another club (`cup_tied_entry`) gets 1;
/// any other case, the base answer (`TRANSFER_RULES::get_ineligibility_code`).
/// Original: `ENGLAND_RULES::get_ineligibility_code` (0x57a090, england_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn england_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    if cup_tied_entry(player, fixture, &[KEY_CLUB_COMP_ENGLISH_FA_CUP, KEY_CLUB_COMP_ENGLISH_LEAGUE_CUP]) != 0 {
        covered!("sx21_5 england cup-tied");
        return 1; // sx21_5: cup-tied
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer of a `get_ineligibility_code`: the code (al) of both and `G_CONTRACT_LOOKUP_RESULT`, side by side.
pub(crate) unsafe fn compare_ineligibility(name: &str, o: unsafe extern "thiscall" fn(usize, usize, usize) -> u32, r: unsafe extern "thiscall" fn(usize, usize, usize) -> u32, this: usize, player: usize, fixture: usize) -> u32 {
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(G_CONTRACT_LOOKUP_RESULT, 4)], || o(this, player, fixture), || r(this, player, fixture));
    SCOREBOARD.record(equal && ro as u8 == rr as u8, || format!("{}(player {:#x}, fixture {:#x}) original={} {:x?} rust={} {:x?}", name, player, fixture, ro as u8, mo, rr as u8, mr));
    ro
}

/// Comparer for `england_rules_get_ineligibility_code`.
pub(crate) unsafe extern "thiscall" fn compare_england_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_ENGLAND_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("england_rules_get_ineligibility_code", o, england_rules_get_ineligibility_code, this, player, fixture)
}

/// The date of a transfer window entry in a given year.
///
/// `transfer_window_get_date(out, year)`, on a 6-byte window date (`this`): the Date (`exe::date_date_549f70`) with the
/// day (+3, signed), the month (+4), `year` and the weekday the date moves to (+2, signed; -1 none) [inference].
/// Returns `out`.
/// Original: `transfer_window_get_date` (0x40a7d0, argentina_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn transfer_window_get_date(this: usize, out: usize, year: u32) -> usize {
    covered!("sx21_5 window date");
    exe::date_date_549f70(out as *mut [u16; 4], read_u8(this + 3) as i8 as i16 as u16 as u32, read_u8(this + transfer_window::MONTH) as u32, year, read_u8(this + 2) as i8 as i16 as u16 as u32); // sx21_5: the day and the month
    out
}

/// Comparer for `transfer_window_get_date`: side by side over the 8 bytes of the date.
pub(crate) unsafe extern "thiscall" fn compare_transfer_window_get_date(this: usize, out: usize, year: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_TRANSFER_WINDOW_GET_DATE);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(out, 8)], || o(this, out, year), || transfer_window_get_date(this, out, year));
    SCOREBOARD.record(equal && ro == rr, || format!("transfer_window_get_date(window {:#x}, year {}) original={:x?} rust={:x?}", this, year as u16, mo, mr));
    ro
}

// ---------- sx21_6: the constructors of the Argentine, Belgian and French transfer rules (argentina_rules.cpp, belgium_rules.cpp, france_rules.cpp) ----------

/// The common shape of a country's transfer rules constructor: the base rules with the five arguments
/// (`exe::new_transfer_rules`), the country's vtable, then its windows (`init`, the country's `init_transfer_windows`).
pub(crate) unsafe fn construct_country_rules(this: usize, a: [u32; 5], vtable: u32, init: unsafe extern "thiscall" fn(usize)) {
    exe::new_transfer_rules(this, a[0], a[1], a[2], a[3], a[4]);
    write_u32(this, vtable);
    init(this);
}

/// Builds Argentina's transfer rules: two windows and a foreign player limit of 20.
///
/// `ARGENTINA_RULES::Argentina_rules(a1..a5)`, once, when the transfer manager builds its rules (0x8d2743). The base
/// with the five arguments, the vtable 0x9674a0, the two windows (`argentina_rules_init_transfer_windows`) and
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` 20. Returns the object.
/// Original: `ARGENTINA_RULES::Argentina_rules` (0x40a580, argentina_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_argentina_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_6 argentina rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x9674a0, argentina_rules_init_transfer_windows);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 0x14); // sx21_6: 20 foreign players
    this
}

/// Comparer for `construct_argentina_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_argentina_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_ARGENTINA_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_argentina_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_argentina_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Builds Belgium's transfer rules: three windows and no foreign nor non-EU limit.
///
/// `BELGIUM_RULES::BELGIUM_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x967c10, the three windows (`belgium_rules_init_transfer_windows`) and
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` and `transfer_rules::NON_EU_PLAYER_LIMIT` 0xff (no limit). Returns the object.
/// Original: `BELGIUM_RULES::BELGIUM_RULES` (0x424b90, belgium_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_belgium_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_6 belgium rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x967c10, belgium_rules_init_transfer_windows);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 0xff);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 0xff); // sx21_6: no non-EU limit
    this
}

/// Comparer for `construct_belgium_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_belgium_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_BELGIUM_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_belgium_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_belgium_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Builds France's transfer rules: three windows, the base limits.
///
/// `FRANCE_RULES::FRANCE_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96ae48 and the three windows (`france_rules_init_transfer_windows`). Returns the object.
/// Original: `FRANCE_RULES::FRANCE_RULES` (0x5c1570, france_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_france_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_6 france rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96ae48, france_rules_init_transfer_windows); // sx21_6: the France vtable
    this
}

/// Comparer for `construct_france_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_france_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_FRANCE_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_france_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_france_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

// ---------- sx21_7: the constructors of the German, Greek and Italian transfer rules (germany_rules.cpp, greece_rules.cpp, italy_rules.cpp) ----------

/// Builds Germany's transfer rules: two windows, the base limits.
///
/// `GERMANY_RULES::GERMANY_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments (`construct_country_rules`), the vtable 0x96b3cc and the two windows (`germany_rules_init_transfer_windows`).
/// Returns the object.
/// Original: `GERMANY_RULES::GERMANY_RULES` (0x5dff70, germany_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_germany_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_7 germany rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96b3cc, germany_rules_init_transfer_windows); // sx21_7: the Germany vtable
    this
}

/// Comparer for `construct_germany_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_germany_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_GERMANY_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_germany_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_germany_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Builds Greece's transfer rules: two windows and a non-EU limit of 6.
///
/// `GREECE_RULES::GREECE_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96b784, the two windows (`greece_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 6. Returns the object.
/// Original: `GREECE_RULES::GREECE_RULES` (0x5eceb0, greece_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_greece_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_7 greece rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96b784, greece_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 6); // sx21_7: six non-EU players in Greece
    this
}

/// Comparer for `construct_greece_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_greece_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_GREECE_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_greece_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_greece_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Builds Italy's transfer rules: three windows and a non-EU limit of 40.
///
/// `ITALY_RULES::ITALY_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96c96c, the three windows (`italy_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 40. Returns the object.
/// Original: `ITALY_RULES::ITALY_RULES` (0x661380, italy_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_italy_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_7 italy rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96c96c, italy_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 0x28); // sx21_7: forty non-EU players in Italy
    this
}

/// Comparer for `construct_italy_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_italy_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_ITALY_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_italy_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_italy_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

// ---------- sx21_8: the Japanese transfer rules and their windows, and the Portuguese constructor (japan_rules.cpp, portugal_rules.cpp) ----------

/// Japan's transfer windows: from 12 December (moved to the Saturday [inference]) to 4 May; and from 30 May (moved to
/// the Saturday [inference]) to 29 October.
pub(crate) const JAPAN_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x0f, 0x00, 0x06, 0x0c, 0x0b, 0x01],
    [0x0f, 0x00, 0xff, 0x04, 0x04, 0x00],
    [0x0f, 0x01, 0x06, 0x1e, 0x04, 0x01], // sx21_8: Japan's second window opens on 30 May
    [0x0f, 0x01, 0xff, 0x1d, 0x09, 0x00],
];

/// Japan's rule (15): two windows, from 12 December to 4 May and from 30 May to 29 October.
///
/// `JAPAN_RULES::init_transfer_windows()`: the window count (+8) 2 and the table at +4 (`set_transfer_windows`, 24 bytes
/// via `exe::crt_malloc`; out of memory, the japan_rules.cpp line 0x4d box) from `JAPAN_TRANSFER_WINDOWS`.
/// Original: `JAPAN_RULES::init_transfer_windows` (0x666c40, japan_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn japan_rules_init_transfer_windows(this: usize) {
    covered!("sx21_8 japan windows");
    set_transfer_windows(this, 2, &JAPAN_TRANSFER_WINDOWS, 0x9eafbc, 0x4d);
}

/// Comparer for `japan_rules_init_transfer_windows` (`compare_transfer_rules_ctor`: fields and windows).
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_init_transfer_windows(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_JAPAN_RULES_INIT_TRANSFER_WINDOWS);
    compare_transfer_rules_ctor("japan_rules_init_transfer_windows", this, || o(this), |s| japan_rules_init_transfer_windows(s));
}

/// Builds Japan's transfer rules: two windows, the base limits.
///
/// `JAPAN_RULES::JAPAN_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments (`construct_country_rules`), the vtable 0x96ccfc and the two windows (`japan_rules_init_transfer_windows`).
/// Returns the object.
/// Original: `JAPAN_RULES::JAPAN_RULES` (0x666bd0, japan_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_japan_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_8 japan rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96ccfc, japan_rules_init_transfer_windows); // sx21_8: the Japan vtable
    this
}

/// Comparer for `construct_japan_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_japan_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_JAPAN_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_japan_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_japan_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Builds Portugal's transfer rules: two windows, the base limits.
///
/// `PORTUGAL_RULES::PORTUGAL_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96e9c0 and the two windows (`portugal_rules_init_transfer_windows`). Returns the object.
/// Original: `PORTUGAL_RULES::PORTUGAL_RULES` (0x7d3d80, portugal_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_portugal_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_8 portugal rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96e9c0, portugal_rules_init_transfer_windows); // sx21_8: the Portugal vtable
    this
}

/// Comparer for `construct_portugal_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_portugal_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_PORTUGAL_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_portugal_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_portugal_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

// ---------- sx21_9: the constructors of the Russian and Spanish transfer rules (russia_rules.cpp, spain_rules.cpp) ----------

/// Builds Russia's transfer rules: two windows, the base limits.
///
/// `RUSSIA_RULES::RUSSIA_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments (`construct_country_rules`), the vtable 0x96f340 and the two windows (`russia_rules_init_transfer_windows`).
/// Returns the object.
/// Original: `RUSSIA_RULES::RUSSIA_RULES` (0x7ec770, russia_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_russia_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_9 russia rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96f340, russia_rules_init_transfer_windows); // sx21_9: the Russia vtable
    this
}

/// Comparer for `construct_russia_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_russia_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_RUSSIA_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_russia_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_russia_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Builds Spain's transfer rules: two windows and a non-EU limit of 6.
///
/// `SPAIN_RULES::SPAIN_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96fdec, the two windows (`spain_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 6. Returns the object.
/// Original: `SPAIN_RULES::SPAIN_RULES` (0x859400, spain_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_spain_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_9 spain rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96fdec, spain_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 6); // sx21_9: six non-EU players in Spain
    this
}

/// Comparer for `construct_spain_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_spain_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_SPAIN_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_spain_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_spain_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

// ---------- sx21_24: the transfer deadline news of France, Italy and Norway (france_rules.cpp, italy_rules.cpp, norway_rules.cpp) ----------

/// Posts a country's transfer deadline news item (0xfb2) to the managers of a nation's clubs: slot 0 the rule number
/// (+9), 1 the kind (the deadline state), 2 the window number (+1 of the window), 3 and 4 the window's date in `year`
/// (`exe::transfer_window_get_date`: day of the year and year), 5 `nation_id`; sent with
/// `exe::news_send_to_nation_club_managers` to `nation`.
pub(crate) unsafe fn post_country_deadline_news(this: usize, window: usize, kind: u32, year: u32, nation_id: u32, nation: usize) {
    let mut date = [0u8; 8];
    exe::transfer_window_get_date(window, date.as_mut_ptr() as usize, year);
    let (build, set) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    build(n, 0xfb2, 0);
    set(n, 0, read_u8(this + 9) as i8 as u32);
    set(n, 1, kind as u8 as i8 as u32);
    set(n, 2, read_u8(window + 1) as i8 as u32);
    set(n, 3, read_i16(date.as_ptr() as usize) as u32);
    set(n, 4, read_u16(date.as_ptr() as usize + 2) as u32);
    set(n, 5, nation_id);
    exe::news_send_to_nation_club_managers(read_usize(G_NEWS), n, nation);
}

/// Posts France's transfer deadline news, except for the restricted window (number 1).
///
/// `FRANCE_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of France, from the transfer manager's window news: nothing for the window numbered 1; otherwise
/// `post_country_deadline_news` with the nation of `KEY_NATION_FRANCE` (id and record in `G_NATION_TABLE`).
/// Original: `FRANCE_RULES::post_deadline_news` (0x5c1a70, france_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn france_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) == 1 {
        return;
    }
    covered!("sx21_24 france deadline news");
    let id = read_u32(KEY_NATION_FRANCE);
    post_country_deadline_news(this, window, kind, year, id, read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE)));
}

/// Comparer for `france_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_FRANCE_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Posts Italy's transfer deadline news, except the lifted notice (kind 3) of the third window (number 2).
///
/// `ITALY_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS` of
/// Italy: nothing for kind 3 in the window numbered 2; otherwise `post_country_deadline_news` with the rule set's nation
/// (`transfer_rules::NATION_ID`, its id in slot 5).
/// Original: `ITALY_RULES::post_deadline_news` (0x661a30, italy_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn italy_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) == 2 && kind as u8 == 3 {
        return;
    }
    covered!("sx21_24 italy deadline news");
    let nation = read_usize(this + transfer_rules::NATION_ID);
    post_country_deadline_news(this, window, kind, year, read_u32(nation), nation);
}

/// Comparer for `italy_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_ITALY_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Posts Norway's transfer deadline news, except the lifted notices (kind 3).
///
/// `NORWAY_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of Norway: nothing for kind 3; otherwise `post_country_deadline_news` with the rule set's nation
/// (`transfer_rules::NATION_ID`, its id in slot 5).
/// Original: `NORWAY_RULES::post_deadline_news` (0x7947d0, norway_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn norway_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if kind as u8 == 3 {
        return;
    }
    covered!("sx21_24 norway deadline news");
    let nation = read_usize(this + transfer_rules::NATION_ID);
    post_country_deadline_news(this, window, kind, year, read_u32(nation), nation);
}

/// Comparer for `norway_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_norway_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_NORWAY_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

// ---------- sx21_25: the transfer deadline news of Belgium and Germany (belgium_rules.cpp, germany_rules.cpp) ----------

/// Posts Belgium's transfer deadline news, except the lifted notices (kind 3) of the later windows.
///
/// `BELGIUM_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of Belgium: nothing for kind 3 in a window numbered other than 0; otherwise `post_country_deadline_news` with the id
/// of `KEY_NATION_BELGIUM` in slot 5, sent to the rule set's nation (`transfer_rules::NATION_ID`).
/// Original: `BELGIUM_RULES::post_deadline_news` (0x424fa0, belgium_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn belgium_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) != 0 && kind as u8 == 3 {
        return;
    }
    covered!("sx21_25 belgium deadline news");
    post_country_deadline_news(this, window, kind, year, read_u32(KEY_NATION_BELGIUM), read_usize(this + transfer_rules::NATION_ID));
}

/// Comparer for `belgium_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_BELGIUM_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Posts Germany's transfer deadline news, except the lifted notices (kind 3) of the later windows.
///
/// `GERMANY_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of Germany: nothing for kind 3 in a window numbered other than 0; otherwise `post_country_deadline_news` with the id
/// of `KEY_NATION_GERMANY` in slot 5, sent to the rule set's nation (`transfer_rules::NATION_ID`).
/// Original: `GERMANY_RULES::post_deadline_news` (0x5e0310, germany_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn germany_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) != 0 && kind as u8 == 3 {
        return;
    }
    covered!("sx21_25 germany deadline news");
    post_country_deadline_news(this, window, kind, year, read_u32(KEY_NATION_GERMANY), read_usize(this + transfer_rules::NATION_ID));
}

/// Comparer for `germany_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_GERMANY_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

// ---------- sx21_33: a transfer offer: the empty constructor, the clause total and a player's contract talks status (transfer_offer.cpp) ----------

/// Builds an empty transfer offer: its due date and no lists.
///
/// `TRANSFER_OFFER::TRANSFER_OFFER()`: the Date at `offer::DUE_DATE` (`exe::date_date_54a110`), then the rival offer list
/// (+0) and `offer::EXCHANGE_PLAYERS` (+4) at 0. Returns the offer.
/// Original: `TRANSFER_OFFER::TRANSFER_OFFER` (0x8e5680, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn construct_transfer_offer(this: usize) -> usize {
    covered!("sx21_33 empty offer");
    exe::date_date_54a110(this + offer::DUE_DATE); // sx21_33: the due date
    write_u32(this, 0); // the rival offer list
    write_u32(this + offer::EXCHANGE_PLAYERS, 0); // sx21_33: no exchange players
    this
}

/// Comparer for `construct_transfer_offer`: side by side over the lists and the due date.
pub(crate) unsafe extern "thiscall" fn compare_construct_transfer_offer(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_CONSTRUCT_TRANSFER_OFFER);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(this, 8), (this + offer::DUE_DATE, 8)], || o(this), || construct_transfer_offer(this));
    SCOREBOARD.record(equal && ro == rr, || format!("construct_transfer_offer(offer {:#x}) original={:x?} rust={:x?}", this, mo, mr));
    ro
}

/// The sum of an offer's two clause amounts, counting only positive ones.
///
/// `TRANSFER_OFFER::get_clause_total()`: `offer.appearance_fee()` when above 0 plus `offer.international_fee()` when above
/// 0.
/// Original: `TRANSFER_OFFER::get_clause_total` (0x8e7ef0, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_clause_total(this: usize) -> i32 {
    covered!("sx21_33 clause total");
    let o = Offer(this);
    let (a, b) = (o.appearance_fee() as i32, o.international_fee() as i32);
    (if a > 0 { a } else { 0 }) + if b > 0 { b } else { 0 } // sx21_33: only positive clauses
}

/// Comparer for `transfer_offer_get_clause_total`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_clause_total(this: usize) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_TRANSFER_OFFER_GET_CLAUSE_TOTAL)(this);
    let c = transfer_offer_get_clause_total(this);
    SCOREBOARD.record(r == c, || format!("transfer_offer_get_clause_total(offer {:#x}) original={} rust={}", this, r, c));
    r
}

/// The contract talks status of a player in an offer: the target's, or an exchange player's; 4 when he is not in it.
///
/// `TRANSFER_OFFER::get_player_talks_status(player_id)`: the target (`offer.target_staff_id()`): when the offer is
/// withdrawn (`offer.status()` 3), `offer::TERMS_STATE` becomes 4 (collapsed) first; returns `offer.terms_state()`.
/// Otherwise the exchange player with that id (`offer.exchange_players()`, walked with `exe::llist_get_next` from the
/// head): his `exchange_player::TERMS_STATE`; none: 4.
/// Original: `TRANSFER_OFFER::get_player_talks_status` (0x8e7f10, transfer_offer.cpp, thiscall, ret 4, al).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_player_talks_status(this: usize, player: u32) -> u32 {
    let o = Offer(this);
    if player as usize == o.target_staff_id() {
        if o.status() == 3 {
            covered!("sx21_33 withdrawn offer talks collapse");
            o.set_terms_state(4); // sx21_33: the talks collapse
        }
        return o.terms_state() as u32;
    }
    let list = o.exchange_players().addr();
    if list != 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            if read_u32(d) == player {
                return read_u8(d + exchange_player::TERMS_STATE) as u32;
            }
        }
    }
    4
}

/// Comparer for `transfer_offer_get_player_talks_status`: the status (al) and the terms byte, side by side.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_player_talks_status(this: usize, player: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_TRANSFER_OFFER_GET_PLAYER_TALKS_STATUS);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(this + offer::TERMS_STATE, 1)], || o(this, player), || transfer_offer_get_player_talks_status(this, player));
    SCOREBOARD.record(equal && ro as u8 == rr as u8, || format!("transfer_offer_get_player_talks_status(offer {:#x}, player {}) original={} {:x?} rust={} {:x?}", this, player, ro as u8, mo, rr as u8, mr));
    ro
}

// ---------- sx21_34: a transfer offer: finding an exchange player, the total worth and the destructor (transfer_offer.cpp) ----------

/// The exchange list entry of an offer for a player, or 0 when he is not part of it.
///
/// `TRANSFER_OFFER::find_exchange_player(player)`: the entries of `offer.exchange_players()` (walked with
/// `exe::llist_get_next` from the head) whose id (+0) is the player's (`[player]`); none or no list: 0.
/// Original: `TRANSFER_OFFER::find_exchange_player` (0x8e82f0, transfer_offer.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn transfer_offer_find_exchange_player(this: usize, player: usize) -> usize {
    let list = Offer(this).exchange_players().addr();
    if list == 0 {
        return 0;
    }
    write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
    loop {
        let d = exe::llist_get_next(list);
        if d == 0 {
            return 0;
        }
        if read_u32(d) == read_u32(player) { // sx21_34: the entry of this player
            covered!("sx21_34 exchange player found");
            return d;
        }
    }
}

/// Comparer for `transfer_offer_find_exchange_player`: the entry of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_find_exchange_player(this: usize, player: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_TRANSFER_OFFER_FIND_EXCHANGE_PLAYER)(this, player);
    let c = transfer_offer_find_exchange_player(this, player);
    SCOREBOARD.record(r == c, || format!("transfer_offer_find_exchange_player(offer {:#x}, player {:#x}) original={:#x} rust={:#x}", this, player, r, c));
    r
}

/// An offer's total worth: the fee, the clauses, the sell-on share and the exchange players.
///
/// `TRANSFER_OFFER::get_total_value(fee_only, no_exchange, valued, with_sell_on)`: the fee (`offer.fee()`); without
/// `fee_only`, the positive clauses (`offer.appearance_fee()`, `offer.international_fee()`) and, with `with_sell_on` and a
/// positive `offer.sell_on_percent()`, that share of the target's `staff::VALUE` (divided by 100, toward zero). Without
/// `no_exchange`, each exchange player (`offer.exchange_players()`, from the head): with `valued`, the contract manager's
/// valuation (`exe::contract_manager_calc_player_value(.., target, 0, 0, -1, 0)`); otherwise his `staff::VALUE`.
/// Defect of the original: with `valued`, each exchange player adds the valuation of the target, not his own.
/// Original: `TRANSFER_OFFER::get_total_value` (0x8e7a70, transfer_offer.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_total_value(this: usize, fee_only: u32, no_exchange: u32, valued: u32, with_sell_on: u32) -> i32 {
    let o = Offer(this);
    let target = staff_at(o.target_staff_id() as isize);
    let mut total = o.fee() as i32;
    if fee_only == 0 {
        let (a, b) = (o.appearance_fee() as i32, o.international_fee() as i32);
        if a > 0 {
            total = total.wrapping_add(a);
        }
        if b > 0 {
            total = total.wrapping_add(b);
        }
        let share = o.sell_on_percent() as i8;
        if share > 0 && with_sell_on != 0 {
            covered!("sx21_34 sell-on share");
            total = total.wrapping_add(read_i32(target.addr() + staff::VALUE).wrapping_mul(share as i32) / 100); // sx21_34: the sell-on share
        }
    }
    let list = o.exchange_players().addr();
    if list != 0 && no_exchange == 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            covered!("sx21_34 exchange player worth");
            total = total.wrapping_add(if valued != 0 {
                exe::contract_manager_calc_player_value(read_usize(G_CONTRACT_MANAGER), target.addr(), 0usize, 0, -1, 0)
            } else {
                read_i32(staff_at(read_i32(d) as isize).addr() + staff::VALUE)
            });
        }
    }
    total
}

/// Comparer for `transfer_offer_get_total_value`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_total_value(this: usize, fee_only: u32, no_exchange: u32, valued: u32, with_sell_on: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32) -> i32>(IDX_TRANSFER_OFFER_GET_TOTAL_VALUE);
    let (r, c, _, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, fee_only, no_exchange, valued, with_sell_on), || transfer_offer_get_total_value(this, fee_only, no_exchange, valued, with_sell_on));
    SCOREBOARD.record(r == c, || format!("transfer_offer_get_total_value(offer {:#x}, {}, {}, {}, {}) original={} rust={}", this, fee_only, no_exchange, valued, with_sell_on, r, c));
    r
}

/// Destroys a transfer offer: it leaves the rival offer list shared by the player's offers (freeing it when it was the
/// last one) and frees its exchange player list.
///
/// `TRANSFER_OFFER::~TRANSFER_OFFER()`: the rival list (+0): with one entry, emptied (`exe::llist_clear`) and freed
/// (`exe::crt_operator_delete`); otherwise the offer's slot (`offer::SLOT_INDEX`) is taken out of it
/// (`exe::llist_remove`). Then `offer.exchange_players()`, when present, emptied and freed.
/// Original: `TRANSFER_OFFER::~TRANSFER_OFFER` (0x8e5710, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn destroy_transfer_offer(this: usize) {
    covered!("sx21_34 offer destroyed");
    let rivals = read_usize(this);
    if rivals != 0 {
        if read_u16(rivals + llist::COUNT) == 1 {
            exe::llist_clear(rivals);
            exe::crt_operator_delete(rivals);
        } else {
            exe::llist_remove(rivals, this + offer::SLOT_INDEX);
        }
    }
    let list = read_usize(this + offer::EXCHANGE_PLAYERS);
    if list != 0 {
        exe::llist_clear(list);
        exe::crt_operator_delete(list);
    }
}

/// Comparer for `destroy_transfer_offer`: only the original (it frees memory).
pub(crate) unsafe extern "thiscall" fn compare_destroy_transfer_offer(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DESTROY_TRANSFER_OFFER)(this)
}

// ---------- sx21_35: a transfer offer: resetting it as a cash bid (transfer_offer.cpp) ----------

/// Resets an offer as a cash bid of `fee` by `club` for `player`; between clubs of the same division, a famous player
/// may hear of it (one chance in 20).
///
/// `TRANSFER_OFFER::init_transfer_offer(player, club, fee)`. Without a player or a club: the transfer_offer.cpp line
/// 0x4b1 box and nothing else. `offer::PLAYER_AWARE`: 1 when the player's club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`) is in the bidding club's `division()`, `exe::utils_random(20)` draws 0 and his
/// `current_reputation()` is above 7000; otherwise 0. Then: no lists (+0, `offer::EXCHANGE_PLAYERS`), the buyer
/// (`offer::BUYER_CLUB_ID`) and target (`offer::TARGET_STAFF_ID`) ids, `offer::APPEARANCE_GAMES` and
/// `offer::INTERNATIONAL_GAMES` 10, `offer::JOB_TYPE` 0xb, `offer::NEGOTIATION_INDEX` and `offer::SERIAL` -1,
/// `offer::FEE`, the low nibble of `offer::COMPLETION_TIMING` cleared, and `offer::OFFER_TYPE`, both clause amounts,
/// `offer::SELL_ON_PERCENT`, `offer::INSTALMENTS`, `offer::STATUS`, `offer::TERMS_STATE`, `offer::RESPONSE_ROUND` and
/// `offer::PRE_CONTRACT` at 0.
/// Original: `TRANSFER_OFFER::init_transfer_offer` (0x8e78f0, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn init_transfer_offer(this: usize, player: usize, club: usize, fee: u32) {
    if player == 0 || club == 0 {
        show_error_at(0xa9e318, 0x4b1);
        return;
    }
    let o = Offer(this);
    let seller = game_club_of_contract(game_get_contract_and_store(player));
    let mut aware = 0;
    if seller.addr() != 0 && game_club_of_contract(game_get_contract_and_store(player)).division().addr() == Club(club).division().addr()
        && exe::utils_random(0x14) == 0 && Staff(player).player().current_reputation() > 0x1b58 { // sx21_35: a famous player
        covered!("sx21_35 the player hears of the bid");
        aware = 1;
    }
    o.set_player_aware(aware);
    write_u32(this, 0); // the rival offer list
    write_u32(this + offer::EXCHANGE_PLAYERS, 0);
    o.set_buyer_club_id(read_usize(club));
    o.set_target_staff_id(read_usize(player));
    o.set_appearance_games(0xa);
    o.set_international_games(0xa); // sx21_35: ten games for each clause
    o.set_job_type(0xb);
    o.set_negotiation_index(usize::MAX);
    o.set_serial(usize::MAX);
    o.set_fee(fee as usize);
    o.set_offer_type(0);
    o.set_appearance_fee(0);
    o.set_international_fee(0);
    o.set_sell_on_percent(0);
    o.set_instalments(0);
    o.set_status(0);
    o.set_terms_state(0);
    o.set_response_round(0);
    o.set_pre_contract(0);
    o.set_completion_timing(o.completion_timing() & 0xf0);
}

/// Comparer for `init_transfer_offer`: side by side over the 0x41-byte offer, `G_CONTRACT_LOOKUP_RESULT` and the random
/// generator.
pub(crate) unsafe extern "thiscall" fn compare_init_transfer_offer(this: usize, player: usize, club: usize, fee: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_INIT_TRANSFER_OFFER);
    let mut regions = vec![(this, 0x41usize), (G_CONTRACT_LOOKUP_RESULT, 4)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, player, club, fee), || init_transfer_offer(this, player, club, fee));
    SCOREBOARD.record(equal, || format!("init_transfer_offer(offer {:#x}, player {:#x}, club {:#x}, fee {}) original={:x?} rust={:x?}", this, player, club, fee, mo, mr));
}

// ---------- sx21_37: the language character table: upper and lower case and the name comparison (utils.cpp) ----------

/// The language character table: three bytes a character, +0 the sort key, +1 the upper-case form, +2 the lower-case
/// form.
const CHARACTER_TABLE: usize = 0xaa2154;

/// The upper-case form of a character from the language table (+1 of its 3-byte entry); control codes (below 0x20) are
/// returned as they came.
///
/// `utils_char_to_upper(c)`: the character byte below 0x20, returned unchanged (in al); otherwise the table's
/// upper-case byte.
/// Original: `utils_char_to_upper` (0x90c2d0, utils.cpp, cdecl, al).
pub(crate) unsafe extern "C" fn utils_char_to_upper(c: u32) -> u32 {
    let b = c as u8;
    if b < 0x20 {
        return c;
    }
    covered!("sx21_37 upper case");
    read_u8(CHARACTER_TABLE + b as usize * 3 + 1) as u32 // sx21_37: the upper-case column
}

/// Comparer for `utils_char_to_upper`: the character (al) of both.
pub(crate) unsafe extern "C" fn compare_utils_char_to_upper(c: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_UTILS_CHAR_TO_UPPER)(c);
    let m = utils_char_to_upper(c);
    SCOREBOARD.record(r as u8 == m as u8, || format!("utils_char_to_upper({:#x}) original={:#x} rust={:#x}", c as u8, r as u8, m as u8));
    r
}

/// The lower-case form of a character from the language table (+2 of its 3-byte entry); control codes (below 0x20) are
/// returned as they came.
///
/// `utils_char_to_lower(c)`: the character byte below 0x20, returned unchanged (in al); otherwise the table's
/// lower-case byte.
/// Original: `utils_char_to_lower` (0x90c2f0, utils.cpp, cdecl, al).
pub(crate) unsafe extern "C" fn utils_char_to_lower(c: u32) -> u32 {
    let b = c as u8;
    if b < 0x20 {
        return c;
    }
    covered!("sx21_37 lower case");
    read_u8(CHARACTER_TABLE + b as usize * 3 + 2) as u32 // sx21_37: the lower-case column
}

/// Comparer for `utils_char_to_lower`: the character (al) of both.
pub(crate) unsafe extern "C" fn compare_utils_char_to_lower(c: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_UTILS_CHAR_TO_LOWER)(c);
    let m = utils_char_to_lower(c);
    SCOREBOARD.record(r as u8 == m as u8, || format!("utils_char_to_lower({:#x}) original={:#x} rust={:#x}", c as u8, r as u8, m as u8));
    r
}

/// Compares two strings for name sorting: -1, 0 or 1, by the language's sort keys, optionally ignoring case and up to
/// a length.
///
/// `utils_string_compare(a, b, case_sensitive, length)`. A missing `a`: -1 when `b` exists, else 0; a missing `b`: 1.
/// Character by character while both go on: the bytes, or with the sort keys (+0 of the language table) unless the
/// language (`exe::langlib_get_language`) is 0xa; without `case_sensitive`, both through the lower-case column (+2) of
/// the table. The first difference gives -1 (a's below, unsigned) or 1. With a `length` above 0, reaching it gives 0.
/// When one string ends: `a` going on gives 1, `b` going on -1, both ending 0.
/// Original: `utils_string_compare` (0x90c1d0, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_string_compare(a: *const u8, b: *const u8, case_sensitive: u32, length: u32) -> i32 {
    let keys = exe::langlib_get_language() != 0xa;
    if a.is_null() {
        return if b.is_null() { 0 } else { -1 };
    }
    if b.is_null() {
        return 1;
    }
    let mut i = 0usize;
    if read_u8(a as usize) != 0 {
        loop {
            let (mut x, mut y) = (read_u8(a as usize + i), read_u8(b as usize + i));
            if y == 0 {
                break;
            }
            if keys {
                y = read_u8(CHARACTER_TABLE + y as usize * 3);
                x = read_u8(CHARACTER_TABLE + x as usize * 3);
            }
            if case_sensitive == 0 {
                x = read_u8(CHARACTER_TABLE + x as usize * 3 + 2);
                y = read_u8(CHARACTER_TABLE + y as usize * 3 + 2);
            }
            if x != y {
                covered!("sx21_37 strings differ");
                return if x < y { -1 } else { 1 }; // sx21_37: the first difference
            }
            if length > 0 && i as u32 == length - 1 {
                return 0;
            }
            i += 1;
            if read_u8(a as usize + i) == 0 {
                break;
            }
        }
    }
    if read_u8(a as usize + i) != 0 {
        1
    } else if read_u8(b as usize + i) != 0 {
        -1
    } else {
        0
    }
}

/// Comparer for `utils_string_compare`: the answer of both.
pub(crate) unsafe extern "C" fn compare_utils_string_compare(a: *const u8, b: *const u8, case_sensitive: u32, length: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(*const u8, *const u8, u32, u32) -> i32>(IDX_UTILS_STRING_COMPARE)(a, b, case_sensitive, length);
    let m = utils_string_compare(a, b, case_sensitive, length);
    SCOREBOARD.record(r == m, || format!("utils_string_compare(case {}, length {}) original={} rust={}", case_sensitive, length, r, m));
    r
}
