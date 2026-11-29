// ---------- sx04c_1: the Italian awards: the object, its 25 or 40 awards and the season's end (award/italy_awards.cpp); the helpers the sx04c nations share ----------

/// The award manager's second year ratings table (+0x10 of `G_AWARD_MANAGER`, the `YEAR_RATINGS` the manager builds
/// with the day of 20 June 2001; the international awards call it the world ratings) [inference]; the first one (+0xc)
/// is `AWARD_MANAGER_YEAR_RATINGS`.
pub(crate) const AWARD_MANAGER_WORLD_RATINGS: usize = 0x10;

/// The player of the year of `award` from the award manager's world ratings (`AWARD_MANAGER_WORLD_RATINGS`,
/// `NationAwards::award_player_of_year_from_ratings`) with the seven filters as the nation passes them.
pub(crate) unsafe fn award_player_of_year_from_world_ratings(this: usize, today: usize, award: usize, filters: [i32; 7]) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_PLAYER_OF_YEAR_FROM_RATINGS);
    let [a, b, c, d, e, g, h] = filters;
    f(this, today, award, read_usize(read_usize(G_AWARD_MANAGER) + AWARD_MANAGER_WORLD_RATINGS), a, b, c, d, e, g, h)
}

/// The file an award added in a later version of the save is loaded from: `file` when the save's data version
/// (`G_GAME_DATA_VERSION`, absolute value as the original takes it: `cdq; xor; sub`) reaches `version`, else none (the
/// award is created fresh).
pub(crate) unsafe fn awards_file_from_version(file: usize, version: i32) -> usize {
    if read_i32(G_GAME_DATA_VERSION).wrapping_abs() >= version {
        file
    } else {
        0
    }
}

/// The player of the month of a league from the nation's month ratings, as Russia and Scotland give it inline: the best
/// of the ratings in `comp_key`'s competition with the age limit (−1 none, `exe::month_ratings_find_best_player`) takes
/// `award` with his club's id (0 without a club) and the month and year the ratings cover
/// (`month_ratings_fields::MONTH`, `YEAR`); nobody, nothing.
pub(crate) unsafe fn award_month_best_player(this: usize, award: usize, comp_key: usize, age: i32) {
    let best = exe::month_ratings_find_best_player(read_usize(this + nation_awards_fields::MONTH_RATINGS), read_i32(comp_key), age as u32);
    if best == 0 {
        return;
    }
    let id = read_i32(best);
    let club = staff_at(id as isize).club_job();
    let club_id = if club.is_null() { 0 } else { read_i32(club.addr()) };
    let ratings = read_usize(this + nation_awards_fields::MONTH_RATINGS);
    // the high bytes of the month and year arguments are the registers' (set_winner keeps the low byte and word)
    exe::month_award_set_winner(award, id, club_id, read_u8(ratings + month_ratings_fields::MONTH) as u32, read_u16(ratings + month_ratings_fields::YEAR) as u32);
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\italy_awards.cpp" (the error box).
const ITALY_AWARDS_CPP: usize = 0x9ea96c;
/// `ItalyAwards::init_awards(file)` (0x65fec0, thiscall, ret 4), through its hook.
const FN_ITALY_AWARDS_INIT: usize = 0x65fec0;
/// The data version from which the Italian top goalscorer awards are in the save.
const ITALY_TOP_GOALSCORERS_SAVED: i32 = 0x3e007;

/// The Italian awards' class: the vtable 0x96c958, Italy (`KEY_NATION_ITALY`), nation id 0xd, type 1, no month ratings.
const ITALY_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96c958, nation_key: Some(KEY_NATION_ITALY), nation_id: 0xd, kind: 1, month_ratings: None };

/// Italy's divisions in award order: the competition key and the first slot of the division's block (Serie A: team
/// of the week, team of the year, manager, player, young player, top goalscorer, defender, goalkeeper, Italian player,
/// foreign player of the year; the others: team of the week, team of the year, manager, player, top goalscorer).
const ITALY_DIVISIONS: [(usize, usize); 7] = [(KEY_CLUB_COMP_ITALIAN_SERIE_A, 0), (KEY_CLUB_COMP_ITALIAN_SERIE_B, 10),
    (KEY_CLUB_COMP_ITALIAN_SERIE_C1_A, 15), (KEY_CLUB_COMP_ITALIAN_SERIE_C1_B, 20), (KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, 25),
    (KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, 30), (KEY_CLUB_COMP_ITALIAN_SERIE_C2_C, 35)];

/// Builds the Italian awards (`nation_awards_construct` with `ITALY_AWARDS`): the saved awards with a file, else
/// `ItalyAwards::init_awards(file)`. Returns this.
/// Original: `ItalyAwards::ItalyAwards` (0x65fe30, italy_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn italy_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &ITALY_AWARDS, file, core::mem::transmute(FN_ITALY_AWARDS_INIT))
}

/// Builds the Italian awards (`nation_awards_build`, the error box at line 0x9b): 40 with the lower divisions
/// (`awards_lower_divisions`: the three Serie C2 groups), else 25. Serie A: the team of the week (team award,
/// reputations 0/0), the team of the year (6500/2500), the manager (7000/2500, not for players), the player
/// (8500/5000), the young player (7500/4000), the top goalscorer (8000/5000, option 1), the defender, the goalkeeper,
/// the Italian player and the foreign player of the year (7500/5000 each). Serie B, C1 A and C1 B: the team of the
/// week (0/0), the team of the year (3500/1750, 1500/750, 1500/750), the manager (5000/1500, 3000/1000, 3000/1000), the
/// player (6000/2000, 4500/1500, 4500/1500) and the top goalscorer (5500/2000, 2000/1000, 2000/1000). Each C2 group: the
/// team of the week (0/0), the team of the year (500/250), the manager (3000/1000), the player (4500/1500) and the top
/// goalscorer (1000/500). All of their division, kind 1, no scope; team awards span 1, mode 0. The top goalscorers are
/// loaded from the file only when the save's data version reaches 0x3e007 (`awards_file_from_version`), else created.
/// Original: `ItalyAwards::init_awards` (0x65fec0, italy_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn italy_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let fg = awards_file_from_version(file, ITALY_TOP_GOALSCORERS_SAVED) as u32;
    let k = |key: usize| read_u32(key);
    let team = |i: u32, key: usize, national: u32, world: u32, comp: usize| AwardSpec::Team([n, i, k(key), national, world, k(comp), 1, 0, f, 1]);
    let year = |i: u32, key: usize, national: u32, world: u32, comp: usize, players: u32| AwardSpec::Year([n, i, k(key), national, world, k(comp), 1, 0, 0, f, players]);
    let scorer = |i: u32, key: usize, national: u32, world: u32, comp: usize| AwardSpec::Year([n, i, k(key), national, world, k(comp), 1, 0, 1, fg, 1]);
    let (a, b) = (KEY_CLUB_COMP_ITALIAN_SERIE_A, KEY_CLUB_COMP_ITALIAN_SERIE_B);
    let (c1a, c1b) = (KEY_CLUB_COMP_ITALIAN_SERIE_C1_A, KEY_CLUB_COMP_ITALIAN_SERIE_C1_B);
    let (c2a, c2b, c2c) = (KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C);
    let specs = [
        team(0, KEY_STAFF_COMP_ITALIAN_SERIE_A_TEAM_OF_THE_WEEK, 0, 0, a),
        team(1, KEY_STAFF_COMP_ITALIAN_SERIE_A_TEAM_OF_THE_YEAR, 6500, 2500, a),
        year(2, KEY_STAFF_COMP_ITALIAN_SERIE_A_MANAGER_OF_THE_YEAR, 7000, 2500, a, 0),
        year(3, KEY_STAFF_COMP_ITALIAN_SERIE_A_PLAYER_OF_THE_YEAR, 8500, 5000, a, 1),
        year(4, KEY_STAFF_COMP_ITALIAN_SERIE_A_YOUNG_PLAYER_OF_THE_YEAR, 7500, 4000, a, 1),
        scorer(5, KEY_STAFF_COMP_ITALIAN_SERIE_A_TOP_GOALSCORER, 8000, 5000, a),
        year(6, KEY_STAFF_COMP_ITALIAN_SERIE_A_DEFENDER_OF_THE_YEAR, 7500, 5000, a, 1),
        year(7, KEY_STAFF_COMP_ITALIAN_SERIE_A_GOALKEEPER_OF_THE_YEAR, 7500, 5000, a, 1),
        year(8, KEY_STAFF_COMP_ITALIAN_SERIE_A_ITALIAN_PLAYER_OF_THE_YE, 7500, 5000, a, 1),
        year(9, KEY_STAFF_COMP_ITALIAN_SERIE_A_FOREIGN_PLAYER_OF_THE_YE, 7500, 5000, a, 1),
        team(10, KEY_STAFF_COMP_ITALIAN_SERIE_B_TEAM_OF_THE_WEEK, 0, 0, b),
        team(11, KEY_STAFF_COMP_ITALIAN_SERIE_B_TEAM_OF_THE_YEAR, 3500, 1750, b),
        year(12, KEY_STAFF_COMP_ITALIAN_SERIE_B_MANAGER_OF_THE_YEAR, 5000, 1500, b, 0),
        year(13, KEY_STAFF_COMP_ITALIAN_SERIE_B_PLAYER_OF_THE_YEAR, 6000, 2000, b, 1),
        scorer(14, KEY_STAFF_COMP_ITALIAN_SERIE_B_TOP_GOALSCORER, 5500, 2000, b),
        team(15, KEY_STAFF_COMP_ITALIAN_SERIE_C1_A_TEAM_OF_THE_WEEK, 0, 0, c1a),
        team(16, KEY_STAFF_COMP_ITALIAN_SERIE_C1_A_TEAM_OF_THE_YEAR, 1500, 750, c1a),
        year(17, KEY_STAFF_COMP_ITALIAN_SERIE_C1_A_MANAGER_OF_THE_YEAR, 3000, 1000, c1a, 0),
        year(18, KEY_STAFF_COMP_ITALIAN_SERIE_C1_A_PLAYER_OF_THE_YEAR, 4500, 1500, c1a, 1),
        scorer(19, KEY_STAFF_COMP_ITALIAN_SERIE_C1_A_TOP_GOALSCORER, 2000, 1000, c1a),
        team(20, KEY_STAFF_COMP_ITALIAN_SERIE_C1_B_TEAM_OF_THE_WEEK, 0, 0, c1b),
        team(21, KEY_STAFF_COMP_ITALIAN_SERIE_C1_B_TEAM_OF_THE_YEAR, 1500, 750, c1b),
        year(22, KEY_STAFF_COMP_ITALIAN_SERIE_C1_B_MANAGER_OF_THE_YEAR, 3000, 1000, c1b, 0),
        year(23, KEY_STAFF_COMP_ITALIAN_SERIE_C1_B_PLAYER_OF_THE_YEAR, 4500, 1500, c1b, 1),
        scorer(24, KEY_STAFF_COMP_ITALIAN_SERIE_C1_B_TOP_GOALSCORER, 2000, 1000, c1b),
        team(25, KEY_STAFF_COMP_ITALIAN_SERIE_C2_A_TEAM_OF_THE_WEEK, 0, 0, c2a),
        team(26, KEY_STAFF_COMP_ITALIAN_SERIE_C2_A_TEAM_OF_THE_YEAR, 500, 250, c2a),
        year(27, KEY_STAFF_COMP_ITALIAN_SERIE_C2_A_MANAGER_OF_THE_YEAR, 3000, 1000, c2a, 0),
        year(28, KEY_STAFF_COMP_ITALIAN_SERIE_C2_A_PLAYER_OF_THE_YEAR, 4500, 1500, c2a, 1),
        scorer(29, KEY_STAFF_COMP_ITALIAN_SERIE_C2_A_TOP_GOALSCORER, 1000, 500, c2a),
        team(30, KEY_STAFF_COMP_ITALIAN_SERIE_C2_B_TEAM_OF_THE_WEEK, 0, 0, c2b),
        team(31, KEY_STAFF_COMP_ITALIAN_SERIE_C2_B_TEAM_OF_THE_YEAR, 500, 250, c2b),
        year(32, KEY_STAFF_COMP_ITALIAN_SERIE_C2_B_MANAGER_OF_THE_YEAR, 3000, 1000, c2b, 0),
        year(33, KEY_STAFF_COMP_ITALIAN_SERIE_C2_B_PLAYER_OF_THE_YEAR, 4500, 1500, c2b, 1),
        scorer(34, KEY_STAFF_COMP_ITALIAN_SERIE_C2_B_TOP_GOALSCORER, 1000, 500, c2b),
        team(35, KEY_STAFF_COMP_ITALIAN_SERIE_C2_C_TEAM_OF_THE_WEEK, 0, 0, c2c),
        team(36, KEY_STAFF_COMP_ITALIAN_SERIE_C2_C_TEAM_OF_THE_YEAR, 500, 250, c2c),
        year(37, KEY_STAFF_COMP_ITALIAN_SERIE_C2_C_MANAGER_OF_THE_YEAR, 3000, 1000, c2c, 0),
        year(38, KEY_STAFF_COMP_ITALIAN_SERIE_C2_C_PLAYER_OF_THE_YEAR, 4500, 1500, c2c, 1),
        scorer(39, KEY_STAFF_COMP_ITALIAN_SERIE_C2_C_TOP_GOALSCORER, 1000, 500, c2c),
    ];
    let count = if awards_lower_divisions(this) { 40 } else { 25 };
    covered!("sx04c_1 italian awards built");
    nation_awards_build(this, &specs[..count], ITALY_AWARDS_CPP, 0x9b);
}

/// The Italian awards' day: on 6 June (`awards_day_is`), the manager of the year of each division (the C2 groups only
/// with the lower divisions); then, from Serie A's stats (`award_player_of_year`): the player (statistic 0x11), the
/// young player (up to 23), the defender (positions 6), the goalkeeper (positions 1), the top goalscorer (statistic
/// 2), the Italian player (statistic 2, Italian nationality) and the foreign player (statistic 2, Italy excluded) of
/// the year; the player (0x11) and the top goalscorer (2) of every other division (the C2 groups with the lower
/// divisions); and the team of the season of each division (the same). Every day, the base daily update.
/// Original: `ItalyAwards::daily_update` (0x660ec0, italy_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn italy_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 6, 5) {
        covered!("sx04c_1 italian awards day");
        let divisions = if awards_lower_divisions(this) { 7 } else { 4 };
        for &(key, first) in &ITALY_DIVISIONS[..divisions] {
            award_manager_of_year(this, today, nation_award(this, first + 2), key);
        }
        let a = KEY_CLUB_COMP_ITALIAN_SERIE_A;
        let italy = read_i32(KEY_NATION_ITALY);
        for (k, filters) in [(3, [-1, 0, 0x11, -1, -1, -1, -1]), (4, [0x17, 0, 0x11, -1, -1, -1, -1]), (6, [-1, 6, 0x11, -1, -1, -1, -1]),
            (7, [-1, 1, 0x11, -1, -1, -1, -1]), (5, [-1, 0, 2, -1, -1, -1, -1]), (8, [-1, 0, 2, italy, -1, -1, -1]),
            (9, [-1, 0, 2, -1, -1, italy, -1])] {
            award_player_of_year(this, a, today, nation_award(this, k), filters);
        }
        for &(key, first) in &ITALY_DIVISIONS[1..4] {
            award_player_of_year(this, key, today, nation_award(this, first + 3), [-1, 0, 0x11, -1, -1, -1, -1]);
            award_player_of_year(this, key, today, nation_award(this, first + 4), [-1, 0, 2, -1, -1, -1, -1]);
        }
        if awards_lower_divisions(this) {
            for &(key, first) in &ITALY_DIVISIONS[4..] {
                award_player_of_year(this, key, today, nation_award(this, first + 3), [-1, 0, 0x11, -1, -1, -1, -1]);
                award_player_of_year(this, key, today, nation_award(this, first + 4), [-1, 0, 2, -1, -1, -1, -1]);
            }
        }
        let divisions = if awards_lower_divisions(this) { 7 } else { 4 };
        for &(key, first) in &ITALY_DIVISIONS[..divisions] {
            award_team_of_season(this, key, nation_award(this, first + 1));
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_italy_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_ITALY_AWARDS_CONSTRUCT)(this, file);
    let count = if awards_lower_divisions(this) { 40 } else { 25 };
    compare_nation_awards_built(r, this, file, &ITALY_AWARDS, count, "italy_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_italy_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ITALY_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "italy_awards_init");
}

/// Comparer for `italy_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_italy_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ITALY_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- sx04c_16: the Spanish awards: the object, its eight awards and the season's end (award/spain_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\spain_awards.cpp" (the error box).
const SPAIN_AWARDS_CPP: usize = 0xa82a90;
/// `SpainAwards::init_awards(file)` (0x858f30, thiscall, ret 4), through its hook.
const FN_SPAIN_AWARDS_INIT: usize = 0x858f30;

/// The Spanish awards' class: the vtable 0x96fdd8, Spain (`KEY_NATION_SPAIN`), nation id 0x12, type 1, no month ratings.
const SPAIN_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96fdd8, nation_key: Some(KEY_NATION_SPAIN), nation_id: 0x12, kind: 1, month_ratings: None };

/// Builds the Spanish awards (`nation_awards_construct` with `SPAIN_AWARDS`): the saved awards with a file, else
/// `SpainAwards::init_awards(file)`. Returns this.
/// Original: `SpainAwards::SpainAwards` (0x858ea0, spain_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spain_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &SPAIN_AWARDS, file, core::mem::transmute(FN_SPAIN_AWARDS_INIT))
}

/// Builds the eight Spanish awards (`nation_awards_build`, the error box at line 0x66), kind 1, no scope: the Spanish
/// manager (national and world reputations 6000/2500, not for players) and player of the year (8000/4500), no
/// competition; then the First Division team of the week (team award, 0/0, span 1), top goalscorer (8000/5500, option
/// 1) and goalkeeper of the year (6000/3000), and the Second Division's (0/0, 4000/2700, 3000/1500).
/// Original: `SpainAwards::init_awards` (0x858f30, spain_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spain_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION), k(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, players]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 0, f, 1]);
    let specs = [
        year(0, KEY_STAFF_COMP_SPANISH_MANAGER_OF_THE_YEAR, 6000, 2500, u32::MAX, 0, 0),
        year(1, KEY_STAFF_COMP_SPANISH_PLAYER_OF_THE_YEAR, 8000, 4500, u32::MAX, 0, 1),
        team(2, KEY_STAFF_COMP_SPANISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, d1),
        year(3, KEY_STAFF_COMP_SPANISH_FIRST_DIVISION_TOP_GOALSCORER, 8000, 5500, d1, 1, 1),
        year(4, KEY_STAFF_COMP_SPANISH_FIRST_DIVISION_GOALKEEPER_OF_THE, 6000, 3000, d1, 0, 1),
        team(5, KEY_STAFF_COMP_SPANISH_SECOND_DIVISION_TEAM_OF_THE_WEEK, d2),
        year(6, KEY_STAFF_COMP_SPANISH_SECOND_DIVISION_TOP_GOALSCORER, 4000, 2700, d2, 1, 1),
        year(7, KEY_STAFF_COMP_SPANISH_SECOND_DIVISION_GOALKEEPER_OF_TH, 3000, 1500, d2, 0, 1),
    ];
    covered!("sx04c_16 spanish awards built");
    nation_awards_build(this, &specs, SPAIN_AWARDS_CPP, 0x66);
}

/// The Spanish awards' day: on 16 June (`awards_day_is`), the manager of the year (from the First Division); then from
/// the stats (`award_player_of_year`) the top goalscorers (statistic 2) of the First and Second Divisions, their
/// goalkeepers of the year (positions 1, statistic 0x12) and the player of the year (First Division, statistic 0x11);
/// then, every day, the base daily update.
/// Original: `SpainAwards::daily_update` (0x8592c0, spain_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spain_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x10, 5) {
        covered!("sx04c_16 spanish awards day");
        let (d1, d2) = (KEY_CLUB_COMP_SPANISH_FIRST_DIVISION, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION);
        award_manager_of_year(this, today, nation_award(this, 0), d1);
        for (key, k, positions, stat) in [(d1, 3, 0, 2), (d2, 6, 0, 2), (d1, 4, 1, 0x12), (d2, 7, 1, 0x12), (d1, 1, 0, 0x11)] {
            award_player_of_year(this, key, today, nation_award(this, k), [-1, positions, stat, -1, -1, -1, -1]);
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_spain_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_SPAIN_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &SPAIN_AWARDS, 8, "spain_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_spain_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SPAIN_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "spain_awards_init");
}

/// Comparer for `spain_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_spain_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SPAIN_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx11_7: the French awards: the object, its 21 awards and the awards days (award/france_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\france_awards.cpp" (the error box).
const FRANCE_AWARDS_CPP: usize = 0x9cccbc;
/// `FranceAwards::init_awards(file)` (0x5c0a20, thiscall, ret 4), through its hook.
const FN_FRANCE_AWARDS_INIT: usize = 0x5c0a20;

/// The French awards' class: the vtable 0x96ae34, France (`KEY_NATION_FRANCE`), nation id 9, type 1, no month ratings.
const FRANCE_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96ae34, nation_key: Some(KEY_NATION_FRANCE), nation_id: 9, kind: 1, month_ratings: None };

/// `NationAwards::NationAwards` (0x768290, thiscall, ret 0), `NationAwards::load(file)` (0x76a280, thiscall, ret 4:
/// nonzero when read) and `MONTH_RATINGS::MONTH_RATINGS(file)` (0x767af0, thiscall, ret 4; 0xf bytes), for the
/// constructors that check the save's version (the shared `nation_awards_construct` loads from any save).
const FN_NATION_AWARDS_NEW: usize = 0x768290;
const FN_NATION_AWARDS_LOAD: usize = 0x76a280;
const FN_MONTH_RATINGS_NEW: usize = 0x767af0;

/// The save data version from which a nation's saved awards are read (0x3e028); older saves build them again.
pub(crate) const AWARDS_SAVED_FROM_VERSION: i32 = 0x3e028;

/// The constructor of the nations whose awards entered the save later (France, Ireland): as `nation_awards_construct`,
/// but the saved awards are read only from a save of version `AWARDS_SAVED_FROM_VERSION` or later
/// (`G_GAME_DATA_VERSION`, absolute value: `cdq; xor; sub`); from an older one (or when the read fails) the month
/// ratings (when the class has them) and `init(this, file)` with the file all the same.
pub(crate) unsafe fn nation_awards_construct_from_version(this: usize, class: &NationAwardsClass, file: usize, init: unsafe extern "thiscall" fn(usize, usize)) -> usize {
    use nation_awards_fields as na;
    let base: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(FN_NATION_AWARDS_NEW);
    base(this);
    write_usize(this, class.vtable);
    let nation = class.nation_key.map_or(0, |key| read_usize(G_NATION_TABLE) + read_u32(key) as usize * nation::SIZE);
    write_usize(this + na::NATION, nation);
    write_u32(this + na::NATION_ID, class.nation_id);
    write_u8(this + na::TYPE, class.kind);
    if file != 0 && read_i32(G_GAME_DATA_VERSION).wrapping_abs() >= AWARDS_SAVED_FROM_VERSION {
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_NATION_AWARDS_LOAD);
        if load(this, file) != 0 {
            return this;
        }
    }
    if let Some((cpp, line)) = class.month_ratings {
        let p = exe::crt_operator_new(0xf);
        let ratings = if p != 0 {
            let f: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(FN_MONTH_RATINGS_NEW);
            f(p, 0)
        } else {
            0
        };
        write_usize(this + na::MONTH_RATINGS, ratings);
        if ratings == 0 {
            show_error_at(cpp, line);
            return this;
        }
    }
    covered!("rx11_7 nation awards created by version");
    init(this, file);
    this
}

/// rule: the French awards object is built for France; from a saved game of version 0x3e028 or later it loads them,
/// otherwise it creates its awards
///
/// `nation_awards_construct_from_version` with `FRANCE_AWARDS` and `FranceAwards::init_awards`. Returns this.
/// Original: `FranceAwards::FranceAwards` (0x5c0980, france_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct_from_version(this, &FRANCE_AWARDS, file, core::mem::transmute(FN_FRANCE_AWARDS_INIT))
}

/// rule: France has 21 awards: the French manager of the year and five players of the year (player, foreign player,
/// under 23, most popular and most unpopular); then for each division (First, Second, National) the team of the week,
/// the team of the year, the players' player of the year, the player of the year and the goalkeeper of the year
///
/// The count +8 = 0x15, the table (`nation_awards_build`; the error box at line 0x74), no scope: the manager of the
/// year (6000/2500, kind 1, not for players), the player (7000/4500), the foreign player (6500/3500), the under 23
/// player (5000/2000, kind 1), the most popular (5000/1500) and the most unpopular (0/0) players of the year (the four
/// others kind 0), no competition; then per division from slot 6 + 5k: the team of the week and the team of the year
/// (team awards, 0/0, span 1) and three year awards of kind 1 by the reputations of `FRANCE_DIVISION_AWARDS`.
/// Original: `FranceAwards::init_awards` (0x5c0a20, france_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, kind: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, kind, 0, 0, f, players]);
    let mut specs = vec![
        year(0, KEY_STAFF_COMP_FRENCH_MANAGER_OF_THE_YEAR, 6000, 2500, u32::MAX, 1, 0),
        year(1, KEY_STAFF_COMP_FRENCH_PLAYER_OF_THE_YEAR, 7000, 4500, u32::MAX, 0, 1),
        year(2, KEY_STAFF_COMP_FRENCH_FOREIGN_PLAYER_OF_THE_YEAR, 6500, 3500, u32::MAX, 0, 1),
        year(3, KEY_STAFF_COMP_FRENCH_UNDER_23_PLAYER_OF_THE_YEAR, 5000, 2000, u32::MAX, 1, 1),
        year(4, KEY_STAFF_COMP_FRENCH_MOST_POPULAR_PLAYER_OF_THE_YEAR, 5000, 1500, u32::MAX, 0, 1),
        year(5, KEY_STAFF_COMP_FRENCH_MOST_UNPOPULAR_PLAYER_OF_THE_YEAR, 0, 0, u32::MAX, 0, 1),
    ];
    for (d, (comp_key, keys, reps)) in FRANCE_DIVISION_AWARDS.iter().enumerate() {
        let comp = k(*comp_key);
        let i = 6 + 5 * d as u32;
        specs.push(AwardSpec::Team([n, i, k(keys[0]), 0, 0, comp, 1, 0, f, 1]));
        specs.push(AwardSpec::Team([n, i + 1, k(keys[1]), 0, 0, comp, 1, 0, f, 1]));
        for j in 0..3 {
            specs.push(year(i + 2 + j as u32, keys[2 + j], reps[j].0, reps[j].1, comp, 1, 1)); // rx11_7: the division's year awards
        }
    }
    covered!("rx11_7 french awards built");
    nation_awards_build(this, &specs, FRANCE_AWARDS_CPP, 0x74);
}

/// The French divisions' award blocks for `france_awards_init`: the club competition key; the team of the week, the
/// team of the year, the players' player, the player and the goalkeeper of the year; the three year awards'
/// (national, world) reputations.
pub(crate) const FRANCE_DIVISION_AWARDS: [(usize, [usize; 5], [(u32, u32); 3]); 3] = [
    (KEY_CLUB_COMP_FRENCH_FIRST_DIVISION, [KEY_STAFF_COMP_FRENCH_FIRST_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_FRENCH_FIRST_DIVISION_TEAM_OF_THE_YEAR,
        KEY_STAFF_COMP_FRENCH_PLAYERS_FIRST_DIVISION_PLAYER_OF, KEY_STAFF_COMP_FRENCH_FIRST_DIVISION_PLAYER_OF_THE_YEAR,
        KEY_STAFF_COMP_FRENCH_FIRST_DIVISION_GOALKEEPER_OF_THE], [(6000, 2000), (6000, 2500), (5500, 1500)]),
    (KEY_CLUB_COMP_FRENCH_SECOND_DIVISION, [KEY_STAFF_COMP_FRENCH_SECOND_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_FRENCH_SECOND_DIVISION_TEAM_OF_THE_YEAR,
        KEY_STAFF_COMP_FRENCH_PLAYERS_SECOND_DIVISION_PLAYER_OF, KEY_STAFF_COMP_FRENCH_SECOND_DIVISION_PLAYER_OF_THE_YEA,
        KEY_STAFF_COMP_FRENCH_SECOND_DIVISION_GOALKEEPER_OF_THE], [(4500, 1000), (4500, 1500), (4000, 500)]),
    (KEY_CLUB_COMP_FRENCH_NATIONAL, [KEY_STAFF_COMP_FRENCH_NATIONAL_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_FRENCH_NATIONAL_TEAM_OF_THE_YEAR,
        KEY_STAFF_COMP_FRENCH_PLAYERS_NATIONAL_PLAYER_OF_THE_YE, KEY_STAFF_COMP_FRENCH_NATIONAL_PLAYER_OF_THE_YEAR,
        KEY_STAFF_COMP_FRENCH_NATIONAL_GOALKEEPER_OF_THE_YEAR], [(4500, 1000), (1500, 700), (1000, 500)]),
];

/// rule: on 20 December the French player, foreign player, most popular and most unpopular player of the year are
/// given from the award manager's year ratings; on 6 June the manager of the year and the under 23 player (from the
/// First Division) and, for each division, the players' player, the goalkeeper and the player of the year from the
/// stats and the team of the season; then, every day, the base daily update
///
/// 20 December (`awards_day_is`(today, 0x14, 0xb)): `award_player_of_year_from_ratings` (the award manager's year
/// ratings) for awards 1, 2, 4 and 5 with the filters [France, −1, −1, −1, −1, 0, −1], [−1, France, France, −1, −1, 0,
/// −1], [−1, France, −1, −1, −1, 3, −1] and [−1, France, −1, −1, −1, 4, −1] (France = [`KEY_NATION_FRANCE`]). 6 June
/// (`awards_day_is`(today, 6, 5)): `award_manager_of_year`(award 0, the First Division) and the under 23 player
/// (award 3, the First Division, age 0x17, statistic 0x11); per division (`award_player_of_year`) the players' player
/// (statistic 0x11), the goalkeeper (position flags 1, statistic 0x11) and the player of the year (flags 0x7e,
/// statistic 2), in that order, then `award_team_of_season` (the team of the year). Last
/// `nation_awards_base_daily_update`.
/// Original: `FranceAwards::daily_update` (0x5c1260, france_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x14, 0xb) { // rx11_7: 20 December
        covered!("rx11_7 french december awards");
        let fr = read_i32(KEY_NATION_FRANCE);
        for (k, filters) in [(1, [fr, -1, -1, -1, -1, 0, -1]), (2, [-1, fr, fr, -1, -1, 0, -1]), (4, [-1, fr, -1, -1, -1, 3, -1]), (5, [-1, fr, -1, -1, -1, 4, -1])] {
            award_player_of_year_from_ratings(this, today, nation_award(this, k), filters);
        }
    }
    if awards_day_is(today, 6, 5) {
        covered!("rx11_7 french june awards");
        award_manager_of_year(this, today, nation_award(this, 0), KEY_CLUB_COMP_FRENCH_FIRST_DIVISION);
        let under_23 = [0x17, 0, 0x11, -1, -1, -1, -1]; // rx11_7: the under 23 player from the First Division
        award_player_of_year(this, KEY_CLUB_COMP_FRENCH_FIRST_DIVISION, today, nation_award(this, 3), under_23);
        for (d, (comp_key, _, _)) in FRANCE_DIVISION_AWARDS.iter().enumerate() {
            let first = 6 + 5 * d;
            award_player_of_year(this, *comp_key, today, nation_award(this, first + 2), [-1, 0, 0x11, -1, -1, -1, -1]);
            award_player_of_year(this, *comp_key, today, nation_award(this, first + 4), [-1, 1, 0x11, -1, -1, -1, -1]);
            award_player_of_year(this, *comp_key, today, nation_award(this, first + 3), [-1, 0x7e, 2, -1, -1, -1, -1]);
            award_team_of_season(this, *comp_key, nation_award(this, first + 1));
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_france_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_FRANCE_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &FRANCE_AWARDS, 0x15, "france_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_france_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "france_awards_init");
}

/// Comparer for `france_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_france_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx11_8: the French awards' team of the week (award/france_awards.cpp) ----------

/// rule: the team of the week is built for the team of the week award of the French First Division, Second Division
/// or National
///
/// `FranceAwards::update_team_of_the_week(award)` (virtual +0x10): when `award` is award 6, 11 or 16 of the table,
/// `build_team_of_the_week` with the award's competition (`nation_awards_team_of_the_week_of`).
/// Original: `FranceAwards::update_team_of_the_week` (0x5c1540, france_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_awards_update_team_of_the_week(this: usize, award: usize) {
    covered!("rx11_8 french team of the week");
    nation_awards_team_of_the_week_of(this, award, &[6, 11, 16]); // rx11_8: the three divisions' team awards
}

/// Comparer for `france_awards_update_team_of_the_week`: the team of the week is chosen once; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_france_awards_update_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_AWARDS_UPDATE_TEAM_OF_THE_WEEK)(this, award)
}

// ---------- rx12_5: the Australian awards: the object, its nine awards and the season's end (award/australia_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\australia_awards.cpp" (the error boxes).
const AUSTRALIA_AWARDS_CPP: usize = 0x987cc0;
/// `AustraliaAwards::init_awards(file)` (0x412680, thiscall, ret 4), through its hook.
const FN_AUSTRALIA_AWARDS_INIT: usize = 0x412680;

/// The Australian awards' class: the vtable 0x96781c, Australia (`KEY_NATION_AUSTRALIA`), nation id 0x18, type 1, with
/// month ratings (the error box at line 0x4c when they cannot be built).
const AUSTRALIA_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96781c, nation_key: Some(KEY_NATION_AUSTRALIA), nation_id: 0x18, kind: 1,
    month_ratings: Some((AUSTRALIA_AWARDS_CPP, 0x4c)) };

/// Builds the Australian awards (`nation_awards_construct` with `AUSTRALIA_AWARDS`): the saved awards with a file, else
/// the month ratings and `AustraliaAwards::init_awards(file)`. Returns this.
/// Original: `AustraliaAwards::AustraliaAwards` (0x412540, australia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn australia_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &AUSTRALIA_AWARDS, file, core::mem::transmute(FN_AUSTRALIA_AWARDS_INIT))
}

/// Builds the nine Australian awards (`nation_awards_build`, the error box at line 0x74), all of the National Soccer
/// League: the team of the week (team award, national and world reputations 1000/500, span 1, mode 0); the manager
/// (1500/700, not for players), the player (1000/500) and the young player of the month (800/400), month awards from
/// October of the current year to May of the next; the player (2000/1000), under 21 player, goalkeeper and top
/// goalscorer (option 1) of the year (1500/750) and the manager of the year (1500/750, not for players), kind 1, no
/// scope.
/// Original: `AustraliaAwards::init_awards` (0x412680, australia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn australia_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let nsl = k(KEY_CLUB_COMP_AUSTRALIAN_NATIONAL_SOCCER_LEAGUE);
    let year = |i: u32, key: usize, national: u32, world: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, nsl, 1, 0, option, f, players]);
    let month = |i: u32, key: usize, national: u32, world: u32, players: u32| AwardSpec::Month([n, i, k(key), national, world, nsl, 9, y, 4, y + 1, f, players]);
    let specs = [
        AwardSpec::Team([n, 0, k(KEY_STAFF_COMP_AUSTRALIAN_NSL_TEAM_OF_THE_WEEK), 1000, 500, nsl, 1, 0, f, 1]),
        month(1, KEY_STAFF_COMP_AUSTRALIAN_MANAGER_OF_THE_MONTH, 1500, 700, 0),
        month(2, KEY_STAFF_COMP_AUSTRALIAN_PLAYER_OF_THE_MONTH, 1000, 500, 1),
        month(3, KEY_STAFF_COMP_AUSTRALIAN_NSL_YOUNG_PLAYER_OF_THE_MONTH, 800, 400, 1),
        year(4, KEY_STAFF_COMP_AUSTRALIAN_PLAYER_OF_THE_YEAR, 2000, 1000, 0, 1), // rx12_5: the player of the year
        year(5, KEY_STAFF_COMP_AUSTRALIAN_NSL_U21_PLAYER_OF_THE_YEAR, 1500, 750, 0, 1),
        year(6, KEY_STAFF_COMP_AUSTRALIAN_GOALKEEPER_OF_THE_YEAR, 1500, 750, 0, 1),
        year(7, KEY_STAFF_COMP_AUSTRALIAN_TOP_GOALSCORER, 1500, 750, 1, 1),
        year(8, KEY_STAFF_COMP_AUSTRALIAN_MANAGER_OF_THE_YEAR, 1500, 750, 0, 0),
    ];
    covered!("rx12_5 australian awards built");
    nation_awards_build(this, &specs, AUSTRALIA_AWARDS_CPP, 0x74);
}

/// The Australian awards' day: on 20 June (`awards_day_is`, month index 5), from the National Soccer League's season
/// statistics (`award_player_of_year`): the player (any position, statistic 0x11), the under 21 player (up to 21), the
/// goalkeeper (positions 1) and the top goalscorer (positions −1, statistic 2) of the year, then the manager of the
/// year. Every day, on the nation's season end day (`is_season_end_day`), the three month awards move on (today's
/// year); then the base daily update.
/// Original: `AustraliaAwards::daily_update` (0x412ac0, australia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn australia_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x14, 5) { // rx12_5: 20 June
        covered!("rx12_5 australian awards day");
        let nsl = KEY_CLUB_COMP_AUSTRALIAN_NATIONAL_SOCCER_LEAGUE;
        award_player_of_year(this, nsl, today, nation_award(this, 4), [-1, 0, 0x11, -1, -1, -1, -1]);
        award_player_of_year(this, nsl, today, nation_award(this, 5), [0x15, 0, 0x11, -1, -1, -1, -1]); // rx12_5: the under 21 player
        award_player_of_year(this, nsl, today, nation_award(this, 6), [-1, 1, 0x11, -1, -1, -1, -1]); // rx12_5: the goalkeeper
        award_player_of_year(this, nsl, today, nation_award(this, 7), [-1, -1, 2, -1, -1, -1, -1]);
        award_manager_of_year(this, today, nation_award(this, 8), nsl);
    }
    if is_season_end_day(read_usize(this + nation_awards_fields::NATION), today) {
        covered!("rx12_5 month awards move on");
        let year = read_u16(today + cm_date::YEAR);
        for k in [1, 2, 3] {
            month_award_start_new_season(nation_award(this, k), year);
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_australia_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_AUSTRALIA_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &AUSTRALIA_AWARDS, 9, "australia_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_australia_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AUSTRALIA_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "australia_awards_init");
}

/// Comparer for `australia_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_australia_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AUSTRALIA_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_6: the Australian month awards (award/australia_awards.cpp) ----------

/// The Australian month: the National Soccer League manager of the month (award 1, `award_month_manager`), then the
/// player of the month (award 2, no age limit) and the young player of the month (award 3, up to 21) from the nation's
/// month ratings (`award_month_player`).
/// Original: `AustraliaAwards::on_month_change` (0x412c20, australia_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn australia_awards_on_month_change(this: usize) {
    covered!("rx12_6 australian month awards");
    award_month_manager(nation_award(this, 1), KEY_CLUB_COMP_AUSTRALIAN_NATIONAL_SOCCER_LEAGUE); // rx12_6: the manager of the month
    award_month_player(this, nation_award(this, 2), -1);
    award_month_player(this, nation_award(this, 3), 0x15); // rx12_6: the young player, up to 21
}

/// Comparer for `australia_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_australia_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_AUSTRALIA_AWARDS_ON_MONTH_CHANGE)(this)
}
