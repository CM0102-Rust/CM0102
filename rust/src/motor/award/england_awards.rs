use super::*;

/// Gives England's yearly awards on their dates, moves the month awards on at the season's end and runs the base check.
///
/// `EnglandAwards::daily_update(today)`, the virtual +4 of England's awards (from `award_manager_process_date`).
/// - 5 April: the player of the year (award 0) and the young player of the year (award 1, up to 21: filters −1, 0,
///   0x11, −1... and 0x15, 0, 0x11, −1...) from the Premier Division's stats (`award_player_of_year`), then the team of
///   the season of each division (awards 7, 13, 19, 25) and, with the lower divisions (`awards_lower_divisions`), the
///   Conference (award 31).
/// - 30 May: the manager of the year of each division (awards 6, 12, 18, 24; the Conference's 30).
/// - The day of the year the nation's season ends (`key_nation_record::SEASON_END_DAY` of the nation's
///   `G_LEAGUE_TABLE` row, `exe::key_nation_index_of_nation`, signed day against the unsigned end day): the month
///   awards (3, 9, 15, 21, then 4, 5, 10, 11, 16, 17, 22, 23; with the lower divisions 28, 29, 27) start the new season
///   with today's year.
/// - Always: the base month change check (`NationAwards::daily_update`).
/// Original: `EnglandAwards::daily_update` (0x579610, england_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn england_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 5, 3) {
        covered!("sx03_2 england year awards");
        award_player_of_year(this, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, today, nation_award(this, 0), [-1, 0, 0x11, -1, -1, -1, -1]);
        award_player_of_year(this, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, today, nation_award(this, 1), [0x15, 0, 0x11, -1, -1, -1, -1]); // sx03_2: young player up to 21
        for (k, key) in ENGLAND_DIVISIONS.iter().enumerate() {
            award_team_of_season(this, *key, nation_award(this, 7 + 6 * k));
        }
        if awards_lower_divisions(this) {
            award_team_of_season(this, KEY_CLUB_COMP_ENGLISH_CONFERENCE, nation_award(this, 31));
        }
    }
    if awards_day_is(today, 0x1e, 4) {
        covered!("sx03_2 england managers of the year");
        for (k, key) in ENGLAND_DIVISIONS.iter().enumerate() {
            award_manager_of_year(this, today, nation_award(this, 6 + 6 * k), *key); // sx03_2: manager of the year
        }
        if awards_lower_divisions(this) {
            award_manager_of_year(this, today, nation_award(this, 30), KEY_CLUB_COMP_ENGLISH_CONFERENCE);
        }
    }
    let row = G_LEAGUE_TABLE.wrapping_add((exe::key_nation_index_of_nation(read_usize(this + NATION_AWARDS_NATION)) as isize * 0x48) as usize);
    if read_i16(today) as i32 == read_u16(row + key_nation_record::SEASON_END_DAY) as i32 {
        covered!("sx03_2 england month awards new season");
        let year = read_u16(today + cm_date::YEAR);
        for k in [3, 9, 15, 21, 4, 5, 10, 11, 16, 17, 22, 23] {
            month_award_start_new_season(nation_award(this, k), year); // sx03_2: month awards new season
        }
        if awards_lower_divisions(this) {
            for k in [28, 29, 27] {
                month_award_start_new_season(nation_award(this, k), year);
            }
        }
    }
    let base: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_NATION_AWARDS_DAILY_UPDATE);
    base(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_england_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ENGLAND_AWARDS_DAILY_UPDATE)(this, today)
}

/// Gives England's month awards at the turn of the month: the managers, then the players.
///
/// `EnglandAwards::on_month_change()`, the virtual +0xc of England's awards (from `NationAwards::daily_update` when the
/// month changes, before the month ratings are reset). The manager of the month (`award_month_manager`) of each
/// division (awards 3, 9, 15, 21) and, with the lower divisions, the Conference (27); then the player of the month and
/// the young player of the month (up to 20) of each division (awards 4 and 5, 10 and 11, 16 and 17, 22 and 23; the
/// Conference's 28 and 29) from the month ratings (`award_month_player`).
/// Original: `EnglandAwards::on_month_change` (0x579900, england_awards.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn england_awards_on_month_change(this: usize) {
    for (k, key) in ENGLAND_DIVISIONS.iter().enumerate() {
        award_month_manager(nation_award(this, 3 + 6 * k), *key); // sx03_2: manager of the month
    }
    let lower = awards_lower_divisions(this);
    if lower {
        covered!("sx03_2 conference manager of the month");
        award_month_manager(nation_award(this, 27), KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    }
    covered!("sx03_2 england month players");
    for k in 0..4 {
        award_month_player(this, nation_award(this, 4 + 6 * k), -1);
        award_month_player(this, nation_award(this, 5 + 6 * k), 0x14); // sx03_2: young player of the month
    }
    if awards_lower_divisions(this) {
        award_month_player(this, nation_award(this, 28), -1);
        award_month_player(this, nation_award(this, 29), 0x14);
    }
}

pub(crate) unsafe extern "thiscall" fn compare_england_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ENGLAND_AWARDS_ON_MONTH_CHANGE)(this)
}

/// Builds the team of the week of an award when it is the team award of one of England's divisions.
///
/// `EnglandAwards::update_team_of_the_week(award)`, the virtual +0x10 of England's awards. The team awards are 2, 8, 14,
/// 20 and, with the lower divisions, 26 (the Conference); for one of them, `build_team_of_the_week` with the award's
/// competition (+9).
/// Original: `EnglandAwards::update_team_of_the_week` (0x579af0, england_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn england_awards_update_team_of_the_week(this: usize, award: usize) {
    let team_award = [2, 8, 14, 20].iter().any(|&k| nation_award(this, k) == award) // sx03_2: the division team awards
        || awards_lower_divisions(this) && nation_award(this, 26) == award;
    if team_award {
        covered!("sx03_2 england team of the week");
        build_team_of_the_week(this, award);
    }
}

pub(crate) unsafe extern "thiscall" fn compare_england_awards_update_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ENGLAND_AWARDS_UPDATE_TEAM_OF_THE_WEEK)(this, award)
}

/// Award `k` of a nation's awards object.
pub(crate) unsafe fn nation_award(this: usize, k: usize) -> usize {
    read_usize(read_usize(this + NATION_AWARDS_TABLE) + k * 4)
}

/// The yearly player award of a competition from its stats table (`nation_awards_award_player_of_year`): the last seven
/// arguments are the filters (min age or −1, position flags, appearances...) as each nation passes them.
pub(crate) unsafe fn award_player_of_year(this: usize, comp_key: usize, today: usize, award: usize, filters: [i32; 7]) {
    let f: unsafe extern "thiscall" fn(usize, u32, usize, usize, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_AWARD_PLAYER_OF_YEAR);
    let [a, b, c, d, e, g, h] = filters;
    f(this, read_u32(comp_key), today, award, a, b, c, d, e, g, h)
}

/// The team of the season of a league (`NationAwards::award_team_of_season`).
pub(crate) unsafe fn award_team_of_season(this: usize, comp_key: usize, award: usize) {
    let f: unsafe extern "thiscall" fn(usize, u32, usize) = core::mem::transmute(FN_NATION_AWARDS_AWARD_TEAM_OF_SEASON);
    f(this, read_u32(comp_key), award)
}

/// The manager of the year of a league (`nation_awards_award_manager_of_year`).
pub(crate) unsafe fn award_manager_of_year(this: usize, today: usize, award: usize, comp_key: usize) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(FN_NATION_AWARDS_AWARD_MANAGER_OF_YEAR);
    f(this, today, award, read_u32(comp_key))
}

/// Moves a month award's slots on to the new season (`MONTH_AWARD::start_new_season(year)`).
pub(crate) unsafe fn month_award_start_new_season(award: usize, year: u16) {
    let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_MONTH_AWARD_START_NEW_SEASON);
    f(award, year as u32)
}

/// The player of the month of a month award from the nation's month ratings, for an age limit or −1
/// (`MONTH_AWARD::award_best_rated_player`).
pub(crate) unsafe fn award_month_player(this: usize, award: usize, age: i32) {
    let f: unsafe extern "thiscall" fn(usize, usize, i32) = core::mem::transmute(FN_MONTH_AWARD_AWARD_BEST_RATED_PLAYER);
    f(award, read_usize(this + NATION_AWARDS_MONTH_RATINGS), age)
}

/// The manager of the month of a league: the best manager of the month (`Staff_Records::find_manager_of_the_month`)
/// takes the month award with his club, in the month and year of the staff records' last daily update
/// (`staff_records_fields::CURRENT_MONTH`/`CURRENT_YEAR`); none, nothing. The club is read without a check, as in the
/// original.
pub(crate) unsafe fn award_month_manager(award: usize, comp_key: usize) {
    let find: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(FN_STAFF_RECORDS_FIND_MANAGER_OF_THE_MONTH);
    let manager = find(read_usize(G_STAFF_RECORDS), read_u32(comp_key));
    if manager == 0 {
        return;
    }
    let records = read_usize(G_STAFF_RECORDS);
    let manager = Staff(manager);
    // the high bytes of the month and year arguments are the registers' (Staff_Records::add_month_award_record keeps
    // only the low byte and word)
    exe::month_award_set_winner(award, read_i32(manager.addr()), read_i32(manager.club_job().addr()), read_u8(records + staff_records_fields::CURRENT_MONTH) as u32, read_u16(records + staff_records_fields::CURRENT_YEAR) as u32);
}

/// The team of the week of an award's competition (`nation_awards_build_team_of_the_week(comp id, award)`).
pub(crate) unsafe fn build_team_of_the_week(this: usize, award: usize) {
    let f: unsafe extern "thiscall" fn(usize, u32, usize) = core::mem::transmute(FN_NATION_AWARDS_BUILD_TEAM_OF_THE_WEEK);
    f(this, read_u32(read_usize(award + 9)), award)
}

/// Whether the awards' nation plays its lower divisions (the Conference for England: `league_selected` with
/// `LOWER_DIVISIONS_LOADED`).
pub(crate) unsafe fn awards_lower_divisions(this: usize) -> bool {
    Nation(read_usize(this + NATION_AWARDS_NATION)).league_selected() & league_selected::LOWER_DIVISIONS_LOADED != 0
}

/// NationAwards::daily_update (0x768310, thiscall(today), ret 4): the month change check of every nation's awards.
pub(crate) const FN_NATION_AWARDS_DAILY_UPDATE: usize = 0x768310;

/// nation_awards_award_player_of_year (0x768cf0, thiscall(comp id, today, award, 7 filters), ret 0x28).
pub(crate) const FN_NATION_AWARDS_AWARD_PLAYER_OF_YEAR: usize = 0x768cf0;

/// NationAwards::award_team_of_season (0x7698f0, thiscall(comp id, award), ret 8).
pub(crate) const FN_NATION_AWARDS_AWARD_TEAM_OF_SEASON: usize = 0x7698f0;

/// nation_awards_award_manager_of_year (0x768940, thiscall(today, award, comp id), ret 0xc).
pub(crate) const FN_NATION_AWARDS_AWARD_MANAGER_OF_YEAR: usize = 0x768940;

/// nation_awards_build_team_of_the_week (0x769c70, thiscall(comp id, award), ret 8).
pub(crate) const FN_NATION_AWARDS_BUILD_TEAM_OF_THE_WEEK: usize = 0x769c70;

/// MONTH_AWARD::start_new_season (0x7672e0, thiscall(year), ret 4).
pub(crate) const FN_MONTH_AWARD_START_NEW_SEASON: usize = 0x7672e0;

/// MONTH_AWARD::award_best_rated_player (0x767150, thiscall(month ratings, age), ret 8).
pub(crate) const FN_MONTH_AWARD_AWARD_BEST_RATED_PLAYER: usize = 0x767150;

/// Staff_Records::find_manager_of_the_month (0x86f950, thiscall(comp id), ret 4): the person, or 0.
pub(crate) const FN_STAFF_RECORDS_FIND_MANAGER_OF_THE_MONTH: usize = 0x86f950;

pub(crate) const NATION_AWARDS_MONTH_RATINGS: usize = 0xa;

/// England's four divisions in award order: the competition key, the first award slot of the division (a block of six:
/// team, manager of the month, player of the month, young player of the month, manager of the year, team of the season
/// in the order the routines below use).
pub(crate) const ENGLAND_DIVISIONS: [usize; 4] = [KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION];

/// The shared body of the nations' `update_team_of_the_week`: when `award` is one of the table's `slots`, the team of
/// the week (`build_team_of_the_week`).
pub(crate) unsafe fn nation_awards_team_of_the_week_of(this: usize, award: usize, slots: &[usize]) {
    if slots.iter().any(|&k| nation_award(this, k) == award) {
        covered!("sx05b_5 team of the week");
        build_team_of_the_week(this, award);
    }
}

/// rule: the English awards object is built for England with month ratings; from a saved game it loads them, otherwise
/// it creates its awards
///
/// `nation_awards_construct` with `ENGLAND_AWARDS`: the saved awards with a file, else the month ratings and
/// `EnglandAwards::init_awards(file)`. Returns this.
/// Original: `EnglandAwards::EnglandAwards` (0x578780, england_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn england_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &ENGLAND_AWARDS, file, core::mem::transmute(FN_ENGLAND_AWARDS_INIT))
}

/// rule: England has 26 awards (32 with the Conference): the English players' player and young player of the year;
/// then for each division (Premier, First, Second, Third and, with the lower divisions, the Conference) the team of the
/// week, the manager, player and young player of the month (August to May), the manager of the year and the
/// division's team of the year
///
/// The count +8 (0x20 with `league_selected::LOWER_DIVISIONS_LOADED` in the nation's `nation::LEAGUE_SELECTED`, else
/// 0x1a; the error box at line 0x95 without the table) and the awards (`nation_awards_build`), kind 1, no scope: the
/// players' player of the year (national and world reputations 8000/5000, no competition) and young player (7000/3500);
/// then per division, from slot 2 + 6k: the team of the week (team award, span 1), the manager of the month (a month
/// award from August (7) of the current year, the dword [`G_CURRENT_DATE_YEAR`] with the original's stack high bytes
/// left clean, to May (4) of the next; not for players), the player and the young player of the month (month awards
/// for players), the manager of the year (not for players) and the players' select team of the year (team award); the
/// reputations by division as in `ENGLAND_DIVISION_AWARDS`. The original counts the slot index only when an award's
/// new succeeds (so one failed new shifts the rest); the copy keeps the fixed slots.
/// Original: `EnglandAwards::init_awards` (0x5788c0, england_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn england_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let lower = awards_lower_divisions(this);
    let mut specs = vec![
        AwardSpec::Year([n, 0, k(KEY_STAFF_COMP_ENGLISH_PLAYERS_PLAYER_OF_THE_YEAR), 8000, 5000, u32::MAX, 1, 0, 0, f, 1]),
        AwardSpec::Year([n, 1, k(KEY_STAFF_COMP_ENGLISH_PLAYERS_YOUNG_PLAYER_OF_THE_YEAR), 7000, 3500, u32::MAX, 1, 0, 0, f, 1]),
    ];
    let divisions = if lower { &ENGLAND_DIVISION_AWARDS[..] } else { &ENGLAND_DIVISION_AWARDS[..4] };
    for (d, (comp_key, block)) in divisions.iter().enumerate() {
        let comp = k(*comp_key);
        let i = 2 + 6 * d as u32;
        let r = &block.reputations;
        let month = |j: u32, key: usize, rep: (u32, u32), players: u32| AwardSpec::Month([n, i + j, k(key), rep.0, rep.1, comp, 7, y, 4, y + 1, f, players]);
        specs.push(AwardSpec::Team([n, i, k(block.keys[0]), r[0].0, r[0].1, comp, 1, 0, f, 1]));
        specs.push(month(1, block.keys[1], r[1], 0));
        specs.push(month(2, block.keys[2], r[2], 1));
        specs.push(month(3, block.keys[3], r[3], 1)); // rx11_6: the young player of the month
        specs.push(AwardSpec::Year([n, i + 4, k(block.keys[4]), r[4].0, r[4].1, comp, 1, 0, 0, f, 0]));
        specs.push(AwardSpec::Team([n, i + 5, k(block.keys[5]), r[5].0, r[5].1, comp, 1, 0, f, 1]));
    }
    covered!("rx11_6 english awards built");
    if lower {
        covered!("rx11_6 conference awards built");
    }
    nation_awards_build(this, &specs, ENGLAND_AWARDS_CPP, 0x95);
}

pub(crate) unsafe extern "thiscall" fn compare_england_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_ENGLAND_AWARDS_CONSTRUCT)(this, file);
    let count = if awards_lower_divisions(this) { 0x20 } else { 0x1a };
    compare_nation_awards_built(r, this, file, &ENGLAND_AWARDS, count, "england_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_england_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ENGLAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "england_awards_init");
}

/// `EnglandAwards::init_awards(file)` (0x5788c0, thiscall, ret 4), through its hook.
pub(crate) const FN_ENGLAND_AWARDS_INIT: usize = 0x5788c0;

/// The English awards' class: the vtable 0x969f38, England (`KEY_NATION_ENGLAND`), nation id 7, type 1, with month
/// ratings (the error box at line 0x6a when they cannot be built).
pub(crate) const ENGLAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x969f38, nation_key: Some(KEY_NATION_ENGLAND), nation_id: 7, kind: 1,
    month_ratings: Some((ENGLAND_AWARDS_CPP, 0x6a)) };

/// The English divisions' award blocks for `england_awards_init`: the club competition key and the six staff
/// competitions with their (national, world) reputations, Premier to Conference.
pub(crate) const ENGLAND_DIVISION_AWARDS: [(usize, EnglandDivisionAwards); 5] = [
    (KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_TEAM_OF_THE_WEE, KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_MANAGER_OF_THE_9CFBD8,
            KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_PLAYER_OF_THE_M, KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_YOUNG_PLAYER_OF,
            KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_MANAGER_OF_THE_9CFBD4, KEY_STAFF_COMP_ENGLISH_PLAYERS_PREMIER_DIVISION_SELECT],
        reputations: [(4000, 500), (5000, 1500), (5000, 1500), (4500, 1000), (7500, 3500), (6500, 2500)] }),
    (KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_MANAGER_OF_THE_MO,
            KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_PLAYER_OF_THE_MON, KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_YOUNG_PLAYER_OF_T,
            KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_MANAGER_OF_THE_YE, KEY_STAFF_COMP_ENGLISH_PLAYERS_FIRST_DIVISION_SELECT],
        reputations: [(3000, 500), (3000, 500), (3500, 500), (3000, 500), (5000, 500), (4500, 500)] }),
    (KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_MANAGER_OF_THE_M,
            KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_PLAYER_OF_THE_MO, KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_YOUNG_PLAYER_OF,
            KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_MANAGER_OF_THE_Y, KEY_STAFF_COMP_ENGLISH_PLAYERS_SECOND_DIVISION_SELECT],
        reputations: [(2000, 0), (2000, 0), (2500, 0), (2000, 0), (3000, 0), (3000, 0)] }),
    (KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_MANAGER_OF_THE_MO,
            KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_PLAYER_OF_THE_MON, KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_YOUNG_PLAYER_OF_T,
            KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_MANAGER_OF_THE_YE, KEY_STAFF_COMP_ENGLISH_PLAYERS_THIRD_DIVISION_SELECT],
        reputations: [(1500, 0), (1000, 0), (1750, 0), (1500, 0), (2000, 0), (2000, 0)] }),
    (KEY_CLUB_COMP_ENGLISH_CONFERENCE, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_CONFERENCE_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_CONFERENCE_MANAGER_OF_THE_MONTH,
            KEY_STAFF_COMP_ENGLISH_CONFERENCE_PLAYER_OF_THE_MONTH, KEY_STAFF_COMP_ENGLISH_CONFERENCE_YOUNG_PLAYER_OF_THE_M,
            KEY_STAFF_COMP_ENGLISH_CONFERENCE_MANAGER_OF_THE_YEAR, KEY_STAFF_COMP_ENGLISH_PLAYERS_CONFERENCE_SELECT],
        reputations: [(1500, 0), (1000, 0), (1750, 0), (1500, 0), (2000, 0), (2000, 0)] }),
];

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\england_awards.cpp" (the error boxes).
pub(crate) const ENGLAND_AWARDS_CPP: usize = 0x9c4460;

/// One English division's block of awards (team of the week, manager, player and young player of the month, manager
/// of the year, the division's team of the year; six awards from `first`): the staff competition keys in that order,
/// the club competition `comp` and the reputations (national, world) of each.
pub(crate) struct EnglandDivisionAwards {
    pub(crate) keys: [usize; 6],
    pub(crate) reputations: [(u32, u32); 6],
}
