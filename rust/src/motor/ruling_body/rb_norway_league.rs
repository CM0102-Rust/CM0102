use super::*;

/// Whether the next booking bans under the Norwegian league rules: the count is 2 or above 3 (one match, no days: `one_booking_outputs`).
/// Original: `RbNorwayLeague::is_one_booking_from_ban` (0x7e1390, rb_norway_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_is_one_booking_from_ban(_this: usize, entry: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    let n = entry_bookings(entry);
    (n == 2 || n > 3) as u32 // sx19_14: the Norwegian warning
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_NORWAY_LEAGUE_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_norway_league_is_one_booking_from_ban(this, e, m, d, competition), "rb_norway_league_is_one_booking_from_ban")
}

/// Writes "Norwegian league" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xa7).
/// Original: `RbNorwayLeague::get_name` (0x7e12f0, rb_norway_league.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79c30), 0xa79c44, 0xa7) // sx19_15: the Norwegian name
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_NORWAY_LEAGUE_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_norway_league_get_name(this, b, len, form), "rb_norway_league_get_name")
}

/// The entry's booking count (`ruling_body_entry::YELLOW_CARDS`).
pub(crate) unsafe fn entry_bookings(entry: usize) -> u8 {
    read_u8(entry + ruling_body_entry::YELLOW_CARDS)
}

/// Builds the Norwegian league ruling body (`ruling_body_class_construct` with `NORWAY_LEAGUE_RULING_BODY`). Returns
/// this.
/// Original: `RbNorwayLeague::RbNorwayLeague` (0x7e1150, rb_norway_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_5 norwegian league body built");
    ruling_body_class_construct(this, file, &NORWAY_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the Norwegian league rules (`norway_league_card_verdict`): nothing
/// without a booking or a red card; the ban, when there is one, goes to the discipline with its news.
/// Original: `RbNorwayLeague::process_match_cards` (0x7e11a0, rb_norway_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| norway_league_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_NORWAY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &NORWAY_LEAGUE_RULING_BODY, "rb_norway_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_NORWAY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| norway_league_card_verdict(MatchRecordRow(row), e), "rb_norway_league_process_match_cards");
}

/// The Norwegian league card rules' verdict: always a one-match ban, from today, under the league rule set. Exactly one
/// red card bans (reason 2, amount 1) and the match's bookings are then not counted. Otherwise a booking adds one to
/// the entry's count (one per match): the third bans with amount 3, the fifth with amount 2 and each one after with
/// amount 1 (reason 1); the fourth does not ban.
pub(crate) unsafe fn norway_league_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let none = CardVerdict { pending: Vec::new(), ban: None };
    let (reason, amount) = if row.red_card() == 1 {
        covered!("sx19_5 norwegian red card");
        (2, 1)
    } else {
        if row.yellow_cards() == 0 {
            return none;
        }
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        match count {
            3 => (1, 3), // sx19_5: the third Norwegian booking
            0..=4 => return none,
            5 => (1, 2),
            _ => (1, 1),
        }
    };
    covered!("sx19_5 norwegian ban");
    let ban = ImmediateBan { matches: 1, reason, amount, rules: own_rules(&NORWAY_LEAGUE_RULING_BODY), start: ban_start_today() };
    CardVerdict { pending: Vec::new(), ban: Some(ban) }
}

/// The Norwegian league ruling body: vtable 0x96ed54, record slot 0, rule set 0x15, ban scale 10, Norway in Europe,
/// league rule 0x15, cup rule 0x16, the European rule 1.
pub(crate) const NORWAY_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed54, record_slot: 0, rule_set: 0x15, scale: 0xa,
    nation: Some(KEY_NATION_NORWAY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x15, cup_rule: 0x16, continental_rule: 1 };
