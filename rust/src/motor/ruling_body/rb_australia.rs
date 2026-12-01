use super::*;

/// Builds the Australian ruling body (`ruling_body_class_construct` with `AUSTRALIA_RULING_BODY`). Returns this.
/// Original: `RbAustralia::RbAustralia` (0x7db5b0, rb_australia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_australia_construct(this: usize, file: usize) -> usize {
    covered!("sx18_11 australian body built");
    ruling_body_class_construct(this, file, &AUSTRALIA_RULING_BODY)
}

/// Applies a player's cards of one match under the Australian rules (`australia_card_verdict`).
/// Original: `RbAustralia::process_match_cards` (0x7db600, rb_australia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_australia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| australia_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_australia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_AUSTRALIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &AUSTRALIA_RULING_BODY, "rb_australia_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_australia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_AUSTRALIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| australia_card_verdict(MatchRecordRow(row), e), "rb_australia_process_match_cards");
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

/// The Australian ruling body: vtable 0x96ea34, record slot 0, rule set 0x22, ban scale 10, Australia in Oceania,
/// league rule 0x22, no cup rule, the Oceanian rule 0x23.
pub(crate) const AUSTRALIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea34, record_slot: 0, rule_set: 0x22, scale: 0xa,
    nation: Some(KEY_NATION_AUSTRALIA), continent: Some(KEY_CONTINENT_OCEANIA), league_rule: 0x22, cup_rule: 0xff, continental_rule: 0x23 };

/// Writes the Australian nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xad).
/// Original: `RbAustralia::get_name` (0x7db7e0, rb_australia.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_australia_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_AUSTRALIA), 0xa79550, 0xad)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_australia_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_AUSTRALIA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_australia_get_name(this, b, len, form), "rb_australia_get_name")
}

/// Whether one more booking bans the player under the body's rules (at 4 bookings or an even count from 6): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbAustralia::is_one_booking_from_ban` (0x7db8a0, rb_australia.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_australia_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let y = read_u8(e + ruling_body_entry::YELLOW_CARDS);
    (y == 4 || (y >= 6 && (y - 6) % 2 == 0)) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_australia_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_AUSTRALIA_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_australia_is_one_booking_from_ban(this, e, m, d, competition), "rb_australia_is_one_booking_from_ban")
}

/// The two outputs of the "one booking from a ban" question, when given: the ban's matches (1) and no days (0xff).
pub(crate) unsafe fn one_booking_outputs(matches: usize, days: usize) {
    if matches != 0 {
        write_u8(matches, 1);
    }
    if days != 0 {
        write_u8(days, 0xff);
    }
}

/// Comparer of the "one booking from a ban" questions: the copy answers into local outputs first, then the original
/// into the caller's; the answers and the outputs that were given must match.
pub(crate) unsafe fn compare_one_booking(matches: usize, days: usize, original: impl FnOnce() -> u32, copy: impl FnOnce(usize, usize) -> u32, name: &str) -> u32 {
    let (mut m, mut d) = (0u8, 0u8);
    if matches != 0 {
        m = read_u8(matches);
    }
    if days != 0 {
        d = read_u8(days);
    }
    let n = copy(if matches != 0 { &mut m as *mut u8 as usize } else { 0 }, if days != 0 { &mut d as *mut u8 as usize } else { 0 });
    let r = original();
    let ok = r == n && (matches == 0 || read_u8(matches) == m) && (days == 0 || read_u8(days) == d);
    SCOREBOARD.record(ok, || format!("{}: original {} copy {}, matches {:?} {}, days {:?} {}", name, r, n,
        (matches != 0).then(|| read_u8(matches)), m, (days != 0).then(|| read_u8(days)), d));
    r
}
