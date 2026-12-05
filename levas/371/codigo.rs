// ---------- sbF_11: the AI friendly tournament (friendly.cpp) ----------

/// The days a friendly tournament of `kind` takes (the inline switch of friendly.cpp, the same table as
/// `friendly_get_rest_days_for_kind`): 2 for kinds 1 and 10, 3 for kind 2, 1 for kinds 0, 3, 4 and 11; any other kind
/// the box at line 0xf18 of friendly.cpp and 1.
pub(crate) unsafe fn friendly_tournament_days(kind: i8) -> u8 {
    match kind {
        1 | 10 => 2,
        2 => 3,
        0 | 3 | 4 | 11 => 1,
        _ => {
            show_error_at(0x9cd0a0, 0xf18);
            1
        }
    }
}

/// Rule: an AI preseason tournament for a group of clubs: it starts on the last day of the clubs' common friendly
/// window that still leaves room for the tournament (a friendly cup takes 2 days, a friendly league 3), moved back to a
/// Saturday [inference: weekday 5] when the window is wider than a week; no room: no tournament. The host is the first
/// club; the tournament is named "Friendly Cup" (kind 1) or "Friendly League" (the others), the invitations go out, and
/// every club gets its tournament days in its planned dates and 2 (cup) or 3 (league) more friendlies.
///
/// `Friendly::create_ai_tournament(group, n, kind)`: over the `n` candidates of `group` (signed byte count), the latest
/// `preseason_candidate::WINDOW_START` and the earliest `preseason_candidate::WINDOW_END` (from 0x16d) of those with a
/// window (start ≠ −1), 16-bit signed; the end goes back by the tournament days (`friendly_tournament_days`, the kind a
/// signed byte); start ≥ end: 0. Otherwise the start date = `friendly::PRESEASON_BASE_DATE` + end days
/// (`exe::date_add_days`; the original pushes the day count with the high 16 bits of a pointer, Date::add_days reads
/// the word); when end − start > 6, one day back (`exe::date_sub_days`, `exe::date_operator_3d`) until
/// `exe::date_get_weekday` = 5. The host and the invited clubs are the clubs of the candidates
/// (`preseason_candidate::CLUB_ID`, `club_at`). The name into the text buffer (`FN_LANGLIB_SPRINTF`, cdecl) with byte
/// +0x18 zeroed; `add_tournament`(host, 1, start, 0, 1, 0, 1, n, invited, name) for a cup, (host, kind, start, 3, 1, 0,
/// 0, n, invited, name) for a league; Friendly::send_tournament_invitations of the slot it returns (thiscall, ret 4,
/// even when 0). Then each candidate gets a date list when it has none (`exe::crt_operator_new`(0xe) and LLIST::LLIST;
/// 0 without memory) and its count +4 up by 2 or 3; and, from the start up to the start + the tournament days
/// (exclusive), every day is appended to each candidate's list (`exe::llist_add_tail`(list, day, 8)). Returns 1.
/// Original: `Friendly::create_ai_tournament` (0x5c3be0, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn friendly_create_ai_tournament(this: usize, group: usize, n: u32, kind: u32) -> u32 {
    let n = n as u8 as i8;
    let kind = kind as u8 as i8;
    let candidate = |k: usize| read_usize(group + 4 * k);
    let (mut start, mut end) = (0i16, 0x16di16);
    for k in 0..n.max(0) as usize {
        let c = candidate(k);
        let s = read_i16(c + preseason_candidate::WINDOW_START);
        if s != -1 {
            start = start.max(s);
            end = end.min(read_i16(c + preseason_candidate::WINDOW_END));
        }
    }
    let end = end.wrapping_sub(friendly_tournament_days(kind) as i16); // sbF11: room for the tournament
    if start >= end {
        return 0;
    }
    covered!("sbF_11 ai tournament");
    let (mut first, mut t0, mut t1) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let (pd, p0, p1) = (first.as_mut_ptr() as usize, t0.as_mut_ptr() as usize, t1.as_mut_ptr() as usize);
    exe::date_add_days(this + friendly::PRESEASON_BASE_DATE, pd, end as u16 as u32);
    if end as i32 - start as i32 > 6 {
        while exe::date_get_weekday(pd) as i16 != 5 { // sbF11: back to the weekday 5
            let r = exe::date_sub_days(pd, p0, 1);
            exe::date_operator_3d(pd, p1, r);
        }
    }
    let host = club_at(read_i32(candidate(0) + preseason_candidate::CLUB_ID) as isize).addr();
    // simplification: the original's list of four is the stack, written only for the n candidates; add_tournament
    // copies four (the callers pass n = 4)
    let mut invited = [0usize; 4];
    for (k, slot) in invited.iter_mut().enumerate().take(n.max(0) as usize) {
        *slot = club_at(read_i32(candidate(k) + preseason_candidate::CLUB_ID) as isize).addr();
    }
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let cup = kind == 1;
    format(TS_TEXT, if cup { 0x9cd0e0 } else { 0x9cd0d0 }); // "Friendly Cup" / "Friendly League"
    write_u8(TS_TEXT + 0x18, 0);
    let count = n as i16 as u16 as u32;
    let slot = if cup {
        add_tournament(this, host, 1, pd, 0, 1, 0, 1, count, invited.as_ptr() as usize, TS_TEXT)
    } else {
        add_tournament(this, host, kind as u32, pd, 3, 1, 0, 0, count, invited.as_ptr() as usize, TS_TEXT)
    };
    let invite: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(0x5c5310usize); // Friendly::send_tournament_invitations
    invite(this, slot);
    for k in 0..n.max(0) as usize {
        let c = candidate(k);
        if read_usize(c + preseason_candidate::PLANNED_DATES) == 0 {
            let p = exe::crt_operator_new(0xe);
            let list = if p != 0 { exe::new_llist(p) } else { 0 };
            write_usize(c + preseason_candidate::PLANNED_DATES, list);
        }
        write_u8(c + 4, read_u8(c + 4).wrapping_add(if cup { 2 } else { 3 })); // +4: the candidate's friendly count
    }
    let (mut last, mut day) = ([0u8; 8], first);
    let (pe, pc) = (last.as_mut_ptr() as usize, day.as_mut_ptr() as usize);
    exe::date_add_days(pd, pe, friendly_tournament_days(kind) as i16 as u16 as u32);
    while friendly_date_after(pe, pc) {
        for k in 0..n.max(0) as usize {
            exe::llist_add_tail(read_usize(candidate(k) + preseason_candidate::PLANNED_DATES), pc, 8);
        }
        let r = exe::date_add_days(pc, p1, 1);
        exe::date_operator_3d(pc, p0, r);
    }
    1
}

/// Comparer for `friendly_create_ai_tournament`: only the original (it fills a tournament slot, sends news and grows the
/// lists); the plan: the return (1 when the copy's window leaves room, else 0), and on 1 every candidate with a date
/// list and its count up by 2 (cup) or 3.
pub(crate) unsafe extern "thiscall" fn compare_friendly_create_ai_tournament(this: usize, group: usize, n: u32, kind: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32) -> u32>(IDX_FRIENDLY_CREATE_AI_TOURNAMENT);
    let count = (n as u8 as i8).max(0) as usize;
    let candidates: Vec<usize> = (0..count).map(|k| read_usize(group + 4 * k)).collect();
    let windows: Vec<(i16, i16)> = candidates.iter().map(|&c| (read_i16(c + preseason_candidate::WINDOW_START), read_i16(c + preseason_candidate::WINDOW_END))).collect();
    let (start, end) = windows.iter().filter(|w| w.0 != -1).fold((0i16, 0x16di16), |(s, e), w| (s.max(w.0), e.min(w.1)));
    let days = match kind as u8 as i8 { 1 | 10 => 2, 2 => 3, _ => 1 };
    let expected = (start < end.wrapping_sub(days)) as u32;
    let before: Vec<u8> = candidates.iter().map(|&c| read_u8(c + 4)).collect();
    let r = o(this, group, n, kind);
    let step = if kind as u8 == 1 { 2 } else { 3 };
    let ok = r == expected && (r == 0 || candidates.iter().zip(&before).all(|(&c, &b)| read_u8(c + 4) == b.wrapping_add(step) && read_usize(c + preseason_candidate::PLANNED_DATES) != 0));
    SCOREBOARD.record(ok, || format!("friendly_create_ai_tournament({:#x}, {}, kind {}) returned {} (plan {}), window {}..{}", this, count, kind as u8 as i8, r, expected, start, end));
    r
}

// ---------- cx05_18: the European club finals' hosts and the order of the host table (host_country.cpp) ----------

/// The entries of the host table (`this`: +0 the entries of `HOST_ENTRY_SIZE`, +4 their count, a signed word).
unsafe fn host_entries(this: usize) -> impl Iterator<Item = usize> {
    let (entries, count) = (read_usize(this), read_i16(this + 4).max(0) as usize);
    (0..count).map(move |k| entries + k * HOST_ENTRY_SIZE)
}

/// Picks the hosts of the three European club finals: up to 50 European nations (`nation::CONTINENT` equal to
/// [`KEY_CONTINENT_EUROPE`]) with state of development 1, league standard above 7 and a national stadium of more than
/// 40000 seats (`stadium::CAPACITY`), each once; fewer than 3: the box at line 0x3b5 and nothing more. The candidates
/// are shuffled (each position k swapped with a random one, `exe::utils_random`(n)) and the first three go, in table
/// order, as the default host (`host_entry::HOST`) of the entries of the Champions League, the UEFA Cup and the Cup
/// Winners' Cup.
/// Original: `HostCountry::pick_european_final_hosts` (0x5fad20, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pick_european_final_hosts(this: usize) {
    let mut candidates = [0usize; 50];
    let mut n = 0i8;
    let europe = read_usize(KEY_CONTINENT_EUROPE);
    let mut i = 0i32;
    while i < read_i32(G_NATION_COUNT) && n < 50 {
        let nation = Nation(read_usize(G_NATION_TABLE) + i as usize * nation::SIZE);
        let continent = nation.continent();
        let stadium = read_usize(nation.addr() + nation::NATIONAL_STADIUM);
        if continent != 0 && read_usize(continent) == europe && read_i8(nation.addr() + nation::STATE_OF_DEVELOPMENT) == 1
            && read_i8(nation.addr() + nation::LEAGUE_STANDARD) > 7 && stadium != 0 && read_i32(stadium + stadium::CAPACITY) > 40000 // cx05_18: a big enough stadium
            && !candidates[..n as usize].contains(&nation.addr()) {
            candidates[n as usize] = nation.addr();
            n += 1;
        }
        i += 1;
    }
    if n < 3 {
        return show_error_at(0x9cf0d8, 0x3b5);
    }
    covered!("cx05_18 european finals hosts");
    for k in 0..n as usize {
        let r = exe::utils_random(n as i32) as i8 as isize as usize;
        candidates.swap(k, r);
    }
    let finals = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_EUROPEAN_CUP_WINNERS_CUP];
    let mut next = 0usize;
    for e in host_entries(this) {
        if next < 3 && finals.iter().any(|&key| read_u32(e + host_entry::COMP) == read_u32(key)) {
            write_u32(e + host_entry::HOST, read_u32(candidates[next])); // cx05_18: the nation's id as the host
            next += 1;
        }
    }
}

/// Comparer for `pick_european_final_hosts`: it draws at random (the hosts and the generator cannot be compared twice),
/// so only the original runs; then the plan: the three finals' hosts are distinct European nations.
pub(crate) unsafe extern "thiscall" fn compare_pick_european_final_hosts(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_PICK_EUROPEAN_FINAL_HOSTS);
    o(this);
    let finals = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_EUROPEAN_CUP_WINNERS_CUP];
    let hosts: Vec<u32> = host_entries(this).filter(|&e| finals.iter().any(|&key| read_u32(e + host_entry::COMP) == read_u32(key))).take(3).map(|e| read_u32(e + host_entry::HOST)).collect();
    let europe = read_usize(KEY_CONTINENT_EUROPE);
    let european = hosts.iter().all(|&h| {
        let c = Nation(read_usize(G_NATION_TABLE) + h as usize * nation::SIZE).continent();
        c != 0 && read_usize(c) == europe
    });
    let distinct = hosts.len() < 2 || (hosts[0] != hosts[1] && hosts.get(2).map_or(true, |&h| h != hosts[0] && h != hosts[1]));
    SCOREBOARD.record(european && distinct, || format!("pick_european_final_hosts({:#x}): hosts {:?}", this, hosts));
}

/// The order of the host table (qsort and bsearch): by year (`host_entry::YEAR`, unsigned word), then by decision day
/// (`host_entry::DECISION_DAY`, unsigned word); the difference.
/// Original: `host_country_compare_entries` (0x5fb3f0, host_country.cpp, cdecl).
pub(crate) unsafe extern "C" fn host_country_compare_entries(a: usize, b: usize) -> i32 {
    let (ya, yb) = (read_u16(a + host_entry::YEAR), read_u16(b + host_entry::YEAR));
    if ya != yb {
        return ya as i32 - yb as i32; // cx05_18: the year first
    }
    read_u16(a + host_entry::DECISION_DAY) as i32 - read_u16(b + host_entry::DECISION_DAY) as i32
}

/// Comparer for `host_country_compare_entries`: both run (pure) and return the same.
pub(crate) unsafe extern "C" fn compare_host_country_compare_entries(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_HOST_COUNTRY_COMPARE_ENTRIES)(a, b);
    let n = host_country_compare_entries(a, b);
    SCOREBOARD.record(r == n, || format!("host_country_compare_entries({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

// ---------- cx09_15: the English Premier Division turnover and the promotion and relegation chain of the Football League (eng_prm.cpp) ----------

/// The eng_prm.cpp source path, for the error boxes.
const ENG_PRM_SOURCE: usize = 0x9c43b0;

/// The English season turnover, led by the Premier Division: `league::SEASON_CLOSED` = 0; the promotion and relegation
/// chain (virtual `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN` with 1); the Conference exchange
/// (EngPrm::exchange_conference_feeder_clubs 0x5750a0 when the Conference ([`KEY_CLUB_COMP_ENGLISH_CONFERENCE`]) is
/// loaded, otherwise EngPrm::exchange_conference_clubs_unplayed 0x574e60); League::free_table (`exe::league_free_table`
/// with 0); the round dates freed and zeroed; with statistics, `exe::comp_stats_archive_season_and_reset`(1); the year
/// + 1; then, each with the eng_prm.cpp box of its line and an early end: the rules (virtual
/// `comp_vtable::SET_UP_RULES`, 0x267), the table (EngPrm::create_table 0x574a20, 0x26e), the fixtures
/// (`exe::league_create_fixtures`, 0x274) and the order (`exe::league_sort_table`(0), 0x27b). Then the predicted
/// positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`); the division tier of the Third Division clubs capped
/// (`exe::league_limit_club_division_tier`(Third, 1, 3, −3, 1)) and, with the Conference, of its clubs (2, 0, −3, 1);
/// the First, Second and Third Divisions' turnovers (virtual `comp_vtable::START_NEW_SEASON`) and the Conference's
/// when loaded; the board expectations and the referee renewal, whose value is returned (0 after a box: the original
/// returns the box's eax, unread).
/// Original: `EngPrm::start_new_season` (0x574c10, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_start_new_season(this: usize) -> u32 {
    let l = League(this);
    l.set_season_closed(0);
    let chain: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this) + league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN));
    chain(this, 1);
    let exchange = if comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE) != 0 { 0x5750a0usize } else { 0x574e60 };
    let exchange: unsafe extern "thiscall" fn(usize) = core::mem::transmute(exchange);
    exchange(this);
    exe::league_free_table(this, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    l.set_year(l.year().wrapping_add(1));
    if bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x267);
        return 0;
    }
    let create_table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(0x574a20usize);
    if create_table(this) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x26e);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x274);
        return 0;
    }
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x27b);
        return 0;
    }
    covered!("cx09_15 english turnover");
    bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_PREDICTED_POSITIONS);
    exe::league_limit_club_division_tier(comp_by_global(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION), 1, 3, -3, 1);
    let conference = comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    if conference != 0 {
        exe::league_limit_club_division_tier(conference, 2, 0, -3, 1);
    }
    for key in [KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, KEY_CLUB_COMP_ENGLISH_CONFERENCE] {
        let division = comp_by_global(key);
        if key != KEY_CLUB_COMP_ENGLISH_CONFERENCE || division != 0 {
            bra_nat_first_call_virtual_no_args(division, comp_vtable::START_NEW_SEASON);
        }
    }
    set_expectations_and_renew_officials(l)
}

/// The promotion and relegation chain of the Football League, run by the Premier Division: the final positions of the
/// Premier, First, Second and Third Divisions (virtual `league_vtable::RECORD_FINAL_POSITIONS`, in that order); the
/// exchanges Premier–First, First–Second and Second–Third (`exe::league_promote_and_relegate`(upper, lower, 1, `arg`,
/// −1, −1) on this league). With the Conference loaded: its final positions; then its champion (table row 0) must have
/// a ground fit for the Third Division (`exe::financetable_get_club_finance` on `G_FINANCE_TABLE`, then
/// `exe::finance_upgrade_stadium_for_league`(the Third Division's `league::REQUIRED_SEATS` and
/// `league::REQUIRED_CAPACITY`, signed words, its competition id, 1)): fit, the Third–Conference exchange as above;
/// otherwise the Third Division's last row (`league::CLUB_COUNT` − 1) gets `league_table_row::STATUS` 0xfe (it stays
/// up) and the override news (Comp::send_promotion_relegation_override_news on the Third Division with the Conference
/// record, the champion, 0 and 2).
/// Original: `EngPrm::process_promotion_relegation_chain` (0x5752e0, eng_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn eng_prm_process_promotion_relegation_chain(this: usize, arg: u32) {
    let conference = comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    let third = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION));
    let final_positions = |league: usize| {
        let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(league) + league_vtable::RECORD_FINAL_POSITIONS));
        f(league);
    };
    final_positions(this);
    for key in [KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION] {
        final_positions(comp_by_global(key));
    }
    let ladder = [KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION];
    for pair in ladder.windows(2) {
        exe::league_promote_and_relegate(this, comp_by_global(pair[0]), comp_by_global(pair[1]), 1, arg, -1, -1);
    }
    if conference == 0 {
        return;
    }
    final_positions(comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE));
    let champion = read_usize(exe::league_get_table_row(conference, 0));
    let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), champion);
    let seats = third.required_seats() as i16 as i32;
    let capacity = third.required_capacity() as i16 as i32;
    if exe::finance_upgrade_stadium_for_league(finance, seats, capacity, read_usize(third.competition().addr()), 1) != 0 {
        covered!("cx09_15 conference champion promoted");
        exe::league_promote_and_relegate(this, third, comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE), 1, arg, -1, -1);
        return;
    }
    covered!("cx09_15 conference champion refused");
    write_u8(exe::league_get_table_row(third, third.club_count() as i32 - 1) + league_table_row::STATUS, 0xfe);
    let champion = read_usize(exe::league_get_table_row(conference, 0));
    exe::comp_send_promotion_relegation_override_news(third, comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE), champion, 0usize, 2);
}

/// Comparer for `eng_prm_start_new_season`: only the original (it rebuilds the leagues); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_PRM_START_NEW_SEASON);
    compare_state_league_new_season("eng_prm_start_new_season", League(this), || o(this))
}

/// Comparer for `eng_prm_process_promotion_relegation_chain`: only the original (it moves the clubs).
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_process_promotion_relegation_chain(this: usize, arg: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_ENG_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, arg)
}

// ---------- rx13_1: the European awards: the object, its four awards and the award day (award/european_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\european_awards.cpp" (the error boxes).
const EUROPEAN_AWARDS_CPP: usize = 0x9c48c8;
/// `EuropeanAwards::init_awards(file)` (0x583480, thiscall, ret 4), through its hook.
const FN_EUROPEAN_AWARDS_INIT: usize = 0x583480;

/// The European awards' class: the vtable 0x96a1bc, no nation record, nation id 2, type 2, no month ratings.
const EUROPEAN_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96a1bc, nation_key: None, nation_id: 2, kind: 2, month_ratings: None };

/// The four European player awards of the year in table order (goalkeeper, defender, midfielder, striker) with the
/// position mask each one's top three is chosen from.
const EUROPEAN_YEAR_AWARDS: [(usize, i32); 4] = [
    (KEY_STAFF_COMP_EUROPEAN_GOALKEEPER_OF_THE_YEAR, 1),
    (KEY_STAFF_COMP_EUROPEAN_DEFENDER_OF_THE_YEAR, 6),
    (KEY_STAFF_COMP_EUROPEAN_MIDFIELDER_OF_THE_YEAR, 0x38),
    (KEY_STAFF_COMP_EUROPEAN_STRIKER_OF_THE_YEAR, 0x40),
];

/// rule: the European awards object belongs to no nation; from a saved game it loads its awards, otherwise it creates
/// them
///
/// `nation_awards_construct` with `EUROPEAN_AWARDS`: the `NationAwards` base, the vtable, no nation record, the id 2
/// and the type 2; with a file, the saved awards; when they do not load (or without a file),
/// `EuropeanAwards::init_awards(file)`. Returns this.
/// Original: `EuropeanAwards::EuropeanAwards` (0x583400, european_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn european_awards_construct(this: usize, file: usize) -> usize {
    covered!("rx13_1 european awards object");
    nation_awards_construct(this, &EUROPEAN_AWARDS, file, core::mem::transmute(FN_EUROPEAN_AWARDS_INIT))
}

/// rule: Europe has four awards of the year, the goalkeeper, the defender, the midfielder and the striker of the year,
/// each with national reputation 8000 and world reputation 7000, for players, with no club competition
///
/// The count +8 = 4 and the table (the error box at line 0x60 without it), then the four year awards
/// (`nation_awards_build`): nation id, slot, the staff competition of `EUROPEAN_YEAR_AWARDS`, 8000, 7000, no club
/// competition (−1), kind 1, no scope, option 0, the file, for players. The original counts the slot index only when an
/// award's new succeeds (so one failed new shifts the rest); the copy keeps the fixed slots.
/// Original: `EuropeanAwards::init_awards` (0x583480, european_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn european_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let specs: Vec<AwardSpec> = EUROPEAN_YEAR_AWARDS.iter().enumerate()
        .map(|(k, &(key, _))| AwardSpec::Year([n, k as u32, read_u32(key), 8000, 7000, u32::MAX, 1, 0, 0, file as u32, 1])) // rx13_1: 8000 and 7000
        .collect();
    covered!("rx13_1 european awards built");
    nation_awards_build(this, &specs, EUROPEAN_AWARDS_CPP, 0x60);
}

/// rule: on 16 June of every season but 2001, the best three European players of the year by position: the
/// goalkeepers, the defenders, the midfielders and the strikers, from the world year ratings
///
/// Nothing when today's year is 2001 (`cm_date::YEAR` 0x7d1). On 16 June (`awards_day_is`(16, month 5)): a local
/// record list (`exe::new_llist`), then for each award of `EUROPEAN_YEAR_AWARDS` in order the top three
/// (`FN_NATION_AWARDS_AWARD_TOP_THREE_FROM_RATINGS`(today, the award, the award manager's world year ratings +0x10,
/// `KEY_CONTINENT_EUROPE`, the position mask, 1, the list)), and the list freed (`exe::drop_llist`). No base month
/// check.
/// Original: `EuropeanAwards::daily_update` (0x5836a0, european_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn european_awards_daily_update(this: usize, today: usize) {
    if read_u16(today + cm_date::YEAR) == 0x7d1 {
        return;
    }
    if !awards_day_is(today, 0x10, 5) { // rx13_1: 16 June
        return;
    }
    covered!("rx13_1 european awards given");
    let mut list = [0u8; 0xe];
    let list = list.as_mut_ptr() as usize;
    exe::new_llist(list);
    let top_three: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, i32, u32, usize) = core::mem::transmute(FN_NATION_AWARDS_AWARD_TOP_THREE_FROM_RATINGS);
    let ratings = read_usize(read_usize(G_AWARD_MANAGER) + 0x10); // the world year ratings
    for (k, &(_, mask)) in EUROPEAN_YEAR_AWARDS.iter().enumerate() {
        top_three(this, today, nation_award(this, k), ratings, read_u32(KEY_CONTINENT_EUROPE), mask, 1, list); // rx13_1: one shared list
    }
    exe::drop_llist(list);
}

pub(crate) unsafe extern "thiscall" fn compare_european_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_EUROPEAN_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &EUROPEAN_AWARDS, 4, "european_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_european_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_EUROPEAN_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "european_awards_init");
}

/// Only the original (the awards are given once and post news).
pub(crate) unsafe extern "thiscall" fn compare_european_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_EUROPEAN_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx13_2: the international awards: the object and its six awards (award/international_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\international_awards.cpp" (the error boxes).
const INTERNATIONAL_AWARDS_CPP: usize = 0x9e9dd4;
/// `InternationalAwards::init_awards(file)` (0x632b30, thiscall, ret 4), through its hook.
const FN_INTERNATIONAL_AWARDS_INIT: usize = 0x632b30;

/// The international awards' class: the vtable 0x96bb78, no nation record, nation id 1, type 4, no month ratings.
const INTERNATIONAL_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96bb78, nation_key: None, nation_id: 1, kind: 4, month_ratings: None };

/// The six international player awards of the year in table order with their (national, world) reputations: the FIFA
/// world player, the world footballer, the African, European and South American footballers and the Oceania player.
const INTERNATIONAL_YEAR_AWARDS: [(usize, u32, u32); 6] = [
    (KEY_STAFF_COMP_FIFA_WORLD_PLAYER_OF_THE_YEAR, 9000, 8000),
    (KEY_STAFF_COMP_WORLD_FOOTBALLER_OF_THE_YEAR, 9000, 8000),
    (KEY_STAFF_COMP_AFRICAN_FOOTBALLER_OF_THE_YEAR, 7000, 5250),
    (KEY_STAFF_COMP_EUROPEAN_FOOTBALLER_OF_THE_YEAR, 9000, 8000),
    (KEY_STAFF_COMP_SOUTH_AMERICAN_FOOTBALLER_OF_THE_YEAR, 7000, 6000),
    (KEY_STAFF_COMP_OCEANIA_PLAYER_OF_THE_YEAR, 5000, 3000),
];

/// The 14-byte scope of the FIFA world player award's shortlist: the kind byte 5, three dwords −1 and the byte 10 [the
/// meaning of each: inference; the YEAR_AWARD constructor hands it to the shortlist's constructor].
const FIFA_WORLD_PLAYER_SCOPE: [u8; 0xe] = [5, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xa];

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
