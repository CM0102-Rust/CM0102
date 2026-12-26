use super::*;

/// Builds the Brazilian awards (`nation_awards_construct` with `BRAZIL_AWARDS`): the saved awards with a file, else
/// `BrazilAwards::init_awards(file)`. Returns this.
/// Original: `BrazilAwards::BrazilAwards` (0x43d2b0, brazil_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn construct_brazil_awards(this: u32, file: u32) -> u32 {
    covered!("rx09_13 brazilian awards");
    nation_awards_construct(this, &BRAZIL_AWARDS, file, core::mem::transmute(FN_BRAZIL_AWARDS_INIT as usize))
}

/// Comparer for `construct_brazil_awards` (`compare_nation_awards_built`, 58 awards): only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_construct_brazil_awards(this: u32, file: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONSTRUCT_BRAZIL_AWARDS as u32)(this, file);
    compare_nation_awards_built(r, this, file, &BRAZIL_AWARDS, 0x3a, "construct_brazil_awards")
}

/// The Brazilian awards' day:
/// - 10 July (`awards_day_is`): for each state championship (`BRAZIL_STATES`, award block 10 + 4k) from its stats
///   (`award_player_of_year`): the best player (block + 1; filters −1, 0, 0x11), the top goalscorer (+ 2; statistic 2)
///   and the best goalkeeper (+ 3; positions 1);
/// - 16 December: the First Division's player of the year (award 1), team of the year (4, `award_team_of_season`), top
///   goalscorer (2) and young player of the year (3, up to 21); then the Second Division's (6, 9, 7 and 8);
/// - always: the base month change check (`NationAwards::daily_update`).
/// Original: `BrazilAwards::daily_update` (0x43e990, brazil_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn brazil_awards_daily_update(this: u32, today: u32) {
    if awards_day_is(today, 0xa, 6) {
        covered!("rx09_13 brazilian state awards");
        for (k, &(comp, _)) in BRAZIL_STATES.iter().enumerate() {
            let block = 10 + 4 * k;
            award_player_of_year(this, comp, today, nation_award(this, (block + 1) as u32), [-1, 0, 0x11, -1, -1, -1, -1]);
            award_player_of_year(this, comp, today, nation_award(this, (block + 2) as u32), [-1, 0, 2, -1, -1, -1, -1]);
            award_player_of_year(this, comp, today, nation_award(this, (block + 3) as u32), [-1, 1, 0x11, -1, -1, -1, -1]); // rx09_13: the state goalkeeper
        }
    }
    if awards_day_is(today, 0x10, 0xb) {
        covered!("rx09_13 brazilian national awards");
        for (comp, first) in [(KEY_CLUB_COMP_BRAZILIAN_NATIONAL_FIRST_DIVISION, 0u32), (KEY_CLUB_COMP_BRAZILIAN_NATIONAL_SECOND_DIVISION, 5)] {
            award_player_of_year(this, comp, today, nation_award(this, first + 1), [-1, 0, 0x11, -1, -1, -1, -1]); // rx09_13: the player of the year
            award_team_of_season(this, comp, nation_award(this, first + 4));
            award_player_of_year(this, comp, today, nation_award(this, first + 2), [-1, 0, 2, -1, -1, -1, -1]);
            award_player_of_year(this, comp, today, nation_award(this, first + 3), [0x15, 0, 0x11, -1, -1, -1, -1]); // rx09_13: young player up to 21
        }
    }
    let base: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute(FN_NATION_AWARDS_DAILY_UPDATE as usize);
    base(this, today);
}

/// Comparer for `brazil_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_brazil_awards_daily_update(this: u32, today: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_BRAZIL_AWARDS_DAILY_UPDATE as u32)(this, today)
}

/// `BrazilAwards::init_awards(file)` (0x43d340, thiscall, ret 4), through its hook.
pub(crate) const FN_BRAZIL_AWARDS_INIT: u32 = 0x43d340;

/// The Brazilian awards' class: the vtable 0x968824, Brazil (`KEY_NATION_BRAZIL`), nation id 5, type 1, no month
/// ratings.
pub(crate) const BRAZIL_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x968824, nation_key: Some(KEY_NATION_BRAZIL), nation_id: 5, kind: 1, month_ratings: None };

/// The twelve state championships, in award order (each block of four awards from 10 + 4k): the club competition and
/// the first of its four staff competitions (the best goalkeeper; the best player, the team of the week and the top
/// goalscorer follow 4 bytes apart). The keys from Goiás's top goalscorer on (0x9d0000) have no name in `keys.rs` yet.
pub(crate) const BRAZIL_STATES: [(u32, u32); 12] = [
    (KEY_CLUB_COMP_BRAZILIAN_BAHIA_STATE_CHAMPIONSHIP, KEY_STAFF_COMP_BRAZILIAN_BAHIA_BEST_GOALKEEPER),
    (KEY_CLUB_COMP_BRAZILIAN_CENTRAL_STATE_CHAMPIONSHIP, KEY_STAFF_COMP_BRAZILIAN_CENTRAL_BEST_GOALKEEPER),
    (KEY_CLUB_COMP_BRAZILIAN_GAUCHO_STATE_CHAMPIONSHIP, KEY_STAFF_COMP_BRAZILIAN_GAUCHO_BEST_GOALKEEPER),
    (KEY_CLUB_COMP_BRAZILIAN_GOIAS_STATE_CHAMPIONSHIP, KEY_STAFF_COMP_BRAZILIAN_GOIAS_BEST_GOALKEEPER),
    (KEY_CLUB_COMP_BRAZILIAN_MINAS_GERAIS_STATE_CHAMPIONSHI, 0x9d0004), // Minas Gerais best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_NORTH_STATE_CHAMPIONSHIP, 0x9d0014), // North best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_NORTHEAST_STATE_CHAMPIONSHIP, 0x9d0024), // Northeast best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_PARANA_STATE_CHAMPIONSHIP, 0x9d0034), // Paraná best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_PERNAMBUCO_STATE_CHAMPIONSHIP, 0x9d0044), // Pernambuco best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_RIO_DE_JANEIRO_STATE_CHAMPIONS, 0x9d0054), // Rio de Janeiro best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_SANTA_CATARINA_STATE_CHAMPIONS, 0x9d0064), // Santa Catarina best goalkeeper
    (KEY_CLUB_COMP_BRAZILIAN_SAO_PAULO_STATE_CHAMP, 0x9d0074), // São Paulo best goalkeeper
];

/// Builds the Brazilian awards (`nation_awards_build`, 58, the error box at line 0xa3), all with the nation id the object
/// carries, kind 0, no scope and for players (the managers too), team awards with mode 0:
/// - First Division (0 to 4): the team of the week (team award, reputations 2000/0, span 1), the player of the year
///   (6000/3500), the top goalscorer (7000/3000, option 1), the young player of the year (5000/2500) and the team of
///   the year (team award, 5000/2000, span 0);
/// - Second Division (5 to 9): the same with 1000/0, 3000/500, 3500/500, 2500/1000 and 2500/100;
/// - each state championship of `BRAZIL_STATES` (10 + 4k): the team of the week (500/0, span 1), the best player
///   (5000/1500), the top goalscorer (4500/1000, option 1) and the best goalkeeper (3000/0).
/// Original: `BrazilAwards::init_awards` (0x43d340, brazil_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn brazil_awards_init_awards(this: u32, file: u32) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: u32| read_u32(key);
    let team = |i: u32, key: u32, national: u32, world: u32, comp: u32, span: u32| AwardSpec::Team([n, i as u32, k(key), national, world, k(comp), span, 0, f, 1]);
    let year = |i: u32, key: u32, national: u32, world: u32, comp: u32, option: u32| AwardSpec::Year([n, i as u32, k(key), national, world, k(comp), 0, 0, option, f, 1]);
    let (first, second) = (KEY_CLUB_COMP_BRAZILIAN_NATIONAL_FIRST_DIVISION, KEY_CLUB_COMP_BRAZILIAN_NATIONAL_SECOND_DIVISION);
    let mut specs = vec![
        team(0, KEY_STAFF_COMP_BRAZILIAN_1ST_DIVISION_TEAM_OF_THE_WEEK, 2000, 0, first, 1),
        year(1, KEY_STAFF_COMP_BRAZILIAN_1ST_DIVISION_PLAYER_OF_THE_YEA, 6000, 3500, first, 0),
        year(2, KEY_STAFF_COMP_BRAZILIAN_1ST_DIVISION_TOP_GOALSCORER, 7000, 3000, first, 1),
        year(3, KEY_STAFF_COMP_BRAZILIAN_1ST_DIVISION_YOUNG_PLAYER_OF_T, 5000, 2500, first, 0),
        team(4, KEY_STAFF_COMP_BRAZILIAN_1ST_DIVISION_TEAM_OF_THE_YEAR, 5000, 2000, first, 0),
        team(5, KEY_STAFF_COMP_BRAZILIAN_2ND_DIVISION_TEAM_OF_THE_WEEK, 1000, 0, second, 1),
        year(6, KEY_STAFF_COMP_BRAZILIAN_2ND_DIVISION_PLAYER_OF_THE_YEA, 3000, 500, second, 0),
        year(7, KEY_STAFF_COMP_BRAZILIAN_2ND_DIVISION_TOP_GOALSCORER, 3500, 500, second, 1),
        year(8, KEY_STAFF_COMP_BRAZILIAN_2ND_DIVISION_YOUNG_PLAYER_OF_T, 2500, 1000, second, 0),
        team(9, KEY_STAFF_COMP_BRAZILIAN_2ND_DIVISION_TEAM_OF_THE_YEAR, 2500, 100, second, 0),
    ];
    for (s, &(comp, goalkeeper)) in BRAZIL_STATES.iter().enumerate() {
        let i = 10 + 4 * s;
        specs.push(team(i as u32, goalkeeper + 8, 500, 0, comp, 1));
        specs.push(year((i + 1) as u32, goalkeeper + 4, 5000, 1500, comp, 0)); // rx09_14: the state best player
        specs.push(year((i + 2) as u32, goalkeeper + 0xc, 4500, 1000, comp, 1));
        specs.push(year((i + 3) as u32, goalkeeper, 3000, 0, comp, 0));
    }
    covered!("rx09_14 brazilian awards built");
    nation_awards_build(this, &specs, BRAZIL_AWARDS_CPP, 0xa3);
}

/// Comparer for `brazil_awards_init_awards` (`compare_nation_awards_init`): only the original runs (it allocates the
/// awards); each award built for this nation in its slot.
pub(crate) unsafe extern "thiscall" fn compare_brazil_awards_init_awards(this: u32, file: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_BRAZIL_AWARDS_INIT_AWARDS as u32);
    compare_nation_awards_init(this, || o(this, file), "brazil_awards_init_awards");
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\brazil_awards.cpp" (the error box).
pub(crate) const BRAZIL_AWARDS_CPP: u32 = 0x98b0cc;

/// Builds the team of the week of a Brazilian team award: only for the teams of the week (`BRAZIL_TEAMS_OF_THE_WEEK`,
/// compared in that order), `build_team_of_the_week` with the award's competition.
/// Original: `BrazilAwards::update_team_of_the_week` (0x43f070, brazil_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn brazil_awards_update_team_of_the_week(this: u32, award: u32) {
    nation_awards_team_of_the_week_of(this, award, &BRAZIL_TEAMS_OF_THE_WEEK);
}

/// Comparer for `brazil_awards_update_team_of_the_week` (`compare_team_of_the_week_of`).
pub(crate) unsafe extern "thiscall" fn compare_brazil_awards_update_team_of_the_week(this: u32, award: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_BRAZIL_AWARDS_UPDATE_TEAM_OF_THE_WEEK as u32);
    compare_team_of_the_week_of(this, award, &BRAZIL_TEAMS_OF_THE_WEEK, || o(this, award), "brazil_awards_update_team_of_the_week");
}

/// The comparer of a nation's `update_team_of_the_week`: the original runs, and it must have built the team of the
/// week (`TEAM_OF_THE_WEEK_BUILDS` moved, counted by the comparer of the hooked builder) exactly when the copy would
/// (`award` is one of the table's `slots`).
pub(crate) unsafe fn compare_team_of_the_week_of(this: u32, award: u32, slots: &[u32], original: impl FnOnce(), what: &str) {
    let planned = slots.iter().any(|&k| nation_award(this, k) == award);
    let before = TEAM_OF_THE_WEEK_BUILDS.load(core::sync::atomic::Ordering::Relaxed);
    original();
    let built = TEAM_OF_THE_WEEK_BUILDS.load(core::sync::atomic::Ordering::Relaxed) != before;
    SCOREBOARD.record(built == planned, || format!("{}(award {:#x}): original built {}, rust planned {}", what, award, built, planned));
}

/// The Brazilian teams of the week: the First and Second Divisions (awards 0 and 5) and the twelve state
/// championships (10 + 4k).
pub(crate) const BRAZIL_TEAMS_OF_THE_WEEK: [u32; 14] = [0, 5, 10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54];
