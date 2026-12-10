use super::*;

/// Writes the Irish nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xe3).
/// Original: `RbIreland::get_name` (0x7df850, rb_ireland.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_ireland_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_REPUBLIC_OF_IRELAND), 0xa799f8, 0xe3)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_IRELAND_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_ireland_get_name(this, b, len, form), "rb_ireland_get_name")
}

/// Whether one more booking bans the player under the body's rules (at 4, 7, 10 or every 3 from 13 bookings): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbIreland::is_one_booking_from_ban` (0x7df910, rb_ireland.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_ireland_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let y = read_u8(e + ruling_body_entry::YELLOW_CARDS);
    (matches!(y, 4 | 7 | 0xa) || (y >= 0xd && (y - 0xd) % 3 == 0)) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_IRELAND_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_ireland_is_one_booking_from_ban(this, e, m, d, competition), "rb_ireland_is_one_booking_from_ban")
}

/// Builds the Irish ruling body (`ruling_body_class_construct` with `IRELAND_RULING_BODY`). Returns this.
/// Original: `RbIreland::RbIreland` (0x7df480, rb_ireland.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_ireland_construct(this: usize, file: usize) -> usize {
    covered!("sx18_16 irish body built");
    ruling_body_class_construct(this, file, &IRELAND_RULING_BODY)
}

/// Applies a player's cards of one match under the Irish rules (`ireland_card_verdict`), for every player of the match.
/// Original: `RbIreland::process_match_cards` (0x7df4d0, rb_ireland.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_ireland_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_entry_card_rules(this, row, fixture, |e| ireland_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_IRELAND_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &IRELAND_RULING_BODY, "rb_ireland_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_IRELAND_PROCESS_MATCH_CARDS);
    compare_entry_card_rules(this, row, || o(this, row, fixture), |e| ireland_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_ireland_process_match_cards");
}

/// The Irish card rules' verdict, on every player of a match (the entry is found first, cards or not).
///
/// The entry's byte +0xa keeps a five-match card history in its bits 0..4: each match moves bits 1..4 to 0..3 and sets
/// bit 4 when the player had a booking or a red card (bits 5..7 stay). A match without cards after five clean ones takes
/// a booking off the count. Each of the match's bookings adds one to the count: the 5th and the 8th ban for one more
/// match, the 11th for two and every third from the 14th (14, 17, ...) for three (reason 1, the count as amount). A
/// red card (exactly one) queues a points ban (`pending_points_ban`) from the first weekday 3 after today and bans for
/// one more match (reason 2, amount 1). The ban starts in 14 days, under the Irish rule set alone.
pub(crate) unsafe fn ireland_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let cards = row_has_cards(row);
    let history = read_u8(entry + ruling_body_entry::RULE_HISTORY); // the five-match card history
    let history = (history & 0xe0) | ((history >> 1) & 0xf) | ((cards as u8) << 4);
    write_u8(entry + ruling_body_entry::RULE_HISTORY, history);
    if !cards && history & 0x1f == 0 && read_u8(entry + ruling_body_entry::YELLOW_CARDS) != 0 {
        covered!("sx18_16 irish clean record");
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, read_u8(entry + ruling_body_entry::YELLOW_CARDS) - 1);
    }
    let rules = [IRELAND_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    for _ in 0..row.yellow_cards() {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        let more = match count {
            5 | 8 => 1, // sx18_16: the 5th and 8th Irish bookings
            11 => 2,
            c if c >= 0xe && (c - 0xe) % 3 == 0 => 3,
            _ => 0,
        };
        if more != 0 {
            covered!("sx18_16 irish booking ban");
            matches += more;
            reason = 1;
            amount = count as i8 as i16;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_16 irish red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || first_weekday_after_today(3)));
        matches += 1;
        reason = 2;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_in(14) });
    CardVerdict { pending, ban }
}

/// The Irish ruling body: vtable 0x96ec54, record slot 0, rule set 0x10, ban scale 10, the Republic of Ireland in
/// Europe, league rule 0x10, no cup rule, the European rule 1.
pub(crate) const IRELAND_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ec54, record_slot: 0, rule_set: 0x10, scale: 0xa,
    nation: Some(KEY_NATION_REPUBLIC_OF_IRELAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x10, cup_rule: 0xff, continental_rule: 1 };
