use super::*;

/// Writes "Finnish league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb4).
/// Original: `RbFinlandLeague::get_name` (0x7ddc20, rb_finland_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_finland_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79810), 0xa79820, 0xb4)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_FINLAND_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_finland_league_get_name(this, b, len, form), "rb_finland_league_get_name")
}

/// Builds the Finnish league ruling body (`ruling_body_class_construct` with `FINLAND_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbFinlandLeague::RbFinlandLeague` (0x7dd990, rb_finland_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_finland_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_18 finnish league body built");
    ruling_body_class_construct(this, file, &FINLAND_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the Finnish league rules (`finland_card_verdict`).
/// Original: `RbFinlandLeague::process_match_cards` (0x7dd9e0, rb_finland_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_finland_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| finland_league_card_verdict(this, row, fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_FINLAND_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &FINLAND_LEAGUE_RULING_BODY, "rb_finland_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_FINLAND_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| finland_league_card_verdict(this, row, fixture, e), "rb_finland_league_process_match_cards");
}

/// The Finnish league rules, under the league rule set in the first slot.
pub(crate) unsafe fn finland_league_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    finland_card_verdict(this, MatchRecordRow(row), fixture, e, [FINLAND_LEAGUE_RULING_BODY.rule_set, 0xff, 0xff, 0xff])
}

/// The Finnish league ruling body: vtable 0x96eb74, record slot 0, rule set 0xa, ban scale 7, Finland in Europe, league
/// rule 0xa, cup rule 0xb, the European rule 1.
pub(crate) const FINLAND_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eb74, record_slot: 0, rule_set: 0xa, scale: 7,
    nation: Some(KEY_NATION_FINLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xa, cup_rule: 0xb, continental_rule: 1 };
