// ---------- sx04c_5: the Northern Irish awards: the object, its thirteen awards and the season's end (award/northern_ireland_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\northern_ireland_awards.cpp" (the error boxes).
const NORTHERN_IRELAND_AWARDS_CPP: usize = 0xa697b4;
/// `NorthernIrelandAwards::init_awards(file)` (0x792ec0, thiscall, ret 4), through its hook.
const FN_NORTHERN_IRELAND_AWARDS_INIT: usize = 0x792ec0;

/// The Northern Irish awards' class: the vtable 0x96df88, Northern Ireland (`KEY_NATION_NORTHERN_IRELAND`), nation id
/// 0x19, type 1, with month ratings (the error box at line 0x52 when they cannot be built).
const NORTHERN_IRELAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96df88, nation_key: Some(KEY_NATION_NORTHERN_IRELAND),
    nation_id: 0x19, kind: 1, month_ratings: Some((NORTHERN_IRELAND_AWARDS_CPP, 0x52)) };

/// Northern Ireland's two divisions: the competition key and the first slot of the division's block (team of the
/// week, player, young player, top goalscorer, manager of the year, manager of the month).
const NORTHERN_IRELAND_DIVISIONS: [(usize, usize); 2] = [(KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION, 1), (KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION, 7)];

/// Builds the Northern Irish awards (`nation_awards_construct` with `NORTHERN_IRELAND_AWARDS`): the saved awards with a
/// file, else the month ratings and `NorthernIrelandAwards::init_awards(file)`. Returns this.
/// Original: `NorthernIrelandAwards::NorthernIrelandAwards` (0x792d80, northern_ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn northern_ireland_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &NORTHERN_IRELAND_AWARDS, file, core::mem::transmute(FN_NORTHERN_IRELAND_AWARDS_INIT))
}

/// Builds the thirteen Northern Irish awards (`nation_awards_build`, the error box at line 0x7a), kind 1, no scope: the
/// Northern Irish player of the year (national and world reputations 3000/1500, no competition); then, of the Premier
/// Division, the team of the week (team award, 1000/500, span 1), the player (1500/500), the young player (500/250),
/// the top goalscorer (500/250, option 1), the manager of the year (2500/1200, not for players) and the manager of the
/// month (a month award from August of the current year to April of the next, 2000/1000); and of the First Division
/// the same (500/250, 500/200, 500/250, 500/250, 1000/500, 500/300).
/// Original: `NorthernIrelandAwards::init_awards` (0x792ec0, northern_ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn northern_ireland_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (prem, first) = (k(KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION), k(KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, players]);
    let team = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Team([n, i, k(key), national, world, comp, 1, 0, f, 1]);
    let month = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Month([n, i, k(key), national, world, comp, 7, y, 3, y + 1, f, 0]);
    let specs = [
        year(0, KEY_STAFF_COMP_N_IRISH_PLAYER_OF_THE_YEAR, 3000, 1500, u32::MAX, 0, 1),
        team(1, KEY_STAFF_COMP_N_IRISH_PREMIER_DIVISION_TEAM_OF_THE_WEE, 1000, 500, prem),
        year(2, KEY_STAFF_COMP_N_IRISH_PREMIER_DIVISION_PLAYER_OF_THE_Y, 1500, 500, prem, 0, 1),
        year(3, KEY_STAFF_COMP_N_IRISH_PREMIER_DIVISION_YOUNG_PLAYER_OF, 500, 250, prem, 0, 1),
        year(4, KEY_STAFF_COMP_N_IRISH_PREMIER_DIVISION_TOP_GOALSCORER, 500, 250, prem, 1, 1),
        year(5, KEY_STAFF_COMP_N_IRISH_PREMIER_DIVISION_MANAGER_OF_THE_9CFF14, 2500, 1200, prem, 0, 0),
        month(6, KEY_STAFF_COMP_N_IRISH_PREMIER_DIVISION_MANAGER_OF_THE_9CFF18, 2000, 1000, prem),
        team(7, KEY_STAFF_COMP_N_IRISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, 500, 250, first),
        year(8, KEY_STAFF_COMP_N_IRISH_FIRST_DIVISION_PLAYER_OF_THE_YEA, 500, 200, first, 0, 1),
        year(9, KEY_STAFF_COMP_N_IRISH_FIRST_DIVISION_YOUNG_PLAYER_OF_T, 500, 250, first, 0, 1),
        year(10, KEY_STAFF_COMP_N_IRISH_FIRST_DIVISION_TOP_GOALSCORER, 500, 250, first, 1, 1),
        year(11, KEY_STAFF_COMP_N_IRISH_FIRST_DIVISION_MANAGER_OF_THE_YE, 1000, 500, first, 0, 0),
        month(12, KEY_STAFF_COMP_N_IRISH_FIRST_DIVISION_MANAGER_OF_THE_MO, 500, 300, first),
    ];
    covered!("sx04c_5 northern irish awards built");
    nation_awards_build(this, &specs, NORTHERN_IRELAND_AWARDS_CPP, 0x7a);
}

/// The Northern Irish awards' day: on 20 May (`awards_day_is`), the Northern Irish player of the year from the award
/// manager's world ratings (`award_player_of_year_from_world_ratings`, Northern Irish players, mode 0); then, for each
/// division, the player (statistic 0x11), the top goalscorer (2) and the young player (up to 21) of the year from its
/// stats and its manager of the year. Every day, on the nation's season end day (`is_season_end_day`), the two managers
/// of the month move on (`month_award_start_new_season` with today's year); then the base daily update.
/// Original: `NorthernIrelandAwards::daily_update` (0x793460, northern_ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn northern_ireland_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x14, 4) {
        covered!("sx04c_5 northern irish awards day");
        let ni = read_i32(KEY_NATION_NORTHERN_IRELAND);
        award_player_of_year_from_world_ratings(this, today, nation_award(this, 0), [ni, -1, -1, -1, -1, 0, -1]);
        for &(key, first) in &NORTHERN_IRELAND_DIVISIONS {
            for (k, age, stat) in [(1, -1, 0x11), (3, -1, 2), (2, 0x15, 0x11)] {
                award_player_of_year(this, key, today, nation_award(this, first + k), [age, 0, stat, -1, -1, -1, -1]);
            }
            award_manager_of_year(this, today, nation_award(this, first + 4), key);
        }
    }
    if is_season_end_day(read_usize(this + nation_awards_fields::NATION), today) {
        covered!("sx04c_5 month awards move on");
        for &(_, first) in &NORTHERN_IRELAND_DIVISIONS {
            month_award_start_new_season(nation_award(this, first + 5), read_u16(today + cm_date::YEAR));
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_northern_ireland_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NORTHERN_IRELAND_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &NORTHERN_IRELAND_AWARDS, 13, "northern_ireland_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_northern_ireland_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_NORTHERN_IRELAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "northern_ireland_awards_init");
}

/// Comparer for `northern_ireland_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_northern_ireland_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_NORTHERN_IRELAND_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- sx04c_6: the Northern Irish managers of the month (award/northern_ireland_awards.cpp) ----------

/// The Northern Irish month: the manager of the month (`award_month_manager`) of the Premier Division (award 6) and of
/// the First Division (award 12).
/// Original: `NorthernIrelandAwards::on_month_change` (0x793630, northern_ireland_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn northern_ireland_awards_on_month_change(this: usize) {
    covered!("sx04c_6 northern irish managers of the month");
    award_month_manager(nation_award(this, 6), KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION);
    award_month_manager(nation_award(this, 12), KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION);
}

/// Comparer for `northern_ireland_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_northern_ireland_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NORTHERN_IRELAND_AWARDS_ON_MONTH_CHANGE)(this)
}

// ---------- sbE_6: the Irish First Division's staff records, fate news text and club progress (ire_first.cpp) ----------

/// The Irish First Division and its play-off against the Premier Division (the Premier club in its own table).
pub(crate) const IRISH_FIRST_PLAY_OFF: PlayOffDivision = PlayOffDivision {
    own_key: KEY_CLUB_COMP_IRISH_FIRST_DIVISION,
    upper_key: KEY_CLUB_COMP_IRISH_PREMIER_DIVISION,
    upper_stage: None,
    winner: 1,
    qualified: (0, 0xa0, 0x28),
};

/// Rule: the Irish First Division's staff records: in the season the title, promotion, the play-off place and
/// relegation; in the play-off against the Premier Division the First Division club that wins goes up (promotion
/// record) and the Premier club that loses goes down (relegation record), the table statuses telling who stays where.
///
/// `play_off_update_staff_records` (cx13_6) with `IRISH_FIRST_PLAY_OFF`: the season's play-off place with 0, 0xa0,
/// 0x28, the play-off winner's status 1, the Premier club looked up in the Premier Division's own table. The last three
/// arguments are not read.
/// Original: `IreFirst::update_staff_records_for_status` (0x636020, ire_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn ire_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    covered!("sbE_6 irish staff records");
    play_off_update_staff_records(this, club, status, stage, &IRISH_FIRST_PLAY_OFF)
}

/// Comparer for `ire_first_update_staff_records_for_status` (`compare_play_off_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_ire_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_IRE_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_play_off_staff_records("ire_first_update_staff_records_for_status", this, club, status, stage, &IRISH_FIRST_PLAY_OFF, || o(this, club, status, stage, a4, a5, a6))
}

/// Rule: the fate news text of an Irish First Division club. With a news item the common text first, and then, without
/// returning, the play-off text: outcome 1 in the play-off (stage 0), "{club} avoid relegation" for a Premier club,
/// "{club} win promotion" for a First Division one; otherwise "{club} relegated" for a Premier club, and the common text
/// (again, when there was a news item) for the others.
///
/// With a news item (`news`): Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, a7 = 0, the rest as they
/// came). A Premier club is told by a7 (its division id) against `KEY_CLUB_COMP_IRISH_PREMIER_DIVISION`; the texts
/// 0x987594, 0x989c18 and 0x989d78 by `play_off_club_text` (cx13_6: the buffer, the Text and the club's link).
/// Original: `IreFirst::build_fate_news_text` (0x636210, ire_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn ire_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
    }
    let premier = a7 == read_u32(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION);
    if outcome as u8 == 1 && stage as u8 == 0 {
        covered!("sbE_6 irish play-off text");
        return play_off_club_text(club_id, if premier { 0x987594 } else { 0x989c18 }, text); // sbE_6: avoid relegation / win promotion
    }
    if premier {
        return play_off_club_text(club_id, 0x989d78, text); // "relegated"
    }
    exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
}

/// Comparer for `ire_first_build_fate_news_text`: without a news item, on the play-off texts, side by side with
/// `compare_text_writer`; on the paths through the common text only the original (it writes the news object and the
/// Text, which takes its text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_ire_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_IRE_FIRST_BUILD_FATE_NEWS_TEXT);
    let play_off = outcome as u8 == 1 && stage as u8 == 0;
    if news == 0 && text != 0 && (play_off || a7 == read_u32(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION)) {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| ire_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("ire_first_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

/// The Irish play-off progress code of a Premier Division club: 1 becomes 10 and 2 becomes 12; any other as it is.
pub(crate) fn irish_play_off_code(v: u8) -> u8 {
    match v {
        1 => 0xa,
        2 => 0xc, // sbE_6: the Premier club that loses the play-off
        _ => v,
    }
}

/// Rule: the progress codes of an Irish First Division club. In the season (stage 0xff) a best of 3 becomes 2 and a
/// worst of 3 becomes 4. In the play-off (stage 0) a Premier Division club's codes go into the Premier Division's own
/// entry with 1 → 10 and 2 → 12; a First Division club's are doubled. Any other stage, as they came.
///
/// The club's entry in the league's Comp_Stats (`exe::comp_stats_find_club_entry`, not checked for null; for a Premier
/// club in the play-off, the entry in the Comp_Stats of `KEY_CLUB_COMP_IRISH_PREMIER_DIVISION`, the club's division read
/// without a null check); the bytes `comp_stats_club::BEST_POSITION`, `::CURRENT_POSITION` and `::WORST_POSITION`.
/// Original: `IreFirst::set_club_progress` (0x636390, ire_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ire_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let club = Club(club);
    let mut e = CompStatsClub(exe::comp_stats_find_club_entry(League(this).comp_stats(), club));
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            covered!("sbE_6 irish season progress");
            if b == 3 {
                b = 2;
            }
            if w == 3 {
                w = 4;
            }
        }
        0 => {
            covered!("sbE_6 irish play-off progress");
            if read_u32(club.division().addr()) == read_u32(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION) {
                e = CompStatsClub(exe::comp_stats_find_club_entry(League(comp_by_global(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION)).comp_stats(), club));
                b = irish_play_off_code(b);
                w = irish_play_off_code(w);
                c = irish_play_off_code(c);
            } else {
                b = b.wrapping_shl(1);
                w = w.wrapping_shl(1);
                c = c.wrapping_shl(1);
            }
        }
        _ => {}
    }
    e.set_best_position(b);
    e.set_current_position(c);
    e.set_worst_position(w);
}

/// Comparer for `ire_first_set_club_progress`: side by side on the three codes of the entry written (the Premier
/// Division's for one of its clubs in the play-off; only the original without an entry).
pub(crate) unsafe extern "thiscall" fn compare_ire_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_IRE_FIRST_SET_CLUB_PROGRESS);
    let c = Club(club);
    let premier = stage as u8 == 0 && c.division().addr() != 0 && read_u32(c.division().addr()) == read_u32(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION);
    let stats = if premier { League(comp_by_global(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION)).comp_stats() } else { League(this).comp_stats() };
    let e = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if e == 0 || League(this).comp_stats() == 0 || c.division().addr() == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e + comp_stats_club::CURRENT_POSITION, 3)], || o(this, club, stage, current, best, worst), || ire_first_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("ire_first_set_club_progress({:#x}, {:#x}, stage {}, {} {} {}) original={:x?} rust={:x?}", this, club, stage as u8 as i8, current as u8, best as u8, worst as u8, mo, mr));
}

// ---------- rx11_9: the Irish awards: the object, its eighteen awards and the awards day (award/ireland_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\ireland_awards.cpp" (the error boxes).
const IRELAND_AWARDS_CPP: usize = 0x9ea0f4;
/// `IrelandAwards::init_awards(file)` (0x63b790, thiscall, ret 4), through its hook.
const FN_IRELAND_AWARDS_INIT: usize = 0x63b790;

/// The Irish awards' class: the vtable 0x96c17c, the Republic of Ireland (`KEY_NATION_REPUBLIC_OF_IRELAND`), nation id
/// 0xc, type 1, with month ratings (the error box at line 0x57 when they cannot be built).
const IRELAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96c17c, nation_key: Some(KEY_NATION_REPUBLIC_OF_IRELAND), nation_id: 0xc, kind: 1,
    month_ratings: Some((IRELAND_AWARDS_CPP, 0x57)) };

/// Ireland's two divisions: the competition key and the first slot of the division's block (team of the week, player,
/// young player, top goalscorer (boot), team of the year, manager of the year, manager of the month).
const IRELAND_DIVISIONS: [(usize, usize); 2] = [(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION, 4), (KEY_CLUB_COMP_IRISH_FIRST_DIVISION, 11)];

/// rule: the Irish awards object is built for the Republic of Ireland with month ratings; from a saved game of version
/// 0x3e028 or later it loads them, otherwise it creates its awards
///
/// `nation_awards_construct_from_version` with `IRELAND_AWARDS` and `IrelandAwards::init_awards`. Returns this.
/// Original: `IrelandAwards::IrelandAwards` (0x63b640, ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ireland_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct_from_version(this, &IRELAND_AWARDS, file, core::mem::transmute(FN_IRELAND_AWARDS_INIT))
}

/// rule: Ireland has eighteen awards: the Irish player, young player and personality of the year and the player of the
/// month (September to April); then for each division the team of the week, the player, the young player, the boot
/// (golden for the Premier, bronze for the First), the team of the year, the manager of the year and the manager of the
/// month
///
/// The count +8 = 0x12, the table (`nation_awards_build`; the error box at line 0x7f), kind 1, no scope: the player
/// (3000/1500), the young player (1500/750) and the personality (0/0) of the year, no competition; the player of the
/// month (a month award from September (8) of the current year to April (3) of the next, 3000/1500, for players); then
/// per division from slot 4 + 7k the team of the week (team award, span 1), the player, young player and boot (option 1)
/// of the year, the team of the year, the manager of the year (not for players) and the manager of the month
/// (September to April, not for players), by the reputations of `IRELAND_DIVISION_REPUTATIONS`.
/// Original: `IrelandAwards::init_awards` (0x63b790, ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ireland_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let year = |i: u32, key: usize, rep: (u32, u32), comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), rep.0, rep.1, comp, 1, 0, option, f, players]);
    let team = |i: u32, key: usize, rep: (u32, u32), comp: u32| AwardSpec::Team([n, i, k(key), rep.0, rep.1, comp, 1, 0, f, 1]);
    let month = |i: u32, key: usize, rep: (u32, u32), comp: u32, players: u32| AwardSpec::Month([n, i, k(key), rep.0, rep.1, comp, 8, y, 3, y + 1, f, players]);
    let mut specs = vec![
        year(0, KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_YEAR, (3000, 1500), u32::MAX, 0, 1),
        year(1, KEY_STAFF_COMP_IRISH_YOUNG_PLAYER_OF_THE_YEAR, (1500, 750), u32::MAX, 0, 1),
        year(2, KEY_STAFF_COMP_IRISH_PERSONALITY_OF_THE_YEAR, (0, 0), u32::MAX, 0, 1),
        month(3, KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_MONTH, (3000, 1500), u32::MAX, 1), // rx11_9: September to April
    ];
    for (d, (keys, r)) in IRELAND_DIVISION_REPUTATIONS.iter().enumerate() {
        let comp = k(IRELAND_DIVISIONS[d].0);
        let i = IRELAND_DIVISIONS[d].1 as u32;
        specs.push(team(i, keys[0], r[0], comp));
        specs.push(year(i + 1, keys[1], r[1], comp, 0, 1));
        specs.push(year(i + 2, keys[2], r[2], comp, 0, 1));
        specs.push(year(i + 3, keys[3], r[3], comp, 1, 1));
        specs.push(team(i + 4, keys[4], r[4], comp));
        specs.push(year(i + 5, keys[5], r[5], comp, 0, 0));
        specs.push(month(i + 6, keys[6], r[6], comp, 0));
    }
    covered!("rx11_9 irish awards built");
    nation_awards_build(this, &specs, IRELAND_AWARDS_CPP, 0x7f);
}

/// The Irish divisions' award blocks for `ireland_awards_init`, Premier then First: the seven staff competition keys
/// and their (national, world) reputations.
pub(crate) const IRELAND_DIVISION_REPUTATIONS: [([usize; 7], [(u32, u32); 7]); 2] = [
    ([KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_PLAYER_OF_THE_YEA,
        KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_YOUNG_PLAYER_OF_T, KEY_STAFF_COMP_IRISH_LEAGUE_GOLDEN_BOOT,
        KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_TEAM_OF_THE_YEAR, KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_MANAGER_OF_THE_YE,
        KEY_STAFF_COMP_IRISH_PREMIER_DIVISION_MANAGER_OF_THE_MO],
        [(1000, 500), (1500, 750), (500, 250), (500, 250), (1500, 750), (2500, 1200), (2000, 1000)]),
    ([KEY_STAFF_COMP_IRISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_PLAYER_OF_THE_YEAR,
        KEY_STAFF_COMP_IRISH_FIRST_DIVISION_YOUNG_PLAYER_OF_THE, KEY_STAFF_COMP_IRISH_LEAGUE_BRONZE_BOOT,
        KEY_STAFF_COMP_IRISH_FIRST_DIVISION_TEAM_OF_THE_YEAR, KEY_STAFF_COMP_IRISH_FIRST_DIVISION_MANAGER_OF_THE_YEAR,
        KEY_STAFF_COMP_IRISH_FIRST_DIVISION_MANAGER_OF_THE_MONT],
        [(500, 250), (750, 400), (300, 150), (500, 250), (500, 250), (1000, 500), (1000, 500)]),
];

/// rule: on 1 May the Irish player, young player (up to 23) and personality of the year come from the world year
/// ratings and, in each division, the player, the young player (up to 23) and the boot from the stats, the team of the
/// season and the manager of the year; on the nation's season end day the three month awards move on to the next
/// season; then, every day, the base daily update
///
/// 1 May (`awards_day_is`(today, 1, 4)): `award_player_of_year_from_world_ratings` for awards 0, 1 and 2 with the filters
/// [Ireland, −1, −1, −1, −1, 0, −1], [Ireland, −1, −1, −1, −1, 0, 0x17] and [−1, −1, −1, Ireland, −1, 5, −1] (Ireland =
/// [`KEY_NATION_REPUBLIC_OF_IRELAND`]); per division (`award_player_of_year`) the player ([−1, 0, 0x11]), the young
/// player ([0x17, 0, 0x11]) and the boot ([−1, 0, 2]), then `award_team_of_season` and `award_manager_of_year`. The
/// season end day of the nation (`is_season_end_day`): `month_award_start_new_season` for awards 3, 10 and 17 with
/// today's year. Last `nation_awards_base_daily_update`.
/// Original: `IrelandAwards::daily_update` (0x63bf10, ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ireland_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 1, 4) { // rx11_9: 1 May
        covered!("rx11_9 irish awards day");
        let ie = read_i32(KEY_NATION_REPUBLIC_OF_IRELAND);
        for (k, filters) in [(0, [ie, -1, -1, -1, -1, 0, -1]), (1, [ie, -1, -1, -1, -1, 0, 0x17]), (2, [-1, -1, -1, ie, -1, 5, -1])] {
            award_player_of_year_from_world_ratings(this, today, nation_award(this, k), filters);
        }
        for &(key, first) in &IRELAND_DIVISIONS {
            for (j, filters) in [(1, [-1, 0, 0x11, -1, -1, -1, -1]), (2, [0x17, 0, 0x11, -1, -1, -1, -1]), (3, [-1, 0, 2, -1, -1, -1, -1])] {
                award_player_of_year(this, key, today, nation_award(this, first + j), filters); // rx11_9: player, young player, boot
            }
            award_team_of_season(this, key, nation_award(this, first + 4));
            award_manager_of_year(this, today, nation_award(this, first + 5), key);
        }
    }
    if is_season_end_day(read_usize(this + nation_awards_fields::NATION), today) {
        covered!("rx11_9 irish month awards move on");
        for k in [3, 10, 17] {
            month_award_start_new_season(nation_award(this, k), read_u16(today + cm_date::YEAR));
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_ireland_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_IRELAND_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &IRELAND_AWARDS, 0x12, "ireland_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_ireland_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_IRELAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "ireland_awards_init");
}

/// Comparer for `ireland_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_ireland_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_IRELAND_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx11_10: the Irish awards' month change and team of the week (award/ireland_awards.cpp) ----------

/// rule: at each month change Ireland gives the player of the month from the month ratings and the manager of the month
/// of the Premier and First Divisions
///
/// `IrelandAwards::on_month_change()` (virtual +0xc, from `NationAwards::daily_update` when the month changes): the
/// player of the month (award 3, `award_month_player` with no age limit), then the managers of the month of the Premier
/// (award 10) and First Division (award 17) (`award_month_manager`).
/// Original: `IrelandAwards::on_month_change` (0x63c160, ireland_awards.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ireland_awards_on_month_change(this: usize) {
    covered!("rx11_10 irish month awards");
    award_month_player(this, nation_award(this, 3), -1);
    award_month_manager(nation_award(this, 10), KEY_CLUB_COMP_IRISH_PREMIER_DIVISION); // rx11_10: the Premier's manager of the month
    award_month_manager(nation_award(this, 17), KEY_CLUB_COMP_IRISH_FIRST_DIVISION);
}

/// rule: the team of the week is built for the team of the week award of the Irish Premier or First Division
///
/// `IrelandAwards::update_team_of_the_week(award)` (virtual +0x10): when `award` is award 4 or 11 of the table,
/// `build_team_of_the_week` (`nation_awards_team_of_the_week_of`).
/// Original: `IrelandAwards::update_team_of_the_week` (0x63c1f0, ireland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ireland_awards_update_team_of_the_week(this: usize, award: usize) {
    covered!("rx11_10 irish team of the week");
    nation_awards_team_of_the_week_of(this, award, &[4, 11]); // rx11_10: the two divisions' team awards
}

/// Comparers: the month awards and the team of the week are given once; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_ireland_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_IRELAND_AWARDS_ON_MONTH_CHANGE)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_ireland_awards_update_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_IRELAND_AWARDS_UPDATE_TEAM_OF_THE_WEEK)(this, award)
}
