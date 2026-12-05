use super::*;

/// Writes the Northern Irish nationality adjective into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xc3).
/// Original: `RbNorthernIreland::get_name` (0x7e0d60, rb_northern_ireland.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Nationality(KEY_NATION_NORTHERN_IRELAND), 0xa79ba0, 0xc3)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_NORTHERN_IRELAND_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_northern_ireland_get_name(this, b, len, form), "rb_northern_ireland_get_name")
}

/// Whether one more booking takes the player over a Northern Irish points threshold (`northern_ireland_one_booking`):
/// within 4 points under 20, 32, 42 or 51, writing the ban of 1, 2, 4 or 6 matches; the days output gets 0xff.
/// Original: `RbNorthernIreland::is_one_booking_from_ban` (0x7e0e20, rb_northern_ireland.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_is_one_booking_from_ban(_this: usize, e: usize, matches: usize, days: usize, _competition: u32) -> u32 {
    northern_ireland_one_booking(e, matches, days)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_is_one_booking_from_ban(this: usize, e: usize, matches: usize, days: usize, competition: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) -> u32>(IDX_RB_NORTHERN_IRELAND_IS_ONE_BOOKING_FROM_BAN);
    compare_one_booking(matches, days, || o(this, e, matches, days, competition), |m, d| rb_northern_ireland_is_one_booking_from_ban(this, e, m, d, competition), "rb_northern_ireland_is_one_booking_from_ban")
}

/// The Northern Irish answer: within 4 points under 20, 32, 42 or 51, the ban of 1, 2, 4 or 6 matches (into `matches`
/// when given); `days` gets no days (0xff) in any case.
pub(crate) unsafe fn northern_ireland_one_booking(e: usize, matches: usize, days: usize) -> u32 {
    if days != 0 {
        write_u8(days, 0xff);
    }
    let points = read_u16(e + ruling_body_entry::DISCIPLINE_POINTS);
    for (low, ban) in [(0x10u16, 1u8), (0x1c, 2), (0x26, 4), (0x2f, 6)] { // sx18_26: the Northern Irish points bands
        if points >= low && points < low + 4 {
            if matches != 0 {
                write_u8(matches, ban);
            }
            return 1;
        }
    }
    0
}

/// Builds the Northern Irish ruling body (`ruling_body_class_construct` with `NORTHERN_IRELAND_RULING_BODY`). Returns
/// this.
/// Original: `RbNorthernIreland::RbNorthernIreland` (0x7e0af0, rb_northern_ireland.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_construct(this: usize, file: usize) -> usize {
    covered!("sx18_16 northern irish body built");
    ruling_body_class_construct(this, file, &NORTHERN_IRELAND_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_NORTHERN_IRELAND_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &NORTHERN_IRELAND_RULING_BODY, "rb_northern_ireland_construct")
}

/// Applies a player's cards of one match under the Northern Irish points rules (`northern_ireland_card_verdict`).
/// Original: `RbNorthernIreland::process_match_cards` (0x7e0b40, rb_northern_ireland.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| northern_ireland_card_verdict(MatchRecordRow(row), e));
}

/// The Northern Irish new season: clears the points of every entry (`ruling_body_entry::DISCIPLINE_POINTS` of the
/// `ruling_body::ENTRY_COUNT` 14-byte entries), free or not; nothing else (no ban released, no entry freed).
/// Original: `RbNorthernIreland::start_new_season` (0x7e0ec0, rb_northern_ireland.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_start_new_season(this: usize) {
    covered!("sx18_17 northern irish new season");
    let e = read_usize(this + ruling_body::ENTRIES);
    let mut i = 0i32;
    while i < read_i32(this + ruling_body::ENTRY_COUNT) {
        write_u16(e + i as usize * 0xe + ruling_body_entry::DISCIPLINE_POINTS, 0);
        i += 1;
    }
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_NORTHERN_IRELAND_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| northern_ireland_card_verdict(MatchRecordRow(row), e), "rb_northern_ireland_process_match_cards");
}

/// Comparer for `rb_northern_ireland_start_new_season`: the copy clears a copy of the entries first, then the original
/// runs on the table; the two must match byte for byte.
pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_start_new_season(this: usize) {
    let n = read_i32(this + ruling_body::ENTRY_COUNT).max(0) as usize;
    let e = read_usize(this + ruling_body::ENTRIES);
    let mut copy = vec![0u8; n * 0xe];
    if n != 0 {
        core::ptr::copy_nonoverlapping(e as *const u8, copy.as_mut_ptr(), n * 0xe);
    }
    let mut local = [0u8; 0x23];
    core::ptr::copy_nonoverlapping(this as *const u8, local.as_mut_ptr(), 0x23);
    write_usize(local.as_mut_ptr() as usize + ruling_body::ENTRIES, copy.as_mut_ptr() as usize);
    rb_northern_ireland_start_new_season(local.as_mut_ptr() as usize);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RB_NORTHERN_IRELAND_START_NEW_SEASON)(this);
    let same = n == 0 || core::slice::from_raw_parts(e as *const u8, n * 0xe) == &copy[..];
    SCOREBOARD.record(same, || format!("rb_northern_ireland_start_new_season: {} entries differ after the reset", n));
}

/// The Northern Irish points rules' verdict. A red card (exactly one) adds 12 points when it came from a second booking
/// (one booking in the match) and bans for one match (reason 2, amount 1). Each of the match's bookings adds 4 points.
/// The first threshold of 51, 42, 32 and 20 points that the new total reaches and the points before the match were
/// under bans for six, four, two or one more match (reason 0, the threshold as amount); reaching 51 also clears the
/// points. The ban starts on the first day from today whose weekday is 0, under the Northern Irish rule set alone.
pub(crate) unsafe fn northern_ireland_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let points = |e: usize| read_u16(e + ruling_body_entry::DISCIPLINE_POINTS);
    let before = points(entry);
    let (mut matches, mut reason, mut amount) = (0u8, 0xffu8, before as i16);
    if row.red_card() == 1 {
        covered!("sx18_17 northern irish red card");
        if row.yellow_cards() == 1 {
            write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, before.wrapping_add(0xc));
        }
        matches = 1;
        reason = 2;
        amount = 1;
    }
    for _ in 0..row.yellow_cards() {
        write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, points(entry).wrapping_add(4)); // sx18_17: 4 points a booking
    }
    let total = points(entry);
    for (threshold, more) in [(0x33u16, 6u8), (0x2a, 4), (0x20, 2), (0x14, 1)] {
        if total >= threshold && (before as i16) < threshold as i16 {
            covered!("sx18_17 northern irish points ban");
            matches += more;
            reason = 0;
            amount = threshold as i16;
            if threshold == 0x33 {
                write_u16(entry + ruling_body_entry::DISCIPLINE_POINTS, 0);
            }
            break;
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules: [NORTHERN_IRELAND_RULING_BODY.rule_set, 0xff, 0xff, 0xff],
        start: date_moved_to_weekday(ban_start_today(), 0) });
    CardVerdict { pending: Vec::new(), ban }
}

/// The Northern Irish ruling body: vtable 0x96ed14, record slot 0, rule set 0x24, ban scale 5, Northern Ireland in
/// Europe, league rule 0x24, no cup rule, the European rule 1.
pub(crate) const NORTHERN_IRELAND_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed14, record_slot: 0, rule_set: 0x24, scale: 5,
    nation: Some(KEY_NATION_NORTHERN_IRELAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x24, cup_rule: 0xff, continental_rule: 1 };
