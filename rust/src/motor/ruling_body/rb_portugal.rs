use super::*;

/// Whether the next booking bans under the Portuguese rules: the count plus one is a multiple of the step, 3 in the
/// competition whose record is the Portuguese Second Division B and 5 in the others (one match, no days: `one_booking_outputs`).
/// Original: `RbPortugal::is_one_booking_from_ban` (0x7e1db0, rb_portugal.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_portugal_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let step = if competition != 0 && read_u32(competition as usize) == read_u32(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B) { 3 } else { 5 }; // sx19_14: the Portuguese steps
    ((entry_bookings(entry) as u32 + 1) % step == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_PORTUGAL_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_portugal_is_one_booking_from_ban(this, e, m, d, competition), "rb_portugal_is_one_booking_from_ban")
}

/// Writes the Portuguese nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbc).
/// Original: `RbPortugal::get_name` (0x7e1cf0, rb_portugal.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_portugal_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_PORTUGAL), 0xa79cf8, 0xbc) // sx19_15: the Portuguese name
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_PORTUGAL_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_portugal_get_name(this, b, len, form), "rb_portugal_get_name")
}

/// Builds the Portuguese ruling body (`ruling_body_class_construct` with `PORTUGAL_RULING_BODY`). Returns this.
/// Original: `RbPortugal::RbPortugal` (0x7e1a60, rb_portugal.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_portugal_construct(this: usize, file: usize) -> usize {
    covered!("sx19_5 portuguese body built");
    ruling_body_class_construct(this, file, &PORTUGAL_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_PORTUGAL_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &PORTUGAL_RULING_BODY, "rb_portugal_construct")
}

/// Applies a player's cards of one match under the Portuguese rules (`portugal_card_verdict`).
/// Original: `RbPortugal::process_match_cards` (0x7e1ab0, rb_portugal.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_portugal_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| portugal_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_PORTUGAL_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| portugal_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_portugal_process_match_cards");
}

/// The Portuguese card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans
/// for one match; every fifth booking (one per match) bans for one more (amount 5); under the Portuguese rule set.
pub(crate) unsafe fn portugal_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_6 portuguese cards");
    stepped_card_verdict(this, row, fixture, entry, &PORTUGAL_RULING_BODY, 5) // sx19_6: every fifth Portuguese booking
}

/// The Portuguese ruling body: vtable 0x96edb4, record slot 0, rule set 0x17, ban scale 8, Portugal in Europe, league
/// rule 0x17, no cup rule, the European rule 1.
pub(crate) const PORTUGAL_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96edb4, record_slot: 0, rule_set: 0x17, scale: 8,
    nation: Some(KEY_NATION_PORTUGAL), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x17, cup_rule: 0xff, continental_rule: 1 };
