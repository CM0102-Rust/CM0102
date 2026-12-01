use super::*;

/// Builds the United States ruling body (`ruling_body_class_construct` with `USA_RULING_BODY`). Returns this.
/// Original: `RbUsa::RbUsa` (0x7e40f0, rb_usa.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_usa_construct(this: usize, file: usize) -> usize {
    covered!("sx19_3 us body built");
    ruling_body_class_construct(this, file, &USA_RULING_BODY)
}

/// Applies a player's cards of one match under the US rules (`usa_card_verdict`): nothing without a booking or a red
/// card; the ban, when there is one, starts today and goes to the discipline with its news.
/// Original: `RbUsa::process_match_cards` (0x7e4140, rb_usa.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_usa_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| usa_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_usa_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_USA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &USA_RULING_BODY, "rb_usa_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_usa_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_USA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| usa_card_verdict(MatchRecordRow(row), e), "rb_usa_process_match_cards");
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

/// The disciplinary points of one booking under the US rules, by its offence code (signed): up to 3 one point, up to 6
/// two, above that four.
pub(crate) fn usa_booking_points(offence: i8) -> u16 {
    match offence {
        i8::MIN..=3 => 1,
        4..=6 => 2,
        _ => 4,
    }
}

/// The United States ruling body: vtable 0x96ef14, record slot 0, rule set 0x1e, ban scale 10, the United States in
/// North America, league rule 0x1e, no cup nor continental rule.
pub(crate) const USA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ef14, record_slot: 0, rule_set: 0x1e, scale: 0xa,
    nation: Some(KEY_NATION_UNITED_STATES), continent: Some(KEY_CONTINENT_NORTH_AMERICA), league_rule: 0x1e, cup_rule: 0xff, continental_rule: 0xff };

/// Whether the next booking bans under the US rules: the disciplinary points stand at exactly 20.
/// Original: `RbUsa::is_one_booking_from_ban` (0x7e4390, rb_usa.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_usa_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    (read_u16(entry + ruling_body_entry::DISCIPLINE_POINTS) == 0x14) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_usa_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_USA_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_usa_is_one_booking_from_ban(this, e, m, d, competition), "rb_usa_is_one_booking_from_ban")
}

/// Writes "United States" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xcc).
/// Original: `RbUsa::get_name` (0x7e42f0, rb_usa.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_usa_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0x9d9684), 0xa7a018, 0xcc)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_usa_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_USA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_usa_get_name(this, b, len, form), "rb_usa_get_name")
}
