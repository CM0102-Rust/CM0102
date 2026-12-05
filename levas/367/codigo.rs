// ---------- sx19_11: the Scottish league ruling body: constructor, card rules (disciplinary points) and the points ban (ruling_body/rb_scotland_league.cpp) ----------

/// The Scottish league ruling body: vtable 0x96ee14, record slot 0, rule set 0x18, ban scale 5, Scotland in Europe,
/// league rule 0x18, cup rule 0x19, the European rule 1.
pub(crate) const SCOTLAND_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ee14, record_slot: 0, rule_set: 0x18, scale: 5,
    nation: Some(KEY_NATION_SCOTLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x18, cup_rule: 0x19, continental_rule: 1 };

/// Byte +0xa of a Scottish entry: the points bans of two seasons ago (bits 0..2) and of last season (bits 3..5).
const SCOTLAND_PAST_BANS: usize = 0xa;
/// Byte +0xb of a Scottish entry: the points bans of this season (bits 0..2, up to 7).
const SCOTLAND_SEASON_BANS: usize = 0xb;

/// Builds the Scottish league ruling body (`ruling_body_class_construct` with `SCOTLAND_LEAGUE_RULING_BODY`). Returns
/// this.
/// Original: `RbScotlandLeague::RbScotlandLeague` (0x7e2470, rb_scotland_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_scotland_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_11 scottish league body built");
    ruling_body_class_construct(this, file, &SCOTLAND_LEAGUE_RULING_BODY)
}

/// The disciplinary points of an offence under the Scottish rules (signed code): up to 3 two points, up to 8 three, 9
/// five, 10 twelve, above that thirty-two.
pub(crate) fn scotland_offence_points(offence: i8) -> u16 {
    match offence {
        i8::MIN..=3 => 2,
        4..=8 => 3,
        9 => 5,
        10 => 0xc,
        _ => 0x20,
    }
}

/// The points of a Scottish red card (signed offence code, −1 none): none for −1, 5 for 9, 12 below 12, 32 from 12.
pub(crate) fn scotland_red_card_points(offence: i8) -> u16 {
    match offence {
        -1 => 0,
        9 => 5,
        i8::MIN..=0xb => 0xc,
        _ => 0x20,
    }
}

/// Turns each 16 disciplinary points of a Scottish entry into a points ban: for each, this season's ban count (up to 7)
/// goes up by one, the entry loses 16 points and the ban grows by this season's count plus the two past seasons' counts
/// (read once, before). Returns the matches added and the amount (16 per ban); (0, 0) under 16 points.
pub(crate) unsafe fn scotland_points_bans(entry: usize) -> (u8, u16) {
    let (mut matches, mut amount) = (0u8, 0u16);
    if read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS) < 0x10 {
        return (0, 0);
    }
    let past = read_u8(entry + SCOTLAND_PAST_BANS);
    let (two_ago, last) = (past & 7, (past >> 3) & 7);
    while read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS) >= 0x10 { // sx19_11: each 16 Scottish points
        covered!("sx19_11 scottish points ban");
        let season = read_u8(entry + SCOTLAND_SEASON_BANS);
        if season & 7 < 7 {
            write_u8(entry + SCOTLAND_SEASON_BANS, (season & !7) | ((season + 1) & 7));
        }
        let points = read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS);
        write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, points.wrapping_sub(0x10));
        matches = matches.wrapping_add((read_u8(entry + SCOTLAND_SEASON_BANS) & 7).wrapping_add(two_ago).wrapping_add(last));
        amount += 0x10;
    }
    (matches, amount)
}

/// The Scottish league card rules' verdict. Exactly one red card bans for one match (reason 2, amount 1) and adds its
/// offence's points (`scotland_red_card_points`). Each booking adds its offence's points (`scotland_offence_points`;
/// the first booking's code, then the second's). Then each 16 points become a points ban (`scotland_points_bans`;
/// reason 0, the amount 16 per ban). The ban starts today after a red card and in 14 days otherwise, under the league
/// rule set.
pub(crate) unsafe fn scotland_league_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let add_points = |p: u16| write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS).wrapping_add(p));
    let (mut matches, mut reason, mut amount) = (0u8, 0xffu8, 0i16);
    if row.red_card() == 1 {
        covered!("sx19_11 scottish red card");
        matches = 1;
        reason = 2;
        amount = 1;
        add_points(scotland_red_card_points(red_card_offence(row)));
    }
    for k in 0..row.yellow_cards() as i8 {
        covered!("sx19_11 scottish booking");
        let offence = if k == 0 { row.first_card_offence() } else { row.second_card_offence() };
        add_points(scotland_offence_points(offence)); // sx19_11: the points of a Scottish booking
    }
    let (bans, points_amount) = scotland_points_bans(entry);
    if points_amount != 0 {
        matches = matches.wrapping_add(bans);
        reason = 0;
        amount = points_amount as i16;
    }
    let start = if row.red_card() != 0 { ban_start_today() } else { ban_start_in(0xe) }; // sx19_11: two weeks without a red card
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules: own_rules(&SCOTLAND_LEAGUE_RULING_BODY), start });
    CardVerdict { pending: Vec::new(), ban }
}

/// Applies a player's cards of one match under the Scottish league rules (`scotland_league_card_verdict`): nothing
/// without a booking or a red card; the ban, when there is one, goes to the discipline with its news.
/// Original: `RbScotlandLeague::process_match_cards` (0x7e24c0, rb_scotland_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_scotland_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| scotland_league_card_verdict(MatchRecordRow(row), e));
}

/// The 20-byte record of a Scottish points ban: the matches, none served, no days, today's date, the league and cup
/// rule sets (18 19 ff ff), reason 0, the amount and the flags with bit 2 set. The original keeps the other flag bits
/// as stack garbage; here they are 0.
pub(crate) unsafe fn scotland_points_ban_record(matches: u8, amount: u16) -> [u8; 0x14] {
    let mut r = [0u8; 0x14];
    let p = r.as_mut_ptr() as usize;
    write_u8(p + ban_record::MATCHES, matches);
    write_u8(p + ban_record::MATCHES_SERVED, 0);
    write_u16(p + ban_record::DAYS, 0xffff);
    copy_record_date(p + ban_record::START_DATE, ban_start_today().as_ptr() as usize);
    let rules = [SCOTLAND_LEAGUE_RULING_BODY.league_rule, SCOTLAND_LEAGUE_RULING_BODY.cup_rule, 0xff, 0xff];
    for k in 0..4 {
        write_u8(p + ban_record::RULES + k, rules[k]);
    }
    write_u8(p + ban_record::REASON, 0);
    write_u16(p + ban_record::REASON_AMOUNT, amount);
    write_u8(p + ban_record::FLAGS, 4);
    r
}

/// Turns the player's Scottish disciplinary points into a ban starting today (`scotland_points_bans` on his entry,
/// created when missing): the ban goes to the discipline under the league and cup rule sets, with its news for the
/// fixture, and the routine returns 1; under 16 points, 0. Called by the Scottish cup's red card (vtable slot 0xc).
/// Original: `RbScotlandLeague::check_points_ban` (0x7e2720, rb_scotland_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_scotland_league_check_points_ban(this: usize, id: u32, fixture: usize) -> u32 {
    let entry = exe::rulingbody_find_or_add_discipline_entry(this, id, 1);
    let (matches, amount) = scotland_points_bans(entry);
    if matches == 0 {
        return 0;
    }
    let mut r = scotland_points_ban_record(matches, amount);
    add_ban(read_usize(G_DISCIPLINE), id, r.as_mut_ptr() as usize);
    let post: unsafe extern "thiscall" fn(usize, usize, usize, usize) = core::mem::transmute(FN_POST_BAN_NEWS);
    post(read_usize(G_DISCIPLINE), staff_at(id as isize).addr(), r.as_mut_ptr() as usize, fixture);
    1
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SCOTLAND_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SCOTLAND_LEAGUE_RULING_BODY, "rb_scotland_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SCOTLAND_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| scotland_league_card_verdict(MatchRecordRow(row), e), "rb_scotland_league_process_match_cards");
}

/// Comparer of the points ban: the ban cannot be handed out twice, so the copy works on a copy of the player's entry
/// (found or created as the original does first) and only the original runs. Checked afterwards: the return, the
/// entry's points and ban counts, and, when the player had no ban in the body before, the new ban's matches, rules,
/// reason, amount and flag bit 2.
pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_league_check_points_ban(this: usize, id: u32, fixture: usize) -> u32 {
    let e = exe::rulingbody_find_or_add_discipline_entry(this, id, 1);
    let mut local = [0u8; 0xe];
    core::ptr::copy_nonoverlapping(e as *const u8, local.as_mut_ptr(), 0xe);
    let had_ban = read_i16(e + ruling_body_entry::BAN_INDEX) > -1;
    let l = local.as_mut_ptr() as usize;
    let (matches, amount) = scotland_points_bans(l);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> u32>(IDX_RB_SCOTLAND_LEAGUE_CHECK_POINTS_BAN)(this, id, fixture);
    let e = ruling_body_entry(this, id);
    let state = |p: usize| (read_u16(p + ruling_body_entry::DISCIPLINE_POINTS), read_u8(p + SCOTLAND_PAST_BANS), read_u8(p + SCOTLAND_SEASON_BANS));
    let mut ok = e != 0 && r == (matches != 0) as u32 && state(e) == state(l);
    if ok && r == 1 && !had_ban {
        let s = read_i16(e + ruling_body_entry::BAN_INDEX);
        let b = read_usize(read_usize(G_DISCIPLINE) + discipline_fields::BANS).wrapping_add((s as i32 as usize).wrapping_mul(20));
        let x = scotland_points_ban_record(matches, amount);
        let p = x.as_ptr() as usize;
        ok = s > -1 && read_u8(b) == matches && read_u32(b + ban_record::RULES) == read_u32(p + ban_record::RULES)
            && read_u8(b + ban_record::REASON) == 0 && read_u16(b + ban_record::REASON_AMOUNT) == amount
            && read_u8(b + ban_record::FLAGS) & 4 == 4;
    }
    SCOREBOARD.record(ok, || format!("rb_scotland_league_check_points_ban(player {}): {} (expected {}, {} matches, amount {}), entry {:?} (expected {:?})",
        id, r, (matches != 0) as u32, matches, amount, if e != 0 { state(e) } else { (0, 0, 0) }, state(l)));
    r
}

// ---------- sx19_12: the Scottish league body's new season and the Scottish cup ruling body (constructor and card rules) (ruling_body/rb_scotland_league.cpp, rb_scotland_cup.cpp) ----------

/// Rolls one Scottish entry into a new season: last season's points bans become the two-seasons-ago count, this
/// season's become last season's (the top two bits of +0xa are kept), this season's count and the points go to zero.
pub(crate) unsafe fn scotland_entry_new_season(e: usize) {
    let (past, season) = (read_u8(e + SCOTLAND_PAST_BANS), read_u8(e + SCOTLAND_SEASON_BANS));
    write_u8(e + SCOTLAND_PAST_BANS, ((past >> 3) & 7) | ((season & 7) << 3) | (past & 0xc0)); // sx19_12: the bans move back a season
    write_u8(e + SCOTLAND_SEASON_BANS, season & 0xf8);
    write_u16(e + ruling_body_entry::DISCIPLINE_POINTS, 0);
}

/// At the new season, rolls every entry of the Scottish league body into it (`scotland_entry_new_season`): unlike the
/// other bodies, no entry is freed and the bookings and red cards stay.
/// Original: `RbScotlandLeague::start_new_season` (0x7e2980, rb_scotland_league.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn rb_scotland_league_start_new_season(this: usize) {
    covered!("sx19_12 scottish new season");
    let entries = read_usize(this + ruling_body::ENTRIES);
    for k in 0..read_i32(this + ruling_body::ENTRY_COUNT).max(0) as usize {
        scotland_entry_new_season(entries + k * 0xe);
    }
}

/// The Scottish cup ruling body: vtable 0x96edf4, record slot 1, rule set 0x19, ban scale 5, Scotland in Europe, league
/// rule 0x18, cup rule 0x19, the European rule 1.
pub(crate) const SCOTLAND_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96edf4, record_slot: 1, rule_set: 0x19, scale: 5,
    nation: Some(KEY_NATION_SCOTLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x18, cup_rule: 0x19, continental_rule: 1 };

/// Builds the Scottish cup ruling body (`ruling_body_class_construct` with `SCOTLAND_CUP_RULING_BODY`). Returns this.
/// Original: `RbScotlandCup::RbScotlandCup` (0x7e21a0, rb_scotland_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_scotland_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx19_12 scottish cup body built");
    ruling_body_class_construct(this, file, &SCOTLAND_CUP_RULING_BODY)
}

/// Whether a Scottish cup red card goes to the league instead: exactly one red card with fewer than two bookings in the
/// match (a straight red).
pub(crate) unsafe fn scotland_cup_red_to_league(row: MatchRecordRow) -> bool {
    row.red_card() == 1 && row.yellow_cards() < 2
}

/// The league's part of a straight red in the Scottish cup: 12 disciplinary points on the player's Scottish league
/// entry (created when missing) and the league body's points ban check (vtable slot 0xc, `check_points_ban`, with the
/// fixture). Returns whether the league handed out a ban.
pub(crate) unsafe fn scotland_cup_red_league_ban(row: MatchRecordRow, fixture: usize) -> bool {
    let league = ruling_body_of_rule(read_usize(G_DISCIPLINE), SCOTLAND_LEAGUE_RULING_BODY.rule_set);
    let e = exe::rulingbody_find_or_add_discipline_entry(league, row.staff_id() as u32, 1);
    write_u16(e + ruling_body_entry::DISCIPLINE_POINTS, read_u16(e + ruling_body_entry::DISCIPLINE_POINTS).wrapping_add(0xc)); // sx19_12: 12 league points
    let check: unsafe extern "thiscall" fn(usize, u32, usize) -> u32 = core::mem::transmute(read_usize(read_usize(league) + 0xc)); // slot 0xc: check_points_ban
    check(league, row.staff_id() as u32, fixture) != 0
}

/// The Scottish cup card rules' verdict. Any red card bans for one match (reason 2, amount 1). All the match's
/// bookings add to the entry's count; from two, the player is banned for one match per pair (reason 1, the count as the
/// amount) and the count keeps the odd one. A straight red (`scotland_cup_red_to_league`) also goes to the league
/// (`league_ban`); when the league hands out a ban, the cup hands out none. The ban starts today, under the cup rule set.
pub(crate) unsafe fn scotland_cup_card_verdict(row: MatchRecordRow, entry: usize, league_ban: impl FnOnce() -> bool) -> CardVerdict {
    let (mut matches, mut reason, mut amount) = (0u8, 0xffu8, 0i16);
    if row.red_card() != 0 {
        covered!("sx19_12 scottish cup red card");
        matches = 1;
        reason = 2;
        amount = 1;
    }
    let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(row.yellow_cards());
    write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
    if count > 1 { // sx19_12: a Scottish cup ban per two bookings
        covered!("sx19_12 scottish cup booking ban");
        matches = matches.wrapping_add(count / 2);
        reason = 1;
        amount = count as i16;
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count % 2);
    }
    let by_league = scotland_cup_red_to_league(row) && league_ban();
    let ban = (matches != 0 && !by_league).then(|| ImmediateBan { matches, reason, amount, rules: own_rules(&SCOTLAND_CUP_RULING_BODY), start: ban_start_today() });
    CardVerdict { pending: Vec::new(), ban }
}

/// Applies a player's cards of one match under the Scottish cup rules (`scotland_cup_card_verdict`, a straight red
/// through `scotland_cup_red_league_ban`): nothing without a booking or a red card; the ban, when there is one, goes to
/// the discipline with its news.
/// Original: `RbScotlandCup::process_match_cards` (0x7e21f0, rb_scotland_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_scotland_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| scotland_cup_card_verdict(MatchRecordRow(row), e, || scotland_cup_red_league_ban(MatchRecordRow(row), fixture)));
}

/// Comparer of the Scottish new season: the copy rolls a copy of the entries, the original runs, the bytes are
/// compared.
pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_league_start_new_season(this: usize) {
    let entries = read_usize(this + ruling_body::ENTRIES);
    let n = read_i32(this + ruling_body::ENTRY_COUNT).max(0) as usize;
    let mut copy = core::slice::from_raw_parts(entries as *const u8, n * 0xe).to_vec();
    for k in 0..n {
        scotland_entry_new_season(copy.as_mut_ptr() as usize + k * 0xe);
    }
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RB_SCOTLAND_LEAGUE_START_NEW_SEASON)(this);
    let got = core::slice::from_raw_parts(entries as *const u8, n * 0xe);
    let wrong = (0..n).find(|&k| got[k * 0xe..k * 0xe + 0xe] != copy[k * 0xe..k * 0xe + 0xe]);
    SCOREBOARD.record(wrong.is_none(), || format!("rb_scotland_league_start_new_season: entry {:?} of {}", wrong, n));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SCOTLAND_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SCOTLAND_CUP_RULING_BODY, "rb_scotland_cup_construct")
}

/// Comparer of the Scottish cup card rules (`compare_card_rules`). A straight red also touches the league body (its
/// points and maybe a ban), which cannot happen twice: then only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_rb_scotland_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SCOTLAND_CUP_PROCESS_MATCH_CARDS);
    if scotland_cup_red_to_league(MatchRecordRow(row)) {
        return o(this, row, fixture);
    }
    compare_card_rules(this, row, || o(this, row, fixture), |e| scotland_cup_card_verdict(MatchRecordRow(row), e, || false), "rb_scotland_cup_process_match_cards");
}

// ---------- sx19_13: the Welsh ruling body (constructor and card rules) (ruling_body/rb_wales.cpp) ----------

/// The Welsh ruling body: vtable 0x96ef34, record slot 0, rule set 0x28, ban scale 8, Wales in Europe, league rule
/// 0x28, no cup rule, the European rule 1.
pub(crate) const WALES_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ef34, record_slot: 0, rule_set: 0x28, scale: 8,
    nation: Some(KEY_NATION_WALES), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x28, cup_rule: 0xff, continental_rule: 1 };

/// Builds the Welsh ruling body (`ruling_body_class_construct` with `WALES_RULING_BODY`). Returns this.
/// Original: `RbWales::RbWales` (0x7e43c0, rb_wales.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_wales_construct(this: usize, file: usize) -> usize {
    covered!("sx19_13 welsh body built");
    ruling_body_class_construct(this, file, &WALES_RULING_BODY)
}

/// The Welsh card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans for one
/// match; every fifth booking (one per match) bans for one more (amount 5); under the Welsh rule set.
pub(crate) unsafe fn wales_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_13 welsh cards");
    stepped_card_verdict(this, row, fixture, entry, &WALES_RULING_BODY, 5) // sx19_13: every fifth Welsh booking
}

/// Applies a player's cards of one match under the Welsh rules (`wales_card_verdict`).
/// Original: `RbWales::process_match_cards` (0x7e4410, rb_wales.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_wales_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| wales_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_wales_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_WALES_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &WALES_RULING_BODY, "rb_wales_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_wales_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_WALES_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| wales_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_wales_process_match_cards");
}

// ---------- cx03_8: the round set-up of the Scottish Challenge Cup and the Welsh Cup, and the Scottish League Cup entrants (sco_chal_cup.cpp, wel_cup.cpp, sco_lge_cup.cpp) ----------

/// The rounds of the Scottish Challenge Cup and of the two other cups that share the virtual (vtables 0x96a360 and
/// 0x96cd30): a prize fund of 200,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `ScoChalCup::set_up_rounds` (0x7ed2e0, sco_chal_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn sco_chal_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx03_8 cup rounds with a 200,000 prize fund");
    set_up_prize_rounds(Cup(this), 200_000)
}

/// The rounds of the Welsh Cup: a prize fund of 50,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `WelCup::set_up_rounds` (0x924e00, wel_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wel_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx03_8 welsh cup rounds");
    set_up_prize_rounds(Cup(this), 50_000)
}

/// Whether the club plays in the Champions League or the UEFA Cup this season (`club.continental_comp_id()`).
unsafe fn in_uefa_club_cups(c: Club) -> bool {
    let id = c.continental_comp_id() as usize;
    id == read_usize(KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE) || id == read_usize(KEY_CLUB_COMP_UEFA_CUP)
}

/// One pass of the Scottish League Cup entrants over the club table: each club of `division` that is not in the
/// Champions League nor the UEFA Cup enters at slot `k` with the class `class(club)`. With `limited`, the pass stops
/// once the list is full; without it (the first three passes) the original does not check the list size.
unsafe fn sco_lge_cup_enter_division(this: Cup, k: &mut i32, division: usize, limited: bool, class: impl Fn(Club) -> u8) {
    let mut i: i16 = 0;
    while (i as i32) < read_i32(G_CLUB_COUNT) {
        if limited && *k >= this.team_count() as i32 {
            return;
        }
        let c = Club(eng_cc_cup_club_by_index(i));
        if division_comp_id(c.addr()) == Some(read_usize(division)) && !in_uefa_club_cups(c) {
            eng_cc_cup_write_entrant(this, *k, c.addr(), class(c));
            *k += 1;
        }
        i = i.wrapping_add(1);
    }
}

/// rule: the Scottish League Cup takes 40 clubs in 1999 and 42 after: the four Scottish divisions from the Third up
/// (the Third, Second and First whole, the Premier until the list is full), then the Scottish clubs playing in the
/// Champions League or the UEFA Cup, who get a bye; with more than 7 of those, the one whose European cup has the lowest
/// reputation loses the bye, one at a time, down to 7; the byes are capped at 12. Each club's draw class is its last
/// league position plus 0x50 in the Third, 0x3c in the Second, 0x28 in the First (0x28 alone for a club relegated from
/// the Premier) and 0x14 in the Premier; the European clubs 0.
///
/// `cup::TEAM_COUNT` = 0x28 when the year (`cup::YEAR`) is 1999, else 0x2a; the byes byte +0xb2 = 0; the list
/// (`exe::crt_malloc` of 6 per team into `cup::TEAM_TABLE`; out of memory, the box of line 0x191 and −1). The passes
/// (`sco_lge_cup_enter_division`) of the Third, Second and First (unchecked) and the Premier (until full); then the
/// European pass: each club with a division, while the list is not full, in one of the four Scottish divisions and
/// playing in the Champions League or the UEFA Cup: the byes byte + 1 and the club enters with class 0, stopping once the
/// list is full. The first `cup::TEAM_COUNT` − byes entries are sorted (`exe::crt_qsort`, 6-byte entries,
/// `cup_compare_entries_by_level_desc` 0x522190, cdecl). Then, while the byes (a signed byte) are above 7: among the
/// last byes entries the one whose European cup (`club.continental_comp_id()`, the record of `G_CLUB_COMP_TABLE`) has
/// the lowest reputation (the first of the lowest; none below 20000, or an empty range: the box of line 0x213 and the
/// loop ends) swaps its club with the first of those entries (only the club pointers), and the byes go down by one. A
/// list not full returns 0; otherwise byes above 12 become 12 and it returns 1.
/// The original reads the relegated club's last division without checking it (a club of the First with no last
/// division would crash it); the copy treats it as not relegated.
/// Original: `ScoLgeCup::collect_entrants` (0x7f0400, sco_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn sco_lge_cup_collect_entrants(this: usize) -> i32 {
    collect_scottish_league_cup_entrants(Cup(this)).0
}

/// The body of `sco_lge_cup_collect_entrants`: returns the result and the number of entrants.
unsafe fn collect_scottish_league_cup_entrants(this: Cup) -> (i32, i32) {
    let byes = this.addr() + 0xb2; // the signed count of byes for the clubs in the European cups
    this.set_team_count(if this.year() == 1999 { 0x28 } else { 0x2a });
    write_u8(byes, 0);
    let list = exe::crt_malloc(this.team_count() as i32 as u32 * 6);
    this.set_team_table(list);
    if list == 0 {
        show_error_at(0xa7af38, 0x191);
        return (-1, 0);
    }
    let mut k = 0i32;
    sco_lge_cup_enter_division(this, &mut k, KEY_CLUB_COMP_SCOTTISH_THIRD_DIVISION, false, |c| c.last_position().wrapping_add(0x50));
    sco_lge_cup_enter_division(this, &mut k, KEY_CLUB_COMP_SCOTTISH_SECOND_DIVISION, false, |c| c.last_position().wrapping_add(0x3c));
    sco_lge_cup_enter_division(this, &mut k, KEY_CLUB_COMP_SCOTTISH_FIRST_DIVISION, false, |c| {
        if came_from_division(c.addr(), KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION) {
            covered!("cx03_8 relegated from the scottish premier");
            0x28
        } else {
            c.last_position().wrapping_add(0x28)
        }
    });
    sco_lge_cup_enter_division(this, &mut k, KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION, true, |c| c.last_position().wrapping_add(0x14));
    let scottish = [KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION, KEY_CLUB_COMP_SCOTTISH_FIRST_DIVISION, KEY_CLUB_COMP_SCOTTISH_SECOND_DIVISION, KEY_CLUB_COMP_SCOTTISH_THIRD_DIVISION];
    let mut i: i16 = 0;
    while (i as i32) < read_i32(G_CLUB_COUNT) {
        let c = Club(eng_cc_cup_club_by_index(i));
        if let Some(d) = division_comp_id(c.addr()) {
            if k != this.team_count() as i32 && scottish.iter().any(|&key| d == read_usize(key)) && in_uefa_club_cups(c) {
                covered!("cx03_8 scottish club in the european cups");
                write_u8(byes, read_u8(byes).wrapping_add(1));
                eng_cc_cup_write_entrant(this, k, c.addr(), 0);
                k += 1;
                if k == this.team_count() as i32 {
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    exe::crt_qsort(this.team_table(), (this.team_count() as i32 - read_u8(byes) as i8 as i32) as u32, 6, 0x522190usize);
    while (read_u8(byes) as i8) > 7 {
        let count = read_u8(byes) as i8 as i32;
        let start = (k - count) as i16;
        let mut lowest: i16 = 20000;
        let mut best: i32 = -1;
        let mut c = start;
        if (c as i32) < k {
            while (c as i32) < k {
                let club = Club(read_usize(this.team_table() + c as usize * 6));
                let cup = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((club.continental_comp_id() as usize).wrapping_mul(0x6b)));
                if cup.reputation() < lowest {
                    lowest = cup.reputation();
                    best = c as i32;
                }
                c = c.wrapping_add(1);
            }
        }
        if best as i16 == -1 {
            show_error_at(0xa7af38, 0x213);
            break;
        }
        covered!("cx03_8 european bye given up");
        let first = this.team_table() + (k - count) as usize * 6;
        let other = this.team_table() + (best as i16) as usize * 6;
        let club = read_usize(first);
        write_usize(first, read_usize(other));
        write_usize(other, club);
        write_u8(byes, read_u8(byes).wrapping_sub(1));
    }
    if k != this.team_count() as i32 {
        return (0, k);
    }
    if (read_u8(byes) as i8) > 12 {
        write_u8(byes, 12);
    }
    (1, k)
}

pub(crate) unsafe extern "thiscall" fn compare_sco_chal_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_SCO_CHAL_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("sco_chal_cup_set_up_rounds", Cup(this), || o(this), || sco_chal_cup_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_wel_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_WEL_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("wel_cup_set_up_rounds", Cup(this), || o(this), || wel_cup_set_up_rounds(this))
}

/// Comparer for `sco_lge_cup_collect_entrants`: side by side over the team count and the byes byte, the return and the
/// list (`eng_cc_cup_compare_entrant_list`, the copy's list freed).
pub(crate) unsafe extern "thiscall" fn compare_sco_lge_cup_collect_entrants(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_SCO_LGE_CUP_COLLECT_ENTRANTS);
    let cup = Cup(this);
    eng_cc_cup_compare_entrant_list("sco_lge_cup_collect_entrants", cup, &[(this + cup::TEAM_COUNT, 2), (this + 0xb2, 1)], || o(this),
        || collect_scottish_league_cup_entrants(cup), |_, n| 6 * n.max(0) as usize)
}

// ---------- cx03_9: the fate news of the two Welsh league cups and the Welsh League Cup progress (wel_lge_cup.cpp, wel_prm_cup.cpp) ----------

/// The text "{club} through to ..." of a club going through a group: the text (`langlib_sprintf`(0xde1f64, `format`, the
/// club's `club::SHORT_GENDER_NAME` byte twice, its `club::SHORT_NAME`): 5 pushes; add esp, 0x14 -> cdecl) set in
/// `text` (`exe::text_set_string` with 0xde1f64) with the club link (`exe::text_add_link`(text, short name, 0x7d5,
/// club)).
pub(crate) unsafe fn club_through_text(text: usize, club_id: u32, format: usize) {
    let club = club_at(club_id as isize);
    let b = club.short_gender_name() as i8 as i32;
    let name = club.addr() + club::SHORT_NAME;
    let sprintf: unsafe extern "C" fn(usize, usize, i32, i32, usize) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    sprintf(0xde1f64, format, b, b, name);
    exe::text_set_string(text, 0xde1f64usize as *const u8);
    exe::text_add_link(text, name as *const u8, 0x7d5, club); // the club link
}

/// The news text of a club's fate in a cup played in groups then a knockout stage: the same body in WelLgeCup,
/// WelPrmCup, ConMercCup, ConmebolLiber and ConmebolMerc (checked instruction by instruction: only the knockout stage
/// and the "through" text change), and in ItaCup with stage 7.
///
/// `build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28). Stage (a
/// signed byte) below `knockout`: outcome 6 with `news`, the generic group sentence
/// (`exe::comp_util_write_group_qualify_news`(club_id, a4, the competition `+4`, 6, news, text), cdecl); 6 without
/// `news`, the `through` text (`club_through_text`); 0xfe, the group sentence with −2; other outcomes nothing. At the
/// knockout stage: with `news`, the tie result (`exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6,
/// text)); without, the win or defeat (`exe::comp_util_write_cup_win_or_defeat_news`(club_id, a5, outcome, text)), both
/// cdecl. Above it: nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn write_group_cup_fate_news(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a8: u32, news: u32, text: usize,
    knockout: i8, through: usize, branch: &'static str) {
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < knockout {
        if d == 6 {
            if news != 0 {
                return exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
            }
            covered!(branch);
            club_through_text(text, club_id, through);
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, a4, comp, -2, news, text);
        }
    } else if f == knockout {
        if news != 0 {
            exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
        } else {
            exe::comp_util_write_cup_win_or_defeat_news(club_id, a5, outcome, text);
        }
    }
}

/// Comparer of `write_group_cup_fate_news`: the "through" text alone (a club going through the groups without a news
/// object) side by side with `compare_text_writer` (the original into the caller's Text, the copy into a local one);
/// the paths that pass the news object on to the generic cup news only the original (they may also write the news
/// object, which takes its text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_group_cup_fate_news(name: &'static str, knockout: i8, club_id: u32, outcome: u32, stage: u32, news: u32, text: usize,
    original: impl FnOnce(), copy: impl FnOnce(usize)) {
    if (stage as u8 as i8) < knockout && outcome as u8 == 6 && news == 0 && text != 0 {
        return compare_text_writer(text, original, copy, || format!("{}(club {}, outcome {}, stage {})", name, club_id, outcome as u8, stage as u8 as i8));
    }
    original()
}

/// rule: the Welsh League Cup news of a club's fate: in the groups (stages below 5) qualification and elimination
/// through the generic group sentence, or "{club} through to quarter finals" for a club going through with no news
/// object; in the knockout (stage 5) the tie result (`write_group_cup_fate_news`).
/// Original: `WelLgeCup::build_fate_news_text` (0x9265e0, wel_lge_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn wel_lge_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    write_group_cup_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 5, 0x9a7e9c, "cx03_9 welsh league cup through to quarter finals") // cx03_9: the Welsh League Cup knockout
}

/// rule: the Welsh Premier Cup news of a club's fate: as the Welsh League Cup's, with the knockout at stage 1
/// (`write_group_cup_fate_news`, "{club} through to quarter finals").
/// Original: `WelPrmCup::build_fate_news_text` (0x927f40, wel_prm_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn wel_prm_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    write_group_cup_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 1, 0x9a7e9c, "cx03_9 welsh premier cup through to quarter finals") // cx03_9: the Welsh Premier Cup knockout
}

/// Stores a club's three progress codes in its statistics entry (`exe::comp_stats_find_club_entry` on `league::COMP_STATS`,
/// thiscall, ret 4, the entry not checked): `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION` and `WORST_POSITION`.
pub(crate) unsafe fn store_club_progress(this: usize, club: usize, current: u8, best: u8, worst: u8) {
    let entry = CompStatsClub(exe::comp_stats_find_club_entry(League(this).comp_stats(), club));
    entry.set_best_position(best);
    entry.set_current_position(current);
    entry.set_worst_position(worst);
}

/// rule: in the Welsh League Cup groups (stages below 5) the group places become cup progress codes: places 1 and 2
/// give 1 and place 3 gives 9 for the current and best codes, and for the worst place 1 gives 5 and places 2 and 3 give
/// 13; other codes (0 and above 3) stay; from the knockout on the codes stay as they come.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes (`store_club_progress`).
/// Original: `WelLgeCup::set_club_progress` (0x927760, wel_lge_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn wel_lge_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 5 {
        covered!("cx03_9 welsh league cup group progress");
        let place = |code: u8| match code {
            1 | 2 => 1,
            3 => 9,
            _ => code,
        };
        current = place(current);
        best = place(best);
        worst = match worst {
            1 => 5,
            2 | 3 => 0xd,
            _ => worst,
        };
    }
    store_club_progress(this, club, current, best, worst);
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_wel_lge_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_WEL_LGE_CUP_BUILD_FATE_NEWS_TEXT);
    compare_group_cup_fate_news("wel_lge_cup_build_fate_news_text", 5, club_id, outcome, stage, news, text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| wel_lge_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_wel_prm_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_WEL_PRM_CUP_BUILD_FATE_NEWS_TEXT);
    compare_group_cup_fate_news("wel_prm_cup_build_fate_news_text", 1, club_id, outcome, stage, news, text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| wel_prm_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

pub(crate) unsafe extern "thiscall" fn compare_wel_lge_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_WEL_LGE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("wel_lge_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || wel_lge_cup_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx03_10: the Welsh Premier Cup progress and the knockout stages of the two Welsh league cups (wel_prm_cup.cpp, wel_lge_cup.cpp) ----------

/// rule: in the Welsh Premier Cup groups (stages below 1) the group places become cup progress codes: places 1 to 3
/// give 1 and anything else 9 for the current and best codes; for the worst, places 1 and 2 give 5, place 3 gives 9 and
/// anything else 13; from the knockout on the codes stay as they come.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes (`store_club_progress`).
/// Original: `WelPrmCup::set_club_progress` (0x9290b0, wel_prm_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn wel_prm_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 1 {
        covered!("cx03_10 welsh premier cup group progress");
        let place = |code: u8| if (1..=3).contains(&code) { 1 } else { 9 };
        current = place(current);
        best = place(best);
        worst = match worst {
            1 | 2 => 5,
            3 => 9,
            _ => 0xd,
        };
    }
    store_club_progress(this, club, current, best, worst);
}

/// rule: the Welsh League Cup knockout (stage 5) takes the six group winners and the two best runners-up (the
/// runners-up ranked in a table of their own, by points and the cup's tie-breaks), then draws the quarter-finals.
///
/// The club vector (`exe::crt_malloc`(0x20); out of memory, the box of line 0x27e): slot 0 the first row of the cup's
/// own table (`league::TABLE`), slots 1 to 5 the first row of the group stages 0 to 4 (`exe::league_get_table_row`).
/// The runners-up: a temporary League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100,
/// thiscall, ret 0x58: the cup, 6, 0, 0, the competition `+4`, 0, 0, the win and draw points `league::WIN_POINTS` and
/// `league::DRAW_POINTS`, 0, &`league::TIEBREAKS`, &`league::PROMOTED_COUNT`, the year (word), −2, 0, 0, 1, 0, 2, −1,
/// 0, 2) whose table row i receives the second row of group i (the cup's own table, then stages 0 to 4: the 0x3b
/// bytes copied) with its +9 and +5 dwords zeroed, sorted (`exe::league_sort_table`(ranking, 0)); slots 6 and 7 its
/// first two clubs. Then stage 5 as `create_knockout_stage` does it (the rounds by virtual `comp_vtable::CREATE_SCHEDULE`,
/// the Cup_Stage of 8 clubs, no seeds, in `cup::STAGES`[5], the vector and the round table freed), but the temporary
/// ranking is destroyed (virtual 0 with 1) before the stage is checked: without a stage, the box of line 0x2b2;
/// with one, the draw of its first round (`exe::cup_draw_round`(stage, 0)).
/// Original: `WelLgeCup::create_knockout_stage` (0x926d00, wel_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wel_lge_cup_create_knockout_stage(this: usize) {
    let this = League(this);
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(0xad56f4, 0x27e);
    }
    covered!("cx03_10 welsh league cup knockout");
    write_usize(teams, read_usize(this.table()));
    for g in 0..5usize {
        let stage = read_usize(this.stages() + g * 4);
        write_usize(teams + 4 * (g + 1), read_usize(exe::league_get_table_row(stage, 0))); // the winner of group g + 1
    }
    let p = exe::crt_operator_new(0xee);
    let ranking = League(if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, i32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
            core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        construct(p, this.addr(), 6, 0, 0, this.competition().addr(), 0, 0, this.win_points() as u32, this.draw_points() as u32, 0,
            this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, this.year() as u16 as u32, -2, 0, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    });
    for g in 0..6usize {
        let group = if g == 0 { this } else { League(read_usize(this.stages() + (g - 1) * 4)) };
        let row = ranking.table() + g * league_table_row::SIZE;
        core::ptr::copy_nonoverlapping((group.table() + league_table_row::SIZE) as *const u8, row as *mut u8, league_table_row::SIZE); // the runner-up of group g
        write_usize(row + 9, 0);
        write_usize(row + 5, 0);
    }
    exe::league_sort_table(ranking, 0); // the runners-up ranked
    write_usize(teams + 0x18, read_usize(ranking.table()));
    write_usize(teams + 0x1c, read_usize(ranking.table() + league_table_row::SIZE));
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), 5, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let knockout = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), 8, teams, rounds as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, 5, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(this.stages() + 5 * 4, knockout);
    exe::crt_free(teams);
    exe::crt_free(table);
    if !ranking.is_null() {
        let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(ranking.addr())));
        destroy(ranking.addr(), 1);
    }
    let knockout = read_usize(this.stages() + 5 * 4);
    if knockout == 0 {
        return show_error_at(0xad56f4, 0x2b2);
    }
    exe::cup_draw_round(knockout, 0);
}

/// rule: the Welsh Premier Cup knockout (stage 1) has eight clubs: the top two of the two groups (the cup's own table
/// and stage 0) and the four clubs that enter there (entrants 8 to 11), seeded alternately 2 and 1 [inference: the
/// group clubs in pot 2, the entering clubs in pot 1], then draws the quarter-finals.
///
/// The club vector (`exe::crt_malloc`(0x20); out of memory, the box of line 0x27c): the first row of the cup's own table,
/// entrant 8 (`ita_cup_fields::ENTRANT_CLUBS`), the first row of stage 0, entrant 9, the second row of stage 0, entrant
/// 10, the second row of the own table, entrant 11 (`exe::league_get_table_row`); then stage 1 (`create_knockout_stage`:
/// 8 clubs, the seeds 2, 1, 2, 1, 2, 1, 2, 1, the box of line 0x297).
/// Original: `WelPrmCup::create_knockout_stage` (0x928650, wel_prm_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wel_prm_cup_create_knockout_stage(this: usize) {
    let this = League(this);
    let seeds: [u8; 8] = [2, 1, 2, 1, 2, 1, 2, 1];
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(0xad572c, 0x27c);
    }
    covered!("cx03_10 welsh premier cup knockout");
    let entrant = |k: usize| read_usize(ItaCupFields(this.addr()).entrant_clubs() + k * 4);
    let first_group = read_usize(this.stages());
    write_usize(teams, read_usize(this.table()));
    write_usize(teams + 4, entrant(8));
    write_usize(teams + 8, read_usize(exe::league_get_table_row(first_group, 0)));
    write_usize(teams + 0xc, entrant(9));
    write_usize(teams + 0x10, read_usize(exe::league_get_table_row(first_group, 1)));
    write_usize(teams + 0x14, entrant(10));
    write_usize(teams + 0x18, read_usize(this.table() + league_table_row::SIZE)); // the cup's own runner-up
    write_usize(teams + 0x1c, entrant(11));
    create_knockout_stage(this, 8, teams, 1, seeds.as_ptr(), 0xad572c, 0x297);
}

pub(crate) unsafe extern "thiscall" fn compare_wel_prm_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_WEL_PRM_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("wel_prm_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || wel_prm_cup_set_club_progress(this, club, stage, current, best, worst));
}

/// Comparer for `wel_lge_cup_create_knockout_stage` (original only: it builds the stage and draws its first round;
/// `ita_cup_compare_knockout_stage` checks the stage in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_wel_lge_cup_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WEL_LGE_CUP_CREATE_KNOCKOUT_STAGE);
    ita_cup_compare_knockout_stage("wel_lge_cup_create_knockout_stage", League(this), 5, 0, || o(this));
}

/// Comparer for `wel_prm_cup_create_knockout_stage` (original only; the stage in slot 1).
pub(crate) unsafe extern "thiscall" fn compare_wel_prm_cup_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WEL_PRM_CUP_CREATE_KNOCKOUT_STAGE);
    ita_cup_compare_knockout_stage("wel_prm_cup_create_knockout_stage", League(this), 1, 0, || o(this));
}

// ---------- cx13_8: the Scottish Premier Division's staff records, fate news text and club progress (sco_prm.cpp) ----------

/// The staff record of a Scottish Premier Division club by its status (no side effects): only in the main stage
/// (stage 0xff), 5 the title, 1 the qualified record (into the championship group of the split), 3 relegation. The
/// routine always returns 0.
pub(crate) fn sco_prm_staff_record(status: u8, stage: u8) -> Option<GroupStageRecord> {
    if stage != 0xff {
        return None;
    }
    match status {
        5 => Some(GroupStageRecord::Champions),
        1 => Some(GroupStageRecord::Qualified), // cx13_8: into the championship group
        3 => Some(GroupStageRecord::Relegation),
        _ => None,
    }
}

/// Updates the staff records by a club's status in the Scottish Premier Division (`sco_prm_staff_record`), into the
/// game's staff records (`G_STAFF_RECORDS`) with the competition record: the title
/// (`exe::staff_records_add_league_champions_record`), the qualified record
/// (`exe::staff_records_add_qualified_for_round_record` with 0x44b, 0, 0x28) or relegation
/// (`exe::staff_records_add_relegation_record`). Returns 0; the last three arguments are not read.
/// Original: `ScoPrm::update_staff_records_for_status` (0x7f3010, sco_prm.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn sco_prm_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    let comp = League(this).competition().addr();
    let records = read_usize(G_STAFF_RECORDS);
    match sco_prm_staff_record(status as u8, stage as u8) {
        Some(GroupStageRecord::Champions) => exe::staff_records_add_league_champions_record(records, club, comp),
        Some(GroupStageRecord::Qualified) => {
            covered!("cx13_8 scottish championship group record");
            exe::staff_records_add_qualified_for_round_record(records, club, comp, 0x44b, 0, 0x28);
        }
        Some(GroupStageRecord::Relegation) => exe::staff_records_add_relegation_record(records, club, comp),
        None => {}
    }
    0
}

/// Comparer for `sco_prm_update_staff_records_for_status`: only the original runs (it adds records); its result must be 0.
pub(crate) unsafe extern "thiscall" fn compare_sco_prm_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_SCO_PRM_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    SCOREBOARD.record(r == 0, || format!("sco_prm_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={}", this, club, status as u8, stage as u8 as i8, r as i32));
    r
}

/// The fate news text of a Scottish Premier Division club: in the main stage (0xff) outcome 1 (into the championship
/// group of the split) gets `championship_group_text` (only the shared buffer); otherwise, in stages −1, 0 and 1, the
/// common text (Comp::build_fate_news_text `exe::comp_build_fate_news_text` with the stage and a7 = 0, the rest as
/// they came); other stages nothing.
/// Original: `ScoPrm::build_fate_news_text` (0x7f3080, sco_prm.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn sco_prm_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let s = stage as u8 as i8;
    if s == -1 && outcome as u8 == 1 {
        covered!("cx13_8 scottish championship group text");
        return championship_group_text(League(this), club_id, news); // cx13_8: the split text
    }
    if (-1..=1).contains(&s) {
        exe::comp_build_fate_news_text(this, club_id, outcome, s as i32, a4, a5 as usize, a6, 0, a8, news, text);
    }
}

/// Comparer for `sco_prm_build_fate_news_text`: on the split text side by side over the shared buffer
/// (`PRAISE_TEXT_BUFFER`, 0x200 bytes); through the common text only the original (it writes the Text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_sco_prm_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_SCO_PRM_BUILD_FATE_NEWS_TEXT);
    if !(stage as u8 == 0xff && outcome as u8 == 1) {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(PRAISE_TEXT_BUFFER, 0x200)], || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        || sco_prm_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text));
    SCOREBOARD.record(same, || format!("sco_prm_build_fate_news_text(club {}, news {}) original={:?} rust={:?}", club_id, news, mo, mr));
}

/// The progress codes of a Scottish Premier Division club, into its statistics entry (`exe::comp_stats_find_club_entry`,
/// not checked for null), in the order current, best, worst: in 1999 a best of 10 becomes 9; otherwise as they came.
/// The 1999 branch also tests the worst against 10 but writes it unchanged either way [inference: a mapping of the
/// worst that was meant and never written].
/// Original: `ScoPrm::set_club_progress` (0x7f31c0, sco_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn sco_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let l = League(this);
    let e = CompStatsClub(exe::comp_stats_find_club_entry(l.comp_stats(), club));
    covered!("cx13_8 scottish progress");
    let mut b = best as u8;
    if l.year() == 0x7cf && b == 0xa {
        b = 9;
    }
    e.set_current_position(current as u8); // cx13_8: the current code
    e.set_best_position(b);
    e.set_worst_position(worst as u8);
}

/// Comparer for `sco_prm_set_club_progress`: side by side on the three codes (`compare_club_stage_status`).
pub(crate) unsafe extern "thiscall" fn compare_sco_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_SCO_PRM_SET_CLUB_PROGRESS);
    compare_club_stage_status("sco_prm_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || sco_prm_set_club_progress(this, club, stage, current, best, worst))
}

// ---------- cx13_9: the Scottish First Division's staff records and fate news text, the Premier's split order (sco_first.cpp, sco_prm.cpp) ----------

/// The Scottish First Division and its 1999 play-off group with the Premier Division's play-off club.
pub(crate) const SCOTTISH_FIRST_PLAY_OFF: PlayOffDivision = PlayOffDivision {
    own_key: KEY_CLUB_COMP_SCOTTISH_FIRST_DIVISION,
    upper_key: KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION,
    upper_stage: None,
    winner: 0,
    qualified: (0xa0, 0, 0x28),
};

/// Updates the staff records by a club's status in the Scottish First Division and its play-off group
/// (`play_off_update_staff_records` with `SCOTTISH_FIRST_PLAY_OFF`: the season's play-off place with 0xa0, 0, 0x28; in
/// the play-off group, which only exists in 1999, status 0 is the winner and the Premier club is looked for in the
/// Premier's own table). The last three arguments are not read.
/// Original: `ScoFirst::update_staff_records_for_status` (0x7ef5d0, sco_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn sco_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    covered!("cx13_9 scottish first records");
    play_off_update_staff_records(this, club, status, stage, &SCOTTISH_FIRST_PLAY_OFF) // cx13_9: the Scottish First Division
}

/// Comparer for `sco_first_update_staff_records_for_status` (`compare_play_off_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_sco_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_SCO_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_play_off_staff_records("sco_first_update_staff_records_for_status", this, club, status, stage, &SCOTTISH_FIRST_PLAY_OFF, || o(this, club, status, stage, a4, a5, a6))
}

/// The play-off group text with the competition: `format` with the club's short gender byte twice, the competition's
/// gender byte twice, the club's short name and the competition's name, set in `text` with the club's (0x7d5) and the
/// competition's (0x7d0) links.
pub(crate) unsafe fn play_off_group_text(this: League, club_id: u32, format: usize, text: usize) {
    let club = club_at(club_id as isize);
    let comp = this.competition().addr();
    let g = club.short_gender_name() as i8 as i32;
    let cg = read_u8(comp + competition::GENDER_NAME) as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, cg, cg, club.addr() + club::SHORT_NAME, comp + competition::NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club.addr());
    exe::text_add_link(text, (comp + competition::NAME) as *const u8, 0x7d0, comp);
}

/// The fate news text of a Scottish First Division club. Outside the play-off group (stage other than 0) the common
/// text (Comp::build_fate_news_text `exe::comp_build_fate_news_text`, every argument as it came). In the play-off group
/// (1999 only): outcome 0 (in the top two), with a news item 0xa7aea4 "{club} have finished in the top two places of
/// the {competition} playoff group" (`play_off_group_text`), without one 0x987594 "{club} avoid relegation" for a
/// Premier club (`a7` is [`KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION`]) and 0x989c18 "{club} win promotion" for the
/// others; any other outcome, with a news item 0xa7ae20 "{club} have finished bottom of the {competition} playoff
/// group", without one 0x989d78 "{club} relegated" for a Premier club and 0x989d40 "{club} miss out on promotion" for
/// the others (`play_off_club_text`).
/// Original: `ScoFirst::build_fate_news_text` (0x7ef7c0, sco_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn sco_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    if stage as u8 != 0 {
        covered!("cx13_9 scottish first common text");
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, a7, a8, news, text); // cx13_9: the common text
    }
    let premier = a7 == read_u32(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION);
    let top_two = outcome as u8 == 0;
    if news != 0 {
        return play_off_group_text(League(this), club_id, if top_two { 0xa7aea4 } else { 0xa7ae20 }, text);
    }
    let format = match (top_two, premier) {
        (true, true) => 0x987594,  // "avoid relegation"
        (true, false) => 0x989c18, // "win promotion"
        (false, true) => 0x989d78, // "relegated"
        (false, false) => 0x989d40, // "miss out on promotion"
    };
    play_off_club_text(club_id, format, text);
}

/// Comparer for `sco_first_build_fate_news_text`: in the play-off group side by side with `compare_text_writer`; the
/// common text only the original (it writes the Text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_sco_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_SCO_FIRST_BUILD_FATE_NEWS_TEXT);
    if stage as u8 != 0 || text == 0 {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| sco_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
        || format!("sco_first_build_fate_news_text(club {}, outcome {}, news {})", club_id, outcome as u8, news));
}

/// The order of the Scottish Premier Division table after the split: a row whose club was in the bottom six at the
/// split (its position after round 33, the byte 0x20 of its position history `league_table_row::POSITION_HISTORY`,
/// signed, 6 or more) ranks 2, the others 1, and the order is the difference: each half stays apart.
/// Original: `sco_prm_compare_split_half` (0x7f3220, sco_prm.cpp, cdecl).
pub(crate) unsafe extern "C" fn sco_prm_compare_split_half(a: *const usize, b: *const usize) -> i32 {
    covered!("cx13_9 scottish split order");
    let half = |row: *const usize| if read_u8(read_usize(row as usize + league_table_row::POSITION_HISTORY) + 0x20) as i8 >= 6 { 2 } else { 1 }; // cx13_9: the split's bottom six
    half(a) - half(b)
}

compare_order!(compare_sco_prm_compare_split_half, sco_prm_compare_split_half, IDX_SCO_PRM_COMPARE_SPLIT_HALF);

// ---------- rx13_12: the League of Wales table (wel_first.cpp) ----------

/// rule: the League of Wales table has 18 clubs, the clubs of the Welsh league division in database order; a prize
/// fund of 10,000 shared by position; without 18 clubs the table is refused
///
/// `fill_british_division_table` with 18 clubs, the box of `wel_first.cpp` at line 0x194 (no table),
/// `KEY_CLUB_COMP_WELSH_PREMIER_DIVISION`, the prize fund `League::calc_prize_fund(10000)` (`league::PRIZE_MODE` 1)
/// and no TV money. Returns 1 when full, else 0.
/// Original: `WelFirst::create_table` (0x925b30, wel_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wel_first_create_table(this: usize) -> u32 {
    fill_british_division_table(League(this), 0x12, LEAGUE_OF_WALES.file, 0x194, KEY_CLUB_COMP_WELSH_PREMIER_DIVISION, Some(10000), None, 0, "rx13_12 league of wales table") // rx13_12: 18 clubs
}

/// Comparer for `wel_first_create_table` (`compare_british_division_table`: only the original, against the plan).
pub(crate) unsafe extern "thiscall" fn compare_wel_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WEL_FIRST_CREATE_TABLE);
    compare_british_division_table("wel_first_create_table", League(this), 0x12, KEY_CLUB_COMP_WELSH_PREMIER_DIVISION, Some(10000), || o(this))
}
