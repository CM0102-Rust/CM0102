// ---------- sx18_6: the Italian league ruling body (constructor and card rules) and the Italian cup body's constructor (ruling_body/rb_italy_league.cpp, rb_italy_cup.cpp) ----------

/// The Italian league ruling body: vtable 0x96ec94, record slot 0, rule set 0x11, ban scale 8, Italy in Europe, league
/// rule 0x11, cup rule 0x12, the European rule 1.
pub(crate) const ITALY_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ec94, record_slot: 0, rule_set: 0x11, scale: 8,
    nation: Some(KEY_NATION_ITALY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x11, cup_rule: 0x12, continental_rule: 1 };

/// The Italian cup ruling body: vtable 0x96ec74, record slot 1, rule set 0x12, ban scale 8, Italy in Europe, league
/// rule 0x11, cup rule 0x12, the European rule 1.
pub(crate) const ITALY_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ec74, record_slot: 1, rule_set: 0x12, scale: 8,
    nation: Some(KEY_NATION_ITALY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x11, cup_rule: 0x12, continental_rule: 1 };

/// Builds the Italian league ruling body (`ruling_body_class_construct` with `ITALY_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbItalyLeague::RbItalyLeague` (0x7dfd70, rb_italy_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_italy_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_6 italian league body built");
    ruling_body_class_construct(this, file, &ITALY_LEAGUE_RULING_BODY)
}

/// Builds the Italian cup ruling body (`ruling_body_class_construct` with `ITALY_CUP_RULING_BODY`). Returns this.
/// Original: `RbItalyCup::RbItalyCup` (0x7df960, rb_italy_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_italy_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_6 italian cup body built");
    ruling_body_class_construct(this, file, &ITALY_CUP_RULING_BODY)
}

/// The Italian league card rules' verdict. A red card (exactly one) bans for one match (reason 2, amount 1) and, for an
/// offence code above 9 (`red_card_offence`), queues a points ban (`pending_points_ban`) from the first
/// weekday 3 after today. A booking adds one to the entry's count, which bans for one more match at 4 (amount 4), 7
/// (amount 3) and each odd count from 9 (amount 2), reason 1. The ban starts today, under the league rule set alone.
pub(crate) unsafe fn italy_league_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [ITALY_LEAGUE_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_6 italian league red card");
        if red_card_offence(row) > 9 {
            pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        }
        matches = 1;
        reason = 2;
        amount = 1;
    }
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count == 4 || count == 7 || (count > 8 && count % 2 == 1) { // sx18_6: the Italian league booking bans
            covered!("sx18_6 italian league booking ban");
            reason = 1;
            matches += 1;
            amount = match count {
                4 => 4,
                7 => 3,
                _ => 2,
            };
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Italian league rules (`italy_league_card_verdict`).
/// Original: `RbItalyLeague::process_match_cards` (0x7dfdc0, rb_italy_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_italy_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| italy_league_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_italy_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_ITALY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &ITALY_LEAGUE_RULING_BODY, "rb_italy_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_italy_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_ITALY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| italy_league_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_italy_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_italy_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_ITALY_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &ITALY_CUP_RULING_BODY, "rb_italy_cup_construct")
}

// ---------- sx18_7: the Italian cup card rules, the French and the Brazilian national ruling bodies' constructors (ruling_body/rb_italy_cup.cpp, rb_france.cpp, rb_brazil_national.cpp) ----------

/// The French ruling body: vtable 0x96eb94, record slot 0, rule set 0xc, ban scale 5, France in Europe, league rule
/// 0xc, no cup rule, the European rule 1.
pub(crate) const FRANCE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eb94, record_slot: 0, rule_set: 0xc, scale: 5,
    nation: Some(KEY_NATION_FRANCE), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xc, cup_rule: 0xff, continental_rule: 1 };

/// The Brazilian national ruling body: vtable 0x96ea94, record slot 0, rule set 6, ban scale 5, Brazil in South
/// America, league rule 6, cup rule 7, the South American rule 2.
pub(crate) const BRAZIL_NATIONAL_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea94, record_slot: 0, rule_set: 6, scale: 5,
    nation: Some(KEY_NATION_BRAZIL), continent: Some(KEY_CONTINENT_SOUTH_AMERICA), league_rule: 6, cup_rule: 7, continental_rule: 2 };

/// The Italian cup card rules' verdict. A red card (exactly one) bans for one match (reason 2, amount 1) and, for an
/// offence code above 9 (`red_card_offence`), queues a points ban from the first weekday 3 after today. A booking adds
/// one to the entry's count and every second one bans for one more match (reason 1, amount 2). The ban starts today,
/// under the cup rule set in the second slot.
pub(crate) unsafe fn italy_cup_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [0xff, ITALY_CUP_RULING_BODY.rule_set, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_7 italian cup red card");
        if red_card_offence(row) > 9 {
            pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        }
        matches = 1;
        reason = 2;
        amount = 1;
    }
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 2 == 0 { // sx18_7: every second Italian cup booking
            covered!("sx18_7 italian cup booking ban");
            matches += 1;
            reason = 1;
            amount = 2;
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Italian cup rules (`italy_cup_card_verdict`).
/// Original: `RbItalyCup::process_match_cards` (0x7df9b0, rb_italy_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_italy_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| italy_cup_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// Builds the French ruling body (`ruling_body_class_construct` with `FRANCE_RULING_BODY`). Returns this.
/// Original: `RbFrance::RbFrance` (0x7ddcc0, rb_france.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_france_construct(this: usize, file: usize) -> usize {
    covered!("sx18_7 french body built");
    ruling_body_class_construct(this, file, &FRANCE_RULING_BODY)
}

/// Builds the Brazilian national ruling body (`ruling_body_class_construct` with `BRAZIL_NATIONAL_RULING_BODY`).
/// Returns this.
/// Original: `RbBrazilNational::RbBrazilNational` (0x7dc080, rb_brazil_national.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_brazil_national_construct(this: usize, file: usize) -> usize {
    covered!("sx18_7 brazilian national body built");
    ruling_body_class_construct(this, file, &BRAZIL_NATIONAL_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_italy_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_ITALY_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| italy_cup_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_italy_cup_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_france_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_FRANCE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &FRANCE_RULING_BODY, "rb_france_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_national_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_BRAZIL_NATIONAL_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &BRAZIL_NATIONAL_RULING_BODY, "rb_brazil_national_construct")
}

// ---------- sx18_8: the French card rules: the ten-match booking window (ruling_body/rb_france.cpp) ----------

/// The French card rules' verdict, on every player of a match (the entry is found first, cards or not).
///
/// The entry keeps a ten-match window of booked matches: bits 0..7 of its byte +0xa, bit 0 of +0xb (the 9th) and bit 0
/// of +0xc (the 10th, the match being played). Each match moves the window one match back (bit i takes bit i + 1 for i
/// up to 8; the 10th stays) and counts the booked matches among the nine before. A red card (exactly one) queues a
/// points ban (`pending_points_ban`) from the first weekday 3 after today and bans for one match on the spot (reason
/// 2, amount 1). A booking marks the 10th match and, when it makes three booked matches in the window, queues a
/// one-match ban (reason 1, amount 3, from today, the player's id at +0x1c) that becomes effective on the first weekday
/// 3 after today, and empties the window; with no booking the 10th match is cleared. The bans are under the French
/// rule set alone. The original leaves the booking node's flags (+0x13) and its byte +0x6f as stack garbage (or what a
/// red card's node left there in the same call); here they are 0.
pub(crate) unsafe fn france_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let (old, ninth, tenth) = (read_u8(entry + 0xa), read_u8(entry + 0xb), read_u8(entry + 0xc)); // the booking window bytes
    let window = (old as u16 | ((ninth as u16 & 1) << 8) | ((tenth as u16 & 1) << 9)) >> 1 | ((tenth as u16 & 1) << 9);
    write_u8(entry + 0xa, window as u8);
    write_u8(entry + 0xb, (ninth & 0xfe) | ((window >> 8) as u8 & 1));
    let mut booked = (window & 0x1ff).count_ones() as u8;
    let rules = [FRANCE_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_8 french red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        matches = 1;
        reason = 2;
        amount = 1;
    }
    if row.yellow_cards() != 0 {
        write_u8(entry + 0xc, read_u8(entry + 0xc) | 1);
        booked = booked.wrapping_add(1);
        if booked == 3 { // sx18_8: three booked matches in ten
            covered!("sx18_8 french booking ban");
            pending.push(france_booking_node(row, fixture, rules));
            write_u8(entry + 0xa, 0);
            write_u8(entry + 0xb, read_u8(entry + 0xb) & 0xfe);
            write_u8(entry + 0xc, read_u8(entry + 0xc) & 0xfe);
        }
    } else {
        write_u8(entry + 0xc, read_u8(entry + 0xc) & 0xfe);
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// The pending one-match ban of three booked matches: one match, none served, no days, from today, the player's id
/// (`pending_ban::PERSON_ID`), the rules, reason 1 with amount 3; effective on the first weekday 3 after today (+0x14);
/// the fixture's first 0x4f bytes at +0x20.
unsafe fn france_booking_node(row: MatchRecordRow, fixture: usize, rules: [u8; 4]) -> [u8; 0x70] {
    let mut node = [0u8; 0x70];
    let p = node.as_mut_ptr() as usize;
    write_u8(p + ban_record::MATCHES, 1);
    write_u8(p + ban_record::MATCHES_SERVED, 0);
    write_u16(p + ban_record::DAYS, 0xffff);
    copy_record_date(p + ban_record::START_DATE, G_CURRENT_DATE);
    write_u32(p + pending_ban::PERSON_ID, row.staff_id() as u32);
    for k in 0..4 {
        write_u8(p + ban_record::RULES + k, rules[k]);
    }
    write_u8(p + ban_record::REASON, 1);
    write_u16(p + ban_record::REASON_AMOUNT, 3);
    let d = first_weekday_after_today(3);
    copy_record_date(p + 0x14, d.as_ptr() as usize); // the pending ban's start date
    core::ptr::copy_nonoverlapping(fixture as *const u8, (p + 0x20) as *mut u8, 0x4f); // the match, for the news
    node
}

/// Applies a player's cards of one match under the French rules (`france_card_verdict`), for every player of the match.
/// Original: `RbFrance::process_match_cards` (0x7ddd10, rb_france.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_france_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_entry_card_rules(this, row, fixture, |e| france_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_france_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_FRANCE_PROCESS_MATCH_CARDS);
    compare_entry_card_rules(this, row, || o(this, row, fixture), |e| france_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_france_process_match_cards");
}

// ---------- sx18_9: the Brazilian card rules, national and regional, and the regional body's constructor (ruling_body/rb_brazil_national.cpp, rb_brazil_regional.cpp) ----------

/// The Brazilian regional ruling body: vtable 0x96eab4, record slot 1, rule set 7, ban scale 5, Brazil in South
/// America, league rule 6, cup rule 7, the South American rule 2.
pub(crate) const BRAZIL_REGIONAL_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eab4, record_slot: 1, rule_set: 7, scale: 5,
    nation: Some(KEY_NATION_BRAZIL), continent: Some(KEY_CONTINENT_SOUTH_AMERICA), league_rule: 6, cup_rule: 7, continental_rule: 2 };

/// The Brazilian card rules' verdict (national and regional, with their `rules`). A red card (exactly one) counts in
/// the entry; from the second one it also queues a points ban (`pending_points_ban`) from a week after today; it bans
/// for one match on the spot (reason 2, amount 1) and the match's bookings are not counted. Otherwise the match's
/// bookings add to the entry's count and every third one bans for one match (reason 1, amount 3), taking three off the
/// count. The ban starts today.
pub(crate) unsafe fn brazil_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize, rules: [u8; 4]) -> CardVerdict {
    let mut pending = Vec::new();
    let (reason, amount) = if row.red_card() == 1 {
        covered!("sx18_9 brazilian red card");
        let reds = read_u8(entry + ruling_body_entry::RED_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::RED_CARDS, reds);
        if reds > 1 { // sx18_9: the points ban from the second red card
            pending.extend(pending_points_ban(this, row, fixture, rules, || ban_start_in(7)));
        }
        (2, 1)
    } else {
        let bookings = row.yellow_cards();
        if bookings == 0 {
            return CardVerdict { pending, ban: None };
        }
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(bookings);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 != 0 {
            return CardVerdict { pending, ban: None };
        }
        covered!("sx18_9 brazilian booking ban");
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count.wrapping_sub(3));
        (1, 3)
    };
    CardVerdict { pending, ban: Some(ImmediateBan { matches: 1, reason, amount, rules, start: ban_start_today() }) }
}

/// The Brazilian national rules (`brazil_card_verdict` under the national rule set in the first slot).
unsafe fn brazil_national_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    brazil_card_verdict(this, MatchRecordRow(row), fixture, e, [BRAZIL_NATIONAL_RULING_BODY.rule_set, 0xff, 0xff, 0xff])
}

/// The Brazilian regional rules (`brazil_card_verdict` under the regional rule set in the second slot).
unsafe fn brazil_regional_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    brazil_card_verdict(this, MatchRecordRow(row), fixture, e, [0xff, BRAZIL_REGIONAL_RULING_BODY.rule_set, 0xff, 0xff])
}

/// Applies a player's cards of one match under the Brazilian national rules (`brazil_card_verdict`).
/// Original: `RbBrazilNational::process_match_cards` (0x7dc0d0, rb_brazil_national.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_brazil_national_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| brazil_national_card_verdict(this, row, fixture, e));
}

/// Builds the Brazilian regional ruling body (`ruling_body_class_construct` with `BRAZIL_REGIONAL_RULING_BODY`).
/// Returns this.
/// Original: `RbBrazilRegional::RbBrazilRegional` (0x7dc3c0, rb_brazil_regional.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_brazil_regional_construct(this: usize, file: usize) -> usize {
    covered!("sx18_9 brazilian regional body built");
    ruling_body_class_construct(this, file, &BRAZIL_REGIONAL_RULING_BODY)
}

/// Applies a player's cards of one match under the Brazilian regional rules (`brazil_card_verdict`).
/// Original: `RbBrazilRegional::process_match_cards` (0x7dc410, rb_brazil_regional.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_brazil_regional_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| brazil_regional_card_verdict(this, row, fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_national_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_BRAZIL_NATIONAL_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| brazil_national_card_verdict(this, row, fixture, e), "rb_brazil_national_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_regional_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_BRAZIL_REGIONAL_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &BRAZIL_REGIONAL_RULING_BODY, "rb_brazil_regional_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_regional_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_BRAZIL_REGIONAL_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| brazil_regional_card_verdict(this, row, fixture, e), "rb_brazil_regional_process_match_cards");
}

// ---------- sx18_10: the Japanese league ruling body (constructor and card rules) and the Japanese cup body's constructor (ruling_body/rb_japan_league.cpp, rb_japan_cup.cpp) ----------

/// The Japanese league ruling body: vtable 0x96ecd4, record slot 0, rule set 0x13, ban scale 10, Japan in Asia, league
/// rule 0x13, cup rule 0x14, no continental rule.
pub(crate) const JAPAN_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ecd4, record_slot: 0, rule_set: 0x13, scale: 0xa,
    nation: Some(KEY_NATION_JAPAN), continent: Some(KEY_CONTINENT_ASIA), league_rule: 0x13, cup_rule: 0x14, continental_rule: 0xff };

/// The Japanese cup ruling body: vtable 0x96ecb4, record slot 1, rule set 0x14, ban scale 10, Japan in Asia, league
/// rule 0x13, cup rule 0x14, no continental rule.
pub(crate) const JAPAN_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ecb4, record_slot: 1, rule_set: 0x14, scale: 0xa,
    nation: Some(KEY_NATION_JAPAN), continent: Some(KEY_CONTINENT_ASIA), league_rule: 0x13, cup_rule: 0x14, continental_rule: 0xff };

/// The Japanese card rules' verdict (league every third booking, cup every second, with their `rules`). The match's
/// bookings add to the entry's count, and reaching a multiple of `every` bans for one match (reason 1, amount `every`).
/// A red card (exactly one) adds matches by its offence (`red_card_offence`): one for code 9, two for 10, three for
/// 11, four for 12, `no_offence` (the league 1, the cup 0) with no offence code (−1), nothing for another code; reason
/// 2, amount 1. The ban starts today.
pub(crate) unsafe fn japan_card_verdict(row: MatchRecordRow, entry: usize, every: u8, no_offence: u8, rules: [u8; 4]) -> CardVerdict {
    let (mut matches, mut reason, mut amount) = (0u8, 0xffu8, 0i16);
    let bookings = row.yellow_cards();
    if bookings != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(bookings);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % every == 0 {
            covered!("sx18_10 japanese booking ban");
            matches = 1;
            reason = 1;
            amount = every as i16;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_10 japanese red card");
        matches += match red_card_offence(row) {
            -1 => no_offence,
            9 => 1,
            10 => 2, // sx18_10: two matches for offence 10
            11 => 3,
            12 => 4,
            _ => 0,
        };
        reason = 2;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending: Vec::new(), ban }
}

/// Builds the Japanese league ruling body (`ruling_body_class_construct` with `JAPAN_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbJapanLeague::RbJapanLeague` (0x7e0490, rb_japan_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_japan_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_10 japanese league body built");
    ruling_body_class_construct(this, file, &JAPAN_LEAGUE_RULING_BODY)
}

/// The Japanese league rules: every third booking, a red card with no offence code counts one match, under the league
/// rule set in the first slot.
unsafe fn japan_league_card_verdict(row: usize, e: usize) -> CardVerdict {
    japan_card_verdict(MatchRecordRow(row), e, 3, 1, [JAPAN_LEAGUE_RULING_BODY.rule_set, 0xff, 0xff, 0xff])
}

/// Applies a player's cards of one match under the Japanese league rules (`japan_card_verdict`, every third booking).
/// Original: `RbJapanLeague::process_match_cards` (0x7e04e0, rb_japan_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_japan_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| japan_league_card_verdict(row, e));
}

/// Builds the Japanese cup ruling body (`ruling_body_class_construct` with `JAPAN_CUP_RULING_BODY`). Returns this.
/// Original: `RbJapanCup::RbJapanCup` (0x7e01b0, rb_japan_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_japan_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_10 japanese cup body built");
    ruling_body_class_construct(this, file, &JAPAN_CUP_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_JAPAN_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &JAPAN_LEAGUE_RULING_BODY, "rb_japan_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_JAPAN_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| japan_league_card_verdict(row, e), "rb_japan_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_JAPAN_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &JAPAN_CUP_RULING_BODY, "rb_japan_cup_construct")
}

// ---------- sx18_11: the Japanese cup card rules and the Australian ruling body (constructor and card rules) (ruling_body/rb_japan_cup.cpp, rb_australia.cpp) ----------

/// The Australian ruling body: vtable 0x96ea34, record slot 0, rule set 0x22, ban scale 10, Australia in Oceania,
/// league rule 0x22, no cup rule, the Oceanian rule 0x23.
pub(crate) const AUSTRALIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea34, record_slot: 0, rule_set: 0x22, scale: 0xa,
    nation: Some(KEY_NATION_AUSTRALIA), continent: Some(KEY_CONTINENT_OCEANIA), league_rule: 0x22, cup_rule: 0xff, continental_rule: 0x23 };

/// The Japanese cup rules: every second booking, a red card with no offence code counts nothing, under the cup rule
/// set in the second slot.
unsafe fn japan_cup_card_verdict(row: usize, e: usize) -> CardVerdict {
    japan_card_verdict(MatchRecordRow(row), e, 2, 0, [0xff, JAPAN_CUP_RULING_BODY.rule_set, 0xff, 0xff]) // sx18_11: every second Japanese cup booking
}

/// Applies a player's cards of one match under the Japanese cup rules (`japan_card_verdict`, every second booking).
/// Original: `RbJapanCup::process_match_cards` (0x7e0200, rb_japan_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_japan_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    covered!("sx18_11 japanese cup cards");
    run_card_rules(this, row, fixture, |e| japan_cup_card_verdict(row, e));
}

/// Builds the Australian ruling body (`ruling_body_class_construct` with `AUSTRALIA_RULING_BODY`). Returns this.
/// Original: `RbAustralia::RbAustralia` (0x7db5b0, rb_australia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_australia_construct(this: usize, file: usize) -> usize {
    covered!("sx18_11 australian body built");
    ruling_body_class_construct(this, file, &AUSTRALIA_RULING_BODY)
}

/// The Australian card rules' verdict. A match with exactly one booking adds one to the entry's count, which bans for
/// one match at 5 and at every second count from 7 (7, 9, ...; reason 1, the count as amount); other numbers of
/// bookings are not counted. A red card (exactly one) counts in the entry and bans for one more match, two from the
/// third red card on (reason 2, amount 1). The ban starts today, under the Australian rule set alone.
pub(crate) unsafe fn australia_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let (mut matches, mut reason, mut amount) = (0u8, 0xffu8, 0i16);
    if row.yellow_cards() == 1 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count == 5 || (count >= 7 && (count - 5) % 2 == 0) { // sx18_11: the Australian booking bans
            covered!("sx18_11 australian booking ban");
            matches = 1;
            reason = 1;
            amount = count as i8 as i16;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_11 australian red card");
        let reds = read_u8(entry + ruling_body_entry::RED_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::RED_CARDS, reds);
        matches += if reds < 3 { 1 } else { 2 };
        reason = 2;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules: [AUSTRALIA_RULING_BODY.rule_set, 0xff, 0xff, 0xff],
        start: ban_start_today() });
    CardVerdict { pending: Vec::new(), ban }
}

/// Applies a player's cards of one match under the Australian rules (`australia_card_verdict`).
/// Original: `RbAustralia::process_match_cards` (0x7db600, rb_australia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_australia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| australia_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_JAPAN_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| japan_cup_card_verdict(row, e), "rb_japan_cup_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_australia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_AUSTRALIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &AUSTRALIA_RULING_BODY, "rb_australia_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_australia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_AUSTRALIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| australia_card_verdict(MatchRecordRow(row), e), "rb_australia_process_match_cards");
}

// ---------- sx19_2: the Spanish league ruling body (constructor and card rules) and the Spanish cup body's constructor (ruling_body/rb_spain_league.cpp, rb_spain_cup.cpp) ----------

/// The Spanish league ruling body: vtable 0x96ee74, record slot 0, rule set 0x1a, ban scale 10, Spain in Europe, league
/// rule 0x1a, cup rule 0x1b, the European rule 1.
pub(crate) const SPAIN_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ee74, record_slot: 0, rule_set: 0x1a, scale: 0xa,
    nation: Some(KEY_NATION_SPAIN), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x1a, cup_rule: 0x1b, continental_rule: 1 };

/// The Spanish cup ruling body: vtable 0x96ee54, record slot 1, rule set 0x1b, ban scale 10, Spain in Europe, league
/// rule 0x1a, cup rule 0x1b, the European rule 1.
pub(crate) const SPAIN_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ee54, record_slot: 1, rule_set: 0x1b, scale: 0xa,
    nation: Some(KEY_NATION_SPAIN), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x1a, cup_rule: 0x1b, continental_rule: 1 };

/// Builds the Spanish league ruling body (`ruling_body_class_construct` with `SPAIN_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbSpainLeague::RbSpainLeague` (0x7e2f80, rb_spain_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_spain_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_2 spanish league body built");
    ruling_body_class_construct(this, file, &SPAIN_LEAGUE_RULING_BODY)
}

/// Builds the Spanish cup ruling body (`ruling_body_class_construct` with `SPAIN_CUP_RULING_BODY`). Returns this.
/// Original: `RbSpainCup::RbSpainCup` (0x7e2c30, rb_spain_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_spain_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx19_2 spanish cup body built");
    ruling_body_class_construct(this, file, &SPAIN_CUP_RULING_BODY)
}

/// The Spanish league card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and
/// bans for one match; every fifth booking (one per match) bans for one more (amount 5); under the league rule set.
pub(crate) unsafe fn spain_league_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_2 spanish league cards");
    stepped_card_verdict(this, row, fixture, entry, &SPAIN_LEAGUE_RULING_BODY, 5) // sx19_2: every fifth Spanish league booking
}

/// Applies a player's cards of one match under the Spanish league rules (`spain_league_card_verdict`): nothing without
/// a booking or a red card; the pending ban goes to the body's list and the ban, when there is one, starts today and
/// goes to the discipline with its news.
/// Original: `RbSpainLeague::process_match_cards` (0x7e2fd0, rb_spain_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_spain_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| spain_league_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SPAIN_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SPAIN_LEAGUE_RULING_BODY, "rb_spain_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SPAIN_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| spain_league_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_spain_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SPAIN_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SPAIN_CUP_RULING_BODY, "rb_spain_cup_construct")
}

// ---------- sx19_3: the Spanish cup body's card rules and the United States ruling body (constructor and card rules) (ruling_body/rb_spain_cup.cpp, rb_usa.cpp) ----------

/// The Spanish cup card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans
/// for one match; every second booking (one per match) bans for one more (amount 2); under the cup rule set.
pub(crate) unsafe fn spain_cup_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_3 spanish cup cards");
    stepped_card_verdict(this, row, fixture, entry, &SPAIN_CUP_RULING_BODY, 2) // sx19_3: every second Spanish cup booking
}

/// Applies a player's cards of one match under the Spanish cup rules (`spain_cup_card_verdict`).
/// Original: `RbSpainCup::process_match_cards` (0x7e2c80, rb_spain_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_spain_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| spain_cup_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// The United States ruling body: vtable 0x96ef14, record slot 0, rule set 0x1e, ban scale 10, the United States in
/// North America, league rule 0x1e, no cup nor continental rule.
pub(crate) const USA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ef14, record_slot: 0, rule_set: 0x1e, scale: 0xa,
    nation: Some(KEY_NATION_UNITED_STATES), continent: Some(KEY_CONTINENT_NORTH_AMERICA), league_rule: 0x1e, cup_rule: 0xff, continental_rule: 0xff };

/// Builds the United States ruling body (`ruling_body_class_construct` with `USA_RULING_BODY`). Returns this.
/// Original: `RbUsa::RbUsa` (0x7e40f0, rb_usa.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_usa_construct(this: usize, file: usize) -> usize {
    covered!("sx19_3 us body built");
    ruling_body_class_construct(this, file, &USA_RULING_BODY)
}

/// The disciplinary points of one booking under the US rules, by its offence code (signed): up to 3 one point, up to 6
/// two, above that four.
pub(crate) fn usa_booking_points(offence: i8) -> u16 {
    match offence {
        i8::MIN..=3 => 1,
        4..=6 => 2,
        _ => 4,
    }
}

/// The US card rules' verdict. Exactly one red card bans for one match (reason 2, amount 1). Each booking adds its
/// points (`usa_booking_points`; the first booking's offence code, then the second's) to the entry's disciplinary
/// points. At 32 points or more the player is banned for one more match and loses 11 points; from 21 to 31 he is banned
/// for one more match and keeps them, so each later match with a card bans him again. A points ban alone has reason 0
/// and amount 11 (from 32) or 21. The ban starts today, under the US rule set alone.
pub(crate) unsafe fn usa_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let (mut matches, mut reason, mut amount) = (0u8, 0xffu8, 0i16);
    if row.red_card() == 1 {
        covered!("sx19_3 us red card");
        matches = 1;
        reason = 2;
        amount = 1;
    }
    for k in 0..row.yellow_cards() as i8 {
        let offence = if k == 0 { row.first_card_offence() } else { row.second_card_offence() };
        let points = read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS);
        write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, points.wrapping_add(usa_booking_points(offence)));
    }
    let points = read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS);
    if points >= 0x20 { // sx19_3: the US 32-point ban
        covered!("sx19_3 us points ban");
        matches += 1;
        if matches == 1 {
            reason = 0;
            amount = 0xb;
        }
        write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, points.wrapping_sub(0xb));
    } else if points >= 0x15 {
        covered!("sx19_3 us 21 points");
        matches += 1;
        if matches == 1 {
            reason = 0;
            amount = 0x15;
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules: own_rules(&USA_RULING_BODY), start: ban_start_today() });
    CardVerdict { pending: Vec::new(), ban }
}

/// Applies a player's cards of one match under the US rules (`usa_card_verdict`): nothing without a booking or a red
/// card; the ban, when there is one, starts today and goes to the discipline with its news.
/// Original: `RbUsa::process_match_cards` (0x7e4140, rb_usa.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_usa_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| usa_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SPAIN_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| spain_cup_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_spain_cup_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_usa_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_USA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &USA_RULING_BODY, "rb_usa_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_usa_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_USA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| usa_card_verdict(MatchRecordRow(row), e), "rb_usa_process_match_cards");
}

// ---------- sx19_4: the Oceanian ruling body (constructor and card rules) (ruling_body/rb_oceania.cpp) ----------

/// The Oceanian ruling body: vtable 0x96ed74, record slot 2, rule set 0x23, ban scale 10, no nation, Oceania, no league
/// nor cup rule, itself as the continental rule.
pub(crate) const OCEANIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed74, record_slot: 2, rule_set: 0x23, scale: 0xa,
    nation: None, continent: Some(KEY_CONTINENT_OCEANIA), league_rule: 0xff, cup_rule: 0xff, continental_rule: 0x23 };

/// Builds the Oceanian ruling body (`ruling_body_class_construct` with `OCEANIA_RULING_BODY`). Returns this.
/// Original: `RbOceania::RbOceania` (0x7e13d0, rb_oceania.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_oceania_construct(this: usize, file: usize) -> usize {
    covered!("sx19_4 oceanian body built");
    ruling_body_class_construct(this, file, &OCEANIA_RULING_BODY)
}

/// Oceania's card rules (`plain_card_verdict`): one match for a red card and one for every third booking (counted one
/// per match, amount 3), from today, under the Oceanian rule set in the confederation slot (rules ff ff 23 ff).
pub(crate) unsafe fn oceania_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    covered!("sx19_4 oceanian cards");
    plain_card_verdict(row, entry, false, 3, own_rules(&OCEANIA_RULING_BODY)) // sx19_4: every third Oceanian booking
}

/// Applies a player's cards of one match under the Oceanian rules (`oceania_card_verdict`): nothing without a booking
/// or a red card; the ban, when there is one, starts today and goes to the discipline with its news.
/// Original: `RbOceania::process_match_cards` (0x7e1420, rb_oceania.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_oceania_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| oceania_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_oceania_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_OCEANIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &OCEANIA_RULING_BODY, "rb_oceania_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_oceania_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_OCEANIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| oceania_card_verdict(MatchRecordRow(row), e), "rb_oceania_process_match_cards");
}

// ---------- sx21_20: France: the daily reset of the window signings, the signing count and who a French club may sign (france_rules.cpp) ----------

/// On the day before the second window opens, clears the first `bytes` bytes of the window signing counters (the
/// 16-byte entry of `season_loans_entry`) of every club of the rule set's nation.
///
/// The second window's opening date (the window table +4, entry +0xc) in `date`'s year (`exe::transfer_window_get_date`),
/// less a day (`exe::date_sub_days`), compared with `date` by year, then by day of the year; then each club
/// (`G_CLUB_COUNT` in `G_CLUB_TABLE`) whose `nation()` is the rule set's (`transfer_rules::NATION_ID`).
pub(crate) unsafe fn reset_window_signings(this: usize, date: usize, bytes: usize) {
    let (mut open, mut eve) = ([0u8; 8], [0u8; 8]);
    let d = exe::transfer_window_get_date(read_usize(this + 4) + 0xc, open.as_mut_ptr() as usize, read_u16(date + 2) as u32);
    let e = exe::date_sub_days(d, eve.as_mut_ptr() as usize, 1); // sx21_20: the day before
    if read_i16(e + 2) != read_i16(date + 2) || read_i16(e) != read_i16(date) {
        return;
    }
    let mut i: i32 = 0;
    while i < read_i32(G_CLUB_COUNT) {
        let club = club_at(i as isize);
        if club.nation().addr() == read_usize(this + transfer_rules::NATION_ID) {
            for k in 0..bytes {
                write_u8(season_loans_entry(club) + k, 0);
            }
        }
        i += 1;
    }
}

/// Side-by-side comparer of a `reset_window_signings` daily update over the counters table (16 bytes a club).
pub(crate) unsafe fn compare_window_signings_reset(name: &str, o: impl FnOnce(), r: impl FnOnce()) {
    let n = read_i32(G_CLUB_COUNT).max(0) as usize;
    let regions = [(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SEASON_LOAN_COUNTS), n * 16)];
    let (_, _, equal, _, _) = crate::comparison::side_by_side(&regions, o, r);
    SCOREBOARD.record(equal, || format!("{}: the counters table diverges", name));
}

/// On the day before France's second window opens, clears both window signing counts (bytes 0 and 1 of the 16-byte
/// counter entry) of every French club.
///
/// `FRANCE_RULES::daily_update(date)`, the vtable slot `transfer_rules_vtable::DAILY_UPDATE`, every day for the 28 rule
/// sets (`TRANSFER_MANAGER::daily_update`): `reset_window_signings` with two bytes (the second window opens on 1
/// September: the reset is on 31 August).
/// Original: `FRANCE_RULES::daily_update` (0x5c1710, france_rules.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_rules_daily_update(this: usize, date: usize) {
    covered!("sx21_20 france daily");
    reset_window_signings(this, date, 2); // sx21_20: France clears both counters
}

/// Comparer for `france_rules_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_france_rules_daily_update(this: usize, date: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_RULES_DAILY_UPDATE);
    compare_window_signings_reset("france_rules_daily_update", || o(this, date), || france_rules_daily_update(this, date));
}

/// Counts a completed signing by a French club: a free transfer in byte 1 of its counter entry, a purchase in byte 0.
///
/// `FRANCE_RULES::record_transfer(offer)`, the vtable slot `transfer_rules_vtable::RECORD_TRANSFER`: the buying club
/// (`club_at(offer.buyer_club_id())`), when its `nation()` is the rule set's (`transfer_rules::NATION_ID`): with
/// `offer.pre_contract()` set [inference: a free transfer], byte 1 of its `season_loans_entry` goes up; otherwise byte 0.
/// Original: `FRANCE_RULES::record_transfer` (0x5c17d0, france_rules.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn france_rules_record_transfer(this: usize, offer: usize) {
    let offer = Offer(offer);
    let club = club_at(offer.buyer_club_id() as isize);
    if club.nation().addr() != read_usize(this + transfer_rules::NATION_ID) {
        return;
    }
    covered!("sx21_20 france signing counted");
    let entry = season_loans_entry(club) + if offer.pre_contract() != 0 { 1 } else { 0 }; // sx21_20: free transfers in byte 1
    write_u8(entry, read_u8(entry).wrapping_add(1));
}

/// Comparer for `france_rules_record_transfer`: side by side over the buying club's counter entry.
pub(crate) unsafe extern "thiscall" fn compare_france_rules_record_transfer(this: usize, offer: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRANCE_RULES_RECORD_TRANSFER);
    let club = club_at(Offer(offer).buyer_club_id() as isize);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(season_loans_entry(club), 2)], || o(this, offer), || france_rules_record_transfer(this, offer));
    SCOREBOARD.record(equal, || format!("france_rules_record_transfer(offer {:#x}) original={:x?} rust={:x?}", offer, mo, mr));
}

/// Whether a French club may sign a player: in the restricted second window, one purchase and one free signing at
/// most; otherwise the base rules.
///
/// `FRANCE_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of France. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9 and 0. In the window numbered 1 (+1 of the window), with the club's counter entry (`season_loans_entry`): a
/// free agent (no seller) when byte 1 is already 1 or more: reason 0xf and 0; a purchase when byte 0 is already 1 or
/// more: reason 0x10 and 0. Otherwise the base answer (`transfer_rules_can_sign_player`).
/// Original: `FRANCE_RULES::can_sign_player` (0x5c1830, france_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn france_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    if read_u8(window + 1) == 1 {
        let entry = season_loans_entry(Club(club));
        let (byte, code) = if seller == 0 { (1, 0xf) } else { (0, 0x10) };
        if read_u8(entry + byte) as i8 >= 1 { // sx21_20: one of each in the restricted window
            covered!("sx21_20 france second signing refused");
            if !reason.is_null() {
                *reason = code;
            }
            return 0;
        }
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `france_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_FRANCE_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("france_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || france_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

// ---------- sx21_12: the squad limits of Australian, American and Japanese matches (australia_rules.cpp, usa_rules.cpp, japan_rules.cpp) ----------

/// Australia's squad limits of a match: six foreign players (byte +2) in every competition.
///
/// `AUSTRALIA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +2 [inference: the
/// foreign limit in the match squad] 6. The fixture is not read.
/// Original: `AUSTRALIA_RULES::fill_squad_restrictions` (0x412db0, australia_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn australia_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_12 australia squad limits");
    fill_squad_restrictions_with(out, &[(2, 6)]); // sx21_12: six foreign players in Australia
}

/// Comparer for `australia_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_australia_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_AUSTRALIA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("australia_rules_fill_squad_restrictions", o, australia_rules_fill_squad_restrictions, this, fixture, out);
}

/// The USA's squad limits of a match: four foreign players (byte +2), except in the MLS All-Star game.
///
/// `USA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and, with a fixture whose `comp_id()`
/// is not `KEY_CLUB_COMP_AMERICAN_MLS_ALL_STARS`, byte +2 [inference: the foreign limit in the match squad] 4.
/// Original: `USA_RULES::fill_squad_restrictions` (0x90ba60, usa_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn usa_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_12 usa squad limits");
    fill_squad_restrictions_with(out, &[]);
    if fixture != 0 && Fixture(fixture).comp_id() as u32 != read_u32(KEY_CLUB_COMP_AMERICAN_MLS_ALL_STARS) {
        write_u8(out + 2, 4); // sx21_12: four foreign players in the USA
    }
}

/// Comparer for `usa_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_usa_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_USA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("usa_rules_fill_squad_restrictions", o, usa_rules_fill_squad_restrictions, this, fixture, out);
}

/// Japan's squad limits of a match: three foreign players (byte +2) in every competition.
///
/// `JAPAN_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +2 [inference: the foreign
/// limit in the match squad] 3. The fixture is not read.
/// Original: `JAPAN_RULES::fill_squad_restrictions` (0x667090, japan_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn japan_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_12 japan squad limits");
    fill_squad_restrictions_with(out, &[(2, 3)]); // sx21_12: three foreign players in Japan
}

/// Comparer for `japan_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_JAPAN_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("japan_rules_fill_squad_restrictions", o, japan_rules_fill_squad_restrictions, this, fixture, out);
}

// ---------- sx21_13: Brazil's squad limits and cup-tied players, and Spain's squad limits (brazil_rules.cpp, spain_rules.cpp) ----------

/// Brazil's squad limits of a match: two foreign players (byte +2), except in reserve matches.
///
/// `BRAZIL_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and, with a fixture whose
/// `comp_id()` is not `KEY_CLUB_COMP_RESERVE`, byte +2 [inference: the foreign limit in the match squad] 2.
/// Original: `BRAZIL_RULES::fill_squad_restrictions` (0x43f2a0, brazil_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn brazil_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_13 brazil squad limits");
    fill_squad_restrictions_with(out, &[]);
    if fixture != 0 && Fixture(fixture).comp_id() as u32 != read_u32(KEY_CLUB_COMP_RESERVE) {
        write_u8(out + 2, 2); // sx21_13: two foreign players in Brazil
    }
}

/// Comparer for `brazil_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_brazil_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_BRAZIL_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("brazil_rules_fill_squad_restrictions", o, brazil_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a Brazilian match, or 0: anyone may play friendlies and reserve matches (0), a player who
/// already played the competition for another club may not (4), otherwise the base rules.
///
/// `BRAZIL_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of Brazil. 0 without the fixture's `competition()`, without the
/// player's sheet (`staff::PLAYER`), in `KEY_CLUB_COMP_RESERVE` or in a friendly (`exe::friendly_is_friendly_competition`
/// on `G_FRIENDLY`). His entry in the competition's statistics (`exe::comp_stats_find_player_entry` on the Comp_Stats
/// at +8 of its object in `G_COMP_OBJECT_TABLE`) with a club id (+8) other than his current club's (`club_job()`): 4.
/// Otherwise the base answer (`base_ineligibility_code`).
/// Original: `BRAZIL_RULES::get_ineligibility_code` (0x43f210, brazil_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn brazil_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let comp = Fixture(fixture).competition().addr();
    let sheet = Staff(player).player().addr();
    if comp == 0 || sheet == 0 || read_u32(comp) == read_u32(KEY_CLUB_COMP_RESERVE) || exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        return 0;
    }
    let id = read_u32(Fixture(fixture).competition().addr());
    let object = read_usize(read_usize(G_COMP_OBJECT_TABLE) + id as usize * 4);
    let entry = exe::comp_stats_find_player_entry(read_usize(object + league::COMP_STATS), Staff(player).player().addr());
    let club = Staff(player).club_job().addr();
    if entry != 0 && club != 0 && read_u32(entry + 8) != read_u32(club) { // entry +8: the club he played for
        covered!("sx21_13 brazil cup-tied");
        return 4; // sx21_13: played for another club
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `brazil_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_brazil_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_BRAZIL_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("brazil_rules_get_ineligibility_code", o, brazil_rules_get_ineligibility_code, this, player, fixture)
}

/// Spain's squad limits of a match: the non-EU players (byte +5) by competition and season.
///
/// `SPAIN_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit]: in the First Division (`KEY_CLUB_COMP_SPANISH_FIRST_DIVISION`) and the Spanish Cup
/// (`KEY_CLUB_COMP_SPANISH_CUP`), by the fixture's `comp_id()`, 4 in the 2000 season (`season_year()`) and 3 after; in
/// the other competitions 4 in 2000, 3 in 2001 and 2002 and 2 after.
/// Original: `SPAIN_RULES::fill_squad_restrictions` (0x859570, spain_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn spain_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_13 spain squad limits");
    let game = Fixture(fixture);
    let id = game.comp_id() as u32;
    let season = game.season_year();
    let limit = if id == read_u32(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) || id == read_u32(KEY_CLUB_COMP_SPANISH_CUP) {
        if season == 0x7d0 { 4 } else { 3 }
    } else if season == 0x7d0 {
        4
    } else if season == 0x7d1 || season == 0x7d2 {
        3 // sx21_13: three in 2001 and 2002
    } else {
        2
    };
    fill_squad_restrictions_with(out, &[(5, limit)]);
}

/// Comparer for `spain_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_SPAIN_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("spain_rules_fill_squad_restrictions", o, spain_rules_fill_squad_restrictions, this, fixture, out);
}

// ---------- sx21_14: who may play a Spanish match, and the squad limits of Italian and French matches (spain_rules.cpp, italy_rules.cpp, france_rules.cpp) ----------

/// Why a player may not play a Spanish match, or 0: anyone may play friendlies and reserve matches, otherwise the base
/// rules.
///
/// `SPAIN_RULES::get_ineligibility_code(player, fixture)`, the vtable slot `transfer_rules_vtable::GET_INELIGIBILITY_CODE`
/// of Spain: 0 without the fixture's `competition()`, in `KEY_CLUB_COMP_RESERVE` or in a friendly
/// (`exe::friendly_is_friendly_competition` on `G_FRIENDLY`); otherwise the base answer (`base_ineligibility_code`).
/// Original: `SPAIN_RULES::get_ineligibility_code` (0x8595e0, spain_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn spain_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let comp = Fixture(fixture).competition().addr();
    if comp == 0 || read_u32(comp) == read_u32(KEY_CLUB_COMP_RESERVE) || exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        covered!("sx21_14 spain friendly or reserve");
        return 0; // sx21_14: friendlies and reserve matches
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `spain_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_SPAIN_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("spain_rules_get_ineligibility_code", o, spain_rules_get_ineligibility_code, this, player, fixture)
}

/// Italy's squad limits of a match: an age rule (byte +6 21) and the players outside it (byte +8): four in Serie A and
/// Serie B, five elsewhere.
///
/// `ITALY_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff, byte +6 21 and byte +8 4 when the
/// id of the fixture's `competition()` is `KEY_CLUB_COMP_ITALIAN_SERIE_B` or `KEY_CLUB_COMP_ITALIAN_SERIE_A`, else 5
/// [inference: +6 an age and +8 how many may break it; the same pair as Belgium's]. The fixture is not checked.
/// Original: `ITALY_RULES::fill_squad_restrictions` (0x6619e0, italy_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn italy_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_14 italy squad limits");
    let id = read_u32(Fixture(fixture).competition().addr());
    let top = id == read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_B) || id == read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_A);
    fill_squad_restrictions_with(out, &[(6, 0x15), (8, if top { 4 } else { 5 })]); // sx21_14: four in Serie A and B
}

/// Comparer for `italy_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_ITALY_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("italy_rules_fill_squad_restrictions", o, italy_rules_fill_squad_restrictions, this, fixture, out);
}

/// France's squad limits of a match: five non-EU players (byte +5) in the French First Division, three elsewhere.
///
/// `FRANCE_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit] 5 when the fixture's `comp_id()` is `KEY_CLUB_COMP_FRENCH_FIRST_DIVISION`, else 3. The fixture is not checked.
/// Original: `FRANCE_RULES::fill_squad_restrictions` (0x5c1a30, france_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn france_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_14 france squad limits");
    let top = Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION);
    fill_squad_restrictions_with(out, &[(5, if top { 5 } else { 3 })]); // sx21_14: five in the French top flight
}

/// Comparer for `france_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_france_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_FRANCE_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("france_rules_fill_squad_restrictions", o, france_rules_fill_squad_restrictions, this, fixture, out);
}

// ---------- sx21_21: France's offer check and Italy's signing and offer checks (france_rules.cpp, italy_rules.cpp) ----------

/// Whether `date` is inside window `k` of the rule set (`exe::transfer_window_contains_date` with the 12-byte entry `k`
/// of the table at +4).
pub(crate) unsafe fn date_in_window(this: usize, date: usize, k: usize) -> bool {
    exe::transfer_window_contains_date(this, date, read_usize(this + 4) + k * 12) != 0
}

/// Whether a club may take part in an offer under the French rules: in the restricted second window, a buyer with a
/// purchase (0x10) or a free signing (0xf) already made, or a seller whose exchange players would pass one purchase
/// (0x10), may not; otherwise the base rules.
///
/// `FRANCE_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// France. A selling club (not `offer.buyer_club_id()`) without exchange players (`offer.exchange_players()`): the base
/// answer (`transfer_rules_can_make_offer`). No window open on `date` (`exe::transfer_rules_find_open_window`): reason 9
/// and 0. In the window numbered 1, with the club's counter entry (`season_loans_entry`): the buyer with
/// `offer.pre_contract()` [inference: a free transfer] and byte 1 plus one above 1: reason 0xf; the buyer otherwise with
/// byte 0 plus one above 1: reason 0x10; the seller with the exchange list's count (its low byte) plus byte 0 above 1:
/// reason 0x10. Otherwise the base answer.
/// Original: `FRANCE_RULES::can_make_offer` (0x5c1930, france_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn france_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let buyer = club_at(o.buyer_club_id() as isize).addr();
    let list = o.exchange_players().addr();
    if club != buyer && list == 0 {
        return transfer_rules_can_make_offer(this, offer, club, date, reason);
    }
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    if read_u8(window + 1) == 1 {
        let entry = season_loans_entry(Club(club));
        let (count, code) = if club != buyer {
            (read_u8(list) as i8 as i32 + read_u8(entry) as i8 as i32, 0x10)
        } else if o.pre_contract() != 0 {
            (read_u8(entry + 1) as i8 as i32 + 1, 0xf)
        } else {
            (read_u8(entry) as i8 as i32 + 1, 0x10)
        };
        if count > 1 { // sx21_21: one of each in the restricted window
            covered!("sx21_21 france offer over the window count");
            if !reason.is_null() {
                *reason = code;
            }
            return 0;
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `france_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_france_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_FRANCE_RULES_CAN_MAKE_OFFER);
    compare_rule_check("france_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || france_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// Whether a club may sign a player under the Italian rules: the base rules in the first two windows; in the third
/// only a free agent or a player leaving his club on a free (Bosman); outside the windows no (9).
///
/// `ITALY_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Italy. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. Inside window 0 or 1 (`date_in_window`): the base answer (`transfer_rules_can_sign_player`). Not inside
/// window 2 either: reason 9. Inside window 2: with a seller, a player without a contract
/// (`exe::contract_manager_get_contract`) or whose contract is not `leaving_on_bosman()`: reason 9; otherwise the base
/// answer.
/// Original: `ITALY_RULES::can_sign_player` (0x661520, italy_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn italy_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let refuse = || {
        if !reason.is_null() {
            *reason = 9;
        }
        0
    };
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        return refuse();
    }
    if date_in_window(this, date, 0) || date_in_window(this, date, 1) {
        return transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason);
    }
    if !date_in_window(this, date, 2) {
        return refuse();
    }
    let contract = || exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    if seller != 0 && (contract() == 0 || Contract(contract()).leaving_on_bosman() == 0) {
        covered!("sx21_21 italy third window not on a free");
        return refuse(); // sx21_21: the third window is for free transfers only
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `italy_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_ITALY_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("italy_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || italy_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Italian rules: the buyer only inside a window, and in the third
/// only with a pre-contract (a free transfer); a seller with exchange players only inside a window; otherwise the base
/// rules.
///
/// `ITALY_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Italy. A selling club (not `offer.buyer_club_id()`) without exchange players: the base answer
/// (`transfer_rules_can_make_offer`). Otherwise no window open on `date` (`exe::transfer_rules_find_open_window`): reason
/// 9. Inside window 0 or 1 (`date_in_window`): the base answer. Not inside window 2 either: reason 9. Inside window 2:
/// the buyer without `offer.pre_contract()`: reason 9; otherwise the base answer.
/// Original: `ITALY_RULES::can_make_offer` (0x661630, italy_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn italy_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let buyer = club == club_at(o.buyer_club_id() as isize).addr();
    if !buyer && o.exchange_players().addr() == 0 {
        return transfer_rules_can_make_offer(this, offer, club, date, reason);
    }
    let refuse = || {
        if !reason.is_null() {
            *reason = 9;
        }
        0
    };
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        return refuse();
    }
    if date_in_window(this, date, 0) || date_in_window(this, date, 1) {
        return transfer_rules_can_make_offer(this, offer, club, date, reason);
    }
    if !date_in_window(this, date, 2) {
        return refuse();
    }
    if buyer && o.pre_contract() == 0 {
        covered!("sx21_21 italy third window bid not on a free");
        return refuse(); // sx21_21: third window bids only on a free
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `italy_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_ITALY_RULES_CAN_MAKE_OFFER);
    compare_rule_check("italy_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || italy_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

// ---------- sx21_26: Spain's signing and offer checks (spain_rules.cpp) ----------

/// Whether a Spanish club's division keeps it out of the non-EU restriction: true without a division or in the First
/// or Second Division (`KEY_CLUB_COMP_SPANISH_FIRST_DIVISION`, `KEY_CLUB_COMP_SPANISH_SECOND_DIVISION`).
unsafe fn spanish_top_or_no_division(club: Club) -> bool {
    let d = club.division().addr();
    d == 0 || read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) || read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION)
}

/// Whether a person is a non-EU foreigner for a club of `nation`: foreign there (`exe::database_is_staff_foreign(p,
/// nation, 1)`) and not an EU national (`exe::database_is_staff_eu_national(p, 0)`, asked with nation 0).
unsafe fn non_eu_foreigner(p: usize, nation: usize) -> bool {
    exe::database_is_staff_foreign(p, nation, 1) != 0 && exe::database_is_staff_eu_national(p, 0usize) == 0
}

/// Whether a club may sign a player under the Spanish rules: outside the windows no (9); a non-EU foreigner by a club
/// in the top two divisions or without a division no (0x15); otherwise the base rules.
///
/// `SPAIN_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Spain. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. A player who is a non-EU foreigner for the club's `nation()` (`non_eu_foreigner`), when the club is in the
/// First or Second Division or has none (`spanish_top_or_no_division`): reason 0x15. Otherwise the base answer
/// (`transfer_rules_can_sign_player`).
/// Defect of the original: the condition is the reverse of `can_make_offer`'s, which refuses the non-EU player to a
/// club outside the top two divisions; here the top two (and clubs without a division) are the ones refused.
/// Original: `SPAIN_RULES::can_sign_player` (0x859780, spain_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn spain_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    let restricted = spanish_top_or_no_division(Club(club));
    if player != 0 && non_eu_foreigner(player, Club(club).nation().addr()) && restricted { // sx21_26: the top two divisions refuse
        covered!("sx21_26 spain non-EU signing refused");
        if !reason.is_null() {
            *reason = 0x15;
        }
        return 0;
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `spain_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_SPAIN_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("spain_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || spain_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Spanish rules: outside the windows no (9); a move bringing
/// non-EU foreigners to a buyer outside the top two divisions no (0x15); otherwise the base rules.
///
/// `SPAIN_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Spain. The target (`staff_at(offer.target_staff_id())`), his selling club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`), the buyer (`club_at(offer.buyer_club_id())`) and the exchange players that are non-EU
/// foreigners for the club's `nation()` (`non_eu_foreigner`, walked with `exe::llist_get_next` from the head). The
/// buyer: no window open (`exe::transfer_rules_find_open_window`): reason 9; a non-EU target for the club's nation with
/// the buyer in a division other than the top two (`spanish_top_or_no_division`): reason 0x15. The seller without
/// exchange players: the base answer. The seller with them: no window open: reason 9; the count, less one when the
/// target is a non-EU foreigner for the selling club's nation, positive with the buyer in a division other than the
/// top two: reason 0x15. Otherwise the base answer (`transfer_rules_can_make_offer`).
/// Defect of the original: for the seller, the division checked is the buyer's, not the club receiving the exchange
/// players.
/// Original: `SPAIN_RULES::can_make_offer` (0x859850, spain_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn spain_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let target = staff_at(o.target_staff_id() as isize).addr();
    let seller = game_club_of_contract(game_get_contract_and_store(target));
    let buyer = club_at(o.buyer_club_id() as isize);
    let list = o.exchange_players().addr();
    let mut count: i8 = 0;
    if list != 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            if non_eu_foreigner(staff_at(read_i32(d) as isize).addr(), Club(club).nation().addr()) {
                count = count.wrapping_add(1);
            }
        }
    }
    let refuse = |code: u16| {
        if !reason.is_null() {
            *reason = code;
        }
        0
    };
    let mut window = 0usize;
    if club == buyer.addr() {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        if non_eu_foreigner(target, Club(club).nation().addr()) && !spanish_top_or_no_division(buyer) {
            covered!("sx21_26 spain non-EU bid refused");
            return refuse(0x15); // sx21_26: the lower divisions may not bid for non-EU players
        }
    } else if list != 0 {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        if non_eu_foreigner(target, seller.nation().addr()) {
            count = count.wrapping_sub(1);
        }
        if count > 0 && !spanish_top_or_no_division(buyer) {
            covered!("sx21_26 spain non-EU exchange refused");
            return refuse(0x15);
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `spain_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_spain_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_SPAIN_RULES_CAN_MAKE_OFFER);
    compare_rule_check("spain_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || spain_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

// ---------- sx21_27: Japan's signing and offer checks: five foreign players at most (japan_rules.cpp) ----------

/// Counts the foreign players of a squad on top of `start`, for the Japanese limit: true as soon as the count passes 5.
/// The 50 slots of `club.squad()`; a player with an id below `G_STAFF_COUNT` foreign to the rule set's nation
/// (`exe::database_is_staff_foreign(p, nation, 1)`) adds one.
unsafe fn japan_squad_passes_five(club: Club, nation: usize, start: i8) -> bool {
    let mut count = start;
    for k in 0..50usize {
        let p = club.squad(k);
        if p != 0 && read_i32(p) < read_i32(G_STAFF_COUNT) && exe::database_is_staff_foreign(p, nation, 1) != 0 {
            count = count.wrapping_add(1);
            if count > 5 { // sx21_27: five foreign players
                return true;
            }
        }
    }
    false
}

/// Whether a club may sign a player under the Japanese rules: outside the windows no (9); a foreign player that would
/// take the squad past five foreign players no (0x11); otherwise the base rules.
///
/// `JAPAN_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Japan. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9. A player foreign to the rule set's nation (`transfer_rules::NATION_ID`): counting him and the squad's
/// foreign players (`japan_squad_passes_five` from 1), above 5: reason 0x11. Otherwise the base answer
/// (`transfer_rules_can_sign_player`).
/// Original: `JAPAN_RULES::can_sign_player` (0x666d40, japan_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn japan_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        if !reason.is_null() {
            *reason = 9;
        }
        return 0;
    }
    let nation = read_usize(this + transfer_rules::NATION_ID);
    if player != 0 && exe::database_is_staff_foreign(player, nation, 1) != 0 && japan_squad_passes_five(Club(club), nation, 1) {
        covered!("sx21_27 japan sixth foreigner refused");
        if !reason.is_null() {
            *reason = 0x11;
        }
        return 0;
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `japan_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_JAPAN_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("japan_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || japan_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}

/// Whether a club may take part in an offer under the Japanese rules: outside the windows no (9); a move that would
/// leave the buying or the selling club with more than five foreign players no (0x11); otherwise the base rules.
///
/// `JAPAN_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER` of
/// Japan. The target (`staff_at(offer.target_staff_id())`), his club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`), the buyer (`club_at(offer.buyer_club_id())`) and the exchange players foreign to the
/// rule set's nation (counted always, walked with `exe::llist_get_next` from the head). The buyer: no window open
/// (`exe::transfer_rules_find_open_window`): reason 9; a foreign target: 1 less the exchange count, when positive,
/// counted with the buyer's squad (`japan_squad_passes_five`): above 5, reason 0x11. The seller without exchange
/// players: the base answer. The seller with them: no window open: reason 9; the exchange count, less one when the
/// target is not foreign, when positive, counted with the target's club squad: above 5, reason 0x11. Otherwise the base
/// answer (`transfer_rules_can_make_offer`).
/// Defect of the original: for the seller, one is taken off when the target is not foreign; the target leaving is a
/// foreigner less only when he is foreign.
/// Original: `JAPAN_RULES::can_make_offer` (0x666e20, japan_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn japan_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = Offer(offer);
    let nation = read_usize(this + transfer_rules::NATION_ID);
    let target = staff_at(o.target_staff_id() as isize).addr();
    let seller = game_club_of_contract(game_get_contract_and_store(target));
    let buyer = club_at(o.buyer_club_id() as isize);
    let list = o.exchange_players().addr();
    let mut count: i8 = 0;
    if list != 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            if exe::database_is_staff_foreign(staff_at(read_i32(d) as isize).addr(), nation, 1) != 0 {
                count = count.wrapping_add(1);
            }
        }
    }
    let refuse = |code: u16| {
        if !reason.is_null() {
            *reason = code;
        }
        0
    };
    let mut window = 0usize;
    if club == buyer.addr() {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        if exe::database_is_staff_foreign(target, nation, 1) != 0 {
            let start = 1i8.wrapping_sub(count);
            if start > 0 && japan_squad_passes_five(buyer, nation, start) {
                covered!("sx21_27 japan buyer over five");
                return refuse(0x11); // sx21_27: the buyer over five foreigners
            }
        }
    } else if list != 0 {
        if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
            return refuse(9);
        }
        let foreign = exe::database_is_staff_foreign(target, nation, 1) != 0;
        let start = count.wrapping_sub(if foreign { 0 } else { 1 });
        if start > 0 && japan_squad_passes_five(seller, nation, start) {
            covered!("sx21_27 japan seller over five");
            return refuse(0x11);
        }
    }
    transfer_rules_can_make_offer(this, offer, club, date, reason)
}

/// Comparer for `japan_rules_can_make_offer` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_japan_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_JAPAN_RULES_CAN_MAKE_OFFER);
    compare_rule_check("japan_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || japan_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

// ---------- cx03_17: the Asian Club Championship fate news and two Asian Cup Winners' Cup helpers (asia_club_champ.cpp, asia_cup_winner.cpp) ----------

/// rule: the Asian Club Championship news of a club's fate: in the zone rounds (stages below 1) the cup tie result; in
/// the two groups (stages 1 and 2) qualification through the generic group sentence and elimination with "{club} have
/// failed to qualify from Phase 2 of the {competition}." (the full name) with a news object, "{club} knocked out of
/// {competition}" (the short name) without; from the semi-finals on the generic competition news.
///
/// `build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28). Stage (a
/// signed byte) below 1: `exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6, text) (cdecl). Below
/// 3: outcome 6, `exe::comp_util_write_group_qualify_news`(club_id, a4, the competition `+4`, 6, news, text) (cdecl);
/// 0xfe, `european_cup_fate_text` with the format 0x987ae0, `competition::GENDER_NAME` and `competition::NAME` when
/// `news` is set, else the format 0x987a80 ("{club} knocked out of {competition}"), `competition::SHORT_GENDER_NAME` and
/// `competition::SHORT_NAME`, the competition linked; other outcomes nothing. From stage 3: Comp::build_fate_news_text
/// (`exe::comp_build_fate_news_text`, thiscall, ret 0x28) with the same arguments but a7 cleared.
/// Original: `AsiaClubChamp::build_fate_news_text` (0x40b460, asia_club_champ.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn asia_club_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = Competition(read_usize(this + 4));
    if f < 1 {
        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
    }
    if f >= 3 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
    }
    if d == 6 {
        exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
    } else if d == 0xfe {
        covered!("cx03_17 asian club championship knocked out in the groups");
        if news != 0 {
            european_cup_fate_text(text, club_id, 0x987ae0, comp.gender_name(), comp.addr() + competition::NAME, comp.addr());
        } else {
            european_cup_fate_text(text, club_id, 0x987a80, comp.short_gender_name(), comp.addr() + competition::SHORT_NAME, comp.addr());
        }
    }
}

/// The slot of the club's nation in a list of `count` nation ids (`club.nation()`, the id its record starts with; no
/// club or no nation: −1, which no slot holds in practice), or 0xff when it is not there. `count` is a signed byte.
/// Original: `asia_cup_winner_find_club_nation_slot` (0x40cba0, asia_cup_winner.cpp, cdecl).
pub(crate) unsafe extern "C" fn asia_cup_winner_find_club_nation_slot(club: usize, list: usize, count: u32) -> u8 {
    let nation = if club != 0 && Club(club).nation().addr() != 0 { read_u32(Club(club).nation().addr()) } else { 0xffff_ffff };
    let count = count as u8 as i8;
    let mut k: i8 = 0;
    while k < count {
        if read_u32(list + k as usize * 4) == nation {
            return k as u8;
        }
        k += 1;
    }
    0xff
}

/// rule: whether a club plays the Asian Club Championship this season: it is among the cup's teams, or among the
/// teams of its first stage (the same slots).
///
/// The Asian Club Championship is found once and kept (the static at 0xad9c5c): the first active key-nation entry
/// (`key_nation_entry`, `G_KEY_NATION_ACTIVE_COUNT` of them) with no nation whose continent (+4) is Asia
/// (`KEY_CONTINENT_ASIA`), its competition object ([[+0x10]]); none: the original reads through a null object. Then
/// each of the cup's `cup::TEAM_COUNT` slots, in the cup's `cup::TEAM_TABLE` and in the same slot of its first stage's
/// (`cup::STAGES`[0]): the club there gives 1. Otherwise 0.
/// Original: `asia_cup_winner_club_in_club_championship` (0x40e7b0, asia_cup_winner.cpp, cdecl).
pub(crate) unsafe extern "C" fn asia_cup_winner_club_in_club_championship(club: usize) -> u32 {
    let mut champ = read_usize(0xad9c5c); // the Asian Club Championship, found once
    if champ == 0 {
        let n = read_u8(G_KEY_NATION_ACTIVE_COUNT) as i8 as i16;
        let mut k: i16 = 0;
        while k < n {
            let entry = key_nation_entry(k as i8);
            let continent = read_usize(entry + 4);
            if continent != 0 && read_usize(continent) == read_usize(KEY_CONTINENT_ASIA) && read_usize(entry) == 0 {
                covered!("cx03_17 asian club championship found");
                champ = read_usize(read_usize(entry + 0x10)); // the entry's competition object
                write_usize(0xad9c5c, champ);
                break;
            }
            k += 1;
        }
    }
    let cup = Cup(champ);
    let first = Cup(read_usize(cup.stages()));
    let n = cup.team_count();
    let mut i: i16 = 0;
    while i < n {
        let slot = i as usize * 6;
        if read_usize(cup.team_table() + slot) == club || read_usize(first.team_table() + slot) == club {
            return 1;
        }
        i += 1;
    }
    0
}

/// Comparer for `asia_club_champ_build_fate_news_text`. The paths that only write the text (the zone tie result 0x4b0b80 and the "knocked out" text) side by side with
/// `compare_text_writer`; the group sentence and the generic competition news (which may also write the news object)
/// only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_asia_club_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_ASIA_CLUB_CHAMP_BUILD_FATE_NEWS_TEXT);
    let f = stage as u8 as i8;
    let text_only = text != 0 && (f < 1 || (f < 3 && outcome as u8 == 0xfe));
    if !text_only {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| asia_club_champ_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
        || format!("asia_club_champ_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, f));
}

/// Comparer for `asia_cup_winner_find_club_nation_slot` (pure: both run, the slots compared).
pub(crate) unsafe extern "C" fn compare_asia_cup_winner_find_club_nation_slot(club: usize, list: usize, count: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize, u32) -> u8>(IDX_ASIA_CUP_WINNER_FIND_CLUB_NATION_SLOT)(club, list, count);
    let c = asia_cup_winner_find_club_nation_slot(club, list, count);
    SCOREBOARD.record(r == c, || format!("asia_cup_winner_find_club_nation_slot({:#x}, {} ids) original {} copy {}", club, count as u8 as i8, r, c));
    r
}

/// Comparer for `asia_cup_winner_club_in_club_championship` (both run: the copy finds the cup the original kept; the
/// answers compared).
pub(crate) unsafe extern "C" fn compare_asia_cup_winner_club_in_club_championship(club: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_ASIA_CUP_WINNER_CLUB_IN_CLUB_CHAMPIONSHIP)(club);
    let c = asia_cup_winner_club_in_club_championship(club);
    SCOREBOARD.record(r == c, || format!("asia_cup_winner_club_in_club_championship({:#x}) original {} copy {}", club, r, c));
    r
}

// ---------- cx06_5: the European Championship qualifiers' runners-up table (euro_champ_qual.cpp) ----------

/// Creates the qualifiers' runners-up stage (`.stages()`[+0x100]): a League_Stage of the 9 group runners-up, with no
/// teams, round table or rounds of its own, the tie-breaks 1, 2 and 5 (a local array), id 0x3fc. While it is built
/// `.promoted_count()` is 0 (the stage copies it) and then 1 again. The stage (`exe::crt_operator_new`(0xee) and
/// League_Stage::League_Stage `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the qualifiers, 9, no list, 0,
/// `.competition()`, no table, 0 rounds, the win, draw and category bytes, the local tie-breaks, &promoted, the year, the
/// stage index, 0x3fc, 0, 1, 0, 2, −1, 0, 2; null if out of memory) goes into its slot, `.current_stage()` becomes its
/// index and the table is filled (`euro_champ_qual_update_runners_up_table`).
/// Original: `EuroChampQual::create_runners_up_stage` (0x57f920, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_runners_up_stage(this: usize) {
    let l = League(this);
    let tiebreaks: [u8; 4] = [1, 2, 5, 0];
    l.set_promoted_count(0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let index = read_u8(this + 0x100) as i8; // the runners-up stage index
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        covered!("cx06_5 runners-up stage built");
        construct(p, this, 9, 0, 0, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32, l.match_category() as u32,
            tiebreaks.as_ptr() as usize, this + league::PROMOTED_COUNT, l.year() as u16 as u32, index as u8 as u32, 0x3fc, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * index as isize as usize, stage);
    l.set_promoted_count(1);
    l.set_current_stage(index as isize as usize);
    euro_champ_qual_update_runners_up_table(this);
}

/// The record of a group's runner-up against the top four of its group, built as a sub-league of their games.
///
/// SubLeague::SubLeague (`exe::crt_operator_new`(0xee) and `FN_SUBLEAGUE_SUBLEAGUE`, thiscall, ret 0x30): the 4 club
/// ids `ids`, −1, −1, the dates `from` and `to`, the competition id, the win and draw points, &tie-breaks, 9 × n × (n −
/// 1) (n = the group's `.club_count()`) and the stored group results (+0x10). Null if out of memory.
unsafe fn runners_up_sub_league(this: League, group: League, ids: usize, from: usize, to: usize) -> usize {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, u32, usize, i32, i32, usize, usize, i32, u32, u32, usize, u32, usize) -> usize = core::mem::transmute(FN_SUBLEAGUE_SUBLEAGUE);
    let p = exe::crt_operator_new(0xee);
    if p == 0 {
        return 0;
    }
    let n = group.club_count() as i32;
    construct(p, 4, ids, -1, -1, from, to, read_i32(this.competition().addr()), this.win_points() as u32, this.draw_points() as u32,
        this.addr() + league::TIEBREAKS, (n.wrapping_sub(1).wrapping_mul(n).wrapping_mul(9)) as u32, read_usize(this.addr() + 0x10))
}

/// Ranks the qualifying groups' runners-up on their results against the top four of their own group.
///
/// The period: from 1 June 1998 (edition 1998, Date::Date `exe::date_date_549f70`(1, 5, 1998, −1)) or the first round
/// date (`.round_dates()`), to one week (`exe::date_add_weeks`) after the last round date (`.round_count()` − 1); the
/// dates go through Date::operator= (`exe::date_operator_3d`). For each group (the qualifiers themselves, then
/// `.stages()`[0..7]): its table sorted (`exe::league_sort_table`), its runner-up (row 1, `exe::league_get_table_row`)
/// and the ids of its top four in a new list (`exe::crt_malloc`(0x10); out of memory: the box at line 0x55b and
/// return, without the final sort); the sub-league of their games (`runners_up_sub_league`); when the runner-up is one
/// of its first 4 rows, that row is copied into row k + 1 of the runners-up table (`.stages()`[+0x100]) with its
/// head-to-head and position-history pointers cleared (the sub-league owns them); the sub-league destroyed (its virtual
/// 0 with 1; a null sub-league is read as one, a defect of the original out of memory) and the list freed. At the end
/// the runners-up table sorted.
/// Original: `EuroChampQual::update_runners_up_table` (0x57fa10, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_runners_up_table(this: usize) {
    let l = League(this);
    let (mut from, mut to, mut copy, mut date) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u16; 4]);
    exe::date_date_54a110(from.as_mut_ptr() as usize);
    exe::date_date_54a110(to.as_mut_ptr() as usize);
    if l.year() == 0x7ce {
        exe::date_date_549f70(&mut date, 1, 5, 0x7ce, 0xffff_ffff); // 1 June 1998
    } else {
        let first = l.round_dates();
        exe::new_date(date.as_mut_ptr() as usize, read_u16(first) as u32, read_u16(first + 2).wrapping_add(l.year() as u16) as u32);
    }
    exe::date_operator_3d(from.as_mut_ptr() as usize, copy.as_mut_ptr() as usize, date.as_ptr() as usize);
    let last = l.round_dates().wrapping_add((l.round_count() as i32 as usize).wrapping_mul(league_round_date::SIZE)).wrapping_sub(league_round_date::SIZE);
    exe::new_date(date.as_mut_ptr() as usize, read_u16(last) as u32, read_u16(last + 2).wrapping_add(l.year() as u16) as u32);
    let mut later = [0u8; 8];
    let week_after = exe::date_add_weeks(date.as_ptr() as usize, &mut later, 1);
    exe::date_operator_3d(to.as_mut_ptr() as usize, copy.as_mut_ptr() as usize, week_after);
    let runners_up_stage = || League(read_usize(l.stages() + 4 * read_u8(this + 0x100) as i8 as isize as usize));
    for k in -1i32..8 {
        let group = if k <= -1 { l } else { League(read_usize(l.stages() + 4 * k as usize)) };
        exe::league_sort_table(group, 0);
        let runner = read_usize(exe::league_get_table_row(group, 1)); // cx06_5: the group runner-up
        let ids = exe::crt_malloc(0x10);
        if ids == 0 {
            show_error_at(0x9c4674, 0x55b); // euro_champ_qual.cpp
            return;
        }
        for i in 0..4 {
            write_u32(ids + 4 * i as usize, read_u32(read_usize(exe::league_get_table_row(group, i))));
        }
        let sub = runners_up_sub_league(l, group, ids, from.as_ptr() as usize, to.as_ptr() as usize);
        for j in 0..4 {
            if read_usize(exe::league_get_table_row(sub, j)) == runner {
                covered!("cx06_5 runner-up row copied");
                let row = runners_up_stage().table() + (k + 1) as usize * league_table_row::SIZE;
                core::ptr::copy_nonoverlapping((League(sub).table() + j as usize * league_table_row::SIZE) as *const u8, row as *mut u8, league_table_row::SIZE);
                write_u32(row + league_table_row::POSITION_HISTORY, 0);
                write_u32(row + league_table_row::H2H_ENTRIES, 0);
                break;
            }
        }
        if sub != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(sub) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(sub, 1);
        }
        exe::crt_free(ids);
    }
    exe::league_sort_table(runners_up_stage(), 0);
}

/// Comparer for `euro_champ_qual_create_runners_up_stage`: it allocates the stage (it cannot run twice), so only the
/// original runs; the plan: the stage in its slot with 9 rows, `.promoted_count()` 1 and `.current_stage()` its index.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_runners_up_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_CREATE_RUNNERS_UP_STAGE)(this);
    let l = League(this);
    let index = read_u8(this + 0x100) as i8 as isize as usize;
    let stage = League(read_usize(l.stages() + 4 * index));
    let ok = stage.addr() != 0 && stage.club_count() == 9 && l.promoted_count() == 1 && l.current_stage() == index;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_create_runners_up_stage({:#x}): stage {:#x}, current stage {}", this, stage.addr(), l.current_stage() as i32));
}

/// Comparer for `euro_champ_qual_update_runners_up_table`: side by side on the runners-up table (its 9 rows); the
/// groups' sorts and the sub-leagues are the same on both sides.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_runners_up_table(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_UPDATE_RUNNERS_UP_TABLE);
    let l = League(this);
    let stage = League(read_usize(l.stages() + 4 * read_u8(this + 0x100) as i8 as isize as usize));
    if stage.addr() == 0 || stage.table() == 0 {
        return o(this);
    }
    let regions = [(stage.table(), stage.club_count().clamp(0, 9) as usize * league_table_row::SIZE)];
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || euro_champ_qual_update_runners_up_table(this));
    SCOREBOARD.record(same, || format!("euro_champ_qual_update_runners_up_table({:#x}): {}", this, first_differences(&mo, &mr).join(", ")));
}

// ---------- cx06_15: the Euro 2000 qualifying groups and results of a 1999 game (euro_champ_qual.cpp) ----------

/// One past qualifying fixture: the stage (−1 is group 1), the date (month from 0 = January), the home nation's key
/// and goals, the away nation's key and goals.
#[derive(Clone, Copy)]
pub(crate) struct HistoricFixture {
    pub(crate) stage: i8,
    pub(crate) day: u8,
    pub(crate) month: u8,
    pub(crate) year: u16,
    pub(crate) home: usize,
    pub(crate) home_goals: u8,
    pub(crate) away: usize,
    pub(crate) away_goals: u8,
}

/// A `HistoricFixture` (the order of the original's arguments).
#[allow(clippy::too_many_arguments)]
const fn hf(stage: i8, day: u8, month: u8, year: u16, home: usize, home_goals: u8, away: usize, away_goals: u8) -> HistoricFixture {
    HistoricFixture { stage, day, month, year, home, home_goals, away, away_goals }
}

/// Builds the Euro 2000 qualifying groups and enters their 1998 and 1999 results (only in a game that starts in 1999,
/// from the constructor).
///
/// `euro_champ_qual::GROUP_FORMAT` 2 and an entrant list of 51 (`exe::crt_malloc`(0xcc); out of memory: the box at
/// line 0x7f9 and return), filled from 0. Each group of `EURO_2000_GROUPS` (the nation ids read from the keys at the
/// start; an empty slot or an absent nation, −1, is skipped) gives a team list of its national teams
/// (`national_team_of_id`; each is also added to the entrants): group 1 is the qualifiers' own table (`.club_count()`,
/// `exe::crt_malloc`; out of memory: the box at line 0x815 and return; `exe::league_init_table_row` for each row), the
/// others stages 0 to 7 (EuroChampQual::create_group_stage 0x57ed10 with the list and its size). Then the runners-up
/// stage (EuroChampQual::create_runners_up_stage 0x57f920), the predicted positions
/// (`comp_vtable::SET_PREDICTED_POSITIONS`), the entrant list freed and cleared (its count is kept), `active` 1, and every
/// result of `EURO_2000_RESULTS` in order (`euro_champ_qual_add_historic_fixture`).
/// Original: `EuroChampQual::create_groups_and_results` (0x580bd0, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_groups_and_results(this: usize) {
    let l = League(this);
    let ids: Vec<[i32; 6]> = EURO_2000_GROUPS.iter().map(|g| g.map(|key| key.map_or(-1, |k| read_i32(k)))).collect();
    write_u8(this + euro_champ_qual::GROUP_FORMAT, 2);
    write_u32(this + 0xf2, 0x33); // the entrant count
    let entrants = exe::crt_malloc(0xcc);
    write_usize(this + 0xee, entrants);
    if entrants == 0 {
        return show_error_at(0x9c4674, 0x7f9); // euro_champ_qual.cpp
    }
    write_u32(this + 0xf2, 0);
    for (g, group) in ids.iter().enumerate() {
        let mut teams = [0usize; 6];
        let mut n = 0i8;
        for &id in group {
            if id == -1 {
                continue;
            }
            teams[n as usize] = national_team_of_id(id as usize);
            n += 1;
            let count = read_u32(this + 0xf2);
            write_usize(read_usize(this + 0xee) + 4 * count as usize, national_team_of_id(id as usize));
            write_u32(this + 0xf2, count + 1);
        }
        if g == 0 {
            l.set_club_count(n as i16);
            let table = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(league_table_row::SIZE as u32));
            l.set_table(table);
            if table == 0 {
                return show_error_at(0x9c4674, 0x815);
            }
            let mut row = 0i8;
            while (row as i16) < l.club_count() {
                exe::league_init_table_row(this, row as u8 as u32, teams[row as usize], 0, 0);
                row += 1;
            }
        } else {
            let create_group_stage: unsafe extern "thiscall" fn(usize, u32, usize, u32) -> u32 = core::mem::transmute(0x57ed10usize); // EuroChampQual::create_group_stage
            create_group_stage(this, g as u32 - 1, teams.as_ptr() as usize, n as i16 as u16 as u32);
        }
    }
    covered!("cx06_15 euro 2000 groups");
    let create_runners_up_stage: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x57f920usize); // EuroChampQual::create_runners_up_stage
    create_runners_up_stage(this);
    let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(this);
    exe::crt_free(read_usize(this + 0xee));
    write_usize(this + 0xee, 0);
    l.set_active(1);
    for f in EURO_2000_RESULTS.iter() {
        euro_champ_qual_add_historic_fixture(this, f.stage as u8 as u32, f.day as u32, f.month as u32, f.year as u32, read_u32(f.home), f.home_goals as u32,
            read_u32(f.away), f.away_goals as u32);
    }
}

/// Adds one past qualifying fixture of the 1998 edition and, when it was played before the game start, its result.
///
/// The stage must exist: with no stage vector, a stage after `.current_stage()` or a missing stage, the box at line 0x936;
/// a year other than 1998 or 1999 or a stage outside −1..7, the box at line 0x93d; nothing else then. The fixture
/// record: the competition and its id, the season `year()`, round name 0, the round prefix (the stage id of the stage,
/// `league::STAGE_ID`), the category, the draw and tie rules, the stage index, the squad rules (the named substitutes and
/// the substitutions of the qualifiers, `league::SUBSTITUTES_NAMED` and `SUBSTITUTIONS_ALLOWED`), the goals, the
/// half-time, extra-time, penalty and aggregate bytes 0xff, the match statistics slot −1, the result marks 0, the stage
/// byte 0xff, the side marks 1, the date (Date::Date `exe::date_date_549f70` with the day, the month, the year and −1)
/// also as the next round's date, round number 0, the time slice 1 on Fridays and Saturdays (`exe::date_get_weekday` 5
/// or 6) and 2 otherwise, the two national teams (`national_team_of_id`) and their ids; the venue
/// (Stadium::set_fixture_venue `exe::stadium_set_fixture_venue` on `G_STADIUM` with 0, the fixture, −1). A fixture dated
/// after the game start (`G_GAME_START_DATE`) is unplayed (both goals 0xff). The fixture goes to the fixture manager
/// (`exe::fixture_manager_add_fixture` with 1); a played one is added as a result (`comp_vtable::ADD_RESULT` with 0) and
/// its group sorted (`exe::league_sort_table`); either way the runners-up table is rebuilt
/// (EuroChampQual::update_runners_up_table 0x57fa10).
///
/// Defect of the original: the referee word (`fixture::REFEREE`), the neutral-venue and flag bytes
/// (`fixture::NEUTRAL_VENUE`, `fixture::FLAGS`, unless the venue routine writes them) and the top 4 bits of the squad
/// rules keep what the stack held; the copy's record starts at zero.
/// Original: `EuroChampQual::add_historic_fixture` (0x582ef0, euro_champ_qual.cpp, thiscall, ret 0x20).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_add_historic_fixture(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32, home_goals: u32, away: u32,
    away_goals: u32) {
    let l = League(this);
    let stage = stage as u8 as i8;
    let stage_of = |s: i8| read_usize(l.stages() + 4 * s as isize as usize);
    if l.stages() == 0 || stage as i32 > l.current_stage() as i32 || (stage != -1 && stage_of(stage) == 0) {
        return show_error_at(0x9c4674, 0x936); // euro_champ_qual.cpp
    }
    if !(0x7ce..=0x7cf).contains(&(year as u16)) || !(-1..=7).contains(&stage) {
        return show_error_at(0x9c4674, 0x93d);
    }
    let mut record = [0u8; fixture::SIZE];
    let f = record.as_mut_ptr() as usize;
    let squad = (l.substitutes_named() & 0xf) as u16 | (((l.substitutions_allowed() & 0xf) as u16) << 4);
    write_u16(f + fixture::SQUAD_RULES, squad);
    write_usize(f + fixture::COMPETITION, l.competition().addr());
    write_u32(f + fixture::COMP_ID, read_u32(l.competition().addr()));
    write_i16(f + fixture::SEASON_YEAR, l.year());
    write_u16(f + fixture::ROUND_NAME, 0);
    let prefix = if stage == -1 { l.stage_id() } else { League(stage_of(stage)).stage_id() };
    write_u16(f + fixture::ROUND_PREFIX, prefix as u16);
    write_u8(f + fixture::CATEGORY, l.match_category());
    write_u16(f + fixture::ROUND_DRAW_RULES, l.round_draw_rules() as u16);
    write_u16(f + fixture::TIE_RULES, l.match_rules() as u16);
    write_u8(f + fixture::HOME_GOALS, home_goals as u8);
    write_u8(f + fixture::STAGE_INDEX, stage as u8);
    write_u8(f + fixture::AWAY_GOALS, away_goals as u8);
    for b in fixture::HOME_GOALS_HALF_TIME..=fixture::AWAY_AGGREGATE {
        write_u8(f + b, 0xff);
    }
    write_i32(f + fixture::MATCH_STATS_SLOT, -1);
    write_u8(f + fixture::HOME_RESULT_MARK, 0);
    write_u8(f + fixture::AWAY_RESULT_MARK, 0);
    write_u8(f + fixture::STAGE, 0xff);
    write_u8(f + fixture::HOME_SIDE_MARK, 1);
    write_u8(f + fixture::AWAY_SIDE_MARK, 1);
    let mut date = [0u16; 4];
    exe::date_date_549f70(&mut date, day, month, year, 0xffff_ffff);
    write_u16(f + fixture::DAY, date[0]);
    write_u16(f + fixture::YEAR, date[1]);
    let weekday = exe::date_get_weekday(date.as_ptr() as usize) as u16;
    let weekend = weekday == 5 || exe::date_get_weekday(date.as_ptr() as usize) as u16 == 6;
    write_u8(f + fixture::TIME_SLICE, if weekend { 1 } else { 2 });
    write_u16(f + fixture::NEXT_ROUND_DAY, date[0]);
    write_u16(f + fixture::NEXT_ROUND_YEAR, date[1]);
    write_u16(f + fixture::ROUND_NUMBER, 0);
    let (home_team, away_team) = (national_team_of_id(home as usize), national_team_of_id(away as usize));
    write_usize(f + fixture::HOME_CLUB, home_team);
    write_usize(f + fixture::AWAY_CLUB, away_team);
    write_u32(f + fixture::HOME_CLUB_ID, read_u32(home_team));
    write_u32(f + fixture::AWAY_CLUB_ID, read_u32(away_team));
    exe::stadium_set_fixture_venue(read_usize(G_STADIUM), 0, f, 0xffff_ffffusize);
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    if start_year < date[1] || (start_year == date[1] && start_day < date[0] as i16) {
        covered!("cx06_15 fixture after the start");
        write_u8(f + fixture::HOME_GOALS, 0xff);
        write_u8(f + fixture::AWAY_GOALS, 0xff);
    }
    exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), f, 1);
    if read_u8(f + fixture::HOME_GOALS) != 0xff {
        covered!("cx06_15 past result");
        let add_result: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::ADD_RESULT));
        add_result(this, f, 0);
        exe::league_sort_table(if read_u8(f + fixture::STAGE_INDEX) as i8 == -1 { this } else { stage_of(read_u8(f + fixture::STAGE_INDEX) as i8) }, 0);
    }
    let update_runners_up_table: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x57fa10usize); // EuroChampQual::update_runners_up_table
    update_runners_up_table(this);
}

/// Comparer for `euro_champ_qual_create_groups_and_results`: it allocates the groups and enters fixtures (it cannot run
/// twice), so only the original runs; the plan: 9 groups (group 1 with its rows, stages 0 to 7) and `active` 1.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_groups_and_results(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_CREATE_GROUPS_AND_RESULTS)(this);
    let l = League(this);
    let ok = l.table() != 0 && (0..8).all(|g| read_usize(l.stages() + 4 * g) != 0) && l.active() == 1;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_create_groups_and_results({:#x}): table {:#x}, active {}", this, l.table(), l.active()));
}

/// Comparer for `euro_champ_qual_add_historic_fixture`: it adds a fixture and a result (it cannot run twice), so only the
/// original runs.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_add_historic_fixture(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32, home_goals: u32,
    away: u32, away_goals: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_EURO_CHAMP_QUAL_ADD_HISTORIC_FIXTURE)(this, stage, day, month, year, home, home_goals, away, away_goals)
}

/// The Euro 2000 qualifying groups (the 1998 edition), group 1 first, by nation key (`None`: an empty slot).
pub(crate) const EURO_2000_GROUPS: [[Option<usize>; 6]; 9] = [
    [Some(KEY_NATION_ITALY), Some(KEY_NATION_DENMARK), Some(KEY_NATION_SWITZERLAND), Some(KEY_NATION_WALES), Some(KEY_NATION_BELARUS), None],
    [Some(KEY_NATION_NORWAY), Some(KEY_NATION_SLOVENIA), Some(KEY_NATION_LATVIA), Some(KEY_NATION_GREECE), Some(KEY_NATION_GEORGIA), Some(KEY_NATION_ALBANIA)],
    [Some(KEY_NATION_GERMANY), Some(KEY_NATION_TURKEY), Some(KEY_NATION_FINLAND), Some(KEY_NATION_NORTHERN_IRELAND), Some(KEY_NATION_MOLDOVA), None],
    [Some(KEY_NATION_UKRAINE), Some(KEY_NATION_RUSSIA), Some(KEY_NATION_FRANCE), Some(KEY_NATION_ICELAND), Some(KEY_NATION_ARMENIA), Some(KEY_NATION_ANDORRA)],
    [Some(KEY_NATION_SWEDEN), Some(KEY_NATION_POLAND), Some(KEY_NATION_ENGLAND), Some(KEY_NATION_BULGARIA), Some(KEY_NATION_LUXEMBOURG), None],
    [Some(KEY_NATION_SPAIN), Some(KEY_NATION_ISRAEL), Some(KEY_NATION_AUSTRIA), Some(KEY_NATION_CYPRUS), Some(KEY_NATION_SAN_MARINO), None],
    [Some(KEY_NATION_PORTUGAL), Some(KEY_NATION_ROMANIA), Some(KEY_NATION_SLOVAKIA), Some(KEY_NATION_HUNGARY), Some(KEY_NATION_AZERBAIJAN), Some(KEY_NATION_LIECHTENSTEIN)],
    [Some(KEY_NATION_YUGOSLAVIA), Some(KEY_NATION_REPUBLIC_OF_IRELAND), Some(KEY_NATION_FYR_OF_MACEDONIA), Some(KEY_NATION_CROATIA), Some(KEY_NATION_MALTA), None],
    [Some(KEY_NATION_CZECH_REPUBLIC), Some(KEY_NATION_SCOTLAND), Some(KEY_NATION_BOSNIA_HERZEGOVINA), Some(KEY_NATION_LITHUANIA), Some(KEY_NATION_ESTONIA), Some(KEY_NATION_FAROE_ISLANDS)],
];

/// The Euro 2000 qualifying results entered at the start of a 1999 game, in the original's order (`hf`: the stage, -1
/// for group 1; the day; the month from 0 = January; the year; the home nation and goals; the away nation and goals).
pub(crate) const EURO_2000_RESULTS: [HistoricFixture; 220] = [
    hf(-1, 5, 8, 1998, KEY_NATION_WALES, 0, KEY_NATION_ITALY, 2), hf(-1, 5, 8, 1998, KEY_NATION_BELARUS, 0, KEY_NATION_DENMARK, 0),
    hf(-1, 10, 9, 1998, KEY_NATION_DENMARK, 1, KEY_NATION_WALES, 2), hf(-1, 10, 9, 1998, KEY_NATION_ITALY, 2, KEY_NATION_SWITZERLAND, 0),
    hf(-1, 14, 9, 1998, KEY_NATION_WALES, 3, KEY_NATION_BELARUS, 2), hf(-1, 14, 9, 1998, KEY_NATION_SWITZERLAND, 1, KEY_NATION_DENMARK, 1),
    hf(-1, 27, 2, 1999, KEY_NATION_BELARUS, 0, KEY_NATION_SWITZERLAND, 1), hf(-1, 27, 2, 1999, KEY_NATION_DENMARK, 1, KEY_NATION_ITALY, 2),
    hf(-1, 31, 2, 1999, KEY_NATION_SWITZERLAND, 2, KEY_NATION_WALES, 0), hf(-1, 31, 2, 1999, KEY_NATION_ITALY, 1, KEY_NATION_BELARUS, 1),
    hf(-1, 5, 5, 1999, KEY_NATION_DENMARK, 1, KEY_NATION_BELARUS, 0), hf(-1, 5, 5, 1999, KEY_NATION_ITALY, 4, KEY_NATION_WALES, 0),
    hf(-1, 9, 5, 1999, KEY_NATION_WALES, 0, KEY_NATION_DENMARK, 2), hf(-1, 9, 5, 1999, KEY_NATION_SWITZERLAND, 0, KEY_NATION_ITALY, 0),
    hf(-1, 4, 8, 1999, KEY_NATION_BELARUS, 1, KEY_NATION_WALES, 2), hf(-1, 4, 8, 1999, KEY_NATION_DENMARK, 2, KEY_NATION_SWITZERLAND, 1),
    hf(-1, 8, 8, 1999, KEY_NATION_ITALY, 2, KEY_NATION_DENMARK, 3), hf(-1, 8, 8, 1999, KEY_NATION_SWITZERLAND, 2, KEY_NATION_BELARUS, 0),
    hf(-1, 9, 9, 1999, KEY_NATION_BELARUS, 0, KEY_NATION_ITALY, 0), hf(-1, 9, 9, 1999, KEY_NATION_WALES, 0, KEY_NATION_SWITZERLAND, 2),
    hf(0, 5, 8, 1998, KEY_NATION_GEORGIA, 1, KEY_NATION_ALBANIA, 0), hf(0, 6, 8, 1998, KEY_NATION_GREECE, 2, KEY_NATION_SLOVENIA, 2),
    hf(0, 6, 8, 1998, KEY_NATION_NORWAY, 1, KEY_NATION_LATVIA, 3), hf(0, 10, 9, 1998, KEY_NATION_LATVIA, 1, KEY_NATION_GEORGIA, 0),
    hf(0, 10, 9, 1998, KEY_NATION_SLOVENIA, 1, KEY_NATION_NORWAY, 2), hf(0, 14, 9, 1998, KEY_NATION_GREECE, 3, KEY_NATION_GEORGIA, 0),
    hf(0, 14, 9, 1998, KEY_NATION_NORWAY, 2, KEY_NATION_ALBANIA, 2), hf(0, 14, 9, 1998, KEY_NATION_SLOVENIA, 1, KEY_NATION_LATVIA, 0),
    hf(0, 18, 10, 1998, KEY_NATION_ALBANIA, 0, KEY_NATION_GREECE, 0), hf(0, 27, 2, 1999, KEY_NATION_GREECE, 0, KEY_NATION_NORWAY, 2),
    hf(0, 27, 2, 1999, KEY_NATION_GEORGIA, 1, KEY_NATION_SLOVENIA, 1), hf(0, 31, 2, 1999, KEY_NATION_LATVIA, 0, KEY_NATION_GREECE, 0),
    hf(0, 28, 3, 1999, KEY_NATION_LATVIA, 0, KEY_NATION_ALBANIA, 0), hf(0, 28, 3, 1999, KEY_NATION_GEORGIA, 1, KEY_NATION_NORWAY, 4),
    hf(0, 30, 4, 1999, KEY_NATION_NORWAY, 1, KEY_NATION_GEORGIA, 0), hf(0, 5, 5, 1999, KEY_NATION_ALBANIA, 1, KEY_NATION_NORWAY, 2),
    hf(0, 5, 5, 1999, KEY_NATION_LATVIA, 1, KEY_NATION_SLOVENIA, 2), hf(0, 5, 5, 1999, KEY_NATION_GEORGIA, 1, KEY_NATION_GREECE, 2),
    hf(0, 9, 5, 1999, KEY_NATION_ALBANIA, 0, KEY_NATION_SLOVENIA, 1), hf(0, 9, 5, 1999, KEY_NATION_GREECE, 1, KEY_NATION_LATVIA, 2),
    hf(0, 18, 7, 1999, KEY_NATION_SLOVENIA, 2, KEY_NATION_ALBANIA, 0), hf(0, 4, 8, 1999, KEY_NATION_ALBANIA, 3, KEY_NATION_LATVIA, 3),
    hf(0, 4, 8, 1999, KEY_NATION_SLOVENIA, 2, KEY_NATION_GEORGIA, 1), hf(0, 4, 8, 1999, KEY_NATION_NORWAY, 1, KEY_NATION_GREECE, 0),
    hf(0, 8, 8, 1999, KEY_NATION_GEORGIA, 2, KEY_NATION_LATVIA, 2), hf(0, 8, 8, 1999, KEY_NATION_NORWAY, 4, KEY_NATION_SLOVENIA, 0),
    hf(0, 8, 8, 1999, KEY_NATION_GREECE, 2, KEY_NATION_ALBANIA, 0), hf(0, 9, 9, 1999, KEY_NATION_SLOVENIA, 0, KEY_NATION_GREECE, 3),
    hf(0, 9, 9, 1999, KEY_NATION_LATVIA, 1, KEY_NATION_NORWAY, 2), hf(0, 9, 9, 1999, KEY_NATION_ALBANIA, 2, KEY_NATION_GEORGIA, 1),
    hf(1, 5, 8, 1998, KEY_NATION_FINLAND, 3, KEY_NATION_MOLDOVA, 2), hf(1, 5, 8, 1998, KEY_NATION_TURKEY, 3, KEY_NATION_NORTHERN_IRELAND, 0),
    hf(1, 10, 9, 1998, KEY_NATION_NORTHERN_IRELAND, 1, KEY_NATION_FINLAND, 0), hf(1, 10, 9, 1998, KEY_NATION_TURKEY, 1, KEY_NATION_GERMANY, 0),
    hf(1, 14, 9, 1998, KEY_NATION_TURKEY, 1, KEY_NATION_FINLAND, 3), hf(1, 14, 9, 1998, KEY_NATION_MOLDOVA, 1, KEY_NATION_GERMANY, 3),
    hf(1, 18, 10, 1998, KEY_NATION_NORTHERN_IRELAND, 2, KEY_NATION_MOLDOVA, 2), hf(1, 27, 2, 1999, KEY_NATION_NORTHERN_IRELAND, 0, KEY_NATION_GERMANY, 3),
    hf(1, 27, 2, 1999, KEY_NATION_TURKEY, 2, KEY_NATION_MOLDOVA, 0), hf(1, 31, 2, 1999, KEY_NATION_MOLDOVA, 0, KEY_NATION_NORTHERN_IRELAND, 0),
    hf(1, 31, 2, 1999, KEY_NATION_GERMANY, 2, KEY_NATION_FINLAND, 0), hf(1, 4, 5, 1999, KEY_NATION_GERMANY, 6, KEY_NATION_MOLDOVA, 1),
    hf(1, 5, 5, 1999, KEY_NATION_FINLAND, 2, KEY_NATION_TURKEY, 4), hf(1, 9, 5, 1999, KEY_NATION_MOLDOVA, 0, KEY_NATION_FINLAND, 0),
    hf(1, 4, 8, 1999, KEY_NATION_NORTHERN_IRELAND, 0, KEY_NATION_TURKEY, 3), hf(1, 4, 8, 1999, KEY_NATION_FINLAND, 1, KEY_NATION_GERMANY, 2),
    hf(1, 8, 8, 1999, KEY_NATION_GERMANY, 4, KEY_NATION_NORTHERN_IRELAND, 0), hf(1, 8, 8, 1999, KEY_NATION_MOLDOVA, 1, KEY_NATION_TURKEY, 1),
    hf(1, 9, 9, 1999, KEY_NATION_FINLAND, 4, KEY_NATION_NORTHERN_IRELAND, 1), hf(1, 9, 9, 1999, KEY_NATION_GERMANY, 0, KEY_NATION_TURKEY, 0),
    hf(2, 5, 8, 1998, KEY_NATION_ARMENIA, 3, KEY_NATION_ANDORRA, 1), hf(2, 5, 8, 1998, KEY_NATION_ICELAND, 1, KEY_NATION_FRANCE, 1),
    hf(2, 5, 8, 1998, KEY_NATION_UKRAINE, 3, KEY_NATION_RUSSIA, 2), hf(2, 10, 9, 1998, KEY_NATION_ANDORRA, 0, KEY_NATION_UKRAINE, 2),
    hf(2, 10, 9, 1998, KEY_NATION_ARMENIA, 0, KEY_NATION_ICELAND, 0), hf(2, 10, 9, 1998, KEY_NATION_RUSSIA, 2, KEY_NATION_FRANCE, 3),
    hf(2, 14, 9, 1998, KEY_NATION_ICELAND, 1, KEY_NATION_RUSSIA, 0), hf(2, 14, 9, 1998, KEY_NATION_UKRAINE, 2, KEY_NATION_ARMENIA, 0),
    hf(2, 14, 9, 1998, KEY_NATION_FRANCE, 2, KEY_NATION_ANDORRA, 0), hf(2, 27, 2, 1999, KEY_NATION_ANDORRA, 0, KEY_NATION_ICELAND, 2),
    hf(2, 27, 2, 1999, KEY_NATION_ARMENIA, 0, KEY_NATION_RUSSIA, 3), hf(2, 27, 2, 1999, KEY_NATION_FRANCE, 0, KEY_NATION_UKRAINE, 0),
    hf(2, 31, 2, 1999, KEY_NATION_RUSSIA, 6, KEY_NATION_ANDORRA, 1), hf(2, 31, 2, 1999, KEY_NATION_UKRAINE, 1, KEY_NATION_ICELAND, 1),
    hf(2, 31, 2, 1999, KEY_NATION_FRANCE, 2, KEY_NATION_ARMENIA, 0), hf(2, 5, 5, 1999, KEY_NATION_ICELAND, 2, KEY_NATION_ARMENIA, 0),
    hf(2, 5, 5, 1999, KEY_NATION_UKRAINE, 4, KEY_NATION_ANDORRA, 0), hf(2, 5, 5, 1999, KEY_NATION_FRANCE, 2, KEY_NATION_RUSSIA, 3),
    hf(2, 9, 5, 1999, KEY_NATION_RUSSIA, 1, KEY_NATION_ICELAND, 0), hf(2, 9, 5, 1999, KEY_NATION_ARMENIA, 0, KEY_NATION_UKRAINE, 0),
    hf(2, 9, 5, 1999, KEY_NATION_ANDORRA, 0, KEY_NATION_FRANCE, 1), hf(2, 4, 8, 1999, KEY_NATION_UKRAINE, 0, KEY_NATION_FRANCE, 0),
    hf(2, 4, 8, 1999, KEY_NATION_RUSSIA, 2, KEY_NATION_ARMENIA, 0), hf(2, 4, 8, 1999, KEY_NATION_ICELAND, 3, KEY_NATION_ANDORRA, 0),
    hf(2, 8, 8, 1999, KEY_NATION_ARMENIA, 2, KEY_NATION_FRANCE, 3), hf(2, 8, 8, 1999, KEY_NATION_ICELAND, 0, KEY_NATION_UKRAINE, 1),
    hf(2, 8, 8, 1999, KEY_NATION_ANDORRA, 1, KEY_NATION_RUSSIA, 2), hf(2, 9, 9, 1999, KEY_NATION_FRANCE, 3, KEY_NATION_ICELAND, 2),
    hf(2, 9, 9, 1999, KEY_NATION_RUSSIA, 1, KEY_NATION_UKRAINE, 1), hf(2, 9, 9, 1999, KEY_NATION_ANDORRA, 0, KEY_NATION_ARMENIA, 3),
    hf(3, 5, 8, 1998, KEY_NATION_SWEDEN, 2, KEY_NATION_ENGLAND, 1), hf(3, 6, 8, 1998, KEY_NATION_BULGARIA, 0, KEY_NATION_POLAND, 3),
    hf(3, 10, 9, 1998, KEY_NATION_ENGLAND, 0, KEY_NATION_BULGARIA, 0), hf(3, 10, 9, 1998, KEY_NATION_POLAND, 3, KEY_NATION_LUXEMBOURG, 0),
    hf(3, 14, 9, 1998, KEY_NATION_BULGARIA, 0, KEY_NATION_SWEDEN, 1), hf(3, 14, 9, 1998, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_ENGLAND, 3),
    hf(3, 27, 2, 1999, KEY_NATION_ENGLAND, 3, KEY_NATION_POLAND, 1), hf(3, 27, 2, 1999, KEY_NATION_SWEDEN, 2, KEY_NATION_LUXEMBOURG, 0),
    hf(3, 31, 2, 1999, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_BULGARIA, 2), hf(3, 31, 2, 1999, KEY_NATION_POLAND, 0, KEY_NATION_SWEDEN, 1),
    hf(3, 4, 5, 1999, KEY_NATION_POLAND, 2, KEY_NATION_BULGARIA, 0), hf(3, 5, 5, 1999, KEY_NATION_ENGLAND, 0, KEY_NATION_SWEDEN, 0),
    hf(3, 9, 5, 1999, KEY_NATION_BULGARIA, 1, KEY_NATION_ENGLAND, 1), hf(3, 9, 5, 1999, KEY_NATION_LUXEMBOURG, 2, KEY_NATION_POLAND, 3),
    hf(3, 4, 8, 1999, KEY_NATION_SWEDEN, 1, KEY_NATION_BULGARIA, 0), hf(3, 4, 8, 1999, KEY_NATION_ENGLAND, 6, KEY_NATION_LUXEMBOURG, 0),
    hf(3, 8, 8, 1999, KEY_NATION_POLAND, 0, KEY_NATION_ENGLAND, 0), hf(3, 8, 8, 1999, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_SWEDEN, 1),
    hf(3, 9, 9, 1999, KEY_NATION_SWEDEN, 2, KEY_NATION_POLAND, 0), hf(3, 10, 9, 1999, KEY_NATION_BULGARIA, 3, KEY_NATION_LUXEMBOURG, 0),
    hf(4, 5, 8, 1998, KEY_NATION_AUSTRIA, 1, KEY_NATION_ISRAEL, 1), hf(4, 5, 8, 1998, KEY_NATION_CYPRUS, 3, KEY_NATION_SPAIN, 2),
    hf(4, 10, 9, 1998, KEY_NATION_CYPRUS, 0, KEY_NATION_AUSTRIA, 3), hf(4, 10, 9, 1998, KEY_NATION_SAN_MARINO, 0, KEY_NATION_ISRAEL, 5),
    hf(4, 14, 9, 1998, KEY_NATION_SAN_MARINO, 1, KEY_NATION_AUSTRIA, 4), hf(4, 14, 9, 1998, KEY_NATION_ISRAEL, 1, KEY_NATION_SPAIN, 2),
    hf(4, 18, 10, 1998, KEY_NATION_SAN_MARINO, 0, KEY_NATION_CYPRUS, 1), hf(4, 10, 1, 1999, KEY_NATION_CYPRUS, 4, KEY_NATION_SAN_MARINO, 0),
    hf(4, 27, 2, 1999, KEY_NATION_SPAIN, 9, KEY_NATION_AUSTRIA, 0), hf(4, 28, 2, 1999, KEY_NATION_ISRAEL, 3, KEY_NATION_CYPRUS, 0),
    hf(4, 31, 2, 1999, KEY_NATION_SAN_MARINO, 0, KEY_NATION_SPAIN, 6), hf(4, 28, 3, 1999, KEY_NATION_AUSTRIA, 7, KEY_NATION_SAN_MARINO, 0),
    hf(4, 5, 5, 1999, KEY_NATION_SPAIN, 9, KEY_NATION_SAN_MARINO, 0), hf(4, 6, 5, 1999, KEY_NATION_ISRAEL, 5, KEY_NATION_AUSTRIA, 0),
    hf(4, 4, 8, 1999, KEY_NATION_AUSTRIA, 1, KEY_NATION_SPAIN, 3), hf(4, 5, 8, 1999, KEY_NATION_CYPRUS, 3, KEY_NATION_ISRAEL, 2),
    hf(4, 8, 8, 1999, KEY_NATION_SPAIN, 8, KEY_NATION_CYPRUS, 0), hf(4, 8, 8, 1999, KEY_NATION_ISRAEL, 8, KEY_NATION_SAN_MARINO, 0),
    hf(4, 9, 9, 1999, KEY_NATION_SPAIN, 3, KEY_NATION_ISRAEL, 0), hf(4, 10, 9, 1999, KEY_NATION_AUSTRIA, 3, KEY_NATION_CYPRUS, 1),
    hf(5, 2, 8, 1998, KEY_NATION_ROMANIA, 7, KEY_NATION_LIECHTENSTEIN, 0), hf(5, 5, 8, 1998, KEY_NATION_SLOVAKIA, 3, KEY_NATION_AZERBAIJAN, 0),
    hf(5, 6, 8, 1998, KEY_NATION_HUNGARY, 1, KEY_NATION_PORTUGAL, 3), hf(5, 10, 9, 1998, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_SLOVAKIA, 4),
    hf(5, 10, 9, 1998, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_HUNGARY, 4), hf(5, 10, 9, 1998, KEY_NATION_PORTUGAL, 0, KEY_NATION_ROMANIA, 1),
    hf(5, 14, 9, 1998, KEY_NATION_LIECHTENSTEIN, 2, KEY_NATION_AZERBAIJAN, 1), hf(5, 14, 9, 1998, KEY_NATION_HUNGARY, 1, KEY_NATION_ROMANIA, 1),
    hf(5, 14, 9, 1998, KEY_NATION_SLOVAKIA, 0, KEY_NATION_PORTUGAL, 3), hf(5, 26, 2, 1999, KEY_NATION_PORTUGAL, 7, KEY_NATION_AZERBAIJAN, 0),
    hf(5, 27, 2, 1999, KEY_NATION_HUNGARY, 5, KEY_NATION_LIECHTENSTEIN, 0), hf(5, 27, 2, 1999, KEY_NATION_ROMANIA, 0, KEY_NATION_SLOVAKIA, 0),
    hf(5, 31, 2, 1999, KEY_NATION_SLOVAKIA, 0, KEY_NATION_HUNGARY, 0), hf(5, 31, 2, 1999, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_ROMANIA, 1),
    hf(5, 31, 2, 1999, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_PORTUGAL, 5), hf(5, 5, 5, 1999, KEY_NATION_AZERBAIJAN, 4, KEY_NATION_LIECHTENSTEIN, 0),
    hf(5, 5, 5, 1999, KEY_NATION_PORTUGAL, 1, KEY_NATION_SLOVAKIA, 0), hf(5, 5, 5, 1999, KEY_NATION_ROMANIA, 2, KEY_NATION_HUNGARY, 0),
    hf(5, 9, 5, 1999, KEY_NATION_HUNGARY, 0, KEY_NATION_SLOVAKIA, 1), hf(5, 9, 5, 1999, KEY_NATION_PORTUGAL, 8, KEY_NATION_LIECHTENSTEIN, 0),
    hf(5, 9, 5, 1999, KEY_NATION_ROMANIA, 4, KEY_NATION_AZERBAIJAN, 0), hf(5, 3, 8, 1999, KEY_NATION_AZERBAIJAN, 1, KEY_NATION_PORTUGAL, 1),
    hf(5, 4, 8, 1999, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_HUNGARY, 0), hf(5, 4, 8, 1999, KEY_NATION_SLOVAKIA, 1, KEY_NATION_ROMANIA, 5),
    hf(5, 8, 8, 1999, KEY_NATION_SLOVAKIA, 2, KEY_NATION_LIECHTENSTEIN, 0), hf(5, 8, 8, 1999, KEY_NATION_ROMANIA, 1, KEY_NATION_PORTUGAL, 1),
    hf(5, 8, 8, 1999, KEY_NATION_HUNGARY, 3, KEY_NATION_AZERBAIJAN, 0), hf(5, 9, 9, 1999, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_ROMANIA, 3),
    hf(5, 9, 9, 1999, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_SLOVAKIA, 1), hf(5, 10, 9, 1999, KEY_NATION_PORTUGAL, 3, KEY_NATION_HUNGARY, 0),
    hf(6, 5, 8, 1998, KEY_NATION_REPUBLIC_OF_IRELAND, 2, KEY_NATION_CROATIA, 0), hf(6, 6, 8, 1998, KEY_NATION_FYR_OF_MACEDONIA, 4, KEY_NATION_MALTA, 0),
    hf(6, 10, 9, 1998, KEY_NATION_MALTA, 1, KEY_NATION_CROATIA, 4), hf(6, 14, 9, 1998, KEY_NATION_CROATIA, 3, KEY_NATION_FYR_OF_MACEDONIA, 2),
    hf(6, 14, 9, 1998, KEY_NATION_REPUBLIC_OF_IRELAND, 5, KEY_NATION_MALTA, 0), hf(6, 18, 10, 1998, KEY_NATION_YUGOSLAVIA, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 0),
    hf(6, 18, 10, 1998, KEY_NATION_MALTA, 1, KEY_NATION_FYR_OF_MACEDONIA, 2), hf(6, 10, 1, 1999, KEY_NATION_MALTA, 0, KEY_NATION_YUGOSLAVIA, 3),
    hf(6, 5, 5, 1999, KEY_NATION_FYR_OF_MACEDONIA, 1, KEY_NATION_CROATIA, 1), hf(6, 8, 5, 1999, KEY_NATION_YUGOSLAVIA, 4, KEY_NATION_MALTA, 1),
    hf(6, 9, 5, 1999, KEY_NATION_REPUBLIC_OF_IRELAND, 1, KEY_NATION_FYR_OF_MACEDONIA, 0), hf(6, 18, 7, 1999, KEY_NATION_YUGOSLAVIA, 0, KEY_NATION_CROATIA, 0),
    hf(6, 21, 7, 1999, KEY_NATION_CROATIA, 2, KEY_NATION_MALTA, 1), hf(6, 1, 8, 1999, KEY_NATION_REPUBLIC_OF_IRELAND, 2, KEY_NATION_YUGOSLAVIA, 1),
    hf(6, 4, 8, 1999, KEY_NATION_CROATIA, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 0), hf(6, 4, 8, 1999, KEY_NATION_YUGOSLAVIA, 3, KEY_NATION_FYR_OF_MACEDONIA, 1),
    hf(6, 8, 8, 1999, KEY_NATION_MALTA, 2, KEY_NATION_REPUBLIC_OF_IRELAND, 3), hf(6, 8, 8, 1999, KEY_NATION_FYR_OF_MACEDONIA, 2, KEY_NATION_YUGOSLAVIA, 4),
    hf(6, 10, 9, 1999, KEY_NATION_CROATIA, 2, KEY_NATION_YUGOSLAVIA, 2), hf(6, 10, 9, 1999, KEY_NATION_FYR_OF_MACEDONIA, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 1),
    hf(7, 4, 5, 1998, KEY_NATION_ESTONIA, 5, KEY_NATION_FAROE_ISLANDS, 0), hf(7, 19, 7, 1998, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_FAROE_ISLANDS, 0),
    hf(7, 5, 8, 1998, KEY_NATION_LITHUANIA, 0, KEY_NATION_SCOTLAND, 0), hf(7, 5, 8, 1998, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_ESTONIA, 1),
    hf(7, 6, 8, 1998, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_CZECH_REPUBLIC, 1), hf(7, 10, 9, 1998, KEY_NATION_SCOTLAND, 3, KEY_NATION_ESTONIA, 2),
    hf(7, 10, 9, 1998, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_CZECH_REPUBLIC, 3), hf(7, 10, 9, 1998, KEY_NATION_LITHUANIA, 0, KEY_NATION_FAROE_ISLANDS, 0),
    hf(7, 14, 9, 1998, KEY_NATION_CZECH_REPUBLIC, 4, KEY_NATION_ESTONIA, 1), hf(7, 14, 9, 1998, KEY_NATION_SCOTLAND, 2, KEY_NATION_FAROE_ISLANDS, 1),
    hf(7, 14, 9, 1998, KEY_NATION_LITHUANIA, 4, KEY_NATION_BOSNIA_HERZEGOVINA, 2), hf(7, 27, 2, 1999, KEY_NATION_CZECH_REPUBLIC, 2, KEY_NATION_LITHUANIA, 0),
    hf(7, 31, 2, 1999, KEY_NATION_LITHUANIA, 1, KEY_NATION_ESTONIA, 2), hf(7, 31, 2, 1999, KEY_NATION_SCOTLAND, 1, KEY_NATION_CZECH_REPUBLIC, 2),
    hf(7, 5, 5, 1999, KEY_NATION_FAROE_ISLANDS, 1, KEY_NATION_SCOTLAND, 1), hf(7, 5, 5, 1999, KEY_NATION_ESTONIA, 0, KEY_NATION_CZECH_REPUBLIC, 2),
    hf(7, 5, 5, 1999, KEY_NATION_BOSNIA_HERZEGOVINA, 2, KEY_NATION_LITHUANIA, 0), hf(7, 9, 5, 1999, KEY_NATION_FAROE_ISLANDS, 2, KEY_NATION_BOSNIA_HERZEGOVINA, 2),
    hf(7, 9, 5, 1999, KEY_NATION_ESTONIA, 1, KEY_NATION_LITHUANIA, 2), hf(7, 9, 5, 1999, KEY_NATION_CZECH_REPUBLIC, 3, KEY_NATION_SCOTLAND, 2),
    hf(7, 4, 8, 1999, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_SCOTLAND, 2), hf(7, 4, 8, 1999, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_ESTONIA, 2),
    hf(7, 4, 8, 1999, KEY_NATION_LITHUANIA, 0, KEY_NATION_CZECH_REPUBLIC, 4), hf(7, 8, 8, 1999, KEY_NATION_ESTONIA, 0, KEY_NATION_SCOTLAND, 0),
    hf(7, 8, 8, 1999, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_LITHUANIA, 1), hf(7, 8, 8, 1999, KEY_NATION_CZECH_REPUBLIC, 3, KEY_NATION_BOSNIA_HERZEGOVINA, 0),
    hf(7, 5, 9, 1999, KEY_NATION_SCOTLAND, 1, KEY_NATION_BOSNIA_HERZEGOVINA, 0), hf(7, 9, 9, 1999, KEY_NATION_CZECH_REPUBLIC, 2, KEY_NATION_FAROE_ISLANDS, 0),
    hf(7, 9, 9, 1999, KEY_NATION_SCOTLAND, 3, KEY_NATION_LITHUANIA, 0), hf(7, 9, 9, 1999, KEY_NATION_ESTONIA, 1, KEY_NATION_BOSNIA_HERZEGOVINA, 4),
];

// ---------- rx09_14: the 58 Brazilian awards (award/brazil_awards.cpp) ----------

/// Builds the Brazilian awards (`nation_awards_build`, 58, the error box at line 0xa3), all with the nation id the object
/// carries, kind 0, no scope and for players (the managers too), team awards with mode 0:
/// - First Division (0 to 4): the team of the week (team award, reputations 2000/0, span 1), the player of the year
///   (6000/3500), the top goalscorer (7000/3000, option 1), the young player of the year (5000/2500) and the team of
///   the year (team award, 5000/2000, span 0);
/// - Second Division (5 to 9): the same with 1000/0, 3000/500, 3500/500, 2500/1000 and 2500/100;
/// - each state championship of `BRAZIL_STATES` (10 + 4k): the team of the week (500/0, span 1), the best player
///   (5000/1500), the top goalscorer (4500/1000, option 1) and the best goalkeeper (3000/0).
/// Original: `BrazilAwards::init_awards` (0x43d340, brazil_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn brazil_awards_init_awards(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let team = |i: usize, key: usize, national: u32, world: u32, comp: usize, span: u32| AwardSpec::Team([n, i as u32, k(key), national, world, k(comp), span, 0, f, 1]);
    let year = |i: usize, key: usize, national: u32, world: u32, comp: usize, option: u32| AwardSpec::Year([n, i as u32, k(key), national, world, k(comp), 0, 0, option, f, 1]);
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
        specs.push(team(i, goalkeeper + 8, 500, 0, comp, 1));
        specs.push(year(i + 1, goalkeeper + 4, 5000, 1500, comp, 0)); // rx09_14: the state best player
        specs.push(year(i + 2, goalkeeper + 0xc, 4500, 1000, comp, 1));
        specs.push(year(i + 3, goalkeeper, 3000, 0, comp, 0));
    }
    covered!("rx09_14 brazilian awards built");
    nation_awards_build(this, &specs, BRAZIL_AWARDS_CPP, 0xa3);
}

/// Comparer for `brazil_awards_init_awards` (`compare_nation_awards_init`): only the original runs (it allocates the
/// awards); each award built for this nation in its slot.
pub(crate) unsafe extern "thiscall" fn compare_brazil_awards_init_awards(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_BRAZIL_AWARDS_INIT_AWARDS);
    compare_nation_awards_init(this, || o(this, file), "brazil_awards_init_awards");
}

// ---------- rx13_8: the fate news texts of the three Brazilian national divisions (bra_nat_first.cpp, bra_nat_second.cpp, bra_nat_third.cpp) ----------

/// "{club} have qualified for the quarter final of the {league}." and "{club} qualify for quarter final".
const BRA_FIRST_QUARTER_FINAL_TEXT: usize = 0x98ab08;
const BRA_FIRST_QUARTER_FINAL_SHORT_TEXT: usize = 0x98aad8;
/// "{club} win {competition}" and "{club} lose in {competition} final" (the first and second divisions).
const BRA_WIN_TEXT: usize = 0x98aaa8;
const BRA_LOSE_FINAL_TEXT: usize = 0x98aa70;
/// "{club} have qualified for the second round of the {league}." and "{club} qualify for second round".
const BRA_THIRD_SECOND_ROUND_TEXT: usize = 0x98ac50;
const BRA_THIRD_SECOND_ROUND_SHORT_TEXT: usize = 0x98ac24;
/// "{club} win {competition}" (the third division's champion).
const BRA_THIRD_WIN_TEXT: usize = 0x98abe4;

/// The base fate text of a competition (`exe::comp_build_fate_news_text`) with the routine's own arguments, the stage
/// it passes, the 7th argument 0 and the 8th and 9th as given (some paths pass 0).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn fate_base_text(this: usize, club_id: u32, outcome: u32, stage: i32, a4: u32, a5: u32, a6: u32, a8: u32, news: u32, text: usize) {
    exe::comp_build_fate_news_text(this, club_id, outcome, stage, a4, a5 as usize, a6, 0, a8, news, text)
}

/// Writes a fate headline into `text`: `template` (`langlib_sprintf` into the shared buffer 0xde1f64) with the club's
/// gender (`club::SHORT_GENDER_NAME`, signed) twice, then, with `comp_words`, the competition's gender
/// (`competition::SHORT_GENDER_NAME`) twice, the club's `club::SHORT_NAME` and, with `comp_words`, the competition's name
/// at `comp_name` (its short name or its full name); without `comp_words` only the club's gender twice and its name.
/// The text set (`exe::text_set_string`), the club's link (0x7d5) and, with `comp_link`, the competition's link (0x7d0,
/// the same name).
pub(crate) unsafe fn fate_headline(text: usize, club_id: u32, comp: usize, comp_name: usize, template: usize, comp_words: bool, comp_link: bool) {
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    let name = club.addr() + club::SHORT_NAME;
    let name_of_comp = comp + comp_name;
    if comp_words {
        let cg = read_u8(comp + competition::SHORT_GENDER_NAME) as i8 as i32;
        story_lang!(PRAISE_TEXT_BUFFER, template, g, g, cg, cg, name, name_of_comp);
    } else {
        story_lang!(PRAISE_TEXT_BUFFER, template, g, g, name);
    }
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, name as *const u8, 0x7d5, club);
    if comp_link {
        exe::text_add_link(text, name_of_comp as *const u8, 0x7d0, comp);
    }
}

/// The headline a Brazilian first or second division fate gets at stage 0 (the final) without a news object: the
/// title (1) or the final lost (2); None for the base text.
fn bra_final_headline(outcome: u8) -> Option<usize> {
    match outcome {
        1 => Some(BRA_WIN_TEXT),
        2 => Some(BRA_LOSE_FINAL_TEXT), // rx13_8: the final lost
        _ => None,
    }
}

/// The final (stage 0) of the Brazilian first and second divisions: with a news object the base text (stage 0); without
/// one, the title or the final lost (`bra_final_headline`, with the competition's words and both links), and any other
/// outcome the base text with the 8th and 9th arguments 0.
#[allow(clippy::too_many_arguments)]
unsafe fn bra_final_fate(this: usize, club_id: u32, outcome: u32, a4: u32, a5: u32, a6: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        return fate_base_text(this, club_id, outcome, 0, a4, a5, a6, a8, news, text);
    }
    match bra_final_headline(outcome as u8) {
        Some(t) => {
            covered!("rx13_8 brazilian final headline");
            fate_headline(text, club_id, read_usize(this + 4), competition::SHORT_NAME, t, true, true)
        }
        None => fate_base_text(this, club_id, outcome, 0, a4, a5, a6, 0, 0, text),
    }
}

/// rule: the Brazilian first division news of a club's fate: over the season (stage 0xff) a club through to the
/// quarter finals gets "{club} have qualified for the quarter final of the {league}." (with a news object) or "{club}
/// qualify for quarter final"; in the final (stage 0) the winner "{club} win {league}" and the loser "{club} lose in
/// {league} final" (without a news object); every other fate, the base competition text
///
/// `BraNatFirst::build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28).
/// Stage (byte) 0xff: outcome (byte) 6, the headline (`fate_headline`: the long one with the competition's words when
/// `news`, the short one otherwise; both links in both); another outcome, the base text with stage −1. Stage 0:
/// `bra_final_fate`. Other stages: nothing.
/// Original: `BraNatFirst::build_fate_news_text` (0x42ac70, bra_nat_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bra_nat_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    match stage as u8 {
        0xff if outcome as u8 == 6 => {
            covered!("rx13_8 brazilian quarter final headline");
            let long = news != 0;
            let t = if long { BRA_FIRST_QUARTER_FINAL_TEXT } else { BRA_FIRST_QUARTER_FINAL_SHORT_TEXT };
            fate_headline(text, club_id, read_usize(this + 4), competition::SHORT_NAME, t, long, true)
        }
        0xff => fate_base_text(this, club_id, outcome, -1, a4, a5, a6, a8, news, text),
        0 => bra_final_fate(this, club_id, outcome, a4, a5, a6, a8, news, text),
        _ => {}
    }
}

/// rule: the Brazilian second division news of a club's fate: in the final (stage 0) the winner "{club} win {league}"
/// and the loser "{club} lose in {league} final" (without a news object); every other fate, the base competition text
///
/// `BraNatSecond::build_fate_news_text(..)` (10 dwords, ret 0x28). Stage (byte) 0xff: the base text with stage −1.
/// Stage 0: `bra_final_fate`. Other stages: nothing.
/// Original: `BraNatSecond::build_fate_news_text` (0x42d0d0, bra_nat_second.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bra_nat_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    match stage as u8 {
        0xff => fate_base_text(this, club_id, outcome, -1, a4, a5, a6, a8, news, text),
        0 => bra_final_fate(this, club_id, outcome, a4, a5, a6, a8, news, text),
        _ => {}
    }
}

/// rule: the Brazilian third division news of a club's fate: in the first round (stages below 7) a club through gets
/// "{club} have qualified for the second round of the {league}." (with a news object) or "{club} qualify for second
/// round"; the champion of the last stage (10) without a news object gets the title headline; every other fate up to
/// stage 10, the base competition text
///
/// `BraNatThird::build_fate_news_text(..)` (10 dwords, ret 0x28). Outcome (byte) 6 with the stage (signed byte) below 7:
/// the headline (`fate_headline`, the long one when `news`; both links). Otherwise, stage 7: the base text with stage
/// 7; stages below 10: the base text with the stage argument as passed; stage 10: without `news` and outcome 1, the
/// title (`bra_third_champion_headline`); else the base text with stage 10 and then, again, the shared buffer set as the
/// text with both links (`bra_third_relink`). Above 10: nothing.
/// Original: `BraNatThird::build_fate_news_text` (0x42ec60, bra_nat_third.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bra_nat_third_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let s = stage as u8 as i8;
    if outcome as u8 == 6 && s < 7 {
        covered!("rx13_8 brazilian third second round headline");
        let long = news != 0;
        let t = if long { BRA_THIRD_SECOND_ROUND_TEXT } else { BRA_THIRD_SECOND_ROUND_SHORT_TEXT };
        return fate_headline(text, club_id, read_usize(this + 4), competition::SHORT_NAME, t, long, true);
    }
    match s {
        7 => fate_base_text(this, club_id, outcome, 7, a4, a5, a6, a8, news, text),
        s if s < 10 => fate_base_text(this, club_id, outcome, stage as i32, a4, a5, a6, a8, news, text),
        10 if news == 0 && outcome as u8 == 1 => {
            covered!("rx13_8 brazilian third champion");
            bra_third_champion_headline(text, club_id, read_usize(this + 4))
        }
        10 => {
            fate_base_text(this, club_id, outcome, 10, a4, a5, a6, a8, news, text);
            bra_third_relink(text, club_id, read_usize(this + 4)) // rx13_8: the base text set again
        }
        _ => {}
    }
}

/// The third division's title headline, as the original pushes it: the club's gender twice, the competition's gender
/// once, then the club's name, the competition's short name twice (the template wants four genders and two names, so
/// the club's name goes in as the fourth gender and the competition's name in the club's place: a defect of the
/// original); then the text and both links (`bra_third_relink`).
unsafe fn bra_third_champion_headline(text: usize, club_id: u32, comp: usize) {
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    let cg = read_u8(comp + competition::SHORT_GENDER_NAME) as i8 as i32;
    let name = club.addr() + club::SHORT_NAME;
    let comp_name = comp + competition::SHORT_NAME;
    story_lang!(PRAISE_TEXT_BUFFER, BRA_THIRD_WIN_TEXT, g, g, cg, name, comp_name, comp_name); // rx13_8: the original's arguments
    bra_third_relink(text, club_id, comp);
}

/// The end of the third division's stage 10: the shared buffer set as the text (`exe::text_set_string`) and the club's
/// (0x7d5) and the competition's (0x7d0) links.
unsafe fn bra_third_relink(text: usize, club_id: u32, comp: usize) {
    let club = club_at(club_id as isize);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// The comparer of a fate text routine: `text_only` (the path writes only the text: the headlines) side by side with
/// `compare_text_writer` (the original into the caller's Text, the copy into a local one); the paths through the base
/// competition text only the original (it may also write the news object, which takes its text once).
pub(crate) unsafe fn compare_fate_text(name: &'static str, text_only: bool, club_id: u32, outcome: u32, stage: u32, news: u32, text: usize,
    original: impl FnOnce(), copy: impl FnOnce(usize)) {
    if !text_only || text == 0 {
        return original();
    }
    compare_text_writer(text, original, copy, || format!("{}(club {}, outcome {}, stage {}, news {})", name, club_id, outcome as u8, stage as u8 as i8, news));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BRA_NAT_FIRST_BUILD_FATE_NEWS_TEXT);
    let text_only = match stage as u8 {
        0xff => outcome as u8 == 6,
        0 => news == 0 && bra_final_headline(outcome as u8).is_some(),
        _ => false,
    };
    compare_fate_text("bra_nat_first_build_fate_news_text", text_only, club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| bra_nat_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BRA_NAT_SECOND_BUILD_FATE_NEWS_TEXT);
    let text_only = stage as u8 == 0 && news == 0 && bra_final_headline(outcome as u8).is_some();
    compare_fate_text("bra_nat_second_build_fate_news_text", text_only, club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| bra_nat_second_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_third_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BRA_NAT_THIRD_BUILD_FATE_NEWS_TEXT);
    let s = stage as u8 as i8;
    let text_only = (outcome as u8 == 6 && s < 7) || (s == 10 && news == 0 && outcome as u8 == 1);
    compare_fate_text("bra_nat_third_build_fate_news_text", text_only, club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| bra_nat_third_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

// ---------- rx13_9: the fate news texts of the Gaucho and Rio state leagues and of the MLS (bra_reg_gaucho.cpp, bra_reg_rio.cpp, usa_mls.cpp) ----------

/// "{club} have qualified for the {league} semi finals.", "{club} qualify for semi finals" and "{club} have won the
/// {league} championship." (the Gaucho and Rio state leagues).
const STATE_SEMI_FINAL_TEXT: usize = 0x98ad98;
const STATE_SEMI_FINAL_SHORT_TEXT: usize = 0x98ad5c;
const STATE_CHAMPIONSHIP_TEXT: usize = 0x98acec;
/// "{club} qualify for quarter finals", "{club} qualify for {league} final" and "{club} win {league}" (the MLS).
const MLS_QUARTER_FINAL_TEXT: usize = 0xaa2064;
const MLS_FINAL_TEXT: usize = 0xaa2020;
const MLS_WIN_TEXT: usize = 0xaa1fec;

/// The fate news text of the Gaucho and Rio state leagues (the same body, read instruction by instruction; only the
/// final stage differs: 0 for the Gaucho, 2 for Rio). The competition goes by its full name (`competition::NAME`) with
/// its short name's gender.
///
/// Stage (byte) 0xff: outcome (byte) 6, the semi final headline (`fate_headline`: the long one with the competition's
/// words when `news`, the short one otherwise; both links); another outcome, the base text with stage −1. The final
/// stage: with `news` the base text with that stage; without, outcome 1 the championship headline (with the
/// competition's words, only the club's link), another outcome the base text with that stage and the 9th argument 0.
/// Other stages: nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn state_league_fate_news(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a8: u32, news: u32, text: usize,
    final_stage: u8) {
    let comp = read_usize(this + 4);
    let s = stage as u8;
    if s == 0xff {
        if outcome as u8 != 6 {
            return fate_base_text(this, club_id, outcome, -1, a4, a5, a6, a8, news, text);
        }
        covered!("rx13_9 state league semi final headline");
        let long = news != 0;
        let t = if long { STATE_SEMI_FINAL_TEXT } else { STATE_SEMI_FINAL_SHORT_TEXT };
        return fate_headline(text, club_id, comp, competition::NAME, t, long, true);
    }
    if s != final_stage {
        return;
    }
    if news != 0 {
        return fate_base_text(this, club_id, outcome, final_stage as i32, a4, a5, a6, a8, news, text);
    }
    if outcome as u8 == 1 {
        covered!("rx13_9 state league champion headline");
        return fate_headline(text, club_id, comp, competition::NAME, STATE_CHAMPIONSHIP_TEXT, true, false); // rx13_9: only the club's link
    }
    fate_base_text(this, club_id, outcome, final_stage as i32, a4, a5, a6, a8, 0, text)
}

/// Whether a state league fate takes only the text (the headlines), for the comparer.
fn state_league_text_only(stage: u32, outcome: u32, news: u32, final_stage: u8) -> bool {
    let s = stage as u8;
    (s == 0xff && outcome as u8 == 6) || (s == final_stage && news == 0 && outcome as u8 == 1)
}

/// rule: the Gaucho state league news of a club's fate: over the season a club through to the semi finals ("{club}
/// have qualified for the {league} semi finals." with the full news, or the short headline); in the final (stage 0)
/// the champion without the full news, "{club} have won the {league} championship."; every other fate, the base
/// competition text (`state_league_fate_news` with the final stage 0).
/// Original: `BraRegGaucho::build_fate_news_text` (0x432770, bra_reg_gaucho.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bra_reg_gaucho_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    state_league_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 0) // rx13_9: the Gaucho final is stage 0
}

/// rule: the Rio state league news of a club's fate, as the Gaucho's with the final at stage 2
/// (`state_league_fate_news` with the final stage 2).
/// Original: `BraRegRio::build_fate_news_text` (0x43ab20, bra_reg_rio.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bra_reg_rio_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    state_league_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 2) // rx13_9: the Rio final is stage 2
}

/// The MLS headline a fate gets without a news object, or None: before the play-offs (stage below 2, signed) a club
/// through (6) to the quarter finals; in the semi finals (2) the final reached and in the final (3) the title (outcome
/// 1).
fn mls_headline(stage: u32, outcome: u32) -> Option<usize> {
    match (stage as u8 as i8, outcome as u8) {
        (s, 6) if s < 2 => Some(MLS_QUARTER_FINAL_TEXT),
        (2, 1) => Some(MLS_FINAL_TEXT),
        (3, 1) => Some(MLS_WIN_TEXT),
        _ => None,
    }
}

/// rule: the MLS news of a club's fate: before the play-offs a club through to the quarter finals (the generic group
/// sentence with the full news, else "{club} qualify for quarter finals"); in the semi finals and the final, the tie
/// result with the full news, else "{club} qualify for {league} final" and "{club} win {league}" for the winner and the
/// generic win or defeat sentence for the others
///
/// `UsaMls::build_fate_news_text(..)` (10 dwords, ret 0x28). Stage (signed byte) below 2 with outcome (byte) 6: with
/// `news`, `exe::comp_util_write_group_qualify_news`(club_id, a4, the competition, 6, news, text); without, the short
/// headline with the club's link whose target is the club's name, not the club (a defect of the original:
/// `mls_quarter_final_headline`). Stages 2 and 3: with `news`, `exe::comp_util_write_cup_tie_result_news`(club_id, a5,
/// a8, outcome, a6, text); without, outcome 1 the headline (`fate_headline` with the competition's words and both
/// links), else `exe::comp_util_write_cup_win_or_defeat_news`(club_id, a5, outcome, text). Other cases: nothing.
/// Original: `UsaMls::build_fate_news_text` (0x908360, usa_mls.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn usa_mls_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let comp = read_usize(this + 4);
    let s = stage as u8 as i8;
    if s < 2 && outcome as u8 == 6 {
        if news != 0 {
            return exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
        }
        covered!("rx13_9 mls quarter final headline");
        return mls_quarter_final_headline(text, club_id);
    }
    if s != 2 && s != 3 {
        return;
    }
    if news != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
    }
    match mls_headline(stage, outcome) {
        Some(t) => {
            covered!("rx13_9 mls final headline");
            fate_headline(text, club_id, comp, competition::SHORT_NAME, t, true, true)
        }
        None => exe::comp_util_write_cup_win_or_defeat_news(club_id, a5, outcome, text),
    }
}

/// The MLS quarter final headline (`MLS_QUARTER_FINAL_TEXT` with the club's gender twice and its short name) set as the
/// text, with the club's link (0x7d5) whose target is the club's short name address, as the original pushes it.
unsafe fn mls_quarter_final_headline(text: usize, club_id: u32) {
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    let name = club.addr() + club::SHORT_NAME;
    story_lang!(PRAISE_TEXT_BUFFER, MLS_QUARTER_FINAL_TEXT, g, g, name);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, name as *const u8, 0x7d5, name); // rx13_9: the name as the link's target
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BRA_REG_GAUCHO_BUILD_FATE_NEWS_TEXT);
    compare_fate_text("bra_reg_gaucho_build_fate_news_text", state_league_text_only(stage, outcome, news, 0), club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| bra_reg_gaucho_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_rio_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_BRA_REG_RIO_BUILD_FATE_NEWS_TEXT);
    compare_fate_text("bra_reg_rio_build_fate_news_text", state_league_text_only(stage, outcome, news, 2), club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| bra_reg_rio_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_usa_mls_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_USA_MLS_BUILD_FATE_NEWS_TEXT);
    let text_only = news == 0 && mls_headline(stage, outcome).is_some();
    compare_fate_text("usa_mls_build_fate_news_text", text_only, club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| usa_mls_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

// ---------- rx13_13: the Oceania Club Championship at career creation (oceania_club_champ.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\comp\eurocomp\oceania_club_champ.cpp" (the error boxes).
const OCEANIA_CLUB_CHAMP_CPP: usize = 0xa6a068;
/// The Oceania Club Championship's vtable and its `set_up_rules` (0x7979b0, thiscall, ret 0; through its hook).
const OCEANIA_CLUB_CHAMP_VTABLE: usize = 0x96e018;
const FN_OCEANIA_CLUB_CHAMP_SET_UP_RULES: usize = 0x7979b0;

/// The Oceania Club Championship's edition: an even year before 2001 moves on to the next odd one; an odd year, or an
/// even one from 2001 on, stays (the remainder by 2 signed, as the original's `and 0x80000001` with its adjustment).
pub(crate) fn oceania_club_champ_edition(year: i16) -> i16 {
    let mut y = year;
    if (y as i32) % 2 != 0 {
        return y;
    }
    while y < 0x7d1 { // rx13_13: only before 2001
        y = y.wrapping_add(1);
        if (y as i32) % 2 != 0 {
            break;
        }
    }
    y
}

/// rule: the Oceania Club Championship is a club competition on the league base, played every two years in odd years
/// (an even year before 2001 moves on to the next odd one); discipline rule 0x23 and importance 0xf; from a saved game it
/// loads its state, otherwise it starts with two stages beyond the league, its statistics and its rules
///
/// League::League (`exe::new_league`); the vtable 0x96e018; `league::YEAR` = `year` (word); `league::COMPETITION` =
/// the record; `club_sides` 2; the upper and lower division ids −1; the edition (`oceania_club_champ_edition`, the
/// year word rewritten); `discipline_rule` 0x23 and `importance` 0xf. If the saved state loads
/// (`exe::league_load_from_temp_file(this, 1)` nonzero), this. Otherwise `stage_index` 0xff, `current_stage` −1,
/// `stage_count` 2, the stage vector (`exe::crt_malloc(8)`, unchecked), `active` 0; the statistics (operator new
/// `exe::crt_operator_new` of 0x5ce and `exe::new_comp_stats(new, this)`) in `comp_stats` (null: the box at line 0x51
/// and this); the rules (OceaniaClubChamp::set_up_rules, its return not read). Returns this. The original's SEH frame
/// only matters for an exception in the statistics constructor.
/// Original: `OceaniaClubChamp::OceaniaClubChamp` (0x796fd0, oceania_club_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_oceania_club_champ(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this, OCEANIA_CLUB_CHAMP_VTABLE);
    l.set_year(year as u16 as i16);
    write_usize(this + league::COMPETITION, record);
    l.set_club_sides(2);
    l.set_upper_division_id(-1);
    l.set_lower_division_id(usize::MAX);
    l.set_year(oceania_club_champ_edition(year as u16 as i16));
    l.set_discipline_rule(0x23); // rx13_13: the discipline rule
    l.set_importance(0xf);
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this;
    }
    covered!("rx13_13 oceania club championship new");
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(usize::MAX);
    l.set_stage_count(2); // rx13_13: two stages beyond the league
    l.set_stages(exe::crt_malloc(8));
    l.set_active(0);
    let p = exe::crt_operator_new(0x5ce);
    let s = if p != 0 { exe::new_comp_stats(p, l) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(OCEANIA_CLUB_CHAMP_CPP, 0x51);
        return this;
    }
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_OCEANIA_CLUB_CHAMP_SET_UP_RULES);
    rules(this);
    this
}

/// Comparer for `construct_oceania_club_champ`: only the original runs (it allocates and may load the saved state);
/// then the plan: the return, the vtable, the edition, the record, the discipline rule and, in a new career, the
/// current stage −1, the two stages and their vector, and the statistics.
pub(crate) unsafe extern "thiscall" fn compare_construct_oceania_club_champ(this: usize, year: u32, record: usize) -> usize {
    let loads = league_will_load_saved_state(record);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_OCEANIA_CLUB_CHAMP)(this, year, record);
    let l = League(this);
    let mut ok = r == this && read_usize(this) == OCEANIA_CLUB_CHAMP_VTABLE && l.competition().addr() == record && l.discipline_rule() == 0x23
        && built_year_ok(l.year() as u16, oceania_club_champ_edition(year as u16 as i16) as u16);
    if ok && !loads {
        ok = l.current_stage() as i32 == -1 && l.stage_count() as u32 == 2 && l.stages() != 0 && l.comp_stats() != 0;
    }
    SCOREBOARD.record(ok, || format!("construct_oceania_club_champ({:#x}, {}, {:#x}) returned {:#x}, vtable {:#x}, year {}, stages {} {:#x}, statistics {:#x}",
        this, year as u16, record, r, read_usize(this), l.year(), l.stage_count() as u32, l.stages(), l.comp_stats()));
    r
}
