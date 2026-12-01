use super::*;

/// Builds the Spanish cup ruling body (`ruling_body_class_construct` with `SPAIN_CUP_RULING_BODY`). Returns this.
/// Original: `RbSpainCup::RbSpainCup` (0x7e2c30, rb_spain_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_spain_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx19_2 spanish cup body built");
    ruling_body_class_construct(this, file, &SPAIN_CUP_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SPAIN_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SPAIN_CUP_RULING_BODY, "rb_spain_cup_construct")
}

/// Applies a player's cards of one match under the Spanish cup rules (`spain_cup_card_verdict`).
/// Original: `RbSpainCup::process_match_cards` (0x7e2c80, rb_spain_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_spain_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| spain_cup_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SPAIN_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| spain_cup_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_spain_cup_process_match_cards");
}

/// The Spanish cup card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans
/// for one match; every second booking (one per match) bans for one more (amount 2); under the cup rule set.
pub(crate) unsafe fn spain_cup_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_3 spanish cup cards");
    stepped_card_verdict(this, row, fixture, entry, &SPAIN_CUP_RULING_BODY, 2) // sx19_3: every second Spanish cup booking
}

/// The Spanish cup ruling body: vtable 0x96ee54, record slot 1, rule set 0x1b, ban scale 10, Spain in Europe, league
/// rule 0x1a, cup rule 0x1b, the European rule 1.
pub(crate) const SPAIN_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ee54, record_slot: 1, rule_set: 0x1b, scale: 0xa,
    nation: Some(KEY_NATION_SPAIN), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x1a, cup_rule: 0x1b, continental_rule: 1 };

/// Writes "Spanish cup" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xb7).
/// Original: `RbSpainCup::get_name` (0x7e2ee0, rb_spain_cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_spain_cup_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79e50), 0xa79e5c, 0xb7)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_spain_cup_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_SPAIN_CUP_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_spain_cup_get_name(this, b, len, form), "rb_spain_cup_get_name")
}
