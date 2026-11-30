// ---------- sx18_12: the Belgian league ruling body (constructor and card rules) and the Belgian cup body's constructor (ruling_body/rb_belgium_league.cpp, rb_belgium_cup.cpp) ----------

/// The Belgian league ruling body: vtable 0x96ea74, record slot 0, rule set 4, ban scale 5, Belgium in Europe, league
/// rule 4, cup rule 5, the European rule 1.
pub(crate) const BELGIUM_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea74, record_slot: 0, rule_set: 4, scale: 5,
    nation: Some(KEY_NATION_BELGIUM), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 4, cup_rule: 5, continental_rule: 1 };

/// The Belgian cup ruling body: vtable 0x96ea54, record slot 1, rule set 5, ban scale 5, Belgium in Europe, league rule
/// 4, cup rule 5, the European rule 1.
pub(crate) const BELGIUM_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea54, record_slot: 1, rule_set: 5, scale: 5,
    nation: Some(KEY_NATION_BELGIUM), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 4, cup_rule: 5, continental_rule: 1 };

/// Builds the Belgian league ruling body (`ruling_body_class_construct` with `BELGIUM_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbBelgiumLeague::RbBelgiumLeague` (0x7dbca0, rb_belgium_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_belgium_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_12 belgian league body built");
    ruling_body_class_construct(this, file, &BELGIUM_LEAGUE_RULING_BODY)
}

/// The Belgian league card rules' verdict. A red card (exactly one) queues a points ban (`pending_points_ban`) from
/// the 15th of this month (of the next when today is past it); only a red after a booking in the match bans on the
/// spot, for one match (reason 2, amount 1). A booking adds one to the entry's count and every third one bans for one
/// more match (reason 1, amount 3). The ban starts today, under the league rule set alone.
pub(crate) unsafe fn belgium_league_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [BELGIUM_LEAGUE_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_12 belgian league red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || day_of_this_or_next_month(0xf)));
        if row.yellow_cards() != 0 { // sx18_12: only the second booking's red bans on the spot
            matches = 1;
            reason = 2;
            amount = 1;
        }
    }
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 == 0 {
            covered!("sx18_12 belgian league booking ban");
            reason = 1;
            matches += 1;
            amount = 3;
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Belgian league rules (`belgium_league_card_verdict`).
/// Original: `RbBelgiumLeague::process_match_cards` (0x7dbcf0, rb_belgium_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_belgium_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| belgium_league_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// Builds the Belgian cup ruling body (`ruling_body_class_construct` with `BELGIUM_CUP_RULING_BODY`). Returns this.
/// Original: `RbBelgiumCup::RbBelgiumCup` (0x7db8f0, rb_belgium_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_belgium_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_12 belgian cup body built");
    ruling_body_class_construct(this, file, &BELGIUM_CUP_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_belgium_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_BELGIUM_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &BELGIUM_LEAGUE_RULING_BODY, "rb_belgium_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_belgium_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_BELGIUM_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| belgium_league_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_belgium_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_belgium_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_BELGIUM_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &BELGIUM_CUP_RULING_BODY, "rb_belgium_cup_construct")
}

// ---------- sx18_13: the Belgian cup card rules and the Dutch ruling body (constructor and card rules) (ruling_body/rb_belgium_cup.cpp, rb_holland.cpp) ----------

/// The Dutch ruling body: vtable 0x96ec14, record slot 0, rule set 0xf, ban scale 0x11, Holland in Europe, league rule
/// 0xf, no cup rule, the European rule 1.
pub(crate) const HOLLAND_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ec14, record_slot: 0, rule_set: 0xf, scale: 0x11,
    nation: Some(KEY_NATION_HOLLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xf, cup_rule: 0xff, continental_rule: 1 };

/// The Belgian cup card rules' verdict. A red card (exactly one) queues a points ban (`pending_points_ban`) from the
/// 15th of this month (of the next when today is past it) and bans for one match on the spot (reason 2, amount 1). A
/// booking adds one to the entry's count and every third one bans for one more match (reason 1, amount 3). The ban
/// starts today, under the cup rule set in the second slot.
pub(crate) unsafe fn belgium_cup_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [0xff, BELGIUM_CUP_RULING_BODY.rule_set, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_13 belgian cup red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || day_of_this_or_next_month(0xf))); // sx18_13: from the 15th
        matches = 1;
        reason = 2;
        amount = 1;
    }
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 == 0 {
            matches += 1;
            reason = 1;
            amount = 3;
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Belgian cup rules (`belgium_cup_card_verdict`).
/// Original: `RbBelgiumCup::process_match_cards` (0x7db940, rb_belgium_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_belgium_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| belgium_cup_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// Builds the Dutch ruling body (`ruling_body_class_construct` with `HOLLAND_RULING_BODY`). Returns this.
/// Original: `RbHolland::RbHolland` (0x7ded90, rb_holland.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_holland_construct(this: usize, file: usize) -> usize {
    covered!("sx18_13 dutch body built");
    ruling_body_class_construct(this, file, &HOLLAND_RULING_BODY)
}

/// The Dutch card rules' verdict. Each of the match's bookings adds one to the entry's count; the third and every one
/// from the fifth ban for one more match each (reason 1, the count as amount). A red card (exactly one) queues a points
/// ban (`pending_points_ban`) from the first weekday 3 after today and bans for one more match (reason 2, amount 1). The
/// ban starts today, under the Dutch rule set alone.
pub(crate) unsafe fn holland_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [HOLLAND_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    for _ in 0..row.yellow_cards() {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count == 3 || count > 4 { // sx18_13: the third and from the fifth Dutch booking
            covered!("sx18_13 dutch booking ban");
            matches += 1;
            amount = count as i8 as i16;
            reason = 1;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_13 dutch red card");
        reason = 2;
        pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        matches += 1;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Dutch rules (`holland_card_verdict`).
/// Original: `RbHolland::process_match_cards` (0x7dede0, rb_holland.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_holland_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| holland_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_belgium_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_BELGIUM_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| belgium_cup_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_belgium_cup_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_holland_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_HOLLAND_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &HOLLAND_RULING_BODY, "rb_holland_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_holland_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_HOLLAND_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| holland_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_holland_process_match_cards");
}

// ---------- sx18_14: the German league ruling body (constructor and card rules) and the German cup body's constructor (ruling_body/rb_germany_league.cpp, rb_germany_cup.cpp) ----------

/// The German league ruling body: vtable 0x96ebd4, record slot 0, rule set 0xd, ban scale 7, Germany in Europe, league
/// rule 0xd, cup rule 0xe, the European rule 1.
pub(crate) const GERMANY_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ebd4, record_slot: 0, rule_set: 0xd, scale: 7,
    nation: Some(KEY_NATION_GERMANY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xd, cup_rule: 0xe, continental_rule: 1 };

/// The German cup ruling body: vtable 0x96ebb4, record slot 1, rule set 0xe, ban scale 10, Germany in Europe, league
/// rule 0xd, cup rule 0xe, the European rule 1.
pub(crate) const GERMANY_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ebb4, record_slot: 1, rule_set: 0xe, scale: 0xa,
    nation: Some(KEY_NATION_GERMANY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xd, cup_rule: 0xe, continental_rule: 1 };

/// The German card rules' verdict (league and cup). A booking adds one to the entry's count and every fifth bans for
/// one match (reason 1, amount 5). A red card (exactly one) queues a points ban (`pending_points_ban`, under
/// `pending_rules`) from a week after today and bans for one more match (reason 2, amount 1). The ban starts today,
/// under `rules(straight)`: whether the red card came with no booking (a straight red card also counts in the other
/// competition).
pub(crate) unsafe fn germany_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize, pending_rules: [u8; 4], rules: impl FnOnce(bool) -> [u8; 4]) -> CardVerdict {
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 5 == 0 { // sx18_14: every fifth German booking
            covered!("sx18_14 german booking ban");
            matches = 1;
            reason = 1;
            amount = 5;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_14 german red card");
        reason = 2;
        pending.extend(pending_points_ban(this, row, fixture, pending_rules, || ban_start_in_weeks(1)));
        matches += 1;
        amount = 1;
    }
    let straight = row.red_card() != 0 && row.yellow_cards() == 0;
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules: rules(straight), start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// The German league rules: the pending ban under the league rule set; the ban under the league rule set, and the cup's
/// too for a straight red card.
unsafe fn germany_league_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    let (league, cup) = (GERMANY_LEAGUE_RULING_BODY.rule_set, GERMANY_CUP_RULING_BODY.rule_set);
    germany_card_verdict(this, MatchRecordRow(row), fixture, e, [league, 0xff, 0xff, 0xff],
        |straight| [league, if straight { cup } else { 0xff }, 0xff, 0xff])
}

/// Builds the German league ruling body (`ruling_body_class_construct` with `GERMANY_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbGermanyLeague::RbGermanyLeague` (0x7de620, rb_germany_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_germany_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_14 german league body built");
    ruling_body_class_construct(this, file, &GERMANY_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the German league rules (`germany_card_verdict`).
/// Original: `RbGermanyLeague::process_match_cards` (0x7de670, rb_germany_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_germany_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| germany_league_card_verdict(this, row, fixture, e));
}

/// Builds the German cup ruling body (`ruling_body_class_construct` with `GERMANY_CUP_RULING_BODY`). Returns this.
/// Original: `RbGermanyCup::RbGermanyCup` (0x7de2e0, rb_germany_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_germany_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_14 german cup body built");
    ruling_body_class_construct(this, file, &GERMANY_CUP_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_GERMANY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &GERMANY_LEAGUE_RULING_BODY, "rb_germany_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_GERMANY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| germany_league_card_verdict(this, row, fixture, e), "rb_germany_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_GERMANY_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &GERMANY_CUP_RULING_BODY, "rb_germany_cup_construct")
}

// ---------- sx18_15: the German cup card rules and the Danish ruling body (constructor and points rules) (ruling_body/rb_germany_cup.cpp, rb_denmark.cpp) ----------

/// The Danish ruling body: vtable 0x96eaf4, record slot 0, rule set 8, ban scale 1, Denmark in Europe, league rule 8,
/// no cup rule, the European rule 1.
pub(crate) const DENMARK_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eaf4, record_slot: 0, rule_set: 8, scale: 1,
    nation: Some(KEY_NATION_DENMARK), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 8, cup_rule: 0xff, continental_rule: 1 };

/// The German cup rules: the pending ban under the cup rule set; the ban under the cup rule set, and the league's too
/// for a straight red card.
unsafe fn germany_cup_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    let (league, cup) = (GERMANY_LEAGUE_RULING_BODY.rule_set, GERMANY_CUP_RULING_BODY.rule_set);
    germany_card_verdict(this, MatchRecordRow(row), fixture, e, [0xff, cup, 0xff, 0xff],
        |straight| [if straight { league } else { 0xff }, cup, 0xff, 0xff]) // sx18_15: a straight red card counts in the league too
}

/// Applies a player's cards of one match under the German cup rules (`germany_card_verdict`).
/// Original: `RbGermanyCup::process_match_cards` (0x7de330, rb_germany_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_germany_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    covered!("sx18_15 german cup cards");
    run_card_rules(this, row, fixture, |e| germany_cup_card_verdict(this, row, fixture, e));
}

/// Builds the Danish ruling body (`ruling_body_class_construct` with `DENMARK_RULING_BODY`). Returns this.
/// Original: `RbDenmark::RbDenmark` (0x7dcae0, rb_denmark.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_denmark_construct(this: usize, file: usize) -> usize {
    covered!("sx18_15 danish body built");
    ruling_body_class_construct(this, file, &DENMARK_RULING_BODY)
}

/// The Danish points rules' verdict. A red card (exactly one) queues a points ban (`pending_points_ban`) from the 24th
/// of this month (of the next when today is past it) and adds 9 points for a second booking's red (two bookings in the
/// match), 24 otherwise. Each of the match's bookings adds 3 points for an offence code up to 3, 4 up to 6, 6 above
/// (the first booking's offence, then the second's). With 15 points or more, each threshold (15, 30, then every 14:
/// 44, 58, ...) up to the new total that the points before the match were under bans for one match (reason 0, the new
/// total as amount). The ban starts today, under the Danish rule set alone.
pub(crate) unsafe fn denmark_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [DENMARK_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let mut pending = Vec::new();
    let points = |e: usize| read_u16(e + ruling_body_entry::DISCIPLINE_POINTS);
    let add = |n: u16| write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, points(entry).wrapping_add(n));
    let before = points(entry);
    if row.red_card() == 1 {
        covered!("sx18_15 danish red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || day_of_this_or_next_month(0x18)));
        add(if row.yellow_cards() == 2 { 9 } else { 0x18 });
    }
    for k in 0..row.yellow_cards() {
        let offence = if k == 0 { row.first_card_offence() } else { row.second_card_offence() };
        add(match offence {
            i8::MIN..=3 => 3,
            4..=6 => 4,
            _ => 6,
        });
    }
    let total = points(entry);
    let (mut matches, mut amount) = (0u8, before as i16);
    if total >= 0xf {
        let mut threshold = 0xfi32;
        loop {
            if (before as i32) < threshold {
                matches += 1;
                amount = total as i16;
            }
            threshold = if threshold == 0xf { 0x1e } else { threshold + 0xe }; // sx18_15: the Danish points thresholds
            if threshold > total as i32 {
                break;
            }
        }
    }
    if matches != 0 {
        covered!("sx18_15 danish points ban");
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason: 0, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Danish points rules (`denmark_card_verdict`).
/// Original: `RbDenmark::process_match_cards` (0x7dcb30, rb_denmark.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_denmark_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| denmark_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_GERMANY_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| germany_cup_card_verdict(this, row, fixture, e), "rb_germany_cup_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_denmark_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_DENMARK_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &DENMARK_RULING_BODY, "rb_denmark_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_denmark_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_DENMARK_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| denmark_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_denmark_process_match_cards");
}

// ---------- sbD_5: the Belgian Third Division schedule (bel_third.cpp) ----------

/// The Belgian Third Division league rounds (stages −1 and 0): thirty rounds on weekday 6 [inference: Saturday], code 1, one empty
/// TV slot each, from 3 September to 17 December and from 7 January to 6 May of the next year (no round on 5 November
/// nor on 11 February and 11 March, nor on 1 April).
pub(crate) const BEL_THIRD_LEAGUE_ROUNDS: [SpaSecondScheduleRound; 30] = [
    (3, 8, 0, 6, 1, &[(-1, -1, -1)]),   // 0: 3 Sep
    (10, 8, 0, 6, 1, &[(-1, -1, -1)]),  // 1: 10 Sep
    (17, 8, 0, 6, 1, &[(-1, -1, -1)]),  // 2: 17 Sep
    (24, 8, 0, 6, 1, &[(-1, -1, -1)]),  // 3: 24 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]),   // 4: 1 Oct
    (8, 9, 0, 6, 1, &[(-1, -1, -1)]),   // 5: 8 Oct
    (15, 9, 0, 6, 1, &[(-1, -1, -1)]),  // 6: 15 Oct
    (22, 9, 0, 6, 1, &[(-1, -1, -1)]),  // 7: 22 Oct
    (29, 9, 0, 6, 1, &[(-1, -1, -1)]),  // 8: 29 Oct
    (12, 10, 0, 6, 1, &[(-1, -1, -1)]), // 9: 12 Nov
    (19, 10, 0, 6, 1, &[(-1, -1, -1)]), // 10: 19 Nov
    (26, 10, 0, 6, 1, &[(-1, -1, -1)]), // 11: 26 Nov
    (3, 11, 0, 6, 1, &[(-1, -1, -1)]),  // 12: 3 Dec
    (10, 11, 0, 6, 1, &[(-1, -1, -1)]), // 13: 10 Dec
    (17, 11, 0, 6, 1, &[(-1, -1, -1)]), // 14: 17 Dec
    (7, 0, 1, 6, 1, &[(-1, -1, -1)]),   // 15: 7 Jan +1
    (14, 0, 1, 6, 1, &[(-1, -1, -1)]),  // 16: 14 Jan +1
    (21, 0, 1, 6, 1, &[(-1, -1, -1)]),  // 17: 21 Jan +1
    (28, 0, 1, 6, 1, &[(-1, -1, -1)]),  // 18: 28 Jan +1
    (4, 1, 1, 6, 1, &[(-1, -1, -1)]),   // 19: 4 Feb +1
    (18, 1, 1, 6, 1, &[(-1, -1, -1)]),  // 20: 18 Feb +1
    (25, 1, 1, 6, 1, &[(-1, -1, -1)]),  // 21: 25 Feb +1
    (4, 2, 1, 6, 1, &[(-1, -1, -1)]),   // 22: 4 Mar +1
    (18, 2, 1, 6, 1, &[(-1, -1, -1)]),  // 23: 18 Mar +1
    (25, 2, 1, 6, 1, &[(-1, -1, -1)]),  // 24: 25 Mar +1
    (8, 3, 1, 6, 1, &[(-1, -1, -1)]),   // 25: 8 Apr +1
    (15, 3, 1, 6, 1, &[(-1, -1, -1)]),  // 26: 15 Apr +1
    (22, 3, 1, 6, 1, &[(-1, -1, -1)]),  // 27: 22 Apr +1
    (29, 3, 1, 6, 1, &[(-1, -1, -1)]),  // 28: 29 Apr +1
    (6, 4, 1, 6, 1, &[(-1, -1, -1)]),   // 29: 6 May +1
];

/// Stage 7: a single two-legged round [inference: the final between the two group winners], drawn on 7 May and
/// played on 13 May of the next year, legs 4 days apart; code 0x96, two-leg tie-break 3, category 5.
pub(crate) const BEL_THIRD_FINAL_ROUNDS: [EngCcCupCupRound; 1] = [
    cql10r((7, 4, 1, 0), (0xd, 4, 1, 6, 2, 0), 0x96, (0, 0, 3), 5, (2, 1, 2, 0), (0, 2, 4), (0, 0, 0)),
];

/// Stage 8: the first promotion play-off, three rounds in May of the next year: two two-legged rounds (six new clubs;
/// then four, the six already in counted), then a single match on 31 May with 0x28 as the match value; category 5,
/// two-leg tie-break 3 (the last round: single-match tie-break 3).
pub(crate) const BEL_THIRD_PROMOTION_PLAY_OFF_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((7, 4, 1, 0), (0xd, 4, 1, 6, 2, 0), 0x78, (0, 0, 3), 5, (6, 3, 6, 0), (0, 2, 4), (0, 0, 0)),
    cql10r((0xe, 4, 1, 0), (0x14, 4, 1, 6, 2, 0), 0x82, (0, 0, 3), 5, (4, 2, 1, 6), (0, 2, 4), (0, 0, 0)),
    cql10r((0x15, 4, 1, 0), (0x1f, 4, 1, 2, 2, 0x28), 0x96, (0, 3, 0), 5, (2, 1, 0, 0), (0, 1, 0), (0, 0, 0)),
];

/// Stage 9: the second promotion play-off, three single-match rounds in May of the next year (twelve clubs, then
/// eight with two new and twelve already in, then four); category 5, single-match tie-breaks 3 and 0x403.
pub(crate) const BEL_THIRD_SECOND_PLAY_OFF_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((7, 4, 1, 0), (0xd, 4, 1, 6, 2, 0), 0xa, (0, 3, 0), 5, (0xc, 6, 0xc, 0), (0, 1, 0), (0, 0, 0)),
    cql10r((0xe, 4, 1, 0), (0x14, 4, 1, 6, 2, 0), 0x78, (0, 0x403, 0), 5, (8, 4, 2, 0xc), (0, 1, 0), (0, 0, 0)),
    cql10r((0x15, 4, 1, 0), (0x1b, 4, 1, 6, 2, 0), 0x82, (0, 0x403, 0), 5, (4, 2, 0, 0), (0, 1, 0), (0, 0, 0)),
];

/// The play-off rounds, extra id and box line of a cup stage of the Belgian Third Division (7, 8 and 9).
fn bel_third_play_off_stage(stage: i8) -> Option<(&'static [EngCcCupCupRound], i16, u32)> {
    match stage {
        7 => Some((&BEL_THIRD_FINAL_ROUNDS, 0, 0x14a)),
        8 => Some((&BEL_THIRD_PROMOTION_PLAY_OFF_ROUNDS, 0x458, 0x172)),
        9 => Some((&BEL_THIRD_SECOND_PLAY_OFF_ROUNDS, 0x452, 0x1c0)),
        _ => None,
    }
}

/// The schedule of the Belgian Third Division (`create_schedule(stage, &rounds, &extra, &is_league)`):
/// - stages below 1 (the two groups, −1 and 0): is_league (if asked) = 1, 30 rounds, extra 0x41f for stage −1 and
///   0x420 otherwise; the table (`exe::crt_malloc` of 30 × 0x41; out of memory, the box at line 0xb8 and 0) with
///   `BEL_THIRD_LEAGUE_ROUNDS` (the year as the word +0x40);
/// - stages 7, 8 and 9 (the final and the two promotion play-offs): is_league = 0, the round count, the extra id (0,
///   0x458, 0x452); the table of 0x68-byte rounds (out of memory, the box at line 0x14a, 0x172 or 0x1c0 and 0) with the
///   cup rounds (`eng_cc_cup_write_cup_round`, the year sign-extended);
/// - other stages: 0, nothing written.
/// Original: `BelThird::create_schedule` (0x421a00, bel_third.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn bel_third_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let stage = stage as u8 as i8;
    let file = 0x989d04; // bel_third.cpp
    if stage < 1 {
        if !league.is_null() {
            *league = 1;
        }
        *rounds = 30;
        *extra = 0x41f + (stage != -1) as i16;
        let t = exe::crt_malloc(30 * 0x41);
        if t == 0 {
            show_error_at(file, 0xb8);
            return 0;
        }
        covered!("sbD_5 belgian third division league schedule");
        spa_second_set_league_rounds(t, (this.year() as u16) as u32, 0, &BEL_THIRD_LEAGUE_ROUNDS);
        return t;
    }
    let Some((table, id, row)) = bel_third_play_off_stage(stage) else {
        return 0;
    };
    if !league.is_null() {
        *league = 0;
    }
    *rounds = table.len() as i16;
    *extra = id;
    let t = exe::crt_malloc(table.len() as u32 * 0x68);
    if t == 0 {
        show_error_at(file, row);
        return 0;
    }
    covered!("sbD_5 belgian third division play-off schedule");
    let year = this.year() as i32 as u32;
    for (i, r) in table.iter().enumerate() {
        eng_cc_cup_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// Comparer for `bel_third_create_schedule`: side by side from the same [0xb67a34], the outputs and the written bytes
/// of both tables (`compare_stage_schedule`: the league rounds or the cup rounds by the stage); the copy's table freed.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_BEL_THIRD_CREATE_SCHEDULE);
    let f = stage as u8 as i8;
    let plan = if f < 1 {
        BraChampCupStagePlan::Grupos(&[], 0, 0, "")
    } else if let Some((table, ..)) = bel_third_play_off_stage(f) {
        BraChampCupStagePlan::Mata(table, &[], 0, "")
    } else {
        BraChampCupStagePlan::Nada
    };
    compare_stage_schedule("bel_third_create_schedule", stage, plan, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| bel_third_create_schedule(this, stage, r, e, l))
}

// ---------- sbD_7: the Belgian Second Division staff records and fate news (bel_second.cpp) ----------

/// The staff record an outcome of the Belgian Second Division adds (promotion with its weight).
#[derive(Clone, Copy, PartialEq, Debug)]
enum BelSecondRecord {
    None,
    Champions,
    Promotion(u32),
    Qualified,
    Relegation,
}

/// Which of the club's table rows get a status: none, every one of them, or only the first.
#[derive(Clone, Copy, PartialEq, Debug)]
enum BelSecondRows {
    None,
    Every(u8),
    First(u8),
}

/// What `bel_second_update_staff_records_for_status` does for an outcome: the status written on the club's table
/// rows, the staff record and how many times it is added, and the value returned.
struct BelSecondStatusPlan {
    rows: BelSecondRows,
    record: BelSecondRecord,
    times: usize,
    result: i32,
}

/// The table rows (`league::TABLE`, 0x3b bytes each) whose club is `club`, in order.
unsafe fn bel_second_rows_of(this: League, club: usize) -> impl Iterator<Item = usize> {
    (0..this.club_count().max(0) as usize).map(move |r| this.table() + r * 0x3b).filter(move |&row| read_usize(row) == club)
}

/// The plan of the Belgian Second Division status update (no side effects):
/// - main stage (byte 0xff): status 5 the champions record, 0 promotion (weight 0x64), 1 the qualified record, 3
///   relegation; 0 returned;
/// - stages 0 to 2 (and any other negative byte): −1;
/// - stage 3, the promotion play-off group: with status 0 every table row of the club gets row status 0 and a
///   promotion record (weight 0x32) each, 0 returned; with another status the first row of the club gets 0xff and −1
///   is returned (no row: 0);
/// - stage 4, the relegation play-off: only for clubs of this division (`club::DIVISION` = this competition), else −1;
///   status 1 with the match's +0x34 word at 2: the club's first row 0xfe; status 2 or 0xff: that row (if any) 3 and
///   the relegation record; 0 returned;
/// - stages above 4: 0.
unsafe fn bel_second_status_plan(this: League, club: usize, status: u8, stage: u8, fixture: usize) -> BelSecondStatusPlan {
    let plan = |rows: BelSecondRows, record: BelSecondRecord, times: usize, result: i32| BelSecondStatusPlan { rows, record, times, result };
    match stage {
        0xff => {
            let record = match status {
                5 => BelSecondRecord::Champions,
                0 => BelSecondRecord::Promotion(0x64),
                1 => BelSecondRecord::Qualified,
                3 => BelSecondRecord::Relegation,
                _ => BelSecondRecord::None,
            };
            plan(BelSecondRows::None, record, 1, 0)
        }
        s if (s as i8) < 3 => plan(BelSecondRows::None, BelSecondRecord::None, 0, -1),
        3 => {
            let n = bel_second_rows_of(this, club).count();
            match status {
                0 => plan(BelSecondRows::Every(0), BelSecondRecord::Promotion(0x32), n, 0),
                _ if n > 0 => plan(BelSecondRows::First(0xff), BelSecondRecord::None, 0, -1),
                _ => plan(BelSecondRows::None, BelSecondRecord::None, 0, 0),
            }
        }
        4 => {
            if Club(club).division().addr() != this.competition().addr() {
                return plan(BelSecondRows::None, BelSecondRecord::None, 0, -1);
            }
            match status {
                1 if read_u16(fixture + 0x34) == 2 => plan(BelSecondRows::First(0xfe), BelSecondRecord::None, 0, 0), // +0x34: the match's leg count [inference]
                2 | 0xff => plan(BelSecondRows::First(3), BelSecondRecord::Relegation, 1, 0),
                _ => plan(BelSecondRows::None, BelSecondRecord::None, 0, 0),
            }
        }
        _ => plan(BelSecondRows::None, BelSecondRecord::None, 0, 0),
    }
}

/// Whether the club's rows carry the statuses of the plan.
unsafe fn bel_second_rows_hold(this: League, club: usize, rows: BelSecondRows) -> bool {
    match rows {
        BelSecondRows::None => true,
        BelSecondRows::Every(s) => bel_second_rows_of(this, club).all(|row| LeagueTableRow(row).status() == s),
        BelSecondRows::First(s) => bel_second_rows_of(this, club).next().map_or(true, |row| LeagueTableRow(row).status() == s),
    }
}

/// Updates the staff records by a club's outcome in the Belgian Second Division (`bel_second_status_plan`): the records
/// on the Staff_Records object (`G_STAFF_RECORDS`, with this competition): promotion with its weight, the qualified
/// record (0, 0xa0, 0x2d); then the row statuses (`LeagueTableRow::set_status`). Returns the plan's value.
/// Original: `BelSecond::update_staff_records_for_status` (0x420790, bel_second.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn bel_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, fixture: usize, _a6: u32) -> i32 {
    let l = League(this);
    let p = bel_second_status_plan(l, club, status as u8, stage as u8, fixture);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    for _ in 0..p.times {
        match p.record {
            BelSecondRecord::None => {}
            BelSecondRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
            BelSecondRecord::Promotion(weight) => {
                covered!("sbD_7 belgian second division promotion record");
                exe::staff_records_add_promotion_record(records, club, comp, weight);
            }
            BelSecondRecord::Qualified => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0, 0xa0, 0x2d),
            BelSecondRecord::Relegation => {
                covered!("sbD_7 belgian second division relegation record");
                exe::staff_records_add_relegation_record(records, club, comp);
            }
        }
    }
    match p.rows {
        BelSecondRows::None => {}
        BelSecondRows::Every(s) => bel_second_rows_of(l, club).for_each(|row| LeagueTableRow(row).set_status(s)),
        BelSecondRows::First(s) => {
            if let Some(row) = bel_second_rows_of(l, club).next() {
                LeagueTableRow(row).set_status(s);
            }
        }
    }
    p.result
}

/// A club's one-line fate text: `format` with the club's short-name gender twice and its short name, into the shared
/// buffer [`PRAISE_TEXT_BUFFER`], set into the Text, and the short name linked to the club (0x7d5).
pub(crate) unsafe fn club_fate_line(club_id: u32, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let g = club.short_gender_name() as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
}

/// A club's fate text naming the competition: `format` with the club's short-name gender twice, the competition's
/// name gender twice, the club's short name and the competition's name (the record at `league::COMPETITION`), into
/// [`PRAISE_TEXT_BUFFER`]; links: the club (0x7d5) and the competition (0x7d0).
pub(crate) unsafe fn club_competition_fate_line(this: League, club_id: u32, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let comp = this.competition().addr();
    let (cg, kg) = (club.short_gender_name() as i8 as i32, read_i8(comp + competition::GENDER_NAME) as i32);
    story_lang!(PRAISE_TEXT_BUFFER, format, cg, cg, kg, kg, club.addr() + club::SHORT_NAME, comp + competition::NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::NAME) as *const u8, 0x7d0, comp);
}

/// Rule: the news of a club's fate in the Belgian Second Division: in the promotion play-off group (stage 3), promoted
/// ("{club} win promotion", or with `body` the line naming the division) or missing out ("{club} miss out on
/// promotion"); in the relegation play-off (stage 4), avoiding relegation (status 1) or relegated (2 or 0xff), with
/// `body` the cup tie's text; the main stage the competitions' common text.
///
/// `BelSecond::build_fate_news_text(club, outcome, stage, a4, fixture, a6, a7, a8, body, text)`:
/// - stage byte 0xff: Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, the same arguments, stage −1);
/// - stage 3: outcome 0 with `body` 0x989c4c, without it 0x989c18; outcome 0xfe with `body` 0x989b90, without it
///   0x987528; any other outcome nothing (`club_competition_fate_line` with `body`, `club_fate_line` without);
/// - stage 4: with `body` the cup tie text (`exe::comp_util_write_cup_tie_result_news`(club, fixture, a8, outcome, a6,
///   text), outcome 1 passed as 1); without it, outcome 1 "{club} avoid relegation" (0x987594), 2 or 0xff "{club}
///   relegated" (0x987564), any other the cup win or defeat text (`exe::comp_util_write_cup_win_or_defeat_news`(club,
///   fixture, outcome, text));
/// - other stages: nothing.
/// Original: `BelSecond::build_fate_news_text` (0x4209c0, bel_second.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bel_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let l = League(this);
    match stage as u8 {
        0xff => exe::comp_build_fate_news_text(this, club_id, outcome, -1, a4, fixture, a6, a7, a8, body, text),
        3 => {
            let (with_body, headline) = match outcome as u8 {
                0 => (0x989c4c, 0x989c18),    // "{club} win promotion"
                0xfe => (0x989b90, 0x987528), // "{club} miss out on promotion"
                _ => return,
            };
            covered!("sbD_7 belgian second division play-off group text");
            if body != 0 {
                club_competition_fate_line(l, club_id, with_body, text);
            } else {
                club_fate_line(club_id, headline, text);
            }
        }
        4 => {
            let o = outcome as u8;
            if body != 0 {
                let outcome = if o == 1 { 1 } else { outcome };
                return exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
            }
            covered!("sbD_7 belgian second division relegation play-off text");
            match o {
                1 => club_fate_line(club_id, 0x987594, text),        // "{club} avoid relegation"
                2 | 0xff => club_fate_line(club_id, 0x987564, text), // "{club} relegated"
                _ => exe::comp_util_write_cup_win_or_defeat_news(club_id, fixture as u32, outcome, text),
            }
        }
        _ => {}
    }
}

/// Comparer for `bel_second_update_staff_records_for_status`: only the original (it adds the records); the copy's
/// plan, made before, must give the same return and the same row statuses.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, fixture: usize, a6: u32) -> i32 {
    let p = bel_second_status_plan(League(this), club, status as u8, stage as u8, fixture);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> i32>(IDX_BEL_SECOND_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, fixture, a6);
    let rows_ok = bel_second_rows_hold(League(this), club, p.rows);
    SCOREBOARD.record(r == p.result && rows_ok, || format!("bel_second_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} {:?} x{} rows {:?}", this, club, status as u8, stage as u8, r, p.result, p.record, p.times, p.rows));
    r
}

/// Comparer for `bel_second_build_fate_news_text`: the league texts (stage 3, and stage 4 without `body` for outcomes
/// 1, 2 and 0xff) side by side (`compare_text_writer`); the common text and the cup tie texts only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bel_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_BEL_SECOND_BUILD_FATE_NEWS_TEXT);
    let own_text = match stage as u8 {
        3 => true,
        4 => body == 0 && matches!(outcome as u8, 1 | 2 | 0xff),
        _ => false,
    };
    if text == 0 || !own_text {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text),
        |t| bel_second_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, t),
        || format!("bel_second_build_fate_news_text(club {}, outcome {}, stage {}, body {})", club_id, outcome as u8, stage as u8 as i8, body));
}

// ---------- sbF_1: the German League Cup round table and the Dutch Cup schedule (ger_lge_cup.cpp, hol_cup.cpp) ----------

/// The German League Cup rounds in an odd year: the quarter-finals drawn on 1 July and played on 9 July (4 clubs, 2
/// ties, tie rules 0x101), the semi-finals drawn on 11 July and played on 12 July (4 clubs, 2 ties, two of them new:
/// entries 4 and 5, tie rules 0x501), the final drawn on 14 July and played on 16 July at a neutral ground
/// [inference: venue 0x40]; all single matches, category 6, no prize per round (−1).
pub(crate) const GERMAN_LEAGUE_CUP_ODD_YEAR_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((1, 6, 0, 5), (9, 6, 0, 4, 2, 8), 0x78, (0, 0x101, 0), 6, (4, 2, 4, 0), (0, 0, 0), (0, 0xffff_ffff, 0)), // sbF1: the odd-year quarter-finals
    cql10r((0xb, 6, 0, 6), (0xc, 6, 0, 0, 2, 8), 0x82, (0, 0x501, 0), 6, (4, 2, 2, 4), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql10r((0xe, 6, 0, 2), (0x10, 6, 0, 4, 2, 0x40), 0x96, (0, 1, 0), 6, (2, 1, 0, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
];

/// The German League Cup rounds in an even year (the World Cup summer [inference]): the same rounds about two weeks
/// later: the quarter-finals drawn on 1 July and played on 24 July, the semi-finals drawn on 28 July and played on
/// 29 July, the final drawn on 31 July and played on 1 August.
pub(crate) const GERMAN_LEAGUE_CUP_EVEN_YEAR_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((1, 6, 0, 5), (0x18, 6, 0, 0, 2, 8), 0x78, (0, 0x101, 0), 6, (4, 2, 4, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x1c, 6, 0, 4), (0x1d, 6, 0, 5, 2, 8), 0x82, (0, 0x501, 0), 6, (4, 2, 2, 4), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x1f, 6, 0, 0), (1, 7, 0, 1, 2, 0x40), 0x96, (0, 1, 0), 6, (2, 1, 0, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
];

/// The match-day slots of the German League Cup quarter- and semi-finals (round, weekday, time, code; slot 0 holds the
/// day, slot 1 is left empty): (odd year, even year).
pub(crate) const GERMAN_LEAGUE_CUP_SLOTS: [[(i32, i32, i32, i32); 2]; 2] = [[(0, 5, 2, 3), (1, 1, 2, 3)], [(0, 3, 2, 3), (1, 6, 1, 3)]];

/// The German League Cup round table: `eng_cc_cup_create_single_stage_round_table` (only stage −1; `out` = 0 when
/// given, 3 rounds, extra 0; out of memory, the box at line 0x98 of ger_lge_cup.cpp and 0) with the rounds of the
/// year's parity, then the match-day slots of rounds 0 and 1 (`exe::cup_set_round_match_day`: slot 0 the day, slot 1
/// empty, home side 0). The original writes each round's slots between its dates and its fields; they do not overlap
/// (+0x23 on).
pub(crate) unsafe fn build_german_league_cup_round_table(this: Cup, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let odd = (this.year() as i32) % 2 != 0; // the original's signed remainder of the movsx year
    let table = if odd { &GERMAN_LEAGUE_CUP_ODD_YEAR_ROUNDS } else { &GERMAN_LEAGUE_CUP_EVEN_YEAR_ROUNDS };
    let t = eng_cc_cup_create_single_stage_round_table(this, stage, rounds, extra, out, table, 0x9cd450, 0x98, "sbF_1 german league cup rounds");
    if t != 0 {
        for &(round, week, hour, code) in &GERMAN_LEAGUE_CUP_SLOTS[if odd { 0 } else { 1 }] {
            exe::cup_set_round_match_day(t, round, 0, week, hour, code, 0);
            exe::cup_set_round_match_day(t, round, 1, -1, -1, -1, 0);
        }
    }
    t
}

/// Rule: the German League Cup (Ligapokal) has three single-match rounds in July: the quarter-finals with four clubs,
/// the semi-finals where two clubs enter and meet the two winners, and the final at a neutral ground
/// [inference]; in an even year (the World Cup summer [inference]) the matches go about two weeks later, the final on 1
/// August; category 6, no prize per round.
///
/// `build_german_league_cup_round_table` (checked by emulation of the original for every stage −128..127 in an odd and
/// an even year: the outputs, the table size and every byte written).
/// Original: `GerLgeCup::create_round_table` (0x5dc3a0, ger_lge_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ger_lge_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    build_german_league_cup_round_table(Cup(this), stage, rounds, extra, out)
}

/// Side by side like `compare_cup_round_table`, also comparing the match-day slots 0 and 1 of rounds 0 and 1 (14
/// bytes each from `cup_round::SLOT_VENUE`).
pub(crate) unsafe extern "thiscall" fn compare_ger_lge_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_GER_LGE_CUP_CREATE_ROUND_TABLE);
    if stage as u8 != 0xff {
        let a = o(this, stage, rounds, extra, out);
        SCOREBOARD.record(a == 0, || format!("ger_lge_cup_create_round_table(stage {}) returned {:#x}", stage as u8 as i8, a));
        return a;
    }
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut s2 = if out.is_null() { 0 } else { *out };
    let reg = [(0xb67a34usize, 4usize)];
    let (a, b, equal, _, _) = crate::comparison::side_by_side(&reg, || o(this, stage, rounds, extra, out),
        || build_german_league_cup_round_table(Cup(this), stage, &mut r2, &mut e2, if out.is_null() { core::ptr::null_mut() } else { &mut s2 }));
    let outs = *rounds == r2 && *extra == e2 && (out.is_null() || *out == s2);
    let slots = |t: usize| (0..2usize).flat_map(|r| core::slice::from_raw_parts((t + r * cup_round::SIZE + cup_round::SLOT_VENUE) as *const u8, 14).to_vec()).collect::<Vec<u8>>();
    let table = if a != 0 && b != 0 { eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, r2) && slots(a) == slots(b) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(equal && outs && table, || format!("ger_lge_cup_create_round_table(stage {}): outs {} ({} x {}) table {}", stage as u8 as i8, outs, *rounds, r2, table));
    a
}

/// The Dutch Cup groups: three matchdays in August (4, 11 and 18; weekday 2, code 2).
pub(crate) const DUTCH_CUP_GROUP_ROUNDS: [ItaCupGroupRound; 3] = [(4, 7, 2, 2), (0xb, 7, 2, 2), (0x12, 7, 2, 2)]; // sbF1: the Dutch Cup group matchdays

/// The Dutch Cup knockout: six single-match rounds from September to May of the next year: the 1st round drawn on
/// 26 August and played on 25 September (40 clubs, 20 ties, tie rules 0x283), the 2nd drawn 30 September and played 31
/// October (20 clubs), the 3rd drawn 5 November and played 29 January (16 clubs, 6 new from entry 40), the
/// quarter-finals drawn 30 January and played 12 February, the semi-finals drawn 13 February and played 12 April and
/// the final drawn 13 April and played 21 May at a neutral ground [inference: venue 4]; tie rules 0x83 after the 1st
/// round; category 4 up to the 3rd round and 6 after; no prize per round (−1).
pub(crate) const DUTCH_CUP_KNOCKOUT_ROUNDS: [EngCcCupCupRound; 6] = [
    cql10r((0x1a, 7, 0, 3), (0x19, 8, 0, 5, 2, 0), 0xa, (0, 0x283, 0), 4, (0x28, 0x14, 0x28, 0), (0, 1, 0), (0, 0xffff_ffff, 0)), // sbF1: the Dutch Cup 1st round
    cql10r((0x1e, 8, 0, 3), (0x1f, 9, 0, 6, 2, 0), 0x14, (0, 0x83, 0), 4, (0x14, 0xa, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((5, 10, 0, 4), (0x1d, 0, 1, 5, 1, 0), 0x1e, (0, 0x83, 0), 4, (0x10, 8, 6, 0x28), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x1e, 0, 1, 6), (0xc, 1, 1, 5, 2, 0), 0x78, (0, 0x83, 0), 6, (8, 4, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0xd, 1, 1, 6), (0xc, 3, 1, 2, 2, 0), 0x82, (0, 0x83, 0), 6, (4, 2, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0xd, 3, 1, 3), (0x15, 4, 1, 6, 1, 4), 0x96, (0, 0x83, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// Rule: the Dutch Cup groups (stages up to 18) play three matchdays in August, each group a league stage (is_league =
/// 1, label 0x3e9 + stage); the knockout (stage 19) has six single-match rounds: 40 clubs in the 1st round (late
/// September), 20 in the 2nd (October), 16 in the 3rd (January, six new) and then quarter-finals, semi-finals and the
/// final in May.
///
/// `create_schedule` with the knockout at stage 19, the label 0x3e9, `DUTCH_CUP_GROUP_ROUNDS`,
/// `DUTCH_CUP_KNOCKOUT_ROUNDS` and the boxes at lines 0xa7 and 0xc6 of hol_cup.cpp (checked by emulation of the
/// original for every stage −128..127 in an odd and an even year: the same calls and the same 16 fields per round as
/// ItaCup::create_schedule). Above stage 19: 0.
/// Original: `HolCup::create_schedule` (0x5f36e0, hol_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_schedule(League(this), stage, rounds, extra, league, 0x13, 0x3e9, &DUTCH_CUP_GROUP_ROUNDS, &DUTCH_CUP_KNOCKOUT_ROUNDS, 0x9cedd4, 0xa7, 0xc6,
        "sbF_1 dutch cup groups", "sbF_1 dutch cup knockout rounds")
}

/// Comparer for `hol_cup_create_schedule` (side by side: `ita_cup_compare_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_HOL_CUP_CREATE_SCHEDULE);
    ita_cup_compare_schedule("hol_cup_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| hol_cup_create_schedule(this, stage, r, e, l), 0x13)
}

// ---------- sbF_6: the Dutch Cup group stages and knockout stage (hol_cup.cpp) ----------

/// The Dutch Cup group stages: four clubs (three in stage 18, with the local tie-break 1), the local tie-break 2, 1 as
/// the 4th argument, the boxes at lines 0x280 and 0x299 of hol_cup.cpp.
pub(crate) fn dutch_cup_group_stage(g: u32) -> CupGroupStage {
    let last = g == 0x12; // sbF6: the last group has three clubs
    CupGroupStage { clubs: if last { 3 } else { 4 }, tiebreak: if last { 1 } else { 2 }, arg4: 1, arg18: 0, file: 0x9cedd4, rows: (0x280, 0x299) }
}

/// Rule: Dutch Cup group stage g (0 to 18) is a league stage of the next four entrants still in the pool (three in the
/// last group, stage 18), which leave the pool; the group draw news follows and the current stage becomes g.
///
/// `build_cup_group_stage` with `dutch_cup_group_stage(g)`: club k is the next non-null pool entry from entry 0 on,
/// zeroed (the scan has no bound: the original reads past the pool when it holds too few clubs) (against
/// WelPrmCup::create_group_stage: the clubs come from a scan, the club count and the local tie-break depend on the
/// stage and the 4th argument of League_Stage::League_Stage is 1).
/// Original: `HolCup::create_group_stage` (0x5f4220, hol_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_group_stage(this: usize, g: u32) -> u32 {
    let this = League(this);
    let mut i = 0usize;
    build_cup_group_stage(this, g, &dutch_cup_group_stage(g), |_k| loop {
        let e = cup_pool_entry(this, i);
        i += 1;
        let c = read_usize(e);
        if c != 0 {
            write_usize(e, 0);
            return c;
        }
    }, "sbF_6 dutch cup group stage")
}

/// Comparer for `hol_cup_create_group_stage`: the plan (the next non-null pool entries), then only the original (it
/// builds a stage with its fixtures and sends the news); returns 1, the stage in slot g with the planned clubs (in any
/// order: the constructor sorts the table), the current stage g and the planned pool entries zeroed.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_group_stage(this: usize, g: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_HOL_CUP_CREATE_GROUP_STAGE);
    let t = League(this);
    let n = dutch_cup_group_stage(g).clubs as usize;
    let count = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT).max(0) as usize;
    let slots: Vec<usize> = (0..count).filter(|&i| read_usize(cup_pool_entry(t, i)) != 0).take(n).collect();
    let mut plan: Vec<usize> = slots.iter().map(|&i| read_usize(cup_pool_entry(t, i))).collect();
    let r = o(this, g);
    let f = League(read_usize(t.stages() + 4 * g as usize));
    let mut ok = r == 1 && !f.is_null() && t.current_stage() as u32 == g && f.club_count() as usize == n && slots.len() == n
        && slots.iter().all(|&i| read_usize(cup_pool_entry(t, i)) == 0);
    if ok && f.table() != 0 {
        let mut found: Vec<usize> = (0..n).map(|k| read_usize(f.table() + k * league_table_row::SIZE)).collect();
        found.sort_unstable();
        plan.sort_unstable();
        ok = found == plan;
    }
    SCOREBOARD.record(ok, || format!("hol_cup_create_group_stage({:#x}, {}) returned {}, stage {:#x}, plan {:x?}", this, g, r, f.addr(), plan));
    r
}

/// The Dutch Cup knockout draw: 20 ties of a group winner against a group runner-up, then six entrants straight in.
///
/// Two vectors of 46 clubs (`exe::crt_malloc` of 0xb8 each; out of memory, the box at line 0x2b9 or 0x2c1 and nothing
/// more; when the second fails the first is not freed, a defect of the original). The draw pool: slots 0 to 19 the
/// winners (the first row of the cup's own table, then of stages 0 to 18 by League::get_table_row(stage, 0)), slots 20
/// on the runners-up (the cup's second row, then the second row of each stage with four clubs, `league::CLUB_COUNT`
/// = 4: stage 18 has three and none). One winner drawn at random (`exe::utils_random`(20), its low byte signed) moves
/// to the end of the runners-up and its slot takes pool entry `ita_cup_fields::ENTRANT_CLUB_COUNT` − 7. Then 20 times:
/// a winner slot `utils_random`(20) and a runner-up slot `utils_random`(20) + 20, each moved on to the next filled slot
/// (16-bit, wrapping 19 → 0 and 39 → 20), the pair in the drawn order (`utils_random`(2) ≠ 0: the winner at home) into
/// the next two entries of the second vector and both slots emptied. Entries 40 to 45 the last six pool entries.
/// Then the round table of stage 19 (virtual `comp_vtable::CREATE_SCHEDULE`(19, &rounds, &extra, 0)), the Cup_Stage
/// (`exe::crt_operator_new`(0xb2) and Cup_Stage::Cup_Stage: this, 46 clubs, the vector, the rounds, the competition,
/// the round table, the year, stage 19, 1, the extra, 0x14, 0, 0, 0, no seeds) into stage slot 19, the vector, the
/// draw pool and the round table freed (in that order); no stage: the box at line 0x30e; otherwise the first round
/// drawn (Cup::draw_round(0)).
/// Original: `HolCup::create_knockout_stage` (0x5f4480, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_knockout_stage(this: usize) {
    let this = League(this);
    let pool = exe::crt_malloc(0xb8);
    if pool == 0 {
        return show_error_at(0x9cedd4, 0x2b9);
    }
    let teams = exe::crt_malloc(0xb8);
    if teams == 0 {
        return show_error_at(0x9cedd4, 0x2c1);
    }
    covered!("sbF_6 dutch cup knockout");
    let slot = |i: isize| pool.wrapping_add((i * 4) as usize);
    write_usize(pool, read_usize(this.table()));
    for g in 0..0x13usize {
        write_usize(slot(g as isize + 1), read_usize(exe::league_get_table_row(read_usize(this.stages() + 4 * g), 0)));
    }
    write_usize(slot(0x14), read_usize(this.table() + league_table_row::SIZE));
    let mut n = 0x15isize;
    for g in 0..0x13usize {
        let stage = read_usize(this.stages() + 4 * g);
        if League(stage).club_count() == 4 {
            write_usize(slot(n), read_usize(exe::league_get_table_row(stage, 1)));
            n += 1;
        }
    }
    let r = exe::utils_random(0x14) as u8 as i8 as isize; // sbF6: the winner that crosses to the runners-up
    write_usize(slot(n), read_usize(slot(r)));
    let count = read_i32(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT) as isize;
    write_usize(slot(r), read_usize(cup_pool_entry(this, (count - 7) as usize)));
    let drawn = n + 1;
    let mut out = teams;
    for _ in 0..0x14 {
        let mut a = exe::utils_random(0x14) as i16;
        let mut b = (exe::utils_random(0x14) + 0x14) as i16;
        while read_usize(slot(a as isize)) == 0 {
            a = if a + 1 > 0x13 { 0 } else { a + 1 };
        }
        while read_usize(slot(b as isize)) == 0 {
            b = if b + 1 > 0x27 { 0x14 } else { b + 1 };
        }
        let (home, away) = if exe::utils_random(2) != 0 { (a, b) } else { (b, a) };
        write_usize(out, read_usize(slot(home as isize)));
        write_usize(out + 4, read_usize(slot(away as isize)));
        write_usize(slot(away as isize), 0);
        write_usize(slot(home as isize), 0);
        out += 8;
    }
    let count = read_i32(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT);
    for (k, i) in (count - 6..count).enumerate() {
        write_usize(teams + 4 * (drawn as usize + k), read_usize(cup_pool_entry(this, i as usize))); // sbF6: the six entrants straight in
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), 0x13, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let s = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), 0x2e, teams, rounds as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, 0x13, 1, extra as u16 as u32, 0x14, 0, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(this.stages() + 4 * 0x13, s);
    exe::crt_free(teams);
    exe::crt_free(pool);
    exe::crt_free(table);
    let s = read_usize(this.stages() + 4 * 0x13);
    if s == 0 {
        return show_error_at(0x9cedd4, 0x30e);
    }
    exe::cup_draw_round(s, 0);
}

/// Comparer for `hol_cup_create_knockout_stage`: the plan (the 20 winners, the 19 runners-up and the last seven pool
/// entries), then only the original (it draws with the game's random numbers, builds the stage and draws its first
/// round); the stage in slot 19 with 46 clubs, the planned ones (as a set).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_CUP_CREATE_KNOCKOUT_STAGE);
    let t = League(this);
    let row = |stage: usize, r: i32| read_usize(exe::league_get_table_row(stage, r));
    let mut plan = vec![read_usize(t.table()), read_usize(t.table() + league_table_row::SIZE)];
    for g in 0..0x13usize {
        let stage = read_usize(t.stages() + 4 * g);
        plan.push(row(stage, 0));
        if League(stage).club_count() == 4 {
            plan.push(row(stage, 1));
        }
    }
    let count = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT);
    plan.extend((count - 7..count).map(|i| read_usize(cup_pool_entry(t, i as usize))));
    o(this);
    let s = Cup(read_usize(t.stages() + 4 * 0x13));
    let mut ok = !s.is_null() && s.team_count() == 0x2e && s.team_table() != 0;
    if ok {
        let mut teams: Vec<usize> = (0..0x2e).map(|k| read_usize(s.team_table() + k * 6)).collect();
        teams.sort_unstable();
        plan.sort_unstable();
        ok = teams == plan;
    }
    SCOREBOARD.record(ok, || format!("hol_cup_create_knockout_stage({:#x}) stage {:#x} plan {:x?}", this, s.addr(), plan));
}

// ---------- sbF_8: the Dutch Cup constructor and turnover (hol_cup.cpp) ----------

/// The Dutch Cup vtable.
pub(crate) const DUTCH_CUP_VTABLE: usize = 0x96b7b8;

/// Rule: the Dutch Cup is a cup played as a league with the cup's own group, 19 group stages and the knockout (20
/// stage slots), with 7 substitutes on the bench and 3 substitutions under the Dutch discipline rules; with nothing
/// saved, the statistics and the rules are made and the cup stays empty (no clubs, no table) until its first full day.
///
/// Over League::League (`exe::new_league`, thiscall, ret 0): `league::COMPETITION` = the record, the vtable, the year,
/// the entrant list (`ita_cup_fields::ENTRANT_CLUBS`) = 0, 3 substitutions allowed, 7 substitutes named,
/// `discipline_rule::HOLLAND`, importance 0xc. If the saved state loads (`exe::league_load_from_temp_file`(this, 1) ≠ 0)
/// it returns this. Otherwise: `league::LEAGUE_FLAGS` = 0x28, `league::STAGE_INDEX` = `stage_index::MAIN`,
/// `league::CURRENT_STAGE` = −1, 20 stages and their array (`exe::crt_malloc` of 0x50, unchecked); the statistics
/// (`ita_cups_create_comp_stats`; without them the box at line 0x54); the rules (HolCup::set_up_rules 0x5f3e70,
/// thiscall, ret 0; 0: the box at line 0x5b); then `league::ACTIVE` = 0, `league::CLUB_COUNT` = 0 and `league::TABLE` =
/// 0. Returns this.
/// Original: `HolCup::HolCup` (0x5f3450, hol_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_hol_cup(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), DUTCH_CUP_VTABLE);
    this.set_year(year as u16 as i16);
    write_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS, 0);
    this.set_substitutions_allowed(3);
    this.set_substitutes_named(7);
    this.set_discipline_rule(discipline_rule::HOLLAND);
    this.set_importance(0xc);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("sbF_8 dutch cup new");
    this.set_league_flags(0x28);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    this.set_stage_count(0x14); // sbF8: the own group, 19 group stages and the knockout share 20 slots
    this.set_stages(exe::crt_malloc(0x50));
    if !ita_cups_create_comp_stats(this) {
        show_error_at(0x9cedd4, 0x54);
        return this.addr();
    }
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(0x5f3e70usize); // HolCup::set_up_rules
    if rules(this.addr()) == 0 {
        show_error_at(0x9cedd4, 0x5b);
        return this.addr();
    }
    this.set_active(0);
    this.set_club_count(0);
    this.set_table(0);
    this.addr()
}

/// Only the original (it allocates and reads the save file), checking the plan (`ita_cups_check_constructor_plan`:
/// this, the vtable, the record, the year and, on a new cup, the fixed fields and the statistics; also no clubs and no
/// table yet).
pub(crate) unsafe extern "thiscall" fn compare_construct_hol_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_HOL_CUP)(this, year, record);
    let fields = [(league::STAGE_COUNT, 4u8, 0x14), (league::STAGE_INDEX, 1, 0xff), (league::SUBSTITUTES_NAMED, 1, 7), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
        (league::DISCIPLINE_RULE, 1, discipline_rule::HOLLAND as u32), (league::IMPORTANCE, 1, 0xc), (league::LEAGUE_FLAGS, 2, 0x28), (league::CLUB_COUNT, 2, 0), (league::TABLE, 4, 0)];
    let error = ita_cups_check_constructor_plan(this, r, year, record, DUTCH_CUP_VTABLE, &fields, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_hol_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// Rule: at the season turn the Dutch Cup is emptied: last edition's table, round dates and entrants are freed, the
/// statistics archived, the stages destroyed, the year goes up by one and the rules are made again; the clubs come on
/// the cup's first full day (`hol_cup_update_for_date`).
///
/// `league::SEASON_CLOSED` = 0; the table freed (`exe::league_free_table`(this, 0)); the round dates freed and zeroed;
/// the season archived in the statistics (`exe::comp_stats_archive_season_and_reset`(stats, 1), when there); the
/// entrant list freed (when there) and zeroed with its count; with a current stage ≥ 0, stages 0 to the current one
/// destroyed (their virtual 0 with 1; the slots are not zeroed); the year up by one; `league::CURRENT_STAGE` = −1; the
/// rules (virtual `comp_vtable::SET_UP_RULES`); 0: the box at line 0x204 (the original then returns the message box's
/// eax; the copy returns 0: the callers ignore it); otherwise `league::ACTIVE` = 0 and the rules' return.
/// Original: `HolCup::start_new_season` (0x5f3f10, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    if this.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(this.comp_stats(), 1);
    }
    let list = read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS);
    if list != 0 {
        exe::crt_free(list);
    }
    write_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS, 0);
    write_u32(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT, 0);
    let mut i = 0i32;
    while i <= this.current_stage() as i32 {
        let f = read_usize(this.stages() + i as usize * 4);
        if f != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f)));
            destroy(f, 1);
        }
        i += 1;
    }
    covered!("sbF_8 dutch cup turnover");
    this.set_year(this.year().wrapping_add(1)); // sbF8: the next Dutch Cup
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_UP_RULES));
    let r = rules(this.addr());
    if r == 0 {
        show_error_at(0x9cedd4, 0x204);
        return 0;
    }
    this.set_active(0);
    r
}

/// Comparer for `hol_cup_start_new_season`: only the original (it frees and destroys the old edition); the year up by
/// one (`compare_state_league_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_START_NEW_SEASON);
    compare_state_league_new_season("hol_cup_start_new_season", League(this), || o(this))
}

// ---------- cx02_21: the Dutch Cup rules, predicted positions and staff records (hol_cup.cpp) ----------

/// The Dutch Cup groups: as the Greek Cup's (3 points for a win, 1 for a draw, category 4, the tie-breaks 4, 1, 2, two
/// places through per group), with an 800,000 prize fund.
pub(crate) const DUTCH_CUP_GROUP_RULES: GroupStageRules = GroupStageRules { win: 3, draw: 1, category: 4, tiebreak: [4, 1, 2, 0], slots: 2, prize: Some(0xc3500), bits: None };

/// The Dutch Cup rules: `set_cup_league_rules` with `DUTCH_CUP_GROUP_RULES` and one meeting (checked instruction by
/// instruction against NirLgeCup::set_up_rules: only the tie-break order and the prize change), then the round table.
/// Returns 1.
/// Original: `HolCup::set_up_rules` (0x5f3e70, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_set_up_rules(this: usize) -> u32 {
    covered!("cx02_21 dutch cup rules");
    set_cup_league_rules(League(this), &DUTCH_CUP_GROUP_RULES, 1)
}

/// The Dutch Cup predicted positions: `italian_cup_predicted_positions` with the knockout at stage 19, bands of 20 and
/// the boxes at lines 0x4be and 0x4c6 of hol_cup.cpp (checked instruction by instruction against
/// ItaCup::set_predicted_positions: only the file, the lines, the stage and the band change).
/// Original: `HolCup::set_predicted_positions` (0x5f5120, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_set_predicted_positions(this: usize) {
    italian_cup_predicted_positions(this, 0x9cedd4, (0x4be, 0x4c6), 0x13, 0x14, "cx02_21 dutch cup predicted")
}

/// The Dutch Cup staff records: `italian_cup_staff_records` with the knockout at stage 19 and the group qualification
/// round 0x14 (checked instruction by instruction against ItaCup::update_staff_records_for_status). Returns 0.
/// Original: `HolCup::update_staff_records_for_status` (0x5f4d40, hol_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn hol_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    italian_cup_staff_records(this, club, outcome, stage, game, final_, 0x13, 0x14, "cx02_21 dutch cup group qualified")
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_set_up_rules(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_SET_UP_RULES)(this);
    check_cup_league_rules("hol_cup_set_up_rules", League(this), &DUTCH_CUP_GROUP_RULES, r);
    r
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_CUP_SET_PREDICTED_POSITIONS);
    compare_italian_cup_predicted("hol_cup_set_predicted_positions", this, hol_cup_set_predicted_positions, || o(this));
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_HOL_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("hol_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

// ---------- cx02_24: the Dutch Cup first group table and season honours (hol_cup.cpp) ----------

/// The Dutch Cup's own group (the cup is the league of its first group): four clubs, the first four entrants of the
/// pool (`welsh_cup_group_table` with stride 1; out of memory the box at line 0x196 of hol_cup.cpp and 0), each taken
/// out of the pool, then the group draw news (checked instruction by instruction against WelPrmCup::create_group_table:
/// only the file, the line and the stride change). Returns 1.
/// Original: `HolCup::create_group_table` (0x5f3d70, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_group_table(this: usize) -> u32 {
    welsh_cup_group_table(League(this), 4, 1, 0x9cedd4, 0x196, 0, "cx02_24 dutch cup first group")
}

/// The Dutch Cup's season honours are those of its knockout stage (stage slot 19): the call goes on to that stage's
/// own `record_season_honours` (virtual `comp_vtable::RECORD_SEASON_HONOURS`, a tail jump), whose eax it returns.
/// Original: `HolCup::record_season_honours` (0x5f3f00, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_record_season_honours(this: usize) -> u32 {
    covered!("cx02_24 dutch cup honours");
    let knockout = read_usize(League(this).stages() + 4 * 0x13); // the knockout stage slot
    let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(knockout) + comp_vtable::RECORD_SEASON_HONOURS));
    f(knockout)
}

/// Comparer for `hol_cup_create_group_table` (the plan, original only).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_group_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_CREATE_GROUP_TABLE);
    compare_welsh_cup_group_table("hol_cup_create_group_table", League(this), 4, 1, || o(this))
}

/// Comparer for `hol_cup_record_season_honours` (original only: the honours write the histories).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_record_season_honours(this: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_RECORD_SEASON_HONOURS)(this)
}

// ---------- cx08_16: the Belgian Second Division periods and promotion play-off group (bel_second.cpp) ----------

/// The Belgian Second Division period winner flags (bytes at +0xf6, +0xf7 and +0xf8: 1 once the first, second or third
/// period has its winner) [inference: set_up_rules clears them, update_positions_and_status sets them in turn].
pub(crate) const BEL_SECOND_PERIOD_WON: usize = 0xf6;

/// Rule: the promotion play-off group of the Belgian Second Division: the three period winners (rows already marked 1)
/// are completed to four with the best-placed clubs not yet decided, each marked, announced and given its progress; the
/// four meet in a home-and-away group (stage 3).
///
/// `BelSecond::create_playoff_group()`: the rows with `league_table_row::STATUS` 1 are counted; while fewer than 4, each
/// row in table order with status 0xff gets 1, the status announced (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS`(club,
/// 1, `league::STAGE_INDEX`, 0, 0)) and its progress set (virtual `comp_vtable::SET_CLUB_PROGRESS`(club, the stage
/// index, 2, 2, 7)). The list (`exe::crt_malloc` of 0x10; none: the bel_second.cpp box of line 0x2ac and nothing else)
/// with the first four clubs with status 1; the round table of stage 3 (virtual `comp_vtable::CREATE_SCHEDULE`(3,
/// &rounds, &label, 0)); a League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100, thiscall,
/// ret 0x58: this league, 4 clubs, the list, 2 legs, the competition, the table and its count, the win, draw and
/// category bytes, the tie-breaks, the places (1, 0, 0, 0), the year, 3, the label, importance 0x14, 1, 0, rule bits
/// 0x22, −1, prize fund 0 and prize mode 2) into stage slot 3; the list and the round table freed; no stage: the box of
/// line 0x2c5.
/// Original: `BelSecond::create_playoff_group` (0x420230, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_create_playoff_group(this: usize) {
    let this = League(this);
    let row = |k: i32| LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
    let mut qualified = (0..this.club_count() as i32).filter(|&k| row(k).status() == 1).count() as i32;
    let mut k = 0i32;
    while k < this.club_count() as i32 && qualified < 4 {
        let r = row(k);
        if r.status() == 0xff {
            r.set_status(1);
            qualified += 1;
            let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
            announce(this.addr(), r.club() as usize, 1, this.stage_index() as u32, 0, 0);
            belgian_progress_virtual(this, r.club() as usize);
        }
        k += 1;
    }
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        return show_error_at(0x989b54, 0x2ac);
    }
    covered!("cx08_16 belgian play-off group");
    let (mut n, mut k) = (0usize, 0i32);
    while k < this.club_count() as i32 && n < 4 {
        if row(k).status() == 1 {
            write_usize(list + 4 * n, row(k).club() as usize);
            n += 1;
        }
        k += 1;
    }
    let places: [u8; 4] = [1, 0, 0, 0];
    let (mut rounds, mut label) = (0i16, 0i16);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let table = schedule(this.addr(), 3, &mut rounds, &mut label, 0);
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), 4, list, 2, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32, this.draw_points() as u32,
            this.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, this.year() as u16 as u32, 3, label as u16 as u32, 0x14, 1, 0, 0x22, -1, 0, 2)
    } else {
        0
    };
    write_usize(this.stages() + 0xc, s);
    exe::crt_free(list);
    exe::crt_free(table);
    if read_usize(this.stages() + 0xc) == 0 {
        show_error_at(0x989b54, 0x2c5);
    }
}

/// A Belgian Second Division club's progress at a period or play-off place: virtual `comp_vtable::SET_CLUB_PROGRESS`
/// (club, `league::STAGE_INDEX`, 2, 2, 7).
pub(crate) unsafe fn belgian_progress_virtual(this: League, club: usize) {
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_CLUB_PROGRESS));
    progress(this.addr(), club, this.stage_index() as u32, 2, 2, 7);
}

/// Comparer for `bel_second_create_playoff_group`: only the original (it marks, announces and builds the stage);
/// afterwards stage slot 3 must hold a stage of 4 clubs.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_playoff_group(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_SECOND_CREATE_PLAYOFF_GROUP)(this);
    let s = read_usize(League(this).stages() + 0xc);
    SCOREBOARD.record(s != 0 && League(s).club_count() == 4, || format!("bel_second_create_playoff_group({:#x}): stage {:#x}", this, s));
}

/// Rule: each third of the Belgian Second Division season is a stage of its own with all 18 clubs: the first period
/// (10 rounds), the second and the third (12 each); creating it makes it the current stage.
///
/// `BelSecond::create_period_stage(period)`: the list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; none: the
/// bel_second.cpp box of line 0x346 and nothing else) with the table's clubs in row order; a League_Stage
/// (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100: this league, the club count, the list, 1 leg,
/// the competition, no round table and 0 rounds, the win, draw and category bytes, the tie-breaks, the places (0, 1, 0,
/// 0), the year, the period, the label 0x439 + period (0x43b from the third on), importance 0, 1, 0, rule bits 2, 10
/// for the first period and 12 for the others in the −1 slot, prize fund 0 and prize mode 2) into stage slot `period`
/// (0 without memory, unchecked); `league::CURRENT_STAGE` = the period; the list freed.
/// Original: `BelSecond::create_period_stage` (0x4204d0, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_second_create_period_stage(this: usize, period: u32) {
    let this = League(this);
    let list = exe::crt_malloc((this.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0x989b54, 0x346);
    }
    let mut k: i16 = 0;
    while k < this.club_count() {
        write_usize(list + 4 * k as usize, LeagueTableRow(this.table() + k as usize * league_table_row::SIZE).club() as usize);
        k += 1;
    }
    let (label, rounds) = match period as u8 {
        0 => (0x439u32, 10i32),
        1 => (0x43a, 12),
        _ => (0x43b, 12),
    };
    covered!("cx08_16 belgian period stage");
    let places: [u8; 4] = [0, 1, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), this.club_count() as u16 as u32, list, 1, this.competition().addr(), 0, 0, this.win_points() as u32, this.draw_points() as u32,
            this.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, this.year() as u16 as u32, period, label, 0, 1, 0, 2, rounds, 0, 2)
    } else {
        0
    };
    let g = period as u8 as i8 as i32;
    write_usize(this.stages() + 4 * g as usize, s);
    this.set_current_stage(g as usize);
    exe::crt_free(list);
}

/// Comparer for `bel_second_create_period_stage`: only the original (it builds the stage); afterwards the period's slot
/// must hold a stage and be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_period_stage(this: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_BEL_SECOND_CREATE_PERIOD_STAGE)(this, period);
    let (l, g) = (League(this), period as u8 as i8 as i32);
    let s = read_usize(l.stages() + 4 * g as usize);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == g, || format!("bel_second_create_period_stage({:#x}, {}): stage {:#x}, current {}", this, g, s, l.current_stage() as i32));
}

/// Rule: after the usual table update, the winner of the next period still undecided, once that period's stage is
/// reached and its table leader is marked champion (1), qualifies for the play-off: its row in the league table, if
/// still undecided, is marked 1, the news sent and its progress set; then that period counts as won.
///
/// `BelSecond::update_positions_and_status()`: League::update_positions_and_status (0x684cd0, through its detour); the
/// first period whose flag (`BEL_SECOND_PERIOD_WON` + 0..2) is 0 (none: nothing else); with `league::CURRENT_STAGE` at
/// or past it (period − 1) and the first row of that period stage's table with status 1, its club: each league table row
/// of that club with status 0xff gets 1, BelSecond::send_period_winner_news (0x420ca0, thiscall(club, period), ret 8)
/// and `belgian_progress_virtual`; then the flag of the first period still at 0 becomes 1.
/// Original: `BelSecond::update_positions_and_status` (0x420680, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_update_positions_and_status(this: usize) {
    let l = League(this);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x684cd0usize);
    base(this);
    let Some(period) = (0..3).find(|&p| read_u8(this + BEL_SECOND_PERIOD_WON + p) == 0) else {
        return;
    };
    if (l.current_stage() as i32) < period as i32 {
        return;
    }
    let leader = LeagueTableRow(League(read_usize(l.stages() + 4 * period)).table());
    if leader.status() != 1 {
        return;
    }
    covered!("cx08_16 belgian period winner");
    let club = leader.club() as usize;
    let news: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(0x420ca0usize);
    let mut k = 0i32;
    while k < l.club_count() as i32 {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.club() as usize == club && row.status() == 0xff {
            row.set_status(1);
            news(this, row.club() as usize, period as u32 + 1);
            belgian_progress_virtual(l, row.club() as usize);
        }
        k += 1;
    }
    let first_open = (0..3).find(|&p| read_u8(this + BEL_SECOND_PERIOD_WON + p) == 0).unwrap_or(2);
    write_u8(this + BEL_SECOND_PERIOD_WON + first_open, 1);
}

/// Comparer for `bel_second_update_positions_and_status`: only the original (it updates the table and sends news).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_update_positions_and_status(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_SECOND_UPDATE_POSITIONS_AND_STATUS)(this)
}

// ---------- cx08_17: the Belgian Second Division period winner news and club progress (bel_second.cpp) ----------

/// Rule: a club that wins a third of the Belgian Second Division season gets the news (type 0x11) of its play-off
/// place, sent to the managers of the division.
///
/// `BelSecond::send_period_winner_news(club, period)`: a local NewsItem (`exe::new_newsitem`(0x11, 0)) with the club's id
/// (slot 0), the period (slot 1, its signed byte) and the competition's id (slot 2), sent by News::send_to_division_managers
/// (`exe::news_send_to_division_managers` on `G_NEWS`, with the competition record).
/// Original: `BelSecond::send_period_winner_news` (0x420ca0, bel_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_second_send_period_winner_news(this: usize, club: usize, period: u32) {
    let comp = League(this).competition().addr();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x11, 0);
    exe::newsitem_set_slot(n, 0, read_u32(club));
    exe::newsitem_set_slot(n, 1, period as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 2, read_u32(comp));
    covered!("cx08_17 belgian period winner news");
    exe::news_send_to_division_managers(read_usize(G_NEWS), n, comp);
}

/// Comparer for `bel_second_send_period_winner_news`: only the original (it sends the news).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_send_period_winner_news(this: usize, club: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_BEL_SECOND_SEND_PERIOD_WINNER_NEWS)(this, club, period)
}

/// Rule: the Belgian Second Division progress codes: in the league a period winner (marked 1 in the table) keeps its
/// codes; otherwise the best code 2 to 5 becomes 2 and the worst code 2 to 5 becomes 5; in the play-off group (stage 3)
/// each code goes up by one; elsewhere as they come.
///
/// `BelSecond::set_club_progress(club, stage, current, best, worst)`: the club's entry (`exe::comp_stats_find_club_entry`,
/// unchecked) and its row status in the league table (0xff without a row; the first row of the club, in order). At the
/// stage byte 0xff: status 1 writes nothing; otherwise best 2..=5 → 2 and worst 2..=5 → 5. At stage 3, each code + 1.
/// The bytes go to `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION` and `WORST_POSITION`.
/// Original: `BelSecond::set_club_progress` (0x420d40, bel_second.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn bel_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let l = League(this);
    let e = exe::comp_stats_find_club_entry(l.comp_stats(), club);
    let mut status = 0xffu8;
    let mut k: i16 = 0;
    while k < l.club_count() {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.club() as usize == club {
            status = row.status();
            break;
        }
        k += 1;
    }
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            if status == 1 {
                covered!("cx08_17 belgian period winner keeps progress");
                return;
            }
            if (2..=5).contains(&b) {
                b = 2;
            }
            if (2..=5).contains(&w) {
                w = 5;
            }
        }
        3 => {
            covered!("cx08_17 belgian play-off progress");
            (c, b, w) = (c.wrapping_add(1), b.wrapping_add(1), w.wrapping_add(1));
        }
        _ => {}
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `bel_second_set_club_progress`: side by side on the 3 bytes (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_BEL_SECOND_SET_CLUB_PROGRESS);
    compare_group_championship_progress("bel_second_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || bel_second_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx09_8: the Belgian Third Division period tables: a result, the period stage and its order (bel_third.cpp) ----------

/// The bel_third.cpp source path, for the error boxes.
const BEL_THIRD_SOURCE: usize = 0x989d04;
/// The fixture round prefix of the group A games (the group B games carry 0x420).
const BEL_THIRD_GROUP_A_PREFIX: u16 = 0x41f;
/// The period stage labels: group A periods 1 to 3, then group B periods 1 to 3.
const BEL_THIRD_PERIOD_LABELS: [u16; 6] = [0x45d, 0x45e, 0x45f, 0x460, 0x461, 0x462];
/// Find_or_create_period_stage's answer when there is no such stage (or no memory).
const BEL_THIRD_NO_STAGE: i8 = -2;

/// The label of a group's period stage: group A (prefix 0x41f) 0x45d.., any other prefix 0x460..; period 1, 2, and
/// any other period counts as the third.
fn bel_third_period_label(prefix: u16, period: u8) -> u16 {
    let k = match period {
        1 => 0,
        2 => 1,
        _ => 2,
    };
    BEL_THIRD_PERIOD_LABELS[if prefix == BEL_THIRD_GROUP_A_PREFIX { k } else { 3 + k }]
}

/// The period of a league round: rounds below 10 the first, below 20 the second, the rest the third.
fn bel_third_round_period(round: i16) -> u8 {
    if round < 10 {
        1
    } else if round < 20 {
        2
    } else {
        3
    }
}

/// Adds a Belgian Third Division result: always to the league table (League::add_result `exe::league_add_result`,
/// called directly); a group game (`fixture::STAGE_INDEX` 0xff for group A, 0 for group B) also counts in the table of
/// its group's period: the period of its round (`bel_third_round_period`), the stage found or created by
/// BelThird::find_or_create_period_stage (0x422cf0, through its detour) with the fixture's round prefix, the fixture's
/// stage index set to it meanwhile, and the result added there through the stage's virtual `comp_vtable::ADD_RESULT`
/// with the statistics (`league::COMP_STATS`) set aside, so the period tables write no statistics. Returns 1.
/// Original: `BelThird::add_result` (0x422c50, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_third_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let l = League(this);
    let f = Fixture(fixture);
    exe::league_add_result(this, fixture, arg);
    let stage = f.stage_index();
    if stage != 0xff && stage != 0 {
        return 1;
    }
    covered!("cx09_8 belgian third division period result");
    let period = bel_third_round_period(f.round_number());
    let find: unsafe extern "thiscall" fn(usize, u32, u32, u32) -> i8 = core::mem::transmute(0x422cf0usize);
    f.set_stage_index(find(this, period as u32, f.round_prefix() as u16 as u32, 1) as u8);
    let stats = l.comp_stats();
    l.set_comp_stats(0);
    let s = read_usize(l.stages() + 4 * (f.stage_index() as i8 as isize as usize));
    let add: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(s) + comp_vtable::ADD_RESULT));
    add(s, fixture, arg);
    l.set_comp_stats(stats);
    f.set_stage_index(stage);
    1
}

/// The index of the period stage labelled `label` among stages 1 to `league::CURRENT_STAGE`, if any.
unsafe fn bel_third_period_stage(l: League, label: u16) -> Option<i8> {
    let last = l.current_stage() as i32;
    let mut i: i8 = 1;
    while (i as i32) <= last {
        if League(read_usize(l.stages() + 4 * i as usize)).stage_id() as u16 == label {
            return Some(i);
        }
        i = i.wrapping_add(1);
    }
    None
}

/// Returns the stage index of a group's period table (`bel_third_period_label` of the round prefix and the period),
/// searched among stages 1 to the current one; when missing, -2 unless `create`. To create it: a list of
/// `league::CLUB_COUNT` club pointers (malloc; none: the bel_third.cpp box of line 0x378 and -2) with the clubs of the
/// group's table in row order (group A: this league's table; group B: stage 0's), `league::CURRENT_STAGE` + 1, and a
/// League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100: this league, this league's club
/// count, the list, 1 leg, the competition, no round table and 0 rounds, the win, draw and category bytes, the
/// tie-breaks, the places (0, 1, 0, 0), the year, the new current stage, the label, importance 0, 1, 0, rule bits 2, 10,
/// prize fund 0 and prize mode 2) into that slot (0 without memory); the list freed; stages 1 to the current one sorted
/// by group and period (qsort with BelThird's stage order 0x424380) and each one's `league::STAGE_INDEX` set to its
/// slot; then the search again (without creating).
/// Original: `BelThird::find_or_create_period_stage` (0x422cf0, bel_third.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn bel_third_find_or_create_period_stage(this: usize, period: u32, prefix: u32, create: u32) -> i8 {
    let l = League(this);
    let label = bel_third_period_label(prefix as u16, period as u8);
    if let Some(i) = bel_third_period_stage(l, label) {
        return i;
    }
    if create == 0 {
        return BEL_THIRD_NO_STAGE;
    }
    let clubs = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if clubs == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x378);
        return BEL_THIRD_NO_STAGE;
    }
    covered!("cx09_8 belgian third division period stage");
    let group = if prefix as u16 == BEL_THIRD_GROUP_A_PREFIX { l } else { League(read_usize(l.stages())) };
    let mut k: i16 = 0;
    while k < group.club_count() {
        write_usize(clubs + 4 * k as usize, LeagueTableRow(group.table() + k as usize * league_table_row::SIZE).club() as usize);
        k += 1;
    }
    l.set_current_stage((l.current_stage() as i32 + 1) as usize);
    let places: [u8; 4] = [0, 1, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this, l.club_count() as u16 as u32, clubs, 1, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, places.as_ptr() as usize, l.year() as u16 as u32, l.current_stage() as u8 as u32,
            label as u32, 0, 1, 0, 2, 0xa, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * l.current_stage(), s);
    exe::crt_free(clubs);
    exe::crt_qsort(l.stages() + 4, l.current_stage() as u32, 4, 0x424380usize);
    let mut i: i16 = 1;
    while (i as i32) <= l.current_stage() as i32 {
        League(read_usize(l.stages() + 4 * i as usize)).set_stage_index(i as u8);
        i += 1;
    }
    bel_third_find_or_create_period_stage(this, period, prefix, 0)
}

/// The group and period of a period stage by its label (`BEL_THIRD_PERIOD_LABELS`); any other stage gets the
/// `fallback` dword as its group and its low byte as its period (the original reads its own second argument there).
fn bel_third_stage_order_key(label: u16, fallback: u32) -> (u16, i8) {
    match BEL_THIRD_PERIOD_LABELS.iter().position(|&x| x == label) {
        Some(k) => (if k < 3 { 0x41f } else { 0x420 }, (k % 3 + 1) as i8),
        None => (fallback as u16, fallback as u8 as i8),
    }
}

/// The qsort order of the Belgian Third Division's period stages: by group (0x41f before 0x420), then by period; both
/// differences signed. A stage that is not a period stage takes the second argument's pointer value as its key
/// (a defect of the original, harmless: only period stages are sorted).
/// Original: `bel_third_compare_period_stages` (0x424380, bel_third.cpp, cdecl).
pub(crate) unsafe extern "C" fn bel_third_compare_period_stages(a: *const usize, b: *const usize) -> i32 {
    let (ga, pa) = bel_third_stage_order_key(League(*a).stage_id() as u16, b as u32);
    let (gb, pb) = bel_third_stage_order_key(League(*b).stage_id() as u16, b as u32);
    if ga != gb {
        return ga as i16 as i32 - gb as i16 as i32;
    }
    pa as i32 - pb as i32
}

/// Comparer for `bel_third_add_result`: only the original (it adds the result to the tables); afterwards it must return
/// 1 with the fixture's stage index and the statistics as they were.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let (l, f) = (League(this), Fixture(fixture));
    let (stage, stats) = (f.stage_index(), l.comp_stats());
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_BEL_THIRD_ADD_RESULT)(this, fixture, arg);
    SCOREBOARD.record(r == 1 && f.stage_index() == stage && l.comp_stats() == stats, || format!("bel_third_add_result({:#x}, {:#x}): returned {}, stage {:#x} -> {:#x}, stats {:#x} -> {:#x}", this, fixture, r, stage, f.stage_index(), stats, l.comp_stats()));
    r
}

/// Comparer for `bel_third_find_or_create_period_stage`: only the original (it may create the stage); the answer must
/// be what the copy's search finds afterwards (with `create`, a stage must exist).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_find_or_create_period_stage(this: usize, period: u32, prefix: u32, create: u32) -> i8 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32) -> i8>(IDX_BEL_THIRD_FIND_OR_CREATE_PERIOD_STAGE)(this, period, prefix, create);
    let found = bel_third_period_stage(League(this), bel_third_period_label(prefix as u16, period as u8)).unwrap_or(BEL_THIRD_NO_STAGE);
    SCOREBOARD.record(r == found && (create == 0 || r != BEL_THIRD_NO_STAGE), || format!("bel_third_find_or_create_period_stage({:#x}, {}, {:#x}, {}): original {} copy {}", this, period as u8, prefix as u16, create, r, found));
    r
}

compare_order!(compare_bel_third_compare_period_stages, bel_third_compare_period_stages, IDX_BEL_THIRD_COMPARE_PERIOD_STAGES);

// ---------- cx09_9: the Belgian Third Division period winners and club progress (bel_third.cpp) ----------

/// The Belgian Third Division's period flags: three pairs (+0xfe, +0x100, +0x102), one byte per group (A, then B);
/// 1 once that group's period has its winner.
const BEL_THIRD_PERIOD_WON: [usize; 3] = [0xfe, 0x100, 0x102];

/// Updates the Belgian Third Division tables (League::update_positions_and_status 0x684cd0, through its detour), then
/// for group A (this league) and group B (stage 0): the next period still open (the group's first flag of
/// `BEL_THIRD_PERIOD_WON` at 0; all three set: nothing more for either group, a defect of the original: group B is not
/// looked at once group A has its three winners); its stage (BelThird::find_or_create_period_stage 0x422cf0 with the
/// group's `league::STAGE_ID`, without creating; none: the next group); when that period table's first row has status
/// 1 (decided), its club: each row of the group table with that club and status 0xff gets status 1, the period winner
/// news (BelThird::add_period_winner_news 0x4242e0) and its progress (virtual `comp_vtable::SET_CLUB_PROGRESS` with the
/// league's `league::STAGE_INDEX`, 2, 2 and 7); then the group's first open flag becomes 1.
/// Original: `BelThird::update_positions_and_status` (0x422f70, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_update_positions_and_status(this: usize) {
    let l = League(this);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x684cd0usize); // League::update_positions_and_status
    base(this);
    let find: unsafe extern "thiscall" fn(usize, u32, u32, u32) -> i8 = core::mem::transmute(0x422cf0usize);
    let news: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(0x4242e0usize);
    for g in 0..2usize {
        let group = if g == 0 { l } else { League(read_usize(l.stages())) };
        let Some(period) = BEL_THIRD_PERIOD_WON.iter().position(|&f| read_u8(this + f + g) == 0) else {
            return;
        };
        let period = period as u32 + 1;
        let i = find(this, period, group.stage_id() as u16 as u32, 0);
        if i == -2 {
            continue;
        }
        let table = League(read_usize(l.stages() + 4 * i as isize as usize)).table();
        if LeagueTableRow(table).status() != 1 {
            continue;
        }
        let leader = LeagueTableRow(table).club() as usize;
        let mut k: i32 = 0;
        while k < group.club_count() as i32 {
            let row = LeagueTableRow(group.table() + k as usize * league_table_row::SIZE);
            if row.club() as usize == leader && row.status() == 0xff {
                covered!("cx09_9 belgian third division period winner");
                row.set_status(1);
                news(this, row.club() as usize, period);
                let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_CLUB_PROGRESS));
                progress(this, row.club() as usize, l.stage_index() as u32, 2, 2, 7);
            }
            k += 1;
        }
        let open = BEL_THIRD_PERIOD_WON.iter().position(|&f| read_u8(this + f + g) == 0).unwrap_or(2);
        write_u8(this + BEL_THIRD_PERIOD_WON[open] + g, 1);
    }
}

/// Sends the news of a Belgian Third Division period winner: a local NewsItem (`exe::new_newsitem`(0x11, 0)) with the
/// club's id (slot 0), the period (slot 1, its signed byte) and the competition's id (slot 2), sent to the managers of
/// the division (`exe::news_send_to_division_managers` on `G_NEWS`, with the competition record). The same body as
/// BelSecond's period winner news.
/// Original: `BelThird::add_period_winner_news` (0x4242e0, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_third_add_period_winner_news(this: usize, club: usize, period: u32) {
    let comp = League(this).competition().addr();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x11, 0);
    exe::newsitem_set_slot(n, 0, read_u32(club));
    exe::newsitem_set_slot(n, 1, period as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 2, read_u32(comp));
    covered!("cx09_9 belgian third division period news");
    exe::news_send_to_division_managers(read_usize(G_NEWS), n, comp);
}

/// Stores a club's three progress codes in its Comp_Stats entry (`exe::comp_stats_find_club_entry`, unchecked): in the
/// league and group stages (the stage as a signed byte below 2, the league's 0xff included) each code becomes
/// 3 × code − 2 (byte arithmetic), elsewhere as they come; into `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION`
/// and `WORST_POSITION`.
/// Original: `BelThird::set_club_progress` (0x4241b0, bel_third.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn bel_third_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 2 {
        covered!("cx09_9 belgian third division league progress");
        (c, b, w) = (c.wrapping_mul(3).wrapping_sub(2), b.wrapping_mul(3).wrapping_sub(2), w.wrapping_mul(3).wrapping_sub(2));
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `bel_third_update_positions_and_status`: only the original (it updates the tables and sends news).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_update_positions_and_status(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_UPDATE_POSITIONS_AND_STATUS)(this)
}

/// Comparer for `bel_third_add_period_winner_news`: only the original (it sends the news).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_add_period_winner_news(this: usize, club: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_BEL_THIRD_ADD_PERIOD_WINNER_NEWS)(this, club, period)
}

/// Comparer for `bel_third_set_club_progress`: side by side on the 3 bytes (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_BEL_THIRD_SET_CLUB_PROGRESS);
    compare_group_championship_progress("bel_third_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || bel_third_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx09_10: the Belgian Third Division staff records by status, the stage advance and the title decider (bel_third.cpp) ----------

/// The staff record an outcome of the Belgian Third Division adds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum BelThirdRecord {
    None,
    Promotion,
    Qualified,
    Relegation,
    Champions,
}

/// What `bel_third_update_staff_records_for_status` does for an outcome: the club's table row and the status written
/// on it (if any), the staff record and the value returned.
struct BelThirdStatusPlan {
    row: usize,
    status: Option<u8>,
    record: BelThirdRecord,
    result: i32,
}

/// The group table of a Belgian Third Division club: this league when the club's `club::RESERVE_DIVISION` is Third
/// Division A ([`KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A`]), otherwise stage 0 (group B).
unsafe fn bel_third_group_of(this: League, club: usize) -> usize {
    if read_u32(Club(club).reserve_division().addr()) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A) {
        this.addr()
    } else {
        read_usize(this.stages())
    }
}

/// The plan of the Belgian Third Division status update (no side effects; League::find_club_row
/// `exe::league_find_club_row`(league, club, 0) only looks). In the league and group stages (stage 0xff or 0): status
/// 0 promotion, 1 the qualified record, 3 relegation, all returning 0. Stages 1 to 6 (and any other negative byte): −1.
/// Stage 7, the title decider, on the club's group row (none: −1): status 1 → row status 5 and the champions record, 0;
/// otherwise −1. Stage 8, the promotion play-off: a club of this division (`club::DIVISION` = this competition) is
/// looked up in its group, any other club in the Second Division (the object of
/// [`KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION`]); no row: −1; status 1: our club row 0 and promotion, the Second Division
/// club row 0xfe; status 2 or 0xff: our club row 0xfe, the Second Division club row 3 and relegation; all returning the
/// id of the club's division. Stage 9, the relegation play-off, only for clubs of this division (else −1), on the group
/// row (none: −1): status 1 → 0xfe; 2 or 0xff → 3 and relegation; 0. Stages above 9: 0.
unsafe fn bel_third_status_plan(this: League, club: usize, status: u8, stage: u8) -> BelThirdStatusPlan {
    let plan = |row: usize, status: Option<u8>, record: BelThirdRecord, result: i32| BelThirdStatusPlan { row, status, record, result };
    let none = plan(0, None, BelThirdRecord::None, -1);
    let own = Club(club).division().addr() == this.competition().addr();
    match stage {
        0xff | 0 => match status {
            0 => plan(0, None, BelThirdRecord::Promotion, 0),
            1 => plan(0, None, BelThirdRecord::Qualified, 0),
            3 => plan(0, None, BelThirdRecord::Relegation, 0),
            _ => plan(0, None, BelThirdRecord::None, 0),
        },
        s if (s as i8) < 7 => none,
        7 => {
            let row = exe::league_find_club_row(bel_third_group_of(this, club), club, 0);
            if row == 0 || status != 1 {
                return none;
            }
            plan(row, Some(5), BelThirdRecord::Champions, 0)
        }
        8 => {
            let league = if own { bel_third_group_of(this, club) } else { comp_object_of_key(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION) };
            let row = exe::league_find_club_row(league, club, 0);
            if row == 0 {
                return none;
            }
            let id = read_i32(Club(club).division().addr());
            match status {
                1 if own => plan(row, Some(0), BelThirdRecord::Promotion, id),
                1 => plan(row, Some(0xfe), BelThirdRecord::None, id),
                2 | 0xff if own => plan(row, Some(0xfe), BelThirdRecord::None, id),
                2 | 0xff => plan(row, Some(3), BelThirdRecord::Relegation, id),
                _ => plan(row, None, BelThirdRecord::None, id),
            }
        }
        9 => {
            if !own {
                return none;
            }
            let row = exe::league_find_club_row(bel_third_group_of(this, club), club, 0);
            if row == 0 {
                return none;
            }
            match status {
                1 => plan(row, Some(0xfe), BelThirdRecord::None, 0),
                2 | 0xff => plan(row, Some(3), BelThirdRecord::Relegation, 0),
                _ => plan(row, None, BelThirdRecord::None, 0),
            }
        }
        _ => plan(0, None, BelThirdRecord::None, 0),
    }
}

/// Updates the staff records by a club's outcome in the Belgian Third Division (`bel_third_status_plan`): the row
/// status first, then the record on the Staff_Records object (`G_STAFF_RECORDS`, with this competition): promotion
/// weighs 0x64; the qualified record is (0, 0x458, 0x2d). Returns the plan's value.
/// Original: `BelThird::update_staff_records_for_status` (0x4230d0, bel_third.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn bel_third_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> i32 {
    let l = League(this);
    let p = bel_third_status_plan(l, club, status as u8, stage as u8);
    if let Some(s) = p.status {
        LeagueTableRow(p.row).set_status(s);
    }
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match p.record {
        BelThirdRecord::None => {}
        BelThirdRecord::Promotion => {
            covered!("cx09_10 belgian third division promotion record");
            exe::staff_records_add_promotion_record(records, club, comp, 0x64);
        }
        BelThirdRecord::Qualified => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0, 0x458, 0x2d),
        BelThirdRecord::Relegation => exe::staff_records_add_relegation_record(records, club, comp),
        BelThirdRecord::Champions => {
            covered!("cx09_10 belgian third division title decider");
            exe::staff_records_add_league_champions_record(records, club, comp);
        }
    }
    p.result
}

/// Moves the Belgian Third Division to its next stage: past the last stage (`league::CURRENT_STAGE` at or past
/// `league::STAGE_COUNT` − 1) the bel_third.cpp box of line 0x567; otherwise once the Second Division (the object of
/// [`KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION`]) is complete (its virtual `comp_vtable::CHECK_COMPLETE` with 0 and 1, the
/// low byte) the current stage goes up by one, and on reaching 7 the title decider (0x423710), the promotion play-off
/// (0x423880) and the relegation play-off (0x423ba0) are built, through their detours.
/// Original: `BelThird::advance_stage` (0x423640, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_advance_stage(this: usize) {
    let l = League(this);
    if l.current_stage() as i32 >= l.stage_count() as i32 - 1 {
        return show_error_at(BEL_THIRD_SOURCE, 0x567);
    }
    let second = comp_object_of_key(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION);
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(second) + comp_vtable::CHECK_COMPLETE));
    if complete(second, 0, 1) == 0 {
        return;
    }
    l.set_current_stage((l.current_stage() as i32 + 1) as usize);
    if l.current_stage() as i32 == 7 {
        covered!("cx09_10 belgian third division play-offs");
        for build in [0x423710usize, 0x423880, 0x423ba0] {
            let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(build);
            f(this);
        }
    }
}

/// Builds the Belgian Third Division title decider: the leaders of group A (this league's first table row) and group B
/// (stage 0's), the round table through virtual `comp_vtable::CREATE_SCHEDULE` (7, &rounds, &extra, 0) and a Cup_Stage
/// (`exe::crt_operator_new`(0xb2); Cup_Stage::Cup_Stage 0x522e00: this league, 2 clubs, the pair, the rounds (word),
/// the competition, the table, the year, stage 7, 1, the extra (word), 0x14, 1, 0, 0, 0) into stage slot 7. Without a
/// stage: the box of line 0x59a and nothing else (the round table is not freed: a leak of the original). With one:
/// Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)), the round table freed and `league::CURRENT_STAGE` = 7.
/// Original: `BelThird::create_title_decider_stage` (0x423710, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_title_decider_stage(this: usize) {
    let l = League(this);
    let pair = [LeagueTableRow(l.table()).club() as usize, LeagueTableRow(League(read_usize(l.stages())).table()).club() as usize];
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 7, &mut rounds, &mut extra, 0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        construct(p, this, 2, pair.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 7, 1,
                  extra as u16 as u32, 0x14, 1, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 7, stage);
    if stage == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x59a);
    }
    covered!("cx09_10 belgian third division title decider stage");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(7);
}

/// Comparer for `bel_third_update_staff_records_for_status`: only the original (it adds the records); the copy's plan,
/// made before, must give the same return and the same row status.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> i32 {
    let p = bel_third_status_plan(League(this), club, status as u8, stage as u8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> i32>(IDX_BEL_THIRD_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    let row_ok = p.status.map_or(true, |s| LeagueTableRow(p.row).status() == s);
    SCOREBOARD.record(r == p.result && row_ok, || format!("bel_third_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} {:?} row {:#x} status {:?}", this, club, status as u8, stage as u8, r, p.result, p.record, p.row, p.status));
    r
}

/// Comparer for `bel_third_advance_stage`: only the original (it builds the play-offs).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_advance_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_ADVANCE_STAGE)(this)
}

/// Comparer for `bel_third_create_title_decider_stage`: only the original (it builds the stage); afterwards stage 7
/// must exist and be the current one, with the two group leaders.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_title_decider_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_TITLE_DECIDER_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 7);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 7, || format!("bel_third_create_title_decider_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

// ---------- cx09_11: the Belgian Third Division promotion and relegation play-offs (bel_third.cpp) ----------

/// The Cup_Stage constructor (0x522e00, thiscall, ret 0x3c): the parent league, the club count, the club list, the
/// rounds, the competition, the round table, the year, the stage, 1, the extra, 0x14, three words and the seed list.
type BelThirdCupStageCtor = unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize;

/// Tops up a group's play-off places to three: counting the rows of `group`'s table with `league_table_row::STATUS` 1,
/// then while fewer than three, each row still undecided (0xff), in table order, gets status 1, the announcement
/// (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS` of this league with (club, 1, `league::STAGE_INDEX`, 0, 0)) and its
/// progress (virtual `comp_vtable::SET_CLUB_PROGRESS` with (club, `league::STAGE_INDEX`, 2, 2, 7)).
unsafe fn bel_third_top_up_playoff_clubs(this: League, group: League) {
    let row_at = |k: i32| LeagueTableRow(group.table() + k as usize * league_table_row::SIZE);
    let mut n = (0..group.club_count() as i32).filter(|&k| row_at(k).status() == 1).count();
    let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_CLUB_PROGRESS));
    let mut k: i16 = 0;
    while k < group.club_count() && n < 3 {
        let row = row_at(k as i32);
        if row.status() == 0xff {
            covered!("cx09_11 belgian third division play-off place");
            row.set_status(1);
            n += 1;
            announce(this.addr(), row.club() as usize, 1, this.stage_index() as u32, 0, 0);
            progress(this.addr(), row.club() as usize, this.stage_index() as u32, 2, 2, 7);
        }
        k += 1;
    }
}

/// Builds the Belgian Third Division promotion play-off: each group topped up to three play-off clubs
/// (`bel_third_top_up_playoff_clubs`, group A then group B); a list of seven: group A's first three clubs with status
/// 1 (table order) in slots 0, 2 and 4, group B's in slots 5, 3 and 1, and in slot 6 the club in 16th place of the
/// division above (the object of `league::UPPER_DIVISION_ID`; its table row 15); the round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (8, &rounds, &extra, 0) and a Cup_Stage (`exe::crt_operator_new`(0xb2); 0x522e00:
/// this league, 7 clubs, the list, the rounds, the competition, the table, the year, stage 8, 1, the extra, 0x14, 1, 0,
/// 0, no seeds) into stage slot 8. Without a stage: the bel_third.cpp box of line 0x611 (the table is not freed). With
/// one: Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)), the table freed and `league::CURRENT_STAGE` = 8. A
/// group with fewer than three marked clubs leaves its slots as the original's stack had them (here 0).
/// Original: `BelThird::create_promotion_playoff_stage` (0x423880, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_promotion_playoff_stage(this: usize) {
    let l = League(this);
    let b = League(read_usize(l.stages()));
    bel_third_top_up_playoff_clubs(l, l);
    bel_third_top_up_playoff_clubs(l, b);
    let mut list = [0usize; 7];
    let mut s: i16 = 0;
    let mut k: i16 = 0;
    while k < l.club_count() && s < 6 {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.status() == 1 {
            list[s as usize] = row.club() as usize;
            s += 2;
        }
        k += 1;
    }
    let (mut s, mut k): (i16, i16) = (5, 0);
    while k < b.club_count() && s > 0 {
        let row = LeagueTableRow(b.table() + k as usize * league_table_row::SIZE);
        if row.status() == 1 {
            list[s as usize] = row.club() as usize;
            s -= 2;
        }
        k += 1;
    }
    let upper = League(read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * l.upper_division_id() as usize));
    list[6] = LeagueTableRow(upper.table() + 15 * league_table_row::SIZE).club() as usize; // the 16th of the division above
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 8, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: BelThirdCupStageCtor = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 7, list.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 8, 1,
                  extra as u16 as u32, 0x14, 1, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 8, stage);
    if stage == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x611);
    }
    covered!("cx09_11 belgian third division promotion play-off");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(8);
}

/// The Belgian Fourth Division keys (A to D).
const BEL_FOURTH_DIVISIONS: [usize; 4] = [KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_A, KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_B,
    KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_C, KEY_CLUB_COMP_BELGIAN_FOURTH_DIVISION_D];
/// The Belgian Third Division's four stored club ids: the Fourth Division clubs promoted directly.
const BEL_THIRD_PROMOTED_FOURTH: usize = 0xee;

/// Builds the Belgian Third Division relegation play-off: the clubs of the Fourth Divisions A to D (club index 0 to
/// `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`, a signed word; with a nation and a `club::DIVISION` whose id is one of the
/// four keys) into a list of up to 100 (stops at 100); fewer than 16 (or no club to scan): the bel_third.cpp box of line
/// 0x64a and nothing else. The list ordered by `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 16) (cdecl); the
/// ids of the first four go to the four stored clubs (+0xee, +0xf2, +0xf6, +0xfa: promoted directly); the next twelve
/// and the last clubs with status 2 of group A and of group B (both tables scanned over this league's club count) make
/// the fourteen; either group without one: the box of line 0x66a. The round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (9, &rounds, &extra, 0) and a Cup_Stage (0x522e00: this league, 14 clubs, the list,
/// the rounds, the competition, the table, the year, stage 9, 1, the extra, 0x14, 0, 0, 0, the seeds: 2 for the twelve
/// Fourth Division clubs and 1 for the two Third Division clubs) into stage slot 9. Without a stage: the box of line
/// 0x678 (the table is not freed). With one: Cup::set_up_round(0), the table freed and `league::CURRENT_STAGE` = 9.
/// Original: `BelThird::create_relegation_playoff_stage` (0x423ba0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_relegation_playoff_stage(this: usize) {
    let l = League(this);
    let b = League(read_usize(l.stages()));
    let mut pool = [0usize; 100];
    let mut n: i16 = 0;
    let count = read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT);
    let mut i: i16 = 0;
    while (i as i32) < count {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if read_u32(club.addr() + club::NATION) != 0 && division != 0 && BEL_FOURTH_DIVISIONS.iter().any(|&k| read_u32(division) == read_u32(k)) {
            pool[n as usize] = club.addr();
            n += 1;
            if n == 100 {
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    if n < 16 {
        return show_error_at(BEL_THIRD_SOURCE, 0x64a);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(pool.as_mut_ptr() as usize, n as u32, 0x10);
    for k in 0..4 {
        write_u32(this + BEL_THIRD_PROMOTED_FOURTH + 4 * k, read_u32(pool[k]));
    }
    let mut list = [0usize; 14];
    list[..12].copy_from_slice(&pool[4..16]);
    let mut k: i32 = 0;
    while k < l.club_count() as i32 {
        let ra = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if ra.status() == 2 {
            list[12] = ra.club() as usize;
        }
        let rb = LeagueTableRow(b.table() + k as usize * league_table_row::SIZE);
        if rb.status() == 2 {
            list[13] = rb.club() as usize;
        }
        k += 1;
    }
    if list[12] == 0 || list[13] == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x66a);
    }
    let seeds: [u8; 14] = [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1];
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 9, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: BelThirdCupStageCtor = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 0xe, list.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 9, 1,
                  extra as u16 as u32, 0x14, 0, 0, 0, seeds.as_ptr() as usize)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 9, stage);
    if stage == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x678);
    }
    covered!("cx09_11 belgian third division relegation play-off");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(9);
}

/// Comparer for `bel_third_create_promotion_playoff_stage`: only the original (it builds the stage); afterwards stage 8
/// must exist and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_promotion_playoff_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_PROMOTION_PLAYOFF_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 8);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 8, || format!("bel_third_create_promotion_playoff_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Comparer for `bel_third_create_relegation_playoff_stage`: only the original (it shuffles and builds the stage);
/// afterwards stage 9 must exist and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_relegation_playoff_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_RELEGATION_PLAYOFF_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 9);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 9, || format!("bel_third_create_relegation_playoff_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

// ---------- cx09_12: the Belgian Third Division table, rules and predicted positions (bel_third.cpp) ----------

/// The Belgian Third Division group size.
const BEL_THIRD_GROUP_SIZE: i16 = 0x10;

/// Whether a club belongs in the Belgian Third Division group A table: its `club::DIVISION` is the Third Division
/// ([`KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION`]) and its `club::RESERVE_DIVISION` is Third Division A.
unsafe fn bel_third_in_group_a(club: Club) -> bool {
    let (division, reserve) = (club.division().addr(), club.reserve_division().addr());
    division != 0 && reserve != 0 && read_u32(reserve) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A)
        && read_u32(division) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION)
}

/// The number of club records scanned by the Belgian Third Division: `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`, read
/// again at each step as the original does.
unsafe fn bel_third_club_scan_count() -> i32 {
    read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT)
}

/// Fills the Belgian Third Division group A table: `league::CLUB_COUNT` = 16. In the 2001 season (`league::YEAR` =
/// 2001) Third Divisions A and B become one: every club whose `club::DIVISION` is A or B keeps it in
/// `club::RESERVE_DIVISION` and gets this competition as its division. The table (`exe::crt_malloc` of 16 × 0x3b into
/// `league::TABLE`; none: the bel_third.cpp box of line 0x22e and 0) takes, in club order, the clubs of group A
/// (`bel_third_in_group_a`) through League::init_table_row (`exe::league_init_table_row`(row, club, 0, 0)); a 17th
/// club shows the box of line 0x23f and loses its division (`club::DIVISION` = 0, a defect of the original). Returns 1
/// when the table is full.
/// Original: `BelThird::fill_league_table` (0x4224e0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_fill_league_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(BEL_THIRD_GROUP_SIZE);
    if l.year() as u16 == 0x7d1 {
        let mut i = 0i32;
        while i < bel_third_club_scan_count() {
            let club = club_at(i as isize);
            let division = club.division().addr();
            if division != 0 && (read_u32(division) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_A) || read_u32(division) == read_u32(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_B)) {
                covered!("cx09_12 belgian third division merged");
                club.set_reserve_division(club.division());
                club.set_division(l.competition());
            }
            i += 1;
        }
    }
    let table = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(league_table_row::SIZE as u32));
    l.set_table(table);
    if table == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x22e);
        return 0;
    }
    let mut row: u8 = 0;
    let mut i = 0i32;
    while i < bel_third_club_scan_count() {
        let club = club_at(i as isize);
        if bel_third_in_group_a(club) {
            if row as i8 as i16 >= l.club_count() {
                show_error_at(BEL_THIRD_SOURCE, 0x23f);
                write_usize(club.addr() + club::DIVISION, 0);
                break;
            }
            exe::league_init_table_row(this, row as u32, club.addr(), 0, 0);
            row = row.wrapping_add(1);
        }
        i += 1;
    }
    (row as i8 as i16 == l.club_count()) as u32
}

/// The rule writes of the Belgian Third Division (offset, size, value): two legs; 3 points for a win, 1 for a draw,
/// match category 2; club sides; tie-breakers 3, 1, 2, 0; places 1, 0, 1, 2; the six period flags cleared; the Second
/// Division above and no division below; 4 substitutes named and 3 substitutions; rule bits 0x43.
unsafe fn bel_third_rules() -> Vec<(usize, u8, u32)> {
    vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 3), (0xc6, 1, 1), (0xc7, 1, 2), (0xc8, 1, 0),
         (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 1), (0xc1, 1, 2), (0x102, 1, 0), (0x100, 1, 0), (0xfe, 1, 0), (0x103, 1, 0), (0x101, 1, 0),
         (0xff, 1, 0), (0x1c, 4, read_u32(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION)), (0x4a, 1, 3), (0x20, 4, 0xffff_ffff), (0x49, 1, 4),
         (0xd9, 2, 0x43)]
}

/// Sets up the Belgian Third Division rules (`bel_third_rules`), then builds the main-stage round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (−1, &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0) into `league::ROUND_DATES`
/// (`fra_first_apply_league_rules`). Returns 1.
/// Original: `BelThird::set_up_rules` (0x4226f0, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_set_up_rules(this: usize) -> u32 {
    covered!("cx09_12 belgian third division rules");
    fra_first_apply_league_rules(League(this), &bel_third_rules())
}

/// The predicted positions of a league played in two groups, given to `emit` as (club, position): for group A (this
/// league's table) and then group B (stage 0's), the clubs in row order (the league's `league::CLUB_COUNT` of them, or
/// each group's own with `own_count`), sorted by qsort with the strength order 0x4b07d0, the k-th getting
/// `step` x k + 1 (a byte), each group emitted right after its sort. `list` is the scratch list.
unsafe fn two_group_predicted_positions(l: League, list: usize, own_count: bool, step: u8, mut emit: impl FnMut(usize, u8)) {
    for g in [-1i8, 0] {
        let group = if g == -1 { l } else { League(read_usize(l.stages() + 4 * g as usize)) };
        let n = if own_count { group.club_count() } else { l.club_count() };
        let mut k: i16 = 0;
        while k < n {
            write_usize(list + 4 * k as usize, LeagueTableRow(group.table() + k as usize * league_table_row::SIZE).club() as usize);
            k += 1;
        }
        exe::crt_qsort(list, n as i32 as u32, 4, 0x4b07d0usize);
        let mut k: i16 = 0;
        while k < n {
            emit(read_usize(list + 4 * k as usize), (k as u8).wrapping_mul(step).wrapping_add(1));
            k += 1;
        }
    }
}

/// Gives the Belgian Third Division clubs their predicted positions (`two_group_predicted_positions`: the league's
/// club count for both groups, 3k + 1), stored through
/// Comp_Stats::set_club_final_position (`exe::comp_stats_set_club_final_position`). Without statistics
/// (`league::COMP_STATS`): the bel_third.cpp box of line 0x6bf; without memory for the list (malloc of the club count ×
/// 4): the box of line 0x6c7. The list is freed.
/// Original: `BelThird::set_predicted_positions` (0x424030, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x6bf);
    }
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(BEL_THIRD_SOURCE, 0x6c7);
    }
    covered!("cx09_12 belgian third division predicted positions");
    two_group_predicted_positions(l, list, false, 3, |club, position| {
        exe::comp_stats_set_club_final_position(l.comp_stats(), club, position as u32);
    });
    exe::crt_free(list);
}

/// Comparer for `bel_third_fill_league_table`: only the original (it may merge the divisions); afterwards the table
/// must hold, in order, the clubs of group A as the copy picks them, and the return must match.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_fill_league_table(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_THIRD_FILL_LEAGUE_TABLE)(this);
    let l = League(this);
    if l.table() == 0 {
        return r;
    }
    let picked: Vec<usize> = (0..bel_third_club_scan_count()).map(|i| club_at(i as isize)).filter(|&c| bel_third_in_group_a(c)).map(|c| c.addr()).take(l.club_count() as usize).collect();
    let rows: Vec<usize> = (0..picked.len()).map(|k| LeagueTableRow(l.table() + k * league_table_row::SIZE).club() as usize).collect();
    let full = (picked.len() == l.club_count() as usize) as u32;
    SCOREBOARD.record(rows == picked && r == full, || format!("bel_third_fill_league_table({:#x}): returned {} copy {}, table {:x?} copy {:x?}", this, r, full, rows, picked));
    r
}

/// Comparer for `bel_third_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_THIRD_SET_UP_RULES);
    compare_nation_league_rules("bel_third_set_up_rules", League(this), bel_third_rules(), || o(this), || bel_third_set_up_rules(this))
}

/// Comparer for `bel_third_set_predicted_positions`: only the original (it writes the statistics); afterwards each club's
/// `comp_stats_club::FINAL_POSITION` must be the copy's (its sort on a local list).
pub(crate) unsafe extern "thiscall" fn compare_bel_third_set_predicted_positions(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_SET_PREDICTED_POSITIONS)(this);
    let l = League(this);
    if l.comp_stats() == 0 || l.club_count() <= 0 {
        return;
    }
    let mut list = vec![0usize; l.club_count() as usize];
    let mut plan = Vec::new();
    two_group_predicted_positions(l, list.as_mut_ptr() as usize, false, 3, |c, p| plan.push((c, p)));
    let wrong: Vec<(usize, u8, u8)> = plan.iter().filter_map(|&(c, p)| {
        let e = exe::comp_stats_find_club_entry(l.comp_stats(), c);
        let got = if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 };
        (got != p).then_some((c, p, got))
    }).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("bel_third_set_predicted_positions({:#x}): (club, copy, original) {:x?}", this, wrong));
}

// ---------- cx09_13: the Belgian Third Division constructor and its group B stage (bel_third.cpp) ----------

/// The Belgian Third Division vtable.
const BEL_THIRD_VTABLE: usize = 0x967b48;

/// The Belgian Third Division as a nation division, for the constructor's comparer (`compare_nation_division_ctor`):
/// no bench written, the Belgian discipline rule, 10 stages (group B, the six period tables, the title decider and the
/// two play-offs) and the error box lines of the rules, the table, the fixtures, the order and the statistics.
const BEL_THIRD_DIVISION: NationDivision = NationDivision {
    vtable: BEL_THIRD_VTABLE,
    bench: None,
    discipline: discipline_rule::BELGIUM_LEAGUE,
    stages: 10,
    set_up_rules: 0x4226f0,
    create_table: 0x4224e0,
    source_file: BEL_THIRD_SOURCE,
    box_lines: [0x4a, 0x51, 0x67, 0x58, 0x60],
};

/// Builds the second group of a league played in two groups (stage 0): the round table through virtual
/// `comp_vtable::CREATE_SCHEDULE` (0, &rounds, &extra, 0); a list of `league::CLUB_COUNT` clubs (malloc; none: the box
/// of `lines[0]`) with, in club order (index 0 to `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`, read again at each step), the
/// clubs whose `club::RESERVE_DIVISION` id is the group's `key` and whose `club::DIVISION` is this competition; one past
/// the count shows the box of `lines[1]` and loses its division (`club::DIVISION` = 0, a defect of the original), and
/// the scan goes on. Short of the count: the box of `lines[2]`. Then a League_Stage (`exe::crt_operator_new`(0xee);
/// 0x68b100: this league, the club count, the list, `legs`, the competition, the round table, the rounds, the win, draw
/// and category bytes, the tie-breaks, the places (+0xbe), the year, stage 0, the extra as its label, the importance,
/// 1, 0, the rule bits `league::LEAGUE_FLAGS`, −1, 0, 2) into stage slot 0; none: the box of `lines[3]`; otherwise the
/// list and the round table freed and `league::CURRENT_STAGE` = 0. On the error paths the round table (and the list)
/// are not freed (leaks of the original). Returns whether the stage was built.
unsafe fn create_second_group_stage(l: League, key: usize, legs: u32, file: usize, lines: [u32; 4]) -> bool {
    let this = l.addr();
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 0, &mut rounds, &mut extra, 0);
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(file, lines[0]);
        return false;
    }
    let mut n: i16 = 0;
    let mut i = 0i32;
    while i < bel_third_club_scan_count() {
        let club = club_at(i as isize);
        let (division, reserve) = (club.division().addr(), club.reserve_division().addr());
        if division != 0 && reserve != 0 && read_u32(reserve) == read_u32(key) && division == l.competition().addr() {
            if n >= l.club_count() {
                show_error_at(file, lines[1]);
                write_usize(club.addr() + club::DIVISION, 0);
            } else {
                write_usize(list + 4 * n as usize, club.addr());
                n += 1;
            }
        }
        i += 1;
    }
    if n < l.club_count() {
        show_error_at(file, lines[2]);
        return false;
    }
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this, l.club_count() as u16 as u32, list, legs, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this + league::TIEBREAKS, this + 0xbe, l.year() as u16 as u32, 0, extra as u16 as u32, l.importance() as u32, 1, 0,
            l.league_flags() as u16 as u32, -1, 0, 2) // +0xbe: the places
    } else {
        0
    };
    write_usize(l.stages(), s);
    if s == 0 {
        show_error_at(file, lines[3]);
        return false;
    }
    exe::crt_free(list);
    exe::crt_free(table);
    l.set_current_stage(0);
    true
}

/// Builds the Belgian Third Division group B (`create_second_group_stage`): the clubs that came from Third Division B,
/// home and away (2 legs), with the bel_third.cpp boxes of lines 0x2d8, 0x2e9, 0x2f6 and 0x301.
/// Original: `BelThird::create_group_b_stage` (0x422970, bel_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_third_create_group_b_stage(this: usize) {
    if create_second_group_stage(League(this), KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION_B, 2, BEL_THIRD_SOURCE, [0x2d8, 0x2e9, 0x2f6, 0x301]) {
        covered!("cx09_13 belgian third division group b");
    }
}

/// Builds the Belgian Third Division: League::League (`exe::new_league`), the competition record, the vtable, the
/// year and the Belgian discipline rule; then the saved state (`exe::league_load_from_temp_file`(1)): loaded, done.
/// Otherwise a new league: stage index 0xff, current stage −1, 10 stages and their vector (malloc of 0x28, unchecked);
/// then, each failure showing the bel_third.cpp box of its line and ending: the rules (BelThird::set_up_rules 0x4226f0,
/// line 0x4a), the table (BelThird::fill_league_table 0x4224e0, 0x51), the order (`exe::league_sort_table`(0), 0x58:
/// before the fixtures, unlike the other divisions), the statistics (operator new of 0x5ce and
/// `exe::new_comp_stats` into `league::COMP_STATS`, 0x60) and the fixtures (`exe::league_create_fixtures`, 0x67); then
/// the group B stage (0x422970) and the predicted positions (0x424030), all called directly (through their detours).
/// Returns the object.
/// Original: `BelThird::BelThird` (0x4216f0, bel_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_bel_third(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    exe::new_league(this);
    write_usize(this + league::COMPETITION, record);
    write_usize(this, BEL_THIRD_VTABLE);
    l.set_year(year as u16 as i16);
    l.set_discipline_rule(discipline_rule::BELGIUM_LEAGUE);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this;
    }
    covered!("cx09_13 new belgian third division");
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(10);
    l.set_stages(exe::crt_malloc(0x28));
    let call = |f: usize| {
        let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
        f(this)
    };
    if call(0x4226f0) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x4a);
        return this;
    }
    if call(0x4224e0) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x51);
        return this;
    }
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x58);
        return this;
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x60);
        return this;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(BEL_THIRD_SOURCE, 0x67);
        return this;
    }
    for f in [0x422970usize, 0x424030] {
        let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(f);
        f(this);
    }
    this
}

/// Comparer for `bel_third_create_group_b_stage`: only the original (it builds the stage); afterwards stage 0 must exist
/// and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_create_group_b_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_THIRD_CREATE_GROUP_B_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages());
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 0, || format!("bel_third_create_group_b_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Comparer for `construct_bel_third`: only the original (it allocates and loads files), checked by
/// `compare_nation_division_ctor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_bel_third(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_BEL_THIRD);
    compare_nation_division_ctor("construct_bel_third", League(this), year, record, &BEL_THIRD_DIVISION, || o(this, year, record))
}

// ---------- sbE_5: the Eerste Divisie play-off groups, staff records and fate news text (hol_first.cpp) ----------

/// Rule: the Eerste Divisie promotion play-off: the period winners (rows already marked 1) are completed to six with the
/// best-placed clubs not yet decided (each marked, announced and given its progress), joined by the Eredivisie's two
/// play-off clubs (status 2); the eight play in two home-and-away groups of four (stages 4 and 5), the first and the
/// last of the eight swapping groups.
///
/// `HolFirst::create_play_off_groups()`: the rows with `league_table_row::STATUS` 1 are counted; while fewer than 6,
/// each row in table order with status 0xff gets 1, the status announced (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS`
/// (club, 1, `league::STAGE_INDEX`, 0, 0)) and its progress set (`belgian_progress_virtual`). The list (`exe::crt_malloc`
/// of 0x20; none: the hol_first.cpp (0x9cee08) box at line 0x2a9 and nothing else) with the first six clubs with status
/// 1, then the Eredivisie's (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) clubs with status 2 in table order
/// (League::get_table_row, no bound on the row) until there are eight; list[0] and list[7] swapped. For stage 4 and then
/// stage 5: the round table (virtual `comp_vtable::CREATE_SCHEDULE`(stage, &rounds, &label, 0)); `league::RELEGATED_COUNT`
/// = 0 (before the first group); a League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100,
/// thiscall, ret 0x58: this league, 4 clubs, list[0..4] or list[4..8], 2 legs, the competition, the table and its
/// rounds, the win, draw and category bytes, the tie-breaks (4, 1, 2, 0), the places (this league's four counts from `league::PROMOTED_COUNT`), the year,
/// the stage, the label, importance 0x14, 1, 0, rule bits 0x22, −1, prize fund 0 and prize mode 2) into stage slot 4 or
/// 5; the first round table freed after its stage, then the list and the second round table. With both stages
/// `league::CURRENT_STAGE` = 5, otherwise the box of line 0x2e6.
/// Original: `HolFirst::create_play_off_groups` (0x5f6720, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_create_play_off_groups(this: usize) {
    let l = League(this);
    let row = |k: i32| LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
    let mut qualified = (0..l.club_count() as i32).filter(|&k| row(k).status() == 1).count() as i32;
    let mut k = 0i32;
    while k < l.club_count() as i32 && qualified < 6 {
        let r = row(k);
        if r.status() == 0xff {
            r.set_status(1);
            qualified += 1;
            let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::ANNOUNCE_TEAM_STATUS));
            announce(this, r.club() as usize, 1, l.stage_index() as u32, 0, 0);
            belgian_progress_virtual(l, r.club() as usize);
        }
        k += 1;
    }
    let list = exe::crt_malloc(0x20);
    if list == 0 {
        return show_error_at(0x9cee08, 0x2a9);
    }
    covered!("sbE_5 eerste divisie play-off groups");
    let (mut n, mut k) = (0usize, 0i32);
    while k < l.club_count() as i32 && n < 6 {
        if row(k).status() == 1 {
            write_usize(list + 4 * n, row(k).club() as usize);
            n += 1;
        }
        k += 1;
    }
    let premier = comp_by_global(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION);
    let mut k = 0i32;
    while n < 8 {
        if read_u8(exe::league_get_table_row(premier, k) + league_table_row::STATUS) == 2 { // sbE_5: the Eredivisie's play-off clubs
            write_usize(list + 4 * n, read_usize(exe::league_get_table_row(premier, k)));
            n += 1;
        }
        k += 1;
    }
    let (first, last) = (read_usize(list), read_usize(list + 0x1c));
    write_usize(list, last);
    write_usize(list + 0x1c, first);
    let tiebreaks: [u8; 4] = [4, 1, 2, 0];
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let mut tables = [0usize; 2];
    for (g, stage) in [4u32, 5].into_iter().enumerate() {
        let (mut rounds, mut label) = (0i16, 0i16);
        tables[g] = schedule(this, stage, &mut rounds, &mut label, 0);
        if g == 0 {
            write_u8(this + league::RELEGATED_COUNT, 0);
        }
        let p = exe::crt_operator_new(0xee);
        let s = if p != 0 {
            let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
            ctor(p, this, 4, list + 0x10 * g, 2, l.competition().addr(), tables[g], rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
                l.match_category() as u32, tiebreaks.as_ptr() as usize, this + league::PROMOTED_COUNT, l.year() as u16 as u32, stage, label as u16 as u32, 0x14, 1, 0, 0x22, -1, 0, 2) // the places: the four counts from PROMOTED_COUNT
        } else {
            0
        };
        write_usize(l.stages() + 4 * stage as usize, s);
        if g == 0 {
            exe::crt_free(tables[0]);
        }
    }
    exe::crt_free(list);
    exe::crt_free(tables[1]);
    if read_usize(l.stages() + 0x10) != 0 && read_usize(l.stages() + 0x14) != 0 {
        l.set_current_stage(5);
    } else {
        show_error_at(0x9cee08, 0x2e6);
    }
}

/// Comparer for `hol_first_create_play_off_groups`: only the original (it marks, announces and builds the stages);
/// afterwards stage slots 4 and 5 must hold stages of 4 clubs and 5 be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_play_off_groups(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_FIRST_CREATE_PLAY_OFF_GROUPS)(this);
    let l = League(this);
    let (a, b) = (read_usize(l.stages() + 0x10), read_usize(l.stages() + 0x14));
    let ok = a != 0 && b != 0 && League(a).club_count() == 4 && League(b).club_count() == 4 && l.current_stage() as i32 == 5;
    SCOREBOARD.record(ok, || format!("hol_first_create_play_off_groups({:#x}): stages {:#x} {:#x}, current {}", this, a, b, l.current_stage() as i32));
}

/// What the Eerste Divisie's staff records routine does (no side effects): the record, the row whose status it writes
/// with the status, and the result.
pub(crate) struct DutchRecordPlan {
    record: Option<PlayOffRecord>,
    row: Option<(usize, u8)>,
    result: u32,
}

/// The plan of `hol_first_update_staff_records_for_status`. Season (stage 0xff), by status: 5 the title, 0 promotion
/// (weight 0x64), 1 the play-off place (the qualified record with 0xa0, 0, 0x28), 3 relegation; the result 0. The
/// periods (stage below 4, signed): status 1 the play-off place; the result −1. The play-off groups (stages 4 and 5): an
/// Eerste Divisie club (its division the id of `KEY_CLUB_COMP_DUTCH_TOTO_DIVISION`, read without a null check) found in
/// this table: status 0 promotion (weight 0x32) with the row's status 0 and the result the Eerste Divisie's id, status
/// 0xfe the row's status 0xfe and −1; otherwise (not found, another status or another club) the Eredivisie
/// (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) table: status 0 the row's status 0xfe (stays up), status 0xfe relegation
/// with the row's status 3, both with the result the Eredivisie's id; not found: 0. Other stages: 0.
/// Defect of the original [inference]: the relegation record of an Eredivisie club names the Eerste Divisie's competition
/// (this league's `league::COMPETITION`), not the Eredivisie's.
pub(crate) unsafe fn dutch_record_plan(this: League, club: Club, status: u8, stage: u8) -> DutchRecordPlan {
    let none = DutchRecordPlan { record: None, row: None, result: 0 };
    if stage == 0xff {
        let record = match status {
            5 => PlayOffRecord::Champions,
            0 => PlayOffRecord::Promotion(0x64),
            1 => PlayOffRecord::Qualified,
            3 => PlayOffRecord::Relegation,
            _ => return none,
        };
        return DutchRecordPlan { record: Some(record), ..none };
    }
    if (stage as i8) < 4 {
        return DutchRecordPlan { record: (status == 1).then_some(PlayOffRecord::Qualified), row: None, result: 0xffff_ffff };
    }
    if stage != 4 && stage != 5 {
        return none;
    }
    if read_u32(club.division().addr()) == read_u32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) {
        if let Some(row) = table_row_of_club(this.table(), this.club_count(), club.addr()).filter(|_| status == 0 || status == 0xfe) {
            return if status == 0 {
                DutchRecordPlan { record: Some(PlayOffRecord::Promotion(0x32)), row: Some((row, 0)), result: read_u32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) }
            } else {
                DutchRecordPlan { record: None, row: Some((row, 0xfe)), result: 0xffff_ffff }
            };
        }
    }
    let premier = League(comp_by_global(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION));
    match table_row_of_club(premier.table(), premier.club_count(), club.addr()) {
        Some(row) if status == 0 => DutchRecordPlan { record: None, row: Some((row, 0xfe)), result: read_u32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) },
        Some(row) if status == 0xfe => DutchRecordPlan { record: Some(PlayOffRecord::Relegation), row: Some((row, 3)), result: read_u32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) },
        _ => none,
    }
}

/// Rule: the Eerste Divisie's staff records: in the season the title, promotion, the play-off place and relegation; a
/// period winner gets the play-off place; in the play-off groups the Eerste Divisie club that wins its group goes up
/// (promotion record) and the Eredivisie club that does not win its group goes down (relegation record), the table
/// statuses telling who stays where.
///
/// `dutch_record_plan` carried out: the records into `G_STAFF_RECORDS` (Staff_Records::add_league_champions_record,
/// add_promotion_record with the weight, add_qualified_for_round_record with 0xa0, 0, 0x28, add_relegation_record), all
/// with this league's competition; then the row's status. Returns the plan's result. The last three arguments are not
/// read.
/// Original: `HolFirst::update_staff_records_for_status` (0x5f6ee0, hol_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn hol_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    let l = League(this);
    let plan = dutch_record_plan(l, Club(club), status as u8, stage as u8);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match plan.record {
        Some(PlayOffRecord::Champions) => exe::staff_records_add_league_champions_record(records, club, comp),
        Some(PlayOffRecord::Promotion(weight)) => exe::staff_records_add_promotion_record(records, club, comp, weight),
        Some(PlayOffRecord::Qualified) => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0xa0, 0, 0x28),
        Some(PlayOffRecord::Relegation) => exe::staff_records_add_relegation_record(records, club, comp),
        None => {}
    }
    if let Some((row, s)) = plan.row {
        covered!("sbE_5 eerste divisie play-off status");
        write_u8(row + league_table_row::STATUS, s); // sbE_5: the play-off group's verdict
    }
    plan.result
}

/// Comparer for `hol_first_update_staff_records_for_status`: only the original runs (it adds records); its result and
/// the status of the planned row against the plan.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_HOL_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    let plan = dutch_record_plan(League(this), Club(club), status as u8, stage as u8);
    let r = o(this, club, status, stage, a4, a5, a6);
    let row_ok = plan.row.map_or(true, |(row, s)| read_u8(row + league_table_row::STATUS) == s);
    SCOREBOARD.record(r == plan.result && row_ok, || format!("hol_first_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={:#x} rust={:#x} row {:?}", this, club, status as u8, stage as u8, r, plan.result, plan.row));
    r
}

/// The text of an Eerste Divisie play-off group result into the shared buffer (`PRAISE_TEXT_BUFFER`): with the
/// competition (`format` takes the club's short gender byte twice, the competition's twice, the club's short name and the
/// competition's short name) or without it (the club's gender twice and its name).
unsafe fn dutch_play_off_text(club: Club, comp: usize, format: usize, with_comp: bool) {
    let g = club.short_gender_name() as i8 as i32;
    if with_comp {
        let cg = read_i8(comp + competition::SHORT_GENDER_NAME) as i32;
        story_lang!(PRAISE_TEXT_BUFFER, format, g, g, cg, cg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    } else {
        story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    }
}

/// Rule: the fate news text of an Eerste Divisie club in the play-off groups (stages 4 and 5): the group winner (outcome
/// 0) of the Eerste Divisie "win promotion" (with a news item, "have won promotion through the {competition} playoffs"),
/// of the Eredivisie "avoid relegation" (with a news item, "have won their {competition} playoff group"); a club that
/// does not win (outcome 0xfe) "relegated" (with a news item, "have failed to win their {competition} playoff group");
/// any other outcome, nothing. The other stages get the common text.
///
/// Outside stages 4 and 5: Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, a7 = 0, the rest as they came).
/// Otherwise the Eerste Divisie is told apart by a7 (the club's division id) against
/// `KEY_CLUB_COMP_DUTCH_TOTO_DIVISION`, the news item by a9; the texts 0x9cef28, 0x9cef4c, 0x9ceeb8, 0x9ceedc, 0x9cee44
/// and 0x9cee64 into the shared buffer (`dutch_play_off_text`), then the buffer set in `text` (`exe::text_set_string`)
/// with the club's link (0x7d5) and the competition's link (0x7d0, this league's `league::COMPETITION`), both always.
/// Original: `HolFirst::build_fate_news_text` (0x5f7110, hol_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn hol_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    if stage as u8 != 4 && stage as u8 != 5 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
    }
    let club = club_at(club_id as isize);
    let comp = League(this).competition().addr();
    let first = a7 == read_u32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION);
    let with_comp = news != 0;
    let format = match (outcome as u8, first, with_comp) {
        (0, true, true) => 0x9cef4c,   // "... have won promotion through the ... playoffs"
        (0, true, false) => 0x9cef28,  // "... win promotion"
        (0, false, true) => 0x9ceedc,  // "... have won their ... playoff group"
        (0, false, false) => 0x9ceeb8, // "... avoid relegation"
        (0xfe, _, true) => 0x9cee64,   // "... have failed to win their ... playoff group"
        (0xfe, _, false) => 0x9cee44,  // "... relegated"
        _ => return,
    };
    covered!("sbE_5 eerste divisie play-off text");
    dutch_play_off_text(club, comp, format, with_comp);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club.addr());
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// Comparer for `hol_first_build_fate_news_text`: in the play-off groups, side by side with `compare_text_writer` (the
/// original into the caller's Text, the copy into a local one); in the other stages only the original (the common text
/// writes the news object).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_hol_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_HOL_FIRST_BUILD_FATE_NEWS_TEXT);
    let play_off = (stage as u8 == 4 || stage as u8 == 5) && (outcome as u8 == 0 || outcome as u8 == 0xfe);
    if play_off && text != 0 {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| hol_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("hol_first_build_fate_news_text(club {}, outcome {}, stage {}, news {})", club_id, outcome as u8, stage as u8, news != 0));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

// ---------- rx12_3: the German awards: the object, its fourteen awards and the season's end (award/germany_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\germany_awards.cpp" (the error boxes).
const GERMANY_AWARDS_CPP: usize = 0x9cd500;
/// `GermanyAwards::init_awards(file)` (0x5df790, thiscall, ret 4), through its hook.
const FN_GERMANY_AWARDS_INIT: usize = 0x5df790;

/// The German awards' class: the vtable 0x96b3b8, Germany (`KEY_NATION_GERMANY`), nation id 0xa, type 1, with month
/// ratings (the error box at line 0x50 when they cannot be built).
const GERMANY_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96b3b8, nation_key: Some(KEY_NATION_GERMANY), nation_id: 0xa, kind: 1,
    month_ratings: Some((GERMANY_AWARDS_CPP, 0x50)) };

/// Builds the German awards (`nation_awards_construct` with `GERMANY_AWARDS`): the saved awards with a file, else the
/// month ratings and `GermanyAwards::init_awards(file)`. Returns this.
/// Original: `GermanyAwards::GermanyAwards` (0x5df650, germany_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn germany_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &GERMANY_AWARDS, file, core::mem::transmute(FN_GERMANY_AWARDS_INIT))
}

/// Builds the fourteen German awards (`nation_awards_build`, the error box at line 0x78), kind 1, no scope: the German
/// goalkeeper (national and world reputations 6000/2000), sweeper, defender and midfielder (6500/2000), striker
/// (7000/2500) and player of the year (7500/2500), no competition; for the First Division the team of the week (team
/// award, 0/0, span 1, mode 2), the player of the month (a month award from August of the current year to May of the
/// next, 6000/2000), the manager of the year (6000/2000, not for players) and the top goalscorer (5000/2000, option
/// 1); the same four for the Second Division (4500/1000 and 3000/1000).
/// Original: `GermanyAwards::init_awards` (0x5df790, germany_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn germany_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_GERMAN_FIRST_DIVISION), k(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, players]);
    let month = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Month([n, i, k(key), national, world, comp, 7, y, 4, y + 1, f, 1]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 2, f, 1]);
    let specs = [
        year(0, KEY_STAFF_COMP_GERMAN_GOALKEEPER_OF_THE_YEAR, 6000, 2000, u32::MAX, 0, 1),
        year(1, KEY_STAFF_COMP_GERMAN_SWEEPER_OF_THE_YEAR, 6500, 2000, u32::MAX, 0, 1),
        year(2, KEY_STAFF_COMP_GERMAN_DEFENDER_OF_THE_YEAR, 6500, 2000, u32::MAX, 0, 1),
        year(3, KEY_STAFF_COMP_GERMAN_MIDFIELDER_OF_THE_YEAR, 6500, 2000, u32::MAX, 0, 1),
        year(4, KEY_STAFF_COMP_GERMAN_STRIKER_OF_THE_YEAR, 7000, 2500, u32::MAX, 0, 1),
        year(5, KEY_STAFF_COMP_GERMAN_PLAYER_OF_THE_YEAR, 7500, 2500, u32::MAX, 0, 1), // rx12_3: the player of the year
        team(6, KEY_STAFF_COMP_GERMAN_FIRST_DIVISION_TEAM_OF_THE_WEEK, d1),
        month(7, KEY_STAFF_COMP_GERMAN_FIRST_DIVISION_PLAYER_OF_THE_MONT, 6000, 2000, d1),
        year(8, KEY_STAFF_COMP_GERMAN_FIRST_DIVISION_MANAGER_OF_THE_YEA, 6000, 2000, d1, 0, 0),
        year(9, KEY_STAFF_COMP_GERMAN_FIRST_DIVISION_TOP_GOALSCORER, 5000, 2000, d1, 1, 1),
        team(10, KEY_STAFF_COMP_GERMAN_SECOND_DIVISION_TEAM_OF_THE_WEEK, d2),
        month(11, KEY_STAFF_COMP_GERMAN_SECOND_DIVISION_PLAYER_OF_THE_MON, 4500, 1000, d2),
        year(12, KEY_STAFF_COMP_GERMAN_SECOND_DIVISION_MANAGER_OF_THE_YE, 4500, 1000, d2, 0, 0),
        year(13, KEY_STAFF_COMP_GERMAN_SECOND_DIVISION_TOP_GOALSCORER, 3000, 1000, d2, 1, 1),
    ];
    covered!("rx12_3 german awards built");
    nation_awards_build(this, &specs, GERMANY_AWARDS_CPP, 0x78);
}

/// The German awards' day: on 6 June (`awards_day_is`, month index 5), the goalkeeper, sweeper, defender, midfielder
/// and striker of the year from the year ratings' top three (`award_top_three_from_ratings`, Germans, position masks
/// 1, 2, 4, 0x10 and 0x40), the First and Second Division top goalscorers (statistic 2), the player of the year (top
/// three, any position) and the managers of the year of both divisions. Every day, on the nation's season end day
/// (`is_season_end_day`), the two month awards move on (today's year); then the base daily update.
/// Original: `GermanyAwards::daily_update` (0x5dfd70, germany_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn germany_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 6, 5) { // rx12_3: 6 June
        covered!("rx12_3 german awards day");
        let ger = read_i32(KEY_NATION_GERMANY);
        for (k, mask) in [(0, 1), (1, 2), (2, 4), (3, 0x10), (4, 0x40)] { // rx12_3: the positions of the year
            award_top_three_from_ratings(this, today, nation_award(this, k), [ger, ger, -1, -1, -1, mask, 0x11]);
        }
        let (d1, d2) = (KEY_CLUB_COMP_GERMAN_FIRST_DIVISION, KEY_CLUB_COMP_GERMAN_SECOND_DIVISION);
        award_player_of_year(this, d1, today, nation_award(this, 9), [-1, 0, 2, -1, -1, -1, -1]);
        award_player_of_year(this, d2, today, nation_award(this, 13), [-1, 0, 2, -1, -1, -1, -1]);
        award_top_three_from_ratings(this, today, nation_award(this, 5), [ger, ger, -1, -1, -1, -1, 0x11]);
        award_manager_of_year(this, today, nation_award(this, 8), d1);
        award_manager_of_year(this, today, nation_award(this, 12), d2);
    }
    if is_season_end_day(read_usize(this + nation_awards_fields::NATION), today) {
        covered!("rx12_3 month awards move on");
        let year = read_u16(today + cm_date::YEAR);
        month_award_start_new_season(nation_award(this, 7), year);
        month_award_start_new_season(nation_award(this, 11), year);
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_germany_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_GERMANY_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &GERMANY_AWARDS, 14, "germany_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_germany_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_GERMANY_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "germany_awards_init");
}

/// Comparer for `germany_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_germany_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_GERMANY_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_4: the German players of the month (award/germany_awards.cpp) ----------

/// The German month: the First Division player of the month (award 7) with no age limit and the Second Division's
/// (award 11) up to 20 (`award_month_player`, from the nation's month ratings).
/// Original: `GermanyAwards::on_month_change` (0x5dff40, germany_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn germany_awards_on_month_change(this: usize) {
    covered!("rx12_4 german players of the month");
    award_month_player(this, nation_award(this, 7), -1); // rx12_4: the First Division player
    award_month_player(this, nation_award(this, 11), 0x14); // rx12_4: the Second Division player, up to 20
}

/// Comparer for `germany_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_germany_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_GERMANY_AWARDS_ON_MONTH_CHANGE)(this)
}

// ---------- rx12_7: the Belgian awards: the object, its eleven awards and their days (award/belgium_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\belgium_awards.cpp" (the error box).
const BELGIUM_AWARDS_CPP: usize = 0x989dfc;
/// `BelgiumAwards::init_awards(file)` (0x424510, thiscall, ret 4), through its hook.
const FN_BELGIUM_AWARDS_INIT: usize = 0x424510;

/// The Belgian awards' class: the vtable 0x967bfc, Belgium (`KEY_NATION_BELGIUM`), nation id 4, type 1, no month
/// ratings.
const BELGIUM_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x967bfc, nation_key: Some(KEY_NATION_BELGIUM), nation_id: 4, kind: 1, month_ratings: None };

/// Builds the Belgian awards (`nation_awards_construct` with `BELGIUM_AWARDS`): the saved awards with a file, else
/// `BelgiumAwards::init_awards(file)`. Returns this.
/// Original: `BelgiumAwards::BelgiumAwards` (0x424480, belgium_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn belgium_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &BELGIUM_AWARDS, file, core::mem::transmute(FN_BELGIUM_AWARDS_INIT))
}

/// Builds the eleven Belgian awards (`nation_awards_build`, the error box at line 0x69), no scope: the manager of the
/// year (national and world reputations 6000/1500, kind 1, not for players) and the golden boot (5000/2500, kind 0),
/// no competition; for the First Division the team of the week (team award, 0/0, span 1, mode 0), the top goalscorer
/// (3000/1500, option 1), the goalkeeper (5000/1500) and the young player of the year (4000/1500); for the Second
/// Division the team of the week, the top goalscorer (1500/750) and the revelation of the year (1000/700); for the
/// Third Division the team of the week and the top goalscorer (750/350); the year awards but the golden boot are kind
/// 1.
/// Original: `BelgiumAwards::init_awards` (0x424510, belgium_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn belgium_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2, d3) = (k(KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION), k(KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION), k(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, 1]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 0, f, 1]);
    let specs = [
        AwardSpec::Year([n, 0, k(KEY_STAFF_COMP_BELGIAN_MANAGER_OF_THE_YEAR), 6000, 1500, u32::MAX, 1, 0, 0, f, 0]),
        AwardSpec::Year([n, 1, k(KEY_STAFF_COMP_BELGIAN_GOLDEN_BOOT), 5000, 2500, u32::MAX, 0, 0, 0, f, 1]), // rx12_7: the golden boot
        team(2, KEY_STAFF_COMP_BELGIAN_FIRST_DIVISION_TEAM_OF_THE_WEEK, d1),
        year(3, KEY_STAFF_COMP_BELGIAN_FIRST_DIVISION_TOP_GOALSCORER, 3000, 1500, d1, 1),
        year(4, KEY_STAFF_COMP_BELGIAN_FIRST_DIVISION_GOALKEEPER_OF_THE, 5000, 1500, d1, 0),
        year(5, KEY_STAFF_COMP_BELGIAN_FIRST_DIVISION_YOUNG_PLAYER_OF_T, 4000, 1500, d1, 0),
        team(6, KEY_STAFF_COMP_BELGIAN_SECOND_DIVISION_TEAM_OF_THE_WEEK, d2),
        year(7, KEY_STAFF_COMP_BELGIAN_SECOND_DIVISION_TOP_GOALSCORER, 1500, 750, d2, 1),
        year(8, KEY_STAFF_COMP_BELGIAN_SECOND_DIVISION_REVELATION_OF_TH, 1000, 700, d2, 0),
        team(9, KEY_STAFF_COMP_BELGIAN_THIRD_DIVISION_TEAM_OF_THE_WEEK, d3),
        year(10, KEY_STAFF_COMP_BELGIAN_THIRD_DIVISION_TOP_GOALSCORER, 750, 350, d3, 1),
    ];
    covered!("rx12_7 belgian awards built");
    nation_awards_build(this, &specs, BELGIUM_AWARDS_CPP, 0x69);
}

/// The Belgian awards' days: on 29 December (`awards_day_is`, month index 11), the golden boot (award 1) from the year
/// ratings (`award_player_of_year_from_ratings`, Belgian players, with the filters as the original passes them); on 6
/// June, from each division's season statistics (`award_player_of_year`): the manager of the year (First Division),
/// the First Division top goalscorer (statistic 2), goalkeeper (positions 1) and young player (up to 23) of the year,
/// the Second and Third Division top goalscorers and the Second Division revelation (up to 23); then, every day, the
/// base daily update.
/// Original: `BelgiumAwards::daily_update` (0x4249c0, belgium_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn belgium_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x1d, 0xb) { // rx12_7: 29 December
        covered!("rx12_7 belgian golden boot");
        award_player_of_year_from_ratings(this, today, nation_award(this, 1), [-1, read_i32(KEY_NATION_BELGIUM), -1, -1, -1, 0, -1]);
    }
    if awards_day_is(today, 6, 5) { // rx12_7: 6 June
        covered!("rx12_7 belgian year awards");
        let (d1, d2, d3) = (KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION, KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION, KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION);
        award_manager_of_year(this, today, nation_award(this, 0), d1);
        award_player_of_year(this, d1, today, nation_award(this, 3), [-1, 0, 2, -1, -1, -1, -1]);
        award_player_of_year(this, d1, today, nation_award(this, 4), [-1, 1, 0x11, -1, -1, -1, -1]); // rx12_7: the goalkeeper
        award_player_of_year(this, d1, today, nation_award(this, 5), [0x17, 0, 0x11, -1, -1, -1, -1]); // rx12_7: the young player, up to 23
        award_player_of_year(this, d2, today, nation_award(this, 7), [-1, 0, 2, -1, -1, -1, -1]);
        award_player_of_year(this, d3, today, nation_award(this, 10), [-1, 0, 2, -1, -1, -1, -1]);
        award_player_of_year(this, d2, today, nation_award(this, 8), [0x17, 0, 0x11, -1, -1, -1, -1]);
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_belgium_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_BELGIUM_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &BELGIUM_AWARDS, 11, "belgium_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_belgium_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_BELGIUM_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "belgium_awards_init");
}

/// Comparer for `belgium_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_belgium_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_BELGIUM_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_8: the Dutch awards: the object, its ten awards and their days (award/holland_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\holland_awards.cpp" (the error box).
const HOLLAND_AWARDS_CPP: usize = 0x9cf014;
/// `HollandAwards::init_awards(file)` (0x5f9070, thiscall, ret 4), through its hook.
const FN_HOLLAND_AWARDS_INIT: usize = 0x5f9070;

/// The Dutch awards' class: the vtable 0x96ba74, Holland (`KEY_NATION_HOLLAND`), nation id 0xb, type 1, no month
/// ratings.
const HOLLAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96ba74, nation_key: Some(KEY_NATION_HOLLAND), nation_id: 0xb, kind: 1, month_ratings: None };

/// Builds the Dutch awards (`nation_awards_construct` with `HOLLAND_AWARDS`): the saved awards with a file, else
/// `HollandAwards::init_awards(file)`. Returns this.
/// Original: `HollandAwards::HollandAwards` (0x5f8fe0, holland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn holland_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &HOLLAND_AWARDS, file, core::mem::transmute(FN_HOLLAND_AWARDS_INIT))
}

/// Builds the ten Dutch awards (`nation_awards_build`, the error box at line 0x67), no scope: the manager of the year
/// (national and world reputations 6000/1500, kind 1, not for players), the goalkeeper (5000/1500) and the young
/// player of the year (6000/2500), kind 0, no competition; for the KPN Telecompetitie (the premier division) the team
/// of the week (team award, 0/0, span 1, mode 0), the player (kind 1) and the top goalscorer (kind 1, option 1) of the
/// year and the golden boot (kind 0), all 6000/2500; for the Toto division the team of the week, the player of the year
/// (kind 1) and the golden boot (kind 0), 4000/1000.
/// Original: `HollandAwards::init_awards` (0x5f9070, holland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn holland_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION), k(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, kind: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, kind, 0, option, f, players]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 0, f, 1]);
    let specs = [
        year(0, KEY_STAFF_COMP_DUTCH_MANAGER_OF_THE_YEAR, 6000, 1500, u32::MAX, 1, 0, 0),
        year(1, KEY_STAFF_COMP_DUTCH_GOALKEEPER_OF_THE_YEAR, 5000, 1500, u32::MAX, 0, 0, 1),
        year(2, KEY_STAFF_COMP_DUTCH_YOUNG_PLAYER_OF_THE_YEAR, 6000, 2500, u32::MAX, 0, 0, 1),
        team(3, KEY_STAFF_COMP_DUTCH_PREMIER_DIVISION_TEAM_OF_THE_WEEK, d1),
        year(4, KEY_STAFF_COMP_DUTCH_PREMIER_DIVISION_PLAYER_OF_THE_YEA, 6000, 2500, d1, 1, 0, 1), // rx12_8: the player of the year
        year(5, KEY_STAFF_COMP_DUTCH_PREMIER_DIVISION_TOP_GOALSCORER, 6000, 2500, d1, 1, 1, 1),
        year(6, KEY_STAFF_COMP_DUTCH_PREMIER_DIVISION_GOLDEN_BOOT, 6000, 2500, d1, 0, 0, 1),
        team(7, KEY_STAFF_COMP_DUTCH_FIRST_DIVISION_TEAM_OF_THE_WEEK, d2),
        year(8, KEY_STAFF_COMP_DUTCH_FIRST_DIVISION_PLAYER_OF_THE_YEAR, 4000, 1000, d2, 1, 0, 1),
        year(9, KEY_STAFF_COMP_DUTCH_FIRST_DIVISION_GOLDEN_BOOT, 4000, 1000, d2, 0, 0, 1),
    ];
    covered!("rx12_8 dutch awards built");
    nation_awards_build(this, &specs, HOLLAND_AWARDS_CPP, 0x67);
}

/// The Dutch awards' days: on 20 December (`awards_day_is`, month index 11), the golden boots of the KPN
/// Telecompetitie (award 6) and of the Toto division (award 9) from the year ratings
/// (`award_player_of_year_from_ratings`, Dutch players of that competition, with the filters as the original passes
/// them); on 25 March, from the KPN Telecompetitie's season statistics (`award_player_of_year`): the manager of the
/// year, the goalkeeper (positions 1), the young player (up to 21), the player (statistic 0x11) and the top goalscorer
/// (statistic 2) of the year, then the Toto division player of the year; then, every day, the base daily update.
/// Original: `HollandAwards::daily_update` (0x5f94c0, holland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn holland_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x14, 0xb) { // rx12_8: 20 December
        covered!("rx12_8 dutch golden boots");
        let hol = read_i32(KEY_NATION_HOLLAND);
        award_player_of_year_from_ratings(this, today, nation_award(this, 6), [-1, hol, -1, -1, read_i32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION), 0, -1]);
        award_player_of_year_from_ratings(this, today, nation_award(this, 9), [-1, hol, -1, -1, read_i32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION), 0, -1]);
    }
    if awards_day_is(today, 0x19, 2) { // rx12_8: 25 March
        covered!("rx12_8 dutch year awards");
        let (d1, d2) = (KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION);
        award_manager_of_year(this, today, nation_award(this, 0), d1);
        award_player_of_year(this, d1, today, nation_award(this, 1), [-1, 1, 0x11, -1, -1, -1, -1]); // rx12_8: the goalkeeper
        award_player_of_year(this, d1, today, nation_award(this, 2), [0x15, 0, 0x11, -1, -1, -1, -1]); // rx12_8: the young player, up to 21
        award_player_of_year(this, d1, today, nation_award(this, 4), [-1, 0, 0x11, -1, -1, -1, -1]);
        award_player_of_year(this, d1, today, nation_award(this, 5), [-1, 0, 2, -1, -1, -1, -1]);
        award_player_of_year(this, d2, today, nation_award(this, 8), [-1, 0, 0x11, -1, -1, -1, -1]);
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_holland_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_HOLLAND_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &HOLLAND_AWARDS, 10, "holland_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_holland_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_HOLLAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "holland_awards_init");
}

/// Comparer for `holland_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_holland_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_HOLLAND_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_9: the Danish awards: the object, its ten awards and their days (award/denmark_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\denmark_awards.cpp" (the error box).
const DENMARK_AWARDS_CPP: usize = 0x9b8ee0;
/// `DenmarkAwards::init_awards(file)` (0x554e50, thiscall, ret 4), through its hook.
const FN_DENMARK_AWARDS_INIT: usize = 0x554e50;

/// The Danish awards' class: the vtable 0x96984c, Denmark (`KEY_NATION_DENMARK`), nation id 6, type 1, no month
/// ratings.
const DENMARK_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96984c, nation_key: Some(KEY_NATION_DENMARK), nation_id: 6, kind: 1, month_ratings: None };

/// The three Danish divisions in award order: the competition key and the first award of its block (the team of the
/// week, then the player and the young player of the year).
const DENMARK_DIVISIONS: [(usize, usize); 3] = [(KEY_CLUB_COMP_DANISH_PREMIER_DIVISION, 1), (KEY_CLUB_COMP_DANISH_FIRST_DIVISION, 4),
    (KEY_CLUB_COMP_DANISH_SECOND_DIVISION, 7)];

/// Builds the Danish awards (`nation_awards_construct` with `DENMARK_AWARDS`): the saved awards with a file, else
/// `DenmarkAwards::init_awards(file)`. Returns this.
/// Original: `DenmarkAwards::DenmarkAwards` (0x554dc0, denmark_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn denmark_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &DENMARK_AWARDS, file, core::mem::transmute(FN_DENMARK_AWARDS_INIT))
}

/// Builds the ten Danish awards (`nation_awards_build`, the error box at line 0x67), no scope: the Danish player of the
/// year (national and world reputations 6000/2500, kind 0, no competition); then for each division (`DENMARK_DIVISIONS`)
/// the team of the week (team award, 0/0, span 1, mode 0), the player and the young player of the year (kind 1): the
/// Premier Division's 5000/1500 and 4500/1000, the First Division's 3000/0 and 2000/0, the Second Division's 2000/0 and
/// 1000/0.
/// Original: `DenmarkAwards::init_awards` (0x554e50, denmark_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn denmark_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2, d3) = (k(KEY_CLUB_COMP_DANISH_PREMIER_DIVISION), k(KEY_CLUB_COMP_DANISH_FIRST_DIVISION), k(KEY_CLUB_COMP_DANISH_SECOND_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, 0, f, 1]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 1, 0, f, 1]);
    let specs = [
        AwardSpec::Year([n, 0, k(KEY_STAFF_COMP_DANISH_PLAYER_OF_THE_YEAR), 6000, 2500, u32::MAX, 0, 0, 0, f, 1]), // rx12_9: the player of the year
        team(1, KEY_STAFF_COMP_DANISH_PREMIER_DIVISION_TEAM_OF_THE_WEEK, d1),
        year(2, KEY_STAFF_COMP_DANISH_PREMIER_DIVISION_PLAYER_OF_THE_YE, 5000, 1500, d1),
        year(3, KEY_STAFF_COMP_DANISH_PREMIER_DIVISION_YOUNG_PLAYER_OF, 4500, 1000, d1),
        team(4, KEY_STAFF_COMP_DANISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, d2),
        year(5, KEY_STAFF_COMP_DANISH_FIRST_DIVISION_PLAYER_OF_THE_YEAR, 3000, 0, d2),
        year(6, KEY_STAFF_COMP_DANISH_FIRST_DIVISION_YOUNG_PLAYER_OF_TH, 2000, 0, d2),
        team(7, KEY_STAFF_COMP_DANISH_SECOND_DIVISION_TEAM_OF_THE_WEEK, d3),
        year(8, KEY_STAFF_COMP_DANISH_SECOND_DIVISION_PLAYER_OF_THE_YEA, 2000, 0, d3),
        year(9, KEY_STAFF_COMP_DANISH_SECOND_DIVISION_YOUNG_PLAYER_OF_Y, 1000, 0, d3),
    ];
    covered!("rx12_9 danish awards built");
    nation_awards_build(this, &specs, DENMARK_AWARDS_CPP, 0x67);
}

/// The Danish awards' days: on 20 December (`awards_day_is`, month index 11), the Danish player of the year (award 0)
/// from the year ratings (`award_player_of_year_from_ratings`, Danish players, with the filters as the original passes
/// them); on 6 June, for each division (`DENMARK_DIVISIONS`) from its season statistics (`award_player_of_year`), the
/// player (statistic 0x11) and the young player (up to 21) of the year; then, every day, the base daily update.
/// Original: `DenmarkAwards::daily_update` (0x5552a0, denmark_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn denmark_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0x14, 0xb) { // rx12_9: 20 December
        covered!("rx12_9 danish player of the year");
        award_player_of_year_from_ratings(this, today, nation_award(this, 0), [read_i32(KEY_NATION_DENMARK), -1, -1, -1, -1, 0, -1]);
    }
    if awards_day_is(today, 6, 5) { // rx12_9: 6 June
        covered!("rx12_9 danish division awards");
        for (comp, first) in DENMARK_DIVISIONS {
            award_player_of_year(this, comp, today, nation_award(this, first + 1), [-1, 0, 0x11, -1, -1, -1, -1]);
            award_player_of_year(this, comp, today, nation_award(this, first + 2), [0x15, 0, 0x11, -1, -1, -1, -1]); // rx12_9: the young player, up to 21
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_denmark_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_DENMARK_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &DENMARK_AWARDS, 10, "denmark_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_denmark_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_DENMARK_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "denmark_awards_init");
}

/// Comparer for `denmark_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_denmark_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_DENMARK_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_10: the Belgian, Dutch and Danish teams of the week (award/belgium_awards.cpp, holland_awards.cpp, denmark_awards.cpp) ----------

/// Builds the team of the week of a Belgian team award: only for the three divisions' teams of the week (awards 2, 6
/// and 9 of the table).
/// Original: `BelgiumAwards::update_team_of_the_week` (0x424b60, belgium_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn belgium_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &[2, 6, 9]);
}

/// Builds the team of the week of a Dutch team award: only for the two divisions' teams of the week (awards 3 and 7).
/// Original: `HollandAwards::update_team_of_the_week` (0x5f9670, holland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn holland_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &[3, 7]);
}

/// Builds the team of the week of a Danish team award: only for the three divisions' teams of the week (awards 1, 4
/// and 7).
/// Original: `DenmarkAwards::update_team_of_the_week` (0x555430, denmark_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn denmark_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &[1, 4, 7]);
}

/// Comparer for `belgium_awards_team_of_the_week`: the team of the week cannot be built twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_belgium_awards_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_BELGIUM_AWARDS_TEAM_OF_THE_WEEK)(this, award)
}

/// Comparer for `holland_awards_team_of_the_week`: only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_holland_awards_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_HOLLAND_AWARDS_TEAM_OF_THE_WEEK)(this, award)
}

/// Comparer for `denmark_awards_team_of_the_week`: only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_denmark_awards_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_DENMARK_AWARDS_TEAM_OF_THE_WEEK)(this, award)
}
