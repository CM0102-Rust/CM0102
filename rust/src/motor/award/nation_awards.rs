use super::*;

/// Closes a nation's month on its last day: when tomorrow (`today` + 1 day) falls in another month or year than the
/// one the nation's month ratings cover, it runs the nation's month awards (the virtual `on_month_change`, slot +0xc:
/// player, young player and manager of the month) and then empties the month ratings for tomorrow's month and year
/// (`MONTH_RATINGS::reset`, the ratings pointer read again after the awards). A nation without month ratings does
/// nothing. The base of every nation's `daily_update`, called at its end with the day being played.
/// Original: `NationAwards::daily_update` (0x768310, nation_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn nation_awards_daily_update(this: u32, today: u32) {
    let Some((month, year)) = nation_awards_new_month(this, today) else {
        return;
    };
    covered!("sx04_1 month change");
    let on_month_change: unsafe extern "thiscall" fn(u32) = core::mem::transmute((read_usize(read_usize(this) + nation_awards_obj::ON_MONTH_CHANGE_SLOT)) as usize);
    on_month_change(this); // sx04_1: the month awards
    let reset: unsafe extern "thiscall" fn(u32, u32, u32) = core::mem::transmute(FN_MONTH_RATINGS_RESET as usize);
    reset(read_usize(this + nation_awards_obj::MONTH_RATINGS), month, year); // sx04_1: the new month's ratings
}

/// Comparer for `nation_awards_daily_update`.
///
/// The month awards and the reset cannot run twice: only the original runs. The copy's decision is worked out first
/// (pure: tomorrow's date and the ratings' month); then, on a month change, the ratings must be empty and cover
/// tomorrow's month and year; otherwise their month and year must be unchanged.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_daily_update(this: u32, today: u32) {
    let plan = nation_awards_new_month(this, today);
    let ratings = read_usize(this + nation_awards_obj::MONTH_RATINGS);
    let before = if ratings != 0 { (read_u8(ratings + month_ratings_fields::MONTH), read_i16(ratings + month_ratings_fields::YEAR)) } else { (0, 0) };
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_NATION_AWARDS_DAILY_UPDATE as u32)(this, today);
    let ratings = read_usize(this + nation_awards_obj::MONTH_RATINGS);
    if ratings == 0 {
        SCOREBOARD.record(plan.is_none(), || format!("nation_awards_daily_update(today {:#x}): no month ratings, rust planned {:?}", read_u32(today), plan));
        return;
    }
    let after = (read_u8(ratings + month_ratings_fields::MONTH), read_i16(ratings + month_ratings_fields::YEAR));
    let ok = match plan {
        Some((m, y)) => after == (m as u8, y as u16 as i16) && read_u32(ratings + 4) == 0,
        None => after == before,
    };
    SCOREBOARD.record(ok, || format!("nation_awards_daily_update(today {:#x}): month/year before {:?} after {:?}, rust planned {:?}", read_u32(today), before, after, plan));
}

/// Gives a yearly player award from a competition's season statistics: the three best of the competition's player
/// table for the award's statistic (`comp_stats_get_sorted_player_table`, at most 100) who are players, play one of the
/// `positions` (16 bits; 0 = any), have started (appearances − substitute appearances) at least the share of the
/// league's games ((club count − 1) × legs) and meet the filters (−1 = none): `nation` the person's nation,
/// `club_nation` his club's nation, `not_nation` not the person's nation, `home_nation` both. The share starts at 0.66
/// (0.1 for the statistics 2, 4 and 5) and drops by 0.1 a pass while it stays above 0, the chosen kept. With an `age`
/// (not 0xff), those older are counted and the younger only qualify after three were counted (a count never reset).
/// With all three: the record (the year of `today`, each winner's names, staff id, the statistic for award 2 or 0, the
/// club) goes to `YEAR_AWARD::record_winners`. A missing competition or a cup: the nation_awards.cpp 737 box.
/// Original: `nation_awards_award_player_of_year` (0x768cf0, nation_awards.cpp, thiscall, ret 0x28).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_player_of_year(_this: u32, comp_index: u32, today: u32, award: u32, age: u32,
    positions: u32, stat: u32, nation: i32, club_nation: i32, not_nation: i32, home_nation: i32) {
    nation_awards_award_player_of_year_with(comp_index, today, award, age, positions, stat, nation, club_nation, not_nation, home_nation,
        &mut |award, record| record_year_award(award, record));
}

/// Gives a league's yearly manager award: the league's clubs (its virtual +0xa0) go to
/// `Staff_Records::get_manager_of_year_candidates`, which sorts them by their manager's points and keeps those whose
/// manager qualifies; with exactly three, their managers (names, staff id, club id; the score left unwritten) go with
/// the year of `today` to `YEAR_AWARD::record_winners`. The club list is freed. Not a league: the nation_awards.cpp
/// 468 box (no competition) or 475 box (not a league). Defect of the original: the record's score dwords are never
/// written, so the history keeps 12 bytes of stack garbage per award.
/// Original: `nation_awards_award_manager_of_year` (0x768940, nation_awards.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_manager_of_year(_this: u32, today: u32, award: u32, comp_index: u32) {
    nation_awards_award_manager_of_year_with(today, award, comp_index, &mut |award, record| record_year_award(award, record));
}

/// Picks a league's team of the season: the award's substitutes (+0x253) become those its club competition names (3
/// without one) and the selection is cleared; then, for shares of the league's games from 0.66 down by 0.1 while above
/// 0 (the games per club, or (club count − 1) × legs when not worked out), each player of the league's rating table
/// (statistic 0x11) who started more games than that share is offered to the award with his average rating (rating
/// sum / appearances), until the award reports the team full. The table is freed, the season dates set for the
/// current year and the team recorded (`TEAM_AWARD::record_winners`: history, reputations). A missing competition or a
/// cup: the nation_awards.cpp 1624 box. No rated player: nothing (the selection is kept).
/// Original: `NationAwards::award_team_of_season` (0x7698f0, nation_awards.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_team_of_season(_this: u32, comp_index: u32, award: u32) {
    nation_awards_award_team_of_season_with(comp_index, award, &mut |award| record_team_award(award));
}

/// Comparer for `nation_awards_award_player_of_year`: the copy runs as a dry run (no record), then the original; its
/// newest year award history record must be the planned one. The error box: only the original.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_player_of_year(this: u32, comp_index: u32, today: u32, award: u32, age: u32,
    positions: u32, stat: u32, nation: i32, club_nation: i32, not_nation: i32, home_nation: i32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, i32, i32, i32, i32)>(IDX_NATION_AWARDS_AWARD_PLAYER_OF_YEAR as u32);
    let league = award_league(comp_index);
    if league.is_null() || league.comp_type() == 1 {
        return o(this, comp_index, today, award, age, positions, stat, nation, club_nation, not_nation, home_nation);
    }
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_player_of_year_with(comp_index, today, award, age, positions, stat, nation, club_nation,
        not_nation, home_nation, &mut |_, r| planned = Some(r.to_vec())));
    let list = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    compare_award_record("nation_awards_award_player_of_year", list, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned, &[],
        || o(this, comp_index, today, award, age, positions, stat, nation, club_nation, not_nation, home_nation));
}

/// Comparer for `nation_awards_award_manager_of_year`: as the player award's, without the score dwords the original
/// never writes. The error boxes: only the original.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_manager_of_year(this: u32, today: u32, award: u32, comp_index: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_MANAGER_OF_YEAR as u32);
    let league = award_league(comp_index);
    if league.is_null() || league.comp_type() != 2 {
        return o(this, today, award, comp_index);
    }
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_manager_of_year_with(today, award, comp_index, &mut |_, r| planned = Some(r.to_vec())));
    let list = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    let garbage: Vec<(u32, u32)> = (0..3).map(|k| (2 + k * YEAR_RECORD_ENTRY + YEAR_RECORD_SCORE, 4)).collect();
    compare_award_record("nation_awards_award_manager_of_year", list, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned, &garbage,
        || o(this, today, award, comp_index));
}

/// Comparer for `nation_awards_award_team_of_season`: the copy runs as a dry run on the award's selection (kept, then
/// put back), then the original; its newest team award history record must be the copy's selection. The error box:
/// only the original.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_team_of_season(this: u32, comp_index: u32, award: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_TEAM_OF_SEASON as u32);
    let league = award_league(comp_index);
    if league.is_null() || league.comp_type() == 1 {
        return o(this, comp_index, award);
    }
    let selection = [(award + TEAM_AWARD_RECORD, TEAM_AWARD_SUBSTITUTES_OFFSET + 1 - TEAM_AWARD_RECORD)];
    let before = crate::comparison::MemorySnapshot::read(&selection);
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_team_of_season_with(comp_index, award,
        &mut |a| planned = Some((0..TEAM_RECORD_SIZE).map(|i| read_u8(a + TEAM_AWARD_RECORD + i)).collect::<Vec<u8>>())));
    before.write_back();
    let list = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::TEAM_AWARD_FILE);
    compare_award_record("nation_awards_award_team_of_season", list, award + TEAM_AWARD_HISTORY_FIRST, award + TEAM_AWARD_HISTORY_LAST, planned, &[],
        || o(this, comp_index, award));
}

/// The month and the year (with the leap-year word above it, as the original pushes it) of tomorrow, when tomorrow is
/// in another month than the one the nation's month ratings cover; `None` when it is the same month or the nation has
/// no month ratings.
pub(crate) unsafe fn nation_awards_new_month(this: u32, today: u32) -> Option<(u32, u32)> {
    let mut tomorrow = [0u8; 8];
    exe::date_add_days(today, tomorrow.as_mut_ptr() as u32, 1);
    let ratings = read_usize(this + nation_awards_obj::MONTH_RATINGS);
    if ratings == 0 {
        return None;
    }
    let month = exe::date_get_month(tomorrow.as_ptr() as u32);
    let year = read_u16(tomorrow.as_ptr() as u32 + cm_date::YEAR);
    // the ratings' year is signed, tomorrow's is not
    if read_u8(ratings + month_ratings_fields::MONTH) == month && read_i16(ratings + month_ratings_fields::YEAR) as i32 == year as i32 {
        return None;
    }
    Some((month as u32, read_u32(tomorrow.as_ptr() as u32 + cm_date::YEAR)))
}

/// The game's sink: `YEAR_AWARD::record_winners(record, 1)`.
pub(crate) unsafe fn record_year_award(award: u32, record: &[u8; YEAR_RECORD_SIZE as usize]) {
    let f: unsafe extern "thiscall" fn(u32, u32, u32) = core::mem::transmute(FN_YEAR_AWARD_RECORD_WINNERS as usize);
    f(award, record.as_ptr() as u32, 1);
}

/// The game's sink: `TEAM_AWARD::record_winners()`.
pub(crate) unsafe fn record_team_award(award: u32) {
    let f: unsafe extern "thiscall" fn(u32) = core::mem::transmute(FN_TEAM_AWARD_RECORD_WINNERS as usize);
    f(award);
}

/// The league object of the game's competition table (`G_COMP_OBJECT_TABLE`) at `index`.
pub(crate) unsafe fn award_league(index: u32) -> League {
    League(read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(index as u32 * 4)))
}

/// The yearly player award of a competition from its season statistics (see `nation_awards_award_player_of_year`),
/// with the winners record going to `sink`.
pub(crate) unsafe fn nation_awards_award_player_of_year_with(comp_index: u32, today: u32, award: u32, age: u32, positions: u32,
    stat: u32, nation: i32, club_nation: i32, not_nation: i32, home_nation: i32, sink: YearAwardSink) {
    let stat_full = stat;
    let stat = stat as u8;
    // the share of the season's games a candidate must have started, lowered by 0.1 a pass
    let mut share: f32 = if stat == 2 || (stat > 3 && stat <= 5) { f32::from_bits(0x3dcccccd) } else { f32::from_bits(0x3f28f5c3) }; // 0.1 or 0.66
    let league = award_league(comp_index);
    if league.is_null() || league.comp_type() == 1 {
        tel26_error_box(NATION_AWARDS_CPP, 0x2e1);
        return;
    }
    let games = award_league_games(league);
    let mut n = 0i32;
    let rows = exe::comp_stats_get_sorted_player_table(league.comp_stats(), stat_full, &mut n, 0x64, u32::MAX);
    if n == 0 {
        return;
    }
    let mut chosen = [Staff(0); 3];
    let mut scores = [0u32; 3];
    let mut found = 0u32;
    let mut older = 0i32; // over the age limit: counted across the passes, never reset
    while share as f64 > 0.0 {
        let least = ftol(games as i32 as f64 * share as f64) as i16 as i32;
        for k in 0..n.max(0) as u32 {
            let row = rows + k * comp_stats_obj::PLAYER_ENTRY_SIZE;
            let person = staff_at(read_i32(row + comp_stats_player::STAFF_ID) as i32);
            if person.player().is_null() {
                continue;
            }
            if positions as u16 != 0 && exe::staff_get_natural_position_mask(person) as u16 & positions as u16 == 0 {
                continue;
            }
            if chosen[..found as usize].contains(&person) {
                continue;
            }
            let starts = read_u8(row + ROW_APPEARANCES) as i32 - read_u8(row + ROW_SUB_APPEARANCES) as i32;
            if starts < least { // sx04_2: enough starts
                continue;
            }
            let own = person.nation();
            let club_of = person.club_job();
            let club_nation_id = || if club_of.is_null() || club_of.nation().is_null() { None } else { Some(read_i32(club_of.nation().addr())) };
            if nation != -1 && (own.is_null() || read_i32(own.addr()) != nation) {
                continue;
            }
            if club_nation != -1 && club_nation_id() != Some(club_nation) {
                continue;
            }
            if not_nation != -1 && (own.is_null() || read_i32(own.addr()) == not_nation) {
                continue;
            }
            if home_nation != -1 && (club_nation_id() != Some(home_nation) || own.is_null() || read_i32(own.addr()) != home_nation) {
                continue;
            }
            if age as u8 != 0xff {
                if (person.age() as i8) > age as u8 as i8 {
                    older += 1;
                    continue;
                }
                if older < 3 {
                    continue;
                }
            }
            covered!("sx04_2 player of the year candidate");
            chosen[found as usize] = person;
            scores[found as usize] = if stat == 2 { read_u8(row + ROW_STAT) as u32 } else { 0 };
            found += 1;
            if found == 3 {
                break;
            }
        }
        share = (share as f64 - read_f64(rdata::F64_0_1)) as f32;
        if found == 3 {
            break;
        }
    }
    exe::crt_free(rows);
    if found != 3 {
        return;
    }
    let mut record = [0u8; YEAR_RECORD_SIZE as usize];
    record[..2].copy_from_slice(&read_u16(today + cm_date::YEAR).to_le_bytes());
    for k in 0..3 {
        let club = chosen[k].club_job();
        year_record_entry(&mut record, k as u32, chosen[k], Some(scores[k]), if club.is_null() { u32::MAX } else { read_u32(club.addr()) });
    }
    sink(award, &record);
}

/// The yearly manager award of a league (see `nation_awards_award_manager_of_year`), with the winners record going to
/// `sink`.
pub(crate) unsafe fn nation_awards_award_manager_of_year_with(today: u32, award: u32, comp_index: u32, sink: YearAwardSink) {
    let league = award_league(comp_index);
    if league.is_null() {
        tel26_error_box(NATION_AWARDS_CPP, 0x1d4);
        return;
    }
    if league.comp_type() != 2 {
        tel26_error_box(NATION_AWARDS_CPP, 0x1db);
        return;
    }
    // the league's clubs (virtual +0xa0: a block the caller frees, and its count)
    let (mut clubs, mut n) = (0u32, 0u32);
    let get_clubs: unsafe extern "thiscall" fn(u32, *mut u32, *mut u32) = core::mem::transmute((read_usize(read_usize(league.addr()) + 0xa0)) as usize);
    get_clubs(league.addr(), &mut clubs, &mut n);
    let candidates: unsafe extern "thiscall" fn(u32, u32, u32) -> u8 = core::mem::transmute(FN_STAFF_RECORDS_GET_MANAGER_OF_YEAR_CANDIDATES as usize);
    if candidates(read_usize(G_STAFF_RECORDS), clubs, n) != 3 { // sx04_2: three managers
        exe::crt_free(clubs);
        return;
    }
    covered!("sx04_2 manager of the year");
    let mut record = [0u8; YEAR_RECORD_SIZE as usize];
    record[..2].copy_from_slice(&read_u16(today + cm_date::YEAR).to_le_bytes());
    for k in 0..3 {
        let club = Club(read_usize(clubs + k * 4));
        // defect of the original: the score dword is not written (whatever the stack held goes to the history)
        year_record_entry(&mut record, k, club.manager(), None, read_u32(club.addr()));
    }
    sink(award, &record);
    exe::crt_free(clubs);
}

/// The team of the season of a league (see `nation_awards_award_team_of_season`), with the final record going to
/// `sink`.
pub(crate) unsafe fn nation_awards_award_team_of_season_with(comp_index: u32, award: u32, sink: TeamAwardSink) {
    let mut share: f32 = f32::from_bits(0x3f28f5c3); // 0.66 of the league's games
    let league = award_league(comp_index);
    if league.is_null() || league.comp_type() == 1 {
        tel26_error_box(NATION_AWARDS_CPP, 0x658);
        return;
    }
    let games = if league.games_per_club() != -1 { league.games_per_club() } else { award_league_games(league) };
    let mut n = 0i32;
    let rows = exe::comp_stats_get_sorted_player_table(league.comp_stats(), 0x11, &mut n, -1i32 as u32, u32::MAX);
    if n == 0 {
        return;
    }
    // the substitutes the award names: those of its club competition, 3 without one
    let mut substitutes = 3u8;
    let table = read_usize(G_COMP_OBJECT_TABLE);
    let club_comp = read_usize(award + 9);
    if table != 0 && club_comp != 0 {
        let comp = League(read_usize(table + read_u32(club_comp) as u32 * 4));
        if !comp.is_null() {
            substitutes = comp.substitutes_named();
        }
    }
    write_u8(award + TEAM_AWARD_SUBSTITUTES_OFFSET, substitutes);
    let clear: unsafe extern "thiscall" fn(u32) = core::mem::transmute(FN_TEAM_AWARD_CLEAR_SELECTION as usize);
    clear(award);
    let add: unsafe extern "thiscall" fn(u32, u32, u32, f32, u32) -> u32 = core::mem::transmute(FN_TEAM_AWARD_ADD_CANDIDATE as usize);
    'passes: loop {
        let least = ftol(games as i32 as f32 as f64 * share as f64) as i16 as i32;
        for k in 0..n.max(0) as u32 {
            let row = rows + k * comp_stats_obj::PLAYER_ENTRY_SIZE;
            let person = staff_at(read_i32(row + comp_stats_player::STAFF_ID) as i32);
            let appearances = read_u8(row + ROW_APPEARANCES) as i32;
            let starts = appearances - read_u8(row + ROW_SUB_APPEARANCES) as i32;
            if starts <= least { // sx04_2: more starts than the share
                continue;
            }
            let rating = (read_i16(row + ROW_RATING_SUM) as i32 as f64 / appearances as f64) as f32;
            covered!("sx04_2 team of the season candidate");
            if add(award, person.addr(), person.club_job().addr(), rating, 0) != 0 {
                break 'passes;
            }
        }
        share = (share as f64 - read_f64(rdata::F64_0_1)) as f32;
        if share as f64 <= 0.0 {
            break;
        }
    }
    exe::crt_free(rows);
    let dates: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute(FN_TEAM_AWARD_SET_SEASON_DATES as usize);
    dates(award, read_u16(G_CURRENT_DATE + cm_date::YEAR) as u32);
    sink(award);
}

/// Checks an award routine against its dry run: `planned` is the record the copy would give `record_winners` (none:
/// it would record nothing). The original runs; then either the award's history offsets did not move, or the newest
/// record of the history `list` is the planned one, except the `ignored` byte ranges.
pub(crate) unsafe fn compare_award_record(name: &str, list: u32, first: u32, last: u32, planned: Option<Vec<u8>>, ignored: &[(u32, u32)], original: impl FnOnce()) {
    let before = (read_u32(first), read_u32(last));
    original();
    let after = (read_u32(first), read_u32(last));
    let (ok, got) = match &planned {
        None => (after == before, None),
        Some(p) => {
            let got = newest_history_record(list, first, last, p.len() as u32);
            let same = got.as_ref().map_or(false, |g| (0..p.len()).all(|i| ignored.iter().any(|&(o, l)| i >= (o as usize) && i < ((o + l) as usize)) || g[i] == p[i]));
            (after != before && same, got)
        }
    };
    SCOREBOARD.record(ok, || format!("{}: history offsets {:x?} -> {:x?}, rust planned {:02x?}, original recorded {:02x?}", name, before, after, planned, got));
}

/// The league games a club plays: (club count − 1) × legs, as a 16-bit product.
pub(crate) unsafe fn award_league_games(league: League) -> i16 {
    league.club_count().wrapping_sub(1).wrapping_mul(league.legs())
}

/// Writes entry `k` of a year award record: the person's three name ids and staff id, the club id; the score only
/// when given (the manager award leaves it as the stack had it).
pub(crate) unsafe fn year_record_entry(record: &mut [u8; YEAR_RECORD_SIZE as usize], k: u32, person: Staff, score: Option<u32>, club_id: u32) {
    let e = 2 + k * YEAR_RECORD_ENTRY;
    let mut put = |off: u32, v: u32| record[(e + off) as usize..(e + off + 4) as usize].copy_from_slice(&v.to_le_bytes());
    put(0, award_name_id_of_name(person.first_name()));
    put(4, award_name_id_of_name(person.second_name()));
    put(8, award_name_id_of_name(person.common_name()));
    put(0xc, read_u32(person.addr()));
    if let Some(s) = score {
        put(YEAR_RECORD_SCORE, s);
    }
    put(0x14, club_id);
}

/// The newest record (`size` bytes) of a history file list between the offsets at `first` and `last`, if any.
pub(crate) unsafe fn newest_history_record(list: u32, first: u32, last: u32, size: u32) -> Option<Vec<u8>> {
    let nodes = exe::file_llist_get_nodes(list, read_u32(first), read_u32(last));
    if nodes == 0 {
        return None;
    }
    write_usize(nodes + llist::CURSOR, read_usize(nodes + llist::TAIL));
    let d = exe::llist_get_prev(nodes);
    let r = if d != 0 { Some((0..size).map(|i| read_u8(d + i)).collect()) } else { None };
    exe::llist_scalar_deleting_destructor(nodes, 1);
    r
}

/// A name record's id (`names::ID`), −1 without one.
pub(crate) unsafe fn award_name_id_of_name(name: u32) -> u32 {
    if name != 0 { read_u32(name + names::ID) } else { u32::MAX }
}

/// `MONTH_RATINGS::reset(month, year)` (0x767f60, thiscall, ret 8); the month and the year go as the original pushes
/// them, in whole dwords.
pub(crate) const FN_MONTH_RATINGS_RESET: u32 = 0x767f60;

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\nation_awards.cpp" (the error boxes).
pub(crate) const NATION_AWARDS_CPP: u32 = 0xa5b26c;

/// `YEAR_AWARD::record_winners(record, add_to_list)` (0x9302f0, thiscall, ret 8): the winners record goes to the
/// history, the three winners' reputations rise and their staff records get the award.
pub(crate) const FN_YEAR_AWARD_RECORD_WINNERS: u32 = 0x9302f0;

/// `TEAM_AWARD::clear_selection()` (0x8afd90, thiscall).
pub(crate) const FN_TEAM_AWARD_CLEAR_SELECTION: u32 = 0x8afd90;

/// `TEAM_AWARD::add_candidate(person, club, f32 rating, 0)` (0x8afa40, thiscall, ret 0x10): nonzero when the team is full.
pub(crate) const FN_TEAM_AWARD_ADD_CANDIDATE: u32 = 0x8afa40;

/// `TEAM_AWARD::set_season_dates(year)` (0x8aff50, thiscall, ret 4).
pub(crate) const FN_TEAM_AWARD_SET_SEASON_DATES: u32 = 0x8aff50;

/// `TEAM_AWARD::record_winners()` (0x8affb0, thiscall): the team goes to the history, reputations rise, the selection
/// is cleared.
pub(crate) const FN_TEAM_AWARD_RECORD_WINNERS: u32 = 0x8affb0;

/// `Staff_Records::get_manager_of_year_candidates(clubs, n)` (0x86fab0, thiscall, ret 8): sorts the clubs, keeps up to
/// three at the start and returns how many (al).
pub(crate) const FN_STAFF_RECORDS_GET_MANAGER_OF_YEAR_CANDIDATES: u32 = 0x86fab0;

pub(crate) const YEAR_RECORD_ENTRY: u32 = 0x18;

/// The entry's score dword (+0x10 of an entry): the statistic for the stat-2 awards, 0 for the others.
pub(crate) const YEAR_RECORD_SCORE: u32 = 0x10;

/// A year award's offsets of its records in the year award history file (`YEAR_AWARD +0x23 first, +0x27 last`).
pub(crate) const YEAR_AWARD_HISTORY_FIRST: u32 = 0x23;

pub(crate) const YEAR_AWARD_HISTORY_LAST: u32 = 0x27;

/// A team award's selection: the 0x205 bytes from +0x4e (twenty 0x19-byte candidates, the season dates +0x242/+0x24a,
/// the count +0x252) the history file keeps, then the number of substitutes (+0x253), then its history offsets.
pub(crate) const TEAM_AWARD_RECORD: u32 = 0x4e;

pub(crate) const TEAM_RECORD_SIZE: u32 = 0x205;

pub(crate) const TEAM_AWARD_SUBSTITUTES_OFFSET: u32 = 0x253;

pub(crate) const TEAM_AWARD_HISTORY_FIRST: u32 = 0x254;

pub(crate) const TEAM_AWARD_HISTORY_LAST: u32 = 0x258;

/// A row of the competition's sorted player table (`comp_stats_get_sorted_player_table`, 0x2d bytes): appearances
/// (+0xc), of them as a substitute (+0xd), the statistic of the stat-2 awards (+0xe) and the rating sum (i16, +0x1a).
pub(crate) const ROW_APPEARANCES: u32 = 0xc;

pub(crate) const ROW_SUB_APPEARANCES: u32 = 0xd;

pub(crate) const ROW_STAT: u32 = 0xe;

pub(crate) const ROW_RATING_SUM: u32 = 0x1a;

/// What the award routines do with their winners: record them in the game, or (a comparer's dry run) only keep them.
pub(crate) type YearAwardSink<'a> = &'a mut dyn FnMut(u32, &[u8; YEAR_RECORD_SIZE as usize]);

pub(crate) type TeamAwardSink<'a> = &'a mut dyn FnMut(u32);

/// The year award winners record (`YEAR_AWARD::record_winners`): the year (word) and three 0x18-byte entries (first,
/// second and common name ids, staff id, a score, club id); the history file keeps it whole.
pub(crate) const YEAR_RECORD_SIZE: u32 = 0x4a;

/// Builds the base of every nation's awards object: the base vtable, no award table (`nation_awards_fields::TABLE`),
/// no awards (`COUNT`, i16) and no month ratings (`MONTH_RATINGS`). Called first by each nation's constructor, when the game is
/// created or loaded. Returns `this`.
/// Original: `NationAwards::NationAwards` (0x768290, nation_awards.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn construct_nation_awards(this: u32) -> u32 {
    covered!("sx04b_2 nation awards built");
    write_u32(this, NATION_AWARDS_BASE_VTABLE); // sx04b_2: the base vtable
    write_u32(this + nation_awards_fields::TABLE, 0);
    write_u16(this + nation_awards_fields::COUNT, 0);
    write_u32(this + nation_awards_fields::MONTH_RATINGS, 0); // sx04b_2: no month ratings yet
    this
}

/// Comparer for `construct_nation_awards`: side by side over the 0xe bytes of the base.
pub(crate) unsafe extern "thiscall" fn compare_construct_nation_awards(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONSTRUCT_NATION_AWARDS as u32);
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, 0xe)], || o(this), || construct_nation_awards(this));
    SCOREBOARD.record(equal && r == n, || format!("construct_nation_awards original={:x?} rust={:x?}", mo, mr));
    r
}

/// Passes a played match to the nation's month ratings (`MONTH_RATINGS::record_match_ratings` with the same fixture
/// and record), when the nation has month ratings (`nation_awards_fields::MONTH_RATINGS`). The leagues' virtual
/// `record_match_ratings` (England's and Finland's at 0x5a96b0) call it for each league match.
/// Original: `NationAwards::record_match_ratings` (0x7683a0, nation_awards.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn nation_awards_record_match_ratings(this: u32, fixture: u32, record: u32) {
    let ratings = read_usize(this + nation_awards_fields::MONTH_RATINGS);
    if ratings == 0 {
        return;
    }
    covered!("sx04b_3 match to the month ratings");
    let f: unsafe extern "thiscall" fn(u32, u32, u32) = core::mem::transmute(FN_MONTH_RATINGS_RECORD_MATCH_RATINGS as usize);
    f(ratings, fixture, record); // sx04b_3: the month ratings
}

/// Comparer for `nation_awards_record_match_ratings`: the ratings take each match once, so only the original runs (the
/// month ratings routine it calls has its own comparer).
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_record_match_ratings(this: u32, fixture: u32, record: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_NATION_AWARDS_RECORD_MATCH_RATINGS as u32)(this, fixture, record)
}

/// Gives a year award from a year ratings table: the best players of `ratings` (`YEAR_RATINGS::collect_best_players`
/// with the seven filters: nation, club nation, excluded nation, home nation, division, mode, maximum age), as many as
/// the award's shortlist (`AWARD_SHORTLIST`) holds (its capacity) or 3 without one, into a block (`exe::crt_malloc`). Fewer found:
/// nothing. With a shortlist, it is cleared and each candidate is added (`AWARD_SHORTLIST::add_entry`: the person,
/// his club, the score of `ratings_shortlist_score`), then announced with `today`, the nation's id
/// (`nation_awards_fields::NATION_ID`) and the award's index (`award_base::INDEX`). Without one, the three winners (names, staff id, club id or −1) go with the year of `today` to
/// `YEAR_AWARD::record_winners`. The block is freed. Out of memory: the nation_awards.cpp 171 box; no ratings: the 178
/// box. Defects of the original: with no ratings the block is not freed; the record's score dwords are never written
/// (the history keeps stack garbage).
/// Original: `NationAwards::award_player_of_year_from_ratings` (0x7683c0, nation_awards.cpp, thiscall, ret 0x28).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_player_of_year_from_ratings(this: u32, today: u32, award: u32, ratings: u32,
    nation: u32, club_nation: u32, excluded: u32, home: u32, division: u32, mode: u32, max_age: u32) {
    nation_awards_award_from_ratings_with(this, today, award, ratings, [nation, club_nation, excluded, home, division, mode, max_age], true,
        &mut |award, record| record_year_award(award, record));
}

/// Comparer for `nation_awards_award_player_of_year_from_ratings`. Errors (no ratings): only the original. With a
/// shortlist: the copy fills it as a dry run (no announcement), its contents are kept and the shortlist and the ratings
/// table (which the dry run sorts) put back; the
/// original runs and must leave the same count, votes and entries (in any order: the announcement sorts them by
/// name). Without one: the copy runs as a dry run (no record), then the original; its newest year award history
/// record must be the planned one, without the score dwords the original never writes.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_player_of_year_from_ratings(this: u32, today: u32, award: u32, ratings: u32,
    nation: u32, club_nation: u32, excluded: u32, home: u32, division: u32, mode: u32, max_age: u32) {
    use award_shortlist_fields as asl;
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_PLAYER_OF_YEAR_FROM_RATINGS as u32);
    let original = || o(this, today, award, ratings, nation, club_nation, excluded, home, division, mode, max_age);
    let filters = [nation, club_nation, excluded, home, division, mode, max_age];
    if ratings == 0 {
        return original();
    }
    let shortlist = read_usize(award + AWARD_SHORTLIST);
    if shortlist != 0 {
        // the ratings table too: the dry run sorts it in place (an unstable qsort), and the original must sort it from
        // the same order
        let table = YearRatings(ratings);
        let regions = [(shortlist, 0x28), (read_usize(shortlist + asl::ENTRIES), read_i16(shortlist + asl::CAPACITY).max(0) as u32 * asl::ENTRY_SIZE),
            (table.entries(), table.count().max(0) as u32 * year_ratings_consts::ENTRY_SIZE)];
        let before = crate::comparison::MemorySnapshot::read(&regions);
        crate::rng::pause_trace(|| nation_awards_award_from_ratings_with(this, today, award, ratings, filters, false, &mut |_, _| {}));
        let planned = shortlist_contents(shortlist);
        before.write_back();
        original();
        let got = shortlist_contents(shortlist);
        SCOREBOARD.record(got == planned, || format!("nation_awards_award_player_of_year_from_ratings(award {:#x}) shortlist original {:02x?} rust {:02x?}", award, got, planned));
        return;
    }
    let mut planned = None;
    let table = YearRatings(ratings);
    let sorted = crate::comparison::MemorySnapshot::read(&[(table.entries() as usize as u32, (table.count().max(0) as u32 * year_ratings_consts::ENTRY_SIZE) as usize as u32)]);
    crate::rng::pause_trace(|| nation_awards_award_from_ratings_with(this, today, award, ratings, filters, false, &mut |_, r| planned = Some(r.to_vec())));
    sorted.write_back();
    let list = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    let garbage: Vec<(u32, u32)> = (0..3).map(|k| (2 + k * YEAR_RECORD_ENTRY + YEAR_RECORD_SCORE, 4)).collect();
    compare_award_record("nation_awards_award_player_of_year_from_ratings", list, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned, &garbage, original);
}

/// A year ratings entry's score for a shortlist, by the collecting `mode`: the mode's weighted rating sum (0, 1 or 2)
/// or, for any other mode, 2 × goals + assists, over the matches, as the x87 rounds it to an f32.
pub(crate) unsafe fn ratings_shortlist_score(entry: YearEntry, mode: u8) -> f32 {
    let total = match mode {
        0..=2 => entry.rating_sum(mode as u32),
        _ => entry.assists() + entry.goals() * 2,
    };
    (total as f64 / entry.matches() as i32 as f64) as f32
}

/// The player of the year from a year ratings table (see `nation_awards_award_player_of_year_from_ratings`), the
/// winners record going to `sink` and the shortlist announced only when `announce`.
pub(crate) unsafe fn nation_awards_award_from_ratings_with(this: u32, today: u32, award: u32, ratings: u32, filters: [u32; 7], announce: bool, sink: YearAwardSink) {
    let shortlist = read_usize(award + AWARD_SHORTLIST);
    // how many: the shortlist's capacity (the word over a dword whose high half is 0), or 3
    let wanted: u32 = if shortlist != 0 { read_u16(shortlist + award_shortlist_fields::CAPACITY) as u32 } else { 3 };
    let n = wanted as u16 as i16;
    let buf = exe::crt_malloc((n as i32 * 4) as u32);
    if buf == 0 {
        tel26_error_box(NATION_AWARDS_CPP, 0xab);
        return;
    }
    let leftovers = Leftovers::keep(buf, n as i32 * 4, !announce);
    if ratings == 0 {
        // defect of the original: the block is not freed
        tel26_error_box(NATION_AWARDS_CPP, 0xb2);
        return;
    }
    covered!("sx04b_3 player of the year from ratings");
    let collect: unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u16 = core::mem::transmute(FN_YEAR_RATINGS_COLLECT_BEST_PLAYERS as usize);
    let [nation, club_nation, excluded, home, division, mode, max_age] = filters;
    let found = collect(ratings, buf, wanted, nation, club_nation, excluded, home, division, mode, max_age) as i16;
    if found < n { // sx04b_3: enough candidates
        leftovers.put_back();
        exe::crt_free(buf);
        return;
    }
    let entry = |k: u32| YearEntry(read_usize(buf + 4 * k));
    if shortlist != 0 {
        covered!("sx04b_3 shortlist filled");
        let clear: unsafe extern "thiscall" fn(u32) = core::mem::transmute(FN_AWARD_SHORTLIST_CLEAR as usize);
        clear(shortlist);
        let add: unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute(FN_AWARD_SHORTLIST_ADD_ENTRY as usize);
        for k in 0..n.max(0) as u32 {
            let person = entry(k).person();
            add(shortlist, person.addr(), person.club_job().addr(), ratings_shortlist_score(entry(k), mode as u8).to_bits());
        }
        if announce {
            let f: unsafe extern "thiscall" fn(u32, u32, u32, u32) = core::mem::transmute(FN_AWARD_SHORTLIST_ANNOUNCE as usize);
            f(shortlist, today, read_u32(this + nation_awards_fields::NATION_ID), read_u32(award + award_base::INDEX));
        }
    } else {
        covered!("sx04b_3 winners recorded");
        // without a shortlist n is 3: one entry per winner (the original would put any further one in the third)
        let people = [0, 1, 2].map(|k| entry(k).person());
        sink(award, &year_record_of(today, people));
    }
    leftovers.put_back();
    exe::crt_free(buf);
}

/// A shortlist's count, votes and entries (sorted, since the announcement sorts them by name).
pub(crate) unsafe fn shortlist_contents(shortlist: u32) -> (Vec<u8>, Vec<Vec<u8>>) {
    use award_shortlist_fields as asl;
    let head = (asl::COUNT..0x28).map(|i| read_u8(shortlist + i)).collect();
    let mut entries: Vec<Vec<u8>> = (0..read_i16(shortlist + asl::COUNT).max(0) as u32)
        .map(|k| (0..asl::ENTRY_SIZE).map(|i| read_u8(read_usize(shortlist + asl::ENTRIES) + k * asl::ENTRY_SIZE + i)).collect())
        .collect();
    entries.sort();
    (head, entries)
}

/// Writes the three winners `people` into a year award record for the year of `today`: each one's name ids, staff id
/// and club id (−1 without a club); the scores are left as they are (the original never writes them).
pub(crate) unsafe fn year_record_of(today: u32, people: [Staff; 3]) -> [u8; YEAR_RECORD_SIZE as usize] {
    let mut record = [0u8; YEAR_RECORD_SIZE as usize];
    record[..2].copy_from_slice(&read_u16(today + cm_date::YEAR).to_le_bytes());
    for (k, person) in people.into_iter().enumerate() {
        let club = person.club_job();
        let club_id = if club.is_null() { u32::MAX } else { read_u32(club.addr()) };
        year_record_entry(&mut record, k as u32, person, None, club_id);
    }
    record
}

/// `NationAwards`' base vtable.
pub(crate) const NATION_AWARDS_BASE_VTABLE: u32 = 0x96da10;

/// `MONTH_RATINGS::record_match_ratings(fixture, record)` (0x767ee0, month_ratings.cpp, thiscall, ret 8).
pub(crate) const FN_MONTH_RATINGS_RECORD_MATCH_RATINGS: u32 = 0x767ee0;

/// `YEAR_RATINGS::collect_best_players(out, max, nation, club nation, excluded nation, home nation, division, mode,
/// max age)` (0x931ae0, year_ratings.cpp, thiscall, ret 0x24): how many were collected (ax).
pub(crate) const FN_YEAR_RATINGS_COLLECT_BEST_PLAYERS: u32 = 0x931ae0;

/// `AWARD_SHORTLIST::clear()` (0x418320, thiscall), `add_entry(person, club, f32 score)` (0x4178a0, thiscall, ret
/// 0xc) and `announce(date, nation id, award index)` (0x417a20, thiscall, ret 0xc).
pub(crate) const FN_AWARD_SHORTLIST_CLEAR: u32 = 0x418320;

pub(crate) const FN_AWARD_SHORTLIST_ADD_ENTRY: u32 = 0x4178a0;

pub(crate) const FN_AWARD_SHORTLIST_ANNOUNCE: u32 = 0x417a20;

/// Gives a year award to the three best candidates of a year ratings table: `YEAR_RATINGS::collect_candidates` (3, of
/// the `continent`, the `positions`, by the sort `mode`, leaving out those already in `list`) into a 12-byte block.
/// Fewer than three: nothing. Each winner is added to `list` when there is one (`LLIST::add_tail`, the staff record
/// pointer); the three (names, staff id, club id or −1) go with the year of `today` to `YEAR_AWARD::record_winners`.
/// The block is freed. Out of memory: the nation_awards.cpp 339 box; no ratings: the 346 box. Defects of the
/// original: with no ratings the block is not freed; the record's score dwords are never written.
/// Original: `nation_awards_award_top_three_from_ratings` (0x768720, nation_awards.cpp, thiscall, ret 0x1c).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_top_three_from_ratings(_this: u32, today: u32, award: u32, ratings: u32,
    continent: u32, positions: u32, mode: u32, list: u32) {
    nation_awards_award_top_three_with(today, award, ratings, continent, positions, mode, list, true, &mut |award, record| record_year_award(award, record));
}

/// Decides a year award from its shortlist (`AWARD_SHORTLIST` of the award): `AWARD_SHORTLIST::pick_winners` (the
/// computer clubs' votes) writes up to three staff records into a 12-byte block, and the shortlist is cleared. Fewer
/// than three: nothing. The three (names, staff id, club id or −1) go with the year of `today` to
/// `YEAR_AWARD::record_winners`; the block is freed. No shortlist: the nation_awards.cpp 588 box; out of memory: the 596
/// box. Defect of the original: the record's score dwords are never written.
/// Original: `nation_awards_award_from_shortlist` (0x768b20, nation_awards.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_from_shortlist(_this: u32, today: u32, award: u32) {
    nation_awards_award_from_shortlist_with(today, award, &mut |award, record| record_year_award(award, record));
}

/// Comparer for `nation_awards_award_top_three_from_ratings`: the copy runs as a dry run (no record, nothing added to
/// the list), then the original; its newest year award history record must be the planned one, without the scores.
/// No ratings (the error box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_top_three_from_ratings(this: u32, today: u32, award: u32, ratings: u32,
    continent: u32, positions: u32, mode: u32, list: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_TOP_THREE_FROM_RATINGS as u32);
    if ratings == 0 {
        return o(this, today, award, ratings, continent, positions, mode, list);
    }
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_top_three_with(today, award, ratings, continent, positions, mode, list, false, &mut |_, r| planned = Some(r.to_vec())));
    let history = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    compare_award_record("nation_awards_award_top_three_from_ratings", history, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned,
        &year_record_unwritten(), || o(this, today, award, ratings, continent, positions, mode, list));
}

/// Comparer for `nation_awards_award_from_shortlist`: the votes draw and the shortlist is cleared, so the shortlist (its
/// 0x40 bytes and its entries) and the random generator are kept; the copy runs as a dry run (no record), they are put
/// back and the original runs; its newest year award history record must be the planned one, without the scores. No
/// shortlist (the error box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_from_shortlist(this: u32, today: u32, award: u32) {
    use award_shortlist_fields as asl;
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_FROM_SHORTLIST as u32);
    let shortlist = read_usize(award + AWARD_SHORTLIST);
    if shortlist == 0 {
        return o(this, today, award);
    }
    let mut regions = vec![(shortlist, 0x40), (read_usize(shortlist + asl::ENTRIES), read_i16(shortlist + asl::CAPACITY).max(0) as u32 * asl::ENTRY_SIZE)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let mut planned = None;
    crate::rng::pause_trace(|| crate::rng::without_counting(|| nation_awards_award_from_shortlist_with(today, award, &mut |_, r| planned = Some(r.to_vec()))));
    before.write_back();
    let history = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    compare_award_record("nation_awards_award_from_shortlist", history, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned,
        &year_record_unwritten(), || o(this, today, award));
}

/// Gives a tournament's player award from its statistics: the first three of the competition's player table for the
/// award's statistic (`comp_stats_get_sorted_player_table`, at most 100) who are players, play one of the `positions`
/// (16 bits; 0 = any) and started at least the share of three games (0.66, down by 0.1 a pass while above 0, the
/// chosen kept). With an `age` (not 0xff), those older are counted and the younger only qualify after three were
/// counted. With all three: the record (the year of `today`, each winner's names, staff id, the statistic for award
/// statistic 2, and his national team's id in an international competition, else his club's, or −1) goes to
/// `YEAR_AWARD::record_winners`. No competition: nothing. Defect of the original: for the other statistics the score
/// dwords are never written (the history keeps stack garbage).
/// Original: `nation_awards_award_tournament_player` (0x7690c0, nation_awards.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_tournament_player(_this: u32, comp_index: u32, today: u32, award: u32, age: u32,
    positions: u32, stat: u32) {
    nation_awards_award_tournament_player_with(comp_index, today, award, age, positions, stat, &mut |award, record| record_year_award(award, record));
}

/// Picks a tournament's team: the award's substitutes (`team_award_obj::SUBSTITUTES`) become those its club
/// competition names (3 without one) and the selection is cleared; then, for shares of three games from 0.66 down by
/// 0.1 while above 0, each player of the competition's rating table (statistic 0x11) who started more games than that
/// share is offered to the award (`TEAM_AWARD::add_candidate`) with his national team in an international
/// competition, else his club, and his average rating (rating sum / appearances), until the award reports the team
/// full. The table is freed, the season dates set for the current year and the team recorded
/// (`TEAM_AWARD::record_winners`: history, reputations). No competition or no rated player: nothing.
/// Original: `NationAwards::award_tournament_team` (0x769af0, nation_awards.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_tournament_team(_this: u32, comp_index: u32, award: u32) {
    nation_awards_award_tournament_team_with(comp_index, award, &mut |award| record_team_award(award));
}

/// Comparer for `nation_awards_award_tournament_player`: the copy runs as a dry run (no record), then the original; its
/// newest year award history record must be the planned one (the scores only for statistic 2: the others are never
/// written).
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_tournament_player(this: u32, comp_index: u32, today: u32, award: u32, age: u32,
    positions: u32, stat: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_TOURNAMENT_PLAYER as u32);
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_tournament_player_with(comp_index, today, award, age, positions, stat, &mut |_, r| planned = Some(r.to_vec())));
    let unwritten: Vec<(u32, u32)> = if stat as u8 == 2 { Vec::new() } else { (0..3).map(|k| (2 + k * YEAR_RECORD_ENTRY + YEAR_RECORD_SCORE, 4)).collect() };
    let history = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    compare_award_record("nation_awards_award_tournament_player", history, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned,
        &unwritten, || o(this, comp_index, today, award, age, positions, stat));
}

/// Comparer for `nation_awards_award_tournament_team`: the copy runs as a dry run on the award's selection (kept, then
/// put back), then the original; its newest team award history record must be the copy's selection.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_tournament_team(this: u32, comp_index: u32, award: u32) {
    use team_award_obj as ta;
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_TOURNAMENT_TEAM as u32);
    let selection = [(award + ta::RECORD, ta::SUBSTITUTES + 1 - ta::RECORD)];
    let before = crate::comparison::MemorySnapshot::read(&selection);
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_tournament_team_with(comp_index, award,
        &mut |a| planned = Some((0..ta::RECORD_SIZE as u32).map(|i| read_u8(a + ta::RECORD + i)).collect::<Vec<u8>>())));
    before.write_back();
    let history = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::TEAM_AWARD_FILE);
    compare_award_record("nation_awards_award_tournament_team", history, award + ta::HISTORY_FIRST, award + ta::HISTORY_LAST, planned, &[],
        || o(this, comp_index, award));
}

/// The top three of the year ratings' candidates (see `nation_awards_award_top_three_from_ratings`), the record going
/// to `sink`; the winners are added to `list` only when `add_to_list`.
pub(crate) unsafe fn nation_awards_award_top_three_with(today: u32, award: u32, ratings: u32, continent: u32, positions: u32, mode: u32, list: u32,
    add_to_list: bool, sink: YearAwardSink) {
    let buf = exe::crt_malloc(0xc);
    if buf == 0 {
        tel26_error_box(NATION_AWARDS_CPP, 0x153);
        return;
    }
    let leftovers = Leftovers::keep(buf, 0xc, !add_to_list);
    if ratings == 0 {
        // defect of the original: the block is not freed
        tel26_error_box(NATION_AWARDS_CPP, 0x15a);
        return;
    }
    let collect: unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u16 = core::mem::transmute(FN_YEAR_RATINGS_COLLECT_CANDIDATES as usize);
    if (collect(ratings, buf, 3, continent, positions, mode, list) as i16) < 3 { // sx04b_4: three candidates
        leftovers.put_back();
        exe::crt_free(buf);
        return;
    }
    covered!("sx04b_4 top three from the ratings");
    let mut people = [Staff(0); 3];
    for (k, person) in people.iter_mut().enumerate() {
        *person = staff_at(read_i32(read_usize(buf + ((4 * k) as u32))) as i32);
        if list != 0 && add_to_list {
            let mut local = person.addr();
            exe::llist_add_tail(list, &mut local as *mut u32 as u32, 4);
        }
    }
    sink(award, &year_record_of(today, people));
    leftovers.put_back();
    exe::crt_free(buf);
}

/// The three winners of a year award's shortlist (see `nation_awards_award_from_shortlist`), the record going to
/// `sink`.
pub(crate) unsafe fn nation_awards_award_from_shortlist_with(today: u32, award: u32, sink: YearAwardSink) {
    let shortlist = read_usize(award + AWARD_SHORTLIST);
    if shortlist == 0 {
        tel26_error_box(NATION_AWARDS_CPP, 0x24c);
        return;
    }
    let buf = exe::crt_malloc(0xc);
    if buf == 0 {
        tel26_error_box(NATION_AWARDS_CPP, 0x254);
        return;
    }
    let pick: unsafe extern "thiscall" fn(u32, u32, u32) -> u16 = core::mem::transmute(FN_AWARD_SHORTLIST_PICK_WINNERS as usize);
    let picked = pick(shortlist, buf, 3) as i16;
    let clear: unsafe extern "thiscall" fn(u32) = core::mem::transmute(FN_AWARD_SHORTLIST_CLEAR as usize);
    clear(shortlist);
    if picked < 3 { // sx04b_4: three winners
        exe::crt_free(buf);
        return;
    }
    covered!("sx04b_4 winners from the shortlist");
    let people = [0, 1, 2].map(|k| Staff(read_usize(buf + 4 * k)));
    sink(award, &year_record_of(today, people));
    exe::crt_free(buf);
}

/// A collector's output block as malloc gave it, put back before it is freed when `dry` (a comparer's dry run): the
/// collectors read the unfilled slots too (`year_collect`, DEFEITOS_DO_ORIGINAL), so the original, which then gets the
/// same block, must find the leftovers it would have found without the dry run.
pub(crate) struct Leftovers(Option<(u32, Vec<u8>)>);

impl Leftovers {
    pub(crate) unsafe fn keep(buf: u32, len: i32, dry: bool) -> Self {
        Leftovers(if dry { Some((buf, (0..len.max(0) as u32).map(|i| read_u8(buf + i)).collect())) } else { None })
    }
    pub(crate) unsafe fn put_back(&self) {
        if let Some((buf, bytes)) = &self.0 {
            for (i, b) in bytes.iter().enumerate() {
                write_u8(buf + (i as u32), *b);
            }
        }
    }
}

/// The year award record's byte ranges the original never writes: each winner's score.
pub(crate) fn year_record_unwritten() -> Vec<(u32, u32)> {
    (0..3).map(|k| (2 + k * YEAR_RECORD_ENTRY + YEAR_RECORD_SCORE, 4)).collect()
}

/// A tournament's player of the year (see `nation_awards_award_tournament_player`), the record going to `sink`.
pub(crate) unsafe fn nation_awards_award_tournament_player_with(comp_index: u32, today: u32, award: u32, age: u32, positions: u32, stat: u32,
    sink: YearAwardSink) {
    let comp = award_league(comp_index);
    if comp.is_null() {
        return;
    }
    let mut share: f32 = f32::from_bits(0x3f28f5c3); // 0.66 of three games
    let international = tournament_is_international(comp);
    let mut n = 0i32;
    let rows = exe::comp_stats_get_sorted_player_table(comp.comp_stats(), stat, &mut n, 0x64, u32::MAX);
    if n == 0 {
        return;
    }
    let mut chosen = [Staff(0); 3];
    let mut scores = [None; 3];
    let mut found = 0u32;
    let mut older = 0i32; // over the age limit: counted across the passes, never reset
    while share as f64 > 0.0 {
        let least = tournament_least_starts(share);
        for k in 0..n.max(0) as u32 {
            let row = rows + k * comp_stats_obj::PLAYER_ENTRY_SIZE;
            let person = staff_at(read_i32(row + comp_stats_player::STAFF_ID) as i32);
            if person.player().is_null() {
                continue;
            }
            if positions as u16 != 0 && exe::staff_get_natural_position_mask(person) as u16 & positions as u16 == 0 {
                continue;
            }
            if chosen[..found as usize].contains(&person) {
                continue;
            }
            if (read_u8(row + ROW_APPEARANCES) as i32 - read_u8(row + ROW_SUB_APPEARANCES) as i32) < least { // sx04b_5: enough starts
                continue;
            }
            if age as u8 != 0xff {
                if (person.age() as i8) > age as u8 as i8 {
                    older += 1;
                    continue;
                }
                if older < 3 {
                    continue;
                }
            }
            covered!("sx04b_5 tournament player candidate");
            chosen[found as usize] = person;
            if stat as u8 == 2 {
                scores[found as usize] = Some(read_u8(row + ROW_STAT) as u32);
            }
            found += 1;
            if found == 3 {
                break;
            }
        }
        share = (share as f64 - read_f64(rdata::F64_0_1)) as f32;
        if found == 3 {
            break;
        }
    }
    exe::crt_free(rows);
    if found != 3 {
        return;
    }
    let mut record = [0u8; YEAR_RECORD_SIZE as usize];
    record[..2].copy_from_slice(&read_u16(today + cm_date::YEAR).to_le_bytes());
    for (k, &person) in chosen.iter().enumerate() {
        let club_id = if international {
            let nation = person.nation();
            if nation.is_null() { u32::MAX } else { read_u32(exe::database_get_national_team(nation)) }
        } else {
            let club = person.club_job();
            if club.is_null() { u32::MAX } else { read_u32(club.addr()) }
        };
        year_record_entry(&mut record, k as u32, person, scores[k], club_id);
    }
    sink(award, &record);
}

/// A tournament's team (see `nation_awards_award_tournament_team`), the final record going to `sink`.
pub(crate) unsafe fn nation_awards_award_tournament_team_with(comp_index: u32, award: u32, sink: TeamAwardSink) {
    let comp = award_league(comp_index);
    if comp.is_null() {
        return;
    }
    let mut share: f32 = f32::from_bits(0x3f28f5c3); // 0.66 of three games
    let international = tournament_is_international(comp);
    let mut n = 0i32;
    let rows = exe::comp_stats_get_sorted_player_table(comp.comp_stats(), 0x11, &mut n, u32::MAX, u32::MAX);
    if n == 0 {
        return;
    }
    // the substitutes the award names: those of its club competition, 3 without one
    let mut substitutes = 3u8;
    let table = read_usize(G_COMP_OBJECT_TABLE);
    let club_comp = read_usize(award + award_base::CLUB_COMP);
    if table != 0 && club_comp != 0 {
        let named = League(read_usize(table + read_u32(club_comp) as u32 * 4));
        if !named.is_null() {
            substitutes = named.substitutes_named();
        }
    }
    write_u8(award + team_award_obj::SUBSTITUTES, substitutes);
    let clear: unsafe extern "thiscall" fn(u32) = core::mem::transmute(FN_TEAM_AWARD_CLEAR_SELECTION as usize);
    clear(award);
    let add: unsafe extern "thiscall" fn(u32, u32, u32, f32, u32) -> u32 = core::mem::transmute(FN_TEAM_AWARD_ADD_CANDIDATE as usize);
    'passes: loop {
        let least = tournament_least_starts(share);
        for k in 0..n.max(0) as u32 {
            let row = rows + k * comp_stats_obj::PLAYER_ENTRY_SIZE;
            let person = staff_at(read_i32(row + comp_stats_player::STAFF_ID) as i32);
            let appearances = read_u8(row + ROW_APPEARANCES) as i32;
            if appearances - read_u8(row + ROW_SUB_APPEARANCES) as i32 <= least { // sx04b_5: more starts than the share
                continue;
            }
            let side = if international { person.national_job() } else { person.club_job() };
            let rating = (read_i16(row + ROW_RATING_SUM) as i32 as f64 / appearances as f64) as f32;
            covered!("sx04b_5 tournament team candidate");
            if add(award, person.addr(), side.addr(), rating, 0) != 0 {
                break 'passes;
            }
        }
        share = (share as f64 - read_f64(rdata::F64_0_1)) as f32;
        if share as f64 <= 0.0 {
            break;
        }
    }
    exe::crt_free(rows);
    let dates: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute(FN_TEAM_AWARD_SET_SEASON_DATES as usize);
    dates(award, read_u16(G_CURRENT_DATE + cm_date::YEAR) as u32);
    sink(award);
}

/// The top three of the year ratings for `award` (`nation_awards_award_top_three_from_ratings`) with the seven
/// filters as the nation passes them.
pub(crate) unsafe fn award_top_three_from_ratings(this: u32, today: u32, award: u32, filters: [i32; 7]) {
    let f: unsafe extern "thiscall" fn(u32, u32, u32, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_TOP_THREE_FROM_RATINGS as usize);
    let [a, b, c, d, e, g, h] = filters;
    f(this, today, award, a, b, c, d, e, g, h)
}

/// Whether a competition is international (`exe::key_nation_index_of_comp` of its record gives 0 or 1): its awards
/// credit each player's national team instead of his club.
pub(crate) unsafe fn tournament_is_international(comp: League) -> bool {
    let kind = exe::key_nation_index_of_comp(comp.competition());
    kind == 1 || kind == 0
}

/// The fewest starts a tournament award candidate needs: the share of 3 games, cut by `_ftol` to 16 bits.
pub(crate) unsafe fn tournament_least_starts(share: f32) -> i32 {
    ftol(share as f64 * read_f32(rdata::F32_3) as f64) as i16 as i32
}

/// `YEAR_RATINGS::collect_candidates(out, max, continent, positions, mode, excluded list)` (0x931d50, year_ratings.cpp,
/// thiscall, ret 0x18): how many were collected (ax).
pub(crate) const FN_YEAR_RATINGS_COLLECT_CANDIDATES: u32 = 0x931d50;

/// `AWARD_SHORTLIST::pick_winners(out, count)` (0x417c50, award_shortlist.cpp, thiscall, ret 8): how many were
/// written (ax).
pub(crate) const FN_AWARD_SHORTLIST_PICK_WINNERS: u32 = 0x417c50;

pub(crate) const FN_NATION_AWARDS_TOP_THREE_FROM_RATINGS: u32 = 0x769380;

/// Loads a nation's awards from the saved game: the nation's virtual `init_awards(file)` (its awards, each read from
/// the file), then a 4-byte flag; with the flag set, new month ratings (`exe::crt_operator_new` of 0xf bytes,
/// `MONTH_RATINGS::MONTH_RATINGS(file)`, which reads them; 0 when out of memory) go to
/// `nation_awards_fields::MONTH_RATINGS`. Returns 1, or 0 after the "Error" box (nation_awards.cpp 2059) when the
/// flag cannot be read. The original keeps the new object under an SEH frame; nothing here throws.
/// Original: `NationAwards::load` (0x76a280, nation_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn nation_awards_load(this: u32, file: u32) -> u32 {
    let init: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute((read_usize(read_usize(this) + NATION_AWARDS_INIT_SLOT)) as usize);
    init(this, file);
    let mut has_ratings = 0u32;
    if exe::zread(&mut has_ratings as *mut u32 as u32, 4, 1, file) != 1 {
        tel26_error_box(NATION_AWARDS_CPP, 0x80b);
        return 0;
    }
    if has_ratings != 0 { // sx04b_7: the saved month ratings
        covered!("sx04b_7 nation month ratings loaded");
        let p = exe::crt_operator_new(MONTH_RATINGS_SIZE);
        let ratings = if p != 0 {
            let construct: unsafe extern "thiscall" fn(u32, u32) -> u32 = core::mem::transmute(FN_MONTH_RATINGS_CONSTRUCT as usize);
            construct(p, file)
        } else {
            0
        };
        write_usize(this + nation_awards_fields::MONTH_RATINGS, ratings);
    }
    1
}

/// Comparer for `nation_awards_load`: the load reads the file once and allocates; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_load(this: u32, file: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_NATION_AWARDS_LOAD as u32)(this, file)
}

/// Saves a nation's awards to the saved game as `nation_awards_load` reads them: each award of the table
/// (`nation_awards_fields::TABLE`, `COUNT` read again at each step) through its virtual `save_to_disk(file)`, then the
/// 4-byte flag of whether the nation has month ratings (taken before the awards), and the month ratings themselves
/// (`MONTH_RATINGS::save_to_disk`) when it has them. A short write of the flag: the "Error" box (nation_awards.cpp
/// 2091) and nothing more.
/// Original: `NationAwards::save` (0x76a380, nation_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn nation_awards_save(this: u32, file: u32) {
    let has_ratings = (read_usize(this + nation_awards_fields::MONTH_RATINGS) != 0) as u32;
    let mut k = 0i16;
    while k < read_i16(this + nation_awards_fields::COUNT) {
        let award = read_usize(read_usize(this + nation_awards_fields::TABLE) + 4 * k as u32);
        let save: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute((read_usize(read_usize(award) + AWARD_SAVE_SLOT)) as usize);
        save(award, file);
        k += 1;
    }
    if exe::zwrite(&has_ratings as *const u32 as u32, 4, 1, file) != 1 { // sx04b_7: the month ratings flag
        return tel26_error_box(NATION_AWARDS_CPP, 0x82b);
    }
    let ratings = read_usize(this + nation_awards_fields::MONTH_RATINGS);
    if ratings != 0 {
        covered!("sx04b_7 nation month ratings saved");
        let save: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute(FN_MONTH_RATINGS_SAVE_TO_DISK as usize);
        save(ratings, file);
    }
}

/// Comparer for `nation_awards_save`: it writes the file once; only the original runs (the save proof compares the
/// written game).
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_save(this: u32, file: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_NATION_AWARDS_SAVE as u32)(this, file)
}

/// `MONTH_RATINGS::save_to_disk(file)` (0x767d60, thiscall, ret 4), as `NationAwards::save` calls it.
pub(crate) const FN_MONTH_RATINGS_SAVE_TO_DISK: u32 = 0x767d60;

/// The size of a `MONTH_RATINGS` object.
pub(crate) const MONTH_RATINGS_SIZE: u32 = 0xf;

/// A nation's virtual `init_awards(file)` (slot 0: builds its award table, each award loading itself from the file)
/// and each award's virtual `save_to_disk(file)` (slot +4).
pub(crate) const NATION_AWARDS_INIT_SLOT: u32 = 0x0;

pub(crate) const AWARD_SAVE_SLOT: u32 = 0x4;

/// Gives a year award by the season statistics: every player (`player()`) whose club, if any, plays in a running
/// competition (`club::DIVISION` in `G_COMP_OBJECT_TABLE`) and who passes the nation filters (−1 = none:
/// `club_nation` his club's nation, `nation` his own, `excluded` not his own, `home` his own or his club's) gets a
/// score from `PlayerStats::get_stat` (category 2 for mode 2, else 6; the statistic `mode`; default 6.5) and his games
/// (the statistic 1, truncated); in mode 2 a score of 0 leaves him out; in mode 3 the score is per game (0 without
/// games); except in mode 2 it is multiplied by half the reputation weight ((club reputation / 500 + division
/// reputation × 4) / 5, or 1). They are sorted by score (lowest first in mode 3, else highest first); then, for shares
/// of 25 games from 0.66 (0.01 in modes 2 and 5) down by 0.1 while above 0, the first three who play one of the
/// `positions` (a centre back, 4, must not also play full back), have that many games and pass the `age` rule (those
/// older are counted; the younger only after three were counted) win. Their record (the year of `today`, names, staff
/// id, the truncated score in mode 2, the club id or −1) goes to `YEAR_AWARD::record_winners`. Out of memory: the
/// nation_awards.cpp 1276 box. Defects of the original: without any candidate the block is not freed; outside mode 2
/// the record's score dwords are never written (stack garbage in the history).
/// Original: `nation_awards_award_player_of_year_by_stats` (0x769380, nation_awards.cpp, thiscall, ret 0x24).
pub(crate) unsafe extern "thiscall" fn nation_awards_award_player_of_year_by_stats(_this: u32, today: u32, award: u32, club_nation: i32, nation: i32,
    excluded: i32, home: i32, age: u32, positions: u32, mode: u32) {
    nation_awards_award_by_stats_with(today, award, club_nation, nation, excluded, home, age, positions, mode, &mut |award, record| record_year_award(award, record));
}

/// Comparer for `nation_awards_award_player_of_year_by_stats`: the copy runs as a dry run (no record), then the
/// original; its newest year award history record must be the planned one (the scores only in mode 2).
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_award_player_of_year_by_stats(this: u32, today: u32, award: u32, club_nation: i32,
    nation: i32, excluded: i32, home: i32, age: u32, positions: u32, mode: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, i32, i32, i32, i32, u32, u32, u32)>(IDX_NATION_AWARDS_AWARD_PLAYER_OF_YEAR_BY_STATS as u32);
    let mut planned = None;
    crate::rng::pause_trace(|| nation_awards_award_by_stats_with(today, award, club_nation, nation, excluded, home, age, positions, mode,
        &mut |_, r| planned = Some(r.to_vec())));
    let unwritten: Vec<(u32, u32)> = if mode as u8 == 2 { Vec::new() } else { (0..3).map(|k| (2 + k * YEAR_RECORD_ENTRY + YEAR_RECORD_SCORE, 4)).collect() };
    let history = read_usize(read_usize(G_AWARD_MANAGER) + award_manager_consts::YEAR_AWARD_FILE);
    compare_award_record("nation_awards_award_player_of_year_by_stats", history, award + YEAR_AWARD_HISTORY_FIRST, award + YEAR_AWARD_HISTORY_LAST, planned,
        &unwritten, || o(this, today, award, club_nation, nation, excluded, home, age, positions, mode));
}

/// The qsort order of the statistics candidates by score, lowest first: −1 when `a`'s score is lower (or the two
/// cannot be ordered), 1 when higher, 0 when equal.
/// Original: `nation_awards_compare_score_ascending` (0x76a480, nation_awards.cpp, cdecl).
pub(crate) unsafe extern "C" fn nation_awards_compare_score_ascending(a: *const u32, b: *const u32) -> i32 {
    let (below, above) = stats_score_order(read_f32(a as u32 + STATS_CANDIDATE_SCORE), read_f32(b as u32 + STATS_CANDIDATE_SCORE));
    if below { // sx04b_8: the lower score first
        -1
    } else if above {
        1
    } else {
        0
    }
}

/// The qsort order of the statistics candidates by score, highest first: −1 when `a`'s score is higher, 1 when lower
/// (or the two cannot be ordered), 0 when equal.
/// Original: `nation_awards_compare_score_descending` (0x76a4b0, nation_awards.cpp, cdecl).
pub(crate) unsafe extern "C" fn nation_awards_compare_score_descending(a: *const u32, b: *const u32) -> i32 {
    let (below, above) = stats_score_order(read_f32(a as u32 + STATS_CANDIDATE_SCORE), read_f32(b as u32 + STATS_CANDIDATE_SCORE));
    covered!("sx04b_8 scores ordered");
    if above { // sx04b_8: the higher score first
        -1
    } else if below {
        1
    } else {
        0
    }
}

/// The player of the year by the season statistics (see `nation_awards_award_player_of_year_by_stats`), the record
/// going to `sink`.
pub(crate) unsafe fn nation_awards_award_by_stats_with(today: u32, award: u32, club_nation: i32, nation: i32, excluded: i32, home: i32, age: u32,
    positions: u32, mode: u32, sink: YearAwardSink) {
    let m = mode as u8;
    let mut share: f32 = if m == 5 || m == 2 { f32::from_bits(0x3c23d70a) } else { f32::from_bits(0x3f28f5c3) }; // 0.01 or 0.66
    let buf = exe::crt_malloc(read_i32(G_STAFF_COUNT).wrapping_mul(STATS_CANDIDATE_SIZE as i32) as u32);
    if buf == 0 {
        tel26_error_box(NATION_AWARDS_CPP, 0x4fc);
        return;
    }
    let (club_nation, nation, excluded, home) = (stats_filter_nation(club_nation), stats_filter_nation(nation), stats_filter_nation(excluded), stats_filter_nation(home));
    // the statistics category: 2 for mode 2, else 6 (the original pushes it in a dword whose high bytes are stack
    // leftover; get_stat reads the byte)
    let category: u32 = if m == 2 { 2 } else { 6 };
    let stats = read_usize(G_PLAYER_STATS);
    let mut count = 0u32;
    let mut i = 0i32;
    while i < read_i32(G_STAFF_COUNT) {
        let person = staff_at(i as i32);
        i += 1;
        let sheet = person.player();
        if sheet.is_null() {
            continue;
        }
        let club = person.club_job();
        let comps = read_usize(G_COMP_OBJECT_TABLE);
        if !club.is_null() && comps != 0 {
            let division = club.division().addr();
            if division == 0 || read_usize(comps + read_u32(division) as u32 * 4) == 0 { // sx04b_8: a club in a running league
                continue;
            }
        }
        let own = person.nation().addr();
        let club_nation_of = || if club.is_null() { None } else { Some(club.nation().addr()) };
        if club_nation != 0 && club_nation_of() != Some(club_nation) {
            continue;
        }
        if nation != 0 && own != nation {
            continue;
        }
        if excluded != 0 && own == excluded {
            continue;
        }
        if home != 0 && own != home && club_nation_of() != Some(home) {
            continue;
        }
        let c = buf + count * STATS_CANDIDATE_SIZE;
        write_usize(c, person.addr());
        let raw = exe::playerstats_get_stat(stats, sheet, category, mode, 6.5);
        write_f32(c + STATS_CANDIDATE_SCORE, raw as f32);
        if m == 2 && raw == 0.0 {
            continue;
        }
        let games = ftol(exe::playerstats_get_stat(stats, sheet, category, 1, 6.5)) as i16;
        write_i16(c + STATS_CANDIDATE_GAMES, games);
        if m == 3 {
            let per_game = if games > 0 { (read_f32(c + STATS_CANDIDATE_SCORE) as f64 / games as f64) as f32 } else { 0.0 };
            write_f32(c + STATS_CANDIDATE_SCORE, per_game);
        }
        if m != 2 {
            let weight = stats_reputation_weight(person.club_job());
            write_f32(c + STATS_CANDIDATE_SCORE, (weight as f64 * read_f32(c + STATS_CANDIDATE_SCORE) as f64) as f32); // sx04b_8: weighed by reputation
        }
        covered!("sx04b_8 statistics candidate");
        count += 1;
    }
    if count == 0 {
        // defect of the original: the block is not freed
        return;
    }
    exe::crt_qsort(buf, count as u32, STATS_CANDIDATE_SIZE as u32, if m == 3 { FN_STATS_SCORE_ASCENDING } else { FN_STATS_SCORE_DESCENDING });
    let mut chosen = [Staff(0); 3];
    let mut scores = [None; 3];
    let mut found = 0u32;
    let mut older = 0i32; // over the age limit: counted across the passes, never reset
    let positions = positions as u16;
    while share as f64 > 0.0 {
        let least = ftol(share as f64 * read_f32(rdata::F32_25) as f64);
        for k in 0..count {
            let c = buf + k * STATS_CANDIDATE_SIZE;
            let person = Staff(read_usize(c));
            if positions != 0 {
                let mask = exe::staff_get_natural_position_mask(person);
                // a centre back (4) who also plays full back (2) is not one
                if mask as u16 & positions == 0 || (positions == 4 && mask as u8 & 2 != 0) {
                    continue;
                }
            }
            if chosen[..found as usize].contains(&person) {
                continue;
            }
            if (read_i16(c + STATS_CANDIDATE_GAMES) as i32) < least { // sx04b_8: enough games
                continue;
            }
            if age as u8 != 0xff {
                if (person.age() as i8) > age as u8 as i8 {
                    older += 1;
                    continue;
                }
                if older < 3 {
                    continue;
                }
            }
            chosen[found as usize] = person;
            if m == 2 {
                scores[found as usize] = Some(ftol(read_f32(c + STATS_CANDIDATE_SCORE) as f64) as u32);
            }
            found += 1;
            if found == 3 {
                break;
            }
        }
        share = (share as f64 - read_f64(rdata::F64_0_1)) as f32;
        if found == 3 {
            break;
        }
    }
    exe::crt_free(buf);
    if found != 3 {
        return;
    }
    let mut record = [0u8; YEAR_RECORD_SIZE as usize];
    record[..2].copy_from_slice(&read_u16(today + cm_date::YEAR).to_le_bytes());
    for (k, &person) in chosen.iter().enumerate() {
        let club = person.club_job();
        year_record_entry(&mut record, k as u32, person, scores[k], if club.is_null() { u32::MAX } else { read_u32(club.addr()) });
    }
    sink(award, &record);
}

/// The x87 order of two f32 scores (`fcomp`): (a < b or unordered, a > b) as the original tests C0 and C0|C3.
pub(crate) fn stats_score_order(a: f32, b: f32) -> (bool, bool) {
    (a < b || a.is_nan() || b.is_nan(), a > b)
}

/// A nation record from a filter's nation id (−1 or below: none, 0).
pub(crate) unsafe fn stats_filter_nation(id: i32) -> u32 {
    if id > -1 { read_usize(G_NATION_TABLE) + id as u32 * nation::SIZE } else { 0 }
}

/// A player's statistics score weight: (his club's reputation / 500 + its division's reputation × 4) / 5, both read as
/// signed words and each division by truncation, or 1 without a club or a division; then halved (truncated).
pub(crate) unsafe fn stats_reputation_weight(club: Club) -> i32 {
    let division = if club.is_null() { 0 } else { club.division().addr() };
    let weight = if division != 0 {
        (club.reputation() as i32 / 500 + read_i16(division + competition::REPUTATION) as i32 * 4) / 5
    } else {
        1
    };
    weight as i16 as i32 / 2
}

/// A candidate of the statistics award (10 bytes): the staff record (+0), the score (f32, +4) and the games (word, +8).
pub(crate) const STATS_CANDIDATE_SIZE: u32 = 0xa;

pub(crate) const STATS_CANDIDATE_SCORE: u32 = 0x4;

pub(crate) const STATS_CANDIDATE_GAMES: u32 = 0x8;

/// The candidates' qsort orders (cdecl, at their original addresses): by score, lowest first (mode 3) or highest first.
pub(crate) const FN_STATS_SCORE_ASCENDING: u32 = 0x76a480;

pub(crate) const FN_STATS_SCORE_DESCENDING: u32 = 0x76a4b0;

/// Destroys a nation's awards: the base vtable (`NATION_AWARDS_BASE_VTABLE`) back in place; each award of the table
/// (the count re-read at each step) deleted through its virtual deleting destructor (flags 1); the table freed
/// (`exe::crt_free`); the month ratings, when there are any, their entries freed and the object deleted
/// (`exe::crt_operator_delete`). The table and ratings pointers are left as they were.
/// Original: `NationAwards::~NationAwards` (0x7682b0, nation_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn nation_awards_destruct(this: u32) {
    use nation_awards_fields as na;
    write_u32(this, NATION_AWARDS_BASE_VTABLE);
    let mut k = 0i16;
    while k < read_i16(this + na::COUNT) {
        let award = read_usize(read_usize(this + na::TABLE) + 4 * k as u32);
        if award != 0 {
            let delete: unsafe extern "thiscall" fn(u32, u32) -> u32 = core::mem::transmute((read_usize(read_usize(award) + AWARD_DELETING_DESTRUCT_SLOT)) as usize);
            delete(award, 1); // sx04b_9: each award deleted
        }
        k += 1;
    }
    let table = read_usize(this + na::TABLE);
    if table != 0 {
        exe::crt_free(table);
    }
    let ratings = read_usize(this + na::MONTH_RATINGS);
    if ratings != 0 {
        covered!("sx04b_9 nation month ratings deleted");
        let free_entries: unsafe extern "thiscall" fn(u32) = core::mem::transmute(FN_FREE_OWNED_BLOCK as usize);
        free_entries(ratings);
        exe::crt_operator_delete(ratings);
    }
}

/// Comparer for `nation_awards_destruct`: it frees the awards; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_destruct(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_NATION_AWARDS_DESTRUCT as u32)(this)
}

/// The qsort order of the team of the week candidates (11-byte records: person, club, match rating byte at +8,
/// position mask): the higher match rating first (unsigned bytes, b − a).
/// Original: `nation_awards_compare_byte_8_descending` (0x76a460, nation_awards.cpp, cdecl).
pub(crate) unsafe extern "C" fn nation_awards_compare_byte_8_descending(a: *const u32, b: *const u32) -> i32 {
    covered!("sx04b_9 team of the week ordered");
    read_u8(b as u32 + 8) as i32 - read_u8(a as u32 + 8) as i32 // sx04b_9: the higher rating first
}

/// Builds the team of the week of a competition into a team award.
///
/// Goes back week by week from today's nearest weekday 0 (`exe::date_get_nearest_weekday`) while the week is after
/// the later of 100 days ago and the award's last update (`team_award_obj::UPDATE_DATE`): the competition's fixtures
/// from three days before the week's date to it (`exe::fixture_manager_find_fixtures`); with two or more, their
/// players (`week_add_matches`); a fixture not played yet drops the candidates gathered so far. It stops once more than
/// 20 candidates are in. With none, nothing (defect of the original: a buffer allocated before the drop is not freed).
/// Otherwise the candidates sorted by grade go to the award (`week_offer_candidates`) and the buffer is freed. The
/// match record and the fixture list are the original's stack objects (built and destroyed by the game's
/// constructors).
/// Original: `nation_awards_build_team_of_the_week` (0x769c70, nation_awards.cpp, thiscall, ret 8; `this` unused).
pub(crate) unsafe extern "thiscall" fn nation_awards_build_team_of_the_week(_this: u32, comp_id: u32, award: u32) {
    let (mut start, mut week, mut week_start) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let (mut first_day, mut last_day) = ([0u8; 8], [0u8; 8]);
    let (start, week, week_start) = (start.as_mut_ptr() as u32, week.as_mut_ptr() as u32, week_start.as_mut_ptr() as u32);
    let (first_day, last_day) = (first_day.as_mut_ptr() as u32, last_day.as_mut_ptr() as u32);
    exe::date_sub_days(G_CURRENT_DATE, start, 100);
    copy_bytes(G_CURRENT_DATE, week, 8);
    exe::date_date_54a110(week_start);
    exe::date_date_54a110(first_day);
    exe::date_date_54a110(last_day);
    let mut list = [0u8; 14];
    let list = list.as_mut_ptr() as u32;
    exe::new_llist(list);
    let mut record = [0u8; MATCH_RECORD_BYTES as usize];
    let record = record.as_mut_ptr() as u32;
    exe::crt_vector_constructor_iterator(record + match_record::HOME_TEAM, match_record::SIDE_SIZE as u32, 2, MATCH_TEAM_BLOCK_CONSTRUCTOR, MATCH_TEAM_BLOCK_DESTRUCTOR);
    let mut c = WeekCandidates { buf: 0, count: 0, capacity: 0 };
    if week_date_before(start, award + team_award_obj::UPDATE_DATE) {
        copy_bytes(award + team_award_obj::UPDATE_DATE, start, 8);
    }
    exe::date_get_nearest_weekday(week, 0, week);
    let mut memory = true;
    while week_date_before(start, week) {
        covered!("sx04c_24 team of the week: a week");
        exe::date_sub_days(week, week_start, 3);
        let n = exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), read_u32(week_start), read_u32(week_start + 2), read_u32(week),
            read_u32(week + 2), u32::MAX, list, comp_id, 0xffff_fffe, u32::MAX);
        if n > 1 {
            match week_add_matches(&mut c, list, record, first_day, last_day) {
                WeekOutcome::Added => {}
                WeekOutcome::Unplayed => c.count = 0,
                WeekOutcome::OutOfMemory => {
                    memory = false;
                    break;
                }
            }
            if c.count > WEEK_CANDIDATES_ENOUGH {
                break;
            }
        }
        exe::llist_clear(list);
        let mut previous = [0u8; 8];
        exe::date_sub_weeks(week, &mut previous, 1);
        copy_bytes(previous.as_ptr() as u32, week, 8);
    }
    if memory && c.count != 0 {
        covered!("sx04c_24 team of the week built");
        week_offer_candidates(award, &c, first_day, last_day, week);
        if c.buf != 0 {
            exe::crt_free(c.buf);
        }
    }
    exe::crt_vector_destructor_iterator(record + match_record::HOME_TEAM, match_record::SIDE_SIZE as u32, 2, MATCH_TEAM_BLOCK_DESTRUCTOR);
    let llist_drop: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(FN_LLIST_DESTRUCTOR_LLIST as usize);
    llist_drop(list);
}

/// Comparer for `nation_awards_build_team_of_the_week`: side by side over the team award (`team_award_obj::SIZE`
/// bytes: the selection, the substitutes and the dates); it counts the builds for the nations' comparers
/// (`TEAM_OF_THE_WEEK_BUILDS`).
pub(crate) unsafe extern "thiscall" fn compare_nation_awards_build_team_of_the_week(this: u32, comp_id: u32, award: u32) {
    TEAM_OF_THE_WEEK_BUILDS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_NATION_AWARDS_BUILD_TEAM_OF_THE_WEEK as u32);
    let (_, _, equal, a, b) = crate::comparison::side_by_side(&[(award as usize as u32, team_award_obj::SIZE as u32 as usize as u32)], || o(this, comp_id, award),
        || nation_awards_build_team_of_the_week(this, comp_id, award));
    SCOREBOARD.record(equal, || format!("nation_awards_build_team_of_the_week(comp {}, award {:#x}) {:?}", comp_id, award, first_differences(&a, &b)));
}

/// Whether date `a` comes before date `b` as the original compares them: the year words unsigned, then the day words
/// signed.
pub(crate) unsafe fn week_date_before(a: u32, b: u32) -> bool {
    let (ya, yb) = (read_u16(a + cm_date::YEAR), read_u16(b + cm_date::YEAR));
    ya < yb || ya == yb && read_i16(a) < read_i16(b)
}

/// The matches of the week in `list` (already filled): for each fixture, its match record (`fixture::MATCH_STATS_SLOT`
/// −1 or a record that cannot be read: `WeekOutcome::Unplayed`); the first fixture's date becomes `first_day` and
/// `last_day`, a later fixture on another day becomes `last_day`; then both sides' players
/// (`week_add_side`).
pub(crate) unsafe fn week_add_matches(c: &mut WeekCandidates, list: u32, record: u32, first_day: u32, last_day: u32) -> WeekOutcome {
    write_usize(list + llist::CURSOR, read_usize(list + llist::HEAD));
    let mut fixture = exe::llist_get_next(list);
    let mut k = 0;
    while fixture != 0 {
        let slot = read_i32(fixture + fixture::MATCH_STATS_SLOT);
        if slot == -1 || exe::match_stats_read_match_record(read_usize(G_MATCH_STATS), slot as u32, record) == 0 {
            return WeekOutcome::Unplayed;
        }
        let (day, year) = (read_u16(fixture + fixture::DAY) as u32, read_u16(fixture + fixture::YEAR) as u32);
        if k == 0 {
            exe::new_date(first_day, day, year);
            copy_bytes(first_day, last_day, 8);
        }
        if day as i32 != read_i16(last_day) as i32 {
            exe::new_date(last_day, day, year);
        }
        for side in 0..2 {
            if !week_add_side(c, record, fixture, side) {
                return WeekOutcome::OutOfMemory;
            }
        }
        k += 1;
        fixture = exe::llist_get_next(list);
    }
    WeekOutcome::Added
}

/// Copies `n` bytes from `from` to `to` (the original's `Date::operator=`).
pub(crate) unsafe fn copy_bytes(from: u32, to: u32, n: u32) {
    for i in 0..n {
        write_u8(to + i, read_u8(from + i));
    }
}

/// Offers the sorted candidates to the award: the selection cleared (`team_award_clear_selection`), the substitutes
/// (`team_award_obj::SUBSTITUTES`) those its club competition names (`League::substitutes_named`, 3 without one), each
/// candidate in order (`team_award_add_candidate` with the person, the club, the grade as a float and the position;
/// all of them, whatever the award answers) and the period dates (`team_award_set_dates`: the first and last match
/// days and the week's date).
pub(crate) unsafe fn week_offer_candidates(award: u32, c: &WeekCandidates, first_day: u32, last_day: u32, week: u32) {
    exe::crt_qsort(c.buf, c.count as u32, WEEK_CANDIDATE_SIZE as u32, FN_WEEK_CANDIDATES_ORDER);
    team_award_clear_selection(award);
    let mut substitutes = 3u8;
    let table = read_usize(G_COMP_OBJECT_TABLE);
    let comp_id = read_usize(award + award_base::CLUB_COMP);
    if table != 0 && comp_id != 0 {
        let comp = League(read_usize(table + read_u32(comp_id) as u32 * 4));
        if !comp.is_null() {
            substitutes = comp.substitutes_named();
        }
    }
    write_u8(award + team_award_obj::SUBSTITUTES, substitutes);
    for k in 0..c.count {
        let entry = c.buf + k * WEEK_CANDIDATE_SIZE;
        team_award_add_candidate(award, staff_at(read_i32(entry) as i32).addr(), read_usize(entry + 4), read_u8(entry + 8) as f32, read_u16(entry + 9));
    }
    team_award_set_dates(award, first_day, last_day, week);
}

/// Adds the players of one side of a played match to the candidates: the starting eleven and the substitutes who came
/// on (`match_record_row::MINUTE_ON` not 0xff), each with a staff id and a player id (not −1) and a staff id not above
/// the staff count (`G_STAFF_COUNT`, compared signed: an id equal to the count gets in, defect of the original). Each
/// takes the side's club (`fixture::HOME_CLUB` or `AWAY_CLUB`), his match grade and his position: the formation slot's
/// word for the eleven (`match_record_team::FORMATION_X`, read as the slot's position mask), the natural position
/// mask for a substitute with a player record (`exe::staff_get_natural_position_mask`, else 0). The buffer grows by
/// 200; out of memory, the nation_awards.cpp 1960 box and `false` (the old buffer is lost, as in the original).
pub(crate) unsafe fn week_add_side(c: &mut WeekCandidates, record: u32, fixture: u32, side: u32) -> bool {
    let team = record + match_record::HOME_TEAM + side * match_record::SIDE_SIZE;
    let club = read_usize(fixture + if side == 0 { fixture::HOME_CLUB } else { fixture::AWAY_CLUB });
    for slot in 0..20 {
        let row = record + match_record::ROW_STAFF_ID + side * match_record::SIDE_SIZE + slot * match_record_row::SIZE;
        if slot > 10 && read_u8(row + match_record_row::MINUTE_ON) == 0xff {
            continue;
        }
        let id = read_i32(row + match_record_row::STAFF_ID);
        if id == -1 || read_i32(row + match_record_row::PLAYER_ID) == -1 || id > read_i32(G_STAFF_COUNT) {
            continue;
        }
        if c.count == c.capacity {
            c.capacity += WEEK_CANDIDATES_STEP;
            let bytes = (c.capacity * WEEK_CANDIDATE_SIZE) as u32;
            c.buf = if c.buf != 0 { exe::crt_realloc(c.buf, bytes) } else { exe::crt_malloc(bytes) };
            if c.buf == 0 {
                show_error_at(NATION_AWARDS_SOURCE_FILE, 0x7a8);
                return false;
            }
        }
        let entry = c.buf + c.count * WEEK_CANDIDATE_SIZE;
        write_i32(entry, id);
        write_usize(entry + 4, club);
        write_u8(entry + 8, read_u8(row + match_record_row::MATCH_GRADE));
        let position = if slot < 11 {
            read_u16(team + match_record_team::FORMATION_X + 2 * slot)
        } else {
            let person = staff_at(id as i32);
            if (person.player().addr() as u32) != 0 { exe::staff_get_natural_position_mask(person) as u16 } else { 0 }
        };
        write_u16(entry + 9, position);
        c.count += 1;
    }
    true
}

/// The destructor of a block owner (0x58e330, thiscall): frees the block at +0 when there is one (the month ratings'
/// entries).
pub(crate) const FN_FREE_OWNED_BLOCK: u32 = 0x58e330;

/// An award's virtual deleting destructor (slot 0: thiscall(flags)).
pub(crate) const AWARD_DELETING_DESTRUCT_SLOT: u32 = 0x0;

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\nation_awards.cpp" (the error box of the team of the week).
pub(crate) const NATION_AWARDS_SOURCE_FILE: u32 = 0xa5b26c;

/// A team of the week candidate (11 bytes): the person id (+0), the club pointer (+4), the match grade (+8) and the
/// position mask (+9, word); the buffer grows by 200 candidates.
pub(crate) const WEEK_CANDIDATE_SIZE: u32 = 11;

pub(crate) const WEEK_CANDIDATES_STEP: u32 = 200;

/// The players a team of the week needs before it stops going back a week (more than 20).
pub(crate) const WEEK_CANDIDATES_ENOUGH: u32 = 20;

/// The qsort order of the candidates: the higher match grade first (`nation_awards_compare_byte_8_descending`).
pub(crate) const FN_WEEK_CANDIDATES_ORDER: u32 = 0x76a460;

/// A match record as `Match_Stats::read_match_record` fills it: 0x11f bytes, the two team blocks
/// (`match_record::SIDE_SIZE` each), built and destroyed by the game's team block constructor and destructor, and the
/// saved events (`match_record::EVENT_LOG`), 0x11 bytes to the end.
pub(crate) const MATCH_RECORD_BYTES: u32 = match_record::EVENT_LOG + 0x11;

pub(crate) const MATCH_TEAM_BLOCK_CONSTRUCTOR: u32 = 0x453c30;

/// The candidates' buffer: the pointer (`exe::crt_malloc`/`exe::crt_realloc`, 0 none), how many it holds and its
/// capacity.
pub(crate) struct WeekCandidates {
    pub(crate) buf: u32,
    pub(crate) count: u32,
    pub(crate) capacity: u32,
}

/// What the matches of one week gave: the candidates were added (or there were not enough fixtures), a fixture is
/// not played yet (the candidates are dropped), or memory ran out.
pub(crate) enum WeekOutcome {
    Added,
    Unplayed,
    OutOfMemory,
}
