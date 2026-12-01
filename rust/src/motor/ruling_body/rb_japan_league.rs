use super::*;

/// Builds the Japanese league ruling body (`ruling_body_class_construct` with `JAPAN_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbJapanLeague::RbJapanLeague` (0x7e0490, rb_japan_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_japan_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_10 japanese league body built");
    ruling_body_class_construct(this, file, &JAPAN_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the Japanese league rules (`japan_card_verdict`, every third booking).
/// Original: `RbJapanLeague::process_match_cards` (0x7e04e0, rb_japan_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_japan_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| japan_league_card_verdict(row, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_JAPAN_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &JAPAN_LEAGUE_RULING_BODY, "rb_japan_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_JAPAN_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| japan_league_card_verdict(row, e), "rb_japan_league_process_match_cards");
}

/// The Japanese league rules: every third booking, a red card with no offence code counts one match, under the league
/// rule set in the first slot.
pub(crate) unsafe fn japan_league_card_verdict(row: usize, e: usize) -> CardVerdict {
    japan_card_verdict(MatchRecordRow(row), e, 3, 1, [JAPAN_LEAGUE_RULING_BODY.rule_set, 0xff, 0xff, 0xff])
}

/// The Japanese league ruling body: vtable 0x96ecd4, record slot 0, rule set 0x13, ban scale 10, Japan in Asia, league
/// rule 0x13, cup rule 0x14, no continental rule.
pub(crate) const JAPAN_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ecd4, record_slot: 0, rule_set: 0x13, scale: 0xa,
    nation: Some(KEY_NATION_JAPAN), continent: Some(KEY_CONTINENT_ASIA), league_rule: 0x13, cup_rule: 0x14, continental_rule: 0xff };

/// Writes "Japanese league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbJapanLeague::get_name` (0x7e0690, rb_japan_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_japan_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79b18), 0xa79b28, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_japan_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_JAPAN_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_japan_league_get_name(this, b, len, form), "rb_japan_league_get_name")
}
