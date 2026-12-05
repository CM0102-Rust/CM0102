use super::*;

/// Whether the next booking is a fifth (Wales and the Spanish league): the count plus one is a multiple of five.
/// Original: `RbWales::is_one_booking_from_ban` (0x7e4710, rb_wales.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_wales_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    ((entry_bookings(entry) as u32 + 1) % 5 == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_wales_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_WALES_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_wales_is_one_booking_from_ban(this, e, m, d, competition), "rb_wales_is_one_booking_from_ban")
}

/// Writes the Welsh nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb9).
/// Original: `RbWales::get_name` (0x7e4650, rb_wales.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_wales_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_WALES), 0xa7a050, 0xb9) // sx19_16: the Welsh name
}

pub(crate) unsafe extern "thiscall" fn compare_rb_wales_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_WALES_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_wales_get_name(this, b, len, form), "rb_wales_get_name")
}

/// Builds the Welsh ruling body (`ruling_body_class_construct` with `WALES_RULING_BODY`). Returns this.
/// Original: `RbWales::RbWales` (0x7e43c0, rb_wales.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_wales_construct(this: usize, file: usize) -> usize {
    covered!("sx19_13 welsh body built");
    ruling_body_class_construct(this, file, &WALES_RULING_BODY)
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

/// The Welsh card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans for one
/// match; every fifth booking (one per match) bans for one more (amount 5); under the Welsh rule set.
pub(crate) unsafe fn wales_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_13 welsh cards");
    stepped_card_verdict(this, row, fixture, entry, &WALES_RULING_BODY, 5) // sx19_13: every fifth Welsh booking
}

/// The Welsh ruling body: vtable 0x96ef34, record slot 0, rule set 0x28, ban scale 8, Wales in Europe, league rule
/// 0x28, no cup rule, the European rule 1.
pub(crate) const WALES_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ef34, record_slot: 0, rule_set: 0x28, scale: 8,
    nation: Some(KEY_NATION_WALES), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x28, cup_rule: 0xff, continental_rule: 1 };
