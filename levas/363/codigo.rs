// ---------- sx18_20: the Greek ruling body (constructor and card rules) and the Croatian body's constructor (ruling_body/rb_greece.cpp, rb_croatia.cpp) ----------

/// The Greek ruling body: vtable 0x96ebf4, record slot 0, rule set 0x20, ban scale 10, Greece in Europe, league rule
/// 0x20, no cup rule, the European rule 1.
pub(crate) const GREECE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ebf4, record_slot: 0, rule_set: 0x20, scale: 0xa,
    nation: Some(KEY_NATION_GREECE), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x20, cup_rule: 0xff, continental_rule: 1 };

/// The Croatian ruling body: vtable 0x96ead4, record slot 0, rule set 0x21, ban scale 10, Croatia in Europe, league
/// rule 0x21, no cup rule, the European rule 1.
pub(crate) const CROATIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ead4, record_slot: 0, rule_set: 0x21, scale: 0xa,
    nation: Some(KEY_NATION_CROATIA), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x21, cup_rule: 0xff, continental_rule: 1 };

/// Builds the Greek ruling body (`ruling_body_class_construct` with `GREECE_RULING_BODY`). Returns this.
/// Original: `RbGreece::RbGreece` (0x7de960, rb_greece.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_greece_construct(this: usize, file: usize) -> usize {
    covered!("sx18_20 greek body built");
    ruling_body_class_construct(this, file, &GREECE_RULING_BODY)
}

/// The Greek card rules' verdict. Each of the match's bookings adds one to the entry's count; at every third the ban
/// becomes count / 3 matches (3 → 1, 6 → 2, ...), and from then on each booking sets reason 1 with the count as
/// amount. A red card (exactly one) queues a points ban (`pending_points_ban`) from the first weekday 3 after today and
/// bans for one more match (reason 2, amount 1). The ban starts today, under the Greek rule set alone.
pub(crate) unsafe fn greece_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [GREECE_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    for _ in 0..row.yellow_cards() {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 == 0 {
            covered!("sx18_20 greek booking ban");
            matches = count / 3; // sx18_20: the Greek ban grows with the bookings
        }
        if matches != 0 {
            reason = 1;
            amount = count as i8 as i16;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_20 greek red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        matches = matches.wrapping_add(1);
        reason = 2;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Greek rules (`greece_card_verdict`).
/// Original: `RbGreece::process_match_cards` (0x7de9b0, rb_greece.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_greece_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| greece_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// Builds the Croatian ruling body (`ruling_body_class_construct` with `CROATIA_RULING_BODY`). Returns this.
/// Original: `RbCroatia::RbCroatia` (0x7dc700, rb_croatia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_croatia_construct(this: usize, file: usize) -> usize {
    covered!("sx18_20 croatian body built");
    ruling_body_class_construct(this, file, &CROATIA_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_greece_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_GREECE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &GREECE_RULING_BODY, "rb_greece_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_greece_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_GREECE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| greece_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_greece_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_croatia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_CROATIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &CROATIA_RULING_BODY, "rb_croatia_construct")
}

// ---------- sx18_21: the Croatian card rules (ruling_body/rb_croatia.cpp) ----------

/// The Croatian card rules' verdict. Each of the match's bookings adds one to the entry's count and every third bans
/// for one more match; once there is a ban, each booking sets reason 1 with the count as amount. A red card (exactly
/// one) queues a points ban (`pending_points_ban`) from the first weekday 3 after today and bans for one more match
/// (reason 2, amount 1). The ban starts today, under the Croatian rule set alone.
pub(crate) unsafe fn croatia_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [CROATIA_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    for _ in 0..row.yellow_cards() {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 == 0 { // sx18_21: every third Croatian booking
            covered!("sx18_21 croatian booking ban");
            matches += 1;
        }
        if matches != 0 {
            reason = 1;
            amount = count as i8 as i16;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_21 croatian red card");
        reason = 2;
        pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        matches += 1;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Croatian rules (`croatia_card_verdict`).
/// Original: `RbCroatia::process_match_cards` (0x7dc750, rb_croatia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_croatia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| croatia_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_croatia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_CROATIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| croatia_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_croatia_process_match_cards");
}

// ---------- sx19_8: the Polish ruling body (constructor and card rules) and the Russian body's constructor (ruling_body/rb_poland.cpp, rb_russia.cpp) ----------

/// The Polish ruling body: vtable 0x96ed94, record slot 0, rule set 0x1f, ban scale 10, Poland in Europe, league rule
/// 0x1f, no cup rule, the European rule 1.
pub(crate) const POLAND_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed94, record_slot: 0, rule_set: 0x1f, scale: 0xa,
    nation: Some(KEY_NATION_POLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x1f, cup_rule: 0xff, continental_rule: 1 };

/// The Russian ruling body: vtable 0x96edd4, record slot 0, rule set 0x27, ban scale 8, Russia in Europe, league rule
/// 0x27, no cup rule, the European rule 1.
pub(crate) const RUSSIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96edd4, record_slot: 0, rule_set: 0x27, scale: 8,
    nation: Some(KEY_NATION_RUSSIA), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x27, cup_rule: 0xff, continental_rule: 1 };

/// Builds the Polish ruling body (`ruling_body_class_construct` with `POLAND_RULING_BODY`). Returns this.
/// Original: `RbPoland::RbPoland` (0x7e1610, rb_poland.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_poland_construct(this: usize, file: usize) -> usize {
    covered!("sx19_8 polish body built");
    ruling_body_class_construct(this, file, &POLAND_RULING_BODY)
}

/// Builds the Russian ruling body (`ruling_body_class_construct` with `RUSSIA_RULING_BODY`). Returns this.
/// Original: `RbRussia::RbRussia` (0x7e1e00, rb_russia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_russia_construct(this: usize, file: usize) -> usize {
    covered!("sx19_8 russian body built");
    ruling_body_class_construct(this, file, &RUSSIA_RULING_BODY)
}

/// The Polish card rules' verdict. Each of the match's bookings adds one to the entry's count: the 4th and the 7th ban
/// for one match each, and from the 10th every even count for two; once there is a ban, each later booking of the match
/// sets reason 1 and the count as the amount. Exactly one red card then queues a points ban (`pending_points_ban`, from
/// the first weekday 3 after today) and adds one match (reason 2, amount 1). The ban starts today, under the Polish
/// rule set.
pub(crate) unsafe fn poland_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = own_rules(&POLAND_RULING_BODY);
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, -1i16, Vec::new());
    for _ in 0..row.yellow_cards() as i8 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count == 4 || count == 7 { // sx19_8: the Polish booking bans
            matches = matches.wrapping_add(1);
        } else if count >= 0xa && count % 2 == 0 {
            matches = matches.wrapping_add(2);
        }
        if matches != 0 {
            covered!("sx19_8 polish booking ban");
            reason = 1;
            amount = count as i8 as i16;
        }
    }
    if row.red_card() == 1 {
        covered!("sx19_8 polish red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        reason = 2;
        matches = matches.wrapping_add(1);
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Polish rules (`poland_card_verdict`): nothing without a booking or a
/// red card; the pending ban goes to the body's list and the ban, when there is one, starts today and goes to the
/// discipline with its news.
/// Original: `RbPoland::process_match_cards` (0x7e1660, rb_poland.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_poland_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| poland_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_poland_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_POLAND_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &POLAND_RULING_BODY, "rb_poland_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_poland_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_POLAND_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| poland_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_poland_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_RUSSIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &RUSSIA_RULING_BODY, "rb_russia_construct")
}

// ---------- sx19_9: the Russian body's card rules and the Turkish league ruling body (constructor and card rules) (ruling_body/rb_russia.cpp, rb_turkey_league.cpp) ----------

/// The Russian card rules' verdict. All the match's bookings add to the entry's count, which drops by four when it
/// reaches four: the cycle of four bookings never bans. Exactly one red card queues a points ban
/// (`pending_points_ban`, from the first weekday 3 after today) and bans for one match (reason 2, amount 1), from
/// today, under the Russian rule set.
pub(crate) unsafe fn russia_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = own_rules(&RUSSIA_RULING_BODY);
    let mut count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(row.yellow_cards());
    if count >= 4 { // sx19_9: the Russian cycle of four bookings
        covered!("sx19_9 russian booking cycle");
        count -= 4;
    }
    write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
    if row.red_card() != 1 {
        return CardVerdict { pending: Vec::new(), ban: None };
    }
    covered!("sx19_9 russian red card");
    let pending = pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)).into_iter().collect();
    let ban = ImmediateBan { matches: 1, reason: 2, amount: 1, rules, start: ban_start_today() };
    CardVerdict { pending, ban: Some(ban) }
}

/// Applies a player's cards of one match under the Russian rules (`russia_card_verdict`): nothing without a booking or
/// a red card.
/// Original: `RbRussia::process_match_cards` (0x7e1e50, rb_russia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_russia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| russia_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// The Turkish league ruling body: vtable 0x96eef4, record slot 0, rule set 0x25, ban scale 7, Turkey in Europe, league
/// rule 0x25, cup rule 0x26, the European rule 1.
pub(crate) const TURKEY_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eef4, record_slot: 0, rule_set: 0x25, scale: 7,
    nation: Some(KEY_NATION_TURKEY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x25, cup_rule: 0x26, continental_rule: 1 };

/// Builds the Turkish league ruling body (`ruling_body_class_construct` with `TURKEY_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbTurkeyLeague::RbTurkeyLeague` (0x7e3d60, rb_turkey_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_9 turkish league body built");
    ruling_body_class_construct(this, file, &TURKEY_LEAGUE_RULING_BODY)
}

/// The Turkish league card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and
/// bans for one match; every fourth booking (one per match) bans for one more (amount 4); under the league rule set.
pub(crate) unsafe fn turkey_league_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_9 turkish league cards");
    stepped_card_verdict(this, row, fixture, entry, &TURKEY_LEAGUE_RULING_BODY, 4) // sx19_9: every fourth Turkish league booking
}

/// Applies a player's cards of one match under the Turkish league rules (`turkey_league_card_verdict`).
/// Original: `RbTurkeyLeague::process_match_cards` (0x7e3db0, rb_turkey_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| turkey_league_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_RUSSIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| russia_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_russia_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_TURKEY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &TURKEY_LEAGUE_RULING_BODY, "rb_turkey_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_TURKEY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| turkey_league_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_turkey_league_process_match_cards");
}

// ---------- sx19_10: the Turkish cup ruling body (constructor and card rules) (ruling_body/rb_turkey_cup.cpp) ----------

/// The Turkish cup ruling body: vtable 0x96eed4, record slot 1, rule set 0x26, ban scale 10, Turkey in Europe, league
/// rule 0x25, cup rule 0x26, the European rule 1.
pub(crate) const TURKEY_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eed4, record_slot: 1, rule_set: 0x26, scale: 0xa,
    nation: Some(KEY_NATION_TURKEY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x25, cup_rule: 0x26, continental_rule: 1 };

/// Builds the Turkish cup ruling body (`ruling_body_class_construct` with `TURKEY_CUP_RULING_BODY`). Returns this.
/// Original: `RbTurkeyCup::RbTurkeyCup` (0x7e3a10, rb_turkey_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_turkey_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx19_10 turkish cup body built");
    ruling_body_class_construct(this, file, &TURKEY_CUP_RULING_BODY)
}

/// The Turkish cup card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans
/// for one match; every fourth booking (one per match) bans for one more (amount 4); under the cup rule set.
pub(crate) unsafe fn turkey_cup_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_10 turkish cup cards");
    stepped_card_verdict(this, row, fixture, entry, &TURKEY_CUP_RULING_BODY, 4) // sx19_10: every fourth Turkish cup booking
}

/// Applies a player's cards of one match under the Turkish cup rules (`turkey_cup_card_verdict`).
/// Original: `RbTurkeyCup::process_match_cards` (0x7e3a60, rb_turkey_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_turkey_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| turkey_cup_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_TURKEY_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &TURKEY_CUP_RULING_BODY, "rb_turkey_cup_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_TURKEY_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| turkey_cup_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_turkey_cup_process_match_cards");
}

// ---------- cx03_6: the round set-up of the Polish Cup and League Cup, and the Polish League Cup round table (pol_cup.cpp, pol_lge_cup.cpp) ----------

/// The rounds of the Polish Cup and the Turkish Cup (the same virtual `comp_vtable::SET_UP_RULES`): a prize fund of
/// 600,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `PolCup::set_up_rounds` (0x7c8a50, pol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx03_6 cup rounds with a 600,000 prize fund");
    set_up_prize_rounds(Cup(this), 600_000)
}

/// The rounds of the Polish League Cup: a prize fund of 400,000 and the round table (`set_up_prize_rounds`), then 7
/// substitutes named and 3 substitutions allowed. Returns 1.
/// Original: `PolLgeCup::set_up_rounds` (0x7cb190, pol_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_lge_cup_set_up_rounds(this: usize) -> i32 {
    let cup = Cup(this);
    let r = set_up_prize_rounds(cup, 400_000);
    covered!("cx03_6 polish league cup rounds");
    cup.set_substitutes_named(7);
    cup.set_substitutions_allowed(3);
    r
}

/// The Polish League Cup of 2001: an opening round of 4 clubs, then the six rounds of the other years shifted by one.
pub(crate) const POLISH_LEAGUE_CUP_2001_ROUNDS: [FraSuperCupRound; 7] = [
    cql12r((5, 6, 0, 2), (0xc, 6, 0, 2, 2, 0), 0xa, (0, 0, 1), 4, (4, 2, 4, 0), (0, 2, 3), (0, 0xfa0, 0x7d0)),
    cql12r((0x10, 6, 0, 6), (0x13, 6, 0, 2, 2, 0), 0x14, (0, 0, 1), 4, (0x12, 9, 0x10, 4), (0, 2, 3), (0, 0x1770, 0xbb8)),
    cql12r((0x17, 6, 0, 6), (0x1a, 6, 0, 2, 2, 0), 0x1e, (0, 0, 1), 4, (0x12, 9, 9, 0x14), (0, 2, 7), (0, 0x2710, 0x1388)),
    cql12r((6, 7, 0, 6), (0x1e, 7, 0, 2, 2, 0), 0x28, (0, 0, 1), 4, (0x10, 8, 7, 0x1d), (0, 2, 7), (0, 0xafc8, 0x61a8)),
    cql12r((0xa, 8, 0, 6), (0x15, 1, 1, 2, 2, 0), 0x78, (0, 0, 1), 6, (8, 4, 0, 0), (0, 2, 7), (0, 0xd6d8, 0x7530)),
    cql12r((4, 2, 1, 6), (0x15, 2, 1, 2, 2, 0), 0x82, (0, 0, 1), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xfde8, 0x88b8)),
    cql12r((5, 3, 1, 3), (9, 4, 1, 2, 2, 0), 0x96, (0, 0, 1), 6, (2, 1, 0, 0), (0, 2, 8), (0, 0x1d4c0, 0xea60)),
];

/// The Polish League Cup of the other years: six two-legged rounds from June to April.
pub(crate) const POLISH_LEAGUE_CUP_ROUNDS: [FraSuperCupRound; 6] = [
    cql12r((0x10, 6, 0, 6), (0x13, 6, 0, 2, 2, 0), 0xa, (0, 0, 1), 4, (0x12, 9, 0x12, 0), (0, 2, 3), (0, 0x1770, 0xbb8)),
    cql12r((0x17, 6, 0, 6), (0x1a, 6, 0, 2, 2, 0), 0x14, (0, 0, 1), 4, (0x12, 9, 9, 0x12), (0, 2, 7), (0, 0x2710, 0x1388)),
    cql12r((6, 7, 0, 6), (0x1e, 7, 0, 2, 2, 0), 0x1e, (0, 0, 1), 4, (0x10, 8, 7, 0x1b), (0, 2, 7), (0, 0xafc8, 0x61a8)),
    cql12r((0xa, 8, 0, 6), (0x15, 1, 1, 2, 2, 0), 0x78, (0, 0, 1), 6, (8, 4, 0, 0), (0, 2, 7), (0, 0xd6d8, 0x7530)),
    cql12r((4, 2, 1, 6), (0x15, 2, 1, 2, 2, 0), 0x82, (0, 0, 1), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xfde8, 0x88b8)),
    cql12r((5, 3, 1, 3), (9, 4, 1, 2, 2, 0), 0x96, (0, 0, 1), 6, (2, 1, 0, 0), (0, 2, 8), (0, 0x1d4c0, 0xea60)),
];

/// rule: the Polish League Cup has six two-legged rounds, all played on weekday 2: two rounds of 18 clubs in July (19/7
/// with all 18, 26/7 with 9 new ones), the round of 16 on 30/8 (7 new ones), the quarter-finals on 21/2, the
/// semi-finals on 21/3 and the final on 9/5 of the next year; in 2001 an opening round of 4 clubs on 12/7 comes first
/// and the first round has 16 new clubs; prizes from 4,000/2,000 per tie in the opening round to 120,000/60,000 in the
/// final; category 4 up to the round of 16, 6 after.
///
/// Outside stage −1 (the byte), 0; at −1 (`fra_super_create_single_stage_round_table`): `out` (if requested) = 0, the
/// rounds = 6, or 7 when the cup year (`cup::YEAR`) is 2001, the extra = 0, the table (`exe::crt_malloc` of 0x68 per
/// round; out of memory, the box of line 0x9c of pol_lge_cup.cpp and 0) with the rounds of
/// `POLISH_LEAGUE_CUP_2001_ROUNDS` or `POLISH_LEAGUE_CUP_ROUNDS`; then the first match day of the 26/7 round (index
/// rounds − 5: `exe::cup_set_round_match_day`(table, round, slot 0, any weekday, time and code, venue 0), cdecl). The
/// original writes each round's fields after its dates and patches the code and the new-club counts of the earlier
/// round while building the next one: the same bytes in the end.
/// Original: `PolLgeCup::create_round_table` (0x7ca7a0, pol_lge_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pol_lge_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let cup = Cup(this);
    let table: &[FraSuperCupRound] = if cup.year() == 2001 { &POLISH_LEAGUE_CUP_2001_ROUNDS } else { &POLISH_LEAGUE_CUP_ROUNDS };
    let t = fra_super_create_single_stage_round_table(cup, stage, rounds, extra, out, table, 0xa785d4, 0x9c, "cx03_6 polish league cup round table", |_| {});
    if t != 0 {
        exe::cup_set_round_match_day(t, table.len() as i32 - 5, 0, -1, -1, -1, 0); // cx03_6: the round of 16's match day
    }
    t
}

pub(crate) unsafe extern "thiscall" fn compare_pol_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_POL_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("pol_cup_set_up_rounds", Cup(this), || o(this), || pol_cup_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_pol_lge_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_POL_LGE_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("pol_lge_cup_set_up_rounds", Cup(this), || o(this), || pol_lge_cup_set_up_rounds(this))
}

/// Comparer for `pol_lge_cup_create_round_table` (side by side, the written rounds compared).
pub(crate) unsafe extern "thiscall" fn compare_pol_lge_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POL_LGE_CUP_CREATE_ROUND_TABLE);
    compare_cup_round_table("pol_lge_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, s| pol_lge_cup_create_round_table(this, stage, r, e, s))
}

// ---------- cx13_5: the Polish First Division's predicted positions, final stage order and promotion chain (pol_first.cpp) ----------

/// The predicted positions of the Polish First Division: without statistics, the pol_first.cpp box of line 0x346 and
/// nothing else; otherwise the list of its 16 clubs (+0xee) is sorted by strength (qsort `exe::crt_qsort` with 0x4b07d0,
/// cdecl) and each club's place in it (0 to 15) goes to its statistics entry (Comp_Stats::set_club_final_position
/// `exe::comp_stats_set_club_final_position`).
/// Original: `PolFirst::set_predicted_positions` (0x7ca1e0, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        show_error_at(0xa78598, 0x346); // pol_first.cpp
        return;
    }
    covered!("cx13_5 polish predicted positions");
    exe::crt_qsort(read_usize(this + 0xee), 0x10, 4, 0x4b07d0); // the 16 clubs by strength
    for k in 0..0x10u32 {
        let club = read_usize(read_usize(this + 0xee) + 4 * k as usize);
        exe::comp_stats_set_club_final_position(l.comp_stats(), club, k); // cx13_5: the predicted place
    }
}

/// Comparer for `pol_first_set_predicted_positions`: side by side over the list of the 16 clubs and each one's
/// predicted place in its statistics entry (only the original without statistics, a list or an entry).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_SET_PREDICTED_POSITIONS);
    let (stats, list) = (League(this).comp_stats(), read_usize(this + 0xee));
    if stats == 0 || list == 0 {
        return o(this);
    }
    let mut regions = vec![(list, 0x40)];
    for k in 0..0x10 {
        let e = exe::comp_stats_find_club_entry(stats, read_usize(list + 4 * k));
        if e == 0 {
            return o(this);
        }
        regions.push((e + comp_stats_club::FINAL_POSITION, 1));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(this), || pol_first_set_predicted_positions(this));
    SCOREBOARD.record(same, || format!("pol_first_set_predicted_positions({:#x}) original={:x?} rust={:x?}", this, mo, mr));
}

/// The order of the Polish final stage table: a row whose club is in the championship group comes before one in the
/// relegation group. The final stage marks each club's group in its reserve division (`club::RESERVE_DIVISION`): the
/// championship group with the club competition of [`KEY_CLUB_COMP_IRISH_GROUP_A`] (the key's name comes from its other
/// user; here it only marks the group), the relegation group with the next key. A row ranks 1 with that mark and 2
/// without, and the order is the difference.
/// Original: `pol_first_compare_championship_group_first` (0x7ca450, pol_first.cpp, cdecl).
pub(crate) unsafe extern "C" fn pol_first_compare_championship_group_first(a: *const usize, b: *const usize) -> i32 {
    covered!("cx13_5 polish final order");
    let mark = read_usize(KEY_CLUB_COMP_IRISH_GROUP_A);
    let rank = |row: *const usize| if read_usize(Club(read_usize(row as usize)).reserve_division().addr()) == mark { 1 } else { 2 };
    rank(a) - rank(b) // cx13_5: the championship group first
}

compare_order!(compare_pol_first_compare_championship_group_first, pol_first_compare_championship_group_first, IDX_POL_FIRST_COMPARE_CHAMPIONSHIP_GROUP_FIRST);

/// The Polish promotion and relegation chain: the final positions (virtual `league_vtable::RECORD_FINAL_POSITIONS`) of
/// the final stage (`league::STAGES`[1], where the championship and relegation groups play as one table) and of the
/// Second Division object ([`KEY_CLUB_COMP_POLISH_SECOND_DIVISION`], not checked for null), then
/// League::promote_and_relegate (`exe::league_promote_and_relegate`(this, final stage, second, 1, 1, −1, −1)), whose
/// result it returns. The argument is not read.
/// Original: `PolFirst::process_promotion_relegation_chain` (0x7ca490, pol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn pol_first_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    covered!("cx13_5 polish chain");
    bra_nat_first_call_virtual_no_args(read_usize(League(this).stages() + 4), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION), league_vtable::RECORD_FINAL_POSITIONS);
    let final_stage = read_usize(League(this).stages() + 4);
    exe::league_promote_and_relegate(this, final_stage, comp_by_global(KEY_CLUB_COMP_POLISH_SECOND_DIVISION), 1, 1, -1, -1) // cx13_5: the final stage and the Second
}

/// Comparer for `pol_first_process_promotion_relegation_chain`: only the original (it moves clubs between divisions).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_POL_FIRST_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

// ---------- cx13_7: the Polish Second Division's next stage and promotion play-off (pol_second.cpp) ----------

/// The next stage of the Polish Second Division: past the last stage, the pol_second.cpp box of line 0x234 and nothing
/// else. Otherwise it waits for the First Division ([`KEY_CLUB_COMP_POLISH_FIRST_DIVISION`]): while that one is not
/// complete (virtual `comp_vtable::CHECK_COMPLETE` with 0, 1) nothing happens; once it is, the First Division's final
/// stage (`league::STAGES`[1]) updates its positions and statuses (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`), the current stage goes up by one and, on reaching 0, the promotion
/// play-off is built (`pol_second_create_play_off_stage`, through its address).
/// Original: `PolSecond::advance_stage` (0x7cc1c0, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_advance_stage(this: usize) {
    let l = League(this);
    if l.current_stage() as i32 >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0xa7860c, 0x234); // pol_second.cpp
    }
    let first = comp_by_global(KEY_CLUB_COMP_POLISH_FIRST_DIVISION);
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(first) + comp_vtable::CHECK_COMPLETE));
    if complete(first, 0, 1) == 0 {
        return;
    }
    covered!("cx13_7 polish second next stage");
    bra_nat_first_call_virtual_no_args(read_usize(League(first).stages() + 4), league_vtable::UPDATE_POSITIONS_AND_STATUS);
    let stage = (l.current_stage() as i32).wrapping_add(1);
    l.set_current_stage(stage as usize);
    if stage == 0 {
        call_on_league(0x7cc290, l); // cx13_7: the promotion play-off
    }
}

/// Comparer for `pol_second_advance_stage`: only the original (it updates the First Division's final stage and may
/// build the play-off); the current stage stays (at the last stage, or with the First Division still playing) or goes
/// up by one.
pub(crate) unsafe extern "thiscall" fn compare_pol_second_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    let last = before >= (l.stage_count() as i32).wrapping_sub(1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_SECOND_ADVANCE_STAGE)(this);
    let after = l.current_stage() as i32;
    SCOREBOARD.record(after == before || (!last && after == before + 1), || format!("pol_second_advance_stage({:#x}) before={} after={}", this, before, after));
}

/// The four clubs of the Polish promotion play-off, in the list's order: the Second Division rows with status 1 go to
/// slots 0 and 2, the First Division final stage rows with status 2 to slots 1 and 3 (the first found in each to the
/// lower slot, any later one to the upper slot, the last found winning it). Ties 0 × 1 and 2 × 3.
pub(crate) unsafe fn polish_play_off_clubs(this: League) -> [usize; 4] {
    let mut v = [0usize; 4];
    for k in 0..(this.club_count() as i16).max(0) as usize {
        let row = this.table() + k * league_table_row::SIZE;
        if read_u8(row + league_table_row::STATUS) == 1 {
            let slot = if v[0] == 0 { 0 } else { 2 }; // cx13_7: the Second Division's play-off places
            v[slot] = read_usize(row);
        }
    }
    let final_stage = League(read_usize(League(comp_by_global(KEY_CLUB_COMP_POLISH_FIRST_DIVISION)).stages() + 4));
    for k in 0..(final_stage.club_count() as i16).max(0) as i32 {
        if read_u8(exe::league_get_table_row(final_stage, k) + league_table_row::STATUS) == 2 {
            let slot = if v[1] == 0 { 1 } else { 3 };
            v[slot] = read_usize(exe::league_get_table_row(final_stage, k));
        }
    }
    v
}

/// The Polish promotion play-off: the list of its four clubs (calloc `exe::crt_calloc`(4, 4); out of memory, the box of
/// line 0x260 and nothing else) filled by `polish_play_off_clubs`; the round table of stage 0 (virtual
/// `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra, null)); the stage (operator new `exe::crt_operator_new` of 0xb2;
/// Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`(this, 4, the list, the rounds, the competition record, the round table,
/// the year, 0, 1, the extra, 0x14, 0, 0, 0, 0)) into the first stage slot; the list and the round table freed. Without
/// a stage, the box of line 0x28b; otherwise the round is set up (Cup::set_up_round `exe::cup_set_up_round` with 0).
/// The original pushes the rounds, the extra and the year as dwords whose high halves are not set (the schedule writes
/// words); the copy passes them zero-extended (the constructor reads words).
/// Original: `PolSecond::create_play_off_stage` (0x7cc290, pol_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_second_create_play_off_stage(this: usize) {
    let l = League(this);
    let list = exe::crt_calloc(4, 4);
    if list == 0 {
        return show_error_at(0xa7860c, 0x260);
    }
    covered!("cx13_7 polish play-off");
    for (k, club) in polish_play_off_clubs(l).iter().enumerate() {
        if *club != 0 {
            write_usize(list + 4 * k, *club);
        }
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 0, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 4, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 0, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages(), stage);
    exe::crt_free(list);
    exe::crt_free(table);
    let stage = read_usize(l.stages());
    if stage == 0 {
        return show_error_at(0xa7860c, 0x28b);
    }
    exe::cup_set_up_round(stage, 0);
}

/// Comparer for `pol_second_create_play_off_stage`: only the original (it allocates the stage and draws the round);
/// the stage in the first slot with 4 clubs, the competition record and the planned clubs (as a set: the draw may
/// reorder the ties).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_create_play_off_stage(this: usize) {
    let l = League(this);
    let plan = polish_play_off_clubs(l);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_SECOND_CREATE_PLAY_OFF_STAGE)(this);
    let stage = Cup(read_usize(l.stages()));
    if stage.is_null() {
        SCOREBOARD.record(false, || format!("pol_second_create_play_off_stage({:#x}) without stage", this));
        return;
    }
    let mut found = [0usize; 4];
    for (k, a) in found.iter_mut().enumerate() {
        *a = read_usize(stage.team_table() + 6 * k);
    }
    let (mut x, mut y) = (plan, found);
    x.sort_unstable();
    y.sort_unstable();
    let same = x == y && stage.team_count() == 4 && read_usize(stage.addr() + 4) == l.competition().addr();
    SCOREBOARD.record(same, || format!("pol_second_create_play_off_stage({:#x}) plan={:x?} stage={:#x} list={:x?} count={}", this, plan, stage.addr(), found, stage.team_count()));
}

// ---------- cx13_11: the Russian Premier League's title play-off (rus_prm.cpp) ----------

/// Whether the top two rows of a league table are level on points (`league_table_row::POINTS`, words).
pub(crate) unsafe fn top_two_level(l: League) -> bool {
    read_i16(l.table() + league_table_row::POINTS) == read_i16(l.table() + league_table_row::SIZE + league_table_row::POINTS)
}

/// The next stage of the Russian Premier League: past the last stage, the rus_prm.cpp box of line 0x1ec; otherwise the
/// current stage goes up by one and, on reaching 0, the title play-off is built (`advance_league_stage` with
/// RusPrm::create_title_playoff_stage, through its address).
/// Original: `RusPrm::advance_stage` (0x7eba00, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_advance_stage(this: usize) {
    advance_league_stage(League(this), 0xa7acc8, 0x1ec, 0x7eba90, "cx13_11 russian title play-off stage") // cx13_11: the title play-off
}

/// Comparer for `rus_prm_advance_stage` (`compare_stage_advance`: side by side on the current stage, only the
/// original at the last stage or when the play-off is built).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUS_PRM_ADVANCE_STAGE);
    compare_stage_advance("rus_prm_advance_stage", League(this), || o(this), || rus_prm_advance_stage(this))
}

/// The Russian title play-off. When the top two rows are level on points (`top_two_level`), their clubs are the pair;
/// the first row gets the worst possible position 2 (`league_table_row::WORST_POSSIBLE_POSITION`) and the second the
/// best possible 1 (`league_table_row::BEST_POSSIBLE_POSITION`), both the status 1. The pair count (the byte +0xee) is
/// 1 or 0.
///
/// Without a pair: no stages (`league::STAGE_COUNT` = 0, `league::CURRENT_STAGE` = −1), no tie-break matches
/// (`league::TIEBREAK_MATCHES` = 0), and the positions and statuses are worked out again (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`).
///
/// With the pair: the round table of stage 0 (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra, null)); the
/// stage (operator new `exe::crt_operator_new` of 0xb2; Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`(this, 2, the pair,
/// the rounds, the competition record, the round table, the year, 0, 1, the extra, 0x14, 0, 0, 0, 0)) into the first
/// stage slot. Without a stage, the box of line 0x22e (the round table is not freed: a leak of the original);
/// otherwise the round table freed, the round set up (Cup::set_up_round `exe::cup_set_up_round` with 0), the current
/// stage 0 and the first tie-break code 6 (sort only, `league::TIEBREAKS`).
/// Original: `RusPrm::create_title_playoff_stage` (0x7eba90, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_create_title_playoff_stage(this: usize) {
    let l = League(this);
    let mut pair = [0usize; 2];
    let mut n = 0u32;
    if top_two_level(l) {
        let t = l.table();
        pair = [read_usize(t), read_usize(t + league_table_row::SIZE)];
        n = 2;
        write_u8(t + league_table_row::WORST_POSSIBLE_POSITION, 2);
        write_u8(t + league_table_row::SIZE + league_table_row::BEST_POSSIBLE_POSITION, 1);
        write_u8(t + league_table_row::STATUS, 1);
        write_u8(t + league_table_row::SIZE + league_table_row::STATUS, 1);
    }
    write_u8(this + 0xee, (n / 2) as u8); // the play-off pair count
    if n == 0 {
        l.set_stage_count(0);
        l.set_current_stage(0xffff_ffff);
        l.set_tiebreak_matches(0);
        bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
        return;
    }
    covered!("cx13_11 russian title play-off");
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 0, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, n, pair.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 0, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages(), stage);
    if read_usize(l.stages()) == 0 {
        return show_error_at(0xa7acc8, 0x22e); // rus_prm.cpp
    }
    exe::crt_free(table);
    exe::cup_set_up_round(read_usize(l.stages()), 0);
    l.set_current_stage(0);
    write_u8(this + league::TIEBREAKS, 6); // sort only
}

/// Comparer for `rus_prm_create_title_playoff_stage`: only the original (it builds the stage); the pair count
/// against the plan, and with a pair a stage in the first slot.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_create_title_playoff_stage(this: usize) {
    let l = League(this);
    let plan = top_two_level(l) as u8;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUS_PRM_CREATE_TITLE_PLAYOFF_STAGE)(this);
    let n = read_u8(this + 0xee);
    let ok = n == plan && (plan == 0 || read_usize(l.stages()) != 0);
    SCOREBOARD.record(ok, || format!("rus_prm_create_title_playoff_stage({:#x}) pairs {} plan {}", this, n, plan));
}

/// The Russian Premier League's daily update: League::update_for_date (`exe::league_update_for_date`) first, whose
/// result it returns. Then, when the league stage is complete (`league::COMPLETE`), it has no stages yet, `flag` is set
/// and a points tie was left to tie-break matches (`league::TIEBREAK_MATCHES`): the season is reopened
/// (`league::SEASON_CLOSED` = 0) and, with the top two level (`top_two_level`), one stage is made (`league::STAGES` =
/// malloc of 4, `league::STAGE_COUNT` = 1) and the league moves to it (virtual `comp_vtable::ADVANCE_STAGE`);
/// otherwise the tie is dropped (`league::COMPLETE` and `league::TIEBREAK_MATCHES` = 0) and the positions and statuses
/// are worked out again (virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`).
/// Original: `RusPrm::update_for_date` (0x7ec160, rus_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rus_prm_update_for_date(this: usize, date: usize, flag: u32) -> u8 {
    let l = League(this);
    let r = exe::league_update_for_date(this, date, flag);
    if l.complete() == 0 || l.stage_count() != 0 || flag == 0 || l.tiebreak_matches() == 0 {
        return r;
    }
    covered!("cx13_11 russian season tie");
    l.set_season_closed(0);
    if top_two_level(l) { // cx13_11: the title tie
        l.set_stage_count(1);
        l.set_stages(exe::crt_malloc(4));
        bra_nat_first_call_virtual_no_args(this, comp_vtable::ADVANCE_STAGE);
        return r;
    }
    l.set_complete(0);
    l.set_tiebreak_matches(0);
    bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
    r
}

/// Comparer for `rus_prm_update_for_date`: only the original (the day's matches and news run inside it).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_update_for_date(this: usize, date: usize, flag: u32) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u8>(IDX_RUS_PRM_UPDATE_FOR_DATE)(this, date, flag)
}

// ---------- cx13_12: the Russian Premier League's staff records and title play-off result (rus_prm.cpp) ----------

/// Swaps two table rows of 0x3b bytes (`league_table_row::SIZE`), through a copy of the first.
pub(crate) unsafe fn swap_table_rows(a: usize, b: usize) {
    let mut tmp = [0u8; league_table_row::SIZE];
    core::ptr::copy_nonoverlapping(a as *const u8, tmp.as_mut_ptr(), league_table_row::SIZE);
    core::ptr::copy_nonoverlapping(b as *const u8, a as *mut u8, league_table_row::SIZE);
    core::ptr::copy_nonoverlapping(tmp.as_ptr(), b as *mut u8, league_table_row::SIZE);
}

/// The staff records by a club's status in the Russian Premier League. In the league (stage 0xff) the common routine
/// (League::update_staff_records_for_status `exe::league_update_staff_records_for_status` with the stage −1, the other
/// arguments as they came), whose result it returns.
///
/// In the title play-off the winner (status 1) is put at the top of the pair: going down the table (a signed word
/// count) to the club's row k, when the row above (k − 1, only for k > 0) holds one of the game's clubs
/// (`fixture::HOME_CLUB`, `fixture::AWAY_CLUB` of `game`), rows k and k − 1 are swapped and given their positions
/// (`league_table_row::POSITION` k and k − 1); otherwise, when the row below (k + 1, read even past the last row) holds
/// one of them, rows k and k + 1 keep their places with the positions k and k + 1; either way both rows get the status
/// 0xff (not decided) and the search ends. Then, once no row has the status 1, the tie is settled: no tie-break
/// matches (`league::TIEBREAK_MATCHES` = 0), the stage reopened (`league::COMPLETE` = 0) for the positions and
/// statuses (virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`) and closed again (1). The play-off always returns
/// −1; a loser (any other status) changes nothing.
/// Original: `RusPrm::update_staff_records_for_status` (0x7ebc40, rus_prm.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn rus_prm_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    if stage as u8 == 0xff {
        covered!("cx13_12 russian staff records");
        return exe::league_update_staff_records_for_status(this, club, status, 0xffff_ffff, a4, game, a6); // cx13_12: the common records
    }
    if status as u8 != 1 {
        return 0xffff_ffff;
    }
    covered!("cx13_12 russian play-off winner");
    let l = League(this);
    let in_game = |c: usize| c == read_usize(game + fixture::HOME_CLUB) || c == read_usize(game + fixture::AWAY_CLUB);
    let row = |k: i16| l.table() + (k as isize as usize).wrapping_mul(league_table_row::SIZE);
    let mut k: i16 = 0;
    while k < l.club_count() as i16 {
        if read_usize(row(k)) == club {
            if k > 0 && in_game(read_usize(row(k - 1))) {
                swap_table_rows(row(k), row(k - 1)); // cx13_12: the winner goes above
                write_u8(row(k) + league_table_row::POSITION, k as u8);
                write_u8(row(k - 1) + league_table_row::POSITION, (k as u8).wrapping_sub(1));
                write_u8(row(k) + league_table_row::STATUS, 0xff);
                write_u8(row(k - 1) + league_table_row::STATUS, 0xff);
                break;
            }
            if in_game(read_usize(row(k + 1))) {
                write_u8(row(k) + league_table_row::POSITION, k as u8);
                write_u8(row(k + 1) + league_table_row::POSITION, (k as u8).wrapping_add(1));
                write_u8(row(k) + league_table_row::STATUS, 0xff);
                write_u8(row(k + 1) + league_table_row::STATUS, 0xff);
                break;
            }
        }
        k += 1;
    }
    let n = l.club_count() as i16;
    if (0..n.max(0)).any(|k| read_u8(row(k) + league_table_row::STATUS) == 1) {
        return 0xffff_ffff;
    }
    l.set_tiebreak_matches(0);
    l.set_complete(0);
    bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
    l.set_complete(1);
    0xffff_ffff
}

/// Comparer for `rus_prm_update_staff_records_for_status`: only the original (it adds records, or reorders the table
/// and recomputes the statuses); in the play-off the result must be −1.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_RUS_PRM_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, game, a6);
    SCOREBOARD.record(stage as u8 == 0xff || r == 0xffff_ffff, || format!("rus_prm_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={}", this, club, status as u8, stage as u8 as i8, r as i32));
    r
}

// ---------- cx14_5: the Turkish category B constructor, table and season honours (tur_second_b.cpp) ----------

/// The clubs of the first category B group in database order: among the first [`G_CLUB_COUNT`] − 2 ×
/// [`G_NATION_COUNT`] clubs, those with a division (`club::DIVISION`) and a reserve division (`club::RESERVE_DIVISION`)
/// whose ids are category B's ([`KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B`]) and group 1's
/// ([`KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B_G1`]).
pub(crate) unsafe fn category_b_first_group_clubs() -> Vec<usize> {
    let mut v = Vec::new();
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while i < (read_usize(G_CLUB_COUNT) as i32).wrapping_sub((read_usize(G_NATION_COUNT) as i32).wrapping_mul(2)) {
        let division = read_usize(club + club::DIVISION);
        let reserve = read_usize(club + club::RESERVE_DIVISION);
        if division != 0 && reserve != 0 && read_usize(reserve) == read_usize(KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B_G1)
            && read_usize(division) == read_usize(KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B) {
            v.push(club);
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    v
}

/// Creates the table of the Turkish second division category B (its first group): `club_count` = 10, the table
/// (`exe::crt_malloc` of 0x24e; out of memory: the box at line 0x1c4 and 0) and a row (League::init_table_row
/// `exe::league_init_table_row`(this, k, club, 0, 0)) for each club of `category_b_first_group_clubs`. An eleventh club
/// shows the box at line 0x1d5, loses its division (`club::DIVISION` = 0) and ends the scan. Returns 1 when the table
/// is full, else 0.
/// Original: `TurSecondB::create_table` (0x9002c0, tur_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn tur_second_b_create_table(this: usize) -> u32 {
    let l = League(this);
    let mut k: u8 = 0;
    l.set_club_count(10);
    let t = exe::crt_malloc(0x24e);
    l.set_table(t);
    if t == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x1c4);
        return 0;
    }
    covered!("cx14_5 category b table");
    for club in category_b_first_group_clubs() {
        if (k as i8 as i16) >= l.club_count() {
            show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x1d5);
            write_usize(club + club::DIVISION, 0);
            break;
        }
        exe::league_init_table_row(l, k as u32, club, 0, 0); // cx14_5: the row of the k-th club
        k = k.wrapping_add(1);
    }
    ((k as i8 as i16) == l.club_count()) as u32
}

/// Comparer for `tur_second_b_create_table`: only the original runs (it allocates the table); the club count, the
/// result and the clubs of the rows against `category_b_first_group_clubs`, planned beforehand.
pub(crate) unsafe extern "thiscall" fn compare_tur_second_b_create_table(this: usize) -> u32 {
    let plan: Vec<usize> = category_b_first_group_clubs().into_iter().take(10).collect();
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_TUR_SECOND_B_CREATE_TABLE)(this);
    let l = League(this);
    let found: Vec<usize> = if l.table() != 0 { (0..plan.len()).map(|k| aus_nsl_table_row_club(l, k)).collect() } else { Vec::new() };
    let same = r == (plan.len() == 10) as u32 && l.club_count() == 10 && found == plan;
    SCOREBOARD.record(same, || format!("tur_second_b_create_table({:#x}) original={} plan={:x?} table={:x?}", this, r, plan, found));
    r
}

/// The season honours of the Turkish second division category B are those of its promotion group: the call goes on to
/// stage 4 (`league::STAGES`[4]), virtual `comp_vtable::RECORD_SEASON_HONOURS`, whose result it returns (a jump in the
/// original: the caller's arguments pass through).
/// Original: `TurSecondB::record_season_honours` (0x901c60, tur_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn tur_second_b_record_season_honours(this: usize) -> usize {
    covered!("cx14_5 category b honours");
    let group = read_usize(League(this).stages() + 4 * 4);
    let honours: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(read_usize(read_usize(group) + comp_vtable::RECORD_SEASON_HONOURS));
    honours(group)
}

/// Comparer for `tur_second_b_record_season_honours`: only the original runs (it writes the history).
pub(crate) unsafe extern "thiscall" fn compare_tur_second_b_record_season_honours(this: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_TUR_SECOND_B_RECORD_SEASON_HONOURS)(this)
}

/// The Turkish second division category B in the shape the constructors' comparer (`compare_league_with_stages_ctor`)
/// checks: vtable 0x970694, the Turkish discipline rule 0x25, eleven stages (the four other first phase groups, the
/// promotion group, the five classification groups and the play-off). Its order of steps differs from
/// `construct_league_with_stages` (see `construct_tur_second_b`).
pub(crate) const TURKISH_CATEGORY_B: LeagueWithStages = LeagueWithStages {
    division: LeagueDivision { vtabela: 0x970694, discipline: 0x25, rules: 0x900460, table: 0x9002c0, file: TURKISH_CATEGORY_B_SOURCE, rows: [0x4a, 0x51, 0x69, 0x58, 0x60], low: false },
    stages: 0xb,
    finish: None,
};

/// Builds the Turkish second division category B at game creation (SEH frame only for the operator new of the
/// statistics): League::League (`exe::new_league`), the record (`league::COMPETITION`), the vtable 0x970694, the year
/// (word) and the discipline rule 0x25; the saved state (`exe::league_load_from_temp_file`, push 1) ends it. Otherwise
/// stage index 0xff, current stage −1, eleven stages and their vector (`exe::crt_malloc` of 0x2c, not checked); then,
/// each failure showing the box of its line and returning: the rules (TurSecondB::set_up_rules 0x900460, 0x4a), the
/// table (TurSecondB::create_table 0x9002c0, 0x51), League::sort_table (`exe::league_sort_table`(0), 0x58), the
/// Comp_Stats (operator new of 0x5ce, `exe::new_comp_stats`, into `league::COMP_STATS`, 0x60) and League::create_fixtures
/// (0x69). Last, the four other first phase groups (TurSecondB::create_group_stage(i), 0x900780, i = 0..3; the original
/// pushes a dword whose upper bytes are stack leftovers, the callee reads the byte) and the predicted positions
/// (TurSecondB::set_predicted_positions 0x901950). Returns this.
/// Original: `TurSecondB::TurSecondB` (0x8ff4c0, tur_second_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_tur_second_b(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this + league::COMPETITION, record);
    write_usize(this, 0x970694);
    l.set_year(year as u16 as i16);
    l.set_discipline_rule(0x25); // cx14_5: the Turkish discipline rule
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this;
    }
    covered!("cx14_5 new category b");
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(0xb);
    l.set_stages(exe::crt_malloc(0x2c));
    let step = |f: usize| {
        let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
        f(this)
    };
    if step(0x900460) == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x4a);
        return this;
    }
    if step(0x9002c0) == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x51);
        return this;
    }
    if exe::league_sort_table(l, 0) == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x58);
        return this;
    }
    let e = exe::crt_operator_new(0x5ce);
    let stats = if e != 0 { exe::new_comp_stats(e, l) } else { 0 };
    l.set_comp_stats(stats);
    if stats == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x60);
        return this;
    }
    if exe::league_create_fixtures(l) == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x69);
        return this;
    }
    for i in 0..4 {
        exe::tursecondb_create_group_stage(l, i);
    }
    call_on_league(0x901950, l);
    this
}

/// Comparer for `construct_tur_second_b` (`compare_league_with_stages_ctor` with `TURKISH_CATEGORY_B`): only the
/// original runs (it allocates the league, the stages and the statistics).
pub(crate) unsafe extern "thiscall" fn compare_construct_tur_second_b(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_TUR_SECOND_B);
    compare_league_with_stages_ctor("construct_tur_second_b", League(this), year, record, &TURKISH_CATEGORY_B, || o(this, year, record))
}

// ---------- cx14_7: the Turkish category B play-off and the regional groups of the turnover (tur_second_b.cpp, tur_first.cpp) ----------

/// The clubs of the category B play-off: the clubs of the promotion group's rows of status 1 (stage 4, in row order),
/// then the first club of each classification group (stages 5 to 9); the first eight and how many more.
pub(crate) unsafe fn category_b_play_off_clubs(l: League) -> (Vec<usize>, usize) {
    let promotion = League(read_usize(l.stages() + 4 * 4));
    let mut v: Vec<usize> = (0..promotion.club_count().max(0) as usize)
        .map(|i| promotion.table() + i * league_table_row::SIZE)
        .filter(|&r| read_u8(r + league_table_row::STATUS) == 1)
        .map(|r| read_usize(r))
        .collect();
    for g in 5..10usize {
        v.push(aus_nsl_table_row_club(League(read_usize(l.stages() + 4 * g)), 0)); // cx14_7: each classification group winner
    }
    let more = v.len().saturating_sub(8);
    v.truncate(8);
    (v, more)
}

/// Builds the category B play-off as stage 10: the clubs of `category_b_play_off_clubs` in a local list of eight (one
/// past the eighth from the promotion group: the box at line 0x37e; from a classification group: line 0x389); the
/// round table of stage 10 (`stage_round_table`); a Cup_Stage (operator new of 0xb2; Cup_Stage::Cup_Stage
/// `FN_CUP_STAGE_CUP_STAGE`, thiscall, ret 0x3c: this league, 8, the list, the rounds, the competition, the round
/// table, the year, 10, 1, the extra, 0x14, 0, 0, 0, 0) into slot 10; none: the box at line 0x395 (the round table not
/// freed). Otherwise the round table freed, the first round drawn (Cup::set_up_round `exe::cup_set_up_round` with 0)
/// and the current stage = 10. With fewer than eight clubs the original passes stack leftovers in the empty slots and
/// the copy zeros (never seen: three from the promotion group and five group winners).
/// Original: `TurSecondB::create_playoff_stage` (0x901040, tur_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn tur_second_b_create_playoff_stage(this: usize) {
    let l = League(this);
    let (clubs, more) = category_b_play_off_clubs(l);
    let promotion_through = {
        let promotion = League(read_usize(l.stages() + 4 * 4));
        (0..promotion.club_count().max(0) as usize).filter(|&i| read_u8(promotion.table() + i * league_table_row::SIZE + league_table_row::STATUS) == 1).count()
    };
    for k in 0..more {
        // the extra clubs come from the promotion group first, then from the classification groups
        show_error_at(TURKISH_CATEGORY_B_SOURCE, if 8 + k < promotion_through { 0x37e } else { 0x389 });
    }
    let mut list = [0usize; 8];
    list[..clubs.len()].copy_from_slice(&clubs);
    let (table, rounds, extra) = stage_round_table(l, 10);
    let p = exe::crt_operator_new(0xb2);
    // simplification: the original pushes the rounds, the extra and the year as dwords with stack leftovers above the
    // word; the constructor reads the words.
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 8, list.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 10, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 10, stage);
    if read_usize(l.stages() + 4 * 10) == 0 {
        return show_error_at(TURKISH_CATEGORY_B_SOURCE, 0x395);
    }
    covered!("cx14_7 category b play-off");
    exe::crt_free(table);
    exe::cup_set_up_round(read_usize(l.stages() + 4 * 10), 0);
    l.set_current_stage(10);
}

/// Comparer for `tur_second_b_create_playoff_stage`: only the original runs (it allocates and draws); the eight clubs
/// of the stage's team table (6-byte entries) against the plan, as a set, and the current stage.
pub(crate) unsafe extern "thiscall" fn compare_tur_second_b_create_playoff_stage(this: usize) {
    let l = League(this);
    let (plan, _) = category_b_play_off_clubs(l);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_TUR_SECOND_B_CREATE_PLAYOFF_STAGE)(this);
    let stage = Cup(read_usize(l.stages() + 4 * 10));
    let mut found: Vec<usize> = if stage.is_null() { Vec::new() } else { (0..stage.team_count().max(0) as usize).map(|k| read_usize(stage.team_table() + 6 * k)).collect() };
    let mut want = plan.clone();
    found.sort_unstable();
    want.sort_unstable();
    SCOREBOARD.record(found == want && l.current_stage() == 10, || format!("tur_second_b_create_playoff_stage({:#x}) current {}: plan {:x?} found {:x?}", this, l.current_stage() as i32, want, found));
}

/// The clubs of category B (`club::DIVISION` with the id of [`KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B`]) in
/// database order (index a 16-bit counter, up to [`G_CLUB_COUNT`]), at most 50: the scan stops at the fiftieth.
pub(crate) unsafe fn category_b_clubs_for_regions() -> Vec<usize> {
    let mut v = Vec::new();
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while (i as i16 as i32) < read_usize(G_CLUB_COUNT) as i32 && v.len() < 0x32 {
        let d = read_usize(club + club::DIVISION);
        if d != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B) {
            v.push(club);
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    v
}

/// Deals the clubs of category B into its five regional groups at the turnover: the clubs of
/// `category_b_clubs_for_regions` in a local list, sorted (qsort `exe::crt_qsort` with 0x53fe50, cdecl; [inference: by
/// the city's longitude, the comparer reads a double]) and given, ten at a time in that order, the reserve division
/// (`club::RESERVE_DIVISION`) of group 1 to group 5 (the records of [`KEY_CLUB_COMP_TURKISH_2_DIVISION_CATEGORY_B_G1`] to
/// `_G5`, `comp_record_of`, taken at the start); the 41st on all go to group 5.
/// Original: `tur_first_assign_third_tier_groups` (0x8fe580, tur_first.cpp, thiscall: ecx = the First Division, not read, ret 0).
pub(crate) unsafe extern "thiscall" fn tur_first_assign_third_tier_groups(_this: usize) {
    covered!("cx14_7 turkish regional groups");
    let groups: Vec<usize> = TURKISH_CATEGORY_B_GROUPS.iter().map(|&g| comp_record_of(g)).collect();
    let mut list = category_b_clubs_for_regions();
    exe::crt_qsort(list.as_mut_ptr() as usize, list.len() as u32, 4, 0x53fe50);
    for (k, &club) in list.iter().enumerate() {
        let g = (k / 10).min(4); // cx14_7: ten clubs a group
        write_usize(club + club::RESERVE_DIVISION, groups[g]);
    }
}

/// Comparer for `tur_first_assign_third_tier_groups`: side by side over the reserve division of the category B clubs
/// (it only writes them, from the division and the cities: it can run twice).
pub(crate) unsafe extern "thiscall" fn compare_tur_first_assign_third_tier_groups(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_TUR_FIRST_ASSIGN_THIRD_TIER_GROUPS);
    let regions: Vec<(usize, usize)> = category_b_clubs_for_regions().iter().map(|&c| (c + club::RESERVE_DIVISION, 4)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || tur_first_assign_third_tier_groups(this));
    SCOREBOARD.record(same, || format!("tur_first_assign_third_tier_groups original={:x?} rust={:x?}", mo, mr));
}

// ---------- cx14_10: the schedules of the Turkish First Division and of the second division category B (tur_first.cpp, tur_second_b.cpp) ----------

/// The schedule of the Turkish First Division: stage −1 only, 34 rounds on Sundays from 13 August to 20 May (winter
/// break), most with TV slots (`TURKISH_FIRST_DIVISION_ROUNDS`, through `fixed_league_schedule`: `*league` = 1 when
/// given, 34 rounds, extra 0, the table of 0x8a2 bytes; out of memory: the box of tur_first.cpp (0xaa1840) line 0xa2
/// and 0). Any other stage: 0, nothing written.
/// Original: `TurFirst::create_schedule` (0x8fd220, tur_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn tur_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    fixed_league_schedule(League(this), stage, rounds, extra, league, 0xaa1840, &LeagueStageRounds { rounds: &TURKISH_FIRST_DIVISION_ROUNDS, extra: 0, league: 1, row: 0xa2 },
        None, "cx14_10 turkish first division calendar")
}

/// Comparer for `tur_first_create_schedule` (`compare_league_round_table`: the league rounds at stage −1).
pub(crate) unsafe extern "thiscall" fn compare_tur_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_TUR_FIRST_CREATE_SCHEDULE);
    compare_league_round_table("tur_first_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| tur_first_create_schedule(this, stage, r, e, l))
}

/// The round table of a first phase group of category B (stage −1 to 3): the dates of `CATEGORY_B_GROUP_DATES` (the
/// midweek ones only when the group has 22 rounds, group 2 = stage 0), then each round's TV slots: (5, 1, 1) and the
/// end mark when (stage + round + 1) is a multiple of 5, otherwise only the end mark; with 22 rounds, rounds 1, 5, 9
/// and 15 never get the slot (a defect of the original: the midweek rounds are 3, 5, 11 and 15, so the Sunday rounds
/// 1 and 9 lose it). Returns the number of rounds written.
pub(crate) unsafe fn category_b_group_rounds(t: usize, stage: i8, count: i16, year: u32) -> i16 {
    let mut n = 0i32;
    for &(day, month, years, week, code, midweek) in CATEGORY_B_GROUP_DATES.iter() {
        if midweek && count != 0x16 {
            continue;
        }
        exe::league_round_set_date(t, n, day as i32, month as i32, years as i32, week as i32, code as i32, year, 0);
        n += 1;
    }
    for k in 0..n {
        let no_tv = matches!(k, 1 | 5 | 9 | 15) && n == 0x16;
        if !no_tv && (stage as i32 + k + 1) % 5 == 0 { // cx14_10: the group's TV rounds
            exe::league_round_set_match_slot(t, k, 0, 5, 1, 1, 0);
            exe::league_round_set_match_slot(t, k, 1, -1, -1, -1, 0);
        } else {
            exe::league_round_set_match_slot(t, k, 0, -1, -1, -1, 0);
        }
    }
    n as i16
}

/// The schedule of the Turkish second division category B, by stage (signed byte):
/// - a first phase group (below 4): `*league` = 1 (when given); a table of 18 rounds (22 for group 2, stage 0;
///   `exe::crt_malloc` of 0x41 a round; out of memory: the box of line 0xb4 and 0, the outputs not written); the extra
///   1001 + stage; the rounds (`category_b_group_rounds`, from 13 August to 10 December); then `*rounds`;
/// - the promotion group (4): `*league` = 1, 18 rounds, extra 0x458 (before the table, 0x492 bytes; box 0xfd); the
///   rounds of `CATEGORY_B_PROMOTION_GROUP_ROUNDS` (14 January to 20 May, every one with a TV slot);
/// - a classification group (5 to 9): `*league` = 1, 14 rounds, extra 0x470 + stage (table 0x38e; box 0x134); the
///   rounds of `CATEGORY_B_CLASSIFICATION_GROUP_ROUNDS` (11 February to 20 May, no TV slots);
/// - the play-off (10): `*league` = 0, 3 rounds, extra 0xa0 (table 0x138; box 0x16c); the cup rounds of
///   `CATEGORY_B_PLAY_OFF` (`write_play_off_round`);
/// - later stages: 0, nothing written.
/// The year is pushed with stack leftovers above the word in the original; the callees read the word.
/// Original: `TurSecondB::create_schedule` (0x8ff7e0, tur_second_b.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn tur_second_b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let s = stage as u8 as i8;
    let year = (l.year() as u16) as u32;
    if s < 4 {
        let count: i16 = if s == 0 { 0x16 } else { 0x12 };
        if !league.is_null() {
            *league = 1;
        }
        let t = exe::crt_malloc((count as i32 as u32).wrapping_mul(0x41));
        if t == 0 {
            show_error_at(TURKISH_CATEGORY_B_SOURCE, 0xb4);
            return 0;
        }
        *extra = (s as i16).wrapping_add(0x3e9);
        covered!("cx14_10 category b group calendar");
        *rounds = category_b_group_rounds(t, s, count, year);
        return t;
    }
    let (n, e, size, line, is_league): (i16, i16, u32, u32, bool) = match s {
        4 => (0x12, 0x458, 0x492, 0xfd, true),
        5..=9 => (0xe, (s as i16).wrapping_add(0x470), 0x38e, 0x134, true),
        10 => (3, 0xa0, 0x138, 0x16c, false),
        _ => return 0,
    };
    if !league.is_null() {
        *league = is_league as i32;
    }
    *rounds = n;
    *extra = e;
    let t = exe::crt_malloc(size);
    if t == 0 {
        show_error_at(TURKISH_CATEGORY_B_SOURCE, line);
        return 0;
    }
    match s {
        4 => {
            covered!("cx14_10 category b promotion group calendar");
            spa_second_set_league_rounds(t, year, 0, &CATEGORY_B_PROMOTION_GROUP_ROUNDS);
        }
        10 => {
            covered!("cx14_10 category b play-off calendar");
            for (i, r) in CATEGORY_B_PLAY_OFF.iter().enumerate() {
                write_play_off_round(l, t, i as u32, r);
            }
        }
        _ => {
            covered!("cx14_10 category b classification calendar");
            spa_second_set_league_rounds(t, year, 0, &CATEGORY_B_CLASSIFICATION_GROUP_ROUNDS);
        }
    }
    t
}

/// The side-by-side comparer of a `create_schedule` whose stages mix league and cup round tables: as
/// `compare_league_round_table`, but the league bytes (`written_league_round_bytes`) where `league_rounds(stage)` and
/// the cup bytes (`eng_cc_cup_written_round_bytes`) elsewhere; the copy's table freed.
pub(crate) unsafe fn compare_mixed_round_table(name: &str, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32, league_rounds: impl Fn(i8) -> bool,
    original: impl FnOnce() -> usize, copy: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let (mut r2, mut e2, mut l2) = (0i16, 0i16, 0i32);
    let pl2 = if league.is_null() { core::ptr::null_mut() } else { &mut l2 as *mut i32 };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], original, || copy(&mut r2, &mut e2, pl2));
    let outs = (a == 0 && b == 0) || (*rounds == r2 && *extra == e2 && (league.is_null() || *league == l2));
    let table = if a != 0 && b != 0 {
        if league_rounds(stage as u8 as i8) {
            written_league_round_bytes(a, a, *rounds as usize) == written_league_round_bytes(b, a, *rounds as usize)
        } else {
            eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, *rounds)
        }
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("{}(stage {}): outs {} table {}", name, stage as u8 as i8, outs, table));
    a
}

/// Comparer for `tur_second_b_create_schedule` (`compare_mixed_round_table`: league rounds below stage 10).
pub(crate) unsafe extern "thiscall" fn compare_tur_second_b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_TUR_SECOND_B_CREATE_SCHEDULE);
    compare_mixed_round_table("tur_second_b_create_schedule", stage, rounds, extra, league, |s| s < 10, || o(this, stage, rounds, extra, league),
        |r, e, lg| tur_second_b_create_schedule(this, stage, r, e, lg))
}

/// The category B play-off: three cup rounds, each drawn the day after the previous match (21, 27 and 29 May) and
/// played on 26, 28 and 30 May (one leg; quarter-finals 0x78, semi-finals 0x82, final 0x96), match category 5, tie
/// rule 3, 8, 4 and 2 clubs, no prizes.
pub(crate) const CATEGORY_B_PLAY_OFF: [EngCcCupCupRound; 3] = [
    cql10r((21, 4, 1, 0), (26, 4, 1, 5, 1, 0x28), 0x78, (0, 3, 0), 5, (8, 4, 8, 0), (0, 0, 0), (0, 0, 0)),
    cql10r((27, 4, 1, 6), (28, 4, 1, 0, 2, 0x28), 0x82, (0, 3, 0), 5, (4, 2, 0, 0), (0, 0, 0), (0, 0, 0)),
    cql10r((29, 4, 1, 1), (30, 4, 1, 2, 2, 0x28), 0x96, (0, 3, 0), 5, (2, 1, 0, 0), (0, 0, 0), (0, 0, 0)), // cx14_10: the final on 30 May
];

/// The first phase group dates of category B (day, month 0..11, years after the league year, weekday, code, midweek):
/// 18 Sundays from 13 August to 10 December, and four midweek rounds (Wednesdays, code 2) that only group 2 plays.
pub(crate) const CATEGORY_B_GROUP_DATES: [(i8, i8, i8, i8, i8, bool); 22] = [
    (13, 7, 0, 6, 1, false), // 13/ago
    (20, 7, 0, 6, 1, false), // 20/ago
    (27, 7, 0, 6, 1, false), // 27/ago
    (30, 7, 0, 2, 2, true), // 30/ago (midweek, group 2 only)
    (3, 8, 0, 6, 1, false), // 3/set
    (6, 8, 0, 2, 2, true), // 6/set (midweek, group 2 only)
    (10, 8, 0, 6, 1, false), // 10/set
    (17, 8, 0, 6, 1, false), // 17/set
    (24, 8, 0, 6, 1, false), // 24/set
    (1, 9, 0, 6, 1, false), // 1/out
    (8, 9, 0, 6, 1, false), // 8/out
    (11, 9, 0, 2, 2, true), // 11/out (midweek, group 2 only)
    (15, 9, 0, 6, 1, false), // 15/out
    (22, 9, 0, 6, 1, false), // 22/out
    (29, 9, 0, 6, 1, false), // 29/out
    (1, 10, 0, 2, 2, true), // 1/nov (midweek, group 2 only)
    (5, 10, 0, 6, 1, false), // 5/nov
    (12, 10, 0, 6, 1, false), // 12/nov
    (19, 10, 0, 6, 1, false), // 19/nov
    (26, 10, 0, 6, 1, false), // 26/nov
    (3, 11, 0, 6, 1, false), // 3/dez
    (10, 11, 0, 6, 1, false), // 10/dez
];

/// The promotion group of category B: 18 Sundays from 14 January to 20 May of the next year, each with the TV slot
/// (5, 1, 1).
pub(crate) const CATEGORY_B_PROMOTION_GROUP_ROUNDS: [SpaSecondScheduleRound; 18] = [
    (14, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 0: 14/jan +1
    (21, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 1: 21/jan +1
    (28, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 2: 28/jan +1
    (4, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 3: 4/fev +1
    (11, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 4: 11/fev +1
    (18, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 5: 18/fev +1
    (25, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 6: 25/fev +1
    (4, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 7: 4/mar +1
    (11, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 8: 11/mar +1
    (25, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 9: 25/mar +1
    (1, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 10: 1/abr +1
    (8, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 11: 8/abr +1
    (15, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 12: 15/abr +1
    (22, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 13: 22/abr +1
    (29, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 14: 29/abr +1
    (6, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 6/mai +1
    (13, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 16: 13/mai +1
    (20, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 17: 20/mai +1
];

/// A classification group of category B (stages 5 to 9): 14 Sundays from 11 February to 20 May of the next year, no
/// TV slots.
pub(crate) const CATEGORY_B_CLASSIFICATION_GROUP_ROUNDS: [SpaSecondScheduleRound; 14] = [
    (11, 1, 1, 6, 1, &[(-1, -1, -1)]), // 0: 11/fev +1
    (18, 1, 1, 6, 1, &[(-1, -1, -1)]), // 1: 18/fev +1
    (25, 1, 1, 6, 1, &[(-1, -1, -1)]), // 2: 25/fev +1
    (4, 2, 1, 6, 1, &[(-1, -1, -1)]), // 3: 4/mar +1
    (11, 2, 1, 6, 1, &[(-1, -1, -1)]), // 4: 11/mar +1
    (18, 2, 1, 6, 1, &[(-1, -1, -1)]), // 5: 18/mar +1
    (25, 2, 1, 6, 1, &[(-1, -1, -1)]), // 6: 25/mar +1
    (8, 3, 1, 6, 1, &[(-1, -1, -1)]), // 7: 8/abr +1
    (15, 3, 1, 6, 1, &[(-1, -1, -1)]), // 8: 15/abr +1
    (22, 3, 1, 6, 1, &[(-1, -1, -1)]), // 9: 22/abr +1
    (29, 3, 1, 6, 1, &[(-1, -1, -1)]), // 10: 29/abr +1
    (6, 4, 1, 6, 1, &[(-1, -1, -1)]), // 11: 6/mai +1
    (13, 4, 1, 6, 1, &[(-1, -1, -1)]), // 12: 13/mai +1
    (20, 4, 1, 6, 1, &[(-1, -1, -1)]), // 13: 20/mai +1
];

/// The Turkish First Division: 34 Sundays from 13 August to 20 May of the next year (winter break), most with TV
/// slots.
pub(crate) const TURKISH_FIRST_DIVISION_ROUNDS: [SpaSecondScheduleRound; 34] = [
    (13, 7, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 0: 13/ago
    (20, 7, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 1: 20/ago
    (27, 7, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 2: 27/ago
    (10, 8, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 3: 10/set
    (17, 8, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 4: 17/set
    (24, 8, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 5: 24/set
    (1, 9, 0, 6, 1, &[(6, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 6: 1/out
    (15, 9, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 7: 15/out
    (22, 9, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 8: 22/out
    (29, 9, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 9: 29/out
    (5, 10, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 10: 5/nov
    (12, 10, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 11: 12/nov
    (19, 10, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 12: 19/nov
    (26, 10, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 13: 26/nov
    (3, 11, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 14: 3/dez
    (10, 11, 0, 6, 2, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 15: 10/dez
    (17, 11, 0, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 16: 17/dez
    (21, 0, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 17: 21/jan +1
    (28, 0, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 18: 28/jan +1
    (4, 1, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 19: 4/fev +1
    (11, 1, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 20: 11/fev +1
    (18, 1, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 21: 18/fev +1
    (25, 1, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 22: 25/fev +1
    (4, 2, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 23: 4/mar +1
    (11, 2, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 24: 11/mar +1
    (18, 2, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 25: 18/mar +1
    (1, 3, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 26: 1/abr +1
    (8, 3, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 27: 8/abr +1
    (15, 3, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 28: 15/abr +1
    (22, 3, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 29: 22/abr +1
    (29, 3, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 30: 29/abr +1
    (6, 4, 1, 6, 1, &[(5, 1, 1), (4, 2, 1), (-1, -1, -1)]), // 31: 6/mai +1
    (13, 4, 1, 6, 1, &[(-1, -1, -1)]), // 32: 13/mai +1
    (20, 4, 1, 6, 1, &[(-1, -1, -1)]), // 33: 20/mai +1
];

// ---------- sbE_7: the Polish First and Second Division schedules (pol_first.cpp, pol_second.cpp) ----------

/// Rule: the Polish First Division schedule: each group stage (the main stage −1 and stage 0, the two groups of eight)
/// in 14 weekly rounds from 22 July to 4 November; the final stage (stage 1, the championship and relegation groups) in
/// 14 rounds from 17 November to 18 May of the next year, one of them midweek (16 March); no TV slots.
///
/// `PolFirst::create_schedule(stage, &rounds, &extra, &is_league)`, the stage a signed byte: below 1, is_league (if
/// asked) = 1, rounds = 14 and extra = 0x420 + stage (0x41f for −1, 0x420 for 0), the table of 14 × 0x41 bytes
/// (`exe::crt_malloc`; none: the pol_first.cpp (0xa78598) box at line 0xb2 and 0) with the group rounds; at 1, the same
/// with extra = 0, the final rounds and the box at line 0xf1; above 1, 0 with nothing written. The dates and slots by
/// `fra_third_write_league_rounds`.
/// Original: `PolFirst::create_schedule` (0x7c8df0, pol_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let s = stage as u8 as i8;
    if s > 1 {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0xe;
    let (code, row, table): (i16, u32, &[FraThirdLeagueRound]) = if s < 1 {
        (0x420 + s as i16, 0xb2, &POL_FIRST_GROUP_ROUNDS) // sbE_7: the group stages
    } else {
        (0, 0xf1, &POL_FIRST_FINAL_ROUNDS)
    };
    *extra = code;
    let t = exe::crt_malloc(0xe * 0x41);
    if t == 0 {
        show_error_at(0xa78598, row);
        return 0;
    }
    covered!("sbE_7 polish first division schedule");
    fra_third_write_league_rounds(t, (l.year() as u16) as u32, 0, table);
    t
}

/// Comparer for `pol_first_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POL_FIRST_CREATE_SCHEDULE);
    compare_staged_schedule("pol_first_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, lg| pol_first_create_schedule(this, stage, r, e, lg))
}

/// The Polish promotion play-off (stage 0 of the Second Division): one two-legged round of 4 clubs (2 ties) drawn on 28
/// May and played from 3 June of the next year.
pub(crate) const POL_SECOND_PLAY_OFF_ROUND: EngCcCupCupRound = cql10r((0x1c, 4, 1, 6), (3, 5, 1, 5, 1, 0), 0xa0, (0, 0x200, 3), 5, (4, 2, 4, 0), (0, 2, 4), (0, 0, 0));

/// Rule: the Polish Second Division schedule: the season (the main stage) in 34 rounds from 29 July to 27 May of the
/// next year, two of them midweek, or 38 in 2001 (four more midweek rounds); the promotion play-off (stage 0) a single
/// two-legged cup round at the start of June.
///
/// `PolSecond::create_schedule(stage, &rounds, &extra, &is_league)`: at −1, n = 38 when `league::YEAR` is 2001 and 34
/// otherwise; is_league (if asked) = 1, rounds = n, extra = 0, the table of n × 0x41 bytes (`exe::crt_malloc`; none:
/// the pol_second.cpp (0xa7860c) box at line 0xa8 and 0) with the season's rounds (`fra_third_write_league_rounds`; the
/// original's box of line 0x153 for a round count other than n is never reached). At 0: is_league = 0, rounds = 1,
/// extra = 0, the table of 0x68 bytes (the box at line 0x165) with `POL_SECOND_PLAY_OFF_ROUND`
/// (`write_play_off_round`). Any other stage: 0, nothing written.
/// Original: `PolSecond::create_schedule` (0x7cb4a0, pol_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pol_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    match stage as u8 {
        0xff => {
            let table: &[FraThirdLeagueRound] = if l.year() == 0x7d1 { &POL_SECOND_ROUNDS_2001 } else { &POL_SECOND_ROUNDS }; // sbE_7: 38 rounds in 2001
            if !league.is_null() {
                *league = 1;
            }
            *rounds = table.len() as i16;
            *extra = 0;
            let t = exe::crt_malloc(table.len() as u32 * 0x41);
            if t == 0 {
                show_error_at(0xa7860c, 0xa8);
                return 0;
            }
            covered!("sbE_7 polish second division schedule");
            fra_third_write_league_rounds(t, (l.year() as u16) as u32, 0, table);
            t
        }
        0 => {
            if !league.is_null() {
                *league = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa7860c, 0x165);
                return 0;
            }
            covered!("sbE_7 polish play-off round");
            write_play_off_round(l, t, 0, &POL_SECOND_PLAY_OFF_ROUND);
            t
        }
        _ => 0,
    }
}

/// Comparer for `pol_second_create_schedule`: side by side (`compare_staged_schedule`; league rounds, the play-off as
/// cup rounds).
pub(crate) unsafe extern "thiscall" fn compare_pol_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POL_SECOND_CREATE_SCHEDULE);
    let kind = if stage as u8 == 0 { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("pol_second_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, lg| pol_second_create_schedule(this, stage, r, e, lg))
}

/// The Polish First Division group stages (-1 and 0): 14 rounds (date, TV slots).
pub(crate) const POL_FIRST_GROUP_ROUNDS: [FraThirdLeagueRound; 14] = [
    (22, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 22 Jul
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 1: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 5 Aug
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // 3: 12 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 19 Aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 5: 26 Aug
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 9 Sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 16 Sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 8: 23 Sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 9: 30 Sep
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 10: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 12: 28 Oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 13: 4 Nov
];

/// The Polish First Division final stage (1): 14 rounds (date, TV slots).
pub(crate) const POL_FIRST_FINAL_ROUNDS: [FraThirdLeagueRound; 14] = [
    (17, 10, 0, 5, 1, &[(-1, -1, -1)]), // 0: 17 Nov
    (24, 10, 0, 5, 1, &[(-1, -1, -1)]), // 1: 24 Nov
    (2, 2, 1, 5, 1, &[(-1, -1, -1)]), // 2: 2 Mar (+1 year)
    (9, 2, 1, 5, 1, &[(-1, -1, -1)]), // 3: 9 Mar (+1 year)
    (16, 2, 1, 2, 2, &[(-1, -1, -1)]), // 4: 16 Mar (+1 year)
    (23, 2, 1, 5, 1, &[(-1, -1, -1)]), // 5: 23 Mar (+1 year)
    (30, 2, 1, 5, 1, &[(-1, -1, -1)]), // 6: 30 Mar (+1 year)
    (6, 3, 1, 5, 1, &[(-1, -1, -1)]), // 7: 6 Apr (+1 year)
    (13, 3, 1, 5, 1, &[(-1, -1, -1)]), // 8: 13 Apr (+1 year)
    (20, 3, 1, 5, 1, &[(-1, -1, -1)]), // 9: 20 Apr (+1 year)
    (27, 3, 1, 5, 1, &[(-1, -1, -1)]), // 10: 27 Apr (+1 year)
    (4, 4, 1, 5, 1, &[(-1, -1, -1)]), // 11: 4 May (+1 year)
    (11, 4, 1, 5, 1, &[(-1, -1, -1)]), // 12: 11 May (+1 year)
    (18, 4, 1, 5, 1, &[(-1, -1, -1)]), // 13: 18 May (+1 year)
];

/// The Polish Second Division in 2001: 38 rounds (date, TV slots).
pub(crate) const POL_SECOND_ROUNDS_2001: [FraThirdLeagueRound; 38] = [
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 1: 5 Aug
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 12 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 3: 19 Aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 26 Aug
    (2, 8, 0, 5, 1, &[(-1, -1, -1)]), // 5: 2 Sep
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 9 Sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 16 Sep
    (20, 8, 0, 2, 2, &[(-1, -1, -1)]), // 8: 20 Sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 9: 30 Sep
    (4, 9, 0, 2, 2, &[(-1, -1, -1)]), // 10: 4 Oct
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 14 Oct
    (18, 9, 0, 2, 2, &[(-1, -1, -1)]), // 12: 18 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 13: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 14: 28 Oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 15: 4 Nov
    (11, 10, 0, 5, 1, &[(-1, -1, -1)]), // 16: 11 Nov
    (18, 10, 0, 5, 1, &[(-1, -1, -1)]), // 17: 18 Nov
    (25, 10, 0, 5, 1, &[(-1, -1, -1)]), // 18: 25 Nov
    (19, 1, 1, 5, 1, &[(-1, -1, -1)]), // 19: 19 Feb (+1 year)
    (23, 1, 1, 2, 2, &[(-1, -1, -1)]), // 20: 23 Feb (+1 year)
    (26, 1, 1, 5, 1, &[(-1, -1, -1)]), // 21: 26 Feb (+1 year)
    (1, 2, 1, 2, 2, &[(-1, -1, -1)]), // 22: 1 Mar (+1 year)
    (4, 2, 1, 5, 1, &[(-1, -1, -1)]), // 23: 4 Mar (+1 year)
    (11, 2, 1, 5, 1, &[(-1, -1, -1)]), // 24: 11 Mar (+1 year)
    (15, 2, 1, 2, 2, &[(-1, -1, -1)]), // 25: 15 Mar (+1 year)
    (18, 2, 1, 5, 1, &[(-1, -1, -1)]), // 26: 18 Mar (+1 year)
    (25, 2, 1, 5, 1, &[(-1, -1, -1)]), // 27: 25 Mar (+1 year)
    (1, 3, 1, 5, 1, &[(-1, -1, -1)]), // 28: 1 Apr (+1 year)
    (8, 3, 1, 5, 1, &[(-1, -1, -1)]), // 29: 8 Apr (+1 year)
    (15, 3, 1, 5, 1, &[(-1, -1, -1)]), // 30: 15 Apr (+1 year)
    (22, 3, 1, 5, 1, &[(-1, -1, -1)]), // 31: 22 Apr (+1 year)
    (29, 3, 1, 5, 1, &[(-1, -1, -1)]), // 32: 29 Apr (+1 year)
    (6, 4, 1, 5, 1, &[(-1, -1, -1)]), // 33: 6 May (+1 year)
    (13, 4, 1, 5, 1, &[(-1, -1, -1)]), // 34: 13 May (+1 year)
    (20, 4, 1, 5, 1, &[(-1, -1, -1)]), // 35: 20 May (+1 year)
    (24, 4, 1, 2, 2, &[(-1, -1, -1)]), // 36: 24 May (+1 year)
    (27, 4, 1, 5, 1, &[(-1, -1, -1)]), // 37: 27 May (+1 year)
];

/// The Polish Second Division from 2002: 34 rounds (date, TV slots).
pub(crate) const POL_SECOND_ROUNDS: [FraThirdLeagueRound; 34] = [
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 1: 5 Aug
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 12 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 3: 19 Aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 26 Aug
    (2, 8, 0, 5, 1, &[(-1, -1, -1)]), // 5: 2 Sep
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 9 Sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 16 Sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 8: 30 Sep
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 9: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 10: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 28 Oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 12: 4 Nov
    (11, 10, 0, 5, 1, &[(-1, -1, -1)]), // 13: 11 Nov
    (18, 10, 0, 5, 1, &[(-1, -1, -1)]), // 14: 18 Nov
    (25, 10, 0, 5, 1, &[(-1, -1, -1)]), // 15: 25 Nov
    (19, 1, 1, 5, 1, &[(-1, -1, -1)]), // 16: 19 Feb (+1 year)
    (26, 1, 1, 5, 1, &[(-1, -1, -1)]), // 17: 26 Feb (+1 year)
    (1, 2, 1, 2, 2, &[(-1, -1, -1)]), // 18: 1 Mar (+1 year)
    (4, 2, 1, 5, 1, &[(-1, -1, -1)]), // 19: 4 Mar (+1 year)
    (11, 2, 1, 5, 1, &[(-1, -1, -1)]), // 20: 11 Mar (+1 year)
    (15, 2, 1, 2, 2, &[(-1, -1, -1)]), // 21: 15 Mar (+1 year)
    (18, 2, 1, 5, 1, &[(-1, -1, -1)]), // 22: 18 Mar (+1 year)
    (25, 2, 1, 5, 1, &[(-1, -1, -1)]), // 23: 25 Mar (+1 year)
    (1, 3, 1, 5, 1, &[(-1, -1, -1)]), // 24: 1 Apr (+1 year)
    (8, 3, 1, 5, 1, &[(-1, -1, -1)]), // 25: 8 Apr (+1 year)
    (15, 3, 1, 5, 1, &[(-1, -1, -1)]), // 26: 15 Apr (+1 year)
    (22, 3, 1, 5, 1, &[(-1, -1, -1)]), // 27: 22 Apr (+1 year)
    (29, 3, 1, 5, 1, &[(-1, -1, -1)]), // 28: 29 Apr (+1 year)
    (6, 4, 1, 5, 1, &[(-1, -1, -1)]), // 29: 6 May (+1 year)
    (13, 4, 1, 5, 1, &[(-1, -1, -1)]), // 30: 13 May (+1 year)
    (20, 4, 1, 5, 1, &[(-1, -1, -1)]), // 31: 20 May (+1 year)
    (24, 4, 1, 2, 2, &[(-1, -1, -1)]), // 32: 24 May (+1 year)
    (27, 4, 1, 5, 1, &[(-1, -1, -1)]), // 33: 27 May (+1 year)
];

// ---------- sbE_9: the Polish First and Second Division constructors (pol_first.cpp, pol_second.cpp) ----------

/// The Polish First Division's list of its 16 clubs (a pointer to 16 dwords, PolFirst::create_table's calloc; sorted by
/// PolFirst::set_predicted_positions).
pub(crate) const POL_FIRST_CLUB_LIST: usize = 0xee;

/// The Polish First Division as a nation division: no bench written, the Polish discipline rule, two stages (the second
/// group and the final stage); PolFirst::set_up_rules and PolFirst::create_table; pol_first.cpp (0xa78598) with the
/// boxes of the rules, the table, the fixtures, the order and the statistics.
pub(crate) const POL_FIRST_DIVISION: NationDivision = NationDivision {
    vtable: 0x96e360,
    bench: None,
    discipline: discipline_rule::POLAND,
    stages: 2,
    set_up_rules: 0x7c9690,
    create_table: 0x7c9450,
    source_file: 0xa78598,
    box_lines: [0x52, 0x59, 0x60, 0x69, 0x70],
};

/// Rule: the Polish First Division at career creation: the Polish discipline rule; a saved league in its final stage
/// gets back its order (the championship group first); a new one gets the rules, the first group's table, the fixtures,
/// the order, the statistics, the second group stage and the predicted positions.
///
/// `open_nation_division` (sbE_2) with `POL_FIRST_DIVISION`, `POL_FIRST_CLUB_LIST` = 0 before the load. Loaded: with
/// `league::CURRENT_STAGE` at 1 or more (signed), the final stage (stage slot 1) gets
/// `pol_first_compare_championship_group_first` (0x7ca450) as its `league::CUSTOM_COMPARE`; done. Otherwise
/// `build_new_nation_division` (sbE_2) and, when it went through, PolFirst::create_second_group_stage (0x7c9900, a direct
/// call) and the inlined PolFirst::set_predicted_positions (`pol_first_set_predicted_positions`, cx13_5: without
/// statistics the box of line 0x346). Returns this.
/// Original: `PolFirst::PolFirst` (0x7c8a80, pol_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_pol_first(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    if open_nation_division(l, year, record, &POL_FIRST_DIVISION, || write_usize(this + POL_FIRST_CLUB_LIST, 0)) {
        if l.current_stage() as i32 >= 1 {
            covered!("sbE_9 polish final stage order restored");
            write_usize(read_usize(l.stages() + 4) + league::CUSTOM_COMPARE, 0x7ca450); // sbE_9: the championship group first
        }
        return this;
    }
    if build_new_nation_division(l, &POL_FIRST_DIVISION) {
        covered!("sbE_9 new polish first division");
        call_on_league(0x7c9900, l);
        pol_first_set_predicted_positions(this);
    }
    this
}

/// Comparer for `construct_pol_first`: only the original runs (`compare_nation_division_ctor`); a saved league in its
/// final stage must have the final stage's order back.
pub(crate) unsafe extern "thiscall" fn compare_construct_pol_first(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POL_FIRST);
    let r = compare_nation_division_ctor("construct_pol_first", League(this), year, record, &POL_FIRST_DIVISION, || o(this, year, record));
    let l = League(this);
    if l.current_stage() as i32 >= 1 && l.stages() != 0 {
        let order = read_usize(read_usize(l.stages() + 4) + league::CUSTOM_COMPARE);
        SCOREBOARD.record(order == 0x7ca450, || format!("construct_pol_first({:#x}): final stage order {:#x}", this, order));
    }
    r
}

/// The Polish Second Division as a nation division: no bench written, the Polish discipline rule, one stage (the
/// promotion play-off); PolSecond::set_up_rules and PolSecond::create_table; pol_second.cpp (0xa7860c).
pub(crate) const POL_SECOND_DIVISION: NationDivision = NationDivision {
    vtable: 0x96e4b4,
    bench: None,
    discipline: discipline_rule::POLAND,
    stages: 1,
    set_up_rules: 0x7cbf40,
    create_table: 0x7cbdf0,
    source_file: 0xa7860c,
    box_lines: [0x48, 0x4f, 0x56, 0x5f, 0x66],
};

/// Rule: the Polish Second Division at career creation: the Polish discipline rule, one stage besides the league (the
/// promotion play-off); with no saved state, the rules, the table, the fixtures, the order, the statistics and the
/// predicted positions (`construct_nation_division`).
/// Original: `PolSecond::PolSecond` (0x7cb1d0, pol_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_pol_second(this: usize, year: u32, record: usize) -> usize {
    covered!("sbE_9 polish second division");
    construct_nation_division(League(this), year, record, &POL_SECOND_DIVISION, || {})
}

/// Comparer for `construct_pol_second`: only the original runs (`compare_nation_division_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_pol_second(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POL_SECOND);
    compare_nation_division_ctor("construct_pol_second", League(this), year, record, &POL_SECOND_DIVISION, || o(this, year, record))
}

// ---------- sbE_10: the Polish First Division table, its second group and its final stage (pol_first.cpp) ----------

/// The seeding slots of the 16 clubs (by last season's place, the promoted clubs after the 12 that stayed): the first
/// eight slots are the first group's table, the other eight the second group's.
pub(crate) const POL_FIRST_SEEDS: [u8; 16] = [1, 4, 5, 8, 9, 12, 13, 16, 2, 3, 6, 7, 10, 11, 14, 15];

/// A Polish First Division club's seed: its last position (`club::LAST_POSITION`) when its last division
/// (`club::LAST_DIVISION`) was this league; a promoted club's position 1 or 2 becomes 15 or 16, 3 becomes 14 and 4
/// becomes 13; any other as it is.
pub(crate) unsafe fn polish_seed(club: Club, this: League) -> u8 {
    let p = read_u8(club.addr() + club::LAST_POSITION);
    if read_usize(club.addr() + club::LAST_DIVISION) == this.competition().addr() {
        return p;
    }
    match p {
        1 | 2 => p + 0xe,
        3 => 0xe,
        4 => 0xd,
        _ => p,
    }
}

/// The plan of the Polish First Division's club list: the clubs of `KEY_CLUB_COMP_POLISH_FIRST_DIVISION` in database
/// order (16-bit index), each in the first empty slot whose seed (`POL_FIRST_SEEDS`) is its own (`polish_seed`), or
/// else in the first empty slot; with no empty slot left, the club is left out.
pub(crate) unsafe fn polish_first_division_plan(this: League) -> [usize; 16] {
    let mut list = [0usize; 16];
    let mut i: i16 = 0;
    while (i as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(i as isize);
        let d = c.division().addr();
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_POLISH_FIRST_DIVISION) {
            let seed = polish_seed(c, this);
            let slot = (0..16).find(|&k| POL_FIRST_SEEDS[k] == seed && list[k] == 0).or_else(|| (0..16).find(|&k| list[k] == 0));
            if let Some(k) = slot {
                list[k] = c.addr(); // sbE_10: the club's seeding slot
            }
        }
        i = i.wrapping_add(1);
    }
    list
}

/// Rule: the Polish First Division's 16 clubs are seeded by last season's place into two groups of eight (slots 1, 4, 5,
/// 8, 9, 12, 13 and 16 in the first; the promoted clubs take places 13 to 16); the first group is this league's table;
/// TV pays 500,000 to each club.
///
/// `PolFirst::create_table()`: `league::CLUB_COUNT` = 8; the table (`exe::crt_malloc` of 0x1d8; none: the pol_first.cpp
/// (0xa78598) box at line 0x13b and 0); the old club list (`POL_FIRST_CLUB_LIST`) freed and a new one of 16 dwords
/// (`exe::crt_calloc`(16, 4); none: the box of line 0x146 and 0) filled as `polish_first_division_plan`; rows 0 to the
/// club count − 1 with the list's first clubs (League::init_table_row, thiscall(row, club, 0, 0), ret 0x10); the TV
/// money (League::pay_tv_rights, 0x7a120 to every club); 1. No prize fund.
/// Original: `PolFirst::create_table` (0x7c9450, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_create_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(8);
    let t = exe::crt_malloc(0x1d8);
    l.set_table(t);
    if t == 0 {
        show_error_at(0xa78598, 0x13b);
        return 0;
    }
    let old = read_usize(this + POL_FIRST_CLUB_LIST);
    if old != 0 {
        exe::crt_free(old);
    }
    let list = exe::crt_calloc(0x10, 4);
    write_usize(this + POL_FIRST_CLUB_LIST, list);
    if list == 0 {
        show_error_at(0xa78598, 0x146);
        return 0;
    }
    covered!("sbE_10 polish first division table");
    for (k, &c) in polish_first_division_plan(l).iter().enumerate() {
        write_usize(list + 4 * k, c);
    }
    let mut k: i16 = 0;
    while k < l.club_count() {
        exe::league_init_table_row(this, k as u16 as u32, read_usize(list + 4 * k as usize), 0, 0);
        k += 1;
    }
    eng_prm_pay_tv_rights(this, 0x7a120, 0); // sbE_10: the TV money of each club
    1
}

/// Comparer for `pol_first_create_table`: only the original runs (it allocates and pays the clubs), against the plan:
/// the club list and the first group's rows.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_FIRST_CREATE_TABLE);
    let l = League(this);
    let plan = polish_first_division_plan(l);
    let r = o(this);
    let list = read_usize(this + POL_FIRST_CLUB_LIST);
    let ok = r == 1 && list != 0 && (0..16).all(|k| read_usize(list + 4 * k) == plan[k])
        && (0..8).all(|k| read_usize(l.table() + k * league_table_row::SIZE) == plan[k]);
    SCOREBOARD.record(ok, || format!("pol_first_create_table({:#x}) original={} plan={:x?}", this, r, plan));
    r
}

/// Rule: the Polish First Division's second group of eight (the last eight of the seeded list) is stage 0, played home
/// and away with its own round table, and becomes the current stage.
///
/// `PolFirst::create_second_group_stage()`: the round table (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra,
/// 0)); the list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; none: the pol_first.cpp box at line 0x226 and nothing
/// else) with the clubs of `POL_FIRST_CLUB_LIST` from the ninth on; a League_Stage (`exe::crt_operator_new`(0xee);
/// League_Stage::League_Stage 0x68b100, thiscall, ret 0x58: this league, the club count, the list, 2 legs, the
/// competition, the round table and its rounds, the win, draw and category bytes, the tie-breaks, the places (the four
/// counts from `league::PROMOTED_COUNT`), the year, stage 0, the extra as its label, the importance, 1, 0, the rule bits
/// `league::LEAGUE_FLAGS`, −1, 0 and 2) into stage slot 0; none: the box of line 0x238; otherwise the list and the round
/// table freed and `league::CURRENT_STAGE` = 0. On the error paths the round table (and the list) are not freed (leaks
/// of the original).
/// Original: `PolFirst::create_second_group_stage` (0x7c9900, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_create_second_group_stage(this: usize) {
    let l = League(this);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 0, &mut rounds, &mut extra, 0);
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0xa78598, 0x226);
    }
    let mut k = 0i32;
    while k < l.club_count() as i32 {
        write_usize(list + 4 * k as usize, read_usize(read_usize(this + POL_FIRST_CLUB_LIST) + 0x20 + 4 * k as usize)); // sbE_10: the second eight
        k += 1;
    }
    covered!("sbE_10 polish second group stage");
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this, l.club_count() as u16 as u32, list, 2, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, this + league::PROMOTED_COUNT, l.year() as u16 as u32, 0, extra as u16 as u32, l.importance() as u32, 1, 0,
            l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages(), s);
    if s == 0 {
        return show_error_at(0xa78598, 0x238);
    }
    exe::crt_free(list);
    exe::crt_free(table);
    l.set_current_stage(0);
}

/// Comparer for `pol_first_create_second_group_stage`: only the original (it builds the stage); afterwards stage slot 0
/// must hold the last eight clubs of the list and be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_second_group_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_CREATE_SECOND_GROUP_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages());
    let list = read_usize(this + POL_FIRST_CLUB_LIST);
    let ok = s != 0 && League(s).club_count() == l.club_count() && l.current_stage() == 0
        && (0..l.club_count().max(0) as usize).all(|k| read_usize(League(s).table() + k * league_table_row::SIZE) == read_usize(list + 0x20 + 4 * k));
    SCOREBOARD.record(ok, || format!("pol_first_create_second_group_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// The row block of a Polish group's results carried into the final stage: the overall, home and away won, drawn and
/// lost counts and goals (the played counts start again; the points are halved, `carry_halved_row`).
const POLISH_CARRIED_BYTES: [usize; 9] = [league_table_row::WON, league_table_row::HOME_WON, league_table_row::AWAY_WON,
    league_table_row::DRAWN, league_table_row::HOME_DRAWN, league_table_row::AWAY_DRAWN, league_table_row::LOST, league_table_row::HOME_LOST, league_table_row::AWAY_LOST];
const POLISH_CARRIED_WORDS: [usize; 6] = [league_table_row::GOALS_FOR, league_table_row::HOME_GOALS_FOR, league_table_row::AWAY_GOALS_FOR,
    league_table_row::GOALS_AGAINST, league_table_row::HOME_GOALS_AGAINST, league_table_row::AWAY_GOALS_AGAINST];

/// Carries a group row (`from`) into a final stage row (`to`): the points and the home points halved, rounding up
/// ((x + 1) / 2, toward zero), the away points their difference (16 bits); the won, drawn and lost counts and the goals
/// copied.
unsafe fn carry_halved_row(to: usize, from: usize) {
    let half = |x: i16| ((x as i32 + 1) / 2) as i16;
    let points = half(read_i16(from + league_table_row::POINTS));
    write_i16(to + league_table_row::POINTS, points); // sbE_10: half the points
    let home = half(read_i16(from + league_table_row::HOME_POINTS));
    write_i16(to + league_table_row::HOME_POINTS, home);
    write_i16(to + league_table_row::AWAY_POINTS, read_i16(to + league_table_row::POINTS).wrapping_sub(home));
    for &o in &POLISH_CARRIED_BYTES {
        write_u8(to + o, read_u8(from + o));
    }
    for &o in &POLISH_CARRIED_WORDS {
        write_u16(to + o, read_u16(from + o));
    }
}

/// The League_Stage of an eight-club group of the Polish final stage, built only for what its constructor does and
/// destroyed at once (virtual 0 with 1): the round table of stage 1 (virtual `comp_vtable::CREATE_SCHEDULE`(1, &rounds,
/// &extra, 0)), 8 clubs from `clubs`, 2 legs, the tie-breaks, the places (from `league::PROMOTED_COUNT`), stage 1, the
/// extra as its label, importance 0x14, 1, 0, rule bits 3, −1, 0 and 2. Returns the round table.
unsafe fn polish_final_group_pass(l: League, clubs: usize) -> usize {
    let this = l.addr();
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 1, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xee);
    if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        let s = ctor(p, this, 8, clubs, 2, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, this + league::PROMOTED_COUNT, l.year() as u16 as u32, 1, extra as u16 as u32, 0x14, 1, 0, 3, -1, 0, 2);
        if s != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(s)));
            destroy(s, 1);
        }
    }
    table
}

/// Rule: the Polish final stage: the top four of each group go to the championship group and the other four of each to
/// the relegation group, all in one table of 16 that carries half their points and their results; the two groups of
/// eight also get their own rounds.
///
/// `PolFirst::create_final_stage()`: the list (`exe::crt_malloc` of 0x40; none: the pol_first.cpp box at line 0x277 and
/// nothing else) with rows 0 to 3 of this league (the first group) and of stage 0 (the second), alternating, then rows 4
/// to 7 the same way; the clubs of rows 0 to 3 get the record of `KEY_CLUB_COMP_IRISH_GROUP_A` (0x9cf814, so named in
/// the keys) and those of rows 4 to 7 that of `KEY_CLUB_COMP_IRISH_GROUP_B` (0x9cf818) in `club::RESERVE_DIVISION`. A
/// League_Stage of 16 (`exe::crt_operator_new`(0xee); 0x68b100: this league, 16 clubs, the list, 2 legs, the competition,
/// no round table and 0 rounds, the win, draw and category bytes, the tie-breaks, the places (0, 0, 2, 2), the year,
/// stage 1, label 0, importance 0x14, 1, 0, rule bits 3, 0xe, the prize fund of the share 0x11170 (League::calc_prize_fund,
/// computed only when the new succeeded) and prize mode 1) into stage slot 1 (unchecked); each of its rows gets the
/// club's row from this league (League::find_club_row(club, 0)) or else from stage 0 carried in (`carry_halved_row`);
/// its `league::CUSTOM_COMPARE` = `pol_first_compare_championship_group_first` (0x7ca450) and its order sorted
/// (League::sort_table(0)); `league::CURRENT_STAGE` = 1; then `polish_final_group_pass` for the first eight (its round
/// table freed) and for the last eight (its round table not freed: a leak of the original).
/// Defects of the original: the group mark overwrites the clubs' reserve division; the list is not freed.
/// Original: `PolFirst::create_final_stage` (0x7c9b60, pol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_first_create_final_stage(this: usize) {
    let l = League(this);
    let list = exe::crt_malloc(0x40);
    if list == 0 {
        return show_error_at(0xa78598, 0x277);
    }
    let second = League(read_usize(l.stages()));
    let mut n = 0usize;
    for (rows, key) in [(0..4usize, KEY_CLUB_COMP_IRISH_GROUP_A), (4..8, KEY_CLUB_COMP_IRISH_GROUP_B)] {
        for k in rows {
            for group in [l, second] {
                let club = read_usize(group.table() + k * league_table_row::SIZE);
                write_usize(list + 4 * n, club);
                n += 1;
            }
            for group in [l, second] {
                write_usize(read_usize(group.table() + k * league_table_row::SIZE) + club::RESERVE_DIVISION, comp_record_of(key)); // sbE_10: the final stage group
            }
        }
    }
    covered!("sbE_10 polish final stage");
    let places: [u8; 4] = [0, 0, 2, 2];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let fund = exe::league_calc_prize_fund(this, 0x11170);
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this, 0x10, list, 2, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32, l.match_category() as u32,
            this + league::TIEBREAKS, places.as_ptr() as usize, l.year() as u16 as u32, 1, 0, 0x14, 1, 0, 3, 0xe, fund as u32, 1)
    } else {
        0
    };
    write_usize(l.stages() + 4, s);
    let fin = League(s);
    let mut k = 0i32;
    while k < fin.club_count() as i32 {
        let to = fin.table() + k as usize * league_table_row::SIZE;
        let club = read_usize(to);
        let mut from = exe::league_find_club_row(this, club, 0);
        if from == 0 {
            from = exe::league_find_club_row(second, club, 0);
        }
        if from != 0 {
            carry_halved_row(to, from);
        }
        k += 1;
    }
    write_usize(s + league::CUSTOM_COMPARE, 0x7ca450);
    exe::league_sort_table(s, 0);
    l.set_current_stage(1);
    exe::crt_free(polish_final_group_pass(l, list));
    polish_final_group_pass(l, list + 0x20);
}

/// Comparer for `pol_first_create_final_stage`: only the original (it builds and destroys stages); afterwards stage slot
/// 1 must hold the 16 clubs with the championship-group order, and 1 be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_pol_first_create_final_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POL_FIRST_CREATE_FINAL_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4);
    let ok = s != 0 && League(s).club_count() == 0x10 && read_usize(s + league::CUSTOM_COMPARE) == 0x7ca450 && l.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("pol_first_create_final_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

// ---------- sbE_8: the Russian First Division and Premier League schedules (rus_first.cpp, rus_prm.cpp) ----------

/// Writes the dates of every round of `table` (Date by `exe::league_round_set_date`, cdecl) and then, in a second pass,
/// an empty TV slot list (the terminator, `exe::league_round_set_match_slot`(t, k, 0, −1, −1, −1, 0)) in rounds 0 to
/// `slots` − 1: the order of the Russian schedules (all the dates first).
pub(crate) unsafe fn write_dates_then_empty_slots(t: usize, year: u32, table: &[FraThirdLeagueRound], slots: i32) {
    for (k, &(day, month, years, week, code, _)) in table.iter().enumerate() {
        exe::league_round_set_date(t, k as i32, day as i32, month as i32, years as i32, week as i32, code as i32, year, 0);
    }
    for k in 0..slots {
        exe::league_round_set_match_slot(t, k, 0, -1, -1, -1, 0);
    }
}

/// Rule: the Russian First Division schedule: 36 rounds from 1 April to 1 November, about every six days with many
/// midweek rounds; no TV slots. Only the main stage.
///
/// `RusFirst::create_schedule(stage, &rounds, &extra, &is_league)`: at −1 is_league (if asked) = 1, rounds = 36, extra
/// = 0, the table of 36 × 0x41 bytes (`exe::crt_malloc`; none: the rus_first.cpp (0xa7ac8c) box at line 0xaa and 0),
/// `write_dates_then_empty_slots`. Any other stage: 0, nothing written.
/// Original: `RusFirst::create_schedule` (0x7ea220, rus_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rus_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0x24;
    *extra = 0;
    let t = exe::crt_malloc(0x24 * 0x41);
    if t == 0 {
        show_error_at(0xa7ac8c, 0xaa);
        return 0;
    }
    covered!("sbE_8 russian first division schedule");
    write_dates_then_empty_slots(t, (League(this).year() as u16) as u32, &RUS_FIRST_ROUNDS, 0x24);
    t
}

/// Comparer for `rus_first_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_rus_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_RUS_FIRST_CREATE_SCHEDULE);
    compare_staged_schedule("rus_first_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, lg| rus_first_create_schedule(this, stage, r, e, lg))
}

/// True when Russia plays at the finals this season: with the competition table (`G_COMP_OBJECT_TABLE`), the World
/// Cup (`KEY_CLUB_COMP_FIFA_WORLD_CUP`) or else the European Championship
/// (`KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`) object exists and includes (Comp::includes_club
/// `exe::comp_includes_club`, thiscall, ret 4, the byte) Russia's national side (`exe::database_get_national_team` of the
/// nation record of `KEY_NATION_RUSSIA`, cdecl).
pub(crate) unsafe fn russia_at_finals() -> bool {
    let table = read_usize(G_COMP_OBJECT_TABLE);
    if table == 0 {
        return false;
    }
    let russia = || exe::database_get_national_team(read_usize(G_NATION_TABLE) + read_usize(KEY_NATION_RUSSIA).wrapping_mul(nation::SIZE));
    [KEY_CLUB_COMP_FIFA_WORLD_CUP, KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP].iter().any(|&key| {
        let finals = read_usize(table + 4 * read_usize(key));
        finals != 0 && exe::comp_includes_club(finals, russia()) != 0
    })
}

/// The Russian Premier League's play-off pair count (a byte; written by RusPrm::create_title_playoff_stage 0x7eba90).
pub(crate) const RUS_PRM_PLAY_OFF_PAIRS: usize = 0xee;

/// The Russian title play-off (stage 0): one single-leg round drawn on 13 November and played on 18 November; the team,
/// tie and entrant counts come from the play-off pair count (`rus_prm_title_play_off_round`).
pub(crate) const RUS_PRM_TITLE_PLAY_OFF_ROUND: EngCcCupCupRound = cql10r((0xd, 0xa, 0, 0), (0x12, 0xa, 0, 5, 1, 0), 0xa0, (0, 0x203, 0), 5, (0, 0, 0, 0), (0, 1, 0), (0, 0, 0));

/// The title play-off round with p = `RUS_PRM_PLAY_OFF_PAIRS` (a signed byte, 16-bit arithmetic): 2p teams, p ties and 2p
/// new entrants.
pub(crate) unsafe fn rus_prm_title_play_off_round(this: League) -> EngCcCupCupRound {
    let p = read_i8(this.addr() + RUS_PRM_PLAY_OFF_PAIRS) as i16;
    let mut r = RUS_PRM_TITLE_PLAY_OFF_ROUND;
    r.teams = ((p << 1) as u16, p as u16, (p << 1) as u16, 0);
    r
}

/// Rule: the Russian Premier League schedule: the season (the main stage) in 30 rounds from 25 March to 12 November;
/// when Russia plays at the World Cup or the European Championship, other dates with midweek rounds and a break from
/// 31 May to 22 July; no TV slots. The title play-off (stage 0, two clubs tied at the top) a single-leg round on 18
/// November.
///
/// `RusPrm::create_schedule(stage, &rounds, &extra, &is_league)`: at −1 is_league (if asked) = 1, rounds = 30, extra =
/// 0, the table of 30 × 0x41 bytes (`exe::crt_malloc`; none: the rus_prm.cpp (0xa7acc8) box at line 0xaa and 0); the
/// dates (`russia_at_finals`: the finals dates, otherwise the usual ones) and the empty slots of the 30 rounds
/// (`write_dates_then_empty_slots`; the box of line 0xfc is never reached). At 0: is_league = 0, rounds = 1, extra = 0,
/// the table of 0x68 bytes (the box at line 0x10f) with `rus_prm_title_play_off_round` (`write_play_off_round`). Any
/// other stage: 0, nothing written.
/// Defect of the original: the finals dates are 31 (round 30 on 12 November), written past the end of the 30-round table
/// (a heap overflow of the round record at index 30); the copy reserves room for it (correction, 24/11/2026).
/// Original: `RusPrm::create_schedule` (0x7ead50, rus_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rus_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    match stage as u8 {
        0xff => {
            if !league.is_null() {
                *league = 1;
            }
            *rounds = 0x1e;
            *extra = 0;
            let finals = russia_at_finals();
            // correction of the original (24/11/2026, Lucas): with Russia at the finals the 31 dates are written into a
            // 30-round table (a heap overflow of one round record); the copy reserves the 31st (docs/DEFEITOS_DO_ORIGINAL.md)
            let t = exe::crt_malloc(if finals { 0x1f * 0x41 } else { 0x1e * 0x41 });
            if t == 0 {
                show_error_at(0xa7acc8, 0xaa);
                return 0;
            }
            let table: &[FraThirdLeagueRound] = if finals { &RUS_PRM_FINALS_ROUNDS } else { &RUS_PRM_ROUNDS }; // sbE_8: the finals dates
            covered!("sbE_8 russian premier league schedule");
            write_dates_then_empty_slots(t, (l.year() as u16) as u32, table, 0x1e);
            t
        }
        0 => {
            if !league.is_null() {
                *league = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa7acc8, 0x10f);
                return 0;
            }
            covered!("sbE_8 russian title play-off round");
            write_play_off_round(l, t, 0, &rus_prm_title_play_off_round(l));
            t
        }
        _ => 0,
    }
}

/// Comparer for `rus_prm_create_schedule`: side by side (`compare_staged_schedule`; the season as league rounds, the
/// play-off as cup rounds); with Russia at the finals only the original (its table overflow is not done twice).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_RUS_PRM_CREATE_SCHEDULE);
    if stage as u8 == 0xff && russia_at_finals() {
        return o(this, stage, rounds, extra, league);
    }
    let kind = if stage as u8 == 0 { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("rus_prm_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, lg| rus_prm_create_schedule(this, stage, r, e, lg))
}

/// The Russian First Division: 36 rounds (date; the TV slots are written apart, empty).
pub(crate) const RUS_FIRST_ROUNDS: [FraThirdLeagueRound; 36] = [
    (1, 3, 0, 6, 1, &[(-1, -1, -1)]), // 0: 1 Apr
    (7, 3, 0, 5, 1, &[(-1, -1, -1)]), // 1: 7 Apr
    (14, 3, 0, 5, 1, &[(-1, -1, -1)]), // 2: 14 Apr
    (20, 3, 0, 4, 2, &[(-1, -1, -1)]), // 3: 20 Apr
    (26, 3, 0, 3, 2, &[(-1, -1, -1)]), // 4: 26 Apr
    (2, 4, 0, 2, 2, &[(-1, -1, -1)]), // 5: 2 May
    (8, 4, 0, 1, 2, &[(-1, -1, -1)]), // 6: 8 May
    (14, 4, 0, 0, 2, &[(-1, -1, -1)]), // 7: 14 May
    (20, 4, 0, 6, 1, &[(-1, -1, -1)]), // 8: 20 May
    (26, 4, 0, 5, 1, &[(-1, -1, -1)]), // 9: 26 May
    (1, 5, 0, 4, 2, &[(-1, -1, -1)]), // 10: 1 Jun
    (7, 5, 0, 3, 2, &[(-1, -1, -1)]), // 11: 7 Jun
    (13, 5, 0, 2, 2, &[(-1, -1, -1)]), // 12: 13 Jun
    (19, 5, 0, 1, 2, &[(-1, -1, -1)]), // 13: 19 Jun
    (25, 5, 0, 0, 2, &[(-1, -1, -1)]), // 14: 25 Jun
    (4, 6, 0, 2, 2, &[(-1, -1, -1)]), // 15: 4 Jul
    (10, 6, 0, 1, 2, &[(-1, -1, -1)]), // 16: 10 Jul
    (14, 6, 0, 5, 1, &[(-1, -1, -1)]), // 17: 14 Jul
    (25, 6, 0, 2, 2, &[(-1, -1, -1)]), // 18: 25 Jul
    (31, 6, 0, 1, 2, &[(-1, -1, -1)]), // 19: 31 Jul
    (6, 7, 0, 0, 2, &[(-1, -1, -1)]), // 20: 6 Aug
    (12, 7, 0, 6, 1, &[(-1, -1, -1)]), // 21: 12 Aug
    (18, 7, 0, 5, 1, &[(-1, -1, -1)]), // 22: 18 Aug
    (24, 7, 0, 4, 2, &[(-1, -1, -1)]), // 23: 24 Aug
    (30, 7, 0, 3, 2, &[(-1, -1, -1)]), // 24: 30 Aug
    (5, 8, 0, 2, 2, &[(-1, -1, -1)]), // 25: 5 Sep
    (9, 8, 0, 6, 1, &[(-1, -1, -1)]), // 26: 9 Sep
    (13, 8, 0, 3, 2, &[(-1, -1, -1)]), // 27: 13 Sep
    (19, 8, 0, 2, 2, &[(-1, -1, -1)]), // 28: 19 Sep
    (25, 8, 0, 1, 2, &[(-1, -1, -1)]), // 29: 25 Sep
    (1, 9, 0, 0, 2, &[(-1, -1, -1)]), // 30: 1 Oct
    (7, 9, 0, 6, 1, &[(-1, -1, -1)]), // 31: 7 Oct
    (13, 9, 0, 5, 1, &[(-1, -1, -1)]), // 32: 13 Oct
    (20, 9, 0, 5, 1, &[(-1, -1, -1)]), // 33: 20 Oct
    (26, 9, 0, 4, 2, &[(-1, -1, -1)]), // 34: 26 Oct
    (1, 10, 0, 3, 2, &[(-1, -1, -1)]), // 35: 1 Nov
];

/// The Russian Premier League: 30 rounds (date; the slots apart).
pub(crate) const RUS_PRM_ROUNDS: [FraThirdLeagueRound; 30] = [
    (25, 2, 0, 5, 1, &[(-1, -1, -1)]), // 0: 25 Mar
    (1, 3, 0, 5, 1, &[(-1, -1, -1)]), // 1: 1 Apr
    (8, 3, 0, 5, 1, &[(-1, -1, -1)]), // 2: 8 Apr
    (15, 3, 0, 5, 1, &[(-1, -1, -1)]), // 3: 15 Apr
    (22, 3, 0, 5, 1, &[(-1, -1, -1)]), // 4: 22 Apr
    (30, 3, 0, 6, 1, &[(-1, -1, -1)]), // 5: 30 Apr
    (7, 4, 0, 6, 1, &[(-1, -1, -1)]), // 6: 7 May
    (13, 4, 0, 5, 1, &[(-1, -1, -1)]), // 7: 13 May
    (17, 4, 0, 2, 2, &[(-1, -1, -1)]), // 8: 17 May
    (26, 4, 0, 6, 1, &[(-1, -1, -1)]), // 9: 26 May
    (8, 5, 0, 3, 2, &[(-1, -1, -1)]), // 10: 8 Jun
    (12, 5, 0, 0, 2, &[(-1, -1, -1)]), // 11: 12 Jun
    (18, 5, 0, 6, 1, &[(-1, -1, -1)]), // 12: 18 Jun
    (23, 5, 0, 6, 1, &[(-1, -1, -1)]), // 13: 23 Jun
    (27, 5, 0, 1, 2, &[(-1, -1, -1)]), // 14: 27 Jun
    (8, 6, 0, 5, 1, &[(-1, -1, -1)]), // 15: 8 Jul
    (15, 6, 0, 5, 1, &[(-1, -1, -1)]), // 16: 15 Jul
    (22, 6, 0, 5, 1, &[(-1, -1, -1)]), // 17: 22 Jul
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 18: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 19: 5 Aug
    (13, 7, 0, 6, 1, &[(-1, -1, -1)]), // 20: 13 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 21: 19 Aug
    (27, 7, 0, 6, 1, &[(-1, -1, -1)]), // 22: 27 Aug
    (6, 8, 0, 2, 2, &[(-1, -1, -1)]), // 23: 6 Sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 24: 23 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]), // 25: 1 Oct
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 26: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 27: 21 Oct
    (5, 10, 0, 6, 1, &[(-1, -1, -1)]), // 28: 5 Nov
    (12, 10, 0, 6, 1, &[(-1, -1, -1)]), // 29: 12 Nov
];

/// The Russian Premier League with Russia at the finals: 31 dates for 30 rounds (the last past the table; the slots apart).
pub(crate) const RUS_PRM_FINALS_ROUNDS: [FraThirdLeagueRound; 31] = [
    (25, 2, 0, 5, 1, &[(-1, -1, -1)]), // 0: 25 Mar
    (1, 3, 0, 5, 1, &[(-1, -1, -1)]), // 1: 1 Apr
    (8, 3, 0, 5, 1, &[(-1, -1, -1)]), // 2: 8 Apr
    (12, 3, 0, 2, 2, &[(-1, -1, -1)]), // 3: 12 Apr
    (15, 3, 0, 5, 1, &[(-1, -1, -1)]), // 4: 15 Apr
    (22, 3, 0, 5, 1, &[(-1, -1, -1)]), // 5: 22 Apr
    (26, 3, 0, 2, 2, &[(-1, -1, -1)]), // 6: 26 Apr
    (30, 3, 0, 6, 1, &[(-1, -1, -1)]), // 7: 30 Apr
    (7, 4, 0, 6, 1, &[(-1, -1, -1)]), // 8: 7 May
    (13, 4, 0, 5, 1, &[(-1, -1, -1)]), // 9: 13 May
    (17, 4, 0, 2, 2, &[(-1, -1, -1)]), // 10: 17 May
    (20, 4, 0, 5, 1, &[(-1, -1, -1)]), // 11: 20 May
    (28, 4, 0, 6, 1, &[(-1, -1, -1)]), // 12: 28 May
    (31, 4, 0, 2, 2, &[(-1, -1, -1)]), // 13: 31 May
    (22, 6, 0, 5, 1, &[(-1, -1, -1)]), // 14: 22 Jul
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 15: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 16: 5 Aug
    (9, 7, 0, 2, 2, &[(-1, -1, -1)]), // 17: 9 Aug
    (13, 7, 0, 6, 1, &[(-1, -1, -1)]), // 18: 13 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 19: 19 Aug
    (27, 7, 0, 6, 1, &[(-1, -1, -1)]), // 20: 27 Aug
    (30, 7, 0, 2, 2, &[(-1, -1, -1)]), // 21: 30 Aug
    (6, 8, 0, 2, 2, &[(-1, -1, -1)]), // 22: 6 Sep
    (20, 8, 0, 2, 2, &[(-1, -1, -1)]), // 23: 20 Sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 24: 23 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]), // 25: 1 Oct
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 26: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 27: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 28: 28 Oct
    (5, 10, 0, 6, 1, &[(-1, -1, -1)]), // 29: 5 Nov
    (12, 10, 0, 6, 1, &[]), // 30: 12 Nov
];

// ---------- rx12_11: the Greek awards: the object, its ten awards and their day (award/greece_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\greece_awards.cpp" (the error box).
const GREECE_AWARDS_CPP: usize = 0x9cdb90;
/// `GreeceAwards::init_awards(file)` (0x5ec8e0, thiscall, ret 4), through its hook.
const FN_GREECE_AWARDS_INIT: usize = 0x5ec8e0;

/// The Greek awards' class: the vtable 0x96b770, Greece (`KEY_NATION_GREECE`), nation id 0x16, type 1, no month
/// ratings.
const GREECE_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96b770, nation_key: Some(KEY_NATION_GREECE), nation_id: 0x16, kind: 1, month_ratings: None };

/// The two Greek divisions in award order: the competition key and the first award of its block (the team of the
/// week, then the player, the manager and the top goalscorer of the year).
const GREECE_DIVISIONS: [(usize, usize); 2] = [(KEY_CLUB_COMP_GREEK_PREMIER_DIVISION, 2), (KEY_CLUB_COMP_GREEK_SECOND_DIVISION, 6)];

/// Builds the Greek awards (`nation_awards_construct` with `GREECE_AWARDS`): the saved awards with a file, else
/// `GreeceAwards::init_awards(file)`. Returns this.
/// Original: `GreeceAwards::GreeceAwards` (0x5ec850, greece_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn greece_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &GREECE_AWARDS, file, core::mem::transmute(FN_GREECE_AWARDS_INIT))
}

/// Builds the ten Greek awards (`nation_awards_build`, the error box at line 0x68), kind 1, no scope: the Greek player
/// and the foreign player of the year (national and world reputations 4000/2000, no competition); then for each
/// division (`GREECE_DIVISIONS`) the team of the week (team award, 0/0, span 1, mode 0), the player, the manager (not
/// for players) and the top goalscorer (option 1) of the year, 2000/1000 in the Premier Division and 1000/500 in the
/// Second.
/// Original: `GreeceAwards::init_awards` (0x5ec8e0, greece_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn greece_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_GREEK_PREMIER_DIVISION), k(KEY_CLUB_COMP_GREEK_SECOND_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, players]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 0, f, 1]);
    let specs = [
        year(0, KEY_STAFF_COMP_GREEK_PLAYER_OF_THE_YEAR, 4000, 2000, u32::MAX, 0, 1), // rx12_11: the player of the year
        year(1, KEY_STAFF_COMP_GREEK_FOREIGN_PLAYER_OF_THE_YEAR, 4000, 2000, u32::MAX, 0, 1),
        team(2, KEY_STAFF_COMP_GREEK_PREMIER_DIVISION_TEAM_OF_THE_WEEK, d1),
        year(3, KEY_STAFF_COMP_GREEK_PREMIER_DIVISION_PLAYER_OF_THE_YEA, 2000, 1000, d1, 0, 1),
        year(4, KEY_STAFF_COMP_GREEK_PREMIER_DIVISION_MANAGER_OF_THE_YE, 2000, 1000, d1, 0, 0),
        year(5, KEY_STAFF_COMP_GREEK_PREMIER_DIVISION_TOP_GOALSCORER, 2000, 1000, d1, 1, 1),
        team(6, KEY_STAFF_COMP_GREEK_SECOND_DIVISION_TEAM_OF_THE_WEEK, d2),
        year(7, KEY_STAFF_COMP_GREEK_SECOND_DIVISION_PLAYER_OF_THE_YEAR, 1000, 500, d2, 0, 1),
        year(8, KEY_STAFF_COMP_GREEK_SECOND_DIVISION_MANAGER_OF_THE_YEA, 1000, 500, d2, 0, 0),
        year(9, KEY_STAFF_COMP_GREEK_SECOND_DIVISION_TOP_GOALSCORER, 1000, 500, d2, 1, 1),
    ];
    covered!("rx12_11 greek awards built");
    nation_awards_build(this, &specs, GREECE_AWARDS_CPP, 0x68);
}

/// The player of the year of `award` from the award manager's world year ratings (+0x10, the players above 2000 of
/// reputation; `NationAwards::award_player_of_year_from_ratings`) with the seven filters as the nation passes them.
unsafe fn award_player_of_year_from_world_ratings(this: usize, today: usize, award: usize, filters: [i32; 7]) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, i32, i32, i32, i32, i32, i32) = core::mem::transmute(FN_NATION_AWARDS_PLAYER_OF_YEAR_FROM_RATINGS);
    let [a, b, c, d, e, g, h] = filters;
    f(this, today, award, read_usize(read_usize(G_AWARD_MANAGER) + 0x10), a, b, c, d, e, g, h) // the world year ratings
}

/// The Greek awards' day: on 30 May (`awards_day_is`, month index 4), the Greek player of the year (award 0) from the
/// award manager's world year ratings (`award_player_of_year_from_world_ratings`) and the foreign player of the year
/// (award 1) from the year ratings' top three (`award_top_three_from_ratings`), both with the filters as the original
/// passes them; then for each division (`GREECE_DIVISIONS`) from its season statistics the player of the year
/// (statistic 0x11), the manager of the year and the top goalscorer (statistic 2); then, every day, the base daily
/// update.
/// Original: `GreeceAwards::daily_update` (0x5ecd30, greece_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn greece_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x1e, 4) { // rx12_11: 30 May
        covered!("rx12_11 greek awards day");
        let gre = read_i32(KEY_NATION_GREECE);
        award_player_of_year_from_world_ratings(this, today, nation_award(this, 0), [gre, -1, -1, -1, -1, 0, -1]);
        award_top_three_from_ratings(this, today, nation_award(this, 1), [gre, -1, gre, -1, -1, 0, 0x11]); // rx12_11: the foreign player
        for (comp, first) in GREECE_DIVISIONS {
            award_player_of_year(this, comp, today, nation_award(this, first + 1), [-1, 0, 0x11, -1, -1, -1, -1]); // rx12_11: the division player
            award_manager_of_year(this, today, nation_award(this, first + 2), comp);
            award_player_of_year(this, comp, today, nation_award(this, first + 3), [-1, 0, 2, -1, -1, -1, -1]);
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_greece_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_GREECE_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &GREECE_AWARDS, 10, "greece_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_greece_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_GREECE_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "greece_awards_init");
}

/// Comparer for `greece_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_greece_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_GREECE_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_12: the Croatian awards: the object, its nine awards and their day (award/croatia_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\croatia_awards.cpp" (the error box).
const CROATIA_AWARDS_CPP: usize = 0x9b5538;
/// `CroatiaAwards::init_awards(file)` (0x517fa0, thiscall, ret 4), through its hook.
const FN_CROATIA_AWARDS_INIT: usize = 0x517fa0;

/// The Croatian awards' class: the vtable 0x969380, Croatia (`KEY_NATION_CROATIA`), nation id 0x17, type 1, no month
/// ratings.
const CROATIA_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x969380, nation_key: Some(KEY_NATION_CROATIA), nation_id: 0x17, kind: 1, month_ratings: None };

/// The three Croatian divisions in award order: the competition key and the first award of its block (the team of the
/// week, then the player of the year and the top goalscorer).
const CROATIA_DIVISIONS: [(usize, usize); 3] = [(KEY_CLUB_COMP_CROATIAN_FIRST_DIVISION_9CF8A4, 0), (KEY_CLUB_COMP_CROATIAN_SECOND_DIVISION_NORTH, 3),
    (KEY_CLUB_COMP_CROATIAN_SECOND_DIVISION_SOUTH, 6)];

/// Builds the Croatian awards (`nation_awards_construct` with `CROATIA_AWARDS`): the saved awards with a file, else
/// `CroatiaAwards::init_awards(file)`. Returns this.
/// Original: `CroatiaAwards::CroatiaAwards` (0x517f10, croatia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn croatia_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &CROATIA_AWARDS, file, core::mem::transmute(FN_CROATIA_AWARDS_INIT))
}

/// Builds the nine Croatian awards (`nation_awards_build`, the error box at line 0x68), kind 1, no scope: for each
/// division (`CROATIA_DIVISIONS`) the team of the week (team award, 0/0, span 1, mode 2), the player of the year and
/// the top goalscorer (option 1): the First Division's at national and world reputations 1500/800 and 1200/600, the
/// Second Division North's and South's at 700/400.
/// Original: `CroatiaAwards::init_awards` (0x517fa0, croatia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn croatia_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2, d3) = (k(KEY_CLUB_COMP_CROATIAN_FIRST_DIVISION_9CF8A4), k(KEY_CLUB_COMP_CROATIAN_SECOND_DIVISION_NORTH), k(KEY_CLUB_COMP_CROATIAN_SECOND_DIVISION_SOUTH));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, 1]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 2, f, 1]);
    let specs = [
        team(0, KEY_STAFF_COMP_CROATIAN_FIRST_DIVISION_TEAM_OF_THE_WEEK, d1),
        year(1, KEY_STAFF_COMP_CROATIAN_FIRST_DIVISION_PLAYER_OF_THE_YE, 1500, 800, d1, 0), // rx12_12: the player of the year
        year(2, KEY_STAFF_COMP_CROATIAN_FIRST_DIVISION_TOP_GOALSCORER, 1200, 600, d1, 1),
        team(3, KEY_STAFF_COMP_CROATIAN_SECOND_DIVISION_A_TEAM_OF_THE_W, d2),
        year(4, KEY_STAFF_COMP_CROATIAN_SECOND_DIVISION_A_PLAYER_OF_THE, 700, 400, d2, 0),
        year(5, KEY_STAFF_COMP_CROATIAN_SECOND_DIVISION_A_TOP_GOALSCORE, 700, 400, d2, 1),
        team(6, KEY_STAFF_COMP_CROATIAN_SECOND_DIVISION_B_TEAM_OF_THE_W, d3),
        year(7, KEY_STAFF_COMP_CROATIAN_SECOND_DIVISION_B_PLAYER_OF_THE, 700, 400, d3, 0),
        year(8, KEY_STAFF_COMP_CROATIAN_SECOND_DIVISION_B_TOP_GOALSCORE, 700, 400, d3, 1),
    ];
    covered!("rx12_12 croatian awards built");
    nation_awards_build(this, &specs, CROATIA_AWARDS_CPP, 0x68);
}

/// The Croatian awards' day: on 30 May (`awards_day_is`, month index 4), for each division (`CROATIA_DIVISIONS`) from
/// its season statistics (`award_player_of_year`), the player of the year (statistic 0x11) and the top goalscorer
/// (statistic 2); then, every day, the base daily update.
/// Original: `CroatiaAwards::daily_update` (0x5183a0, croatia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn croatia_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x1e, 4) { // rx12_12: 30 May
        covered!("rx12_12 croatian awards day");
        for (comp, first) in CROATIA_DIVISIONS {
            award_player_of_year(this, comp, today, nation_award(this, first + 1), [-1, 0, 0x11, -1, -1, -1, -1]); // rx12_12: the player of the year
            award_player_of_year(this, comp, today, nation_award(this, first + 2), [-1, 0, 2, -1, -1, -1, -1]);
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_croatia_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_CROATIA_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &CROATIA_AWARDS, 9, "croatia_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_croatia_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CROATIA_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "croatia_awards_init");
}

/// Comparer for `croatia_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_croatia_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CROATIA_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_13: the Greek and Croatian teams of the week (award/greece_awards.cpp, croatia_awards.cpp) ----------

/// Builds the team of the week of a Greek team award: only for the two divisions' teams of the week (awards 2 and 6 of
/// the table).
/// Original: `GreeceAwards::update_team_of_the_week` (0x5ece90, greece_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn greece_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &[2, 6]); // rx12_13: the Greek teams of the week
}

/// Builds the team of the week of a Croatian team award: only for the three divisions' teams of the week (awards 0, 3
/// and 6).
/// Original: `CroatiaAwards::update_team_of_the_week` (0x5184d0, croatia_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn croatia_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &[0, 3, 6]); // rx12_13: the Croatian teams of the week
}

/// Comparer for `greece_awards_team_of_the_week`: the team of the week cannot be built twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_greece_awards_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_GREECE_AWARDS_TEAM_OF_THE_WEEK)(this, award)
}

/// Comparer for `croatia_awards_team_of_the_week`: only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_croatia_awards_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CROATIA_AWARDS_TEAM_OF_THE_WEEK)(this, award)
}
