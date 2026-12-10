use super::*;

/// Gives the world and continental player awards on their dates, outside 2001.
///
/// `InternationalAwards::daily_update(today)`, the virtual +4 of the international awards (from
/// `award_manager_process_date`). Nothing in 2001 (`cm_date::YEAR` 0x7d1). On 6 May, the world player of the year
/// (award 0) from the award manager's world year ratings (+0x10), filter 2; on 6 June, award 0 is decided from its
/// shortlist (`nation_awards_award_from_shortlist`) and award 1 is given from the same ratings, filter 3; on 16 June,
/// the best three of Africa, Europe, South America and Oceania (awards 2 to 5,
/// `nation_awards_award_top_three_from_ratings` with the continent key and 0, 1, 0). No base month check.
/// Original: `InternationalAwards::daily_update` (0x632e20, international_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn international_awards_daily_update(this: usize, today: usize) {
    if read_u16(today + cm_date::YEAR) == 0x7d1 {
        return;
    }
    if awards_day_is(today, 6, 4) {
        covered!("sx03_4 world player of the year");
        award_world_player_from_ratings(this, today, nation_award(this, 0), 2); // sx03_4: 6 May
    }
    if awards_day_is(today, 6, 5) {
        let shortlist: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_NATION_AWARDS_AWARD_FROM_SHORTLIST);
        shortlist(this, today, nation_award(this, 0));
        award_world_player_from_ratings(this, today, nation_award(this, 1), 3);
    }
    if awards_day_is(today, 0x10, 5) {
        let top_three: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, u32, u32) = core::mem::transmute(FN_NATION_AWARDS_AWARD_TOP_THREE_FROM_RATINGS);
        let ratings = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_fields::WORLD_YEAR_RATINGS);
        for (k, continent) in [KEY_CONTINENT_AFRICA, KEY_CONTINENT_EUROPE, KEY_CONTINENT_SOUTH_AMERICA, KEY_CONTINENT_OCEANIA].iter().enumerate() {
            top_three(this, today, nation_award(this, 2 + k), ratings, read_u32(*continent), 0, 1, 0);
        }
    }
}

pub(crate) unsafe extern "thiscall" fn compare_international_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_INTERNATIONAL_AWARDS_DAILY_UPDATE)(this, today)
}

/// Whether `today` (a Date: day of the year, year) is day `day` of month `month` (zero-based) of its own year
/// (`exe::date_date_549f70` with any weekday).
pub(crate) unsafe fn awards_day_is(today: usize, day: u32, month: u32) -> bool {
    is_date_today(make_date_dword(day, month, read_u16(today + cm_date::YEAR) as u32, u32::MAX), today)
}

/// The player of the year from the award manager's world year ratings, with the award's position filter (2 or 3).
pub(crate) unsafe fn award_world_player_from_ratings(this: usize, today: usize, award: usize, filter: i32) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_AWARD_PLAYER_OF_YEAR_FROM_RATINGS);
    let ratings = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_fields::WORLD_YEAR_RATINGS); // the world year ratings
    f(this, today, award, ratings, -1, -1, -1, -1, -1, filter, -1)
}

/// NationAwards::award_player_of_year_from_ratings (0x7683c0, thiscall(today, award, year ratings, 7 filters), ret 0x28).
pub(crate) const FN_NATION_AWARDS_AWARD_PLAYER_OF_YEAR_FROM_RATINGS: usize = 0x7683c0;

/// nation_awards_award_from_shortlist (0x768b20, thiscall(today, award), ret 8).
pub(crate) const FN_NATION_AWARDS_AWARD_FROM_SHORTLIST: usize = 0x768b20;

/// nation_awards_award_top_three_from_ratings (0x768720, thiscall(today, award, year ratings, continent, a, b, c), ret 0x1c).
pub(crate) const FN_NATION_AWARDS_AWARD_TOP_THREE_FROM_RATINGS: usize = 0x768720;

/// The player of the year of `award` from the year ratings (`NationAwards::award_player_of_year_from_ratings`) with
/// the award manager's ratings table and the seven filters as the nation passes them.
pub(crate) unsafe fn award_player_of_year_from_ratings(this: usize, today: usize, award: usize, filters: [i32; 7]) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_PLAYER_OF_YEAR_FROM_RATINGS);
    let [a, b, c, d, e, g, h] = filters;
    f(this, today, award, read_usize(read_usize(G_AWARD_MANAGER) + AWARD_MANAGER_YEAR_RATINGS), a, b, c, d, e, g, h)
}

/// The `NationAwards` routines the nations' `daily_update` call by address that the England item (sx03_2) has no
/// helper for: the player of the year from the year ratings (today, award, ratings, then seven filters; ret 0x28), the
/// top three from the ratings (today, award, then seven filters ending in the position mask and the mode; ret 0x24)
/// and the base daily update (today; ret 4).
pub(crate) const FN_NATION_AWARDS_PLAYER_OF_YEAR_FROM_RATINGS: usize = 0x7683c0;

/// The award manager's year ratings table (`YEAR_RATINGS`, +0xc of `G_AWARD_MANAGER`) [inference].
pub(crate) const AWARD_MANAGER_YEAR_RATINGS: usize = 0xc;

/// The player of the year of `award` from the award manager's world ratings (`AWARD_MANAGER_WORLD_RATINGS`,
/// `NationAwards::award_player_of_year_from_ratings`) with the seven filters as the nation passes them.
pub(crate) unsafe fn award_player_of_year_from_world_ratings(this: usize, today: usize, award: usize, filters: [i32; 7]) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_PLAYER_OF_YEAR_FROM_RATINGS);
    let [a, b, c, d, e, g, h] = filters;
    f(this, today, award, read_usize(read_usize(G_AWARD_MANAGER) + AWARD_MANAGER_WORLD_RATINGS), a, b, c, d, e, g, h)
}

/// The award manager's second year ratings table (+0x10 of `G_AWARD_MANAGER`, the `YEAR_RATINGS` the manager builds
/// with the day of 20 June 2001; the international awards call it the world ratings) [inference]; the first one (+0xc)
/// is `AWARD_MANAGER_YEAR_RATINGS`.
pub(crate) const AWARD_MANAGER_WORLD_RATINGS: usize = 0x10;

/// rule: the international awards object belongs to no nation; from a saved game it loads its awards, otherwise it
/// creates them
///
/// `nation_awards_construct` with `INTERNATIONAL_AWARDS`: the `NationAwards` base, the vtable, no nation record, the
/// id 1 and the type 4; with a file, the saved awards; when they do not load (or without a file),
/// `InternationalAwards::init_awards(file)`. Returns this.
/// Original: `InternationalAwards::InternationalAwards` (0x632ac0, international_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn international_awards_construct(this: usize, file: usize) -> usize {
    covered!("rx13_2 international awards object");
    nation_awards_construct(this, &INTERNATIONAL_AWARDS, file, core::mem::transmute(FN_INTERNATIONAL_AWARDS_INIT))
}

/// rule: the six international awards of the year are the FIFA world player (from a shortlist), the world footballer,
/// the African, European and South American footballers and the Oceania player of the year, for players, with no club
/// competition; the reputations by award as in `INTERNATIONAL_YEAR_AWARDS`
///
/// The count +8 = 6 and the table (the error box at line 0x63 without it), then the six year awards
/// (`nation_awards_build`): nation id, slot, the staff competition, the two reputations, no club competition (−1), kind
/// 1, the scope (only the first award: a copy of `FIFA_WORLD_PLAYER_SCOPE` on the stack, which gives it a shortlist;
/// the others none), option 0, the file, for players. The original counts the slot index only when an award's new
/// succeeds (so one failed new shifts the rest); the copy keeps the fixed slots.
/// Original: `InternationalAwards::init_awards` (0x632b30, international_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn international_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let scope = FIFA_WORLD_PLAYER_SCOPE;
    let specs: Vec<AwardSpec> = INTERNATIONAL_YEAR_AWARDS.iter().enumerate().map(|(k, &(key, national, world))| {
        let shortlist = if k == 0 { scope.as_ptr() as u32 } else { 0 }; // rx13_2: only the FIFA world player
        AwardSpec::Year([n, k as u32, read_u32(key), national, world, u32::MAX, 1, shortlist, 0, file as u32, 1])
    }).collect();
    covered!("rx13_2 international awards built");
    nation_awards_build(this, &specs, INTERNATIONAL_AWARDS_CPP, 0x63);
}

pub(crate) unsafe extern "thiscall" fn compare_international_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_INTERNATIONAL_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &INTERNATIONAL_AWARDS, 6, "international_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_international_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_INTERNATIONAL_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "international_awards_init");
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\international_awards.cpp" (the error boxes).
pub(crate) const INTERNATIONAL_AWARDS_CPP: usize = 0x9e9dd4;

/// `InternationalAwards::init_awards(file)` (0x632b30, thiscall, ret 4), through its hook.
pub(crate) const FN_INTERNATIONAL_AWARDS_INIT: usize = 0x632b30;

/// The international awards' class: the vtable 0x96bb78, no nation record, nation id 1, type 4, no month ratings.
pub(crate) const INTERNATIONAL_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96bb78, nation_key: None, nation_id: 1, kind: 4, month_ratings: None };

/// The six international player awards of the year in table order with their (national, world) reputations: the FIFA
/// world player, the world footballer, the African, European and South American footballers and the Oceania player.
pub(crate) const INTERNATIONAL_YEAR_AWARDS: [(usize, u32, u32); 6] = [
    (KEY_STAFF_COMP_FIFA_WORLD_PLAYER_OF_THE_YEAR, 9000, 8000),
    (KEY_STAFF_COMP_WORLD_FOOTBALLER_OF_THE_YEAR, 9000, 8000),
    (KEY_STAFF_COMP_AFRICAN_FOOTBALLER_OF_THE_YEAR, 7000, 5250),
    (KEY_STAFF_COMP_EUROPEAN_FOOTBALLER_OF_THE_YEAR, 9000, 8000),
    (KEY_STAFF_COMP_SOUTH_AMERICAN_FOOTBALLER_OF_THE_YEAR, 7000, 6000),
    (KEY_STAFF_COMP_OCEANIA_PLAYER_OF_THE_YEAR, 5000, 3000),
];

/// The 14-byte scope of the FIFA world player award's shortlist: the kind byte 5, three dwords −1 and the byte 10 [the
/// meaning of each: inference; the YEAR_AWARD constructor hands it to the shortlist's constructor].
pub(crate) const FIFA_WORLD_PLAYER_SCOPE: [u8; 0xe] = [5, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xa];
