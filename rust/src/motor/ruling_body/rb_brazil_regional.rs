use super::*;

/// Builds the Brazilian regional ruling body (`ruling_body_class_construct` with `BRAZIL_REGIONAL_RULING_BODY`).
/// Returns this.
/// Original: `RbBrazilRegional::RbBrazilRegional` (0x7dc3c0, rb_brazil_regional.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_brazil_regional_construct(this: usize, file: usize) -> usize {
    covered!("sx18_9 brazilian regional body built");
    ruling_body_class_construct(this, file, &BRAZIL_REGIONAL_RULING_BODY)
}

/// Applies a player's cards of one match under the Brazilian regional rules (`brazil_card_verdict`).
/// Original: `RbBrazilRegional::process_match_cards` (0x7dc410, rb_brazil_regional.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_brazil_regional_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| brazil_regional_card_verdict(this, row, fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_regional_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_BRAZIL_REGIONAL_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &BRAZIL_REGIONAL_RULING_BODY, "rb_brazil_regional_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_regional_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_BRAZIL_REGIONAL_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| brazil_regional_card_verdict(this, row, fixture, e), "rb_brazil_regional_process_match_cards");
}

/// The Brazilian regional rules (`brazil_card_verdict` under the regional rule set in the second slot).
pub(crate) unsafe fn brazil_regional_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    brazil_card_verdict(this, MatchRecordRow(row), fixture, e, [0xff, BRAZIL_REGIONAL_RULING_BODY.rule_set, 0xff, 0xff])
}

/// The Brazilian regional ruling body: vtable 0x96eab4, record slot 1, rule set 7, ban scale 5, Brazil in South
/// America, league rule 6, cup rule 7, the South American rule 2.
pub(crate) const BRAZIL_REGIONAL_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eab4, record_slot: 1, rule_set: 7, scale: 5,
    nation: Some(KEY_NATION_BRAZIL), continent: Some(KEY_CONTINENT_SOUTH_AMERICA), league_rule: 6, cup_rule: 7, continental_rule: 2 };

/// Writes "Brazilian regional" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbe).
/// Original: `RbBrazilRegional::get_name` (0x7dc660, rb_brazil_regional.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_brazil_regional_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79680), 0xa79694, 0xbe)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_regional_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_BRAZIL_REGIONAL_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_brazil_regional_get_name(this, b, len, form), "rb_brazil_regional_get_name")
}
