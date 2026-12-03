use super::*;

/// Whether the next booking bans under the Turkish rules (league and cup): the count plus one is a multiple of four.
/// Original: `RbTurkeyLeague::is_one_booking_from_ban` (0x7e40b0, rb_turkey_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    ((entry_bookings(entry) as u32 + 1) % 4 == 0) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_TURKEY_LEAGUE_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_turkey_league_is_one_booking_from_ban(this, e, m, d, competition), "rb_turkey_league_is_one_booking_from_ban")
}

/// Writes "Turkish league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbTurkeyLeague::get_name` (0x7e4010, rb_turkey_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79fc8), 0xa79fd8, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_TURKEY_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_turkey_league_get_name(this, b, len, form), "rb_turkey_league_get_name")
}

/// Builds the Turkish league ruling body (`ruling_body_class_construct` with `TURKEY_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbTurkeyLeague::RbTurkeyLeague` (0x7e3d60, rb_turkey_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_9 turkish league body built");
    ruling_body_class_construct(this, file, &TURKEY_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the Turkish league rules (`turkey_league_card_verdict`).
/// Original: `RbTurkeyLeague::process_match_cards` (0x7e3db0, rb_turkey_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_turkey_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| turkey_league_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_TURKEY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &TURKEY_LEAGUE_RULING_BODY, "rb_turkey_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_turkey_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_TURKEY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| turkey_league_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_turkey_league_process_match_cards");
}

/// The Turkish league card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and
/// bans for one match; every fourth booking (one per match) bans for one more (amount 4); under the league rule set.
pub(crate) unsafe fn turkey_league_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_9 turkish league cards");
    stepped_card_verdict(this, row, fixture, entry, &TURKEY_LEAGUE_RULING_BODY, 4) // sx19_9: every fourth Turkish league booking
}

/// The Turkish league ruling body: vtable 0x96eef4, record slot 0, rule set 0x25, ban scale 7, Turkey in Europe, league
/// rule 0x25, cup rule 0x26, the European rule 1.
pub(crate) const TURKEY_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eef4, record_slot: 0, rule_set: 0x25, scale: 7,
    nation: Some(KEY_NATION_TURKEY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x25, cup_rule: 0x26, continental_rule: 1 };
