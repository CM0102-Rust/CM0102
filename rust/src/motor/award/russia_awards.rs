use super::*;

/// Builds the Russian awards (`nation_awards_construct` with `RUSSIA_AWARDS`): the saved awards with a file, else
/// `RussiaAwards::init_awards(file)`. Returns this.
/// Original: `RussiaAwards::RussiaAwards` (0x7ec210, russia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn russia_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &RUSSIA_AWARDS, file, core::mem::transmute(FN_RUSSIA_AWARDS_INIT))
}

/// Builds the seven Russian awards (`nation_awards_build`, the error box at line 0x69): the Russian player of the year
/// (national and world reputations 4000/2000, no competition, kind 0); then, for the Premier Division and the First
/// Division, the team of the week and the team of the year (team awards, 0/0, span 0, formation mode 3) and the player
/// of the month (a month award from April to November of the current year, 4000/2000 and 1000/500).
/// Original: `RussiaAwards::init_awards` (0x7ec2a0, russia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn russia_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (prem, first) = (k(KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION), k(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION));
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 0, 3, f, 1]);
    let month = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Month([n, i, k(key), national, world, comp, 3, y, 0xa, y, f, 1]);
    let specs = [
        AwardSpec::Year([n, 0, k(KEY_STAFF_COMP_RUSSIAN_PLAYER_OF_THE_YEAR), 4000, 2000, u32::MAX, 0, 0, 0, f, 1]),
        team(1, KEY_STAFF_COMP_RUSSIAN_PREMIER_DIVISION_TEAM_OF_THE_WEE, prem),
        team(2, KEY_STAFF_COMP_RUSSIAN_PREMIER_DIVISION_TEAM_OF_THE_YEA, prem),
        month(3, KEY_STAFF_COMP_RUSSIAN_PREMIER_DIVISION_PLAYER_OF_THE_M, 4000, 2000, prem),
        team(4, KEY_STAFF_COMP_RUSSIAN_FIRST_DIVISION_TEAM_OF_THE_WEEK, first),
        team(5, KEY_STAFF_COMP_RUSSIAN_FIRST_DIVISION_TEAM_OF_THE_YEAR, first),
        month(6, KEY_STAFF_COMP_RUSSIAN_FIRST_DIVISION_PLAYER_OF_THE_MON, 1000, 500, first),
    ];
    covered!("sx04c_12 russian awards built");
    nation_awards_build(this, &specs, RUSSIA_AWARDS_CPP, 0x69);
}

/// The Russian awards' day: on 30 November (`awards_day_is`), the Russian player of the year from the year ratings'
/// top three (`award_top_three_from_ratings`: Russian players, mode 0x11) and the teams of the season of the Premier
/// Division and the First Division; then, every day, the base daily update (the month awards are never moved on).
/// Original: `RussiaAwards::daily_update` (0x7ec600, russia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn russia_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x1e, 0xa) {
        covered!("sx04c_12 russian awards day");
        award_top_three_from_ratings(this, today, nation_award(this, 0), [-1, -1, -1, read_i32(KEY_NATION_RUSSIA), -1, 0, 0x11]);
        award_team_of_season(this, KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION, nation_award(this, 2));
        award_team_of_season(this, KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION, nation_award(this, 5));
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_russia_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RUSSIA_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &RUSSIA_AWARDS, 7, "russia_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_russia_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_RUSSIA_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "russia_awards_init");
}

/// Comparer for `russia_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_russia_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_RUSSIA_AWARDS_DAILY_UPDATE)(this, today)
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\russia_awards.cpp" (the error box).
pub(crate) const RUSSIA_AWARDS_CPP: usize = 0xa7ad00;

/// `RussiaAwards::init_awards(file)` (0x7ec2a0, thiscall, ret 4), through its hook.
pub(crate) const FN_RUSSIA_AWARDS_INIT: usize = 0x7ec2a0;

/// The Russian awards' class: the vtable 0x96f32c, Russia (`KEY_NATION_RUSSIA`), nation id 0x1b, type 1, no month
/// ratings (so `RussiaAwards::on_month_change` never runs: defect of the original, the two players of the month are
/// never given).
pub(crate) const RUSSIA_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96f32c, nation_key: Some(KEY_NATION_RUSSIA), nation_id: 0x1b, kind: 1, month_ratings: None };

/// Builds the team of the week of a team award of Russia: only for the Premier and First Division teams of the week (awards 1 and 4) (`RUSSIA_TEAMS_OF_THE_WEEK`).
/// Original: `RussiaAwards::update_team_of_the_week` (0x7ec6a0, russia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn russia_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &RUSSIA_TEAMS_OF_THE_WEEK);
}

pub(crate) unsafe extern "thiscall" fn compare_russia_awards_team_of_the_week(this: usize, award: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_RUSSIA_AWARDS_TEAM_OF_THE_WEEK);
    compare_team_of_the_week_of(this, award, &RUSSIA_TEAMS_OF_THE_WEEK, || o(this, award), "russia_awards_team_of_the_week");
}

/// The team awards of Russia: the Premier and First Division teams of the week (awards 1 and 4).
pub(crate) const RUSSIA_TEAMS_OF_THE_WEEK: [usize; 2] = [1, 4];

/// The Russian month: except when the month ratings cover June (month 5), the player of the month of the Premier
/// Division (award 3) and of the First Division (award 6), each the best of the month ratings in its division with no
/// age limit (`award_month_best_player`). Never runs in the game: the Russian awards have no month ratings, so the base
/// daily update never calls it (defect of the original).
/// Original: `RussiaAwards::on_month_change` (0x7ec6c0, russia_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn russia_awards_on_month_change(this: usize) {
    if read_u8(read_usize(this + nation_awards_fields::MONTH_RATINGS) + month_ratings_fields::MONTH) == 5 {
        return;
    }
    covered!("sx04c_13 russian players of the month");
    award_month_best_player(this, nation_award(this, 3), KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION, -1);
    award_month_best_player(this, nation_award(this, 6), KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION, -1);
}

/// Comparer for `russia_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_russia_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUSSIA_AWARDS_ON_MONTH_CHANGE)(this)
}
