use super::*;

/// True when the club is run by a human manager (News::club_has_human_manager on G_NEWS).
pub(crate) unsafe fn cup_has_human_manager(club: usize) -> bool {
    exe::news_club_has_human_manager(read_usize(G_NEWS), club) != 0
}

/// Moves a fixture's date to tomorrow if it is not after today, then adds the fixture to the fixture calendar.
///
/// The fixture date (+0x2a day, +0x28 year, from the dwords the original routine pushes: 0x549ef0 push year; push day;
/// lea ecx, local -> thiscall, ret 8) that is not after today ([0xae2c90]: unsigned year, signed day) becomes tomorrow
/// (`exe::date_add_days`: push 1; push output; mov ecx, 0xae2c90 -> thiscall(date, output, n), ret 8); and the fixture goes to the
/// calendar (`add_fixture`: push 1; push &fixture; ecx = [0xae2a58] -> thiscall, ret 8).
pub(crate) unsafe fn add_fixture_to_calendar(p: Fixture) {
    let (mut t, mut out) = ([0u8; 8], [0u8; 8]);
    let f = exe::new_date(t.as_mut_ptr() as usize, read_usize(p.addr() + fixture::DAY) as u32, read_usize(p.addr() + fixture::YEAR) as u32);
    let (hd, ha) = (read_i16(G_CURRENT_DATE), read_i16(G_CURRENT_DATE_YEAR) as u16);
    let fa = read_i16(f + 2) as u16;
    let before = ha < fa || (ha == fa && hd < read_i16(f));
    if !before {
        let s = out.as_mut_ptr() as usize;
        exe::date_add_days(G_CURRENT_DATE, s, 1);
        p.set_day(read_i16(s) as u16);
        p.set_year(read_i16(s + 2) as u16);
    }
    exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), p, 1);
}

/// Creates the fixture of a tie (or only marks it as deferred): competition, round, rules, clubs, date (tomorrow if
/// already past), slot, stadium and calendar; the news to human managers; in a two-legged round, the second leg
/// `cup_round::LEG_GAP_DAYS` days later with home and away swapped. Convention: thiscall, ret `0xc`, `Cup.cpp`, SEH
/// frame with no destructor on the normal path (the local dates and news item). `create_tie_fixtures(round, tie,
/// adiar)` (`adiar`: defer), called from the round set-up (`0x51c800`) and from the competition screen. Tie −1: the
/// first tie of the round with `cup_tie::FIXTURE_STATE` = 1 (defer) or 2 (create); none: 0. Defer: flag 2. Create: flag
/// 3; with a team missing (`+0`/`cup_tie::AWAY_TEAM` = −1), the news of the pending tie (`exe::cup_post_draw_news`:
/// push tie; push round; mov ecx, esi -> thiscall, ret 8). Otherwise the fixture is built in a local of `0x4f` bytes:
/// the competition (`set_competition`) and the id (`+0`, −1 if none), −1 at `set_match_stats_slot`, the cup year
/// (`year()`) at `set_season_year`, `stage_label()` at `set_round_prefix`; from the round (`0x68` bytes at `+0xa3`) the
/// code `cup_round::ROUND_CODE` (`+3` in a two-legged round, `cup_round::LEGS` = 2) at `set_round_name`,
/// `cup_round::ROUND_NUMBER` at `set_round_number`, `cup_round::DRAW_RULES` at `set_round_draw_rules`, the rules
/// `cup_round::TIE_RULES` at `set_tie_rules` (with no second leg and with `0x800`: `0x1000` if the level (`+4` of the
/// team) of the home team is not lower than the away team's, otherwise `0x800`), `cup_round::MATCH_CATEGORY` at
/// `set_category`; the league (`stage_index()`) at `set_stage_index`, the flags (`0xff`, 1, 0), the cup's virtual
/// `comp_vtable::SET_FIXTURE_SUBSTITUTES` (push &fixture; mov ecx, esi), bit `0x400` of `+0x4d` (no second leg and
/// `cup_round::SINGLE_LEG_FLAG` > 0), the clubs (`set_home_club`, `set_away_club`) and ids (`set_home_club_id`,
/// `set_away_club_id`; −1 with no club), the date (day `cup_round::DAY`, year `cup_round::YEAR_OFFSET` + the cup's),
/// the slot `cup_round::TIME_SLICE`, the date of the next round (`cup_round::DAY + 0x68`/`cup_round::YEAR_OFFSET +
/// 0x68`; 0 in the last one), the stadium (`FN_STADIUM_SET_FIXTURE_VENUE`: push `venue_stadium_id()` of the cup; push
/// &fixture; push `cup_round::VENUE_VALUE`; mov ecx, `G_STADIUM` -> thiscall, ret `0xc`) and the calendar
/// (add_fixture_to_calendar). With a human manager at either club and without `tie_rules::FIXED_DATES` in
/// `cup_round::TIE_RULES`, news item `0x14` goes to both. In a two-legged round, with the cup still in
/// `G_COMP_OBJECT_TABLE`: the second leg `cup_round::LEG_GAP_DAYS` days later (`exe::new_date`, `exe::date_add_days`,
/// `exe::date_operator_3d`), code `+4`, the slot by the day of the week (`FN_DATE_GET_WEEKDAY`: Saturday or Sunday 1,
/// otherwise 2), home and away swapped, the stadium and the calendar. Returns 1.
/// Original: `Cup::create_tie_fixtures` (0x51cb90, Cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn create_tie_fixtures(this: usize, round: u32, tie: u32, adiar: u32) -> u32 {
    let this = Cup(this);
    let id = read_usize(read_usize(this.addr() + 4));
    let ri = round as i16 as i32;
    let (mut k, mut adiar) = (tie, adiar);
    if tie as i16 == -1 {
        let n = read_i16(round_entry(this, ri) + cup_round::TIES);
        let mut i: u32 = 0;
        loop {
            if (i as i16) >= n {
                return 0;
            }
            let m = read_u8(tie_of_round(this, ri, i as i16 as i32) + cup_tie::FIXTURE_STATE);
            if m == 1 {
                adiar = 1;
                break;
            }
            if m == 2 {
                adiar = 0;
                break;
            }
            i = i.wrapping_add(1);
        }
        k = i;
        if k as i16 == -1 {
            return 0;
        }
    }
    let t = tie_of_round(this, ri, k as i16 as i32);
    if adiar != 0 {
        write_u8(t + cup_tie::FIXTURE_STATE, 2);
        return 1;
    }
    write_u8(t + cup_tie::FIXTURE_STATE, 3);
    if read_i16(t) == -1 || read_i16(t + cup_tie::AWAY_TEAM) == -1 {
        exe::cup_post_draw_news(this, round, k);
        return 1;
    }
    let mut buf = [0u8; 0x50];
    let p = Fixture(buf.as_mut_ptr() as usize);
    let comp = read_usize(this.addr() + 4);
    if comp != 0 {
        p.set_competition(Competition(comp));
        write_usize(p.addr(), read_usize(comp));
    } else {
        write_usize(p.addr(), usize::MAX);
        p.set_competition(Competition(0));
    }
    p.set_season_year(this.year() as u16);
    p.set_round_prefix((this.stage_label() as u16) as i16);
    let e = round_entry(this, ri);
    let mut code = read_i16(e + cup_round::ROUND_CODE);
    if read_u8(e + cup_round::LEGS) == 2 {
        code = code.wrapping_add(3);
    }
    p.set_round_name((code as u16) as i16);
    p.set_round_number((read_i16(e + cup_round::ROUND_NUMBER) as u16) as i16);
    p.set_category(read_u8(e + cup_round::MATCH_CATEGORY));
    p.set_round_draw_rules(read_i16(e + cup_round::DRAW_RULES) as u16);
    // simplification: the original does and 0xf4ff on the word +0x4d of a meaningless local (the +0x4d and bits 2, 4..7 of
    // +0x4e keep the stack leftovers) and does not write +4, +0x18, +0x2e, +0x2f, +0x3c before the stadium: here, zero
    p.set_tie_rules(read_i16(e + cup_round::TIE_RULES) as u16);
    for x in [0x43usize, 0x44, 0x4b, 0x4c, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a] {
        write_u8(p.addr() + x, 0xff);
    }
    p.set_match_stats_slot(usize::MAX);
    p.set_stage_index(this.stage_index());
    p.set_home_result_mark((result_mark::NONE) as i8);
    p.set_away_result_mark((result_mark::NONE) as i8);
    p.set_stage(0xff);
    p.set_home_side_mark(1);
    p.set_away_side_mark((1) as i8);
    if (read_u8(e + cup_round::LEGS) as i8) < 2 && (p.tie_rules() as i16) as u16 & 0x800 != 0 {
        let nc = read_u8(cup_team_entry(this, read_i16(t)) + 4) as i8;
        let nf = read_u8(cup_team_entry(this, read_i16(t + cup_tie::AWAY_TEAM)) + 4) as i8;
        p.set_tie_rules(if nc >= nf { 0x1000 } else { 0x800 });
    }
    let virtual_7c: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_FIXTURE_SUBSTITUTES));
    virtual_7c(this.addr(), p.addr());
    let e = round_entry(this, ri);
    if (read_u8(e + cup_round::LEGS) as i8) < 2 && (read_u8(e + cup_round::SINGLE_LEG_FLAG) as i8) > 0 {
        p.set_flags(p.flags() | 4);
    } else {
        p.set_flags(p.flags() & !4);
    }
    let t = tie_of_round(this, ri, k as i16 as i32);
    let (lc, lf) = (read_i16(t), read_i16(t + cup_tie::AWAY_TEAM)); // cqc5: the first-leg sides
    let home = read_usize(cup_team_entry(this, lc));
    p.set_home_club(Club(home));
    p.set_home_club_id(if home != 0 { read_usize(home) } else { usize::MAX });
    let away = read_usize(cup_team_entry(this, lf));
    p.set_away_club(Club(away));
    p.set_away_club_id(if away != 0 { read_usize(away) } else { usize::MAX });
    let year_cup = this.year();
    p.set_year((read_u8(e + cup_round::YEAR_OFFSET) as i8 as i16).wrapping_add(year_cup) as u16);
    p.set_day(read_i16(e + cup_round::DAY) as u16); // cqc5: the first-leg day
    p.set_time_slice(read_u8(e + cup_round::TIME_SLICE));
    if ri < this.round_count() as i32 - 1 {
        p.set_next_round_day(read_i16(e + cup_round::DAY + 0x68) as u16);
        p.set_next_round_year((read_u8(e + cup_round::YEAR_OFFSET + 0x68) as i8 as i16).wrapping_add(this.year()) as u16);
    } else {
        p.set_next_round_day(0);
        p.set_next_round_year(0);
    }
    let stadium: unsafe extern "thiscall" fn(usize, usize, usize, usize) -> u32 = core::mem::transmute(FN_STADIUM_SET_FIXTURE_VENUE);
    stadium(read_usize(G_STADIUM), read_usize(e + cup_round::VENUE_VALUE), p.addr(), this.venue_stadium_id());
    covered!("cqc_5 tie match");
    add_fixture_to_calendar(p);
    let (home, away) = (p.home_club(), p.away_club());
    if (cup_has_human_manager(home.addr()) || cup_has_human_manager(away.addr())) && read_i16(round_entry(this, ri) + cup_round::TIE_RULES) as u16 & (tie_rules::FIXED_DATES as u16) == 0 {
        let mut news = [0u32; 0x38];
        let n = news.as_mut_ptr() as usize;
        exe::new_newsitem(n, 0x14, 0);
        exe::newsitem_set_slot(n, 0, read_usize(read_usize(this.addr() + 4)) as u32);
        exe::newsitem_set_slot(n, 1, this.stage_label() as i32 as u32);
        exe::newsitem_set_slot(n, 2, read_i16(round_entry(this, ri) + 7) as i32 as u32);
        exe::newsitem_set_slot(n, 5, (read_u8(round_entry(this, ri) + cup_round::LEGS) == 2) as u32);
        exe::newsitem_set_slot(n, 6, p.stadium_id() as u32);
        exe::newsitem_set_slot(n, 7, (p.day() as i16) as u16 as u32);
        exe::newsitem_set_slot(n, 8, (p.year() as i16) as u16 as u32);
        if cup_has_human_manager(home.addr()) {
            exe::newsitem_set_slot(n, 3, p.home_club_id() as u32);
            exe::newsitem_set_slot(n, 4, p.away_club_id() as u32);
        } else {
            exe::newsitem_set_slot(n, 3, p.away_club_id() as u32);
            exe::newsitem_set_slot(n, 4, p.home_club_id() as u32);
        }
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, home);
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, away);
    }
    let e = round_entry(this, ri);
    if read_usize(read_usize(G_COMP_OBJECT_TABLE) + id * 4) == 0 || read_u8(e + cup_round::LEGS) != 2 {
        return 1;
    }
    covered!("cqc_5 return leg");
    if (read_u8(e + cup_round::SINGLE_LEG_FLAG) as i8) < 1 {
        p.set_flags(p.flags() & !4);
    } else {
        p.set_flags(p.flags() | 4);
    }
    p.set_round_name((read_i16(e + cup_round::ROUND_CODE).wrapping_add(4) as u16) as i16);
    let week: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_DATE_GET_WEEKDAY);
    let (mut a, mut s, mut c, mut x) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8]);
    let pa = a.as_mut_ptr() as usize;
    // simplification: the original pushes the day and the year in registers with leftovers in the high 16 bits; 0x549ef0 only reads the
    // palavras
    exe::new_date(pa, read_i16(e + cup_round::DAY) as u16 as u32, (read_u8(e + cup_round::YEAR_OFFSET) as i8 as i16).wrapping_add(this.year()) as u16 as u32);
    let r = exe::date_add_days(pa, s.as_mut_ptr() as usize, read_u8(e + cup_round::LEG_GAP_DAYS) as u32);
    exe::date_operator_3d(pa, c.as_mut_ptr() as usize, r);
    p.set_year(read_i16(pa + 2) as u16);
    p.set_day(read_i16(pa) as u16);
    let day = exe::new_date(x.as_mut_ptr() as usize, read_usize(pa) as u32, read_usize(pa + 2) as u32);
    let sd = week(day) as i16;
    p.set_time_slice(if sd == 5 || sd == 6 { 1 } else { 2 });
    let (c1, c2, i1, i2) = (p.home_club(), p.away_club(), p.home_club_id(), p.away_club_id()); // cqc5: the second-leg sides
    p.set_flags(p.flags() & 0xf4);
    p.set_away_club(c1);
    p.set_home_club_id(i2);
    p.set_away_club_id(i1);
    p.set_home_club(c2);
    let e = round_entry(this, ri);
    stadium(read_usize(G_STADIUM), read_usize(e + cup_round::VENUE_VALUE), p.addr(), this.venue_stadium_id());
    add_fixture_to_calendar(p);
    1
}

/// (year, day of year) + n days, rolling over 365/366-day years.
pub(crate) fn add_days_to_day_year((year, day): (i32, i32), n: i32) -> (i32, i32) {
    let (mut a, mut d) = (year, day + n);
    loop {
        let t = if crate::date::is_leap_year(a as u16) == 1 { 366 } else { 365 };
        if d < t {
            return (a, d);
        }
        d -= t;
        a += 1;
    }
}

/// Counts the club's (id) fixtures in the competition from today up to (year, day), for the comparer.
///
/// Uses `0x5acbe0` (FixtureManager::find_fixtures) with a null list and any type `0xfe` and side `0xff`. The window
/// must not go past where `0x5aa680` can place new fixtures + 14 days: the search creates the block of any missing year
/// (`0x5abf10`).
pub(crate) unsafe fn club_fixtures_until(club: u32, comp: u32, (year, day): (i32, i32)) -> u32 {
    let find: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, usize, u32, u32, u32) -> u32 =
        core::mem::transmute(FN_FIXTURE_MANAGER_FIND_FIXTURES);
    find(read_usize(G_FIXTURE_MANAGER), read_i16(G_CURRENT_DATE) as u16 as u32, read_i16(G_CURRENT_DATE_YEAR) as u16 as u32, day as u32, year as u32, club, 0,
        comp, 0xfe, 0xff) & 0xffff
}

/// Posts news item `0x26` for a tie with an undecided team: the cup, the round and the possible teams, to the managers
/// of each club. Convention: thiscall, ret 8, `Cup.cpp`, SEH frame with no destructor on the normal path (the local
/// news item). `post_draw_news(round, tie)`, called only from `0x51cb90`. With both teams decided, or a round (`0x68`
/// bytes at `+0xa3`) with fewer than 2 ties (`cup_round::TIES`): nothing. Each side with no team (`+0`/`away_team()` =
/// −1) comes from its source tie (round `home_link_round()`/`away_link_round()`, tie
/// `home_link_tie()`/`away_link_tie()`; with no source or with a team missing there: nothing): the two possible clubs;
/// with a team, its club (`+0xa7`, 6 bytes). News item `0x26`: 0 = the cup id, 1 = `stage_label()`, 2 = the round code
/// (`+7`), 3/4 = the home team and −1 or the two possible ones, 5/6 = the away team and −1 or the two possible ones;
/// sent to the managers of each of its clubs (`exe::news_send_to_club_manager`: push club; push &news; mov ecx,
/// `G_NEWS` -> thiscall, ret 8; the possible ones only if not null).
/// Original: `Cup::post_draw_news` (0x522950, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_draw_news(this: usize, round: u32, tie: u32) {
    let this = Cup(this);
    let ri = round as i16 as i32;
    let t = CupTie(tie_of_round(this, ri, tie as i16 as i32));
    let (mut a1, mut a2, mut b1, mut b2, mut home) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let h = read_i16(t.addr());
    if h != -1 && t.away_team() != -1 {
        return;
    }
    if read_i16(round_entry(this, ri) + cup_round::TIES) < 2 {
        return;
    }
    if h == -1 {
        let r2 = t.home_link_round();
        if r2 == -1 {
            return;
        }
        let o = tie_of_round(this, r2 as i32, t.home_link_tie() as i32);
        let (x, y) = (read_i16(o), read_i16(o + 2));
        if x == -1 || y == -1 {
            return;
        }
        a1 = read_usize(cup_team_entry(this, x));
        a2 = read_usize(cup_team_entry(this, y));
    } else {
        home = read_usize(cup_team_entry(this, h));
    }
    let away;
    let v = t.away_team();
    if v == -1 {
        let r2 = t.away_link_round();
        if r2 == -1 {
            return;
        }
        let o = tie_of_round(this, r2 as i32, t.away_link_tie() as i32);
        let (x, y) = (read_i16(o), read_i16(o + 2));
        if x == -1 || y == -1 {
            return;
        }
        b1 = read_usize(cup_team_entry(this, x));
        b2 = read_usize(cup_team_entry(this, y));
        away = 0;
    } else {
        away = read_usize(cup_team_entry(this, v));
    }
    covered!("cqc_5 pending tie");
    let mut noticia = [0u32; 0x38];
    let n = noticia.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x26, 0);
    exe::newsitem_set_slot(n, 0, read_usize(read_usize(this.addr() + 4)) as u32);
    exe::newsitem_set_slot(n, 1, this.stage_label() as i32 as u32);
    exe::newsitem_set_slot(n, 2, read_i16(round_entry(this, ri) + 7) as i32 as u32);
    if home != 0 {
        exe::newsitem_set_slot(n, 3, read_usize(home) as u32);
        exe::newsitem_set_slot(n, 4, u32::MAX);
    } else {
        exe::newsitem_set_slot(n, 3, read_usize(a1) as u32);
        exe::newsitem_set_slot(n, 4, read_usize(a2) as u32);
    }
    if away != 0 {
        exe::newsitem_set_slot(n, 5, read_usize(away) as u32);
        exe::newsitem_set_slot(n, 6, u32::MAX);
    } else {
        exe::newsitem_set_slot(n, 5, read_usize(b1) as u32);
        exe::newsitem_set_slot(n, 6, read_usize(b2) as u32);
    }
    let news = read_usize(G_NEWS);
    if home != 0 {
        exe::news_send_to_club_manager(news, n, home);
    } else {
        if a1 != 0 {
            exe::news_send_to_club_manager(news, n, a1);
        }
        if a2 != 0 {
            exe::news_send_to_club_manager(news, n, a2);
        }
    }
    if away != 0 {
        exe::news_send_to_club_manager(news, n, away);
    } else {
        if b1 != 0 {
            exe::news_send_to_club_manager(news, n, b1);
        }
        if b2 != 0 {
            exe::news_send_to_club_manager(news, n, b2);
        }
    }
}

/// Takes the teams out of round `r`'s ties into the 7-byte draw array (team at +0, link at +2/+4, level at +6), as in
/// `sort_round_teams` and `check_round_teams_for_nation`.
///
/// The home team (+0, with +0xe/+0xa) and the away team (+2, with +0x10/+0xc) are taken. With a team, the entry gets
/// the team's level (+4 of the team; the seed), `com_time(vaga)` runs while the slot is still intact, and the slot
/// becomes −2 (free); with no team (−1), the entry is −1 with 0xff as the level (the rest of the entry stays as it
/// was).
///
/// Returns how many entries were written (the 32-bit count, used as 16 bits).
pub(crate) unsafe fn take_round_teams(cup: usize, r: i32, array: usize, mut with_team: impl FnMut(usize)) -> i32 {
    let mut n: i32 = 0;
    let mut k: i32 = 0;
    while (k as i16) < read_i16(round_entry(Cup(cup), r) + cup_round::TIES) {
        for (side, ligado, jogo) in [(0usize, 0xeusize, 0xausize), (2, 0x10, 0xc)] {
            let t = tie_of_round(Cup(cup), r, k as i16 as i32);
            let e = index_addr(array, n as i16 as i32, 7);
            n = n.wrapping_add(1);
            let team = read_i16(t + side);
            if team != -1 {
                write_u16(e, team as u16);
                write_u16(e + 2, read_i16(t + ligado) as u16);
                write_u16(e + 4, read_i16(t + jogo) as u16);
                write_u8(e + 6, read_u8(cup_team_entry(Cup(cup), team) + 4)); // the team’s seed
                with_team(t + side);
                write_u16(t + side, 0xfffe);
            } else {
                write_u16(e, 0xffff);
                write_u8(e + 6, 0xff);
            }
        }
        k += 1;
    }
    n
}

/// Puts entry `e` of the draw vector into tie `cur` of round `r`.
///
/// It goes to the home side (`+0`, `+0xe`, `+0xa`) or the away side (`+2`, `+0x10`, `+0xc`). With a link (`+2` of the
/// entry ≠ −1), the linked tie in the next round receives the round (`+0x12`), the drawn tie (`+6`) and the side (`+8`:
/// 1 home, 0 away).
pub(crate) unsafe fn place_team_in_tie(cup: usize, r: i32, round: u32, e: usize, cur: i32, home: bool) {
    let t = tie_of_round(Cup(cup), r, cur as i16 as i32);
    let (side, ligado, jogo) = if home { (0usize, 0xeusize, 0xausize) } else { (2, 0x10, 0xc) };
    write_u16(t + side, read_i16(e) as u16);
    write_u16(t + ligado, read_i16(e + 2) as u16);
    write_u16(t + jogo, read_i16(e + 4) as u16);
    let next = read_i16(e + 2);
    if next != -1 {
        let v = CupTie(tie_of_round(Cup(cup), next as i32, read_i16(e + 4) as i32));
        v.set_feeder_round(round as u16);
        v.set_feeder_tie(cur as u16);
        v.set_feeder_side(home as u16);
    }
}

/// True when cup teams a and b both have clubs of the same nation (+0x53).
pub(crate) unsafe fn teams_same_nation(cup: usize, a: i16, b: i16) -> bool {
    let c1 = Club(read_ptr(cup_team_entry(Cup(cup), a)));
    if c1.is_null() {
        return false;
    }
    let c2 = Club(read_ptr(cup_team_entry(Cup(cup), b)));
    !c2.is_null() && (c2.nation().addr() as u32) == (c1.nation().addr() as u32)
}

/// Advances the circular walk over a round's ties, switching to the second pass and then the rule fallback; false when
/// exhausted (error box).
pub(crate) unsafe fn next_tie_step(cup: usize, r: i32, cur: &mut i32, start: i16, second: &mut bool, rule: &mut bool) -> bool {
    *cur = cur.wrapping_add(1);
    if (*cur as i16) >= read_i16(round_entry(Cup(cup), r) + cup_round::TIES) {
        *cur = 0;
    }
    if *cur as i16 == start {
        if !*second {
            *second = true;
        } else if *rule {
            *rule = false;
        } else {
            return false;
        }
    }
    true
}

/// The round draw by seeding (round rule `0x400`): the teams leave the ties, are sorted by seed (highest first), and
/// each goes to a drawn tie. `sort_round_teams(cup, round)`. 1) It takes the teams out of the ties into an array of
/// 7-byte entries (`exe::crt_malloc` of 7 × slots `cup_round::TEAMS`; out of memory, the box of line `0xbf8` and the
/// game stops), each with its seed (`+4` of the team). 2) Sorts by seed, highest first (`exe::crt_qsort` with
/// `0x51ebc0`). 3) Each entry with a team (up to the first without one, level `0xff`) goes to a drawn tie
/// (`exe::utils_random` over the ties), moving round in a circle: on the first pass, only ties with both slots empty (<
/// 0): with both free (−2), the drawn side (`exe::utils_random(2)` ≠ 0: home); only home free: home; only away free:
/// away. From the second pass on (the flag is never reset to zero), any free slot, but with round rule 4
/// (`draw_rules::SEPARATE_NATIONS` of `cup_round::DRAW_RULES`) a free home slot is not allowed when the away team of
/// the tie is from the same nation, and a free away slot is not allowed when the home team is; after going all the way
/// round again, the nation rule is dropped (also for the following entries) and, without it, the box of line `0xcff`
/// and it exits. Frees the array (`exe::crt_free`).
/// Original: `Cup::sort_round_teams` (0x51d2d0, Cup.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn sort_round_teams(cup: usize, round: u32) {
    let r = round as i16 as i32;
    // the four: push n; add esp, 4 (malloc and random roll) / push p; add esp, 4 (free) / 4 pushes; add esp, 0x10 (qsort) -> cdecl
    let array = exe::crt_malloc((read_i16(round_entry(Cup(cup), r) + cup_round::TEAMS) as i32).wrapping_mul(7) as u32);
    if array == 0 {
        fatal_memory_error_box(0xbf8, 0x9b56dc); // "CUP::sort_round_teams() : Cannot allocate memory"
    }
    let mut nation = read_u8(round_entry(Cup(cup), r) + cup_round::DRAW_RULES) & (draw_rules::SEPARATE_NATIONS as u8) != 0; // rule 4 (+0xb) of the round
    let n = take_round_teams(cup, r, array, |_| {}) as i16;
    covered!("cqb_11 sorts by seed");
    exe::crt_qsort(array, (n as i32) as u32, 7, 0x51ebc0); // cqb11: by seed, highest first
    let mut second = false;
    let mut j: i16 = 0;
    while j < n {
        let e = index_addr(array, j as i32, 7);
        if read_u8(e + 6) == 0xff {
            break;
        }
        let s = exe::utils_random(read_i16(round_entry(Cup(cup), r) + cup_round::TIES) as i32);
        let start = s as i16;
        let mut cur = s;
        let home = loop {
            let t = tie_of_round(Cup(cup), r, cur as i16 as i32);
            let (home_team, away_team) = (read_i16(t), read_i16(t + 2));
            let mut side: Option<bool> = None;
            if second {
                let w0 = read_i16(e);
                let free = home_team == -2 && !(nation && w0 >= 0 && away_team >= 0 && teams_same_nation(cup, w0, away_team));
                if away_team == -2 {
                    if free && exe::utils_random(2) != 0 {
                        side = Some(true);
                    } else if free || !(nation && w0 >= 0 && home_team >= 0 && teams_same_nation(cup, w0, home_team)) {
                        side = Some(false);
                    }
                } else if free {
                    side = Some(true);
                }
            } else if home_team < 0 && away_team < 0 {
                if away_team == -2 {
                    if home_team == -2 && exe::utils_random(2) != 0 {
                        covered!("cqb_11 seed drawn side");
                        side = Some(true); // cqb11: the drawn side
                    } else {
                        side = Some(false);
                    }
                } else if home_team == -2 {
                    side = Some(true);
                }
            }
            if let Some(m) = side {
                break m;
            }
            if !next_tie_step(cup, r, &mut cur, start, &mut second, &mut nation) {
                show_error_at(0x9b55ac, 0xcff);
                exe::crt_free(array);
                return;
            }
        };
        place_team_in_tie(cup, r, round, e, cur, home);
        j = j.wrapping_add(1);
    }
    exe::crt_free(array);
}

/// The round draw that keeps nations apart (round rule 4 without `0x400`): each team's level becomes how many teams of
/// its nation are in the round (the bigger nations go first) and, from the second pass on, a team does not land in a
/// tie with another of its nation while possible. `check_round_teams_for_nation(cup, round)`. It counts the teams of
/// each nation in a zeroed array of `G_NATION_COUNT` bytes (`exe::crt_calloc`; out of memory, the box of line `0xd27`
/// and the game stops) while taking the teams out of the ties (malloc of 7 × slots, the box of line `0xd34`), using
/// `+0` of the club's nation (`club::NATION`); the level of each entry with a team becomes its nation's count (with no
/// nation, the seed stays); it frees the counts and sorts, highest first (the nations with more teams go first). Each
/// entry (up to the first with `0xff`) goes to a drawn tie, in a circle: on the first pass, only ties with no team in
/// either slot (with both free, the drawn side; with only one free, that one); from the second on (the flag stays), any
/// free slot, except (while the rule holds, and it is restored for each entry) a tie with a team of the same nation as
/// the entry's club; after going all the way round again, the rule is dropped and, without it, the box of line `0xe5c`
/// and it exits. Frees the array.
/// Original: `Cup::check_round_teams_for_nation` (0x51d9f0, Cup.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn check_round_teams_for_nation(cup: usize, round: u32) {
    let r = round as i16 as i32;
    // calloc: push 1; push [0xae2350]; add esp, 8 -> cdecl (n, 1); free and qsort: add esp, 0x14 covers both -> cdecl
    let contas = exe::crt_calloc(read_u32(G_NATION_COUNT), 1);
    if contas == 0 {
        fatal_memory_error_box(0xd27, 0x9b5710); // "CUP::check_round_teams_for_nation() : cannot malloc array"
    }
    let array = exe::crt_malloc((read_i16(round_entry(Cup(cup), r) + cup_round::TEAMS) as i32).wrapping_mul(7) as u32);
    if array == 0 {
        fatal_memory_error_box(0xd34, 0x9b56dc);
    }
    let n = take_round_teams(cup, r, array, |slot| {
        let club = read_ptr(cup_team_entry(Cup(cup), read_i16(slot)));
        if club != 0 {
            let nation = read_ptr(club + club::NATION);
            if nation != 0 {
                let c = read_ptr(nation).wrapping_add(contas);
                write_u8(c, read_u8(c).wrapping_add(1));
            }
        }
    }) as i16;
    if n > 0 {
        let mut e = array;
        for _ in 0..n as i32 {
            if read_i16(e) != -1 {
                // simplification: without checking the null club, like the original routine (which would read its +0x53)
                let nation = read_ptr(read_ptr(cup_team_entry(Cup(cup), read_i16(e))) + club::NATION);
                if nation != 0 {
                    covered!("cqb_11 nation count");
                    write_u8(e + 6, read_u8(read_ptr(nation).wrapping_add(contas))); // cqb11: the level becomes the nation’s count
                }
            }
            e += 7;
        }
    }
    exe::crt_free(contas);
    exe::crt_qsort(array, (n as i32) as u32, 7, 0x51ebc0);
    let mut second = false;
    let mut j: i16 = 0;
    while j < n {
        let e = index_addr(array, j as i32, 7);
        let mut rule = true; // becomes valid again on each entry
        let club = if read_i16(e) != -1 { read_ptr(cup_team_entry(Cup(cup), read_i16(e))) } else { 0 };
        if read_u8(e + 6) == 0xff {
            break;
        }
        let s = exe::utils_random(read_i16(round_entry(Cup(cup), r) + cup_round::TIES) as i32);
        let start = s as i16;
        let mut cur = s;
        let home_side = loop {
            let t = tie_of_round(Cup(cup), r, cur as i16 as i32);
            let mut side: Option<bool> = None;
            if second {
                let mut free = false;
                let mut m = false;
                let home = read_i16(t);
                let c0 = Club(if home == -2 {
                    m = true;
                    free = true;
                    0
                } else if home == -1 {
                    0
                } else {
                    read_ptr(cup_team_entry(Cup(cup), home))
                });
                let away = read_i16(t + 2);
                let c1 = Club(if away == -2 {
                    if !(free && exe::utils_random(2) != 0) {
                        m = false;
                        free = true;
                    }
                    0
                } else if away == -1 {
                    0
                } else {
                    read_ptr(cup_team_entry(Cup(cup), away))
                });
                let same = club != 0 && rule
                    && ((!c0.is_null() && read_u32(club + club::NATION) == (c0.nation().addr() as u32)) || (!c1.is_null() && read_u32(club + club::NATION) == (c1.nation().addr() as u32)));
                if !same && free {
                    side = Some(m);
                }
            } else {
                let (home, away) = (read_i16(t), read_i16(t + 2));
                if home < 0 && away < 0 {
                    if away == -2 {
                        side = Some(home == -2 && exe::utils_random(2) != 0);
                    } else if home == -2 {
                        side = Some(true);
                    }
                }
            }
            if let Some(m) = side {
                break m;
            }
            if !next_tie_step(cup, r, &mut cur, start, &mut second, &mut rule) {
                show_error_at(0x9b55ac, 0xe5c);
                exe::crt_free(array);
                return;
            }
        };
        place_team_in_tie(cup, r, round, e, cur, home_side); // cqb11: the entry goes to the drawn tie
        j = j.wrapping_add(1);
    }
    exe::crt_free(array);
}

/// the base cup season start: clears the byte `run_by_stages`
/// Original: `Cup::start_new_season` (0x518780, Cup.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn cup_start_new_season(cup: usize) {
    let cup = Cup(cup);
    cup.set_run_by_stages(0);
}

/// Address of the 0x68-byte record of round r (array at cup +0xa3).
pub(crate) unsafe fn round_record(cup: Cup, r: i32) -> usize {
    cup.round_table().wrapping_add((r as isize * 0x68) as usize)
}

/// Address of the 6-byte entry of cup team t (+0xa7: +0 club, +4 level, +5 outcome).
pub(crate) unsafe fn team_entry(cup: Cup, t: i32) -> usize {
    cup.team_table().wrapping_add((t as isize * 6) as usize)
}

/// Address of tie k (0x35 bytes) of round r (per-round arrays at cup +0xad).
pub(crate) unsafe fn round_tie(cup: Cup, r: i32, k: i32) -> usize {
    read_usize(cup.tie_tables().wrapping_add((r as isize * 4) as usize)).wrapping_add((k as isize * 0x35) as usize)
}

/// O ensaio do comparador da `pay_round_prize_money`: a cópia roda sem a notícia do prêmio (`send_prize_money_news`, que aloca).
pub(crate) static ROUND_PRIZE_MONEY_DRY_RUN: AtomicBool = AtomicBool::new(false);

/// Sends the prize money news (Comp `send_prize_money_news`) for a club, amount, next round, fixture and outcome; nothing in dry-run
/// mode.
pub(crate) unsafe fn send_prize_news(cup: Cup, club: usize, value: i32, next: u32, fixture: Fixture, outcome: u8) {
    if ROUND_PRIZE_MONEY_DRY_RUN.load(Relaxed) {
        return;
    }
    // simplification: the original pushes the dword of a local of which it writes only the low byte (the high bits are stack leftover);
    // the news item only reads the byte (movsx ecx, byte [esp+0x114]): here, the clean byte.
    exe::comp_send_prize_money_news(cup, club, value, value >> 31, -1, next, fixture, (outcome as u32) as i32);
}

/// Round r's prize (to winner, to loser), from the round record (+0x60/+0x64) or from the prize fund; None where the
/// original division would fault.
pub(crate) unsafe fn round_prizes(cup: Cup, r: i32, count: bool) -> Option<(i32, i32)> {
    let e = CupRound(round_record(cup, r));
    let (mut ao_vencedor, mut ao_perdedor) = (e.winner_prize(), e.loser_prize());
    if ao_vencedor == -1 {
        let (fundo, resta, confrontos) = (cup.prize_fund(), cup.round_count() as i32 - r, e.ties() as i32);
        if resta == 0 || confrontos == 0 || (fundo == i32::MIN && resta == -1) {
            return None;
        }
        let q0 = fundo / resta;
        if q0 == i32::MIN && confrontos == -1 {
            return None;
        }
        if count {
            covered!("cqa_1 prize from the fund");
        }
        let q = q0 / confrontos; // cqa1: the fund by the remaining rounds and by the ties
        if ao_perdedor == -1 {
            ao_vencedor = q.wrapping_mul(3) / 4; // idiv by 4 rounding toward zero (cdq; and 3; sar 2)
            ao_perdedor = q / 4;
        } else {
            ao_vencedor = q;
        }
    }
    Some((ao_vencedor, ao_perdedor))
}

/// Pays the round prize money: the winner gets the news item and the money, the loser only the money; the fund loses
/// both. `pay_round_prize_money(winner, loser, round, fixture)` (`winner` and `loser`: 6-byte entries of the two
/// teams). The round prizes are `winner_prize()` (winner) and `loser_prize()` (loser); with −1 for the winner, the fund
/// (`prize_fund()`) / (rounds `round_count()` − round) / ties (`ties()`), and with −1 for the loser as well, 3/4 to the
/// winner and 1/4 to the loser. The winner (if the prize is not zero) gets the news item (`send_prize_news`: the team's
/// outcome `+5`, 3 if it was 1 in fixture `round_name::THIRD_PLACE_PLAYOFF_ALT`, and the next round: its word
/// `cup_round::ROUND_CODE` if it is neither the last nor `0x8c`, over the high 16 bits of the round pointer, as the
/// original leaves in ebp) and the money (`european_cup_add_prize_money` on the finances `european_cup_club_finance`);
/// the loser only the money; the fund loses both.
/// Original: `Cup::pay_round_prize_money` (0x522240, Cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pay_round_prize_money(cup: usize, winner: usize, loser: usize, round: u32, fixture: usize) {
    let cup = Cup(cup);
    let fixture = Fixture(fixture);
    let r = round as i16 as i32;
    let (ao_vencedor, ao_perdedor) = match round_prizes(cup, r, true) {
        Some(p) => p,
        None => {
            // the original's divide error: its two divisions of the fund, run as it runs them, fault here
            let q0 = x86_idiv(cup.prize_fund(), cup.round_count() as i32 - r).0;
            x86_idiv(q0, CupRound(round_record(cup, r)).ties() as i32);
            return;
        }
    };
    let mut outcome = read_u8(winner + 5);
    if fixture.round_name() == round_name::THIRD_PLACE_PLAYOFF_ALT && outcome == 1 {
        outcome = 3;
    }
    let e = CupRound(round_record(cup, r));
    let mut next = 0u32;
    if r + 1 < cup.round_count() as i32 {
        let w = read_u16(e.addr() + cup_round::ROUND_CODE + 0x68);
        if w != 0x8c {
            next = (e.addr() as u32 & 0xffff_0000) | w as u32; // mov bp, [ebp+0x6f]: only the low word of ebp changes
        }
    }
    if ao_vencedor != 0 {
        send_prize_news(cup, read_usize(winner), ao_vencedor, next, fixture, outcome);
        covered!("cqa_1 winner prize");
        european_cup_add_prize_money(european_cup_club_finance(read_usize(winner)), ao_vencedor); // cqa1: the winner’s prize
        cup.set_prize_fund(cup.prize_fund().wrapping_sub(ao_vencedor));
    }
    if ao_perdedor != 0 {
        european_cup_add_prize_money(european_cup_club_finance(read_usize(loser)), ao_perdedor);
        cup.set_prize_fund(cup.prize_fund().wrapping_sub(ao_perdedor));
    }
}

/// Range [start, end) of ties `set_home_teams_for_round` walks: a single tie or, with -1, all ties of the round (+0x1a).
pub(crate) unsafe fn ties_range(cup: usize, round: u32, laco: u32) -> (i16, i16) {
    if laco as u16 != 0xffff {
        (laco as i16, laco.wrapping_add(1) as i16)
    } else {
        (0, read_i16(round_record(Cup(cup), round as i16 as i32) + cup_round::TIES))
    }
}

/// Swaps home and away in tie t: the word pairs +0/+2, +0xa/+0xc and +0xe/+0x10.
pub(crate) unsafe fn swap_home_away(t: usize) {
    for (a, b) in [(0usize, 2usize), (0xa, 0xc), (0xe, 0x10)] {
        let (x, y) = (read_i16(t + a), read_i16(t + b));
        write_i16(t + a, y);
        write_i16(t + b, x);
    }
}

/// Swaps home and away in one tie or in every tie of the round by the round rule: the club in the higher division
/// (virtual `cup_vtable::CLUB_IN_HIGHER_DIVISION`), the team level or the cup stadium. `set_home_teams_for_round(round,
/// laco)` (round, tie): in one tie (`laco`) or in all those of the round (−1), with both teams decided (≠ −1), it swaps
/// home and away by the round rule (low byte of `cup_round::DRAW_RULES`): bit 1, if virtual
/// `cup_vtable::CLUB_IN_HIGHER_DIVISION` (club_in_higher_division(club a, club b)) returns club b; otherwise bit 8, if
/// the level (`+4` of the team, signed) of a is lower than b's; otherwise, with the cup stadium (`venue_stadium_id()`)
/// ≠ −1, if club b exists, has a stadium (`club::STADIUM`) and its id (`+0`) is the cup's.
/// Original: `Cup::set_home_teams_for_round` (0x51e870, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn set_home_teams_for_round(cup: usize, round: u32, laco: u32) {
    let cup = Cup(cup);
    let r = round as i16 as i32;
    let (ini, fim) = ties_range(cup.addr(), round, laco);
    let rule = read_u8(round_record(cup, r) + cup_round::DRAW_RULES);
    if rule & (draw_rules::LOWER_DIVISION_AT_HOME as u8) == 0 && rule & (draw_rules::HIGHER_LEVEL_AT_HOME as u8) == 0 && (cup.venue_stadium_id() as i32) == -1 {
        return;
    }
    let mut k = ini as i32;
    while k < fim as i32 {
        let t = round_tie(cup, r, k);
        let (a, b) = (read_i16(t), read_i16(t + 2));
        k += 1;
        if a == -1 || b == -1 {
            continue;
        }
        let (ta, tb) = (team_entry(cup, a as i32), team_entry(cup, b as i32));
        let inverter = if rule & 1 != 0 {
            let (ca, cb) = (read_usize(ta), read_usize(tb));
            // the virtual +0x90: push cb; push ca; ecx = the cup; no add esp -> thiscall(copa, ca, cb), ret 8
            let greater: unsafe extern "thiscall" fn(usize, usize, usize) -> usize = core::mem::transmute(read_usize(read_usize(cup.addr()) + cup_vtable::CLUB_IN_HIGHER_DIVISION));
            let m = greater(cup.addr(), ca, cb);
            m != 0 && m == cb
        } else if rule & 8 != 0 {
            (read_u8(ta + 4) as i8) < (read_u8(tb + 4) as i8)
        } else {
            let cb = read_usize(tb);
            cb != 0 && read_usize(cb + club::STADIUM) != 0 && read_i32(read_usize(cb + club::STADIUM)) == (cup.venue_stadium_id() as i32) // the cup stadium
        };
        if inverter {
            swap_home_away(t);
        }
    }
}

/// Arguments (p1, p2, p3) of virtual +0x68 that `record_team_progress` calls for team t in round r, by its outcome, or None.
pub(crate) unsafe fn team_progress_args(cup: Cup, t: i32, r: i32) -> Option<(u8, u8, u8)> {
    let n = cup.round_count() as i32;
    let d = read_u8(team_entry(cup, t) + 5); // o desfecho
    let byte_of_round = |k: i32, desl: usize| read_u8(round_record(cup, k) + desl);
    if n > 0 && read_i16(round_record(cup, n - 1) + 7) == 0x8c {
        // the last round is the third-place one
        if r == n - 2 {
            return match d {
                1 => Some((1, 1, 1)),
                2 => Some((2, 2, 2)),
                _ => None,
            };
        }
        if r == n - 1 {
            return match d {
                3 => Some((3, 3, 3)),
                4 => Some((4, 4, 4)),
                _ => None,
            };
        }
        if d != 0 {
            let v = byte_of_round(r, 0x5b);
            return Some((v, v, v));
        }
        if r + 1 == n - 2 {
            return Some((4, 1, 4));
        }
        let v = byte_of_round(r + 1, 0x5b);
        return Some((v, 1, v));
    }
    if r == n - 1 {
        return match d {
            1 => Some((1, 1, 1)),
            2 => {
                let v = byte_of_round(r, 0x1a).wrapping_add(1);
                Some((v, v, v))
            }
            _ => None,
        };
    }
    if d != 0 {
        let v = byte_of_round(r, 0x5b);
        return Some((v, v, v));
    }
    if r + 1 == n - 1 {
        let v = byte_of_round(r + 1, 0x1a).wrapping_add(1);
        return Some((v, 1, v));
    }
    let v = byte_of_round(r + 1, 0x5b);
    Some((v, 1, v))
}

/// Records how far the team went in the cup, by outcome and round (with or without a third-place round), through
/// virtual `comp_vtable::SET_CLUB_PROGRESS` (`set_club_progress(club, competition stage_index(), p1, p2, p3)`).
/// `record_team_progress(team, round)`. With a last round of type `0x8c` (third place): in the semi-final (rounds − 2),
/// outcome 1 or 2 → (d, d, d); in the last one, 3 or 4 → (d, d, d); in another round, outcome ≠ 0 → the round's `+0x5b`
/// three times; 0 → (4, 1, 4) before the semi-final, otherwise (x, 1, x) with `+0x5b` of the next round. Without it: in
/// the final, 1 → (1, 1, 1), 2 → the ties (`+0x1a`) of the final + 1 three times; in another round, outcome ≠ 0 →
/// `+0x5b` three times; 0 → (x, 1, x) with the ties + 1 of the final before it, otherwise `+0x5b` of the next round.
/// Outcomes other than these call nothing.
/// Original: `Cup::record_team_progress` (0x521b30, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn record_team_progress(cup: usize, team: u32, round: u32) {
    let cup = Cup(cup);
    let (t, r) = (team as i16 as i32, round as i16 as i32);
    if let Some((p1, p2, p3)) = team_progress_args(cup, t, r) {
        // the virtual +0x68: 5 pushes; ecx = the cup; no add esp -> thiscall(copa, clube, comp, p1, p2, p3), ret 0x14
        let f: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(cup.addr()) + comp_vtable::SET_CLUB_PROGRESS));
        // simplification: the original pushes bytes over whole registers (the caller’s ebx, the argument’s dword
        // `time` with the low byte replaced, 13 × round): the high bits are leftovers; the 70 versions of +0x68 only read the byte
        // low byte of each (or pass the dwords on to another that reads): here, the clean bytes.
        f(cup.addr(), read_usize(team_entry(cup, t)), cup.stage_index() as u32, p1 as u32, p2 as u32, p3 as u32);
    }
}

/// Address of the 0x68-byte record of round r (+0xa3), r used as the full dword like the original.
pub(crate) unsafe fn round_record_by_dword(cup: Cup, r: u32) -> usize {
    cup.round_table().wrapping_add((r as usize).wrapping_mul(0x68))
}

/// Start of round r's tie array (0x35-byte ties, per-round pointers at cup +0xad).
pub(crate) unsafe fn round_ties_array(cup: Cup, r: u32) -> usize {
    read_usize(cup.tie_tables().wrapping_add((r as usize).wrapping_mul(4)))
}

/// True when some defined team of a round's ties still has no club (an earlier tie undecided): the round cannot be
/// drawn.
pub(crate) unsafe fn round_has_open_team(cup: Cup, r: u32) -> bool {
    let reg = CupRound(round_record_by_dword(cup, r));
    let mut t = round_ties_array(cup, r);
    let mut k = 0i32;
    while k < reg.ties() as i32 {
        for side in [0usize, 2] {
            let x = read_i16(t + side);
            if x != -1 && read_usize(cup.team_table().wrapping_add((x as isize * 6) as usize)) == 0 {
                return true;
            }
        }
        t += 0x35;
        k += 1;
    }
    false
}

/// Builds the round's draw date (+0 the day, +2 the year as a byte relative to the cup's +0x40) into a local Date.
///
/// 0x549ef0: push year; push day; ecx = the local; no add esp -> thiscall, ret 8; both are in registers with garbage in
/// the high bits, and the Rust only reads the words.
pub(crate) unsafe fn round_draw_date(cup: Cup, reg: usize, d: *mut [u8; 8]) {
    let year = (read_u8(reg + 2) as i8 as i16).wrapping_add(cup.year());
    exe::new_date((d) as *mut [u8; 8] as usize, read_i16(reg) as u16 as u32, year as u16 as u32);
}

/// Stores date d as the round's draw date: the day word and the year byte minus the low byte of cup +0x40.
pub(crate) unsafe fn set_round_draw_date(cup: Cup, reg: usize, d: &[u8; 8]) {
    core::ptr::write_unaligned(reg as *mut [u8; 2], [d[0], d[1]]);
    write_u8(reg + 2, d[2].wrapping_sub(cup.year() as u8));
}

/// True when date a is after date b (unsigned year, then signed day), as `draw_round` compares.
pub(crate) fn cup_date_is_after(a: &[u8; 8], b: &[u8; 8]) -> bool {
    let (aa, ab) = (u16::from_le_bytes([a[2], a[3]]), u16::from_le_bytes([b[2], b[3]]));
    aa > ab || (aa == ab && i16::from_le_bytes([a[0], a[1]]) > i16::from_le_bytes([b[0], b[1]]))
}

/// True when the competition gets no draw news item.
///
/// That is the case with fewer than 2 ties, with rule 0x200 (+0xd), for the special national-team competition (0x76d940
/// on [0xb74318]: push comp; ecx = the national teams; no add esp -> ret 4; the Rust copy is stdcall(comp)) or for a
/// friendly (`exe::friendly_is_friendly_competition` on [0xae2c74]: push comp; ecx = the Friendly -> thiscall, ret 4).
pub(crate) unsafe fn skips_draw_news(cup: Cup, r: u32) -> bool {
    let reg = CupRound(round_record_by_dword(cup, r));
    if reg.ties() < 2 || reg.tie_rules() & tie_rules::FIXED_BRACKET != 0 {
        return true;
    }
    if read_usize(G_NATIONAL_TEAMS) != 0 {
        let special: unsafe extern "stdcall" fn(usize) -> u32 = core::mem::transmute(FN_NATIONAL_TEAMS_IS_FINALS_COMP);
        if special(read_usize(cup.addr() + 4)) != 0 {
            return true;
        }
    }
    if read_usize(G_FRIENDLY) != 0 {
        if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), read_usize(cup.addr() + 4)) != 0 {
            return true;
        }
    }
    false
}

/// Draws a cup round: with some team still open it puts the draw off by 1 day; otherwise it draws by the round rule,
/// sets the home teams and the shared stadium, marks the drawn ties and sends the draw news to human-managed teams.
/// Returns 1. Convention: thiscall, ret 4, `Cup.cpp`, SEH frame with no destructor on the normal path.
/// `draw_round(round)`. Without `season_set_up()` or with the round already drawn (`cup_tie::FIXTURE_STATE` of the
/// first tie): nothing. With a team of some tie still without a club: the draw date moves 1 day (`FN_DATE_ADD_DAYS`,
/// `exe::date_operator_3d`) and those of the following rounds become at least that date. Otherwise it draws: rule
/// `tie_rules::SEEDED_DRAW` (`cup_round::TIE_RULES`) by seeding (`0x51d2d0`), rule 4 (`cup_round::DRAW_RULES`) keeping
/// nations apart (`0x51d9f0`), without `tie_rules::FIXED_BRACKET` the open draw (`0x51e220`); the home teams
/// (`exe::cup_set_home_teams_for_round` with −1); shared stadium (`cup_round::LEGS` = 2, `0x522610`); marks the drawn
/// ties (`cup_tie::FIXTURE_STATE` = 1). With news (skips_draw_news): a round that is not the third-place one
/// (`cup_round::ROUND_CODE` ≠ `0x8c`) adds 1 to `next_draw_round()`; news item `0x27` (the competition,
/// `stage_label()`, the type, `stage_index()`, the round, 0, and 1 if `current_round()` + 1 < `next_draw_round()`) goes
/// to each of the teams still alive (outcome 0) among the first ones (sum of the entries `cup_round::NEW_TEAMS` of the
/// rounds up to this one) that has a human manager, with the manager's id in data item 3.
/// Original: `Cup::draw_round` (0x51c410, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn draw_round(cup: usize, round: u32) -> u32 {
    let cup = Cup(cup);
    if cup.season_set_up() == 0 || read_u8(round_ties_array(cup, round) + cup_tie::FIXTURE_STATE) != 0 {
        return 1;
    }
    let reg = round_record_by_dword(cup, round);
    if round_has_open_team(cup, round) {
        let more: unsafe extern "thiscall" fn(*mut [u8; 8], *mut [u8; 8], u32) -> *mut [u8; 8] = core::mem::transmute(FN_DATE_ADD_DAYS);
        let (mut a, mut b, mut c) = ([0u8; 8], [0u8; 8], [0u8; 8]);
        round_draw_date(cup, reg, &mut a);
        covered!("cqa_3 draw postponed");
        let r = more(&mut a, &mut b, 1); // cqa3: the deferred random draw
        exe::date_operator_3d((&mut a) as *mut [u8; 8] as usize, (&mut c) as *mut [u8; 8] as usize, (r) as *mut [u8; 8] as usize); // push &b; push &c; ecx = &a -> thiscall, ret 8
        set_round_draw_date(cup, reg, &a);
        let mut k = round.wrapping_add(1);
        while (k as i16) < cup.round_count() {
            let rk = round_record_by_dword(cup, k as i16 as i32 as u32);
            round_draw_date(cup, rk, &mut b);
            if cup_date_is_after(&a, &b) {
                set_round_draw_date(cup, rk, &a);
            }
            k = k.wrapping_add(1);
        }
        return 1;
    }
    // the draws: push round; ecx = the cup; no add esp -> thiscall, ret 4 (all three)
    let sorteio = |f: usize| {
        let g: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(f);
        g(cup.addr(), round)
    };
    let rule = read_i16(reg + cup_round::TIE_RULES);
    if rule & tie_rules::SEEDED_DRAW != 0 {
        covered!("cqa_3 seeded draw");
        sorteio(0x51d2d0); // cqa3: by the seed
    } else if read_u8(reg + cup_round::DRAW_RULES) & 4 != 0 {
        sorteio(0x51d9f0);
    } else if rule & tie_rules::FIXED_BRACKET == 0 {
        covered!("cqa_3 open draw");
        sorteio(0x51e220); // cqa3: the free random draw
    }
    // push -1; push round; ecx = the cup -> thiscall, ret 8
    exe::cup_set_home_teams_for_round(cup, round, u32::MAX);
    if read_u8(round_record_by_dword(cup, round) + cup_round::LEGS) == 2 {
        sorteio(0x522610);
    }
    let mut k = 0i32;
    while k < read_i16(round_record_by_dword(cup, round) + cup_round::TIES) as i32 {
        write_u8(round_ties_array(cup, round) + k as usize * 0x35 + cup_tie::FIXTURE_STATE, 1);
        k += 1;
    }
    if skips_draw_news(cup, round) {
        return 1;
    }
    let reg = round_record_by_dword(cup, round);
    if read_i16(reg + cup_round::ROUND_CODE) != 0x8c {
        cup.set_next_draw_round(cup.next_draw_round().wrapping_add(1));
    }
    let mut sum: i16 = 0;
    if (round as i32) >= 0 {
        for i in 0..=round {
            sum = sum.wrapping_add(read_i16(round_record_by_dword(cup, i) + cup_round::NEW_TEAMS));
        }
    }
    let mut local = [0u32; 0x38];
    let n = local.as_mut_ptr() as usize;
    let human: unsafe extern "stdcall" fn(usize) -> u32 = core::mem::transmute(FN_NEWS_CLUB_HAS_HUMAN_MANAGER);
    exe::new_newsitem(n, 0x27, 0); // push 0; push 0x27; ecx = a local -> thiscall, ret 8
    exe::newsitem_set_slot(n, 0, read_usize(read_usize(cup.addr() + 4)) as u32); // push valor; push k; ecx = a local -> thiscall, ret 8
    exe::newsitem_set_slot(n, 1, cup.stage_label() as i32 as u32);
    exe::newsitem_set_slot(n, 2, read_i16(round_record_by_dword(cup, round) + 7) as i32 as u32);
    exe::newsitem_set_slot(n, 4, cup.stage_index() as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 5, round);
    exe::newsitem_set_slot(n, 6, 0);
    exe::newsitem_set_slot(n, 7, ((cup.current_round() as i8 as i32 + 1) < cup.next_draw_round() as i8 as i32) as u32);
    for i in 0..sum.max(0) as usize {
        let e = cup.team_table() + 6 * i;
        if read_u8(e + 5) != 0 || read_usize(e) == 0 {
            continue;
        }
        // 0x7875e0: push club; ecx = [0xb7431c] -> ret 4 (the Rust copy is stdcall(club))
        if human(read_usize(e)) == 0 {
            continue;
        }
        exe::newsitem_set_slot(n, 3, read_usize(read_usize(cup.team_table() + 6 * i)) as u32);
        // push club; push &local; ecx = [0xb7431c]; no add esp -> thiscall, ret 8
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, read_usize(cup.team_table() + 6 * i));
    }
    1
}

/// Club's division level (word +0x69 of its division +0x57), or 0 without division.
pub(crate) unsafe fn division_level(club: Club) -> i16 {
    let d = club.division();
    if !d.is_null() {
        d.reputation()
    } else {
        0
    }
}

/// returns the club whose division level (+0x57 -> +0x69) is lower, or 0 when level
/// Original: `Cup::club_in_higher_division` (0x522360, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn club_in_higher_division(_this: usize, a: usize, b: usize) -> usize {
    let (na, nb) = (division_level(Club(a)), division_level(Club(b)));
    if na < nb {
        a
    } else if na == nb {
        0
    } else {
        b
    }
}

/// Club of cup team t (+0xa7, 6 bytes per team, +0 club).
pub(crate) unsafe fn club_of_team(cup: Cup, t: i32) -> usize {
    read_usize(cup.team_table().wrapping_add((t as isize * 6) as usize))
}

/// Address of the club's 6-byte state record in G_CLUB_STATE_TABLE (+0 = season's European competition).
pub(crate) unsafe fn club_state_record(club: usize) -> usize {
    read_usize(G_CLUB_STATE_TABLE).wrapping_add((read_i32(club) as isize * 6) as usize)
}

/// True when the competition is the friendly one (Friendly::is_friendly_competition on G_FRIENDLY).
pub(crate) unsafe fn cup_is_friendly_comp(comp: usize) -> bool {
    exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0
}

/// Key-table index of the nation that owns the competition (`key_nation_index_of_comp`, cdecl).
pub(crate) unsafe fn cup_key_nation_index_of_comp(comp: usize) -> u8 {
    exe::key_nation_index_of_comp(comp)
}

/// True when the competition is its nation's stored main cup ([0xb63d7e + 72 × index]).
pub(crate) unsafe fn is_main_national_cup(comp: usize) -> bool {
    read_usize(0xb63d7e_usize.wrapping_add((cup_key_nation_index_of_comp(comp) as i8 as isize * 72) as usize)) == comp
}

/// Whether the cup winner (`cup_update_staff_records_for_status`, outcome 1) earns a UEFA Cup place.
///
/// Always for the English League Cup ([`0x9cf750`]); otherwise for the main cup of a European nation ([`0x9cfa10`] is
/// the continent, via nation `+0x5d` and continent `+0x71`), when it is not a friendly, the club has no European
/// competition yet (−1) and the nation has an index.
pub(crate) unsafe fn wins_uefa_cup_place(comp: Competition, club: usize) -> bool {
    if read_i32(comp.addr()) == read_i32(KEY_CLUB_COMP_ENGLISH_LEAGUE_CUP) {
        return true;
    }
    let nation = comp.nation();
    if nation.is_null() {
        return false;
    }
    let continent = nation.continent();
    if continent == 0 || read_i32(continent) != read_i32(KEY_CONTINENT_EUROPE) || cup_is_friendly_comp(comp.addr()) {
        return false;
    }
    if read_i32(club_state_record(club)) != -1 || cup_key_nation_index_of_comp(comp.addr()) == 0xff {
        return false;
    }
    is_main_national_cup(comp.addr())
}

/// Calls a staff-records final routine f (winner/runner-up/third) on G_STAFF_RECORDS with club, match and final.
pub(crate) unsafe fn cup_record_final_result(f: usize, club: usize, game: Fixture, final_: u32) {
    let g: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(f);
    g(read_usize(G_STAFF_RECORDS), club, game.addr(), final_);
}

/// Updates the staff records by the club's outcome in the cup: the winners record (and the UEFA Cup place through the
/// English League Cup or a European nation's main cup), runners-up, third place, qualified for the next round or
/// knocked out, weighted by round. Returns 0. Convention: thiscall, ret `0x18`, `Cup.cpp`; virtual `+0x44` of the
/// English cups and of the base class. `update_staff_records_for_status(club, outcome, a3, a4, game, final_)` (`game`:
/// the fixture). Nothing with fixture `category()` = `match_category::FRIENDLY`, with `stage_count()` or with
/// `stage_index()` ≠ `stage_index::MAIN`. Outcome 1: the winners record and, with the place (wins_uefa_cup_place), the
/// club's state receives the UEFA Cup (`KEY_CLUB_COMP_UEFA_CUP`); 2: runners-up; 3: third place; 0: if the next round
/// (`round_number()` + 1) exists and is not the third-place one (`+7` ≠ `0x8c`), the qualification
/// (`FN_STAFF_RECORDS_ADD_QUALIFIED_FOR_ROUND_RECORD`) with weight round × 99 / (rounds − 1) + 1; `0xff`: the knock-out
/// (`FN_STAFF_RECORDS_ADD_KNOCKED_OUT_RECORD`) with weight round × 99 / rounds + 1. The stage records take the dwords
/// the original pushes: the word of the fixture (`round_prefix()`, `round_name()`) or of the round (`+7`) over the high
/// 16 bits of the register.
/// Original: `Cup::update_staff_records_for_status` (0x519890, Cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn cup_update_staff_records_for_status(cup: usize, club: usize, outcome: u32, _a3: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    let cup = Cup(cup);
    let game = Fixture(game);
    if game.category() == match_category::FRIENDLY || cup.stage_count() != 0 || cup.stage_index() != stage_index::MAIN {
        return 0;
    }
    let comp = read_usize(cup.addr() + 4);
    match outcome as u8 {
        1 => {
            covered!("cqa_4 champion");
            cup_record_final_result(0x86a800, club, game, final_); // cqa4: the champion record
            if wins_uefa_cup_place(Competition(comp), club) {
                write_i32(club_state_record(club), read_i32(KEY_CLUB_COMP_UEFA_CUP));
            }
        }
        2 => {
            covered!("cqa_4 runner-up");
            cup_record_final_result(0x86b0b0, club, game, final_); // cqa4: the runner-up record
        }
        3 => cup_record_final_result(0x86b710, club, game, final_),
        0 => {
            let r = game.round_number();
            let n = cup.round_count();
            let next = r.wrapping_add(1);
            if next >= n {
                return 0;
            }
            let w7 = read_u16(round_record(cup, next as i32) + 7);
            if w7 == 0x8c {
                return 0;
            }
            let q = x86_idiv(r as i32 * 99, n as i32 - 1).0; // a single round: the original's divide error
            let weight = (q as u32 & !0xff) | (q as u8).wrapping_add(1) as u32; // inc al
            let stage = (game.addr() as u32 & 0xffff_0000) | (game.round_prefix() as u16) as u32; // mov cx, [ecx+0x32]
            let round = (cup.round_table() as u32 & 0xffff_0000) | w7 as u32; // mov di, [edi+...+7]
            // push weight; push round; push stage; push comp; push club; ecx = [0xdd7f00] -> thiscall, ret 0x14
            let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32) = core::mem::transmute(FN_STAFF_RECORDS_ADD_QUALIFIED_FOR_ROUND_RECORD);
            f(read_usize(G_STAFF_RECORDS), club, comp, stage, round, weight);
        }
        0xff => {
            let r = game.round_number() as i32;
            let n = cup.round_count() as i32;
            let (q, resto) = x86_idiv(r * 99, n); // no rounds: the original's divide error
            let weight = (q as u32 & !0xff) | (q as u8).wrapping_add(1) as u32;
            let stage = (weight & 0xffff_0000) | (game.round_prefix() as u16) as u32; // mov ax, [ecx+0x32]
            let round = (resto as u32 & 0xffff_0000) | (game.round_name() as u16) as u32; // mov dx, [ecx+0x30]
            // push weight; push round; push stage; push comp; push club; ecx = [0xdd7f00] -> thiscall, ret 0x14
            let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32) = core::mem::transmute(FN_STAFF_RECORDS_ADD_KNOCKED_OUT_RECORD);
            f(read_usize(G_STAFF_RECORDS), club, comp, stage, round, weight);
        }
        _ => {}
    }
    0
}

/// The four names of the cup's history line: (winner, runner-up, third, host national team), with special cases for the
/// Welsh cup and the host country.
///
/// The winner, runner-up and third come from the teams' outcome (1, 2, 3; until all three are found). In the Welsh cup
/// ([0x9cf958]) the third is the first team with progress +0x73 = 3 in Comp_Stats (`exe::comp_stats_find_club_entry` on +8 of the competition
/// object in [0xadadfc]: push club; ecx = the stats -> thiscall, ret 4).
///
/// The host: using virtual +0x88 of the competition object (ecx = the object; no push -> thiscall, ret 0) and the
/// year's hosts (+0x40) from HostCountry ([0xb5e134], `find_hosts`: push 0; push &b; push &a; push year; push id; ecx =
/// [0xb5e134] -> thiscall, ret 0x14). With two hosts, the main national team (`exe::database_get_national_team`: push nation; add esp, 4 ->
/// cdecl) of the one with the larger +0x8e (on a tie, the first); with one host, that of the first; with none, 0.
pub(crate) unsafe fn season_honours(cup: Cup) -> (usize, usize, usize, usize) {
    let n = cup.team_count();
    let (mut campeao, mut vice, mut terceiro) = (0usize, 0usize, 0usize);
    let mut i = 0i16;
    while i < n {
        let e = cup.team_table().wrapping_add((i as isize * 6) as usize);
        match read_u8(e + 5) {
            1 => campeao = read_usize(e),
            2 => vice = read_usize(e),
            3 => terceiro = read_usize(e),
            _ => {}
        }
        if campeao != 0 && vice != 0 && terceiro != 0 {
            break;
        }
        i += 1;
    }
    let comp = read_usize(cup.addr() + 4);
    let object = || read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((read_i32(read_usize(cup.addr() + 4)) as isize * 4) as usize));
    if comp != 0 && read_i32(comp) == read_i32(KEY_CLUB_COMP_WELSH_PREMIER_CUP) {
        let mut j = 0i16;
        while j < cup.team_count() {
            let c = club_of_team(cup, j as i32);
            if read_u8(exe::comp_stats_find_club_entry(read_usize(object() + 8), c) + comp_stats_club::CURRENT_POSITION) == 3 {
                terceiro = c;
                break;
            }
            j += 1;
        }
    }
    let o = object();
    let has: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(o) + comp_vtable::HAS_HOST_COUNTRY));
    let mut anfitria = 0usize;
    if has(o) != 0 {
        let (mut a, mut b) = (0i32, 0i32);
        // simplification: the year goes in a register with garbage in the high 16 bits; 0x5fa730 receives a short
        let k = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_i32(read_usize(cup.addr() + 4)) as usize, cup.year() as u16 as u32, &mut a, &mut b, 0) as u8;
        let nation = |x: i32| read_usize(G_NATION_TABLE).wrapping_add((x as isize * 0x122) as usize);
        if k == 2 {
            let (na, nb) = (nation(a), nation(b));
            anfitria = if read_i16(na + nation::REPUTATION) < read_i16(nb + nation::REPUTATION) { exe::database_get_national_team(nb) } else { exe::database_get_national_team(na) };
        } else if k != 0 {
            anfitria = exe::database_get_national_team(nation(a));
        }
    }
    (campeao, vice, terceiro, anfitria)
}

/// Records the season honours: finds the winner, runner-up, third (in the Welsh cup, through the statistics) and the
/// host national team, writes the history row and, in the nation's main cup, passes the semi-final losers to UEFA.
/// Convention: thiscall, ret 0, `Cup.cpp`; virtual `+0x30` of the English cups and of the base class.
/// `Cup::record_season_honours()`: the history row (`exe::comp_util_add_history_record`: 5 pushes; add esp, `0x14` ->
/// cdecl(cup, winner, runner-up, third, host)) with the four from season_honours; outside the friendly competition, in
/// the nation's main cup (is_main_national_cup), the semi-finalists go to UEFA
/// (`exe::cup_register_semi_final_losers_for_uefa`: ecx = the cup -> thiscall, ret 0).
/// Original: `Cup::record_season_honours` (0x519a90, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn cup_record_season_honours(cup: usize) {
    let (campeao, vice, terceiro, anfitria) = season_honours(Cup(cup));
    exe::comp_util_add_history_record(cup, campeao, vice, terceiro, anfitria);
    let comp = read_usize(cup + 4);
    if !cup_is_friendly_comp(comp) && is_main_national_cup(comp) {
        exe::cup_register_semi_final_losers_for_uefa(cup);
    }
}

/// The two clubs (ids) that `register_semi_final_losers_for_uefa` sends to the UEFA seeding (semi-final losers not in the final), or None when it
/// exits without sending anything.
///
/// Round 0x82 (the semi-finals) and 0x96 (the final), both found; it walks the fixtures of 0x82 and the teams that are
/// not in the first fixture of 0x96: the first becomes a, the second b (then it stops); a team of −1 (still without a
/// fixture) cancels; if one is missing, −1.
pub(crate) unsafe fn semi_final_losers(cup: Cup) -> Option<(i32, i32)> {
    let (mut semi, mut final_) = (-1i16, -1i16);
    let mut i = 0i16;
    while i < cup.round_count() {
        let t = read_i16(round_record(cup, i as i32) + 7);
        if t == 0x82 {
            semi = i;
        } else if t == 0x96 {
            final_ = i;
        }
        if semi != -1 && final_ != -1 {
            break;
        }
        i += 1;
    }
    if semi == -1 || final_ == -1 {
        return None;
    }
    let confrontos = |r: i16| read_usize(cup.tie_tables().wrapping_add((r as isize * 4) as usize));
    let f0 = confrontos(final_);
    let (fa, fb) = (read_i16(f0), read_i16(f0 + 2));
    let n = read_i16(round_record(cup, semi as i32) + cup_round::TIES);
    let base = confrontos(semi);
    let (mut a, mut b) = (-1i32, -1i32);
    let mut k = 0i16;
    'lacos: while k < n {
        let t = base.wrapping_add((k as isize * 0x35) as usize);
        for side in [0usize, 2] {
            let x = read_i16(t + side);
            if x == fa || x == fb {
                continue;
            }
            if x == -1 {
                return None;
            }
            let id = read_i32(club_of_team(cup, x as i32));
            if a == -1 {
                a = id;
            } else {
                b = id;
                break 'lacos;
            }
        }
        k += 1;
    }
    Some((a, b))
}

/// Finds the semi-finals (`0x82`) and the final (`0x96`) and sends the two semi-finalists not in the final to the UEFA
/// seeding. `Cup::register_semi_final_losers_for_uefa()`: the semi-finalists outside the final (semi_final_losers) go
/// to the UEFA seeding (`exe::uefaseeding_record_cup_semi_final_losers`: push b; push a; push competition id; ecx =
/// `G_UEFA_SEEDING`; no add esp -> thiscall, ret `0xc`).
/// Original: `Cup::register_semi_final_losers_for_uefa` (0x519fc0, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn register_semi_final_losers_for_uefa(cup: usize) {
    if let Some((a, b)) = semi_final_losers(Cup(cup)) {
        exe::uefaseeding_record_cup_semi_final_losers(read_usize(G_UEFA_SEEDING), read_i32(read_usize(cup + 4)), a, b);
    }
}

/// O registro de 59 bytes da tabela da liga.
pub(crate) const CUP_LEAGUE_TABLE_ROW_SIZE: usize = 0x3b;

/// Copies one 59-byte row record (CUP_LEAGUE_TABLE_ROW_SIZE) from origem to destino.
pub(crate) unsafe fn copy_row_59(target: usize, source: usize) {
    core::ptr::copy(source as *const u8, target as *mut u8, CUP_LEAGUE_TABLE_ROW_SIZE);
}

/// Puts table pair (i, j) in grid slots k and half + k, marks both slots and both clubs used, increments k.
pub(crate) unsafe fn place_pair(grid: usize, posto: *mut u32, used: *mut u32, table: usize, i: usize, j: usize, k: &mut i32, half: i32) {
    copy_row_59(grid + *k as usize * CUP_LEAGUE_TABLE_ROW_SIZE, table + i * CUP_LEAGUE_TABLE_ROW_SIZE);
    let m = half + *k;
    copy_row_59(grid + m as usize * CUP_LEAGUE_TABLE_ROW_SIZE, table + j * CUP_LEAGUE_TABLE_ROW_SIZE);
    *posto.add(m as usize) = 1;
    *posto.add(*k as usize) = 1;
    *used.add(j) = 1;
    *used.add(i) = 1;
    *k += 1;
}

/// Core of `collect_possible_teams`: collects the clubs that can play one side of a fixture, descending to feeder ties for empty sides;
/// returns the count.
///
/// The fixture is match `jogo` of round `rodada` ([[+0xad] + rodada × 4] + jogo × 0x35). Each side (+0 and +2) that has
/// a club goes to `saida[*conta]` (and the count goes up); an empty side (−1) descends to the match it comes from
/// (+0xe/+0xa and +0x10/+0xc).
///
/// A negative round or match −1 (also during the descents): the error box (line 0x1592, if `caixa`) and the count.
///
/// Returns the count.
pub(crate) unsafe fn collect_fixture_teams(this: Cup, round: i32, game: i32, out: *mut i16, count: *mut i32, caixa: bool) -> i32 {
    if round < 0 || game == -1 {
        if caixa {
            show_error_at(0x9b55ac, 0x1592);
        }
        return *count;
    }
    let reg = read_usize(this.tie_tables() + round as usize * 4) + (game as usize).wrapping_mul(0x35);
    let a = read_i16(reg);
    if a == -1 {
        collect_fixture_teams(this, read_i16(reg + cup_tie::HOME_LINK_ROUND) as i32, read_i16(reg + cup_tie::HOME_LINK_TIE) as i32, out, count, caixa);
    } else {
        *out.offset(*count as isize) = a;
        *count += 1;
    }
    let reg = read_usize(this.tie_tables() + round as usize * 4) + (game as usize).wrapping_mul(0x35);
    let b = read_i16(reg + cup_tie::AWAY_TEAM);
    if b == -1 {
        collect_fixture_teams(this, read_i16(reg + cup_tie::AWAY_LINK_ROUND) as i32, read_i16(reg + cup_tie::AWAY_LINK_TIE) as i32, out, count, caixa);
        return *count;
    }
    *out.offset(*count as isize) = b;
    *count += 1;
    *count
}

/// Appends to the output the clubs that can still play the fixture, walking down the fixtures the empty sides come
/// from.
///
/// `rodada.collect_possible_teams(jogo, saida, *conta)` (round, fixture, output, *count).
///
/// Null output or count: the error box (Cup.cpp, line 0x158c) and the count (read through the null pointer when it is
/// the count that is missing, which faults as in the original).
/// Original: `Cup::collect_possible_teams` (0x5219b0, Cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn collect_possible_teams(this: usize, round: i32, game: i32, out: *mut i16, count: *mut i32) -> i32 {
    if out.is_null() || count.is_null() {
        show_error_at(0x9b55ac, 0x158c);
        return core::ptr::read_volatile(count); // as the original: the count, which faults when it is null
    }
    collect_fixture_teams(Cup(this), round, game, out, count, true)
}

/// Returns the club on one side of the fixture or, if that side is empty, the clubs that can still reach it.
/// `get_fixture_side_teams(round, game, side, out)` (round, fixture, side, output): the club on one side of the fixture
/// (side ≠ 0: `+0`; 0: `away_team()`) or, if empty, the clubs that can reach it (`exe::cup_collect_possible_teams` with
/// the count in global `G_CUP_POSSIBLE_TEAM_COUNT`). Returns the count (the error box if none). Round outside
/// 0..`round_count()` (Cup.cpp, line 0x154a), a cup with no clubs (`team_table()`, line 0x154f) or fixture −1 (line
/// 0x1554): the error box and 0.
/// Original: `Cup::get_fixture_side_teams` (0x521790, Cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn get_fixture_side_teams(this: usize, round: i32, game: i32, side: u32, out: *mut i16) -> i32 {
    let this = Cup(this);
    let line = if round < 0 || round > this.round_count() as i32 {
        0x154a
    } else if this.team_table() == 0 {
        0x154f
    } else if game == -1 {
        0x1554
    } else {
        0
    };
    if line != 0 {
        show_error_at(0x9b55ac, line);
        return 0;
    }
    let count = G_CUP_POSSIBLE_TEAM_COUNT as *mut i32;
    *count = 0;
    let reg = CupTie(read_usize(this.tie_tables() + round as usize * 4) + (game as usize).wrapping_mul(0x35));
    let (c, r, j) = if side as u8 != 0 { (read_i16(reg.addr()), reg.addr() + cup_tie::HOME_LINK_ROUND, reg.addr() + cup_tie::HOME_LINK_TIE) } else { (reg.away_team(), reg.addr() + cup_tie::AWAY_LINK_ROUND, reg.addr() + cup_tie::AWAY_LINK_TIE) };
    if c != -1 {
        *out = c;
        *count = 1;
        return 1;
    }
    exe::cup_collect_possible_teams(this, read_i16(r) as i32, read_i16(j) as i32, out, count);
    if *count == 0 {
        show_error_at(0x9b55ac, 0x157f);
    }
    *count
}

/// Builds a date from day and year with Date::Date (0x549ef0).
pub(crate) unsafe fn make_date(day: u32, year: u32) -> [u8; 8] {
    let mut d = [0u8; 8];
    exe::new_date((&mut d) as *mut [u8; 8] as usize, day, year);
    d
}

/// (day, year) words of an 8-byte date.
pub(crate) fn cup_date_day_year(d: &[u8; 8]) -> (u16, u16) {
    (u16::from_le_bytes([d[0], d[1]]), u16::from_le_bytes([d[2], d[3]]))
}

/// Address of cup round k (0x68 bytes each at +0xa3), signed index.
pub(crate) unsafe fn round_record_at(this: Cup, k: isize) -> usize {
    (this.round_table() as isize).wrapping_add(k.wrapping_mul(0x68)) as usize
}

/// Date of cup round k (day +0, year byte +2 relative to cup +0x40), built like the original's blocks in `cup_update_for_date`.
pub(crate) unsafe fn round_date(this: Cup, k: isize) -> [u8; 8] {
    let r = round_record_at(this, k);
    let year = (read_u8(r + 2) as i8 as i16).wrapping_add((this.year() as u16) as i16) as u16 as u32;
    make_date((r as u32 & 0xffff_0000) | read_u16(r) as u32, year)
}

/// Calls the thiscall virtual at offset off of object p with no arguments.
pub(crate) unsafe fn cup_call_virtual_no_args(p: Cup, off: usize) {
    let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(p.addr()) + off));
    f(p.addr())
}

/// Stage i of the cup ([+0xc][i]).
pub(crate) unsafe fn cup_stage(this: Cup, i: usize) -> usize {
    read_usize(this.stages() + i * 4)
}

/// The daily update of each cup: moves on completed stages and ends the cup, gives each stage the day and, on the date,
/// draws (phase 0) or sets up (phase ≠ 0) the rounds until none advances. Returns 0. `update_for_date(today, stage)`
/// (today, phase). A cup with no parent (`stage_index()` = `stage_index::MAIN`): with `run_by_stages()`, if stages
/// 0..=`current_stage()` are complete (virtual `comp_vtable::CHECK_COMPLETE` with 0, 1), it moves to the next stage
/// (virtual `comp_vtable::ADVANCE_STAGE`, if `current_stage()` < `stage_count()` − 1) or ends the cup once
/// (`season_closed()`: the history `exe::club_history_record_comp_season` of `G_CLUB_HISTORY`, virtual
/// `comp_vtable::RECORD_SEASON_HONOURS`, the records `exe::comp_stats_update_season_end_records` of Comp_Stats `+8`);
/// then the records news (`exe::comp_stats_send_record_news`). Still with no parent, each stage receives the day
/// (virtual `comp_vtable::UPDATE_FOR_DATE` with `G_CURRENT_DATE` and the phase). Phase 0 (with `G_CURRENT_DAY_SLICE` =
/// 1): the last, final round (`+7` = `0x8c`) is drawn on its date (`exe::cup_draw_round`); without `run_by_stages()`,
/// it draws the rounds from `next_draw_round()` whose date has arrived, until none advances or they run out. Phase ≠ 0
/// (with `season_set_up()`): the same with the round set-up (`exe::cup_set_up_round`) from `current_round()`, which
/// also sets up on the round's pending date (`cup_tie::FIXTURE_STATE` of the round's stage).
/// Original: `Cup::update_for_date` (0x51f890, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    let this = Cup(this);
    if this.stage_index() == stage_index::MAIN {
        let mut completas = this.run_by_stages() != 0;
        if completas {
            let mut i = 0usize;
            while (i as i32) <= this.current_stage() as i32 {
                let p = cup_stage(this, i);
                let completa: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(p) + comp_vtable::CHECK_COMPLETE));
                if completa(p, 0, 1) == 0 {
                    completas = false;
                    break;
                }
                i += 1;
            }
        }
        if completas {
            if (this.current_stage() as i32) < (this.stage_count() as i32).wrapping_sub(1) {
                cup_call_virtual_no_args(this, comp_vtable::ADVANCE_STAGE); // a fase seguinte
            } else if this.season_closed() == 0 {
                exe::club_history_record_comp_season(read_usize(G_CLUB_HISTORY), this);
                cup_call_virtual_no_args(this, comp_vtable::RECORD_SEASON_HONOURS);
                if read_usize(this.addr() + 8) != 0 {
                    exe::comp_stats_update_season_end_records(read_usize(this.addr() + 8));
                }
                this.set_season_closed((1) as usize);
            }
        }
        if read_usize(this.addr() + 8) != 0 {
            exe::comp_stats_send_record_news(read_usize(this.addr() + 8));
        }
    }
    if this.stage_index() == stage_index::MAIN {
        let mut i = 0usize;
        while (i as i32) <= this.current_stage() as i32 {
            let p = cup_stage(this, i);
            let day: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(read_usize(read_usize(p) + comp_vtable::UPDATE_FOR_DATE));
            day(p, G_CURRENT_DATE, stage);
            i += 1;
        }
    }
    let (hdia, hano) = (read_u16(today), read_u16(today + 2));
    let n = (this.round_count() as u16) as i16;
    if stage == 0 {
        if read_u8(G_CURRENT_DAY_SLICE) != 1 {
            return 0;
        }
        if n > 0 && read_u16(round_record_at(this, n as isize - 1) + 7) == 0x8c {
            let r = round_record_at(this, n as isize - 1);
            let year = (read_u8(r + 2) as i8 as i16).wrapping_add((this.year() as u16) as i16) as u16 as u32;
            let d = make_date(read_u16(r) as u32, year);
            if cup_date_day_year(&d) == (hdia, hano) {
                exe::cup_draw_round(this, (n as i32 - 1) as u32); // the final on its date
            }
        }
        if this.run_by_stages() != 0 {
            return 0;
        }
        let mut k = this.next_draw_round() as i8;
        if k as i16 == (this.round_count() as u16) as i16 {
            return 0;
        }
        loop {
            let (day, year) = cup_date_day_year(&round_date(this, k as isize));
            // the year unsigned, the day signed
            if year > hano || (year == hano && day as i16 > hdia as i16) { // cps13: the draw date
                return 0;
            }
            covered!("cps_13 round draw");
            exe::cup_draw_round(this, this.next_draw_round() as i8 as i32 as u32);
            let new = this.next_draw_round() as i8;
            if new == k || new as i16 == (this.round_count() as u16) as i16 {
                return 0;
            }
            k = new;
        }
    }
    if this.season_set_up() == 0 {
        return 0;
    }
    if n > 0 && read_u16(round_record_at(this, n as isize - 1) + 7) == 0x8c {
        let r = round_record_at(this, n as isize - 1);
        let year = (read_u8(r + 2) as i8 as i16).wrapping_add((this.year() as u16) as i16) as u16 as u32;
        let d = make_date(read_u16(r) as u32, year);
        if cup_date_day_year(&d) == (hdia, hano) {
            exe::cup_set_up_round(this, (n as i32 - 1) as u32); // the final on its date
        }
    }
    if this.run_by_stages() != 0 || this.season_set_up() == 0 {
        return 0;
    }
    let mut k = this.current_round() as i8;
    if k as i16 == (this.round_count() as u16) as i16 {
        return 0;
    }
    loop {
        let (day, year) = cup_date_day_year(&round_date(this, k as isize));
        if (year, day) != (hano, hdia) { // cps13: the setup date
            let current = this.current_round() as i8 as isize;
            let p = read_usize((this.tie_tables() as isize + current * 4) as usize);
            if read_u8(p + cup_tie::FIXTURE_STATE) == 0 {
                return 0; // nem a data nem pendente
            }
        }
        covered!("cps_13 round setup");
        exe::cup_set_up_round(this, this.current_round() as i8 as i32 as u32);
        let new = this.current_round() as i8;
        if new == k || new as i16 == (this.round_count() as u16) as i16 {
            return 0;
        }
        k = new;
    }
}

/// Sets up a cup round: draws the round if needed, creates the fixtures of the marked ties, moves them to the round
/// dates and moves on; a team without a club postpones the rounds by a day. `set_up_round(round)`: without
/// `season_set_up()`: 1. Round outside 0..`round_count()` − 1: the error box (line `0xa64`) and −1. It draws the round
/// if its stage has no `cup_tie::FIXTURE_STATE` (`exe::cup_draw_round`). In the current round (`current_round()`): if a
/// tie (`0x35` bytes in the stage, `+0/+2` the teams or `0xffff`) has a team without a club (`team_table()`, 6 bytes),
/// it postpones the requested round and the following ones by a day (`exe::date_add_days`, `exe::date_operator_3d`; the
/// following ones only if they ended up earlier) and returns 1. Otherwise it creates the fixtures of each marked tie
/// (`cup_tie::FIXTURE_STATE` = 1 deferred, 2 already: `exe::cup_create_tie_fixtures`; after the 2, without the cup in
/// `G_COMP_OBJECT_TABLE[id]`: 1), moves the fixtures to the round dates (date `+3/+5` in an 8-byte block,
/// `exe::cup_move_round_fixtures_to_set_dates`, freed afterwards) and, with the cup in `G_COMP_OBJECT_TABLE[id]`, moves
/// on to the next round (except the final `0x8c`) and takes `next_draw_round()` along. Returns 1.
/// Original: `Cup::set_up_round` (0x51c800, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn set_up_round(this: usize, round: u32) -> u32 {
    let this = Cup(this);
    let id = read_usize(read_usize(this.addr() + 4));
    let active = || read_usize(read_usize(G_COMP_OBJECT_TABLE) + id * 4) != 0;
    if this.season_set_up() == 0 {
        return 1;
    }
    let ri = round as i32;
    if ri > (this.round_count() as u16) as i16 as i32 - 1 || ri < 0 {
        show_error_at(0x9b55ac, 0xa64);
        return u32::MAX;
    }
    let ad = this.tie_tables();
    if read_u8(read_usize(ad + round as usize * 4) + cup_tie::FIXTURE_STATE) == 0 {
        exe::cup_draw_round(this, round);
    }
    let current = this.current_round() as i8 as isize;
    let base = this.round_table();
    let off = current * 0x68;
    let n = *((base as isize + off + (cup_round::TIES as isize)) as *const i16) as i32;
    let mut without_club = false;
    for i in 0..n.max(0) as usize {
        let t = read_usize((this.tie_tables() as isize + current * 4) as usize) + i * 0x35;
        for side in [0usize, 2] {
            let team = read_u16(t + side);
            if team != 0xffff && read_usize(this.team_table() + (team as i16 as isize * 6) as usize) == 0 {
                without_club = true;
                break;
            }
        }
        if without_club {
            break;
        }
    }
    if without_club {
        // the requested round (not the current one) and the following ones are moved one day later
        let r = round_record_at(this, ri as isize);
        let year = (read_u8(r + 2) as i8 as i16).wrapping_add((this.year() as u16) as i16) as u16 as u32;
        let mut d = make_date((this.team_table() as u32 & 0xffff_0000) | read_u16(r) as u32, year);
        let (mut amanha, mut copia) = ([0u8; 8], [0u8; 8]);
        let p = exe::date_add_days((&mut d) as *mut [u8; 8] as usize, (&mut amanha) as *mut [u8; 8] as usize, 1);
        exe::date_operator_3d((&mut d) as *mut [u8; 8] as usize, (&mut copia) as *mut [u8; 8] as usize, p);
        let (day, year) = cup_date_day_year(&d);
        covered!("cps_13 round postponed");
        let r = round_record_at(this, ri as isize);
        core::ptr::write_unaligned(r as *mut u16, day);
        *((r + 2) as *mut u8) = (year as u8).wrapping_sub(this.year() as u8);
        let mut k = ri + 1;
        while (k as i16) < (this.round_count() as u16) as i16 {
            let r = round_record_at(this, k as i16 as isize);
            let rano = (read_u8(r + 2) as i8 as i16).wrapping_add((this.year() as u16) as i16) as u16 as u32;
            let (odia, oano) = cup_date_day_year(&make_date((this.round_table() as u32 & 0xffff_0000) | read_u16(r) as u32, rano));
            if year > oano || (year == oano && day as i16 > odia as i16) {
                let r = round_record_at(this, k as i16 as isize);
                core::ptr::write_unaligned(r as *mut u16, day);
                *((r + 2) as *mut u8) = (year as u8).wrapping_sub(this.year() as u8);
            }
            k += 1;
        }
        return 1;
    }
    let mut i = 0i32;
    while n > 0 && i < *((this.round_table() as isize + off + (cup_round::TIES as isize)) as *const i16) as i32 {
        let mark = |i: i32| read_u8(read_usize((this.tie_tables() as isize + current * 4) as usize) + i as usize * 0x35 + cup_tie::FIXTURE_STATE);
        if mark(i) == 1 {
            exe::cup_create_tie_fixtures(this, current as i32 as u32, i as u32, 1);
        }
        if mark(i) == 2 {
            exe::cup_create_tie_fixtures(this, current as i32 as u32, i as u32, 0);
            if !active() {
                return 1;
            }
        }
        i += 1;
    }
    let p = exe::crt_operator_new(8 as u32);
    let data = if p != 0 {
        let base = this.round_table();
        let r = (base as isize + off) as usize;
        let year = (read_u8(r + 5) as i8 as i16).wrapping_add((this.year() as u16) as i16) as u16 as u32;
        let day = read_u16(r + 3) as u32;
        exe::new_date(p, (r as u32 & 0xffff_0000) | day, (base as u32 & 0xffff_0000) | year)
    } else {
        0
    };
    covered!("cps_13 round matches");
    exe::cup_move_round_fixtures_to_set_dates(this, data, current as i32 as u32);
    if data != 0 {
        exe::crt_operator_delete(data);
    }
    if !active() {
        return 1;
    }
    if read_u16((this.round_table() as isize + off + 7) as usize) != 0x8c {
        this.set_current_round(this.current_round().wrapping_add(1));
    }
    if (this.next_draw_round() as i8) < this.current_round() as i8 {
        this.set_next_draw_round(this.current_round());
    }
    1
}

/// Adds an illness outbreak risk on the eve of the date of fixture `f` for club `id`, in the stadium's nation.
///
/// The risk is `0x62e820` of [`0xb63d28`] (Injury), type 3; the date comes from `+0x2a` (day) and `+0x28` (year) via
/// `0x549ef0`, `0x54c8e0`, `0x417c10`.
///
/// `alto_dia`/`alto_ano`: the high halves of the dwords that the original routine pushes to `0x549ef0`.
pub(crate) unsafe fn add_illness_risk_before_match(f: Fixture, id: usize, nation: usize, high_day: u32, high_year: u32) {
    let mut d = make_date((high_day & 0xffff_0000) | f.day() as u32, (high_year & 0xffff_0000) | f.year() as u32);
    let (mut vespera, mut copia) = ([0u8; 8], [0u8; 8]);
    let p = exe::date_sub_days((&mut d) as *mut [u8; 8] as usize, (&mut vespera) as *mut [u8; 8] as usize, 1);
    exe::date_operator_3d((&mut d) as *mut [u8; 8] as usize, (&mut copia) as *mut [u8; 8] as usize, p);
    exe::injury_add_illness_outbreak(read_usize(G_INJURY), &mut d, 3, id, nation);
}

// simplification: draws and builds rounds (allocates matches): does not run twice. Original only; the copy carries the branches (draw and
// setup; the update is daily in each cup, 29,934 calls up to 2002-06-01: no branch on the common path).

// simplification: draws, creates the matches and advances the round: it does not run twice. Original only; the copy takes the branches.

// simplification: adds the illness risk (does not run twice; the common path does nothing). Original only; the copy takes
// the branches.

/// Reads a u32 at a as usize.
pub(crate) unsafe fn read_ptr(a: usize) -> usize {
    read_u32(a) as usize
}

/// base + i × size with signed index (like the original's movsx).
pub(crate) fn index_addr(base: usize, i: i32, size: usize) -> usize {
    base.wrapping_add((i as isize).wrapping_mul(size as isize) as usize)
}

/// Address of tie k (0x35 bytes) of round r: [[cup + 0xad] + 4r] + 0x35k.
pub(crate) unsafe fn tie_of_round(cup: Cup, r: i32, k: i32) -> usize {
    index_addr(read_ptr(index_addr(read_ptr(cup.addr() + cup::TIE_TABLES), r, 4)), k, 0x35)
}

/// Address of round r's 0x68-byte entry in [cup + 0xa3] (+0x18 team slots, +0x1a ties).
pub(crate) unsafe fn round_entry(cup: Cup, r: i32) -> usize {
    index_addr(read_ptr(cup.addr() + cup::ROUND_TABLE), r, 0x68)
}

/// Address of cup team t's 6-byte entry in [cup + 0xa7] (+0 club, +4 level).
pub(crate) unsafe fn cup_team_entry(cup: Cup, t: i16) -> usize {
    index_addr(read_ptr(cup.addr() + cup::TEAM_TABLE), t as i32, 6)
}

/// Memory regions of all rounds' tie arrays (plus 0xb67a34), for the comparers.
pub(crate) unsafe fn all_ties_regions(cup: Cup) -> Vec<(usize, usize)> {
    let mut v = vec![(G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    for r in 0..(cup.round_count() as i32).max(0) {
        let f = read_ptr(index_addr(read_ptr(cup.addr() + cup::TIE_TABLES), r, 4));
        let n = read_i16(round_entry(cup, r) + cup_round::TIES) as i32;
        if f != 0 && n > 0 {
            v.push((f, n as usize * 0x35));
        }
    }
    v
}

/// Shows Cup.cpp's "Memory Allocation Error" box for a line and text, then exits the game like the original.
pub(crate) unsafe fn fatal_memory_error_box(row: u32, text: usize) -> ! {
    let version: unsafe extern "C" fn(*mut u8, *mut u8, u32, usize) -> usize = core::mem::transmute(FN_UTILS_GET_VERSION_STRING);
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let translate: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let exit: unsafe extern "C" fn(i32) -> ! = core::mem::transmute(FN_CRT_EXIT);
    let (mut nome, mut ext) = ([0u8; 256], [0u8; 256]);
    exe::crt_strtok(0x9b55ac, 0, 0, nome.as_mut_ptr(), ext.as_mut_ptr());
    let s = version(nome.as_mut_ptr(), ext.as_mut_ptr(), row, text);
    format(0xae24d0, 0x9a8120, s, nome.as_ptr(), ext.as_ptr(), row, text);
    translate(0xae28bc, 0x9a8108);
    translate(0xae26c4, 0x9a7ff8, 0xae24d0usize);
    exe::gui_show_message_box(0xae28bc, 0xae26c4, 0);
    write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
    exe::game_fatal_cleanup();
    exe::shared_noop_ret0_5a8f60();
    exit(-1)
}

/// The open draw of the round's teams: takes the teams out of the round ties, shuffles them and puts each one in a
/// drawn tie (empty ones first), drawing the side when both slots are free, and sets the link to the next round.
/// `randomize_round_teams(cup, round)`. 1) It takes the teams out of the ties (`cup_round::TIES` of the round) into an
/// array of 7 bytes per slot (`exe::crt_malloc` of 7 × slots `cup_round::TEAMS`; out of memory, box of line `0xe7f` and
/// the game stops): the home team (`+0`, with the link `+0xe/+0xa`) and the away team (`+2`, with `+0x10/+0xc`), each
/// with the team level (`+4` of the team); the tie slot becomes −2 (free); with no team (−1), the entry stays −1 (with
/// `0xff` in the level). 2) Shuffles: for each position, swaps with the entry drawn among all of them
/// (`exe::utils_random(n)`). 3) Each entry with a team goes to a drawn tie (`exe::utils_random` over the ties), moving
/// round in a circle: on the first pass only ties with both slots empty (< 0); then any with a free slot (−2); after
/// going all the way round on the second pass, box of line `0xf4c` and it exits (the second-pass flag is never reset to
/// zero). With both slots free, it draws the side (`exe::utils_random(2)`: ≠ 0 home). The team carries its link
/// (`+0xe/+0xa` or `+0x10/+0xc`) and, with a link, the tie of the next round receives the round (`set_feeder_round`),
/// the drawn tie (`set_feeder_tie`) and the side (`set_feeder_side`: 1 home, 0 away). Frees the array
/// (`exe::crt_free`).
/// Original: `Cup::randomize_round_teams` (0x51e220, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn randomize_round_teams(cup: usize, round: u32) {
    let r = round as i16 as i32;
    let slots = read_i16(round_entry(Cup(cup), r) + cup_round::TEAMS) as i32;
    let array = exe::crt_malloc(slots.wrapping_mul(7) as u32);
    if array == 0 {
        fatal_memory_error_box(0xe7f, 0x9b574c); // "CUP::randomize_round_teams() : Cannot allocate memory"
    }
    let entry = |i: i16| index_addr(array, i as i32, 7);
    // 1) the teams come out of the fixtures
    let mut n: i16 = 0;
    let mut k: i32 = 0;
    while (k as i16) < read_i16(round_entry(Cup(cup), r) + cup_round::TIES) {
        for (lado, ligado, jogo) in [(0usize, 0xeusize, 0xausize), (2, 0x10, 0xc)] {
            let t = tie_of_round(Cup(cup), r, k as i16 as i32);
            let e = entry(n);
            n = n.wrapping_add(1);
            let team = read_i16(t + lado);
            if team != -1 {
                write_u16(e, team as u16);
                write_u16(e + 2, read_i16(t + ligado) as u16);
                write_u16(e + 4, read_i16(t + jogo) as u16);
                write_u8(e + 6, read_u8(cup_team_entry(Cup(cup), team) + 4)); // the team’s level
                write_u16(t + lado, 0xfffe); // the place stays free
            } else {
                write_u16(e, 0xffff);
                write_u8(e + 6, 0xff);
            }
        }
        k += 1;
    }
    // 2) o embaralhamento
    if n > 0 {
        let mut p = array;
        for _ in 0..n as i32 {
            let q = entry(exe::utils_random(n as i32) as i16);
            let (a, b, c) = (read_u32(q), read_i16(q + 4), read_u8(q + 6));
            write_u32(q, read_u32(p));
            write_u16(q + 4, read_i16(p + 4) as u16);
            write_u8(q + 6, read_u8(p + 6));
            write_u32(p, a);
            write_u16(p + 4, b as u16);
            write_u8(p + 6, c);
            p += 7;
        }
    }
    // 3) each team goes to a drawn tie
    let mut second_return = false;
    let mut i: i16 = 0;
    while i < n {
        let e = entry(i);
        i = i.wrapping_add(1);
        if read_i16(e) == -1 {
            continue;
        }
        let mut s = exe::utils_random(read_i16(round_entry(Cup(cup), r) + cup_round::TIES) as i32) as i16;
        let start = s;
        let home = loop {
            let t = tie_of_round(Cup(cup), r, s as i32);
            let (home_team, away_team) = (read_i16(t), read_i16(t + 2));
            if second_return || (home_team < 0 && away_team < 0) {
                let home_free = home_team == -2;
                if away_team == -2 {
                    if home_free && exe::utils_random(2) != 0 {
                        covered!("cpq_11 home side draw");
                        break true;
                    }
                    break false;
                }
                if home_free {
                    break true;
                }
            }
            s = s.wrapping_add(1);
            if s >= read_i16(round_entry(Cup(cup), r) + cup_round::TIES) {
                s = 0;
            }
            if s == start {
                if second_return {
                    show_error_at(0x9b55ac, 0xf4c);
                    exe::crt_free(array);
                    return;
                }
                second_return = true;
            }
        };
        let t = tie_of_round(Cup(cup), r, s as i32);
        let (lado, ligado, jogo) = if home { (0usize, 0xeusize, 0xausize) } else { (2, 0x10, 0xc) };
        write_u16(t + lado, read_i16(e) as u16);
        write_u16(t + ligado, read_i16(e + 2) as u16);
        write_u16(t + jogo, read_i16(e + 4) as u16);
        let next = read_i16(e + 2);
        if next != -1 {
            let v = CupTie(tie_of_round(Cup(cup), next as i32, read_i16(e + 4) as i32));
            v.set_feeder_round(round as u16);
            v.set_feeder_tie(s as u16);
            v.set_feeder_side(home as u16);
        }
    }
    exe::crt_free(array);
}

/// Swaps the word pairs `separate_shared_stadium_ties` swaps in tie t: home/away (+0/+2), +0xe/+0x10 and +0xa/+0xc.
pub(crate) unsafe fn swap_tie_sides(t: usize) {
    for (a, b) in [(0usize, 2usize), (0xe, 0x10), (0xa, 0xc)] {
        let (x, y) = (read_i16(t + a), read_i16(t + b));
        write_u16(t + a, y as u16);
        write_u16(t + b, x as u16);
    }
}

/// Swaps home and away in the later tie whose team shares a stadium with a team of an earlier tie of the round, and
/// sets the side in the linked ties. `separate_shared_stadium_ties(cup, round)`: for each tie `i` of the round, it
/// looks for the first `j > i` whose home team (or, failing that, the away team) shares the stadium (`club::STADIUM`,
/// not null) with the home (or the away) team of `i`; if found, it swaps tie `j` (home and away, `+0xa/+0xc` and
/// `+0xe/+0x10`) and fixes the side (`+8`) of the linked ties in the next round: the one at
/// `home_link_round()`/`home_link_tie()` becomes 1 (home), the one at `away_link_round()`/`away_link_tie()` becomes 0.
/// The two fixtures in the same stadium no longer fall on the same side.
/// Original: `Cup::separate_shared_stadium_ties` (0x522610, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn separate_shared_stadium_ties(cup: usize, round: u32) {
    let r = round as i16 as i32;
    let stadium = |t: i16| read_u32(read_ptr(cup_team_entry(Cup(cup), t)) as usize + club::STADIUM);
    let mut n = read_i16(round_entry(Cup(cup), r) + cup_round::TIES);
    let mut i: i32 = 0;
    while (i as i16) < n {
        let fi = tie_of_round(Cup(cup), r, i as i16 as i32);
        let home_i = read_i16(fi);
        let mut j = i + 1;
        while (j as i16) < n {
            let fj = CupTie(tie_of_round(Cup(cup), r, j as i16 as i32));
            let mut dividem = false;
            for side in [0usize, 2] {
                let a = if side == 0 { home_i } else { read_i16(fi + 2) };
                let b = read_i16(fj.addr() + side);
                if a != -1 && b != -1 {
                    covered!("cpq_11 stadium compared");
                    let (sa, signed_byte_at) = (stadium(a), stadium(b));
                    if sa == signed_byte_at && sa != 0 {
                        dividem = true;
                        break;
                    }
                }
            }
            if dividem {
                swap_tie_sides(fj.addr());
                let next = fj.home_link_round();
                if next != -1 {
                    write_u16(tie_of_round(Cup(cup), next as i32, fj.home_link_tie() as i32) + 8, 1);
                }
                let next = fj.away_link_round();
                if next != -1 {
                    write_u16(tie_of_round(Cup(cup), next as i32, fj.away_link_tie() as i32) + 8, 0);
                }
                break;
            }
            j += 1;
        }
        n = read_i16(round_entry(Cup(cup), r) + cup_round::TIES);
        i += 1;
    }
}

/// Side-effect-free `comp_util_scale_by_round`: value between low and high byte by round (midpoint with a single round); returns the
/// original eax and the byte.
pub(crate) fn interpolate_by_round(low: u32, high: u32, round: u32, rounds: u32) -> (u32, i8) {
    let (b, a) = (low as u8 as i8 as i32, high as u8 as i8 as i32);
    let n = rounds as u16 as i16 as i32;
    if n == 1 {
        let s = b.wrapping_add(a);
        let t = s.wrapping_sub(s >> 31); // cdq; sub eax, edx
        let v = (t >> 1) as i8;
        ((t as u32 & 0xffff_ff00) | v as u8 as u32, v)
    } else {
        let q = a.wrapping_sub(b).wrapping_mul(round as u16 as i16 as i32).wrapping_div(n - 1); // the average per round
        (q as u32, q as i8)
    }
}

/// Level read_i8(+4 + signed) of a cup entry.
pub(crate) unsafe fn entry_level(e: usize) -> i32 {
    read_i8(e + 4) as i32
}

/// Reputation (+0x80) of the club (+0) of a cup entry.
pub(crate) unsafe fn entry_club_reputation(e: usize) -> i32 {
    read_i16(read_usize(e) + club::REPUTATION) as i32
}

/// qsort comparer of the cup entries by level (`+4`), highest first; on a tie, by club reputation (`+0x80`), lowest
/// first.
///
/// `cup_compare_entries_by_level_desc(a, b)`: the qsort of the cup entries (draws of the UEFA Cup, the Intertoto and
/// the cups of Japan and Scotland). Hot (called by qsort): no counter.
/// Original: `cup_compare_entries_by_level_desc` (0x522190, Cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn cup_compare_entries_by_level_desc(a: usize, b: usize) -> i32 {
    let r = entry_level(b) - entry_level(a); // the highest level first
    if r != 0 {
        return r;
    }
    entry_club_reputation(a) - entry_club_reputation(b)
}

/// qsort comparator of cup entries by level (+4), lowest first; on a tie by club reputation (+0x80), lowest first
/// Original: `cup_compare_entries_by_level_asc` (0x5221c0, Cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn cup_compare_entries_by_level_asc(a: usize, b: usize) -> i32 {
    let r = entry_level(a) - entry_level(b); // the lowest level first
    if r != 0 {
        return r;
    }
    entry_club_reputation(a) - entry_club_reputation(b)
}

/// Moves the club's professional status byte (+0x64) to valor: down if above (baixar ≠ 0), up if below otherwise.
pub(crate) unsafe fn cap_professional_status(club: Club, value: i8, baixar: u32) {
    let p = (club.addr() + club::PROFESSIONAL_STATUS) as *mut i8;
    let muda = if baixar != 0 { *p > value } else { *p < value };
    if muda {
        covered!("cpp_13 division ceiling");
        *p = value; // o teto novo
    }
}

/// Body of `decide_fixture_winner`: the winning side of a fixture (goals, extra time, penalties) as `Some(side)`, or `None` on a draw
/// that is also level on penalties under their rule.
///
/// The original routine shows the "Error" box with line 0x97e and goes on to walkover and points: the caller runs the
/// whole original routine, which redoes the only thing already written (+0x3d/+0x3e = 1 with bit 0x10, idempotent).
pub(crate) unsafe fn fixture_winner_side(this: Cup, f: Fixture) -> Option<u32> {
    let fl = (f.tie_rules() as i16) as u16;
    if fl & 0x10 != 0 {
        f.set_home_result_mark(result_mark::LEVEL);
        f.set_away_result_mark(result_mark::LEVEL);
    }
    let (g1, g2) = (f.home_goals(), f.away_goals());
    if g1 > g2 {
        if f.home_result_mark() == result_mark::LEVEL {
            f.set_home_result_mark(result_mark::WON);
        }
        if fl & 0x2000 != 0 {
            f.set_home_result_mark(f.home_result_mark().wrapping_sub(3));
        }
        return Some(1);
    }
    if g1 < g2 {
        if f.away_result_mark() == result_mark::LEVEL {
            f.set_away_result_mark(result_mark::WON);
        }
        if fl & 0x2000 != 0 {
            f.set_away_result_mark(f.away_result_mark().wrapping_sub(3));
        }
        return Some(2);
    }
    if fl & 2 != 0 {
        let (a1, a2) = (f.home_goals_extra_time(), f.away_goals_extra_time());
        if a1 > a2 {
            covered!("cpm_1 match in extra time");
            let c = f.home_result_mark();
            if c == 1 {
                f.set_home_result_mark(result_mark::WON);
            } else if fl & 0x2000 != 0 {
                f.set_home_result_mark(c.wrapping_sub(3));
            } else {
                f.set_home_result_mark(result_mark::WON_EXTRA_TIME);
            }
            return Some(1); // the home team in extra time
        }
        if a1 < a2 {
            let c = f.away_result_mark();
            if c == 1 {
                f.set_away_result_mark(result_mark::WON);
            } else if fl & 0x2000 != 0 {
                f.set_away_result_mark(c.wrapping_sub(3));
            } else {
                f.set_away_result_mark(result_mark::WON_EXTRA_TIME);
            }
            return Some(2); // the away team in extra time
        }
    }
    if fl & 0x21 != 0 {
        let (p1, p2) = (f.home_penalties(), f.away_penalties());
        // the penalty code: 4, or 5 without bit 1 of the rule (not al; and al, 1; or al, 4)
        let penalties = ((!(fl as u8)) & 1 | 4) as i8;
        if p1 > p2 {
            let c = f.home_result_mark();
            if c == 1 {
                f.set_home_result_mark(result_mark::WON);
            } else if fl & 0x2000 != 0 {
                f.set_home_result_mark(c.wrapping_sub(3));
            } else {
                f.set_home_result_mark(penalties);
            }
            return Some(1);
        }
        if p1 < p2 {
            let c = f.away_result_mark();
            if c == 1 {
                f.set_away_result_mark(result_mark::WON);
            } else if fl & 0x2000 != 0 {
                f.set_away_result_mark(c.wrapping_sub(3));
            } else {
                f.set_away_result_mark(penalties);
            }
            return Some(2);
        }
        return None; // draw in the penalties: the original’s box
    }
    Some(fixture_winner_after_penalties(this, f))
}

/// The end of `fixture_winner_side` after the penalties: the walkover (`0x800` home, `0x1000` away, code 8) and the
/// points (`0x2000`: both codes down by one, then the lower seed); otherwise 0. The original also reaches it after the
/// penalty draw's error box.
pub(crate) unsafe fn fixture_winner_after_penalties(this: Cup, f: Fixture) -> u32 {
    let fl = (f.tie_rules() as i16) as u16;
    if fl & 0x800 != 0 {
        f.set_home_result_mark(result_mark::WALKOVER); // Walkover in favour of the home team
        return 1;
    }
    if fl & 0x1000 != 0 {
        f.set_away_result_mark(result_mark::WALKOVER);
        return 2;
    }
    if fl & 0x2000 == 0 {
        return 0;
    }
    let a = f.home_result_mark().wrapping_sub(1);
    let c = f.away_result_mark().wrapping_sub(1);
    f.set_home_result_mark(a);
    f.set_away_result_mark(c);
    if a < c {
        return 1;
    }
    if a > c {
        return 2;
    }
    // tie on points: the lower seed (byte +4 of the 6-byte entry [this+0xa7], +0x3e entries)
    let n = this.team_count();
    if n <= 0 {
        return 2;
    }
    let (c1, c2) = (f.home_club(), f.away_club());
    let (mut s1, mut s2) = (0i8, 0i8);
    let t = this.team_table();
    for k in 0..n as usize {
        let e = t + 6 * k;
        if read_usize(e) == c1.addr() {
            s1 = read_i8(e + 4);
        }
        if read_usize(e) == c2.addr() {
            s2 = read_i8(e + 4);
        }
    }
    if s1 < s2 { 1 } else { 2 }
}

/// Decides who goes through in a cup match (1 home, 2 away, 0 nobody) by the rule (`tie_rules()`), storing each side's
/// code (`home_result_mark()`/`away_result_mark()`). `decide_fixture_winner(game)` (fixture): by the score
/// (`home_goals()`/`away_goals()`), extra time (bit 2, `home_goals_extra_time()`/`away_goals_extra_time()`), penalties
/// (bits `0x21`, `home_penalties()`/`away_penalties()`), the walkover (`0x800`/`0x1000`) and the points (`0x2000`:
/// codes −1 and the seeded team). The code of each side (`home_result_mark()`/`away_result_mark()`): 2 won, 3 in extra
/// time, 4/5 on penalties, 8 walkover; −3 with `0x2000`. Null fixture: the error box (Cup.cpp, line 0x8df) and −1. A draw
/// on penalties: the error box (line 0x97e) and then the walkover and points rules (`fixture_winner_after_penalties`).
/// Original: `Cup::decide_fixture_winner` (0x51c020, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn decide_fixture_winner(this: usize, game: usize) -> u32 {
    if game == 0 {
        show_error_at(0x9b55ac, 0x8df);
        return u32::MAX;
    }
    if let Some(r) = fixture_winner_side(Cup(this), Fixture(game)) {
        return r;
    }
    // a draw on penalties: the box (the original first formats the scores into a local it never shows), then the rest
    show_error_at(0x9b55ac, 0x97e);
    fixture_winner_after_penalties(Cup(this), Fixture(game))
}

/// Body of `decide_tie_winner`: the winning side of a tie over its legs, or None on an unresolved penalty draw.
pub(crate) unsafe fn tie_winner_side(conf: usize, j: Fixture) -> Option<u32> {
    let t = |k: usize| read_i8(conf + k);
    let fl = (j.tie_rules() as i16) as u16;
    if t(cup_tie::NEXT_MATCH) as u8 != 1 {
        // first leg (or single match) of the tie: 3
        if fl & 0x10 != 0 {
            let lado1 = if t(cup_tie::FIRST_MATCH_HOME_GOALS) != t(cup_tie::FIRST_MATCH_AWAY_GOALS) {
                t(cup_tie::FIRST_MATCH_HOME_GOALS) > t(cup_tie::FIRST_MATCH_AWAY_GOALS)
            } else if t(cup_tie::FIRST_MATCH_HOME_EXTRA_TIME_GOALS) != t(cup_tie::FIRST_MATCH_AWAY_EXTRA_TIME_GOALS) {
                t(cup_tie::FIRST_MATCH_HOME_EXTRA_TIME_GOALS) > t(cup_tie::FIRST_MATCH_AWAY_EXTRA_TIME_GOALS)
            } else {
                t(cup_tie::FIRST_MATCH_HOME_PENALTIES) > t(cup_tie::FIRST_MATCH_AWAY_PENALTIES)
            };
            write_i8(j.addr() + if lado1 { 0x3d } else { 0x3e }, 1);
        } else if fl & 0x2000 != 0 {
            let pairs = [(0x14, 0x15), (0x18, 0x19), (0x1a, 0x1b)];
            match pairs.iter().find(|p| t(p.0) != t(p.1)) {
                Some(&(a, b)) => {
                    let side = if t(a) > t(b) { 0x3d } else { 0x3e };
                    write_i8(j.addr() + side, read_i8(j.addr() + side).wrapping_sub(3));
                }
                None => {
                    j.set_home_result_mark(j.home_result_mark().wrapping_sub(1));
                    j.set_away_result_mark(j.away_result_mark().wrapping_sub(1));
                }
            }
        }
        return Some(3);
    }
    // the second leg: the aggregate (goals +0x14 and +0x1f against +0x1e and +0x15, in 16 bits)
    let tot1 = (t(cup_tie::FIRST_MATCH_HOME_GOALS) as i16).wrapping_add(t(cup_tie::SECOND_MATCH_AWAY_GOALS) as i16);
    let tot2 = (t(cup_tie::SECOND_MATCH_HOME_GOALS) as i16).wrapping_add(t(cup_tie::FIRST_MATCH_AWAY_GOALS) as i16);
    let volta2 = t(cup_tie::FIRST_MATCH_AWAY_GOALS) as i16;
    if fl & 0x10 != 0 {
        // points: who won each match (score, extra time, penalties); one each: 4
        let side_return = if t(cup_tie::FIRST_MATCH_HOME_GOALS) != t(cup_tie::FIRST_MATCH_AWAY_GOALS) {
            t(cup_tie::FIRST_MATCH_HOME_GOALS) > t(cup_tie::FIRST_MATCH_AWAY_GOALS)
        } else if t(cup_tie::FIRST_MATCH_HOME_EXTRA_TIME_GOALS) != t(cup_tie::FIRST_MATCH_AWAY_EXTRA_TIME_GOALS) {
            t(cup_tie::FIRST_MATCH_HOME_EXTRA_TIME_GOALS) > t(cup_tie::FIRST_MATCH_AWAY_EXTRA_TIME_GOALS)
        } else {
            t(cup_tie::FIRST_MATCH_HOME_PENALTIES) > t(cup_tie::FIRST_MATCH_AWAY_PENALTIES)
        };
        let side_first_leg = if t(cup_tie::SECOND_MATCH_HOME_GOALS) != t(cup_tie::SECOND_MATCH_AWAY_GOALS) {
            t(cup_tie::SECOND_MATCH_HOME_GOALS) > t(cup_tie::SECOND_MATCH_AWAY_GOALS)
        } else if t(cup_tie::SECOND_MATCH_HOME_EXTRA_TIME_GOALS) != t(cup_tie::SECOND_MATCH_AWAY_EXTRA_TIME_GOALS) {
            t(cup_tie::SECOND_MATCH_HOME_EXTRA_TIME_GOALS) > t(cup_tie::SECOND_MATCH_AWAY_EXTRA_TIME_GOALS)
        } else {
            t(cup_tie::SECOND_MATCH_HOME_PENALTIES) > t(cup_tie::SECOND_MATCH_AWAY_PENALTIES)
        };
        if side_return == side_first_leg {
            j.set_home_result_mark(result_mark::LEVEL);
            j.set_away_result_mark(result_mark::LEVEL);
            return Some(4);
        }
        if side_return {
            j.set_away_result_mark(result_mark::WON);
            return Some(2);
        }
        j.set_home_result_mark(result_mark::WON);
        return Some(1);
    }
    if fl & 0x2000 != 0 {
        let pairs = [(0x43, 0x44), (0x47, 0x48), (0x49, 0x4a)];
        match pairs.iter().find(|p| read_i8(j.addr() + p.0) != read_i8(j.addr() + p.1)) {
            Some(&(a, b)) => {
                let side = if read_i8(j.addr() + a) > read_i8(j.addr() + b) { 0x3d } else { 0x3e };
                write_i8(j.addr() + side, read_i8(j.addr() + side).wrapping_sub(3));
            }
            None => {
                j.set_home_result_mark(j.home_result_mark().wrapping_sub(1));
                j.set_away_result_mark(j.away_result_mark().wrapping_sub(1));
            }
        }
        if j.home_result_mark() < -5 {
            return Some(1);
        }
        return Some(if j.away_result_mark() >= -5 { 4 } else { 2 });
    }
    if tot1 > tot2 {
        return Some(2); // agregado
    }
    if tot1 < tot2 {
        return Some(1);
    }
    covered!("cpm_1 tie level on aggregate");
    if fl & 0x800 != 0 {
        j.set_home_result_mark(result_mark::WALKOVER);
        return Some(1);
    }
    if fl & 0x1000 != 0 {
        j.set_away_result_mark(result_mark::WALKOVER);
        return Some(2);
    }
    if fl & 2 != 0 && t(cup_tie::SECOND_MATCH_HOME_EXTRA_TIME_GOALS) as u8 != 0xff {
        if fl & 0x4000 != 0 && (t(cup_tie::SECOND_MATCH_HOME_EXTRA_TIME_GOALS) as i32 + t(cup_tie::FIRST_MATCH_AWAY_GOALS) as i32) == (t(cup_tie::SECOND_MATCH_AWAY_EXTRA_TIME_GOALS) as i32 + t(cup_tie::FIRST_MATCH_HOME_GOALS) as i32) {
            if t(cup_tie::SECOND_MATCH_AWAY_EXTRA_TIME_GOALS) > t(cup_tie::FIRST_MATCH_AWAY_GOALS) {
                j.set_away_result_mark(result_mark::WON_ON_AWAY_GOALS);
                return Some(2);
            }
            if t(cup_tie::SECOND_MATCH_AWAY_EXTRA_TIME_GOALS) < t(cup_tie::FIRST_MATCH_AWAY_GOALS) {
                j.set_home_result_mark(result_mark::WON_ON_AWAY_GOALS);
                return Some(1);
            }
        }
        let x = t(cup_tie::SECOND_MATCH_AWAY_EXTRA_TIME_GOALS) as i32 - t(cup_tie::SECOND_MATCH_AWAY_GOALS) as i32;
        let y = t(cup_tie::SECOND_MATCH_HOME_EXTRA_TIME_GOALS) as i32 - t(cup_tie::SECOND_MATCH_HOME_GOALS) as i32;
        if y > x {
            j.set_home_result_mark(result_mark::WON_EXTRA_TIME);
            return Some(1);
        }
        if y < x {
            j.set_away_result_mark(result_mark::WON_EXTRA_TIME);
            return Some(2);
        }
    }
    if fl & 4 == 0 && fl & 0x4000 == 0 {
        // away goals (the second-leg away team, +0x15, against the first-leg one, +0x1f)
        let away = t(cup_tie::SECOND_MATCH_AWAY_GOALS) as i16;
        if volta2 < away {
            j.set_away_result_mark(result_mark::WON_ON_AWAY_GOALS);
            return Some(2);
        }
        if volta2 > away {
            j.set_home_result_mark(result_mark::WON_ON_AWAY_GOALS);
            return Some(1);
        }
    }
    if fl & 0x21 == 0 {
        return Some(4);
    }
    let (p1, p2) = (t(cup_tie::SECOND_MATCH_HOME_PENALTIES), t(cup_tie::SECOND_MATCH_AWAY_PENALTIES));
    let code = if fl & 1 != 0 { 4 } else { 5 };
    if p2 < p1 {
        j.set_home_result_mark(code);
        return Some(1);
    }
    if p2 > p1 {
        j.set_away_result_mark(code);
        return Some(2);
    }
    None
}

/// Decides a two-legged tie: in the first leg it marks the winner and returns 3; in the second leg it decides by
/// aggregate, walkover, extra time, away goals and penalties (1 or 2 the side through, 4 undecided). Convention:
/// thiscall, ret 8, `Cup.cpp`; `this` is not read. `decide_tie_winner(tie, game)` (tie, fixture): in the first leg
/// (`cup_tie::NEXT_MATCH` ≠ 1), it only marks the winner (points `0x10`: code 1; `0x2000`: −3, or −1 for both) and
/// returns 3. In the second leg, by the aggregate (`cup_tie::FIRST_MATCH_HOME_GOALS` +
/// `cup_tie::SECOND_MATCH_AWAY_GOALS` against `cup_tie::SECOND_MATCH_HOME_GOALS` + `cup_tie::FIRST_MATCH_AWAY_GOALS`):
/// 2 if the first side is ahead, 1 the second; level: walkover (`0x800`/`0x1000`, code 8), extra time (bit 2 with
/// `cup_tie::SECOND_MATCH_HOME_EXTRA_TIME_GOALS` ≠ `0xff`: with `0x4000` the away goals in it; code 6, otherwise the
/// extra-time difference, code 3), away goals (without 4 or `0x4000`, code 6) and penalties (`0x21`,
/// `cup_tie::SECOND_MATCH_HOME_PENALTIES`/`cup_tie::SECOND_MATCH_AWAY_PENALTIES`: code 4 with bit 1, otherwise 5);
/// nothing decided: 4. Points (`0x10`) and rule `0x2000` have their own branches. A draw on penalties: the error box
/// (Cup.cpp, line 0x11d1) and 4.
/// Original: `Cup::decide_tie_winner` (0x51f2f0, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn decide_tie_winner(_this: usize, tie: usize, game: usize) -> u32 {
    match tie_winner_side(tie, Fixture(game)) {
        Some(r) => r,
        None => {
            show_error_at(0x9b55ac, 0x11d1);
            4
        }
    }
}

/// the qsort comparison of the 7-byte draw entries: the higher seed (+6) first
/// Original: `cup_compare_draw_entries_by_seed` (0x51ebc0, Cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn cup_compare_draw_entries_by_seed(a: usize, b: usize) -> i32 {
    covered!("cpm_1 seeding order");
    read_i8(b + 6) as i32 - read_i8(a + 6) as i32 // the largest first
}

/// Date from day/month/year moved to weekday semana (-1 any) via Date::Date `exe::date_date_549f70` → (day of year, year low byte).
pub(crate) unsafe fn date_on_weekday(day: u32, month: u32, year: u32, week: u32) -> (u16, u8) {
    let mut d = [0u32; 2];
    exe::date_date_549f70((&mut d) as *mut [u32; 2] as *mut [u16; 4], day, month, year, week);
    (d[0] as u16, (d[0] >> 16) as u8)
}

/// Address of the 104-byte record of round rodada (signed word) from rodadas.
pub(crate) fn round_record_from_base(rounds: usize, round: u32) -> usize {
    rounds.wrapping_add((round as i16 as isize * 104) as usize)
}

/// stores the cup round draw date: the day number and the year offset from the base year
/// Original: `cup_set_round_draw_date` (0x521e60, Cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn cup_set_round_draw_date(rounds: usize, round: u32, day: u32, month: u32, years: u32, week: u32, base: u32) -> usize {
    let (d, a) = date_on_weekday(day, month, base.wrapping_add(years), week);
    let r = round_record_from_base(rounds, round);
    write_u16(r, d);
    write_u8(r + 2, a.wrapping_sub(base as u8)); // year of the draw
    r
}

/// stores the cup round match date, its match time and the venue flags
/// Original: `cup_set_round_match_date` (0x521eb0, Cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn cup_set_round_match_date(rounds: usize, round: u32, day: u32, month: u32, years: u32, week: u32, hour: u32, base: u32, mando: u32) -> usize {
    let (d, a) = date_on_weekday(day, month, base.wrapping_add(years), week);
    let r = CupRound(round_record_from_base(rounds, round));
    r.set_day((d) as i16); // match day
    r.set_year_offset(a.wrapping_sub(base as u8));
    r.set_time_slice(hour as u8);
    r.set_venue_value((mando) as usize);
    r.addr()
}

/// Address of cup round r: 104-byte record in [cup + 0xa3].
pub(crate) unsafe fn cup_cup_round(cup: Cup, r: i32) -> usize {
    (cup.round_table() as isize + r as isize * 104) as usize
}

/// Address of bracket row k of round r: [[cup + 0xad] + 4r] + 53k.
pub(crate) unsafe fn bracket_row(cup: Cup, r: i32, k: i32) -> usize {
    (*((cup.tie_tables() as isize + r as isize * 4) as *const usize) as isize + k as isize * 53) as usize
}

/// Address of the cup's 6-byte team slot v: [cup + 0xa7] + 6v.
pub(crate) unsafe fn team_slot(cup: Cup, v: i16) -> usize {
    (cup.team_table() as isize + v as isize * 6) as usize
}

/// Copies the round rules onto the match and, with a decision on a draw, marks who goes through by both sides' levels.
/// It passes the rules of the match's round (word `cup_round::TWO_LEG_TIE_RULES` of round `game.round_number()`) to the
/// match flags (`fixture::TIE_RULES`, OR). With flag `0x800` (decides who goes through on a draw), the level (byte `+4`
/// of the slot, signed) of the two sides of tie `key` decides: home team lower removes `0x800` and sets `0x1000`;
/// higher keeps `0x800`; equal removes `0x800` and sets 1.
/// Original: `Cup::apply_round_rules_to_match` (0x521d60, Cup.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn apply_round_rules_to_match(cup: usize, game: usize, key: i32) {
    let game = Fixture(game);
    let r = game.round_number() as i32;
    let marks = (game.addr() + fixture::TIE_RULES) as *mut u16;
    let m = core::ptr::read_unaligned(marks) | read_u16(cup_cup_round(Cup(cup), r) + cup_round::TWO_LEG_TIE_RULES);
    core::ptr::write_unaligned(marks, m);
    if m & 0x800 == 0 {
        return;
    }
    let row = bracket_row(Cup(cup), r, key);
    let level = |o: usize| read_i8(team_slot(Cup(cup), read_i16(row + o)) + 4);
    let (a, b) = (level(0), level(2));
    let m = if a < b { (m ^ 0x800) | 0x1000 } else if a > b { m | 0x800 } else { (m ^ 0x800) | 1 };
    core::ptr::write_unaligned(marks, m);
}

/// Returns the tie of the match's round (`round_number()`) that holds the match's home club (`home_club_id()`), or -1
/// if none. It looks at both sides of each tie (53 bytes; a negative slot is empty). The number of ties is word
/// `cup_round::TIES` of the round. Null match: the error box (Cup.cpp, line 0x387) and -1.
/// Original: `Cup::find_tree_slot_for_fixture` (0x519c90, Cup.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn find_tree_slot_for_fixture(cup: usize, game: usize) -> i32 {
    let game = Fixture(game);
    if game.is_null() {
        show_error_at(0x9b55ac, 0x387);
        return -1;
    }
    let r = game.round_number() as i32;
    let n = read_i16(cup_cup_round(Cup(cup), r) + cup_round::TIES) as i32;
    let home = game.home_club_id();
    for i in 0..n {
        let row = bracket_row(Cup(cup), r, i);
        for o in [0, 2] {
            let v = read_i16(row + o);
            if v >= 0 && *(read_usize(team_slot(Cup(cup), v)) as *const usize) == home {
                return i;
            }
        }
    }
    -1
}

/// Returns the cup match importance by round and the first-leg score difference. The importance is the match stage
/// `round_number()` minus `round_count()` plus the cup's `importance_bias()`, at least 1; in `margin` it puts the
/// first-leg score difference (`home_aggregate()`/`away_aggregate()`, `0xff` with no first leg) for side `second`, plus
/// 1 (`0xff` below 1). Returns only `al`.
/// Original: `cup_match_importance` (0x5221f0, Cup.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn cup_match_importance(cup: usize, fixture: usize, second: u8, margin: *mut u8) -> u8 {
    let cup = Cup(cup);
    let fixture = Fixture(fixture);
    let mut al = (fixture.round_number() as u8).wrapping_sub(cup.round_count() as u8).wrapping_add(cup.importance_bias());
    if (al as i8) < 1 {
        al = 1;
    }
    let first_leg = fixture.home_aggregate() as u8;
    if first_leg != 0xff {
        let second_leg = fixture.away_aggregate() as u8;
        *margin = if second == 0 { second_leg.wrapping_sub(first_leg) } else { first_leg.wrapping_sub(second_leg) }.wrapping_add(1);
        if (*margin as i8) < 1 {
            *margin = 0xff;
        }
    }
    al
}

/// Outside friendlies, calls the competition's virtual `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS` and posts news
/// item `0x10` about the team's result (club, competition, outcome, result category, the match, the next round),
/// delivered by scope, to the competition region (final and third-place match) or to the club manager. Convention:
/// thiscall, ret `0x14`, `Cup.cpp`, SEH frame with no destructor. `add_team_result_news(club, outcome, a3, p, a5)`
/// (club, outcome, a3, match, a5): friendly (`exe::friendly_is_friendly_competition`), 0. The competition's virtual
/// `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS` (`G_COMP_OBJECT_TABLE` by the id at `+4`) with the club, the outcome,
/// a3, the output (`0xff`), the match and a5; −1 from it or no match: 0. News item `0x10` (local): 0 the club, 1 the
/// competition, 2 the outcome, 3 the result category (`exe::comp_util_classify_tie_result_for_news`), 4 what the
/// virtual returned, the match from data item 5 on (`exe::comp_util_write_fixture_to_news_slots`, which advances the
/// cursor) and at the cursor the next round (`cup_round::ROUND_CODE` of round `round_number()` + 1, up to
/// `round_count()` − 1; `0x8c` or outside: −1). Output ≠ `0xff`: delivery by scope (`exe::news_send_by_scope`). Outcome
/// 1 in round `0x96` or 3 in `0x8c` (`round_name()`): to the competition region (`exe::news_send_to_comp_region`);
/// otherwise to the club manager (`exe::news_send_to_club_manager`). Returns 1.
/// Original: `Cup::add_team_result_news` (0x519690, Cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn add_team_result_news(cup: usize, club: usize, outcome: u32, a3: u32, p: usize, a5: u32) -> u32 {
    let cup = Cup(cup);
    let p = Fixture(p);
    let club = Club(club);
    // simplification: the original writes only the output byte into a stack dword and pushes the dword; 0x786090 reads the byte
    let mut out: u32 = 0xff;
    if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), read_usize(cup.addr() + 4)) != 0 {
        return 0;
    }
    let comp = read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(read_usize(read_usize(cup.addr() + 4)).wrapping_mul(4)));
    let virtual44: unsafe extern "thiscall" fn(usize, usize, u32, u32, *mut u32, usize, u32) -> i32 = core::mem::transmute(read_usize(read_usize(comp) + comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS));
    let r = virtual44(comp, club.addr(), outcome, a3, &mut out, p.addr(), a5);
    if r == -1 || p.is_null() {
        return 0;
    }
    covered!("cpx_13 outcome news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x10, 0);
    exe::newsitem_set_slot(n, 0, read_usize(club.addr()) as u32);
    exe::newsitem_set_slot(n, 1, read_usize(read_usize(cup.addr() + 4)) as u32);
    exe::newsitem_set_slot(n, 2, outcome as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 3, exe::comp_util_classify_tie_result_for_news(club, p) as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 4, r as u32);
    // simplification: the cursor is a stack dword with 5 in the low byte (the rest is leftover); only the low byte counts
    let mut cursor = [5u8, 0, 0, 0];
    exe::comp_util_write_fixture_to_news_slots(p, n, cursor.as_mut_ptr());
    let k = p.round_number() as i32;
    let proxima = if k < cup.round_count() as i32 - 1 {
        let v = read_i16(cup.round_table().wrapping_add((k as usize).wrapping_mul(cup_round::SIZE)) + cup_round::ROUND_CODE + 0x68);
        if v != 0x8c { v as i32 } else { -1 }
    } else {
        -1
    };
    exe::newsitem_set_slot(n, cursor[0] as i8, proxima as u32);
    let news = read_usize(G_NEWS);
    if out as u8 != 0xff {
        let nation = club.nation();
        let continent = if !nation.is_null() { nation.continent() } else { 0 };
        exe::news_send_by_scope(news, n, club, read_usize(cup.addr() + 4), nation, continent, out);
        return 1;
    }
    let round = p.round_name();
    if (outcome as u8 == 1 && round == 0x96) || (outcome as u8 == 3 && round == 0x8c) {
        exe::news_send_to_comp_region(news, n, read_usize(cup.addr() + 4));
    } else {
        exe::news_send_to_club_manager(news, n, club);
    }
    1
}

/// Tells whether the cup is complete: it has started (`run_by_stages()`) and, when asked for the stages with no stage
/// set (`stage_index()`), all stages up to the current one are complete and the current one is the last.
/// `check_complete(stages, _x)`: 0 if the cup has not started (`run_by_stages()`). With `stages` = 1 and no stage set
/// (`stage_index()` = `stage_index::MAIN`): each stage from 0 up to the current one (`current_stage()`, array
/// `stages()`) must be complete (method `comp_vtable::CHECK_COMPLETE` with 0, 1) and the current one must be the last
/// (`stage_count()` − 1); otherwise 0. Apart from that, 1.
/// Original: `Cup::check_complete` (0x521e00, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn cup_check_complete(this: usize, stages: u32, _x: u32) -> u8 {
    let this = Cup(this);
    if this.run_by_stages() == 0 {
        return 0;
    }
    if stages != 1 || this.stage_index() != stage_index::MAIN {
        return 1;
    }
    let mut i = 0i32;
    while i <= this.current_stage() as i32 {
        let stage = read_usize(this.stages().wrapping_add(i as usize * 4));
        let completa: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::CHECK_COMPLETE));
        if completa(stage, 0, 1) == 0 {
            return 0; // an incomplete stage
        }
        i += 1;
    }
    (this.current_stage() as i32 >= (this.stage_count() as i32).wrapping_sub(1)) as u8
}

/// In rounds with set dates, moves each round fixture to the weekday and time slot of its match-day slot, with the
/// news, the stadium and the calendar; the used slot becomes empty. Convention: thiscall, ret 8, `Cup.cpp`, SEH frame
/// with no destructor on the normal path (the local news items, date and list). `move_round_fixtures_to_set_dates(data,
/// round)` (date, round), called from the round set-up (`0x51c800`, in Rust). The local news item `0x14` is built right
/// away (`exe::new_newsitem`). A round (`0x68` bytes at `+0xa3`) with `tie_rules::FIXED_DATES` in
/// `cup_round::TIE_RULES` and the first slot set (`cup_round::SLOT_CODE` ≠ `0xff`): the cup fixtures on that date and
/// time slot (collect_round_fixtures). With fixtures, the news carries the cup id, `stage_label()`, the round code
/// (`+7`) and whether the round is two-legged (`cup_round::LEGS` = 2). Each fixture of the league's type
/// (`fixture::STAGE_INDEX`) takes a slot (7 bytes from `cup_round::SLOT_VENUE`: `+0` stadium rules, `+4` weekday
/// (`cup_round::SLOT_WEEKDAY`), `+5` time slot (`cup_round::SLOT_TIME_SLICE`), `+6` type (`cup_round::SLOT_CODE`); up
/// to 8, up to the first `0xff`): on the round date, it goes to the slot's weekday (`exe::new_date` in an 8-byte block
/// from `exe::crt_operator_new`, `exe::date_get_nearest_weekday`, freed afterwards), with news item 3 to the clubs
/// outside type 3, leaves the calendar (`exe::fixture_manager_remove_fixture`), takes the slot's date, time slot and
/// type, the stadium (`exe::stadium_set_fixture_venue`) and goes back in (`exe::fixture_manager_add_fixture`); without
/// the cup still in `G_COMP_OBJECT_TABLE`, it stops; otherwise the slot becomes `0xff`. With or without the change,
/// news item `0x14` goes to the clubs if one has a human manager. With no slot (end of the slots or an empty slot):
/// only the news, with the fixture data.
/// Original: `Cup::move_round_fixtures_to_set_dates` (0x51ebe0, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn move_round_fixtures_to_set_dates(this: usize, data: usize, round: u32) {
    let this = Cup(this);
    let mut news = [0u32; 0x38];
    let n1 = news.as_mut_ptr() as usize;
    exe::new_newsitem(n1, 0x14, 0);
    let id = read_usize(read_usize(this.addr() + 4));
    let e = cup_round_entry(this, round);
    if read_i16(e + cup_round::TIE_RULES) as u16 & (tie_rules::FIXED_DATES as u16) == 0 || read_u8(e + cup_round::SLOT_CODE) == 0xff {
        return;
    }
    let mut list = [0u8; 0x10];
    let l = Llist(list.as_mut_ptr() as usize);
    exe::new_llist(l);
    if collect_round_fixtures(this, data, round, l) != 0 {
        exe::newsitem_set_slot(n1, 0, read_usize(read_usize(this.addr() + 4)) as u32);
        exe::newsitem_set_slot(n1, 1, this.stage_label() as i32 as u32);
        exe::newsitem_set_slot(n1, 2, read_i16(cup_round_entry(this, round) + 7) as i32 as u32);
        exe::newsitem_set_slot(n1, 5, (read_u8(cup_round_entry(this, round) + cup_round::LEGS) == 2) as u32);
        // match news item 0x14 (data 3, 4, 6, 7, 8) to both clubs, if either has a human manager
        let news_of_game = |c1: usize, c2: usize, i1: usize, i2: usize, est: usize, day: u16, year: u16| {
            if cup_has_human_manager(c1) || cup_has_human_manager(c2) {
                if cup_has_human_manager(c1) {
                    exe::newsitem_set_slot(n1, 3, i1 as u32);
                    exe::newsitem_set_slot(n1, 4, i2 as u32);
                } else {
                    exe::newsitem_set_slot(n1, 3, i2 as u32);
                    exe::newsitem_set_slot(n1, 4, i1 as u32);
                }
                exe::newsitem_set_slot(n1, 6, est as u32);
                exe::newsitem_set_slot(n1, 7, day as u32);
                exe::newsitem_set_slot(n1, 8, year as u32);
                exe::news_send_to_club_manager(read_usize(G_NEWS), n1, c1);
                exe::news_send_to_club_manager(read_usize(G_NEWS), n1, c2);
            }
        };
        l.set_cursor(l.head());
        let mut j = 0usize;
        let mut f = exe::llist_get_next(l);
        while f != 0 {
            if this.stage_index() == read_u8(f + fixture::STAGE_INDEX) {
                let e = cup_round_entry(this, round);
                if j < 0x38 && read_u8(e + j + cup_round::SLOT_CODE) != 0xff {
                    let mut buf = [0u8; 0x50];
                    let r = Fixture(buf.as_mut_ptr() as usize);
                    core::ptr::copy_nonoverlapping(f as *const u8, r.addr() as *mut u8, 0x4f);
                    if fixture_on_round_date(this, e, Fixture(f)) {
                        let p = exe::crt_operator_new(8);
                        let dp = if p != 0 { exe::new_date(p, read_i16(f + fixture::DAY) as u16 as u32, read_i16(f + fixture::YEAR) as u16 as u32) } else { 0 };
                        let mut t = [0u8; 8];
                        let pt = t.as_mut_ptr() as usize;
                        exe::date_date_54a110(pt);
                        let e = cup_round_entry(this, round);
                        exe::date_get_nearest_weekday(dp, read_u8(e + j + cup_round::SLOT_WEEKDAY) as i8 as i16 as u16 as u32, pt); // cqc7: the scheduled weekday
                        if read_u8(cup_round_entry(this, round) + j + cup_round::SLOT_CODE) != 3 {
                            let mut noticia2 = [0u32; 0x38];
                            let n2 = noticia2.as_mut_ptr() as usize;
                            exe::new_newsitem(n2, 3, 0);
                            exe::newsitem_set_slot(n2, 0, r.home_club_id() as u32);
                            exe::newsitem_set_slot(n2, 1, r.away_club_id() as u32);
                            exe::newsitem_set_slot(n2, 2, read_usize(r.addr()) as u32);
                            exe::newsitem_set_slot(n2, 3, r.round_prefix() as i32 as u32);
                            exe::newsitem_set_slot(n2, 4, r.round_name() as i32 as u32);
                            exe::newsitem_set_slot(n2, 5, (r.day() as i16) as u16 as u32);
                            exe::newsitem_set_slot(n2, 6, (r.year() as i16) as u16 as u32);
                            exe::newsitem_set_slot(n2, 7, r.time_slice() as u32);
                            exe::newsitem_set_slot(n2, 8, read_i16(pt) as i32 as u32);
                            exe::newsitem_set_slot(n2, 9, read_i16(pt + 2) as u16 as u32);
                            exe::newsitem_set_slot(n2, 10, read_u8(cup_round_entry(this, round) + j + cup_round::SLOT_TIME_SLICE) as i8 as i32 as u32);
                            exe::newsitem_set_slot(n2, 11, read_u8(cup_round_entry(this, round) + j + cup_round::SLOT_CODE) as i8 as i32 as u32);
                            exe::news_send_to_club_manager(read_usize(G_NEWS), n2, r.home_club());
                            exe::news_send_to_club_manager(read_usize(G_NEWS), n2, r.away_club());
                        }
                        exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), r);
                        covered!("cqc_7 match moved to the date");
                        r.set_day(read_i16(pt) as u16); // cqc7: the set day
                        r.set_year(read_i16(pt + 2) as u16);
                        let v = CupRound(cup_round_entry(this, round) + j);
                        r.set_time_slice(v.slot_time_slice()); // cqc7: a fatia marcada
                        r.set_stage(v.slot_code());
                        exe::stadium_set_fixture_venue(read_usize(G_STADIUM), read_usize(cup_round_entry(this, round) + j + cup_round::SLOT_VENUE), r, this.venue_stadium_id());
                        exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), r, 1);
                        if dp != 0 {
                            exe::crt_operator_delete(dp);
                        }
                        if read_usize(read_usize(G_COMP_OBJECT_TABLE) + id * 4) == 0 {
                            exe::drop_llist(l);
                            return;
                        }
                        write_u8(cup_round_entry(this, round) + j + cup_round::SLOT_CODE, 0xff);
                    }
                    news_of_game(r.home_club().addr(), r.away_club().addr(), r.home_club_id(), r.away_club_id(), r.stadium_id(),
                        (r.day() as i16) as u16, (r.year() as i16) as u16);
                    j += 7;
                } else {
                    news_of_game(read_usize(f + fixture::HOME_CLUB), read_usize(f + fixture::AWAY_CLUB), read_usize(f + fixture::HOME_CLUB_ID), read_usize(f + fixture::AWAY_CLUB_ID), read_usize(f + fixture::STADIUM_ID),
                        read_i16(f + fixture::DAY) as u16, read_i16(f + fixture::YEAR) as u16);
                }
            }
            f = exe::llist_get_next(l);
        }
    }
    exe::drop_llist(l);
}

/// Builds the cup's fixture tree: allocates the ties of each round, clears them, links each tie to a slot in the next
/// round (by pair or drawn, the side by a coin toss; with no slot, two rounds ahead), puts each round's teams into its
/// ties (drawn, the club whose stadium is the cup's venue at home) and numbers the first tie of each round. Returns 1.
///
/// `Cup::map_fixture_tree()`, called when the cups are created (22 calls up to 2002-06-01). The tie arrays of each
/// round (`exe::crt_malloc`: 4 per round and `0x35` per tie; out of memory, the "Memory Allocation Error" box of line
/// `0x8b` or `0x9e` and the game stops; a round with no ties, the box of line `0x95` and -1); flag `+5` of each team
/// (`team_table()`, 6 bytes) and `current_round()`/`next_draw_round()` cleared. With clubs (`season_set_up()`): each
/// tie empty (the teams and the slots −1, `cup_tie::FEEDER_SIDE` = 0, `+0x14..+0x31` = `0xff`,
/// `cup_tie::REPLAYS_PLAYED`..`cup_tie::FIXTURE_STATE` = 0). In the rounds up to the second-to-last (the third-to-last
/// when the last is of type `0x8c`): the order of the ties (shuffled in drawn pairs if the next round has fewer than
/// half); each one gets its slot in the next round: by pair (round `cup_round::TIE_RULES` bit `0x200`: p/2) or drawn
/// (with bit `0x400`, the first fully free slot from there), the side by coin toss (`exe::utils_random(2)`; if taken,
/// the next slot and another toss); with no free slot, a slot drawn two rounds ahead (without it, the game stops: lines
/// `0x175` and `0x1a0`). The tie stores the slot (`cup_tie::FEEDER_TIE`), the side (`cup_tie::FEEDER_SIDE`: 1 home) and
/// the destination round (`cup_tie::FEEDER_ROUND`); the slot stores the tie (`+0xa/+0xc`) and the source round
/// (`+0xe/+0x10`). Then the teams of each round (`cup_round::NEW_TEAMS`, from `cup_round::FIRST_NEW_TEAM`) go into its
/// ties: the first by pair or drawn (`tie_rules::SEEDED_DRAW`: the first fully free), the side by coin toss, and in a
/// taken slot, with the cup's `venue_stadium_id()` set, the away team whose club stadium (`.stadium()`) is that venue
/// becomes the home team (no slot: the box of line `0x1c2` or `0x222` and -1). With no ties in the first round,
/// `run_by_stages` = 1. Finally the number of the first tie of each round (`cup_round::FIRST_TIE_NUMBER`), from back to
/// front.
/// Original: `Cup::map_fixture_tree` (0x518790, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn map_fixture_tree(this: usize) -> i32 {
    let this = Cup(this);
    let t = exe::crt_malloc((this.round_count() as i32 as u32) << 2);
    this.set_tie_tables(t);
    if t == 0 {
        fatal_memory_error_box(0x8b, 0x9b5600);
    }
    let mut i = 0i32;
    while i < this.round_count() as i32 {
        let n = read_i16(comp_cup_round(this, i) + cup_round::TIES);
        if n < 1 {
            show_error_at(0x9b55ac, 0x95);
            return -1;
        }
        let v = exe::crt_malloc((n as i32 * 0x35) as u32);
        write_usize(this.tie_tables() + i as usize * 4, v);
        if read_usize(this.tie_tables() + i as usize * 4) == 0 {
            fatal_memory_error_box(0x9e, 0x9b55d8);
        }
        i += 1;
    }
    if this.team_table() != 0 {
        let mut k = 0i32;
        while k < this.team_count() as i32 {
            write_u8(this.team_table() + k as usize * 6 + 5, 0);
            k += 1;
        }
    }
    this.set_current_round(0);
    this.set_next_draw_round(0);
    if this.season_set_up() == 0 {
        return 1;
    }
    let mut i = 0i32;
    while i < this.round_count() as i32 {
        let mut j = 0i32;
        while j < read_i16(comp_cup_round(this, i) + cup_round::TIES) as i32 {
            let c = cup_tie(this, i, j);
            for k in [0usize, 2, 6, 0xa, 0xc, 0xe, 0x10, 0x12] {
                write_u16(c + k, 0xffff);
            }
            write_u16(c + cup_tie::FEEDER_SIDE, 0);
            for k in 0x14..=0x31usize {
                write_u8(c + k, 0xff);
            }
            write_u8(c + cup_tie::REPLAYS_PLAYED, 0);
            write_u8(c + cup_tie::NEXT_MATCH, 0);
            write_u8(c + cup_tie::FIXTURE_STATE, 0);
            j += 1;
        }
        i += 1;
    }
    let nr = this.round_count();
    let m = (if read_i16(comp_cup_round(this, nr as i32).wrapping_sub(0x61)) == 0x8c { nr.wrapping_sub(1) } else { nr }) as i32;
    let mut r = 0i32;
    while r < m - 1 {
        let n = read_i16(comp_cup_round(this, r) + cup_round::TIES);
        let order = if n != 0 { exe::crt_malloc(n as i32 as u32) } else { 0 };
        let mut k = 0i32;
        while k < read_i16(comp_cup_round(this, r) + cup_round::TIES) as i32 {
            write_u8(order + k as usize, k as u8);
            k += 1;
        }
        let nn = read_i16(comp_cup_round(this, r) + cup_round::TIES) as i32;
        let next = read_i16(comp_cup_round(this, r) + cup_round::TIES + 0x68) as i32;
        if next < nn / 2 && nn > 0 {
            let (mut q, mut conta) = (0i32, nn);
            loop {
                let a = exe::utils_random(conta) as usize;
                let b = exe::utils_random(read_i16(comp_cup_round(this, r) + cup_round::TIES) as i32) as usize;
                let x = read_u8(order + a);
                write_u8(order + a, read_u8(order + b));
                write_u8(order + b, x);
                q += 1;
                conta = read_i16(comp_cup_round(this, r) + cup_round::TIES) as i32;
                if q >= conta {
                    break;
                }
            }
        }
        let mut k = 0i32;
        while k < read_i16(comp_cup_round(this, r) + cup_round::TIES) as i32 {
            let rr = comp_cup_round(this, r);
            let p = read_u8(order + k as usize) as i8 as i32;
            let mut s: i32;
            let mut start: i32;
            if read_i16(rr + cup_round::TIE_RULES + 0x68) as u16 & 0x200 != 0 {
                s = p / 2; // cqd7: the slot by the pair
                start = s;
            } else {
                s = exe::utils_random(read_i16(rr + cup_round::TIES + 0x68) as i32);
                start = s;
                if read_i16(rr + cup_round::TIE_RULES + 0x68) as u16 & 0x400 != 0 {
                    loop {
                        let v = cup_tie(this, r + 1, s as i16 as i32);
                        if read_i16(v + cup_tie::HOME_LINK_TIE) == -1 && read_i16(v + cup_tie::AWAY_LINK_TIE) == -1 {
                            start = s;
                            break;
                        }
                        s += 1;
                        if s as i16 >= read_i16(rr + cup_round::TIES + 0x68) {
                            s = 0;
                        }
                        if s as i16 == start as i16 {
                            break;
                        }
                    }
                }
            }
            let (mut s, start) = (s, start); // cqd7: the initial slot in the next round
            let c = cup_tie(this, r, p);
            loop {
                let moeda = exe::utils_random(2);
                let v = cup_tie(this, r + 1, s as i16 as i32);
                let first = moeda != 0; // cqd7: the side coin in the next round
                let side = if first {
                    if read_i16(v + cup_tie::HOME_LINK_TIE) == -1 { Some(true) } else if read_i16(v + cup_tie::AWAY_LINK_TIE) == -1 { Some(false) } else { None }
                } else if read_i16(v + cup_tie::AWAY_LINK_TIE) == -1 {
                    Some(false)
                } else if read_i16(v + cup_tie::HOME_LINK_TIE) == -1 {
                    Some(true)
                } else {
                    None
                };
                if let Some(a) = side {
                    covered!("cqd_7 place in the next round");
                    write_u16(v + if a { 0xa } else { 0xc }, p as u16);
                    write_u16(v + if a { 0xe } else { 0x10 }, r as u16);
                    write_u16(c + cup_tie::FEEDER_TIE, s as u16);
                    write_u16(c + cup_tie::FEEDER_SIDE, a as u16);
                    write_u16(c + cup_tie::FEEDER_ROUND, (r + 1) as u16);
                    break;
                }
                if (s as i16 as i32) < read_i16(comp_cup_round(this, r) + cup_round::TIES + 0x68) as i32 - 1 {
                    s += 1;
                } else {
                    s = 0;
                }
                if start as i16 == s as i16 {
                    // no free slot: a random slot two rounds ahead
                    if r >= m - 2 {
                        fatal_error_at(0x9b55ac, 0x175);
                    }
                    let mut t = exe::utils_random(read_i16(comp_cup_round(this, r) + cup_round::TIES + 0xd0) as i32);
                    let ini = t;
                    loop {
                        let v = cup_tie(this, r + 2, t as i16 as i32);
                        let a = if read_i16(v + cup_tie::HOME_LINK_TIE) == -1 {
                            true
                        } else if read_i16(v + cup_tie::AWAY_LINK_TIE) == -1 {
                            false
                        } else {
                            if (t as i16 as i32) < read_i16(comp_cup_round(this, r) + cup_round::TIES + 0xd0) as i32 - 1 {
                                t += 1;
                            } else {
                                t = 0;
                            }
                            if t as i16 == ini as i16 {
                                fatal_error_at(0x9b55ac, 0x1a0);
                            }
                            continue;
                        };
                        write_u16(v + if a { 0xa } else { 0xc }, p as u16);
                        write_u16(v + if a { 0xe } else { 0x10 }, r as u16);
                        write_u16(c + cup_tie::FEEDER_TIE, t as u16);
                        write_u16(c + cup_tie::FEEDER_SIDE, a as u16);
                        break;
                    }
                    write_u16(c + cup_tie::FEEDER_ROUND, (r + 2) as u16);
                    break;
                }
            }
            k += 1;
        }
        if order != 0 {
            exe::crt_free(order);
        }
        r += 1;
    }
    if read_i16(comp_cup_round(this, 0) + cup_round::TIES) == 0 {
        this.set_run_by_stages(1);
        return 1;
    }
    // the teams of each round in its ties; `inicio` moves from one team to the other, as in the original
    let mut start: i32 = -1;
    let mut r = 0i32;
    while r < m {
        if read_i16(comp_cup_round(this, r) + cup_round::NEW_TEAMS) > 0 {
            let mut q = 0i32;
            loop {
                let rr = comp_cup_round(this, r);
                let mut di: i32;
                if read_i16(rr + cup_round::TIE_RULES) as u16 & (tie_rules::FIXED_BRACKET as u16) != 0 {
                    di = 0;
                    if read_i16(rr + cup_round::TIES) <= 0 {
                        show_error_at(0x9b55ac, 0x1c2);
                        return -1;
                    }
                } else {
                    di = exe::utils_random(read_i16(rr + cup_round::TIES) as i32);
                    start = di;
                    let rr = comp_cup_round(this, r);
                    if read_i16(rr + cup_round::TIE_RULES) as u16 & (tie_rules::SEEDED_DRAW as u16) != 0 {
                        loop {
                            let c = cup_tie(this, r, di as i16 as i32);
                            if read_i16(c) == -1 && read_i16(c + cup_tie::AWAY_TEAM) == -1 {
                                start = di;
                                break;
                            }
                            di += 1;
                            if di as i16 >= read_i16(rr + cup_round::TIES) {
                                di = 0;
                            }
                            if di as i16 == start as i16 {
                                break;
                            }
                        }
                    }
                }
                loop {
                    let moeda = exe::utils_random(2);
                    let x = di as i16 as i32;
                    let c = cup_tie(this, r, x);
                    let livre2 = || read_i16(c + cup_tie::AWAY_TEAM) == -1 && read_i16(c + cup_tie::AWAY_LINK_TIE) == -1;
                    let first_0 = moeda != 0; // cqd7: the side coin in the first round
                    let v0 = read_i16(c) as u16;
                    let livre0 = v0 == 0xffff && read_i16(c + cup_tie::HOME_LINK_TIE) == -1;
                    let side = if first_0 {
                        if livre0 { Some(0usize) } else if livre2() { Some(2) } else { None }
                    } else if livre2() {
                        Some(2)
                    } else if livre0 {
                        Some(0)
                    } else {
                        None
                    };
                    if let Some(o) = side {
                        covered!("cqd_7 team in the first round");
                        write_u16(c + o, (read_i16(comp_cup_round(this, r) + cup_round::FIRST_NEW_TEAM) as u16).wrapping_add(q as u16));
                        break;
                    }
                    // the occupied slot: the team of nation +0x24 on the outer side becomes the home team
                    if this.venue_stadium_id() as u32 != u32::MAX && v0 != 0xffff {
                        let away = read_i16(c + cup_tie::AWAY_TEAM);
                        if away != -1 {
                            let club = Club(read_usize(this.team_table() + (away as isize * 6) as usize));
                            if !club.is_null() {
                                let nation = club.stadium().addr();
                                if nation != 0 && read_usize(nation) == this.venue_stadium_id() {
                                    write_u16(c, away as u16);
                                    write_u16(c + cup_tie::AWAY_TEAM, v0);
                                }
                            }
                        }
                    }
                    if x < read_i16(comp_cup_round(this, r) + cup_round::TIES) as i32 - 1 {
                        di += 1;
                    } else {
                        di = 0;
                    }
                    if start as i16 == di as i16 {
                        show_error_at(0x9b55ac, 0x222);
                        return -1;
                    }
                }
                q += 1;
                if q >= read_i16(comp_cup_round(this, r) + cup_round::NEW_TEAMS) as i32 {
                    break;
                }
            }
        }
        r += 1;
    }
    let nr = this.round_count();
    if nr > 0 && read_i16(comp_cup_round(this, nr as i32).wrapping_sub(0x61)) == 0x8c {
        let mut k = nr.wrapping_sub(3) as i32;
        let mut n: u8 = 5;
        while k >= 0 {
            write_u8(comp_cup_round(this, k) + cup_round::FIRST_TIE_NUMBER, n);
            n = n.wrapping_add(read_u8(comp_cup_round(this, k) + cup_round::TIES));
            k -= 1;
        }
    } else {
        let mut n = read_u8(comp_cup_round(this, nr as i32).wrapping_sub(0x50)).wrapping_add(1);
        let mut k = nr.wrapping_sub(2) as i32;
        while k >= 0 {
            write_u8(comp_cup_round(this, k) + cup_round::FIRST_TIE_NUMBER, n);
            n = n.wrapping_add(read_u8(comp_cup_round(this, k) + cup_round::TIES));
            k -= 1;
        }
    }
    1
}

/// Sorts the cup clubs by strength and gives each one the predicted position of the round it goes out in, in the cup
/// statistics. `Cup::rank_teams()`: copies the cup clubs (`team_table()`, 6-byte records, `team_count()` of them) into
/// an array (`exe::crt_malloc`), sorts by strength (`exe::comp_util_sort_clubs_by_strength`) and gives each one the
/// predicted position by the round it goes out in (`set_final_positions_by_round` in the statistics `[+8]`); frees the
/// array (`exe::crt_free`). No statistics: the error box (line `0x1827`); out of memory: the "Memory Allocation Error" box
/// (line `0x182f`, `fatal_memory_error_box`) and the end of the game.
/// Original: `Cup::rank_teams` (0x5223a0, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn cup_rank_teams(this: usize) {
    let this = Cup(this);
    if read_usize(this.addr() + 8) == 0 {
        return show_error_at(0x9b55ac, 0x1827);
    }
    let n = this.team_count() as i32;
    let v = exe::crt_malloc((n << 2) as u32);
    if v == 0 {
        fatal_memory_error_box(0x182f, 0x9b5914);
    }
    for i in 0..n.max(0) as usize {
        write_u32(v + i * 4, read_usize(this.team_table() + i * 6) as u32);
    }
    exe::comp_util_sort_clubs_by_strength(v, n);
    set_final_positions_by_round(this, v as *const u32, 1);
    exe::crt_free(v);
}

/// `cdq; idiv` as the original runs it: the quotient and the remainder; a zero divisor (or `i32::MIN` / −1) raises the
/// same divide error as the original.
#[inline(always)]
pub(crate) unsafe fn x86_idiv(a: i32, b: i32) -> (i32, i32) {
    let (q, r): (i32, i32);
    core::arch::asm!("cdq", "idiv {b}", b = in(reg) b, inout("eax") a => q, out("edx") r, options(nomem, nostack));
    (q, r)
}

/// Stores one of the eight cup round match days: the venue flags, the weekday, the time slot and the code. Returns the
/// venue flags. Day `slot` (0 to 7) of round `round` (104-byte records): in 7 bytes from `cup_round::SLOT_VENUE`, the
/// venue (4 bytes), the weekday (`slot_weekday`, −1 to 6), the time slot (`slot_time_slice`, −1 to 2) and the code
/// (`slot_code`, −1 to 3). Out of range: the error box (Cup.cpp, line 0x16eb slot,
/// 0x16ef weekday, 0x16f3 time slot, 0x16f7 code) and the end of the game (`fatal_error_at`).
/// Original: `cup_set_round_match_day` (0x521f10, Cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn cup_set_round_match_day(rounds: usize, round: i16, slot: i16, week: i16, hour: i8, code: i8, mando: u32) -> u32 {
    if !(0..8).contains(&slot) {
        fatal_error_at(0x9b55ac, 0x16eb);
    }
    if !(-1..=6).contains(&week) {
        fatal_error_at(0x9b55ac, 0x16ef);
    }
    if !(-1..3).contains(&hour) {
        fatal_error_at(0x9b55ac, 0x16f3);
    }
    if !(-1..=3).contains(&code) {
        fatal_error_at(0x9b55ac, 0x16f7);
    }
    let e = CupRound(rounds.wrapping_add((round as isize * (cup_round::SIZE as isize) + slot as isize * 7) as usize));
    e.set_slot_weekday(week as u8); // day of the week
    e.set_slot_time_slice(hour as u8);
    e.set_slot_code(code as u8);
    e.set_slot_venue(mando);
    mando
}

/// tells whether the club is in the cup's team table
/// Original: `Cup::has_club` (0x522910, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn has_club(this: usize, club: u32) -> u32 {
    let this = Cup(this);
    let n = this.team_count();
    let teams = (this.team_table() as u32) as usize;
    for i in 0..n.max(0) as usize {
        if read_u32(teams + i * 6) == club {
            covered!("cpr_13 cup has the club");
            return 1; // is in the cup
        }
    }
    0
}

/// Processes a played cup match: pays the match fee, stores the result in the tie, decides it and moves the cup on (the
/// second leg, a replay, a deciding match, or the winner to the next round and the loser out).
///
/// `Cup::process_fixture(fixture, a2)` (SEH frame without a destructor; slot `comp_vtable::ADD_RESULT`, called after
/// every cup match, also by the European cups' and the Intertoto's own `process_fixture`). A top-level cup
/// (`stage_index()` 0xff) handed a match of one of its stages (`fixture::STAGE_INDEX` ≠ 0xff) passes it to that stage's
/// `process_fixture` (the stage at `stages()`, index up to `current_stage()`; outside: the error box, line 0x473, 0); a
/// match of another stage: 0. The competition statistics record the match (`exe::comp_stats_record_match_result` on the
/// `league::COMP_STATS` of the cup's entry in [`G_COMP_OBJECT_TABLE`]). A match from before the cup's `year()`: −1. The
/// round's match fee (`cup_fixture_fields::ROUND_MATCH_PRIZE`, above 0) goes to both clubs' finances
/// (`exe::finance_add_prize_money`). The match's tie (`find_tree_slot_for_fixture`; none: the error box, line 0x4a3,
/// −1); its result block by the matches played (`cup_tie::REPLAYS_PLAYED` + `cup_tie::NEXT_MATCH`: 0, 1 or 2, otherwise
/// the box at line 0x4be and −1) takes the match's ten result bytes; the cup decides (`cup_fixture_decision`) and the
/// tie keeps the result marks in side order (`cup_tie_marks`). By the decision: −1 the box (line 0x4e6) and −1; a first
/// leg `cup_first_leg_played`; a draw `cup_end_on_draw` (line 0x51f) when the replays are exhausted, otherwise
/// `cup_schedule_replay`; a level tie `cup_end_on_draw` (line 0x5c7) or `cup_schedule_deciding_match`; a winner
/// `cup_advance_tie_winner`; anything else the box (line 0x78c) and −1.
/// Original: `Cup::process_fixture` (0x51a150, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn cup_process_fixture(this: usize, fixture: usize, a2: u32) -> i32 {
    let this = League(this);
    let fixture = Fixture(fixture);
    if fixture.is_null() {
        // the original reads the stage index (+0x42) of the null fixture before its box (line 0x467): it faults there
        core::ptr::read_volatile((fixture.addr() + fixture::STAGE_INDEX) as *const u8);
        show_error_at(0x9b55ac, 0x467);
        return -1;
    }
    let cup = Cup(this.addr());
    let f = Fixture(fixture.addr());
    let stage = f.stage_index();
    let comp_id = read_i32(this.competition().addr());
    if cup.stage_index() == 0xff && stage != 0xff {
        if (stage as i8 as i32) <= cup.current_stage() as i32 && (stage as i8) >= 0 {
            covered!("gra_25 match of a stage");
            let s = read_usize(cup.stages() + 4 * stage as usize);
            let process: unsafe extern "thiscall" fn(usize, usize, u32) -> i32 = core::mem::transmute(read_usize(read_usize(s) + comp_vtable::ADD_RESULT));
            return process(s, fixture.addr(), a2);
        }
        show_error_at(cup_fixture_fns::CUP_CPP, 0x473);
        return 0;
    }
    if cup.stage_index() != stage {
        return 0;
    }
    let object = League(read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((comp_id as usize).wrapping_mul(4))));
    if !object.is_null() && object.comp_stats() != 0 {
        exe::comp_stats_record_match_result(object.comp_stats(), fixture, a2 as usize, 0, 0);
    }
    if (f.year() as i32) < cup.year() as i32 {
        return -1;
    }
    let mut total = 0i32; // the teams of the whole cup (each round's new teams)
    for k in 0..(cup.round_count() as i32).max(0) {
        total = total.wrapping_add(read_u16(round_record(cup, k) + cup_round::NEW_TEAMS) as i32);
    }
    let round = f.round_number() as i32;
    let fee = read_i32(round_record(cup, round) + cup_fixture_fields::ROUND_MATCH_PRIZE);
    if fee > 0 {
        covered!("gra_25 match fee");
        exe::finance_add_prize_money(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), f.home_club()), fee);
        let fee = read_i32(round_record(cup, round) + cup_fixture_fields::ROUND_MATCH_PRIZE);
        exe::finance_add_prize_money(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), f.away_club()), fee);
    }
    let find: unsafe extern "thiscall" fn(usize, usize) -> i32 = core::mem::transmute(cup_fixture_fns::FIND_TREE_SLOT_FOR_FIXTURE);
    let slot = find(this.addr(), fixture.addr());
    if slot == -1 {
        show_error_at(cup_fixture_fns::CUP_CPP, 0x4a3);
        return -1;
    }
    let tie = || round_tie(cup, round, slot);
    let feeder_tie = read_i16(tie() + cup_tie::FEEDER_TIE) as i32;
    let played = read_i8(tie() + cup_tie::REPLAYS_PLAYED) as i32 + read_i8(tie() + cup_tie::NEXT_MATCH) as i32;
    if !(0..3).contains(&played) {
        show_error_at(cup_fixture_fns::CUP_CPP, 0x4be);
        return -1;
    }
    core::ptr::copy_nonoverlapping((fixture.addr() + fixture::HOME_GOALS) as *const u8, (tie() + cup_fixture_fields::TIE_RESULT_BLOCKS[played as usize]) as *mut u8, 10);
    let feeder_round = read_i16(tie() + cup_tie::FEEDER_ROUND) as i32;
    let r = cup_fixture_decision(cup, round, tie(), fixture.addr(), played);
    let (a, b) = cup_tie_marks(cup, tie(), fixture.addr());
    write_u8(tie() + cup_fixture_fields::TIE_HOME_MARK, a);
    write_u8(tie() + cup_fixture_fields::TIE_AWAY_MARK, b);
    match r {
        cup_decision::ERROR => {
            show_error_at(cup_fixture_fns::CUP_CPP, 0x4e6);
            -1
        }
        cup_decision::FIRST_LEG => cup_first_leg_played(cup, f, tie(), slot),
        cup_decision::DRAW if cup_replays_exhausted(cup, round, tie()) => cup_end_on_draw(cup, f, tie(), feeder_tie, total, 0x51f),
        cup_decision::DRAW => cup_schedule_replay(cup, f, slot, played),
        cup_decision::LEVEL if cup_replays_exhausted(cup, round, tie()) => cup_end_on_draw(cup, f, tie(), feeder_tie, total, 0x5c7),
        cup_decision::LEVEL => cup_schedule_deciding_match(cup, f, slot),
        cup_decision::HOME | cup_decision::AWAY => cup_advance_tie_winner(cup, f, a2, slot, r, (feeder_tie, feeder_round), total, comp_id),
        _ => {
            show_error_at(cup_fixture_fns::CUP_CPP, 0x78c);
            -1
        }
    }
}

/// Comparer for `cup_process_fixture`: only the original runs (it adds fixtures, posts news, pays prize money and
/// records progress: it cannot run twice), checked against the plan made beforehand (`cup_process_fixture_plan`): the
/// return value, the whole tie (0x35 bytes: the result block, the marks in side order, the next match, the replays),
/// the fixture's result marks, the outcomes of the teams it decides, the winner in the next tie (on its side, or on
/// either when the next tie's home sides are set again), the loser in the third-place tie and the cup's finished mark.
/// A match of a stage, of another stage, from before the cup's year or without a tie: only the original.
pub(crate) unsafe extern "thiscall" fn compare_cup_process_fixture(this: usize, fixture: usize, a2: u32) -> i32 {
    let fixture = Fixture(fixture);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> i32>(IDX_CUP_PROCESS_FIXTURE);
    let cup = Cup(this);
    let Some(plan) = cup_process_fixture_plan(cup, fixture.addr()) else {
        return o(this, fixture.addr(), a2);
    };
    let ret = o(this, fixture.addr(), a2);
    let mut tie = [0u8; 0x35];
    core::ptr::copy_nonoverlapping(plan.tie as *const u8, tie.as_mut_ptr(), 0x35);
    let marks = ((fixture.home_result_mark() as u8), (fixture.away_result_mark() as u8));
    let mut wrong: Vec<String> = Vec::new();
    if ret != plan.result {
        wrong.push(format!("returned {} x plan {}", ret, plan.result));
    }
    if let Some(k) = (0..0x35).find(|&k| tie[k] != plan.tie_after[k]) {
        wrong.push(format!("tie +{:#x}: {:02x?} x plan {:02x?}", k, &tie[..], &plan.tie_after[..]));
    }
    if marks != plan.marks {
        wrong.push(format!("fixture marks {:?} x plan {:?}", marks, plan.marks));
    }
    for &(t, s) in &plan.statuses {
        let got = read_u8(team_entry(cup, t as i32) + cup_team_entry::STATUS);
        if got != s {
            wrong.push(format!("team {} outcome {} x plan {}", t, got, s));
        }
    }
    if let Some((next, side, w, may_swap)) = plan.next {
        let (h, a) = (read_i16(next + cup_tie::HOME_TEAM), read_i16(next + cup_tie::AWAY_TEAM));
        if read_i16(next + side) != w && !(may_swap && (h == w || a == w)) {
            wrong.push(format!("next tie {} {} x winner {} at +{}", h, a, w, side));
        }
    }
    if let Some((at, l)) = plan.third {
        if read_i16(at) != l {
            wrong.push(format!("third-place tie {} x loser {}", read_i16(at), l));
        }
    }
    if let Some(done) = plan.finished {
        if cup.run_by_stages() != done {
            wrong.push(format!("finished mark {} x plan {}", cup.run_by_stages(), done));
        }
    }
    SCOREBOARD.record(wrong.is_empty(), || format!("cup_process_fixture(cup {:#x}, fixture {:#x}, round {}) {:?}", this, fixture.addr(), fixture.round_number(), wrong));
    ret
}

/// The cup's decision on a played match: the tie rule (`cup_fixture_fns::DECIDE_TIE_WINNER`) in a two-legged round
/// (`cup_round::LEGS` 2) before its third match, otherwise the match rule (`cup_fixture_fns::DECIDE_FIXTURE_WINNER`).
pub(crate) unsafe fn cup_fixture_decision(cup: Cup, round: i32, tie: usize, fixture: usize, played: i32) -> i32 {
    if read_u8(round_record(cup, round) + cup_round::LEGS) == 2 && played != 2 {
        let f: unsafe extern "thiscall" fn(usize, usize, usize) -> i32 = core::mem::transmute(cup_fixture_virtual(cup, cup_fixture_fns::DECIDE_TIE_WINNER));
        f(cup.addr(), tie, fixture)
    } else {
        let f: unsafe extern "thiscall" fn(usize, usize) -> i32 = core::mem::transmute(cup_fixture_virtual(cup, cup_fixture_fns::DECIDE_FIXTURE_WINNER));
        f(cup.addr(), fixture)
    }
}

/// The tie's result marks in side order: the fixture's (`HOME_RESULT_MARK`, `AWAY_RESULT_MARK`) when its home club is the
/// club of side A (`cup_tie::HOME_TEAM`), otherwise swapped.
pub(crate) unsafe fn cup_tie_marks(cup: Cup, tie: usize, fixture: usize) -> (u8, u8) {
    let fixture = Fixture(fixture);
    let (home, away) = ((fixture.home_result_mark() as u8), (fixture.away_result_mark() as u8));
    if fixture.home_club().addr() == read_usize(team_entry(cup, read_i16(tie + cup_tie::HOME_TEAM) as i32)) {
        (home, away)
    } else {
        (away, home)
    }
}

/// A one-round cup without legs whose tie has had its replays (`cup_tie::REPLAYS_PLAYED` ≥ `cup_round::SINGLE_LEG_FLAG`):
/// a draw (or a level tie) ends it there.
pub(crate) unsafe fn cup_replays_exhausted(cup: Cup, round: i32, tie: usize) -> bool {
    let r = round_record(cup, round);
    cup.round_count() == 1 && (read_u8(r + cup_round::LEGS) as i8) < 2 && read_i8(tie + cup_tie::REPLAYS_PLAYED) >= read_i8(r + cup_round::SINGLE_LEG_FLAG)
}

/// A first leg played whose second leg is already in the calendar (`cup_decision::FIRST_LEG`).
///
/// The tie's next match is the second (`cup_tie::NEXT_MATCH` 1). The second leg: the tie's next fixture from the day
/// after the match on (`find_next_fixture`, forward, the competition, round and both clubs). Not found: the error box
/// (line 0x4fe). Found: unless the rules (`fixture::TIE_RULES`) have 0x10 (points) or 0x2000, it takes this match's
/// score as its first-leg score, reversed (`fixture::HOME_AGGREGATE` = this match's away goals, `AWAY_AGGREGATE` = its
/// home goals) and the round rules (`apply_round_rules_to_match` with the tree slot); with them, this match's result
/// marks, reversed. Returns 3.
pub(crate) unsafe fn cup_first_leg_played(cup: Cup, f: Fixture, tie: usize, slot: i32) -> i32 {
    write_u8(tie + cup_tie::NEXT_MATCH, 1);
    let day_after = cup_date_plus(make_date(f.day() as u32, f.year() as u32).as_ptr() as usize, 1);
    let (mut day, mut year) = cup_date_day_year(&day_after);
    let mut slice = 0u8;
    let find: unsafe extern "thiscall" fn(usize, *mut u16, *mut u16, *mut u8, u32, i32, i32, i32, i32, u32, u32, u32) -> usize = core::mem::transmute(cup_fixture_fns::FIND_NEXT_FIXTURE);
    let next = Fixture(find(read_usize(G_FIXTURE_MANAGER), &mut year, &mut day, &mut slice, 1, f.comp_id(), f.round_number() as i32, f.away_club_id() as i32, f.home_club_id() as i32, u32::MAX, u32::MAX, u32::MAX));
    if next.is_null() {
        show_error_at(cup_fixture_fns::CUP_CPP, 0x4fe);
        return cup_decision::FIRST_LEG;
    }
    let rules = f.tie_rules();
    if rules & 0x10 == 0 && rules & 0x2000 == 0 {
        covered!("gra_25 second leg takes the first-leg score");
        next.set_home_aggregate(((f.away_goals() as u8)) as i8);
        next.set_away_aggregate(((f.home_goals() as u8)) as i8);
        let apply: unsafe extern "thiscall" fn(usize, usize, i32) = core::mem::transmute(cup_fixture_fns::APPLY_ROUND_RULES_TO_MATCH);
        apply(cup.addr(), next.addr(), slot);
        return cup_decision::FIRST_LEG;
    }
    next.set_home_result_mark(((f.away_result_mark() as u8)) as i8);
    next.set_away_result_mark(((f.home_result_mark() as u8)) as i8);
    cup_decision::FIRST_LEG
}

/// A draw (or a level tie) in a one-round cup whose replays are over (`cup_replays_exhausted`).
///
/// A tie fed from another (`cup_tie::FEEDER_TIE` ≠ −1): the "drawn game" text and the error box at `line`; 0. Otherwise
/// both teams get outcome 1, their progress is recorded (`record_team_progress`, the round) and the cup is marked
/// finished when every team has an outcome (`Cup::set_run_by_stages`, `cup_all_teams_decided`); 1.
pub(crate) unsafe fn cup_end_on_draw(cup: Cup, f: Fixture, tie: usize, feeder_tie: i32, total: i32, line: u32) -> i32 {
    let round = f.round_number();
    if feeder_tie != -1 {
        cup_fixture_error(cup, cup_fixture_fns::DRAWN_GAME_TEXT, round as i32, line);
        return 0;
    }
    covered!("gra_25 cup ends on a draw");
    let (a, b) = (read_i16(tie + cup_tie::HOME_TEAM), read_i16(tie + cup_tie::AWAY_TEAM));
    write_u8(team_entry(cup, a as i32) + cup_team_entry::STATUS, cup_team_status::WINNER);
    write_u8(team_entry(cup, b as i32) + cup_team_entry::STATUS, cup_team_status::WINNER);
    cup_record_progress(cup, a, round);
    cup_record_progress(cup, b, round);
    cup.set_run_by_stages(cup_all_teams_decided(total, |k| read_u8(team_entry(cup, k as i32) + cup_team_entry::STATUS)));
    1
}

/// A single match drawn (`cup_decision::DRAW`): the replay.
///
/// A copy of the match; before the first replay its date moves `cup_round::LEG_GAP_DAYS` days on (the byte unsigned);
/// the fixture manager finds it a free date (`exe::fixture_manager_find_new_fixture_date`); the time slice by the
/// weekday (`cup_weekend_slice`); one more replay in the tie (`cup_tie::REPLAYS_PLAYED`); the round name the base code
/// (`exe::comp_util_get_base_round_id`) + 1 for the first replay, + 2 for the next; the sides swapped (the replay at the
/// other ground) and the stadium following the home club (`cup_follow_home_stadium`); the bits 0x100, 0x200 and 0x800 of
/// `fixture::SQUAD_RULES` cleared, the result bytes "not played", no statistics slot. The rules: after the first match
/// `cup_round::TWO_LEG_TIE_RULES`, with bit 0x400 of `SQUAD_RULES` when `cup_round::SINGLE_LEG_FLAG` is above 1; after
/// the second `cup_fixture_fields::ROUND_LATER_TIE_RULES`, without 0x400; after a third: the "third match" text and the
/// error box (line 0x5aa), 0. The stage index of the match, the result marks 0, the date at least tomorrow and into the
/// calendar (`add_fixture_to_calendar`). Returns 1.
pub(crate) unsafe fn cup_schedule_replay(cup: Cup, f: Fixture, slot: i32, played: i32) -> i32 {
    let round = f.round_number() as i32;
    let tie = || round_tie(cup, round, slot);
    let mut buf = [0u8; fixture::SIZE];
    core::ptr::copy_nonoverlapping(f.addr() as *const u8, buf.as_mut_ptr(), fixture::SIZE);
    let p = Fixture(buf.as_mut_ptr() as usize);
    if read_u8(tie() + cup_tie::REPLAYS_PLAYED) == 0 {
        let gap = read_u8(round_record(cup, round) + cup_round::LEG_GAP_DAYS) as i32;
        let d = cup_date_plus(make_date(f.day() as u32, f.year() as u32).as_ptr() as usize, gap);
        let (day, year) = cup_date_day_year(&d);
        p.set_day(day);
        p.set_year(year);
    }
    exe::fixture_manager_find_new_fixture_date(read_usize(G_FIXTURE_MANAGER), p);
    p.set_time_slice(cup_weekend_slice(make_date(p.day() as u32, p.year() as u32).as_ptr() as usize));
    write_u8(tie() + cup_tie::REPLAYS_PLAYED, read_u8(tie() + cup_tie::REPLAYS_PLAYED).wrapping_add(1));
    let step = if read_u8(tie() + cup_tie::REPLAYS_PLAYED) == 1 { 1 } else { 2 };
    p.set_round_name((exe::comp_util_get_base_round_id(read_u32(p.addr() + fixture::ROUND_NAME)) as u16).wrapping_add(step) as i16);
    cup_swap_fixture_sides(p); // the replay at the other ground
    cup_follow_home_stadium(p);
    p.set_flags(p.flags() & 0xf4);
    cup_clear_fixture_result(p);
    p.set_match_stats_slot(usize::MAX);
    let r = round_record(cup, round);
    match played {
        0 => {
            covered!("gra_25 first replay");
            p.set_tie_rules(read_u16(r + cup_round::TWO_LEG_TIE_RULES));
            if (read_u8(r + cup_round::SINGLE_LEG_FLAG) as i8) > 1 {
                p.set_flags(p.flags() | 4);
            } else {
                p.set_flags(p.flags() & !4);
            }
        }
        1 => {
            covered!("gra_25 second replay");
            p.set_tie_rules(read_u16(r + cup_fixture_fields::ROUND_LATER_TIE_RULES));
            p.set_flags(p.flags() & !4);
        }
        _ => {
            cup_fixture_error(cup, cup_fixture_fns::THIRD_MATCH_TEXT, round, 0x5aa);
            return 0;
        }
    }
    p.set_stage_index(f.stage_index());
    p.set_home_result_mark(result_mark::NONE);
    p.set_away_result_mark(result_mark::NONE);
    add_fixture_to_calendar(p);
    1
}

/// A tie level after two legs (`cup_decision::LEVEL`): the deciding match.
///
/// A copy of the match, 4 days later with rule 0x2000, otherwise 7; no first-leg score; the time slice by the weekday;
/// one more replay in the tie (`cup_tie::REPLAYS_PLAYED`); the round name the base code + 1 when
/// `cup_round::SINGLE_LEG_FLAG` is set, otherwise + 5 (the decider); the sides swapped unless rule 0x2000, the stadium
/// following the home club; the result bytes "not played", no statistics slot, the rules
/// `cup_fixture_fields::ROUND_LATER_TIE_RULES`, the bits 0x100 to 0x800 of `fixture::SQUAD_RULES` cleared; the date at
/// least tomorrow and into the calendar. The result marks stay the match's. Returns 1.
pub(crate) unsafe fn cup_schedule_deciding_match(cup: Cup, f: Fixture, slot: i32) -> i32 {
    let round = f.round_number() as i32;
    let mut buf = [0u8; fixture::SIZE];
    core::ptr::copy_nonoverlapping(f.addr() as *const u8, buf.as_mut_ptr(), fixture::SIZE);
    let p = Fixture(buf.as_mut_ptr() as usize);
    let points = f.tie_rules() & 0x2000 != 0;
    let d = cup_date_plus(make_date(p.day() as u32, p.year() as u32).as_ptr() as usize, if points { 4 } else { 7 });
    let (day, year) = cup_date_day_year(&d);
    p.set_year(year);
    p.set_day(day);
    p.set_home_aggregate(0xffu8 as i8);
    p.set_away_aggregate(0xffu8 as i8);
    p.set_time_slice(cup_weekend_slice(d.as_ptr() as usize));
    let tie = round_tie(cup, round, slot);
    write_u8(tie + cup_tie::REPLAYS_PLAYED, read_u8(tie + cup_tie::REPLAYS_PLAYED).wrapping_add(1));
    let step = if read_u8(round_record(cup, round) + cup_round::SINGLE_LEG_FLAG) != 0 { 1 } else { 5 };
    p.set_round_name((exe::comp_util_get_base_round_id(read_u32(p.addr() + fixture::ROUND_NAME)) as u16).wrapping_add(step) as i16);
    if !points {
        covered!("gra_25 deciding match");
        cup_swap_fixture_sides(p);
    }
    cup_follow_home_stadium(p);
    cup_clear_fixture_result(p);
    p.set_match_stats_slot(usize::MAX);
    p.set_tie_rules(read_u16(round_record(cup, round) + cup_fixture_fields::ROUND_LATER_TIE_RULES));
    p.set_flags(p.flags() & 0xf0);
    add_fixture_to_calendar(p);
    1
}

/// A tie decided (`cup_decision::HOME`/`AWAY`): the winner goes on, the loser goes out.
///
/// The winner and loser by `cup_tie_sides`. In the last tie of the tree (`cup_tie::FEEDER_TIE` −1): outcomes 1 and 2,
/// or 3 and 4 in the third-place round (`round_name::THIRD_PLACE_PLAYOFF`), the cup's result news for both
/// (`cup_announce_team`), their progress (`record_team_progress`), the round's prize money (`pay_round_prize_money`) and
/// the cup marked finished when every team has an outcome (`cup_all_teams_decided`). Otherwise the winner takes its side
/// of the next tie (`cup_tie::FEEDER_ROUND`/`FEEDER_TIE`; side A when `cup_tie::FEEDER_SIDE` is set, else side B) and
/// the news; in the semi-final (round = rounds − 3) of a cup with a third-place round (`cup_third_place_round`) the loser
/// takes the same side of the same tie there and the news with outcome −1, otherwise it is out (outcome 0xff) with the
/// news; then the progress of both and the prize money. When the round is before the last one drawn
/// (`next_draw_round()` − 1), the next round was drawn, its tie's fixture was due (`cup_tie::FIXTURE_STATE` 3) and both
/// its teams are known: the home sides of that tie (`exe::cup_set_home_teams_for_round`) and its match
/// (`cup_create_next_round_fixture`). Returns 1.
pub(crate) unsafe fn cup_advance_tie_winner(cup: Cup, f: Fixture, a2: u32, slot: i32, r: i32, feeder: (i32, i32), total: i32, comp_id: i32) -> i32 {
    let (feeder_tie, feeder_round) = feeder;
    let round = f.round_number();
    let third = cup_third_place_round(cup);
    let tie = round_tie(cup, round as i32, slot);
    let (w, l) = cup_tie_sides(cup, tie, f.addr(), r);
    covered!("gra_25 tie decided");
    let status = |t: i16| read_u8(team_entry(cup, t as i32) + cup_team_entry::STATUS);
    let pay = |w: i16, l: i16| {
        let f_: unsafe extern "thiscall" fn(usize, usize, usize, u32, usize) = core::mem::transmute(cup_fixture_fns::PAY_ROUND_PRIZE_MONEY);
        f_(cup.addr(), team_entry(cup, w as i32), team_entry(cup, l as i32), round as u16 as u32, f.addr());
    };
    if feeder_tie == -1 {
        covered!("gra_25 final decided");
        let (sw, sl) = if read_i16(round_record(cup, round as i32) + cup_round::ROUND_CODE) == round_name::THIRD_PLACE_PLAYOFF {
            (cup_team_status::THIRD, cup_team_status::FOURTH)
        } else {
            (cup_team_status::WINNER, cup_team_status::RUNNER_UP)
        };
        write_u8(team_entry(cup, w as i32) + cup_team_entry::STATUS, sw);
        write_u8(team_entry(cup, l as i32) + cup_team_entry::STATUS, sl);
        cup_announce_team(cup, w, status(w) as u32, f.addr(), a2);
        cup_announce_team(cup, l, status(l) as u32, f.addr(), a2);
        cup_record_progress(cup, w, round);
        cup_record_progress(cup, l, round);
        pay(w, l);
        cup.set_run_by_stages(cup_all_teams_decided(total, |k| status(k)));
        return 1;
    }
    let side = if read_u16(tie + cup_tie::FEEDER_SIDE) != 0 { cup_tie::HOME_TEAM } else { cup_tie::AWAY_TEAM };
    write_i16(round_tie(cup, feeder_round, feeder_tie) + side, w);
    cup_announce_team(cup, w, status(w) as u32, f.addr(), a2);
    if round as i32 == cup.round_count() as i32 - 3 && third > -1 {
        covered!("gra_25 semi-final loser to the third-place match");
        write_i16(round_tie(cup, third, feeder_tie) + side, l);
        cup_announce_team(cup, l, u32::MAX, f.addr(), a2);
        // fix (DEFEITOS_DO_ORIGINAL 0x51a150): a semi-final played after the third-place match's date (postponed: the
        // Asian finals put the semi-final two days before it) left that match due with no teams, and the original only
        // creates the late match of the winners' tie: the third place was never played, the cup never finished and no
        // new edition was ever drawn (the Asian Cup Winners' Cup from 2005 on in a long career). Now the third-place
        // match is created the same way, before the final's.
        // (drawing the third-place round does not move next_draw_round: its tie's state tells it was drawn and is due)
        let t = round_tie(cup, third, feeder_tie);
        if read_u8(t + cup_tie::FIXTURE_STATE) == 3 && read_i16(t + cup_tie::HOME_TEAM) != -1 && read_i16(t + cup_tie::AWAY_TEAM) != -1 {
            fixed!("0x51a150", "cup {} third-place match created late (the original would leave it unplayed and the cup unfinished)", read_i32(read_usize(cup.addr() + 4)));
            exe::cup_set_home_teams_for_round(cup, third as u32, feeder_tie as u32);
            cup_create_next_round_fixture(cup, f, third, feeder_tie, comp_id);
        }
    } else {
        write_u8(team_entry(cup, l as i32) + cup_team_entry::STATUS, cup_team_status::OUT);
        cup_announce_team(cup, l, status(l) as u32, f.addr(), a2);
    }
    cup_record_progress(cup, w, round);
    cup_record_progress(cup, l, round);
    pay(w, l);
    let drawn = cup.next_draw_round() as i8 as i32;
    if round as i32 >= drawn - 1 || feeder_round >= drawn {
        return 1;
    }
    let next = round_tie(cup, feeder_round, feeder_tie);
    if read_u8(next + cup_tie::FIXTURE_STATE) != 3 {
        return 1;
    }
    if read_i16(next + cup_tie::HOME_TEAM) == -1 || read_i16(next + cup_tie::AWAY_TEAM) == -1 {
        return 1;
    }
    covered!("gra_25 next round match");
    exe::cup_set_home_teams_for_round(cup, feeder_round as u32, feeder_tie as u32);
    cup_create_next_round_fixture(cup, f, feeder_round, feeder_tie, comp_id)
}

/// The comparer's plan for `cup_process_fixture` (None: a case it does not plan; only the original runs).
///
/// From the state before: the tie (`find_tree_slot_for_fixture`) and its matches played; the decision taken on copies
/// (the tie with the result block written and the fixture, 0x4f bytes, so the original's own decision is the only one
/// that touches the real fixture: with rule 0x2000 the decision changes the marks it reads); then, through the same
/// helpers as the copy (`cup_tie_marks`, `cup_tie_sides`, `cup_replays_exhausted`, `cup_third_place_round`,
/// `cup_all_teams_decided`), the tie afterwards (block, marks, next match, replays), the outcomes, the next tie's and the
/// third-place tie's side, the cup's finished mark and the return value.
pub(crate) unsafe fn cup_process_fixture_plan(cup: Cup, fixture: usize) -> Option<CupFixturePlan> {
    let fixture = Fixture(fixture);
    if fixture.is_null() {
        return None;
    }
    let f = fixture;
    if cup.stage_index() != f.stage_index() || (f.year() as i32) < cup.year() as i32 {
        return None;
    }
    let round = f.round_number() as i32;
    let slot = find_tree_slot_for_fixture(cup.addr(), fixture.addr());
    if slot == -1 {
        return None;
    }
    let tie = round_tie(cup, round, slot);
    let played = read_i8(tie + cup_tie::REPLAYS_PLAYED) as i32 + read_i8(tie + cup_tie::NEXT_MATCH) as i32;
    if !(0..3).contains(&played) {
        return None;
    }
    let mut t = [0u8; 0x35];
    core::ptr::copy_nonoverlapping(tie as *const u8, t.as_mut_ptr(), 0x35);
    core::ptr::copy_nonoverlapping((fixture.addr() + fixture::HOME_GOALS) as *const u8, t.as_mut_ptr().add(cup_fixture_fields::TIE_RESULT_BLOCKS[played as usize]), 10);
    let mut fl = [0u8; fixture::SIZE];
    core::ptr::copy_nonoverlapping(fixture.addr() as *const u8, fl.as_mut_ptr(), fixture::SIZE);
    let (ta, fa) = (t.as_mut_ptr() as usize, fl.as_mut_ptr() as usize);
    let r = cup_fixture_decision(cup, round, ta, fa, played);
    let marks = (read_u8(fa + fixture::HOME_RESULT_MARK), read_u8(fa + fixture::AWAY_RESULT_MARK));
    let (a, b) = cup_tie_marks(cup, ta, fa);
    t[cup_fixture_fields::TIE_HOME_MARK] = a;
    t[cup_fixture_fields::TIE_AWAY_MARK] = b;
    let feeder_tie = read_i16(ta + cup_tie::FEEDER_TIE) as i32;
    let feeder_round = read_i16(ta + cup_tie::FEEDER_ROUND) as i32;
    let mut total = 0i32;
    for k in 0..(cup.round_count() as i32).max(0) {
        total = total.wrapping_add(read_u16(round_record(cup, k) + cup_round::NEW_TEAMS) as i32);
    }
    let mut plan = CupFixturePlan { tie, tie_after: t, marks, result: -1, statuses: Vec::new(), next: None, third: None, finished: None };
    let finished = |changes: &[(i16, u8)]| {
        cup_all_teams_decided(total, |k| changes.iter().find(|c| c.0 == k).map(|c| c.1).unwrap_or_else(|| read_u8(team_entry(cup, k as i32) + cup_team_entry::STATUS)))
    };
    match r {
        cup_decision::FIRST_LEG => {
            plan.tie_after[cup_tie::NEXT_MATCH] = 1;
            plan.result = 3;
        }
        cup_decision::DRAW | cup_decision::LEVEL if cup_replays_exhausted(cup, round, ta) => {
            if feeder_tie == -1 {
                plan.statuses = vec![(read_i16(ta + cup_tie::HOME_TEAM), 1), (read_i16(ta + cup_tie::AWAY_TEAM), 1)];
                plan.finished = Some(finished(&plan.statuses));
                plan.result = 1;
            } else {
                plan.result = 0;
            }
        }
        cup_decision::DRAW | cup_decision::LEVEL => {
            plan.tie_after[cup_tie::REPLAYS_PLAYED] = plan.tie_after[cup_tie::REPLAYS_PLAYED].wrapping_add(1);
            plan.result = if r == cup_decision::DRAW && played >= 2 { 0 } else { 1 };
        }
        cup_decision::HOME | cup_decision::AWAY => {
            let (w, l) = cup_tie_sides(cup, ta, fixture.addr(), r);
            plan.result = 1;
            if feeder_tie == -1 {
                let third_round = read_i16(round_record(cup, round) + cup_round::ROUND_CODE) == round_name::THIRD_PLACE_PLAYOFF;
                plan.statuses = if third_round { vec![(w, 3), (l, 4)] } else { vec![(w, 1), (l, 2)] };
                plan.finished = Some(finished(&plan.statuses));
            } else {
                let side = if read_u16(ta + cup_tie::FEEDER_SIDE) != 0 { cup_tie::HOME_TEAM } else { cup_tie::AWAY_TEAM };
                let next = round_tie(cup, feeder_round, feeder_tie);
                plan.next = Some((next, side, w, read_u8(next + cup_tie::FIXTURE_STATE) == 3));
                let third = cup_third_place_round(cup);
                if round == cup.round_count() as i32 - 3 && third > -1 {
                    plan.third = Some((round_tie(cup, third, feeder_tie) + side, l));
                } else {
                    plan.statuses = vec![(l, cup_team_status::OUT)];
                }
            }
        }
        _ => plan.result = -1,
    }
    Some(plan)
}

/// The address of virtual slot `slot` of the cup.
pub(crate) unsafe fn cup_fixture_virtual(cup: Cup, slot: usize) -> usize {
    read_usize(read_usize(cup.addr()) + slot)
}

/// The tie's winner and loser (team indices) after decision `r` (`cup_decision::HOME`/`AWAY`): side A
/// (`cup_tie::HOME_TEAM`) wins when it is the fixture's home club and the home side went through, or when it is not and
/// the away side went through; otherwise side B (`cup_tie::AWAY_TEAM`).
pub(crate) unsafe fn cup_tie_sides(cup: Cup, tie: usize, fixture: usize, r: i32) -> (i16, i16) {
    let fixture = Fixture(fixture);
    let (a, b) = (read_i16(tie + cup_tie::HOME_TEAM), read_i16(tie + cup_tie::AWAY_TEAM));
    let a_at_home = read_usize(team_entry(cup, a as i32)) == fixture.home_club().addr();
    if (r == cup_decision::HOME) == a_at_home {
        (a, b)
    } else {
        (b, a)
    }
}

/// The third-place round: the last round when its code is `round_name::THIRD_PLACE_PLAYOFF`, otherwise −1.
pub(crate) unsafe fn cup_third_place_round(cup: Cup) -> i32 {
    let n = cup.round_count() as i32;
    if read_i16(round_record(cup, n - 1) + cup_round::ROUND_CODE) == round_name::THIRD_PLACE_PLAYOFF {
        n - 1
    } else {
        -1
    }
}

/// Whether every one of the cup's `total` teams (the low word, signed) has an outcome (`cup_team_entry::STATUS` ≠ 0),
/// with `status(k)` the outcome of team k: 1, or 0 at the first team without one. The value of `Cup::run_by_stages`
/// after a final.
pub(crate) unsafe fn cup_all_teams_decided(total: i32, status: impl Fn(i16) -> u8) -> u8 {
    let n = total as i16;
    let mut k: i16 = 0;
    while k < n {
        if status(k) == 0 {
            return 0;
        }
        k += 1;
    }
    1
}

/// Writes `text` (`"%d"` the round, `"%s"` the competition's name) into the news text buffer, then the error box at
/// `line`.
pub(crate) unsafe fn cup_fixture_error(cup: Cup, text: usize, round: i32, line: u32) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    format(NEWS_TEXT_BUFFER, text, round, read_usize(cup.addr() + league::COMPETITION) + competition::NAME);
    show_error_at(cup_fixture_fns::CUP_CPP, line);
}

/// Calls the cup's virtual `comp_vtable::ANNOUNCE_TEAM_STATUS` (`Cup::add_team_result_news`) for team `team`'s club with
/// outcome `status`, the cup's `stage_index()`, the fixture and the caller's argument.
pub(crate) unsafe fn cup_announce_team(cup: Cup, team: i16, status: u32, fixture: usize, a2: u32) {
    let f: unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, u32) -> u32 = core::mem::transmute(cup_fixture_virtual(cup, comp_vtable::ANNOUNCE_TEAM_STATUS));
    f(cup.addr(), read_usize(team_entry(cup, team as i32)), status, cup.stage_index() as u32, fixture, a2);
}

/// `Cup::record_team_progress(team, round)` through the exe.
pub(crate) unsafe fn cup_record_progress(cup: Cup, team: i16, round: i16) {
    let f: unsafe extern "thiscall" fn(usize, u32, u32) = core::mem::transmute(cup_fixture_fns::RECORD_TEAM_PROGRESS);
    f(cup.addr(), team as i32 as u32, round as u16 as u32);
}

/// The time slice of a match on `date`: 1 on the weekday codes 5 and 6 (the weekend), otherwise 2.
pub(crate) unsafe fn cup_weekend_slice(date: usize) -> u8 {
    let w = exe::date_get_weekday(date) as i16;
    if w == 5 || w == 6 {
        1
    } else {
        2
    }
}

/// `date` + `n` days (`exe::date_add_days`; the count is read as a word).
pub(crate) unsafe fn cup_date_plus(date: usize, n: i32) -> [u8; 8] {
    let mut out = [0u8; 8];
    exe::date_add_days(date, out.as_mut_ptr() as usize, n as u32);
    out
}

/// Swaps the clubs and the club ids of a fixture being built.
pub(crate) unsafe fn cup_swap_fixture_sides(p: Fixture) {
    let (home, away, home_id, away_id) = (p.home_club(), p.away_club(), p.home_club_id(), p.away_club_id());
    p.set_home_club(away);
    p.set_away_club(home);
    p.set_home_club_id(away_id);
    p.set_away_club_id(home_id);
}

/// A fixture being built that is still at the away club's stadium (`club::STADIUM`) moves to the home club's: the
/// stadium and its id (−1 with no stadium).
pub(crate) unsafe fn cup_follow_home_stadium(p: Fixture) {
    if p.stadium() != read_usize(p.away_club().addr() + club::STADIUM) {
        return;
    }
    let stadium = read_usize(p.home_club().addr() + club::STADIUM);
    p.set_stadium(stadium);
    p.set_stadium_id(if stadium != 0 { read_usize(stadium) } else { usize::MAX });
}

/// Sets the ten result bytes of a fixture being built (`fixture::HOME_GOALS` to `fixture::AWAY_AGGREGATE`) to 0xff, "not
/// played".
pub(crate) unsafe fn cup_clear_fixture_result(p: Fixture) {
    for k in 0..10 {
        write_u8(p.addr() + fixture::HOME_GOALS + k, 0xff);
    }
}

/// The match of a next-round tie whose two teams are known, built when the tie's fixture was already due
/// (`cup_tie::FIXTURE_STATE` 3).
///
/// In a local fixture (not zeroed by the original: the bits 0xf0 of `fixture::FLAGS` keep stack leftovers, docs/
/// MAPA_SAVE.md; here zero): the competition and its id (−1 without one); from round `round` the code
/// (`cup_round::ROUND_CODE`, + 3 in a two-legged round), the cup's `stage_label()` and `year()`, the round number; the
/// cup's virtual `comp_vtable::SET_FIXTURE_SUBSTITUTES`; then the round's draw rules, tie rules and match category;
/// bits 0x100, 0x200 and 0x800 of `SQUAD_RULES` cleared, the result bytes "not played", no statistics slot, the match's
/// stage index, no stage (0xff), both side marks 1. Single-legged with tie rule 0x800 (the higher seed at home), the
/// rules become 0x1000 when the home team's seed (`cup_team_entry::SEED_LEVEL`) is not below the away team's, otherwise
/// 0x800. Bit 0x400 of `SQUAD_RULES` when single-legged with `cup_round::SINGLE_LEG_FLAG` above 0. The next round's date
/// (0 in the last round). The clubs of the tie's teams and their ids (no club: the error box, line 0x804 or 0x80f, and
/// −1). The date: today when the round's date is not after the day after tomorrow, otherwise the round's; the slice the
/// round's (`cup_round::TIME_SLICE`); the stadium (`exe::stadium_set_fixture_venue` with `cup_round::VENUE_VALUE` and the
/// cup's `venue_stadium_id()`); a round date not after the day after tomorrow asks the fixture manager for a free date.
/// The result bytes again, the stage index, the result marks 0; at least tomorrow and into the calendar. If the cup is
/// in [`G_COMP_OBJECT_TABLE`] (by `comp_id`): with a human manager at either club, news item 0x14 to both (0 the
/// competition id, 1 the stage label, 2 the round code, 3 and 4 the clubs, the human's first, 5 two legs, 6 the stadium
/// id, 7 the day, 8 the year); in a two-legged round, the second leg: code + 4, bit 0x400 by `SINGLE_LEG_FLAG` above 0,
/// on the later of the round's date + `cup_round::LEG_GAP_DAYS` and three days after the first leg (that one asks the
/// fixture manager for a free date), the slice by the weekday, the sides swapped, the stadium, bits 0x100 to 0x800
/// cleared, the result bytes, the stage index, the result marks 0, at least tomorrow and into the calendar. Returns 1.
pub(crate) unsafe fn cup_create_next_round_fixture(cup: Cup, f: Fixture, round: i32, tie_index: i32, comp_id: i32) -> i32 {
    let stage = f.stage_index();
    let mut buf = [0u8; fixture::SIZE];
    let p = Fixture(buf.as_mut_ptr() as usize);
    let comp = read_usize(cup.addr() + league::COMPETITION);
    if comp != 0 {
        write_usize(p.addr() + fixture::COMPETITION, comp);
        p.set_comp_id((read_usize(comp)) as i32);
    } else {
        p.set_comp_id((usize::MAX) as i32);
        write_usize(p.addr() + fixture::COMPETITION, 0);
    }
    let rr = || round_record(cup, round);
    let code = read_i16(rr() + cup_round::ROUND_CODE);
    p.set_round_name(if read_u8(rr() + cup_round::LEGS) == 2 { code.wrapping_add(3) } else { code });
    p.set_round_prefix(cup.stage_label());
    p.set_season_year(cup.year() as u16);
    p.set_round_number(read_i16(rr() + cup_round::ROUND_NUMBER));
    let substitutes: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(cup_fixture_virtual(cup, comp_vtable::SET_FIXTURE_SUBSTITUTES));
    substitutes(cup.addr(), p.addr());
    let r = rr();
    p.set_round_draw_rules(read_u16(r + cup_round::DRAW_RULES));
    p.set_tie_rules(read_u16(r + cup_round::TIE_RULES));
    p.set_category(read_u8(r + cup_round::MATCH_CATEGORY));
    p.set_flags(p.flags() & 0xf4);
    cup_clear_fixture_result(p);
    p.set_match_stats_slot(usize::MAX);
    p.set_stage_index(stage);
    p.set_stage(0xff);
    p.set_home_side_mark(1);
    p.set_away_side_mark(1);
    let tie = || round_tie(cup, round, tie_index);
    if (read_u8(r + cup_round::LEGS) as i8) < 2 && p.tie_rules() & 0x800 != 0 {
        covered!("gra_25 higher seed at home");
        let seed = |t: i16| read_i8(team_entry(cup, t as i32) + cup_team_entry::SEED_LEVEL);
        p.set_tie_rules(if seed(read_i16(tie() + cup_tie::HOME_TEAM)) >= seed(read_i16(tie() + cup_tie::AWAY_TEAM)) { 0x1000 } else { 0x800 });
    }
    if (read_u8(r + cup_round::SINGLE_LEG_FLAG) as i8) > 0 && (read_u8(r + cup_round::LEGS) as i8) < 2 {
        p.set_flags(p.flags() | 4);
    } else {
        p.set_flags(p.flags() & !4);
    }
    if round < cup.round_count() as i32 - 1 {
        p.set_next_round_day(read_u16(r + cup_round::SIZE + cup_round::DAY));
        p.set_next_round_year((read_i8(r + cup_round::SIZE + cup_round::YEAR_OFFSET) as i16).wrapping_add(cup.year()) as u16);
    } else {
        p.set_next_round_day(0);
        p.set_next_round_year(0);
    }
    for (side, line) in [(cup_tie::HOME_TEAM, 0x804u32), (cup_tie::AWAY_TEAM, 0x80f)] {
        let club = read_usize(team_entry(cup, read_i16(tie() + side) as i32));
        let (at, id_at) = if side == cup_tie::HOME_TEAM { (fixture::HOME_CLUB, fixture::HOME_CLUB_ID) } else { (fixture::AWAY_CLUB, fixture::AWAY_CLUB_ID) };
        write_usize(p.addr() + at, club);
        if club != 0 {
            write_usize(p.addr() + id_at, read_usize(club));
        } else {
            show_error_at(cup_fixture_fns::CUP_CPP, line);
            write_usize(p.addr() + id_at, usize::MAX);
        }
    }
    let soon = cup_date_plus(G_CURRENT_DATE, 2);
    let (soon_day, soon_year) = (read_i16(soon.as_ptr() as usize), read_u16(soon.as_ptr() as usize + 2) as i32);
    let due = || {
        let r = rr();
        let year = read_i8(r + cup_round::YEAR_OFFSET) as i32 + cup.year() as i32;
        year < soon_year || (year == soon_year && soon_day >= read_i16(r + cup_round::DAY))
    };
    let r = rr();
    if due() {
        covered!("gra_25 next round match due now");
        p.set_year(read_u16(G_CURRENT_DATE_YEAR));
        p.set_day(read_u16(G_CURRENT_DATE));
    } else {
        p.set_year((read_i8(r + cup_round::YEAR_OFFSET) as i16).wrapping_add(cup.year()) as u16);
        p.set_day(read_u16(r + cup_round::DAY));
    }
    p.set_time_slice(read_u8(r + cup_round::TIME_SLICE));
    exe::stadium_set_fixture_venue(read_usize(G_STADIUM), read_usize(r + cup_round::VENUE_VALUE), p, cup.venue_stadium_id());
    if due() {
        exe::fixture_manager_find_new_fixture_date(read_usize(G_FIXTURE_MANAGER), p);
    }
    cup_clear_fixture_result(p);
    p.set_stage_index(stage);
    p.set_home_result_mark(result_mark::NONE);
    p.set_away_result_mark(result_mark::NONE);
    add_fixture_to_calendar(p);
    if read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((comp_id as usize).wrapping_mul(4))) == 0 {
        return 1;
    }
    let (home, away) = (p.home_club(), p.away_club());
    if cup_has_human_manager(home.addr()) || cup_has_human_manager(away.addr()) {
        covered!("gra_25 next round news");
        let mut news = [0u32; 0x38]; // the local news item (0xe0 bytes)
        let n = news.as_mut_ptr() as usize;
        exe::new_newsitem(n, 0x14, 0);
        let r = rr();
        exe::newsitem_set_slot(n, 0, read_u32(read_usize(cup.addr() + league::COMPETITION)));
        exe::newsitem_set_slot(n, 1, cup.stage_label() as i32 as u32);
        exe::newsitem_set_slot(n, 2, read_i16(r + cup_round::ROUND_CODE) as i32 as u32);
        exe::newsitem_set_slot(n, 5, (read_u8(r + cup_round::LEGS) == 2) as u32);
        exe::newsitem_set_slot(n, 6, p.stadium_id() as u32);
        exe::newsitem_set_slot(n, 7, p.day() as u32);
        exe::newsitem_set_slot(n, 8, p.year() as u32);
        let (first, second) = if cup_has_human_manager(home.addr()) { (p.home_club_id(), p.away_club_id()) } else { (p.away_club_id(), p.home_club_id()) };
        exe::newsitem_set_slot(n, 3, first as u32);
        exe::newsitem_set_slot(n, 4, second as u32);
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, home);
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, away);
    }
    let r = rr();
    if read_u8(r + cup_round::LEGS) != 2 {
        return 1;
    }
    covered!("gra_25 next round second leg");
    if (read_u8(r + cup_round::SINGLE_LEG_FLAG) as i8) > 0 {
        p.set_flags(p.flags() | 4);
    } else {
        p.set_flags(p.flags() & !4);
    }
    p.set_round_name(read_i16(r + cup_round::ROUND_CODE).wrapping_add(4));
    let first_leg = make_date(p.day() as u32, p.year() as u32);
    let round_day = make_date(read_u16(r + cup_round::DAY) as u32, (read_i8(r + cup_round::YEAR_OFFSET) as i16).wrapping_add(cup.year()) as u16 as u32);
    let by_round = cup_date_plus(round_day.as_ptr() as usize, read_u8(rr() + cup_round::LEG_GAP_DAYS) as i32);
    let by_first_leg = cup_date_plus(first_leg.as_ptr() as usize, 3);
    let ((rd, ry), (fd, fy)) = (cup_date_day_year(&by_round), cup_date_day_year(&by_first_leg));
    if ry < fy || (ry == fy && (rd as i16) < (fd as i16)) {
        p.set_year(fy);
        p.set_day(fd);
        exe::fixture_manager_find_new_fixture_date(read_usize(G_FIXTURE_MANAGER), p);
    } else {
        p.set_year(ry);
        p.set_day(rd);
    }
    p.set_time_slice(cup_weekend_slice(make_date(p.day() as u32, p.year() as u32).as_ptr() as usize));
    cup_swap_fixture_sides(p);
    exe::stadium_set_fixture_venue(read_usize(G_STADIUM), read_usize(rr() + cup_round::VENUE_VALUE), p, cup.venue_stadium_id());
    p.set_flags(p.flags() & 0xf4);
    cup_clear_fixture_result(p);
    p.set_stage_index(stage);
    p.set_home_result_mark(result_mark::NONE);
    p.set_away_result_mark(result_mark::NONE);
    add_fixture_to_calendar(p);
    1
}

/// What `cup_process_fixture` will do to the tie, worked out by the comparer from the state before.
pub(crate) struct CupFixturePlan {
    pub(crate) tie: usize,
    pub(crate) tie_after: [u8; 0x35],
    pub(crate) marks: (u8, u8),
    pub(crate) result: i32,
    pub(crate) statuses: Vec<(i16, u8)>,
    pub(crate) next: Option<(usize, usize, i16, bool)>, // the next tie, the winner's side, the winner, whether its home sides may be re-set
    pub(crate) third: Option<(usize, i16)>,
    pub(crate) finished: Option<u8>,
}

/// Rule: a cup's saved state comes back from its CM3_TEMP file in the order `Cup::save_cup_to_disk` wrote it
/// (docs/MAPA_SAVE.en.md §6): the header fields, the points-average table, the competition, the rounds, the team table
/// with the clubs turned from ids into pointers, the ties of each round, the stages and the entrant book.
///
/// `Cup::load_from_disk(by_id)`. The file name, written at +0x53: the competition's name (`competition::NAME` of the
/// record +4) with '/' and '.' made '_', then "%s_%d.tmp" with the record's id (+0 of the record) when `by_id` (its low
/// byte) is set, or with the cup's `cup::YEAR` otherwise; '/' in the result made '_'. Opened from CM3_TEMP ("rb");
/// without it (a new game), 0. Otherwise, with fread (`exe::crt_fread`, cdecl): the 0x50-byte name again (short: the
/// error box at line 0x12c7, returning 0 with the file left open); the statistics flag (4 bytes): with it 0, the old
/// statistics object (+8), when there, is destroyed but the pointer is left as it was (a defect of the original: +8
/// dangles); with it set, the old one destroyed and a new one made (operator new 0x5ce, `exe::new_comp_stats`(object,
/// this); null when the allocation fails) into +8 and read (`Comp_Stats::load` 0x4ab890, thiscall, ret 4, called even
/// on null). The class's own data through the virtual +0x20 (thiscall, ret 4). `cup::PRIZE_FUND`, +0x52, the
/// importance bias +0x51 and +0x4b (unchecked). Below data version (`game_data_version`) 0x3e013, one byte as the
/// season-closed flag (`cup::SEASON_CLOSED`, sign-extended; short: the box at line 0x12f7) and three bytes skipped;
/// from it on, `cup::SEASON_CLOSED` as 4 bytes (the box at line 0x1305). `cup::VENUE_STADIUM_ID` (unchecked); the
/// substitutes named and the substitutions allowed (short: the box at lines 0x130e and 0x1314, after which the game
/// stops: `fatal_error_at`). `cup::SEASON_SET_UP` as `cup::SEASON_CLOSED` (the boxes at lines 0x1327 and 0x1335,
/// returning 0). Then, each short stopping the game: `cup::RUN_BY_STAGES` (0x133d), `cup::ROUND_COUNT` (0x1343),
/// `cup::TEAM_COUNT` (0x1349), `cup::YEAR` (0x134f), `cup::CURRENT_ROUND` (0x1355), `cup::NEXT_DRAW_ROUND` (0x135b;
/// here only a 0 return counts as short), `cup::CLUB_SIDES` (0x1361), `cup::STAGE_LABEL` (0x1368), the divisions above
/// +0x1c (0x136f) and below +0x20 (0x1376). The points-average table pointer +0x18 (stored in the file as the memory
/// value) and its row count +0x34 (2 bytes): with both nonzero, a new table of 0x13 bytes per row (out of memory: the
/// "Memory Allocation Error" box at line 0x1385, the game stops) read in (unchecked). The competition id (short: the
/// memory box at line 0x138f): +4 = null for −1, otherwise [`G_CLUB_COMP_TABLE`] + 0x6b × id. The round table
/// `cup::ROUND_TABLE`, 0x68 bytes per round (memory box at line 0x139f; short read: the box at line 0x13a6, the game
/// stops). The team table `cup::TEAM_TABLE`, 6 bytes per team (the boxes at lines 0x13ae and 0x13b6, the game stops),
/// each club rebuilt from its id (`cup_load_club_from_id`). The tie tables `cup::TIE_TABLES`: one pointer per round
/// (unchecked), then for each round an array of 0x35 bytes per tie (`cup_round::TIES` of the round; null: the box at
/// line 0x13cf, the game stops) and, round by round, its ties read as one block (not exactly one block read, which
/// includes a round without ties: the box at line 0x13d9, the game stops). `cup::STAGE_COUNT`, `cup::CURRENT_STAGE`,
/// `cup::STAGE_INDEX` (unchecked) and the stages (`cup_load_stages`). The entrant book: capacity
/// `cup::ENTRANT_CAPACITY` and count `cup::ENTRANT_COUNT` (2 bytes each, unchecked); with a count, a new book of 6
/// bytes per place of the capacity (memory box at line 0x1431, the game stops), the capacity's places read and the
/// clubs of the first count places rebuilt from their ids. The file closed (`exe::crt_fclose`) and 1. The old round,
/// team, tie and book arrays are not freed (as the original).
/// Original: `Cup::load_from_disk` (0x51fc00, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn cup_load_from_disk(this: usize, by_id: u32) -> u32 {
    let this = League(this);
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let mut name = [0u8; 0x100];
    let n = name.as_mut_ptr() as usize;
    format(n, 0x991944, this.competition().addr() + competition::NAME); // "%s"
    let mut k = 0;
    while name[k] != 0 {
        if name[k] == b'/' || name[k] == b'.' {
            name[k] = b'_';
        }
        k += 1;
    }
    let file_name = this.addr() + cup::TEMP_FILE_NAME;
    let number = if by_id as u8 != 0 { read_i32(this.competition().addr()) } else { read_i16_as_i32(this.addr() + cup::YEAR) };
    format(file_name, 0x99b838, n, number); // "%s_%d.tmp"
    let mut p = file_name;
    while read_u8(p) != 0 {
        if read_u8(p) == b'/' {
            write_u8(p, b'_');
        }
        p += 1;
    }
    let f = temp_file_open_for_read(file_name);
    if f == 0 {
        covered!("gra_28 cup without the file");
        return 0;
    }
    let read = |a: usize, size: u32| exe::crt_fread(a, size, 1, f);
    if read(file_name, 0x50) != 1 {
        show_error_at(CUP_SOURCE, 0x12c7);
        return 0;
    }
    let mut has_stats = 0u32;
    read(&mut has_stats as *mut u32 as usize, 4);
    let old = this.comp_stats();
    if has_stats == 0 {
        if old != 0 {
            cup_load_delete_comp_stats(old);
        }
    } else {
        covered!("gra_28 cup statistics");
        if old != 0 {
            cup_load_delete_comp_stats(old);
        }
        let o = exe::crt_operator_new(0x5ce);
        let s = if o != 0 { exe::new_comp_stats(o, this) } else { 0 };
        this.set_comp_stats(s);
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_COMP_STATS_LOAD); // Comp_Stats::load
        load(s, f);
    }
    let class_data: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(read_usize(read_usize(this.addr()) + 0x20));
    class_data(this.addr(), f);
    read(this.addr() + cup::PRIZE_FUND, 4);
    read(this.addr() + league::SQUAD_FLAGS, 1);
    read(this.addr() + cup::IMPORTANCE_BIAS, 1);
    read(this.addr() + league::ENTRANTS_ARE_QUALIFIERS, 1);
    let mut byte = 0u8;
    let b = &mut byte as *mut u8 as usize;
    if game_data_version() < 0x3e013 {
        if read(b, 1) != 1 {
            show_error_at(CUP_SOURCE, 0x12f7);
            return 0;
        }
        write_i32(this.addr() + cup::SEASON_CLOSED, byte as i8 as i32);
        read(b, 1);
        read(b, 1);
        read(b, 1);
    } else if read(this.addr() + cup::SEASON_CLOSED, 4) != 1 {
        show_error_at(CUP_SOURCE, 0x1305);
        return 0;
    }
    read(this.addr() + cup::VENUE_STADIUM_ID, 4);
    if read(this.addr() + cup::SUBSTITUTES_NAMED, 1) != 1 {
        fatal_error_at(CUP_SOURCE, 0x130e);
    }
    if read(this.addr() + cup::SUBSTITUTIONS_ALLOWED, 1) != 1 {
        fatal_error_at(CUP_SOURCE, 0x1314);
    }
    if game_data_version() < 0x3e013 {
        if read(b, 1) != 1 {
            show_error_at(CUP_SOURCE, 0x1327);
            return 0;
        }
        write_i32(this.addr() + cup::SEASON_SET_UP, byte as i8 as i32);
        read(b, 1);
        read(b, 1);
        read(b, 1);
    } else if read(this.addr() + cup::SEASON_SET_UP, 4) != 1 {
        show_error_at(CUP_SOURCE, 0x1335);
        return 0;
    }
    for (a, size, line) in [(cup::RUN_BY_STAGES, 1, 0x133d), (cup::ROUND_COUNT, 2, 0x1343), (cup::TEAM_COUNT, 2, 0x1349), (cup::YEAR, 2, 0x134f), (cup::CURRENT_ROUND, 1, 0x1355)] {
        if read(this.addr() + a, size) != 1 {
            fatal_error_at(CUP_SOURCE, line);
        }
    }
    if read(this.addr() + cup::NEXT_DRAW_ROUND, 1) == 0 {
        fatal_error_at(CUP_SOURCE, 0x135b);
    }
    for (a, size, line) in [(cup::CLUB_SIDES, 1, 0x1361), (cup::STAGE_LABEL, 2, 0x1368), (0x1c, 4, 0x136f), (0x20, 4, 0x1376)] {
        if read(this.addr() + a, size) != 1 {
            fatal_error_at(CUP_SOURCE, line);
        }
    }
    // the points-average table: +0x18 (the pointer as saved) and +0x34 (its rows)
    read(this.addr() + cup::AVERAGE_POINTS, 4);
    read(this.addr() + cup::AVERAGE_POINTS_COUNT, 2);
    if read_usize(this.addr() + cup::AVERAGE_POINTS) != 0 && read_i16(this.addr() + cup::AVERAGE_POINTS_COUNT) != 0 {
        let rows = read_i16_as_i32(this.addr() + cup::AVERAGE_POINTS_COUNT);
        let t = exe::crt_malloc((rows as u32).wrapping_mul(0x13));
        write_usize(this.addr() + cup::AVERAGE_POINTS, t);
        if t == 0 {
            fatal_memory_error_box(0x1385, 0x9b58a8);
        }
        exe::crt_fread(t, 0x13, read_i16_as_i32(this.addr() + cup::AVERAGE_POINTS_COUNT) as u32, f);
    }
    let mut comp_id = 0i32;
    if read(&mut comp_id as *mut i32 as usize, 4) != 1 {
        fatal_memory_error_box(0x138f, 0x9b5874);
    }
    write_usize(this.addr() + league::COMPETITION, if comp_id == -1 { 0 } else { read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp_id as usize).wrapping_mul(0x6b)) }); // gra28: the competition record
    let rounds = exe::crt_malloc((read_i16_as_i32(this.addr() + cup::ROUND_COUNT) as u32).wrapping_mul(cup_round::SIZE as u32));
    write_usize(this.addr() + cup::ROUND_TABLE, rounds);
    if rounds == 0 {
        fatal_memory_error_box(0x139f, 0x9b5834);
    }
    if exe::crt_fread(rounds, cup_round::SIZE as u32, read_i16_as_i32(this.addr() + cup::ROUND_COUNT) as u32, f) as i32 != read_i16_as_i32(this.addr() + cup::ROUND_COUNT) {
        fatal_error_at(CUP_SOURCE, 0x13a6);
    }
    let teams = exe::crt_malloc((read_i16_as_i32(this.addr() + cup::TEAM_COUNT) as u32).wrapping_mul(6));
    write_usize(this.addr() + cup::TEAM_TABLE, teams);
    if teams == 0 {
        fatal_error_at(CUP_SOURCE, 0x13ae);
    }
    if exe::crt_fread(teams, 6, read_i16_as_i32(this.addr() + cup::TEAM_COUNT) as u32, f) as i32 != read_i16_as_i32(this.addr() + cup::TEAM_COUNT) {
        fatal_error_at(CUP_SOURCE, 0x13b6);
    }
    let mut i = 0;
    while i < read_i16_as_i32(this.addr() + cup::TEAM_COUNT) {
        cup_load_club_from_id(read_usize(this.addr() + cup::TEAM_TABLE) + 6 * i as usize); // gra28: the club of a cup team
        i += 1;
    }
    write_usize(this.addr() + cup::TIE_TABLES, exe::crt_malloc(((read_i16_as_i32(this.addr() + cup::ROUND_COUNT)) << 2) as u32));
    let ties_of = |r: i32| read_i16_as_i32(read_usize(this.addr() + cup::ROUND_TABLE) + cup_round::SIZE * r as usize + cup_round::TIES);
    let mut r = 0;
    while r < read_i16_as_i32(this.addr() + cup::ROUND_COUNT) {
        let a = exe::crt_malloc((ties_of(r) as u32).wrapping_mul(0x35));
        write_usize(read_usize(this.addr() + cup::TIE_TABLES) + 4 * r as usize, a);
        if read_usize(read_usize(this.addr() + cup::TIE_TABLES) + 4 * r as usize) == 0 {
            fatal_error_at(CUP_SOURCE, 0x13cf);
        }
        r += 1;
    }
    let mut r = 0;
    while r < read_i16_as_i32(this.addr() + cup::ROUND_COUNT) {
        if exe::crt_fread(read_usize(read_usize(this.addr() + cup::TIE_TABLES) + 4 * r as usize), (ties_of(r) as u32).wrapping_mul(0x35), 1, f) != 1 {
            fatal_error_at(CUP_SOURCE, 0x13d9);
        }
        r += 1;
    }
    read(this.addr() + cup::STAGE_COUNT, 4);
    read(this.addr() + cup::CURRENT_STAGE, 4);
    read(this.addr() + cup::STAGE_INDEX, 1);
    cup_load_stages(this.addr(), f);
    read(this.addr() + cup::ENTRANT_CAPACITY, 2);
    read(this.addr() + cup::ENTRANT_COUNT, 2);
    if read_i16(this.addr() + cup::ENTRANT_COUNT) != 0 {
        covered!("gra_28 cup entrant book");
        let book = exe::crt_malloc((read_i16_as_i32(this.addr() + cup::ENTRANT_CAPACITY) as u32).wrapping_mul(6));
        write_usize(this.addr() + cup::ENTRANT_BOOK, book);
        if book == 0 {
            fatal_memory_error_box(0x1431, 0x9b57c0);
        }
        exe::crt_fread(book, 6, read_i16_as_i32(this.addr() + cup::ENTRANT_CAPACITY) as u32, f);
        let mut i = 0;
        while i < read_i16_as_i32(this.addr() + cup::ENTRANT_COUNT) {
            cup_load_club_from_id(read_usize(this.addr() + cup::ENTRANT_BOOK) + 6 * i as usize); // gra28: the club of an entrant book place
            i += 1;
        }
    } else if read_i16(this.addr() + cup::ENTRANT_CAPACITY) > 0 {
        // fix (DEFEITOS_DO_ORIGINAL 0x687b10): a list with nobody in it yet is one all the same: the first to enter is written into it
        write_usize(this.addr() + cup::ENTRANT_BOOK, empty_entrant_book(read_i16(this.addr() + cup::ENTRANT_CAPACITY)));
    }
    exe::crt_fclose(f);
    1
}

/// The list of entrants of a competition loaded before anybody entered: so many places of 6 bytes, all of them free.
pub(crate) unsafe fn empty_entrant_book(places: i16) -> usize {
    let bytes = places as usize * 6;
    let book = exe::crt_malloc(bytes as u32);
    if book != 0 {
        core::ptr::write_bytes(book as *mut u8, 0, bytes);
    }
    fixed!("0x687b10", "a list of {} entrants with nobody in it yet has its place after a load", places);
    book
}

/// Comparer for `cup_load_from_disk`, over the same cup: the original first, then the copy, which reads the same
/// file again with the statistics and stage pointers set aside (so that it neither destroys the original's
/// statistics nor writes into its stage array); the state left by each (`cup_load_state`) and the return must be
/// equal. Then the copy's arrays, statistics and stages are freed (the stages by their deleting destructor, vtable
/// slot 0) and the original's pointers put back. Without the file both return 0 and nothing else is compared.
pub(crate) unsafe extern "thiscall" fn compare_cup_load_from_disk(this: usize, by_id: u32) -> u32 {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_CUP_LOAD_FROM_DISK)(this.addr(), by_id);
    if r == 0 {
        let c = cup_load_from_disk(this.addr(), by_id);
        SCOREBOARD.record(c == 0, || format!("cup_load_from_disk({:#x}, {}): original 0 copy {}", this.addr(), by_id, c));
        return r;
    }
    let original = cup_load_state(this.addr());
    const KEPT: [usize; 7] = [0x8, cup::STAGES, cup::ENTRANT_BOOK, 0x18, cup::ROUND_TABLE, cup::TEAM_TABLE, cup::TIE_TABLES];
    let kept: Vec<usize> = KEPT.iter().map(|&o| read_usize(this.addr() + o)).collect();
    this.set_comp_stats(0);
    write_usize(this.addr() + cup::STAGES, 0);
    let c = cup_load_from_disk(this.addr(), by_id);
    let copy = cup_load_state(this.addr());
    // the copy's allocations
    if read_usize(this.addr() + cup::AVERAGE_POINTS) != 0 && read_i16(this.addr() + cup::AVERAGE_POINTS_COUNT) != 0 && read_usize(this.addr() + cup::AVERAGE_POINTS) != kept[3] {
        exe::crt_free(read_usize(this.addr() + cup::AVERAGE_POINTS));
    }
    if read_usize(this.addr() + cup::TIE_TABLES) != kept[6] {
        for k in 0..read_i16_as_i32(this.addr() + cup::ROUND_COUNT).max(0) as usize {
            exe::crt_free(read_usize(read_usize(this.addr() + cup::TIE_TABLES) + 4 * k));
        }
        exe::crt_free(read_usize(this.addr() + cup::TIE_TABLES));
    }
    for (o, k) in [(cup::ROUND_TABLE, 4), (cup::TEAM_TABLE, 5), (cup::ENTRANT_BOOK, 2)] {
        if read_usize(this.addr() + o) != kept[k] {
            exe::crt_free(read_usize(this.addr() + o));
        }
    }
    if this.comp_stats() != 0 {
        cup_load_delete_comp_stats(this.comp_stats());
    }
    let stages = read_usize(this.addr() + cup::STAGES);
    if stages != 0 {
        if read_i32(this.addr() + cup::CURRENT_STAGE) >= 0 {
            for k in 0..=read_i32(this.addr() + cup::CURRENT_STAGE) as usize {
                let st = read_usize(stages + 4 * k);
                if st != 0 {
                    let delete: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(st)));
                    delete(st, 1);
                }
            }
        }
        exe::crt_free(stages);
    }
    for (k, &o) in KEPT.iter().enumerate() {
        write_usize(this.addr() + o, kept[k]);
    }
    SCOREBOARD.record(r == c && copy == original, || format!("cup_load_from_disk({:#x}, {}): original {} copy {}, state equal {}", this.addr(), by_id, r, c, copy == original));
    r
}

/// The club pointer of a 6-byte cup team entry (`p`, unaligned) rebuilt from the club id stored in the file: −1 gives
/// null, otherwise [`G_CLUB_TABLE`] + `club::SIZE` × id (the table read again each time, as the original).
pub(crate) unsafe fn cup_load_club_from_id(p: usize) {
    let id = read_i32(p);
    write_usize(p, if id == -1 { 0 } else { read_usize(G_CLUB_TABLE).wrapping_add((id as usize).wrapping_mul(club::SIZE)) });
}

/// Destroys a competition's statistics object: `Comp_Stats::~Comp_Stats` (0x49f450, thiscall, ret 0) and the
/// operator delete (`exe::crt_operator_delete`, cdecl).
pub(crate) unsafe fn cup_load_delete_comp_stats(s: usize) {
    let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_COMP_STATS_DESTRUCTOR_COMP_STATS); // Comp_Stats::~Comp_Stats
    destroy(s);
    exe::crt_operator_delete(s);
}

/// The stages part of `cup_load_from_disk`: without a stage array (`cup::STAGES` null) and with a positive
/// `cup::STAGE_COUNT`, a new array of 4 bytes per stage (out of memory: the "Memory Allocation Error" box at line
/// 0x13e9, the game stops); still without an array, nothing. An existing array is reused whatever its size. Then, with
/// `cup::CURRENT_STAGE` not negative, for each stage k from 0 to `cup::CURRENT_STAGE` (read again after each one): its
/// type (1 byte). Type 1, a cup stage: its team count and round count (2 bytes each), a list of the round count's tie
/// counts (2 bytes each, read one by one into a new list; out of memory: the memory box at line 0x1405, the game
/// stops), the stage made (operator new 0xb2, `Cup_Stage::Cup_Stage`(team count, round count, list) 0x5230e0,
/// thiscall, ret 0xc; null when the allocation fails) into slot k, the list freed (`exe::crt_free`) and the stage read
/// (`Cup_Stage::load_from_file` 0x523380, thiscall, ret 4). Type 2, a league stage: its team count and entry count (2
/// bytes each), the stage made (operator new 0xee, `League_Stage::League_Stage`(team count, entry count) 0x68b4f0,
/// thiscall, ret 8) into slot k and read (`League_Stage::load_from_file` 0x68b720, thiscall, ret 4). Another type:
/// nothing read for it. The type and the counts keep their last values when a read falls short (as the original's
/// locals).
pub(crate) unsafe fn cup_load_stages(this: usize, f: usize) {
    if read_usize(this + cup::STAGES) == 0 {
        let n = read_i32(this + cup::STAGE_COUNT);
        if n > 0 {
            let a = exe::crt_malloc((n as u32).wrapping_mul(4));
            write_usize(this + cup::STAGES, a);
            if a == 0 {
                fatal_memory_error_box(0x13e9, 0x9b57fc);
            }
        }
        if read_usize(this + cup::STAGES) == 0 {
            return;
        }
    }
    if read_i32(this + cup::CURRENT_STAGE) < 0 {
        return;
    }
    let (mut kind, mut first, mut second) = (0u8, 0u16, 0u16);
    let mut k = 0i32;
    loop {
        exe::crt_fread(&mut kind as *mut u8 as usize, 1, 1, f);
        let slot = |k: i32| read_usize(this + cup::STAGES) + 4 * k as usize;
        if kind == 1 {
            covered!("gra_28 cup stage of a cup");
            exe::crt_fread(&mut first as *mut u16 as usize, 2, 1, f);
            exe::crt_fread(&mut second as *mut u16 as usize, 2, 1, f);
            let list = exe::crt_malloc(((second as i16 as i32) << 1) as u32);
            if list == 0 {
                fatal_memory_error_box(0x1405, 0x9b5784);
            }
            let mut i = 0;
            while i < second as i16 as i32 {
                exe::crt_fread(list + 2 * i as usize, 2, 1, f);
                i += 1;
            }
            let o = exe::crt_operator_new(0xb2);
            let make: unsafe extern "thiscall" fn(usize, u32, u32, usize) -> usize = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE_5230E0); // Cup_Stage::Cup_Stage
            let s = if o != 0 { make(o, first as u32, second as u32, list) } else { 0 }; // gra28: the cup stage's team and round counts
            write_usize(slot(k), s);
            exe::crt_free(list);
            let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_CUP_STAGE_LOAD_FROM_FILE); // Cup_Stage::load_from_file
            load(read_usize(slot(k)), f);
        } else if kind == 2 {
            covered!("gra_28 cup stage of a league");
            exe::crt_fread(&mut first as *mut u16 as usize, 2, 1, f);
            exe::crt_fread(&mut second as *mut u16 as usize, 2, 1, f);
            let o = exe::crt_operator_new(0xee);
            let make: unsafe extern "thiscall" fn(usize, u32, u32) -> usize = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE_68B4F0); // League_Stage::League_Stage
            let s = if o != 0 { make(o, first as u32, second as u32) } else { 0 };
            write_usize(slot(k), s);
            let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_LEAGUE_STAGE_LOAD_FROM_FILE); // League_Stage::load_from_file
            load(read_usize(slot(k)), f);
        }
        k += 1;
        if k > read_i32(this + cup::CURRENT_STAGE) {
            break;
        }
    }
}

/// What `cup_load_from_disk` left in the cup, for the comparer: the cup's bytes without the pointers it makes (+8
/// statistics, +0xc stages, +0x14 book, +0x18 points-average table, +0xa3 rounds, +0xa7 teams, +0xad ties), the
/// average table, the rounds, the team table (with the club pointers), each round's ties, the book, whether there are
/// statistics and their three counts (+4, +0x14, +0x21), and each stage's class (vtable) and loaded fields
/// (+0x1c..+0x53).
pub(crate) unsafe fn cup_load_state(this: usize) -> Vec<u8> {
    let this = League(this);
    let bytes = |a: usize, n: usize| (0..n).map(move |k| read_u8(a + k));
    let mut v: Vec<u8> = (4..8).chain(0x10..0x14).chain(0x1c..0xa3).chain(0xb1..0xb2).map(|k| read_u8(this.addr() + k)).collect();
    let rows = read_i16_as_i32(this.addr() + cup::AVERAGE_POINTS_COUNT);
    if read_usize(this.addr() + cup::AVERAGE_POINTS) != 0 && rows > 0 {
        v.extend(bytes(read_usize(this.addr() + cup::AVERAGE_POINTS), 0x13 * rows as usize));
    }
    let rounds = read_i16_as_i32(this.addr() + cup::ROUND_COUNT).max(0) as usize;
    if read_usize(this.addr() + cup::ROUND_TABLE) != 0 {
        v.extend(bytes(read_usize(this.addr() + cup::ROUND_TABLE), cup_round::SIZE * rounds));
        if read_usize(this.addr() + cup::TIE_TABLES) != 0 {
            for r in 0..rounds {
                let t = read_usize(read_usize(this.addr() + cup::TIE_TABLES) + 4 * r);
                let n = read_i16_as_i32(read_usize(this.addr() + cup::ROUND_TABLE) + cup_round::SIZE * r + cup_round::TIES).max(0) as usize;
                if t != 0 {
                    v.extend(bytes(t, 0x35 * n));
                }
            }
        }
    }
    if read_usize(this.addr() + cup::TEAM_TABLE) != 0 {
        v.extend(bytes(read_usize(this.addr() + cup::TEAM_TABLE), 6 * read_i16_as_i32(this.addr() + cup::TEAM_COUNT).max(0) as usize));
    }
    if read_i16(this.addr() + cup::ENTRANT_COUNT) != 0 && read_usize(this.addr() + cup::ENTRANT_BOOK) != 0 {
        v.extend(bytes(read_usize(this.addr() + cup::ENTRANT_BOOK), 6 * read_i16_as_i32(this.addr() + cup::ENTRANT_CAPACITY).max(0) as usize));
    }
    let s = this.comp_stats();
    v.push((s != 0) as u8);
    if s != 0 {
        for o in [4usize, 0x14, 0x21] {
            v.extend_from_slice(&read_u32(s + o).to_le_bytes());
        }
    }
    let stages = read_usize(this.addr() + cup::STAGES);
    if stages != 0 {
        for k in 0..=read_i32(this.addr() + cup::CURRENT_STAGE).min(read_i32(this.addr() + cup::STAGE_COUNT) - 1) {
            let st = read_usize(stages + 4 * k as usize);
            v.extend_from_slice(&st.min(1).to_le_bytes());
            if st != 0 {
                v.extend_from_slice(&read_u32(st).to_le_bytes());
                v.extend(bytes(st + 0x1c, 0x53 - 0x1c));
            }
        }
    }
    v
}

/// Cup.cpp's source path (0x9b55ac "E:\dev\CM3\cm3 00-01\cm3\code\comp\Cup.cpp"), for the error boxes.
pub(crate) const CUP_SOURCE: usize = 0x9b55ac;

/// Writes a cup's state into its CM3_TEMP temporary file, in the order `Cup::load_from_disk` reads it.
///
/// `Cup::save_cup_to_disk(by_id)`. The file name at +0x53 (`cup_temp_file_name`) with the competition record's id;
/// without `by_id` (its low byte), a cup whose season is not set up (`SEASON_SET_UP`) writes nothing, otherwise the
/// name takes the cup's `YEAR`. Without a round table, team table or tie tables, the Cup.cpp error box (line 0x147e).
/// The file opened in CM3_TEMP ("wb", `open_temp_file_for_write`); unopened, the error box (line 0x1488; the message
/// "unable to open save file" is printed into a local the box never shows). Then: the 0x50-byte name, the statistics
/// flag (4 bytes) and the statistics (`Comp_Stats::save`), the header (`cup_save_header`), the competition id (the
/// record's first dword; without a record the error box of line 0x14c3 and −1), the round table (0x68 bytes per
/// round), the team table (6 bytes per team, its clubs written as ids and turned back into pointers), each round's
/// ties (0x35 bytes each, `cup_round::TIES`), `STAGE_COUNT`, `CURRENT_STAGE`, `STAGE_INDEX`, the stages
/// (`cup_save_stages`), `ENTRANT_CAPACITY`, `ENTRANT_COUNT` and the entrant book (its first count clubs as ids, the
/// whole capacity written, then the clubs back). The file closed.
/// Defect of the original: with entrants but no book (+0x14 null), the id pass reads through null.
/// Original: `Cup::save_cup_to_disk` (0x5210f0, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn cup_save_cup_to_disk(this: usize, by_id: u32) {
    let this = League(this);
    let cup = Cup(this.addr());
    let has_stats = (this.comp_stats() != 0) as u32;
    let in_the_competition = u32::MAX;
    cup_temp_file_name(this, read_i32(this.competition().addr()));
    if by_id as u8 == 0 {
        if cup.season_set_up() == 0 {
            return;
        }
        cup_temp_file_name(this, this.year() as i32);
    }
    if cup.round_table() == 0 || cup.team_table() == 0 || cup.tie_tables() == 0 {
        show_error_at(CUP_SOURCE, 0x147e);
        return;
    }
    let name = this.addr() + cup::TEMP_FILE_NAME;
    let f = open_temp_file_for_write(name);
    if f == 0 {
        let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
        let mut message = [0u8; 0x100];
        format(message.as_mut_ptr() as usize, 0x9b58dc, name); // "CUP::save_cup_to_disk() - unable to open save file'%s'"
        show_error_at(CUP_SOURCE, 0x1488);
        return;
    }
    covered!("cx01_7 cup saved");
    temp_write(f, name, 0x50, 1);
    temp_write(f, &has_stats as *const u32 as usize, 4, 1);
    if has_stats != 0 {
        let save: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_COMP_STATS_SAVE);
        save(this.comp_stats(), f);
    }
    cup_save_header(this, f);
    if !this.competition().is_null() {
        temp_write(f, this.competition().addr(), 4, 1);
    } else {
        show_error_at(CUP_SOURCE, 0x14c3);
        temp_write(f, &in_the_competition as *const u32 as usize, 4, 1);
    }
    temp_write(f, cup.round_table(), cup_round::SIZE as u32, cup.round_count() as i32 as u32);
    club_entries_to_ids(cup.team_table(), cup.team_count());
    temp_write(f, cup.team_table(), 6, cup.team_count() as i32 as u32);
    club_entries_from_ids(cup.team_table(), cup.team_count());
    for r in 0..cup.round_count().max(0) as usize {
        let ties = read_i16(cup.round_table() + r * cup_round::SIZE + cup_round::TIES) as i32;
        temp_write(f, read_usize(cup.tie_tables() + r * 4), (ties * 0x35) as u32, 1);
    }
    temp_write(f, this.addr() + cup::STAGE_COUNT, 4, 1);
    temp_write(f, this.addr() + cup::CURRENT_STAGE, 4, 1);
    temp_write(f, this.addr() + cup::STAGE_INDEX, 1, 1);
    cup_save_stages(this, f);
    temp_write(f, this.addr() + cup::ENTRANT_CAPACITY, 2, 1);
    temp_write(f, this.addr() + cup::ENTRANT_COUNT, 2, 1);
    let book = this.entrant_book();
    club_entries_to_ids(book, this.entrant_count());
    if book != 0 {
        temp_write(f, book, 6, this.entrant_capacity() as i32 as u32);
    }
    club_entries_from_ids(book, this.entrant_count());
    exe::crt_fclose(f);
}

/// Comparer for `cup_save_cup_to_disk`: the original writes the file, which is read back; the copy writes it again and
/// the two contents (and the name at +0x53) must match. The file is left as the copy wrote it, the same bytes.
pub(crate) unsafe extern "thiscall" fn compare_cup_save_cup_to_disk(this: usize, by_id: u32) {
    let name = |p: usize| { let s = core::slice::from_raw_parts(p as *const u8, 0x50); s[..s.iter().position(|&c| c == 0).unwrap_or(0x50)].to_vec() };
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_CUP_SAVE_CUP_TO_DISK)(this, by_id);
    let name_o = name(this + cup::TEMP_FILE_NAME);
    let o = cup_temp_file_bytes(this);
    cup_save_cup_to_disk(this, by_id);
    let name_r = name(this + cup::TEMP_FILE_NAME);
    let r = cup_temp_file_bytes(this);
    SCOREBOARD.record(name_o == name_r && o == r, || format!("cup_save_cup_to_disk({:#x}, {}): file {:?} {} bytes, copy {:?} {} bytes, first difference at {:?}", this, by_id as u8,
        String::from_utf8_lossy(&name_o), o.len(), String::from_utf8_lossy(&name_r), r.len(), o.iter().zip(r.iter()).position(|(a, b)| a != b)));
}

/// Writes `count` items of `size` bytes from `data` into the open file `f` (`exe::crt_fwrite`).
pub(crate) unsafe fn temp_write(f: usize, data: usize, size: u32, count: u32) {
    exe::crt_fwrite(data, size, count, f);
}

/// Turns the clubs of the first `count` 6-byte entries of `book` into their ids (−1 for none), in place.
pub(crate) unsafe fn club_entries_to_ids(book: usize, count: i16) {
    for i in 0..count.max(0) as usize {
        let e = book + 6 * i;
        let club = read_usize(e);
        write_u32(e, if club != 0 { read_u32(club) } else { u32::MAX });
    }
}

/// The name of a cup's temporary file, written at +0x53 (80 bytes): the competition's long name with '/' and '.' made
/// '_', then "%s_%d.tmp" with the number.
pub(crate) unsafe fn cup_temp_file_name(this: League, number: i32) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let mut name = [0u8; 0x100];
    format(name.as_mut_ptr() as usize, 0x991944, this.competition().name_addr()); // "%s"
    for c in name.iter_mut().take_while(|c| **c != 0) {
        if *c == b'/' || *c == b'.' {
            *c = b'_';
        }
    }
    format(this.addr() + cup::TEMP_FILE_NAME, 0x99b838, name.as_ptr() as usize, number); // "%s_%d.tmp"
}

/// The header of a cup's temporary file, after the name and the statistics: the class's own data (virtual +0x24) and
/// the fields in the order `Cup::load_from_disk` reads them back.
pub(crate) unsafe fn cup_save_header(this: League, f: usize) {
    let class_data: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(read_usize(read_usize(this.addr()) + 0x24));
    class_data(this.addr(), f);
    let a = this.addr();
    for (field, size) in [(cup::PRIZE_FUND, 4), (league::SQUAD_FLAGS, 1), (cup::IMPORTANCE_BIAS, 1), (league::ENTRANTS_ARE_QUALIFIERS, 1),
        (cup::SEASON_CLOSED, 4), (cup::VENUE_STADIUM_ID, 4), (cup::SUBSTITUTES_NAMED, 1), (cup::SUBSTITUTIONS_ALLOWED, 1), (cup::SEASON_SET_UP, 4),
        (cup::RUN_BY_STAGES, 1), (cup::ROUND_COUNT, 2), (cup::TEAM_COUNT, 2), (cup::YEAR, 2), (cup::CURRENT_ROUND, 1), (cup::NEXT_DRAW_ROUND, 1),
        (cup::CLUB_SIDES, 1), (cup::STAGE_LABEL, 2), (league::UPPER_DIVISION_ID, 4), (league::LOWER_DIVISION_ID, 4)] {
        temp_write(f, a + field, size, 1);
    }
    // the points-average table: its pointer +0x18 as it is, its row count +0x34 and its 0x13-byte rows
    temp_write(f, a + cup::AVERAGE_POINTS, 4, 1);
    temp_write(f, a + cup::AVERAGE_POINTS_COUNT, 2, 1);
    let averages = read_usize(a + cup::AVERAGE_POINTS);
    if averages != 0 {
        temp_write(f, averages, 0x13, read_i16(a + cup::AVERAGE_POINTS_COUNT) as i32 as u32);
    }
}

/// The stages of a cup in its temporary file: for each stage up to the current one, its type and, for a cup stage, its
/// team and round counts, each round's tie count and `Cup_Stage::save_to_file`; for a league stage, its club and round
/// counts and `League_Stage::save_to_file`.
pub(crate) unsafe fn cup_save_stages(this: League, f: usize) {
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = League(read_usize(this.stages() + k as usize * 4));
        temp_write(f, stage.addr() + league::COMP_TYPE, 1, 1);
        match stage.comp_type() {
            1 => {
                temp_write(f, stage.addr() + cup::TEAM_COUNT, 2, 1);
                temp_write(f, stage.addr() + cup::ROUND_COUNT, 2, 1);
                let s = Cup(stage.addr());
                for r in 0..s.round_count().max(0) as usize {
                    temp_write(f, s.round_table() + r * cup_round::SIZE + cup_round::TIES, 2, 1);
                }
                let save: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_CUP_STAGE_SAVE_TO_FILE);
                save(stage.addr(), f);
            }
            2 => {
                temp_write(f, stage.addr() + league::CLUB_COUNT, 2, 1);
                temp_write(f, stage.addr() + league::ROUND_COUNT, 2, 1);
                let save: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_LEAGUE_STAGE_SAVE_TO_FILE);
                save(stage.addr(), f);
            }
            _ => {}
        }
        k += 1;
    }
}

/// The bytes of a cup's temporary file (the name at +0x53, in CM3_TEMP); empty when it cannot be read.
pub(crate) unsafe fn cup_temp_file_bytes(this: usize) -> Vec<u8> {
    let path = c_string_bytes(exe::utils_build_file_path(0x987da0, this + cup::TEMP_FILE_NAME)); // "CM3_TEMP"
    std::fs::read(String::from_utf8_lossy(&path).into_owned()).unwrap_or_default()
}

/// `Comp_Stats::save` (0x4ac4e0, comp_stats.cpp, thiscall(file), ret 4).
pub(crate) const FN_COMP_STATS_SAVE: usize = 0x4ac4e0;

/// `Cup_Stage::save_to_file` (0x523eb0, cup_stage.cpp, thiscall(file), ret 4).
pub(crate) const FN_CUP_STAGE_SAVE_TO_FILE: usize = 0x523eb0;

/// `League_Stage::save_to_file` (0x68ca40, league_stage.cpp, thiscall(file), ret 4).
pub(crate) const FN_LEAGUE_STAGE_SAVE_TO_FILE: usize = 0x68ca40;

/// The first day from `d` on (`d` itself included) whose `Date::get_weekday` is `weekday`.
pub(crate) unsafe fn date_moved_to_weekday(mut d: [u8; 8], weekday: u16) -> [u8; 8] {  // renamed 28/11/2026: cup.rs already has date_on_weekday(day, month, year, week)
    while exe::date_get_weekday(d.as_ptr() as usize) as u16 != weekday {
        date_next_day(&mut d);
    }
    d
}

/// The first day after today whose `Date::get_weekday` is `weekday` (tomorrow, then day by day).
pub(crate) unsafe fn first_weekday_after_today(weekday: u16) -> [u8; 8] {
    date_moved_to_weekday(ban_start_in(1), weekday)
}

/// The date one day later (`Date::add_days` into `d`).
pub(crate) unsafe fn date_next_day(d: &mut [u8; 8]) {
    let mut t = [0u8; 8];
    let p = exe::date_add_days(d.as_ptr() as usize, t.as_mut_ptr() as usize, 1);
    copy_record_date(d.as_mut_ptr() as usize, p);
}

/// Builds the Cup base object: the Comp base (`new_comp`), then the Cup vtable, the round being set up and the next
/// round to draw both 0 and the competition type cup (1). Returns the object.
/// Original: `Cup::Cup` (0x518640, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_cup(this: usize) -> usize {
    new_comp(this);
    let cup = Cup(this);
    write_u32(this, CUP_VTABLE);
    cup.set_current_round(0);
    cup.set_next_draw_round(0);
    cup.set_comp_type(1);
    this
}

/// Comparer for `new_cup`: as `compare_new_comp`, over the 0xad bytes up to the Cup round fields.
pub(crate) unsafe extern "thiscall" fn compare_new_cup(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_CUP);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this, 0xad)], || o(this), || new_cup(this));
    SCOREBOARD.record(same && r == n, || format!("new_cup({:#x}): original {:x?} rust {:x?}", this, mo, mr));
    r
}

/// Labels a cup round's two extra fixtures between the same clubs: from two weeks before the round's date
/// (`CupRound` day and year offset, the cup's `YEAR`; `exe::date_sub_weeks`), the next fixture of this competition, this
/// round number and the two clubs (`find_next_fixture` forward from slice 0, the other filters −1) gets the round's code
/// + 3 as its `ROUND_NAME`; then, from the day after it, the next one gets the code + 4. The search stops at the first
/// one not found.
/// Original: `Cup::label_round_extra_fixtures` (0x522c70, Cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn cup_label_round_extra_fixtures(this: usize, round: u32, home: u32, away: u32) {
    covered!("cx01_4 cup round extra fixtures");
    round_extra_fixtures(this, round as i16, home, away, true);
}

/// Comparer for `cup_label_round_extra_fixtures`: the copy finds the fixtures without writing, then the original runs;
/// the fixtures it labelled must be the copy's, with the same names.
pub(crate) unsafe extern "thiscall" fn compare_cup_label_round_extra_fixtures(this: usize, round: u32, home: u32, away: u32) {
    let plan = round_extra_fixtures(this, round as i16, home, away, false);
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(IDX_CUP_LABEL_ROUND_EXTRA_FIXTURES)(this, round, home, away);
    let ok = plan.iter().all(|&(f, name)| f == 0 || Fixture(f).round_name() == name);
    SCOREBOARD.record(ok, || format!("cup_label_round_extra_fixtures({:#x}, round {}, {}, {}): planned {:x?}, names {:x?}", this, round as i16, home as i32, away as i32,
        plan, plan.iter().map(|&(f, _)| if f != 0 { Fixture(f).round_name() } else { 0 }).collect::<Vec<_>>()));
}

/// The two fixtures that `label_round_extra_fixtures` labels (each with the value its `ROUND_NAME` gets), found
/// without writing; with `write`, labelled as they are found.
pub(crate) unsafe fn round_extra_fixtures(this: usize, round: i16, home: u32, away: u32, write: bool) -> [(usize, i16); 2] {
    let cup = Cup(this);
    let record = CupRound(cup.round_table() + round as isize as usize * 0x68);
    let comp_id = read_u32(League(this).competition().addr()) as i32;
    let (mut date, mut scratch, mut moved) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let d = date.as_mut_ptr() as usize;
    exe::new_date(d, record.day() as u16 as u32, (record.year_offset() as i8 as i16).wrapping_add(cup.year()) as u16 as u32);
    let earlier = exe::date_sub_weeks(d, &mut scratch, 2);
    exe::date_operator_3d(d, moved.as_mut_ptr() as usize, earlier);
    let mut found = [(0usize, 0i16); 2];
    for (k, step) in [3i16, 4].into_iter().enumerate() {
        let (mut year, mut day, mut slice) = (read_u16(d + 2), read_u16(d), 0u8);
        let f = find_next_fixture(read_usize(G_FIXTURE_MANAGER), &mut year, &mut day, &mut slice, 1, comp_id, round as i32, home as i32, away as i32, u32::MAX, u32::MAX, u32::MAX);
        if f == 0 {
            break;
        }
        let fixture = Fixture(f);
        let name = record.round_code().wrapping_add(step);
        found[k] = (f, name);
        if write {
            fixture.set_round_name(name);
        }
        if k == 0 {
            // the search goes on from the day after this fixture
            let mut on = [0u8; 8];
            exe::new_date(on.as_mut_ptr() as usize, fixture.day() as u32, fixture.year() as u32);
            exe::date_operator_3d(d, scratch.as_mut_ptr() as usize, on.as_ptr() as usize);
            let next = exe::date_add_days(d, moved.as_mut_ptr() as usize, 1);
            exe::date_operator_3d(d, scratch.as_mut_ptr() as usize, next);
        }
    }
    found
}

/// The Cup vtable.
pub(crate) const CUP_VTABLE: u32 = 0x9693c8;

/// Destroys the Cup base object: the Cup vtable back, then the Comp base (`drop_comp`, through its detour).
/// Original: `Cup::~Cup` (0x518690, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_cup(this: usize) {
    write_u32(this, 0x9693c8); // the Cup vtable
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_COMP_DESTRUCTOR_COMP); // Comp::~Comp
    base(this);
}

/// The base version of the virtual that builds a cup's round table, which every cup overrides: the Cup.cpp error box
/// (line 0x54) and no table (0).
/// Original: `Cup::create_round_table` (0x5186a0, Cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn cup_create_round_table(_this: usize, _stage: u32, _rounds: usize, _extra: usize, _league: usize) -> usize {
    show_error_at(CUP_SOURCE, 0x54);
    0
}

/// The base version of the virtual that sets up a cup's rounds, which every cup overrides: the Cup.cpp error box (line
/// 0x60) and −1.
/// Original: `Cup::set_up_rounds` (0x518710, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn cup_set_up_rounds(_this: usize) -> i32 {
    show_error_at(CUP_SOURCE, 0x60);
    -1
}

pub(crate) unsafe extern "thiscall" fn compare_drop_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_CUP)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_cup_create_round_table(this: usize, stage: u32, rounds: usize, extra: usize, league: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, usize, usize) -> usize>(IDX_CUP_CREATE_ROUND_TABLE)(this, stage, rounds, extra, league)
}

pub(crate) unsafe extern "thiscall" fn compare_cup_set_up_rounds(this: usize) -> i32 {
    original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_CUP_SET_UP_ROUNDS)(this)
}

/// Records a club's projected progress at the cup's stage through `comp_vtable::SET_CLUB_PROGRESS` (the club, the
/// stage index, 1, 1 and the low byte of the team count) and returns 1: the cup form of the projected positions slot.
/// Original: `Cup::update_projected_positions` (0x522c50, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn cup_update_projected_positions(this: usize, club: usize) -> u32 {
    let cup = Cup(this);
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_CLUB_PROGRESS));
    // simplification: the original pushes the two bytes in a register with stale high bytes; the slot reads the bytes
    progress(this, club, cup.stage_index() as u32, 1, 1, cup.team_count() as u8 as u32);
    1
}

/// Finds the last fixture already played between the two clubs of a cup tie: from the current date and slice
/// (`G_CURRENT_DATE`, `G_CURRENT_DAY_SLICE`) backwards (`find_next_fixture` with this competition, the round as the
/// round filter and the two clubs), a fixture still unplayed (`HOME_GOALS` 0xff) moves the cursor back one slice (from
/// slice 0 to slice 2 of the day before, `exe::date_sub_days`) and searches again. Returns the fixture or null; a
/// negative round (line 0x3b9) or tie (line 0x3c1) shows the Cup.cpp error box and null.
/// Original: `Cup::find_scheduled_fixture_for_tie` (0x519d90, Cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn cup_find_scheduled_fixture_for_tie(this: usize, round: i32, tie: i32) -> usize {
    if round < 0 {
        show_error_at(CUP_SOURCE, 0x3b9);
        return 0;
    }
    if tie < 0 {
        show_error_at(CUP_SOURCE, 0x3c1);
        return 0;
    }
    let cup = Cup(this);
    let t = read_usize(cup.tie_tables() + 4 * round as usize) + tie as usize * 0x35;
    let home = read_usize(cup.team_table() + read_i16(t) as isize as usize * 6);
    let away = read_usize(cup.team_table() + read_i16(t + 2) as isize as usize * 6);
    let comp_id = read_i32(League(this).competition().addr());
    let (mut year, mut day, mut slice) = (read_u16(G_CURRENT_DATE_YEAR), read_u16(G_CURRENT_DATE), read_u8(G_CURRENT_DAY_SLICE));
    loop {
        let f = find_next_fixture(read_usize(G_FIXTURE_MANAGER), &mut year, &mut day, &mut slice, 0, comp_id, round, read_i32(home), read_i32(away), u32::MAX, u32::MAX, u32::MAX);
        if f == 0 || Fixture(f).home_goals() as u8 != 0xff {
            return f;
        }
        covered!("cx01_15 tie fixture: one slice back");
        if slice == 0 {
            let (mut date, mut earlier, mut scratch) = ([0u8; 8], [0u8; 8], [0u8; 8]);
            exe::new_date(date.as_mut_ptr() as usize, day as u32, year as u32);
            let e = exe::date_sub_days(date.as_mut_ptr() as usize, earlier.as_mut_ptr() as usize, 1);
            exe::date_operator_3d(date.as_mut_ptr() as usize, scratch.as_mut_ptr() as usize, e);
            day = read_u16(date.as_ptr() as usize);
            year = read_u16(date.as_ptr() as usize + 2);
            slice = 2;
        } else {
            slice -= 1;
        }
    }
}

/// Comparer for `cup_update_projected_positions`: the three position bytes of the club's entry in the statistics of
/// the competition that keeps them, side by side, and the return (`compare_update_projected_positions`'s method).
pub(crate) unsafe extern "thiscall" fn compare_cup_update_projected_positions(this: usize, club: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_CUP_UPDATE_PROJECTED_POSITIONS);
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return o(this, club);
    }
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(entry + comp_stats_club::CURRENT_POSITION, 3)], || o(this, club), || cup_update_projected_positions(this, club));
    SCOREBOARD.record(same && r == n, || format!("cup_update_projected_positions({:#x}, club {:#x}): original {} {:x?} rust {} {:x?}", this, club, r, mo, n, mr));
    r
}

/// Comparer for `cup_find_scheduled_fixture_for_tie` (the fixture found; a negative round or tie, the error box: only
/// the original).
pub(crate) unsafe extern "thiscall" fn compare_cup_find_scheduled_fixture_for_tie(this: usize, round: i32, tie: i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32, i32) -> usize>(IDX_CUP_FIND_SCHEDULED_FIXTURE_FOR_TIE);
    if round < 0 || tie < 0 {
        return o(this, round, tie);
    }
    let r = o(this, round, tie);
    let n = cup_find_scheduled_fixture_for_tie(this, round, tie);
    SCOREBOARD.record(r == n, || format!("cup_find_scheduled_fixture_for_tie({:#x}, round {}, tie {}): original {:#x} rust {:#x}", this, round, tie, r, n));
    r
}

/// The scalar deleting destructor of the cup base: `Cup::~Cup` (0x518690),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Only a plain Cup would reach it: every cup class overrides vtable slot 0 with its own, so in practice
/// it does not run.
/// Original: `Cup::scalar_deleting_destructor` (0x518670, Cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x518690)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_CUP)(this, flags)
}
