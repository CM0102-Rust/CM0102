use super::*;

/// Whether the next booking completes the Russian cycle of four: the count is 3 (one-match warning; the cycle itself
/// never bans, see `russia_card_verdict`).
/// Original: `RbRussia::is_one_booking_from_ban` (0x7e2170, rb_russia.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_russia_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    (entry_bookings(entry) == 3) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_RUSSIA_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_russia_is_one_booking_from_ban(this, e, m, d, competition), "rb_russia_is_one_booking_from_ban")
}

/// Writes the Russian nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbRussia::get_name` (0x7e20b0, rb_russia.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_russia_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_RUSSIA), 0xa79d34, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_RUSSIA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_russia_get_name(this, b, len, form), "rb_russia_get_name")
}

/// Builds the Russian ruling body (`ruling_body_class_construct` with `RUSSIA_RULING_BODY`). Returns this.
/// Original: `RbRussia::RbRussia` (0x7e1e00, rb_russia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_russia_construct(this: usize, file: usize) -> usize {
    covered!("sx19_8 russian body built");
    ruling_body_class_construct(this, file, &RUSSIA_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_RUSSIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &RUSSIA_RULING_BODY, "rb_russia_construct")
}

/// Applies a player's cards of one match under the Russian rules (`russia_card_verdict`): nothing without a booking or
/// a red card.
/// Original: `RbRussia::process_match_cards` (0x7e1e50, rb_russia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_russia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| russia_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_russia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_RUSSIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| russia_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_russia_process_match_cards");
}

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

/// The Russian ruling body: vtable 0x96edd4, record slot 0, rule set 0x27, ban scale 8, Russia in Europe, league rule
/// 0x27, no cup rule, the European rule 1.
pub(crate) const RUSSIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96edd4, record_slot: 0, rule_set: 0x27, scale: 8,
    nation: Some(KEY_NATION_RUSSIA), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x27, cup_rule: 0xff, continental_rule: 1 };
