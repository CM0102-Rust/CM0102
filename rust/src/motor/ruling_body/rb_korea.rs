use super::*;

/// Writes the South Korean nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbb).
/// Original: `RbKorea::get_name` (0x7e09e0, rb_korea.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_korea_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_SOUTH_KOREA), 0xa79b68, 0xbb)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_korea_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_KOREA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_korea_get_name(this, b, len, form), "rb_korea_get_name")
}

/// Whether one more booking bans the player under the body's rules (at 2, 5, 8... bookings (every three, which is not the Korean rule: a defect of the original)): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbKorea::is_one_booking_from_ban` (0x7e0aa0, rb_korea.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_korea_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let y = read_u8(e + ruling_body_entry::YELLOW_CARDS) as i32;
    (y + 1 >= 3 && (y - 2) % 3 == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_korea_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_KOREA_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_korea_is_one_booking_from_ban(this, e, m, d, competition), "rb_korea_is_one_booking_from_ban")
}

/// Builds the South Korean ruling body (`ruling_body_class_construct` with `KOREA_RULING_BODY`); with data older than
/// version 0x3e047 the discipline passes it no file. Returns this.
/// Original: `RbKorea::RbKorea` (0x7e0730, rb_korea.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_korea_construct(this: usize, file: usize) -> usize {
    covered!("sx18_22 korean body built");
    ruling_body_class_construct(this, file, &KOREA_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_korea_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_KOREA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &KOREA_RULING_BODY, "rb_korea_construct")
}

/// Applies a player's cards of one match under the South Korean rules (`korea_card_verdict`).
/// Original: `RbKorea::process_match_cards` (0x7e0780, rb_korea.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_korea_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| korea_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_korea_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_KOREA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| korea_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_korea_process_match_cards");
}

/// The South Korean card rules' verdict. A red card (exactly one) queues a points ban (`pending_points_ban`) from
/// tomorrow and bans for one match (reason 2, amount 1). The match's bookings add to the entry's count; the 3rd and
/// every odd count after (5, 7, ...) ban for one more match (reason 1, amount 3 at the third, 2 after). The ban starts
/// today, under the Korean rule set alone.
pub(crate) unsafe fn korea_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [KOREA_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_23 korean red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || ban_start_in(1)));
        matches = 1;
        reason = 2;
        amount = 1;
    }
    let bookings = row.yellow_cards();
    if bookings != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(bookings);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count >= 3 && (count - 3) % 2 == 0 { // sx18_23: the third and every second Korean booking after
            covered!("sx18_23 korean booking ban");
            reason = 1;
            matches += 1;
            amount = if count == 3 { 3 } else { 2 };
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// The South Korean ruling body: vtable 0x96ecf4, record slot 0, rule set 0x2a, ban scale 8, South Korea in Asia,
/// league rule 0x2a, no cup rule, the Asian rule 0x29.
pub(crate) const KOREA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ecf4, record_slot: 0, rule_set: 0x2a, scale: 8,
    nation: Some(KEY_NATION_SOUTH_KOREA), continent: Some(KEY_CONTINENT_ASIA), league_rule: 0x2a, cup_rule: 0xff, continental_rule: 0x29 };
