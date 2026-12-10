use super::*;

/// Builds the Asian ruling body (`ruling_body_class_construct` with `ASIA_RULING_BODY`); with data older than version
/// 0x3e044 the discipline passes it no file. Returns this.
/// Original: `RbAsia::RbAsia` (0x7db360, rb_asia.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_asia_construct(this: usize, file: usize) -> usize {
    covered!("sx18_2 asian ruling body built");
    ruling_body_class_construct(this, file, &ASIA_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_asia_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_ASIA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &ASIA_RULING_BODY, "rb_asia_construct")
}

/// Builds a ruling body of the class: the RulingBody base with the file (`construct_ruling_body`), then the class
/// fields (`ruling_body_class_fields`). Returns this.
pub(crate) unsafe fn ruling_body_class_construct(this: usize, file: usize, class: &RulingBodyClass) -> usize {
    construct_ruling_body(this, file);
    ruling_body_class_fields(this, class)
}

/// Comparer of the ruling body constructors: they are built once per game, so only the original runs and the fields
/// it leaves are checked against the class (the copy's constants).
pub(crate) unsafe fn compare_ruling_body_class_built(r: usize, this: usize, class: &RulingBodyClass, name: &str) -> usize {
    let ok = r == this && read_u32(this) == class.vtable
        && read_u8(this + ruling_body::RECORD_SLOT) == class.record_slot
        && read_u8(this + ruling_body::RULE_SET_INDEX) == class.rule_set
        && read_u8(this + ruling_body::BAN_SCALE) == class.scale
        && read_u32(this + ruling_body::NATION_ID) == ruling_body_key(class.nation)
        && read_u32(this + ruling_body::CONTINENT_ID) == ruling_body_key(class.continent)
        && read_u8(this + ruling_body::LEAGUE_RULE_SET) == class.league_rule && read_u8(this + ruling_body::CUP_RULE_SET) == class.cup_rule
        && read_u8(this + ruling_body::CONTINENTAL_RULE_SET) == class.continental_rule && read_u8(this + 0x22) == 0;
    SCOREBOARD.record(ok, || format!("{}({:#x}): vtable {:#x} slot {} rule {} scale {} nation {} continent {} rules {:x} {:x} {:x}",
        name, this, read_u32(this), read_u8(this + ruling_body::RECORD_SLOT), read_u8(this + ruling_body::RULE_SET_INDEX),
        read_u8(this + ruling_body::BAN_SCALE), read_i32(this + ruling_body::NATION_ID), read_i32(this + ruling_body::CONTINENT_ID),
        read_u8(this + ruling_body::LEAGUE_RULE_SET), read_u8(this + ruling_body::CUP_RULE_SET), read_u8(this + ruling_body::CONTINENTAL_RULE_SET)));
    r
}

/// The value of an optional key (−1 without one).
pub(crate) unsafe fn ruling_body_key(key: Option<usize>) -> u32 {
    key.map_or(u32::MAX, |k| read_u32(k))
}

/// The Asian ruling body: vtable 0x96ea14, record slot 2, rule set 0x29, ban scale 10, no nation, Asia, no league or
/// cup rule, itself as the continental rule.
pub(crate) const ASIA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea14, record_slot: 2, rule_set: 0x29, scale: 0xa,
    nation: None, continent: Some(KEY_CONTINENT_ASIA), league_rule: 0xff, cup_rule: 0xff, continental_rule: 0x29 };

/// Writes the name of region 2 (Asia), in form 4 into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0x9f).
/// Original: `RbAsia::get_name` (0x7db510, rb_asia.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_asia_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Region(2, 4), 0xa79518, 0x9f)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_asia_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_ASIA_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_asia_get_name(this, b, len, form), "rb_asia_get_name")
}

/// Applies a player's cards of one match under the Asian rules (`asia_card_verdict`).
/// Original: `RbAsia::process_match_cards` (0x7db3b0, rb_asia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_asia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| asia_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_asia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_ASIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| asia_card_verdict(MatchRecordRow(row), e), "rb_asia_process_match_cards");
}

/// The Asian card rules (`plain_card_verdict`): one match for a red card and one for every second booking (counted one
/// per match), under the Asian rule set in the confederation slot (rules ff ff 29 ff).
pub(crate) unsafe fn asia_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    covered!("sx18_23 asian cards");
    plain_card_verdict(row, entry, false, 2, [0xff, 0xff, ASIA_RULING_BODY.rule_set, 0xff]) // sx18_23: every second Asian booking
}
