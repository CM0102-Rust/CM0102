use super::*;

/// Writes the Croatian nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbc).
/// Original: `RbCroatia::get_name` (0x7dca20, rb_croatia.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_croatia_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_CROATIA), 0xa796d8, 0xbc)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_croatia_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_CROATIA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_croatia_get_name(this, b, len, form), "rb_croatia_get_name")
}

/// Builds the Croatian ruling body (`ruling_body_class_construct` with `CROATIA_RULING_BODY`). Returns this.
/// Original: `RbCroatia::RbCroatia` (0x7dc700, rb_croatia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_croatia_construct(this: usize, file: usize) -> usize {
    covered!("sx18_20 croatian body built");
    ruling_body_class_construct(this, file, &CROATIA_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_croatia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_CROATIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &CROATIA_RULING_BODY, "rb_croatia_construct")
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

/// The Croatian ruling body: vtable 0x96ead4, record slot 0, rule set 0x21, ban scale 10, Croatia in Europe, league
/// rule 0x21, no cup rule, the European rule 1.
pub(crate) const CROATIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ead4, record_slot: 0, rule_set: 0x21, scale: 0xa,
    nation: Some(KEY_NATION_CROATIA), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x21, cup_rule: 0xff, continental_rule: 1 };
