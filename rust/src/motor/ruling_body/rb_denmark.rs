use super::*;

/// Builds the Danish ruling body (`ruling_body_class_construct` with `DENMARK_RULING_BODY`). Returns this.
/// Original: `RbDenmark::RbDenmark` (0x7dcae0, rb_denmark.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_denmark_construct(this: usize, file: usize) -> usize {
    covered!("sx18_15 danish body built");
    ruling_body_class_construct(this, file, &DENMARK_RULING_BODY)
}

/// Applies a player's cards of one match under the Danish points rules (`denmark_card_verdict`).
/// Original: `RbDenmark::process_match_cards` (0x7dcb30, rb_denmark.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_denmark_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| denmark_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_denmark_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_DENMARK_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &DENMARK_RULING_BODY, "rb_denmark_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_denmark_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_DENMARK_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| denmark_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_denmark_process_match_cards");
}

/// The Danish points rules' verdict. A red card (exactly one) queues a points ban (`pending_points_ban`) from the 24th
/// of this month (of the next when today is past it) and adds 9 points for a second booking's red (two bookings in the
/// match), 24 otherwise. Each of the match's bookings adds 3 points for an offence code up to 3, 4 up to 6, 6 above
/// (the first booking's offence, then the second's). With 15 points or more, each threshold (15, 30, then every 14:
/// 44, 58, ...) up to the new total that the points before the match were under bans for one match (reason 0, the new
/// total as amount). The ban starts today, under the Danish rule set alone.
pub(crate) unsafe fn denmark_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [DENMARK_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let mut pending = Vec::new();
    let points = |e: usize| read_u16(e + ruling_body_entry::DISCIPLINE_POINTS);
    let add = |n: u16| write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, points(entry).wrapping_add(n));
    let before = points(entry);
    if row.red_card() == 1 {
        covered!("sx18_15 danish red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || day_of_this_or_next_month(0x18)));
        add(if row.yellow_cards() == 2 { 9 } else { 0x18 });
    }
    for k in 0..row.yellow_cards() {
        let offence = if k == 0 { row.first_card_offence() } else { row.second_card_offence() };
        add(match offence {
            i8::MIN..=3 => 3,
            4..=6 => 4,
            _ => 6,
        });
    }
    let total = points(entry);
    let (mut matches, mut amount) = (0u8, before as i16);
    if total >= 0xf {
        let mut threshold = 0xfi32;
        loop {
            if (before as i32) < threshold {
                matches += 1;
                amount = total as i16;
            }
            threshold = if threshold == 0xf { 0x1e } else { threshold + 0xe }; // sx18_15: the Danish points thresholds
            if threshold > total as i32 {
                break;
            }
        }
    }
    if matches != 0 {
        covered!("sx18_15 danish points ban");
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason: 0, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// The Danish ruling body: vtable 0x96eaf4, record slot 0, rule set 8, ban scale 1, Denmark in Europe, league rule 8,
/// no cup rule, the European rule 1.
pub(crate) const DENMARK_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eaf4, record_slot: 0, rule_set: 8, scale: 1,
    nation: Some(KEY_NATION_DENMARK), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 8, cup_rule: 0xff, continental_rule: 1 };

/// Writes the Danish nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xf1).
/// Original: `RbDenmark::get_name` (0x7dce70, rb_denmark.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_denmark_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_DENMARK), 0xa79714, 0xf1)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_denmark_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_DENMARK_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_denmark_get_name(this, b, len, form), "rb_denmark_get_name")
}

/// Whether one more booking bans the player under the body's rules (when 3 more points reach a threshold (15, 30, then every 14) the points are still under): the outputs, when given, get one match and
/// no days (`one_booking_outputs`).
/// Original: `RbDenmark::is_one_booking_from_ban` (0x7dcf30, rb_denmark.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_denmark_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    one_booking_outputs(matches, days);
    (denmark_points_threshold_ahead(read_u16(e + ruling_body_entry::DISCIPLINE_POINTS) as i32)) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_rb_denmark_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_DENMARK_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_denmark_is_one_booking_from_ban(this, e, m, d, competition), "rb_denmark_is_one_booking_from_ban")
}

/// Whether three more Danish points reach a threshold (15, 30, then every 14) that `points` is still under.
pub(crate) fn denmark_points_threshold_ahead(points: i32) -> bool {
    let next = points + 3;
    let mut threshold = 0xf;
    while threshold <= next {
        if points < threshold {
            return true;
        }
        threshold = if threshold == 0xf { 0x1e } else { threshold + 0xe };
    }
    false
}
