use super::*;

/// Builds the German league ruling body (`ruling_body_class_construct` with `GERMANY_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbGermanyLeague::RbGermanyLeague` (0x7de620, rb_germany_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_germany_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_14 german league body built");
    ruling_body_class_construct(this, file, &GERMANY_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the German league rules (`germany_card_verdict`).
/// Original: `RbGermanyLeague::process_match_cards` (0x7de670, rb_germany_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_germany_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| germany_league_card_verdict(this, row, fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_GERMANY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &GERMANY_LEAGUE_RULING_BODY, "rb_germany_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_GERMANY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| germany_league_card_verdict(this, row, fixture, e), "rb_germany_league_process_match_cards");
}

/// The German league rules: the pending ban under the league rule set; the ban under the league rule set, and the cup's
/// too for a straight red card.
pub(crate) unsafe fn germany_league_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    let (league, cup) = (GERMANY_LEAGUE_RULING_BODY.rule_set, GERMANY_CUP_RULING_BODY.rule_set);
    germany_card_verdict(this, MatchRecordRow(row), fixture, e, [league, 0xff, 0xff, 0xff],
        |straight| [league, if straight { cup } else { 0xff }, 0xff, 0xff])
}

/// Writes "German league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xba).
/// Original: `RbGermanyLeague::get_name` (0x7de8c0, rb_germany_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_germany_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa798e4), 0xa798f4, 0xba)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_GERMANY_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_germany_league_get_name(this, b, len, form), "rb_germany_league_get_name")
}
