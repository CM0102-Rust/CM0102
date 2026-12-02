// ---------- sx18_22: the Argentine ruling body (constructor and card rules) and the South Korean body's constructor (ruling_body/rb_argentina.cpp, rb_korea.cpp) ----------

/// The Argentine ruling body: vtable 0x96e9f4, record slot 0, rule set 3, ban scale 10, Argentina in South America,
/// league rule 3, no cup rule, the South American rule 2.
pub(crate) const ARGENTINA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96e9f4, record_slot: 0, rule_set: 3, scale: 0xa,
    nation: Some(KEY_NATION_ARGENTINA), continent: Some(KEY_CONTINENT_SOUTH_AMERICA), league_rule: 3, cup_rule: 0xff, continental_rule: 2 };

/// The South Korean ruling body: vtable 0x96ecf4, record slot 0, rule set 0x2a, ban scale 8, South Korea in Asia,
/// league rule 0x2a, no cup rule, the Asian rule 0x29.
pub(crate) const KOREA_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ecf4, record_slot: 0, rule_set: 0x2a, scale: 8,
    nation: Some(KEY_NATION_SOUTH_KOREA), continent: Some(KEY_CONTINENT_ASIA), league_rule: 0x2a, cup_rule: 0xff, continental_rule: 0x29 };

/// Builds the Argentine ruling body (`ruling_body_class_construct` with `ARGENTINA_RULING_BODY`). Returns this.
/// Original: `RbArgentina::RbArgentina` (0x7db100, rb_argentina.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_argentina_construct(this: usize, file: usize) -> usize {
    covered!("sx18_22 argentine body built");
    ruling_body_class_construct(this, file, &ARGENTINA_RULING_BODY)
}

/// The Argentine card rules (`plain_card_verdict`): one match for a red card and one when the entry's count, which
/// grows by all the match's bookings, reaches a multiple of five (amount 5), under the Argentine rule set alone.
pub(crate) unsafe fn argentina_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    covered!("sx18_22 argentine cards");
    plain_card_verdict(row, entry, true, 5, [ARGENTINA_RULING_BODY.rule_set, 0xff, 0xff, 0xff]) // sx18_22: every fifth Argentine booking
}

/// Applies a player's cards of one match under the Argentine rules (`argentina_card_verdict`).
/// Original: `RbArgentina::process_match_cards` (0x7db150, rb_argentina.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_argentina_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| argentina_card_verdict(MatchRecordRow(row), e));
}

/// Builds the South Korean ruling body (`ruling_body_class_construct` with `KOREA_RULING_BODY`); with data older than
/// version 0x3e047 the discipline passes it no file. Returns this.
/// Original: `RbKorea::RbKorea` (0x7e0730, rb_korea.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_korea_construct(this: usize, file: usize) -> usize {
    covered!("sx18_22 korean body built");
    ruling_body_class_construct(this, file, &KOREA_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_argentina_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_ARGENTINA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &ARGENTINA_RULING_BODY, "rb_argentina_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_argentina_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_ARGENTINA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| argentina_card_verdict(MatchRecordRow(row), e), "rb_argentina_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_korea_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_KOREA_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &KOREA_RULING_BODY, "rb_korea_construct")
}

// ---------- sx18_23: the South Korean and the Asian card rules (ruling_body/rb_korea.cpp, rb_asia.cpp) ----------

/// The South Korean card rules' verdict. A red card (exactly one) queues a points ban (`pending_points_ban`) from
/// tomorrow and bans for one match (reason 2, amount 1). The match's bookings add to the entry's count; the 3rd and
/// every odd count after (5, 7, ...) ban for one more match (reason 1, amount 3 at the third, 2 after). The ban starts
/// today, under the Korean rule set alone.
pub(crate) unsafe fn korea_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    let rules = [KOREA_RULING_BODY.rule_set, 0xff, 0xff, 0xff];
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx18_23 korean red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || ban_start_in(1)));
        matches = 1;
        reason = 2;
        amount = 1;
    }
    let bookings = row.yellow_cards();
    if bookings != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(bookings);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count >= 3 && (count - 3) % 2 == 0 { // sx18_23: the third and every second Korean booking after
            covered!("sx18_23 korean booking ban");
            reason = 1;
            matches += 1;
            amount = if count == 3 { 3 } else { 2 };
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the South Korean rules (`korea_card_verdict`).
/// Original: `RbKorea::process_match_cards` (0x7e0780, rb_korea.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_korea_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| korea_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// The Asian card rules (`plain_card_verdict`): one match for a red card and one for every second booking (counted one
/// per match), under the Asian rule set in the confederation slot (rules ff ff 29 ff).
pub(crate) unsafe fn asia_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    covered!("sx18_23 asian cards");
    plain_card_verdict(row, entry, false, 2, [0xff, 0xff, ASIA_RULING_BODY.rule_set, 0xff]) // sx18_23: every second Asian booking
}

/// Applies a player's cards of one match under the Asian rules (`asia_card_verdict`).
/// Original: `RbAsia::process_match_cards` (0x7db3b0, rb_asia.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_asia_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| asia_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_korea_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_KOREA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| korea_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_korea_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_asia_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_ASIA_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| asia_card_verdict(MatchRecordRow(row), e), "rb_asia_process_match_cards");
}

// ---------- cx01_8: the orders of the relegation average rows (comp.cpp, used by the Argentine leagues) ----------

/// The relegation average row (0x13 bytes): the club +0, the points average +4 (float) and, from +0xa, the season
/// columns 3 bytes apart, each beginning with its points word.
const AVERAGE_ROW_POINTS_AVERAGE: usize = 0x4;
const AVERAGE_ROW_SEASON_POINTS: usize = 0xa;
/// The season column the by-season order compares (a signed byte the Argentine second division sets to 2).
const AVERAGE_SORT_SEASON: usize = 0xadae04;

/// qsort order of two relegation average rows: the higher points average first; an unordered pair (NaN) or a lower
/// average after; equal averages by the club pointer, ascending (the difference of the pointers).
/// Original: `comp_compare_average_rows` (0x48f410, comp.cpp, cdecl).
pub(crate) unsafe extern "C" fn comp_compare_average_rows(a: *const usize, b: *const usize) -> i32 {
    let (a, b) = (a as usize, b as usize);
    let (x, y) = (read_f32(a + AVERAGE_ROW_POINTS_AVERAGE), read_f32(b + AVERAGE_ROW_POINTS_AVERAGE));
    if x > y {
        return -1;
    }
    if !(x >= y) {
        return 1;
    }
    covered!("cx01_8 averages equal");
    read_u32(a).wrapping_sub(read_u32(b)) as i32
}

/// qsort order of two relegation average rows by the points of one season column (`AVERAGE_SORT_SEASON`, 0..3; any
/// other answers 0): more points first, equal points by the club pointer, ascending.
/// Defect of the original: column 3 reads the word at +0x13, past the 0x13-byte row (the next row's first bytes).
/// Original: `comp_compare_average_rows_by_season` (0x48f450, comp.cpp, cdecl).
pub(crate) unsafe extern "C" fn comp_compare_average_rows_by_season(a: *const usize, b: *const usize) -> i32 {
    let (a, b) = (a as usize, b as usize);
    let season = read_i8(AVERAGE_SORT_SEASON);
    if !(0..=3).contains(&season) {
        return 0;
    }
    let column = AVERAGE_ROW_SEASON_POINTS + 3 * season as usize;
    let (x, y) = (read_i16(a + column), read_i16(b + column));
    if x > y {
        return -1;
    }
    if x < y {
        return 1;
    }
    covered!("cx01_8 season points equal");
    read_u32(a).wrapping_sub(read_u32(b)) as i32
}

compare_order!(compare_comp_compare_average_rows, comp_compare_average_rows, IDX_COMP_COMPARE_AVERAGE_ROWS);
compare_order!(compare_comp_compare_average_rows_by_season, comp_compare_average_rows_by_season, IDX_COMP_COMPARE_AVERAGE_ROWS_BY_SEASON);

// ---------- sbD_8: the Argentine Second Division staff records and fate news (arg_second.cpp) ----------

/// What `arg_second_update_staff_records_for_status` writes on the table rows and returns (the records apart): up to
/// three rows with their new status.
struct ArgSecondStatusPlan {
    rows: [(usize, u8); 3],
    n: usize,
    result: i32,
}

/// The plan of the Argentine Second Division status update (no side effects; League::find_club_row
/// `exe::league_find_club_row`(league, club, 0) only looks):
/// - stages below 3 (signed): League::update_staff_records_for_status does it all; 0 returned;
/// - stage 3, the promotion zones: status 1 the club's row (if any) gets 0, −1 returned; any other status −1;
/// - stages 4 and 5, the promotion play-offs: a club with rows in the Premier Division (the object of
///   [`KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`]) and both its stages gets 3 on the three with status 2, otherwise
///   0xfe, and the Premier Division's id is returned; any other club, on its row here (if any): status 2 → 0xfe,
///   otherwise 0; the Second Division's id returned;
/// - stages above 5: 0.
unsafe fn arg_second_status_plan(this: League, club: usize, status: u8, stage: i8) -> ArgSecondStatusPlan {
    let mut p = ArgSecondStatusPlan { rows: [(0, 0); 3], n: 0, result: 0 };
    match stage {
        s if s < 3 => {}
        3 => {
            if status == 1 {
                if let Some(row) = (0..this.club_count().max(0) as usize).map(|r| this.table() + r * 0x3b).find(|&row| read_usize(row) == club) {
                    p.rows[0] = (row, 0);
                    p.n = 1;
                }
            }
            p.result = -1;
        }
        4 | 5 => {
            let premier = League(comp_object_of_key(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION));
            let rows = [
                exe::league_find_club_row(premier, club, 0usize),
                exe::league_find_club_row(read_usize(premier.stages()), club, 0usize),
                exe::league_find_club_row(read_usize(premier.stages() + 4), club, 0usize),
            ];
            if rows.iter().all(|&r| r != 0) {
                let s = if status == 2 { 3 } else { 0xfe };
                p.rows = [(rows[0], s), (rows[1], s), (rows[2], s)];
                p.n = 3;
                p.result = read_i32(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION);
            } else {
                let row = exe::league_find_club_row(this, club, 0usize);
                if row != 0 {
                    p.rows[0] = (row, if status == 2 { 0xfe } else { 0 });
                    p.n = 1;
                }
                p.result = read_i32(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION);
            }
        }
        _ => {}
    }
    p
}

/// Updates the staff records by a club's outcome in the Argentine Second Division (`arg_second_status_plan` for the
/// rows and the value returned). Stages below 3: League::update_staff_records_for_status
/// (`exe::league_update_staff_records_for_status`(club, status, stage, a4, 0, 0)), 0. Stage 3: status 1 the promotion
/// record (weight 0x32), status 2 the qualified record (0x45b, 0x82, 0x28), on the Staff_Records object
/// (`G_STAFF_RECORDS`, with this competition). Stages 4 and 5: a Premier Division club with status 2 the relegation
/// record (with its own division); any other club, not with status 2 and with a row here, the promotion record
/// (weight 0x28).
/// Original: `ArgSecond::update_staff_records_for_status` (0x408cd0, arg_second.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn arg_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, _a5: u32, _a6: u32) -> i32 {
    let l = League(this);
    let s = stage as u8 as i8;
    if s < 3 {
        exe::league_update_staff_records_for_status(this, club, status, stage, a4, 0usize, 0);
        return 0;
    }
    let p = arg_second_status_plan(l, club, status as u8, s);
    for &(row, st) in &p.rows[..p.n] {
        LeagueTableRow(row).set_status(st);
    }
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match (s, status as u8) {
        (3, 1) => {
            covered!("sbD_8 argentine second division promotion zone record");
            exe::staff_records_add_promotion_record(records, club, comp, 0x32);
        }
        (3, 2) => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0x45b, 0x82, 0x28),
        (4 | 5, st) => {
            covered!("sbD_8 argentine second division play-off record");
            if p.result == read_i32(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) && p.n == 3 {
                if st == 2 {
                    exe::staff_records_add_relegation_record(records, club, read_usize(club + club::DIVISION));
                }
            } else if p.n == 1 && st != 2 {
                exe::staff_records_add_promotion_record(records, club, comp, 0x28);
            }
        }
        _ => {}
    }
    p.result
}

/// Sets the Text to the shared buffer [`PRAISE_TEXT_BUFFER`] and links the club's short name (0x7d5) and the
/// competition's (0x7d0, the record `comp`).
pub(crate) unsafe fn set_club_and_competition_links(club_id: u32, comp: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// A fate line naming the club and a competition: `format` with the club's short-name gender twice, the
/// competition's short-name gender twice, the club's and the competition's short names (the record `comp`), into
/// [`PRAISE_TEXT_BUFFER`], with the links of both (`set_club_and_competition_links`).
pub(crate) unsafe fn club_and_competition_line(club_id: u32, comp: usize, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let (cg, kg) = (club.short_gender_name() as i8 as i32, read_i8(comp + competition::SHORT_GENDER_NAME) as i32);
    story_lang!(PRAISE_TEXT_BUFFER, format, cg, cg, kg, kg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    set_club_and_competition_links(club_id, comp, text);
}

/// A club's one-line fate text that still links the competition: `format` with the club's short-name gender twice and
/// its short name, into [`PRAISE_TEXT_BUFFER`], with the links of the club and of the competition `comp`.
unsafe fn club_line_with_competition_link(club_id: u32, comp: usize, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let g = club.short_gender_name() as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    set_club_and_competition_links(club_id, comp, text);
}

/// Rule: the news of a club's fate in the Argentine Second Division: in the zones (stages below 3) "{club} qualify for
/// Second Promotion" (outcome 6) or relegated (outcome 3, by the average when a7 is 1); in the promotion zones (stage 3)
/// promoted to the Premier Division (outcome 1) or "{club} qualify for Third Promotion" (2); in the play-offs (above
/// 3) avoiding relegation / relegated for a Premier Division club (a7 its id), promoted / missing out otherwise; with
/// `body` the full lines, the cup texts and the main stage through the competitions' common text.
///
/// `ArgSecond::build_fate_news_text(club, outcome, stage, a4, fixture, a6, a7, a8, body, text)`:
/// - stage byte 0xff: Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, stage −1);
/// - stages below 3 (signed): outcome 6, with `body` 0x987880 (`club_and_competition_line`), without it 0x98783c;
///   outcome 3, with `body` 0x987420 (a7 = 1) or 0x9877b8, without it "{club} relegated" (0x987784); any other outcome
///   the Text set to the shared buffer as it is (defect of the original: the last text written there); always the
///   links of the club and of this competition;
/// - stage 3: outcome 1, with `body` 0x987704 naming the Premier Division (its record), without it "{club} win
///   promotion" (0x9876cc), links of the club and of the Premier Division; outcome 2, with `body` 0x98760c, without it
///   0x9875c8, links of the club and of this competition; any other outcome the common text with stage 3;
/// - stages above 3: with `body` the common text (the same arguments); without it, a7 the Premier Division's id:
///   outcome 1 "{club} avoid relegation" (0x987594), otherwise "{club} relegated" (0x987564); any other a7: outcome 1
///   "{club} win promotion" (0x9876cc), otherwise "{club} miss out on promotion" (0x987528); the club's link only.
/// Original: `ArgSecond::build_fate_news_text` (0x408ec0, arg_second.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn arg_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let own = League(this).competition().addr();
    let s = stage as u8 as i8;
    let o = outcome as u8;
    if s == -1 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, -1, a4, fixture, a6, a7, a8, body, text);
    }
    if s < 3 {
        covered!("sbD_8 argentine second division zone text");
        match (o, body != 0) {
            (6, true) => club_and_competition_line(club_id, own, 0x987880, text),
            (6, false) => club_line_with_competition_link(club_id, own, 0x98783c, text), // "{club} qualify for Second Promotion"
            (3, true) => club_and_competition_line(club_id, own, if a7 == 1 { 0x987420 } else { 0x9877b8 }, text),
            (3, false) => club_line_with_competition_link(club_id, own, 0x987784, text), // "{club} relegated"
            _ => set_club_and_competition_links(club_id, own, text),
        }
        return;
    }
    if s == 3 {
        let premier = read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION).wrapping_mul(0x6b));
        covered!("sbD_8 argentine second division promotion zone text");
        match (o, body != 0) {
            (1, true) => club_and_competition_line(club_id, premier, 0x987704, text),
            (1, false) => club_line_with_competition_link(club_id, premier, 0x9876cc, text), // "{club} win promotion"
            (2, true) => club_and_competition_line(club_id, own, 0x98760c, text),
            (2, false) => club_line_with_competition_link(club_id, own, 0x9875c8, text), // "{club} qualify for Third Promotion"
            _ => exe::comp_build_fate_news_text(this, club_id, outcome, 3, a4, fixture, a6, a7, a8, body, text),
        }
        return;
    }
    if body != 0 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, a7, a8, body, text);
    }
    covered!("sbD_8 argentine second division play-off text");
    let format = match (a7 == read_u32(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION), o == 1) {
        (true, true) => 0x987594,   // "{club} avoid relegation"
        (true, false) => 0x987564,  // "{club} relegated"
        (false, true) => 0x9876cc,  // "{club} win promotion"
        (false, false) => 0x987528, // "{club} miss out on promotion"
    };
    club_fate_line(club_id, format, text);
}

/// Comparer for `arg_second_update_staff_records_for_status`: only the original (it adds the records); the copy's
/// plan, made before, must give the same return and the same row statuses.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> i32 {
    let p = arg_second_status_plan(League(this), club, status as u8, stage as u8 as i8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> i32>(IDX_ARG_SECOND_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    let rows_ok = p.rows[..p.n].iter().all(|&(row, s)| LeagueTableRow(row).status() == s);
    let expected = if (stage as u8 as i8) < 3 { 0 } else { p.result };
    SCOREBOARD.record(r == expected && rows_ok, || format!("arg_second_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} rows {:x?}", this, club, status as u8, stage as u8, r, expected, &p.rows[..p.n]));
    r
}

/// Comparer for `arg_second_build_fate_news_text`: the league's own texts side by side (`compare_text_writer`); the
/// common text only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_arg_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ARG_SECOND_BUILD_FATE_NEWS_TEXT);
    let s = stage as u8 as i8;
    let own_text = match s {
        -1 => false,
        s if s < 3 => true,
        3 => matches!(outcome as u8, 1 | 2),
        _ => body == 0,
    };
    if text == 0 || !own_text {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text),
        |t| arg_second_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, t),
        || format!("arg_second_build_fate_news_text(club {}, outcome {}, stage {}, body {})", club_id, outcome as u8, s, body));
}

// ---------- sbF_4: the Korean League Cup schedule and staff records (kor_league_cup.cpp) ----------

/// The Korean League Cup groups: ten matchdays from 25 March to 28 April (twice a week: weekday 6 or 5 with code 1,
/// weekday 2 with code 2).
pub(crate) const KOREAN_LEAGUE_CUP_GROUP_ROUNDS: [ItaCupGroupRound; 10] = [(0x19, 2, 6, 1), (0x1c, 2, 2, 2), (0x1f, 2, 5, 1), (4, 3, 2, 2), (7, 3, 5, 1),
    (0xb, 3, 2, 2), (0xe, 3, 5, 1), (0x12, 3, 2, 2), (0x15, 3, 5, 1), (0x1c, 3, 5, 1)]; // sbF4: the Korean League Cup group matchdays

/// The Korean League Cup knockout: the semi-finals drawn on 29 April and played on 5 May (4 clubs, 2 single-match
/// ties, tie rules 0x283), the final drawn on 6 May and played over two legs 4 days apart from 9 May (two-leg tie
/// rules 0x83); category 6, no prize per round (−1).
pub(crate) const KOREAN_LEAGUE_CUP_KNOCKOUT_ROUNDS: [EngCcCupCupRound; 2] = [
    cql10r((0x1d, 3, 0, 6), (5, 4, 0, 5, 1, 0), 0x82, (0, 0x283, 0), 6, (4, 2, 4, 0), (0, 1, 0), (0, 0xffff_ffff, 0)), // sbF4: the Korean League Cup semi-finals
    cql10r((6, 4, 0, 6), (9, 4, 0, 2, 2, 0), 0x96, (0, 0, 0x83), 6, (2, 1, 0, 0), (0, 2, 4), (0, 0xffff_ffff, 0)),
];

/// Rule: the Korean League Cup's two groups of five (the cup's own group A and stage 0, group B) play ten matchdays
/// from 25 March to 28 April, each group a league stage (is_league = 1, label 0x420 + stage); the knockout (stage 1):
/// single-match semi-finals on 5 May and a two-legged final from 9 May.
///
/// `create_schedule` with the knockout at stage 1, the label 0x420, `KOREAN_LEAGUE_CUP_GROUP_ROUNDS`,
/// `KOREAN_LEAGUE_CUP_KNOCKOUT_ROUNDS` and the boxes at lines 0xbf and 0xfa of kor_league_cup.cpp (checked by
/// emulation of the original for every stage −128..127 in an odd and an even year: the same calls and the same 16
/// fields per round as ItaCup::create_schedule). Above stage 1: 0.
/// Original: `KorLeagueCup::create_schedule` (0x66c240, kor_league_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_schedule(League(this), stage, rounds, extra, league, 1, 0x420, &KOREAN_LEAGUE_CUP_GROUP_ROUNDS, &KOREAN_LEAGUE_CUP_KNOCKOUT_ROUNDS, KOR_LEAGUE_CUP_FILE, 0xbf, 0xfa,
        "sbF_4 korean league cup groups", "sbF_4 korean league cup knockout rounds")
}

/// Comparer for `kor_league_cup_create_schedule` (side by side: `ita_cup_compare_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_KOR_LEAGUE_CUP_CREATE_SCHEDULE);
    ita_cup_compare_schedule("kor_league_cup_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| kor_league_cup_create_schedule(this, stage, r, e, l), 1)
}

/// The staff records of a cup played as a league with groups and a knockout (`update_staff_records_for_status(club,
/// outcome, stage, _, fixture, final)`, the virtual +0x44); returns 0. The body of the Italian, Greek, Dutch and Korean
/// cups (`italian_cup_staff_records` with the round count of the weight as a parameter; the Korean one checked
/// instruction by instruction against GreCup's: only the knockout stage, the group qualification round and the round
/// count change).
///
/// Stage (signed byte) below `limit`, the groups: outcome 6, the qualification (`european_cup_add_qualified_record`:
/// stage 0, round `group_round`, weight 0x28); 0xfe, the failure (`european_cup_add_failed_to_qualify_record`: 0x41c,
/// 0x28). Stage `limit`, the knockout, weight = `scale_by_round`(0x32, 0x64, the fixture's `round_number()`,
/// `rounds`): 0xff, the elimination (`european_cup_add_knocked_out_record`: the fixture's `round_prefix()` and
/// `round_name()`); 0, the qualification with `round_prefix()` and the code of the next round in the knockout stage's
/// round table ([`cup::STAGES`][`limit`]; the high 16 bits the original pushes are the stage pointer's); 1, the
/// winner (Staff_Records 0x86a800); 2, the runner-up (0x86b0b0). Anything else: nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn group_cup_staff_records(this: usize, club: usize, outcome: u32, stage: u32, game: usize, final_: u32, limit: i8, group_round: u32, rounds: u32, label: &'static str) -> u32 {
    let game = Fixture(game);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < limit {
        if d == 6 {
            covered!(label);
            european_cup_add_qualified_record(club, comp, 0, group_round, 0x28);
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x28);
        }
    } else if f == limit {
        match d {
            0xff => {
                let weight = scale_by_round(0x32, 0x64, game.round_number(), rounds);
                european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
            }
            0 => {
                let weight = scale_by_round(0x32, 0x64, game.round_number(), rounds);
                let knockout = read_usize(read_usize(this + cup::STAGES) + limit as usize * 4);
                let r = game.round_number() as isize;
                let name = read_u16(read_usize(knockout + cup::ROUND_TABLE).wrapping_add((r * cup_round::SIZE as isize) as usize) + cup_round::ROUND_CODE + cup_round::SIZE) as u32;
                european_cup_add_qualified_record(club, comp, game.round_prefix() as u16 as u32, (knockout as u32 & 0xffff_0000) | name, weight);
            }
            1 => cup_record_final_result(0x86a800, club, game, final_),
            2 => cup_record_final_result(0x86b0b0, club, game, final_),
            _ => {}
        }
    }
    0
}

/// Rule: in the Korean League Cup a manager whose club goes through its group gets a qualification record (round 0x82,
/// the semi-finals) and one whose club goes out a failure record; in the knockout (stage 1), an elimination or a
/// qualification weighted by the round (of two), the cup win or the runner-up place.
///
/// `group_cup_staff_records` with the knockout at stage 1, the group qualification round 0x82 and two rounds.
/// Original: `KorLeagueCup::update_staff_records_for_status` (0x66d090, kor_league_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    group_cup_staff_records(this, club, outcome, stage, game, final_, 1, 0x82, 2, "sbF_4 korean league cup group qualified")
}

/// Comparer for `kor_league_cup_update_staff_records_for_status`: only the original (it writes the staff histories);
/// returns 0.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_KOR_LEAGUE_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("kor_league_cup_update_staff_records_for_status({:#x}) returned {}", this, r));
    r
}

// ---------- sbF_5: the Korean League Cup group B and knockout stages (kor_league_cup.cpp) ----------

/// The Korean League Cup group B: five clubs, the local tie-break 2, 2 as the 4th argument and 0x82 as the 18th of
/// League_Stage::League_Stage, the boxes at lines 0x245 and 0x25b of kor_league_cup.cpp.
pub(crate) const KOREAN_LEAGUE_CUP_GROUP_B: CupGroupStage = CupGroupStage { clubs: 5, tiebreak: 2, arg4: 2, arg18: 0x82, file: KOR_LEAGUE_CUP_FILE, rows: (0x245, 0x25b) };

/// Rule: the Korean League Cup group B is a league stage of the five odd seeds (list places 1, 3, 5, 7 and 9), which
/// leave the list, played over the cup's group schedule; the group draw news follows.
///
/// `build_cup_group_stage` for stage 0 with `KOREAN_LEAGUE_CUP_GROUP_B`, club k from list place 1 + 2k, zeroed (checked
/// instruction by instruction against WelPrmCup::create_group_stage: the stage is always 0, the argument is not read;
/// five clubs with stride 2 and the 18th argument 0x82).
/// Original: `KorLeagueCup::create_group_b_stage` (0x66cb60, kor_league_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_group_b_stage(this: usize, _g: u32) -> u32 {
    let this = League(this);
    build_cup_group_stage(this, 0, &KOREAN_LEAGUE_CUP_GROUP_B, |k| {
        let e = cup_pool_entry(this, 1 + 2 * k); // sbF5: the odd seeds
        let c = read_usize(e);
        write_usize(e, 0);
        c
    }, "sbF_5 korean league cup group b")
}

/// Comparer for `kor_league_cup_create_group_b_stage`: the plan (the odd seeds), then only the original (it builds a
/// stage with its fixtures and sends the news); returns 1, the stage in slot 0 with five clubs and the cup's year, the
/// current stage 0, the stage table holding the planned clubs (in any order: the constructor sorts it) and their list
/// places zeroed.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_group_b_stage(this: usize, g: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_KOR_LEAGUE_CUP_CREATE_GROUP_B_STAGE);
    let t = League(this);
    let list = read_usize(this + ita_cup_fields::ENTRANT_CLUBS);
    let mut plan: Vec<usize> = (0..5).map(|k| read_usize(list + 4 * (1 + 2 * k))).collect();
    let r = o(this, g);
    let f = League(read_usize(t.stages()));
    let mut ok = r == 1 && !f.is_null() && t.current_stage() == 0 && f.club_count() == 5 && f.year() == t.year() && (0..5).all(|k| read_usize(list + 4 * (1 + 2 * k)) == 0);
    if ok && f.table() != 0 {
        let mut found: Vec<usize> = (0..5).map(|k| read_usize(f.table() + k * league_table_row::SIZE)).collect();
        found.sort_unstable();
        plan.sort_unstable();
        ok = found == plan;
    }
    SCOREBOARD.record(ok, || format!("kor_league_cup_create_group_b_stage({:#x}, {}) returned {}, stage {:#x}, plan {:x?}", this, g, r, f.addr(), plan));
    r
}

/// Rule: the Korean League Cup semi-finals pair each group winner with the other group's runner-up: group A's winner
/// against group B's runner-up and group A's runner-up against group B's winner; the first draw is made at once.
///
/// The club vector (`exe::crt_malloc` of 0x10; out of memory, the box at line 0x279 and nothing more): slot 0 the first
/// row of the cup's own table (group A), slot 1 the second row of the group B stage's table (stage slot 0, read
/// directly), slot 2 group A's second row, slot 3 group B's first row; then `create_knockout_stage` (4 clubs, stage 1,
/// no seeds, the box at line 0x290): the round table of stage 1, the Cup_Stage into stage slot 1, the vector and the
/// round table freed and the first round drawn (checked instruction by instruction against
/// NirLgeCup::create_knockout_stage: the vector filled by hand and the stage, the lines and the file change).
/// Original: `KorLeagueCup::create_knockout_stage` (0x66cd50, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_knockout_stage(this: usize) {
    let this = League(this);
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        return show_error_at(KOR_LEAGUE_CUP_FILE, 0x279);
    }
    covered!("sbF_5 korean league cup knockout");
    let group_b = League(read_usize(this.stages())).table();
    write_usize(teams, read_usize(this.table()));
    write_usize(teams + 4, read_usize(group_b + league_table_row::SIZE)); // sbF5: group B's runner-up meets group A's winner
    write_usize(teams + 8, read_usize(this.table() + league_table_row::SIZE));
    write_usize(teams + 0xc, read_usize(group_b));
    create_knockout_stage(this, 4, teams, 1, core::ptr::null(), KOR_LEAGUE_CUP_FILE, 0x290);
}

/// Comparer for `kor_league_cup_create_knockout_stage`: the plan (the two winners and runners-up), then only the
/// original (it builds the stage and draws its first round); the stage in slot 1 with four clubs, the planned ones (as a
/// set: the draw places them).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_KOR_LEAGUE_CUP_CREATE_KNOCKOUT_STAGE);
    let t = League(this);
    let group_b = League(read_usize(t.stages())).table();
    let row = |table: usize, r: usize| read_usize(table + r * league_table_row::SIZE);
    let mut plan = vec![row(t.table(), 0), row(group_b, 1), row(t.table(), 1), row(group_b, 0)];
    o(this);
    let s = Cup(read_usize(t.stages() + 4));
    let mut ok = !s.is_null() && s.team_count() == 4 && s.team_table() != 0;
    if ok {
        let mut teams: Vec<usize> = (0..4).map(|k| read_usize(s.team_table() + k * 6)).collect();
        teams.sort_unstable();
        plan.sort_unstable();
        ok = teams == plan;
    }
    SCOREBOARD.record(ok, || format!("kor_league_cup_create_knockout_stage({:#x}) stage {:#x} plan {:x?}", this, s.addr(), plan));
}

// ---------- cx08_2: the Argentine Premier Division schedule (arg_prm.cpp) ----------

/// The schedule of a league whose stages each get a table of league rounds or of cup rounds; the comparer of the
/// staged schedules (`compare_staged_schedule`) reads the tables by this kind.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScheduleTable {
    LeagueRounds,
    CupRounds,
}

/// Side-by-side comparer of a create_schedule with several stages: the original with the caller's outputs, the copy
/// with its own, both starting from the caller's values (a stage without a table may leave some of them unwritten),
/// from the same [`0xb67a34`]. The outputs, the returns' nullness and the written bytes of both tables must match (the
/// league rounds by `written_league_round_bytes`, the cup rounds by `eng_cc_cup_written_round_bytes`, as `kind` says
/// for the stage); the copy's table is freed (`exe::crt_free`).
pub(crate) unsafe fn compare_staged_schedule(name: &str, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32, kind: ScheduleTable,
                                            original: impl FnOnce() -> usize, copy: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut l2 = if league.is_null() { 0 } else { *league };
    let pl2 = if league.is_null() { core::ptr::null_mut() } else { &mut l2 as *mut i32 };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], original, || copy(&mut r2, &mut e2, pl2));
    let outs = *rounds == r2 && *extra == e2 && (league.is_null() || *league == l2);
    let table = if a != 0 && b != 0 {
        match kind {
            ScheduleTable::LeagueRounds => {
                let n = *rounds as usize;
                written_league_round_bytes(a, a, n) == written_league_round_bytes(b, a, n)
            }
            ScheduleTable::CupRounds => eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, *rounds),
        }
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("{}(stage {}): outs {} ({} {} x {} {}) table {}", name, stage as u8 as i8, outs, *rounds, *extra, r2, e2, table));
    a
}

/// The Argentine Premier Division schedule: the Apertura (the main stage, −1) has 19 weekly rounds from 9 August to 13
/// December, on weekday 6 with three TV slots (4/2, 5/1, 0/2, one match each) but for the last; the Clausura (stage 0)
/// 19 rounds from 31 January to 9 May of the next year, four of them midweek (code 2, no TV) on 10 February, 31 March,
/// 7 and 28 April.
///
/// `ArgPrm::create_schedule(stage, &rounds, &extra, &is_league)`: at stage −1 and 0, is_league (if asked) = 1, rounds
/// = 19 and extra = 0x434 (−1) or 0x435 (0); the table of 19 × 0x41 bytes (`exe::crt_malloc`; out of memory the
/// arg_prm.cpp box, line 0xae or 0x14a, and 0) with each round's date and TV slots (`fra_third_write_league_rounds`).
/// After the Clausura, a league whose round count (`league::ROUND_COUNT`) is not 19 gets the box of line 0x1c9 (the
/// table is still returned). Any other stage: extra = 0 and 0 (rounds and is_league untouched).
/// Defect of the original: Apertura rounds 2 and 3 are dated 23 and 30 September (month 8 for 7), so the season runs
/// 9 and 16 August, 23 and 30 September, then 6 September onwards (out of order).
/// Original: `ArgPrm::create_schedule` (0x404570, arg_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn arg_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let (code, row, table): (i16, u32, &[FraThirdLeagueRound]) = match stage as u8 {
        0xff => (0x434, 0xae, &ARG_PRM_APERTURA_ROUNDS),
        0 => (0x435, 0x14a, &ARG_PRM_CLAUSURA_ROUNDS),
        _ => {
            *extra = 0;
            return 0;
        }
    };
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0x13;
    *extra = code;
    let t = exe::crt_malloc(0x13 * 0x41);
    if t == 0 {
        show_error_at(ARG_PRM_FILE, row);
        return 0;
    }
    covered!("cx08_2 argentine premier schedule");
    fra_third_write_league_rounds(t, (this.year() as u16) as u32, 0, table);
    if stage as u8 == 0 && this.round_count() != 0x13 {
        show_error_at(ARG_PRM_FILE, 0x1c9);
    }
    t
}

/// Comparer for `arg_prm_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ARG_PRM_CREATE_SCHEDULE);
    compare_staged_schedule("arg_prm_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, l| arg_prm_create_schedule(this, stage, r, e, l))
}

/// The Apertura: 19 rounds (date, TV slots).
pub(crate) const ARG_PRM_APERTURA_ROUNDS: [FraThirdLeagueRound; 19] = [
    (9, 7, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 0: 9 Aug
    (16, 7, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 1: 16 Aug
    (23, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 2: 23 Sep
    (30, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 3: 30 Sep
    (6, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 4: 6 Sep
    (13, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 5: 13 Sep
    (20, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 6: 20 Sep
    (27, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 7: 27 Sep
    (4, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 8: 4 Oct
    (11, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 9: 11 Oct
    (18, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 10: 18 Oct
    (25, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 11: 25 Oct
    (1, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 12: 1 Nov
    (8, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 13: 8 Nov
    (15, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 14: 15 Nov
    (22, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 15: 22 Nov
    (29, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 16: 29 Nov
    (6, 11, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 17: 6 Dec
    (13, 11, 0, 6, 1, &[(-1, -1, -1)]), // 18: 13 Dec
];

/// The Clausura: 19 rounds (date, TV slots).
pub(crate) const ARG_PRM_CLAUSURA_ROUNDS: [FraThirdLeagueRound; 19] = [
    (31, 0, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 0: 31 Jan (+1 year)
    (7, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 1: 7 Feb (+1 year)
    (10, 1, 1, 2, 2, &[(-1, -1, -1)]), // 2: 10 Feb (+1 year)
    (14, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 3: 14 Feb (+1 year)
    (21, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 4: 21 Feb (+1 year)
    (28, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 5: 28 Feb (+1 year)
    (7, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 6: 7 Mar (+1 year)
    (14, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 7: 14 Mar (+1 year)
    (21, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 8: 21 Mar (+1 year)
    (28, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 9: 28 Mar (+1 year)
    (31, 2, 1, 2, 2, &[(-1, -1, -1)]), // 10: 31 Mar (+1 year)
    (4, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 11: 4 Apr (+1 year)
    (7, 3, 1, 2, 2, &[(-1, -1, -1)]), // 12: 7 Apr (+1 year)
    (11, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 13: 11 Apr (+1 year)
    (18, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 14: 18 Apr (+1 year)
    (25, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 15: 25 Apr (+1 year)
    (28, 3, 1, 2, 2, &[(-1, -1, -1)]), // 16: 28 Apr (+1 year)
    (2, 4, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 17: 2 May (+1 year)
    (9, 4, 1, 6, 1, &[(-1, -1, -1)]), // 18: 9 May (+1 year)
];

// ---------- cx08_3: the Argentine Premier Division table, rules and half-season stages (arg_prm.cpp) ----------

/// The Argentine Premier Division has 20 clubs; prize fund by the share of 50,000 per place; TV pays 500,000 to each
/// club.
///
/// `ArgPrm::create_table()`: `league::CLUB_COUNT` = 20, the table (`exe::crt_malloc` of 20 × 0x3b; out of memory the
/// arg_prm.cpp box of line 0x1e7 and 0) with the clubs of `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION` in database order
/// (League::init_table_row); not full: 0. Full: the fund (League::calc_prize_fund, share 0xc350), the prize mode 1, the
/// TV money (League::pay_tv_rights, 0x7a120 to every club) and 1 (`eng_prm_fill_league_table`).
/// Original: `ArgPrm::create_table` (0x405540, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_create_table(this: usize) -> u32 {
    eng_prm_fill_league_table(League(this), 0x14, ARG_PRM_FILE, 0x1e7, KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION, 0xc350, || {
        eng_prm_pay_tv_rights(this, 0x7a120, 0); // cx08_3: the TV money of each Argentine club
    })
}

/// Comparer for `arg_prm_create_table`: only the original runs, against the plan (`compare_nation_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_PRM_CREATE_TABLE);
    compare_nation_league_table("arg_prm_create_table", League(this), 0x14, KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION, Some(0xc350), || o(this))
}

/// Sets up the rules of the Argentine Premier Division: each pair meets once (`league::LEGS` = 1), 3 points for a win
/// and 1 for a draw, category 2; no promotion, play-off or relegation places (relegation goes by the averages); above:
/// none; below: `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`; tie-breaker codes 1, 2, 3, 0; squad flags 2; 5 substitutes
/// named and 3 substitutions; rule bits 0x41; then builds the main-stage round table through virtual +0x3c into
/// `league::ROUND_DATES` (`fra_first_apply_league_rules`). Returns 1.
/// Original: `ArgPrm::set_up_rules` (0x405670, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_set_up_rules(this: usize) -> u32 {
    covered!("cx08_3 argentine premier rules");
    fra_first_apply_league_rules(League(this), &arg_prm_rules())
}

/// Comparer for `arg_prm_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_PRM_SET_UP_RULES);
    compare_nation_league_rules("arg_prm_set_up_rules", League(this), arg_prm_rules(), || o(this), || arg_prm_set_up_rules(this))
}

/// The rule writes of the Argentine Premier Division (offset, size, value), in the original's order.
pub(crate) unsafe fn arg_prm_rules() -> Vec<(usize, u8, u32)> {
    vec![(league::LEGS, 2, 1), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::MATCH_RULES, 2, 0),
         (league::ROUND_DRAW_RULES, 2, 0), (league::CLUB_SIDES, 1, 1), (league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3),
         (league::TIEBREAKS + 3, 1, 0), (league::PROMOTED_COUNT, 1, 0), (league::PROMOTION_PLAYOFF_COUNT, 1, 0), (league::RELEGATION_PLAYOFF_COUNT, 1, 0),
         (league::RELEGATED_COUNT, 1, 0), (league::UPPER_DIVISION_ID, 4, 0xffff_ffff), (league::SQUAD_FLAGS, 1, 2), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
         (league::LOWER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION) as u32), (league::LEAGUE_FLAGS, 2, 0x41),
         (league::SUBSTITUTES_NAMED, 1, 5)]
}

/// Builds the two half-season stages of the Argentine Premier Division.
///
/// `ArgPrm::create_stages()`: the club list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; out of memory the box of
/// line 0x2a1 and nothing else) with the division's clubs (`KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`) in database
/// order until full. Stage 0: its round table (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &label, 0), the
/// Clausura), a League_Stage (`exe::crt_operator_new`(0xee) and League_Stage::League_Stage 0x68b100, thiscall, ret 0x58, 0 without memory) with this league,
/// the club count and list, the legs, the competition, the table and its count, the win, draw and category bytes, the
/// tie-breaks, the place bands (`league::PROMOTED_COUNT`..), the year, 0, the label, the importance, 1, 0, the rule
/// bits, −1, the prize fund and the prize mode, into stage slot 0; the round table freed; no stage: the box of line
/// 0x2c2 and nothing else. Stage 1: the same with stage 1 (whose schedule is empty: a null table, the count left from
/// stage 0, label 0), 2 legs, rule bits 0 and prize fund 0, into slot 1; no stage: the box of line 0x2d2. Then the list
/// freed and `league::CURRENT_STAGE` = 1.
/// Defect of the original: after either box the club list is never freed (a leak of 80 bytes).
/// Original: `ArgPrm::create_stages` (0x405950, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_create_stages(this: usize) {
    let this = League(this);
    let n = this.club_count();
    let clubs = exe::crt_malloc((n as i32 as u32).wrapping_mul(4));
    if clubs == 0 {
        return show_error_at(ARG_PRM_FILE, 0x2a1);
    }
    let mut k: i16 = 0;
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 {
        let club = club_at(i as isize);
        let comp = club.division().addr();
        if comp != 0 && read_usize(comp) == read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) {
            write_usize(clubs + 4 * k as usize, club.addr());
            k += 1;
            if k == this.club_count() {
                break;
            }
        }
        i += 1;
    }
    covered!("cx08_3 argentine half-season stages");
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let (mut rounds, mut label) = (0i16, 0i16);
    // (stage, legs, rule bits, prize fund, the box line); the year, the rounds and the label pass as words, the bytes as
    // bytes (the original pushes them with stale high bytes; League_Stage::League_Stage reads only the low part)
    let stages: [(u32, u32, u32, u32, u32); 2] = [
        (0, this.legs() as u16 as u32, this.league_flags() as u16 as u32, this.prize_fund() as u32, 0x2c2),
        (1, 2, 0, 0, 0x2d2),
    ];
    for (g, legs, flags, fund, row) in stages {
        let table = schedule(this.addr(), g, &mut rounds, &mut label, 0);
        let p = exe::crt_operator_new(0xee);
        let s = if p != 0 {
            ctor(p, this.addr(), n as u16 as u32, clubs, legs, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32,
                this.draw_points() as u32, this.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT,
                this.year() as u16 as u32, g, label as u16 as u32, this.importance() as u32, 1, 0, flags, -1, fund, this.prize_mode() as u32)
        } else {
            0
        };
        write_usize(this.stages() + 4 * g as usize, s);
        exe::crt_free(table);
        if read_usize(this.stages() + 4 * g as usize) == 0 {
            return show_error_at(ARG_PRM_FILE, row);
        }
    }
    exe::crt_free(clubs);
    this.set_current_stage(1);
}

/// Comparer for `arg_prm_create_stages`: only the original runs (it allocates and builds the stages); afterwards both
/// stage slots must hold a stage with the league's club count and the current stage must be 1.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_create_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_CREATE_STAGES);
    let l = League(this);
    o(this);
    let (s0, s1) = (read_usize(l.stages()), read_usize(l.stages() + 4));
    let ok = s0 != 0 && s1 != 0 && League(s0).club_count() == l.club_count() && League(s1).club_count() == l.club_count() && l.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("arg_prm_create_stages({:#x}): stages {:#x} {:#x}, current {}", this, s0, s1, l.current_stage() as i32));
}

// ---------- cx08_4: the Argentine Premier Division turnover, results and season honours (arg_prm.cpp) ----------

/// The virtual slot of the Argentine leagues that brings the relegation averages up to date (ArgPrm and ArgSecond
/// update_relegation_averages, thiscall(roll), ret 4; 1 also rolls the seasons) [inference: the averages screen calls it
/// with 0 before drawing].
pub(crate) const UPDATE_RELEGATION_AVERAGES_SLOT: usize = 0x34;

/// Calls a league's update_relegation_averages (virtual `UPDATE_RELEGATION_AVERAGES_SLOT`, push `roll` -> thiscall).
pub(crate) unsafe fn update_relegation_averages_virtual(this: League, roll: u32) {
    let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + UPDATE_RELEGATION_AVERAGES_SLOT));
    f(this.addr(), roll);
}

/// The relegation averages table of the Argentine leagues: a pointer at +0x18 to rows of 0x13 bytes, as many as the
/// word at +0x34 (`comp_compare_average_rows` reads the rows).
pub(crate) const ARG_AVERAGES: usize = 0x18;
pub(crate) const ARG_AVERAGE_COUNT: usize = 0x34;
pub(crate) const ARG_AVERAGE_ROW_SIZE: usize = 0x13;

/// The club id of averages row `k` (−1 = an empty row).
pub(crate) unsafe fn arg_average_row_club(this: League, k: i32) -> i32 {
    read_i32(read_usize(this.addr() + ARG_AVERAGES) + (k as usize).wrapping_mul(ARG_AVERAGE_ROW_SIZE))
}

/// Rule: the Argentine Premier Division turnover. The averages roll a season; promotion and relegation with the Second
/// Division and the swap between the Second and Third Divisions; the division tier of the clubs of this league, of its
/// first stage and of the Second Division capped (1, 3, −3, 1); the season reopened; the table, the round dates, the
/// statistics' season and the stages cleared; the year + 1 and the current stage −1; the rules, the table, the fixtures
/// and the order rebuilt; the two half-season stages; the Second Division's own turnover; the predicted positions, the
/// board expectations and the officials.
///
/// `ArgPrm::start_new_season()`: `update_relegation_averages_virtual`(1); the chain (virtual
/// `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`(1)); arg_prm_swap_second_and_third_division_clubs (0x4068d0,
/// thiscall, ret 0); League::limit_club_division_tier (`exe::league_limit_club_division_tier`(1, 3, −3, 1)) on this, on
/// stage 0 and on `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`'s object; `league::SEASON_CLOSED` = 0; the table freed
/// (`exe::league_free_table` with 0), the round dates freed and cleared, with statistics
/// `exe::comp_stats_archive_season_and_reset`(1), the stages 0..=`league::CURRENT_STAGE` destroyed (virtual 0 with 1;
/// none when it is negative); the year + 1, the current stage −1; then, each with the arg_prm.cpp box of its line when it
/// returns 0 (and 0 returned): the rules (virtual `comp_vtable::SET_UP_RULES`, 0x263), ArgPrm::create_table (0x405540,
/// 0x26a), `exe::league_create_fixtures` (0x270) and `exe::league_sort_table`(0) (0x277); then ArgPrm::create_stages
/// (0x405950), the Second Division's virtual `comp_vtable::START_NEW_SEASON` (no null check), the predicted positions
/// (virtual `comp_vtable::SET_PREDICTED_POSITIONS`) and `set_expectations_and_renew_officials`, whose eax is returned.
/// After a box the copy returns 0 (the original returns the box's eax; the caller does not read it).
/// Original: `ArgPrm::start_new_season` (0x405720, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_start_new_season(this: usize) -> u32 {
    let this = League(this);
    update_relegation_averages_virtual(this, 1);
    promotion_relegation_chain(this, 1);
    call_on_league(0x4068d0, this);
    let second = comp_by_global(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION);
    for l in [this.addr(), read_usize(this.stages()), second] {
        exe::league_limit_club_division_tier(l, 1, 3, -3, 1);
    }
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    if this.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(this.comp_stats(), 1);
    }
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    this.set_year(this.year().wrapping_add(1)); // cx08_4: the Argentine season moves on a year
    this.set_current_stage(0xffff_ffff);
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(ARG_PRM_FILE, 0x263);
        return 0;
    }
    if argentine_league_call(this, 0x405540) == 0 {
        show_error_at(ARG_PRM_FILE, 0x26a);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ARG_PRM_FILE, 0x270);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(ARG_PRM_FILE, 0x277);
        return 0;
    }
    covered!("cx08_4 argentine premier turnover");
    call_on_league(0x405950, this);
    bra_nat_first_call_virtual_no_args(second, comp_vtable::START_NEW_SEASON);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    set_expectations_and_renew_officials(this)
}

/// Comparer for `arg_prm_start_new_season`: only the original runs (it moves clubs and rebuilds); the year must go up
/// by one.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_PRM_START_NEW_SEASON);
    compare_state_league_new_season("arg_prm_start_new_season", League(this), || o(this))
}

/// Rule: an Argentine Premier Division result counts in the league table and again in the overall half-season stage
/// (stage 1), without the statistics.
///
/// `ArgPrm::add_result(fixture, arg)`: League::add_result (`exe::league_add_result`(this, fixture, arg)); then, with the
/// statistics (`league::COMP_STATS`) set aside and the fixture's stage (`fixture::STAGE_INDEX`) at 1, League::add_result
/// again; the fixture's stage and the statistics are put back. Returns 1.
/// Original: `ArgPrm::add_result` (0x405c50, arg_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn arg_prm_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let this = League(this);
    let fixture = Fixture(fixture);
    exe::league_add_result(this, fixture, arg);
    let stats = this.comp_stats();
    this.set_comp_stats(0);
    let stage = fixture.stage_index();
    fixture.set_stage_index(1); // cx08_4: the result also goes to the overall stage
    covered!("cx08_4 argentine result in both tables");
    exe::league_add_result(this, fixture, arg);
    fixture.set_stage_index(stage);
    this.set_comp_stats(stats);
    1
}

/// Comparer for `arg_prm_add_result`: only the original runs (it adds the result twice); afterwards the fixture's stage
/// and the league's statistics must be as they were and the return 1.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_ARG_PRM_ADD_RESULT);
    let (l, f) = (League(this), Fixture(fixture));
    let (stage, stats) = (f.stage_index(), l.comp_stats());
    let r = o(this, fixture, arg);
    SCOREBOARD.record(r == 1 && f.stage_index() == stage && l.comp_stats() == stats,
        || format!("arg_prm_add_result({:#x}, fixture {:#x}): returned {}, stage {} -> {}, stats {:#x} -> {:#x}", this, fixture, r, stage, f.stage_index(), stats, l.comp_stats()));
    r
}

/// Rule: at the end of the Argentine season the two clubs with the lowest points average over three seasons go down:
/// each is announced as relegated and its progress set, and it is marked relegated in the league table and in both
/// half-season stages; then the season honours of the league and of the first stage.
///
/// `ArgPrm::record_season_honours()`: the averages up to date (`update_relegation_averages_virtual`(0)); the club of the
/// second-last averages row (by `ARG_AVERAGE_COUNT`): not −1, the status announced (virtual
/// `comp_vtable::ANNOUNCE_TEAM_STATUS`(club, 3, −1, 0, 0)) and its progress set (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`(club, −2, 0x13, 0x13, 0x13)); −1, the arg_prm.cpp box of line 0x31c. The last row
/// the same with 0x14 codes (box 0x32b). Then, for each row k below `league::CLUB_COUNT`, the rows k of the league table
/// and of stages 0 and 1 whose club's id is one of the two get `league_table_row::STATUS` = 3; then League::
/// record_season_honours (`exe::league_record_season_honours`) and stage 0's virtual
/// `comp_vtable::RECORD_SEASON_HONOURS`.
/// Original: `ArgPrm::record_season_honours` (0x405ca0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_record_season_honours(this: usize) {
    let this = League(this);
    update_relegation_averages_virtual(this, 0);
    covered!("cx08_4 argentine relegation by averages");
    let mut relegated = [0i32; 2];
    for (k, (code, row)) in [(0x13u32, 0x31cu32), (0x14, 0x32b)].into_iter().enumerate() {
        let id = arg_average_row_club(this, this_average_count(this) - 2 + k as i32);
        relegated[k] = id;
        if id == -1 {
            show_error_at(ARG_PRM_FILE, row);
            continue;
        }
        let club = club_at(id as isize).addr();
        let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
        announce(this.addr(), club, 3, 0xffff_ffff, 0, 0);
        let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_CLUB_PROGRESS));
        progress(this.addr(), club, 0xffff_fffe, code, code, code);
    }
    let mut k: i16 = 0;
    while k < this.club_count() {
        let tables = [this.table(), League(read_usize(this.stages())).table(), League(read_usize(this.stages() + 4)).table()];
        for t in tables {
            for id in relegated {
                let row = LeagueTableRow(t + k as usize * league_table_row::SIZE);
                if read_i32(row.club() as usize) == id {
                    row.set_status(3);
                }
            }
        }
        k += 1;
    }
    exe::league_record_season_honours(this);
    bra_nat_first_call_virtual_no_args(read_usize(this.stages()), comp_vtable::RECORD_SEASON_HONOURS);
}

/// The averages row count of an Argentine league (`ARG_AVERAGE_COUNT`, a signed word).
pub(crate) unsafe fn this_average_count(this: League) -> i32 {
    read_i16(this.addr() + ARG_AVERAGE_COUNT) as i32
}

/// Comparer for `arg_prm_record_season_honours`: only the original runs (it announces and records); afterwards the
/// league table rows of the clubs of the last two averages rows must carry status 3.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_record_season_honours(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_RECORD_SEASON_HONOURS);
    let l = League(this);
    o(this);
    let n = this_average_count(l);
    let ids = [arg_average_row_club(l, n - 2), arg_average_row_club(l, n - 1)];
    let marked = (0..l.club_count() as usize).map(|k| LeagueTableRow(l.table() + k * league_table_row::SIZE))
        .filter(|r| ids.contains(&read_i32(r.club() as usize))).all(|r| r.status() == 3);
    SCOREBOARD.record(marked, || format!("arg_prm_record_season_honours({:#x}): relegated ids {:?} not all marked", this, ids));
}

// ---------- cx08_5: the Argentine Premier Division relegation averages and club progress (arg_prm.cpp) ----------

/// The relegation averages row (`ARG_AVERAGE_ROW_SIZE` bytes): the club id +0 (−1 empty), the points average +4 (a
/// float), the year of the last season +8 (word) and three season columns from +0xa, 3 bytes apart: the points (word)
/// and the games (byte), the oldest first.
pub(crate) const AVERAGE_ROW_AVERAGE: usize = 0x4;
pub(crate) const AVERAGE_ROW_YEAR: usize = 0x8;
pub(crate) const AVERAGE_ROW_SEASONS: usize = 0xa;

/// The two seasons before 2001/02 of the Argentine Premier Division: the club (its global), the points and games of
/// the older season, then of the newer (each with 38 games but for Huracán's, promoted for the newer one only).
const ARG_PRM_SEEDED_AVERAGES: [(usize, i16, u8, i16, u8); 20] = [
    (0x9d00ac, 86, 38, 78, 38), // River Plate
    (0x9d00d8, 69, 38, 81, 38), // San Lorenzo de Almagro
    (0x9d00d0, 74, 38, 71, 38), // Boca Juniors
    (0x9d0108, 58, 38, 61, 38), // Talleres de Córdoba
    (0x9d00b0, 61, 38, 56, 38), // Vélez Sarsfield
    (0x9d0104, 0, 0, 55, 38), // Huracán
    (0x9d00e0, 66, 38, 41, 38), // Rosario Central
    (0x9d00ec, 55, 38, 49, 38), // Colón de Santa Fé
    (0x9d00d4, 49, 38, 55, 38), // Gimnasia y Esgrima de La Plata
    (0x9d00b4, 61, 38, 42, 38), // Independiente
    (0x9d00e4, 55, 38, 48, 38), // Newell's Old Boys
    (0x9d01f4, 45, 38, 56, 38), // Chacarita Juniors
    (0x9d0100, 50, 38, 46, 38), // Unión de Santa Fé
    (0x9d00f8, 39, 38, 56, 38), // Estudiantes de La Plata
    (0x9d00cc, 48, 38, 43, 38), // Lanús
    (0x9d00e8, 45, 38, 40, 38), // Racing Club
    (0x9d00dc, 39, 38, 43, 38), // Argentinos Juniors
    (0x9d010c, 39, 38, 37, 38), // Belgrano de Córdoba
    (0x9d01e4, 0, 0, 0, 0), // Banfield
    (0x9d0200, 0, 0, 0, 0), // Nueva Chicago
];

/// Rule: the Argentine relegation averages start from the real 1999/2000 and 2000/01 seasons of the twenty clubs; if
/// any of them is not in the Premier Division in the database the table starts empty.
///
/// `ArgPrm::init_relegation_averages()`: `ARG_AVERAGE_COUNT` = `league::CLUB_COUNT`; the rows (`exe::crt_calloc`(count,
/// 0x13) into `ARG_AVERAGES`; none: the arg_prm.cpp box of line 0x36e and nothing else) seeded with
/// `ARG_PRM_SEEDED_AVERAGES` (the id at each club's global, the year `league::YEAR` and the first two season columns;
/// the 20 rows are written whatever the count). Then each row below the count (read once): the club of its id
/// (`club_at`, unchecked) must have a division (`club::DIVISION`) whose id is that of
/// `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`; at the first that has not, the rows are freed and a new zeroed block
/// allocated (none: the box of line 0x3e7) whose rows get the id −1 and the year.
/// Defect of the original: a club missing from the database (id −1) is looked up 0x245 bytes before the club table.
/// Original: `ArgPrm::init_relegation_averages` (0x405ef0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_init_relegation_averages(this: usize) {
    let this = League(this);
    write_i16(this.addr() + ARG_AVERAGE_COUNT, this.club_count());
    let rows = exe::crt_calloc(this.club_count() as i32 as u32, ARG_AVERAGE_ROW_SIZE as u32);
    write_usize(this.addr() + ARG_AVERAGES, rows);
    if rows == 0 {
        return show_error_at(ARG_PRM_FILE, 0x36e);
    }
    for (k, &(global, p1, g1, p2, g2)) in ARG_PRM_SEEDED_AVERAGES.iter().enumerate() {
        let row = rows + k * ARG_AVERAGE_ROW_SIZE;
        write_u32(row, read_u32(global));
        write_i16(row + AVERAGE_ROW_SEASONS, p1);
        write_u8(row + AVERAGE_ROW_SEASONS + 2, g1);
        write_i16(row + AVERAGE_ROW_SEASONS + 3, p2);
        write_u8(row + AVERAGE_ROW_SEASONS + 5, g2);
        write_i16(row + AVERAGE_ROW_YEAR, this.year());
    }
    let count = this_average_count(this);
    for k in 0..count {
        let club = club_at(arg_average_row_club(this, k) as isize);
        let division = club.division().addr();
        if division == 0 || read_usize(division) != read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) {
            covered!("cx08_5 argentine averages start empty");
            exe::crt_free(rows);
            reset_relegation_averages(this, ARG_PRM_FILE, 0x3e7);
            return;
        }
    }
    covered!("cx08_5 argentine averages seeded");
}

/// A new, empty averages table: a zeroed block of `ARG_AVERAGE_COUNT` rows (`exe::crt_calloc`, into `ARG_AVERAGES`;
/// none: the box of `file` at `row`), each with the id −1 and the year `league::YEAR` (the count read again each row).
pub(crate) unsafe fn reset_relegation_averages(this: League, file: usize, row: u32) {
    let rows = exe::crt_calloc(this_average_count(this) as u32, ARG_AVERAGE_ROW_SIZE as u32);
    write_usize(this.addr() + ARG_AVERAGES, rows);
    if rows == 0 {
        return show_error_at(file, row);
    }
    let mut k = 0i32;
    while k < this_average_count(this) {
        let r = read_usize(this.addr() + ARG_AVERAGES) + k as usize * ARG_AVERAGE_ROW_SIZE;
        write_i32(r, -1);
        write_i16(r + AVERAGE_ROW_YEAR, this.year());
        k += 1;
    }
}

/// Rule: the Argentine averages take each club's points and games of this season from the overall stage; on a new
/// season the columns roll (the oldest dropped, the year + 1); the average is the points of the three seasons over
/// their games; the rows are sorted by the average; on a new season the relegated clubs and those no longer in the
/// division leave the table.
///
/// `ArgPrm::update_relegation_averages(roll)`: for each row k below `league::CLUB_COUNT` of stage 1's table, the
/// averages row of its club's id (else the first row with −1, which takes the id; else nothing) gets the row's points
/// (`league_table_row::POINTS`) and games (`league_table_row::PLAYED`) in the third column. Then each averages row (the
/// count read again each time): with `roll`, the second column to the first, the third to the second, the third zeroed
/// and the year + 1 (the last row's year kept); the average (`AVERAGE_ROW_AVERAGE`) = the three points words over the
/// three games bytes (signed; 0 without games; a float). The rows sorted (`exe::crt_qsort` with
/// `comp_compare_average_rows`, 0x48f410). With `roll`, each club of the league table with status 3 or whose division is
/// no longer this competition (`club::DIVISION` against `league::COMPETITION`) has its averages row zeroed, with the id
/// −1 and the kept year.
/// Original: `ArgPrm::update_relegation_averages` (0x406570, arg_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn arg_prm_update_relegation_averages(this: usize, roll: u32) {
    let this = League(this);
    covered!("cx08_5 argentine averages updated");
    take_season_points(this, League(read_usize(this.stages() + 4)));
    let year = average_seasons(this, roll);
    if roll != 0 {
        covered!("cx08_5 argentine averages roll");
        drop_departed_clubs(this, year);
    }
}

/// The averages row index of club id `id` (−1 when none).
pub(crate) unsafe fn find_average_row(this: League, id: i32) -> i32 {
    let mut j: i16 = 0;
    while (j as i32) < this_average_count(this) {
        if arg_average_row_club(this, j as i32) == id {
            return j as i32;
        }
        j += 1;
    }
    -1
}

/// This season's points and games of each club of `source`'s table (rows below this league's `league::CLUB_COUNT`) into
/// the third column of its averages row, a new row (the first with id −1) for a club not yet in the table, none when
/// the table is full.
pub(crate) unsafe fn take_season_points(this: League, source: League) {
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(source.table() + k as usize * league_table_row::SIZE);
        let id = read_i32(row.club() as usize);
        let mut j = find_average_row(this, id);
        if j < 0 {
            j = find_average_row(this, -1);
            if j >= 0 {
                write_i32(read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE, id);
            }
        }
        if j >= 0 {
            let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
            write_i16(a + AVERAGE_ROW_SEASONS + 6, read_i16(row.addr() + league_table_row::POINTS));
            write_u8(a + AVERAGE_ROW_SEASONS + 8, read_u8(row.addr() + league_table_row::PLAYED));
        }
        k += 1;
    }
}

/// The columns rolled (with `roll`), the averages worked out and the rows sorted; returns the last rolled year (0 when
/// none rolled: the original's local is then never read).
pub(crate) unsafe fn average_seasons(this: League, roll: u32) -> i16 {
    let mut year = 0i16;
    let mut j = 0i32;
    while j < this_average_count(this) {
        let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
        let s = a + AVERAGE_ROW_SEASONS;
        if roll != 0 {
            core::ptr::copy((s + 3) as *const u8, s as *mut u8, 3);
            core::ptr::copy((s + 6) as *const u8, (s + 3) as *mut u8, 3);
            write_i16(s + 6, 0);
            write_u8(s + 8, 0);
            year = read_i16(a + AVERAGE_ROW_YEAR).wrapping_add(1);
            write_i16(a + AVERAGE_ROW_YEAR, year);
        }
        let games = read_i8(s + 8) as i32 + read_i8(s + 5) as i32 + read_i8(s + 2) as i32;
        if games > 0 {
            let points = read_i16(s + 6) as i32 + read_i16(s + 3) as i32 + read_i16(s) as i32;
            write_f32(a + AVERAGE_ROW_AVERAGE, (points as f64 / games as f64) as f32);
        } else {
            write_u32(a + AVERAGE_ROW_AVERAGE, 0);
        }
        j += 1;
    }
    exe::crt_qsort(read_usize(this.addr() + ARG_AVERAGES), this_average_count(this) as u32, ARG_AVERAGE_ROW_SIZE as u32, 0x48f410usize);
    year
}

/// On a new season, the averages row of each club of the league table that went down (status 3) or left the division
/// is cleared: zeroed, the id −1 and `year`.
pub(crate) unsafe fn drop_departed_clubs(this: League, year: i16) {
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
        let club = Club(row.club() as usize);
        if row.status() == 3 || club.division().addr() != this.competition().addr() {
            let j = find_average_row(this, read_i32(club.addr()));
            if j >= 0 {
                let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
                core::ptr::write_bytes(a as *mut u8, 0, ARG_AVERAGE_ROW_SIZE);
                write_i32(a, -1);
                write_i16(a + AVERAGE_ROW_YEAR, year);
            }
        }
        k += 1;
    }
}

/// Stores a club's progress in the Argentine Premier Division: in the league and its two stages (−1, 0 and 1) the codes
/// above 17 become 18; in other stages as they come.
///
/// `ArgPrm::set_club_progress(club, stage, current, best, worst)`: the club's entry (`exe::comp_stats_find_club_entry`
/// on `league::COMP_STATS`, unchecked); with the stage byte 0xff, 0 or 1, each code at or above 0x12 (unsigned) is 0x12;
/// the bytes go to `comp_stats_club::BEST_POSITION`, `CURRENT_POSITION` and `WORST_POSITION`.
/// Original: `ArgPrm::set_club_progress` (0x406b80, arg_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn arg_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    if matches!(stage as u8, 0xff | 0 | 1) {
        covered!("cx08_5 argentine progress capped");
        (c, b, w) = (c.min(0x12), b.min(0x12), w.min(0x12));
    }
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `arg_prm_init_relegation_averages`: only the original runs (it allocates the rows); afterwards the
/// count must be the club count and the rows either the seeded ones (ids and season columns) or all empty.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_init_relegation_averages(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_INIT_RELEGATION_AVERAGES)(this);
    let l = League(this);
    let n = this_average_count(l);
    let rows = read_usize(this + ARG_AVERAGES);
    let seeded = rows != 0 && (0..n.min(20) as usize).all(|k| {
        let (g, p1, g1, p2, g2) = ARG_PRM_SEEDED_AVERAGES[k];
        let r = rows + k * ARG_AVERAGE_ROW_SIZE;
        read_u32(r) == read_u32(g) && read_i16(r + AVERAGE_ROW_SEASONS) == p1 && read_u8(r + AVERAGE_ROW_SEASONS + 2) == g1
            && read_i16(r + AVERAGE_ROW_SEASONS + 3) == p2 && read_u8(r + AVERAGE_ROW_SEASONS + 5) == g2
    });
    let empty = rows != 0 && (0..n).all(|k| arg_average_row_club(l, k) == -1);
    SCOREBOARD.record(n == l.club_count() as i32 && (seeded || empty), || format!("arg_prm_init_relegation_averages({:#x}): count {} rows {:#x} seeded {} empty {}", this, n, rows, seeded, empty));
}

/// Comparer of the Argentine averages updates: side by side over the averages rows (`ARG_AVERAGE_COUNT` × 0x13 bytes);
/// with `roll` only the original (the rows of departed clubs are cleared along with the season's move).
pub(crate) unsafe fn compare_relegation_averages_update(name: &str, this: usize, roll: u32, original: impl FnOnce(), copy: impl FnOnce()) {
    let rows = read_usize(this + ARG_AVERAGES);
    let n = this_average_count(League(this)).max(0) as usize;
    if rows == 0 || roll != 0 {
        return original();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(rows, n * ARG_AVERAGE_ROW_SIZE)], original, copy);
    SCOREBOARD.record(same, || format!("{}({:#x}, roll {}): rows differ, original {:x?} rust {:x?}", name, this, roll, mo, mr));
}

pub(crate) unsafe extern "thiscall" fn compare_arg_prm_update_relegation_averages(this: usize, roll: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_ARG_PRM_UPDATE_RELEGATION_AVERAGES);
    compare_relegation_averages_update("arg_prm_update_relegation_averages", this, roll, || o(this, roll), || arg_prm_update_relegation_averages(this, roll))
}

/// Comparer for `arg_prm_set_club_progress`: side by side on the 3 bytes of the entry (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ARG_PRM_SET_CLUB_PROGRESS);
    compare_group_championship_progress("arg_prm_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || arg_prm_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx08_6: the Argentine promotion and relegation chain and the relegation-by-average news (arg_prm.cpp) ----------

/// A competition's database record (`G_CLUB_COMP_TABLE`, 0x6b bytes each) by the id at the key global `key`.
pub(crate) unsafe fn comp_record_by_key(key: usize) -> usize {
    read_usize(G_CLUB_COMP_TABLE) + read_usize(key).wrapping_mul(0x6b)
}

/// Rule: the Argentine promotion and relegation: the final positions of the Premier and the Second Division are
/// recorded; each Second Division club marked 0 (champion) or 5 goes up into the Premier Division and every other one
/// has its non-promotion contract clauses triggered; each Premier Division club marked relegated (3) goes down to the
/// Second Division.
///
/// `ArgPrm::process_promotion_relegation_chain(pairs)` (`pairs` not read): virtual
/// `league_vtable::RECORD_FINAL_POSITIONS` on this and on the Second Division (`KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`,
/// not checked for null); each row below the Second Division's `league::CLUB_COUNT` with `league_table_row::STATUS` 0 or
/// 5: League::move_club_to_division (`exe::league_move_club_to_division`(this, club, this competition record, 0));
/// otherwise CONTRACT_MANAGER::trigger_non_promotion_clauses (`exe::contract_manager_trigger_non_promotion_clauses` on
/// `G_CONTRACT_MANAGER`, with the club and the Second Division's record). Then each row of this table with status 3:
/// League::relegate_club_to_division (`exe::league_relegate_club_to_division`(this, club, the Second Division's
/// database record, 0)). Returns 0 (the original leaves a stale eax; the caller does not read it).
/// Original: `ArgPrm::process_promotion_relegation_chain` (0x4067f0, arg_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn arg_prm_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let this = League(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION));
    bra_nat_first_call_virtual_no_args(this.addr(), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(second.addr(), league_vtable::RECORD_FINAL_POSITIONS);
    covered!("cx08_6 argentine chain");
    let mut k: i16 = 0;
    while k < second.club_count() {
        let row = LeagueTableRow(second.table() + k as usize * league_table_row::SIZE);
        let club = row.club() as usize;
        match row.status() {
            0 | 5 => exe::league_move_club_to_division(this, club, this.competition().addr(), 0),
            _ => exe::contract_manager_trigger_non_promotion_clauses(read_usize(G_CONTRACT_MANAGER), club, second.competition().addr()),
        }
        k += 1;
    }
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
        if row.status() == 3 {
            exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_by_key(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION), 0);
        }
        k += 1;
    }
    0
}

/// Comparer for `arg_prm_process_promotion_relegation_chain`: only the original (it moves the clubs between the
/// divisions, as the other chains' comparers).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_ARG_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// Rule: up to four Second Division clubs marked relegated (3) go down to the Third Division, and as many Third
/// Division clubs come up, chosen from the strongest (sorted and shuffled among the top 6).
///
/// `arg_prm_swap_second_and_third_division_clubs()`: the Second Division's averages brought up to date with a new season
/// (`update_relegation_averages_virtual`(1)); the list (`exe::crt_malloc` of 0xa0; none: the arg_prm.cpp box of line
/// 0x4b8 and nothing else) of up to 40 clubs, in the club table's order, that have a division (`club::DIVISION`), a
/// nation (`club::NATION`) and a `club::RESERVE_DIVISION` and whose division's id is that of
/// `KEY_CLUB_COMP_ARGENTINE_THIRD_DIVISION`; none: the list freed and nothing else. Otherwise
/// `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 6); the Second Division's rows with status 3, while fewer than
/// four went down (a signed byte), go down (League::relegate_club_to_division on this, with the Third Division's record,
/// 1); then the first listed clubs, one for each that went down, come up (League::move_club_to_division on this, with
/// the Second Division's record, 1), each slot cleared.
/// Defect of the original: the list is not freed after the clubs move (160 bytes lost every season).
/// Original: `arg_prm_swap_second_and_third_division_clubs` (0x4068d0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_swap_second_and_third_division_clubs(this: usize) {
    let this = League(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION));
    update_relegation_averages_virtual(second, 1);
    let list = exe::crt_malloc(0xa0);
    if list == 0 {
        return show_error_at(ARG_PRM_FILE, 0x4b8);
    }
    let mut n: i16 = 0;
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 && n < 0x28 {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if division != 0 && read_usize(club.addr() + club::NATION) != 0 && read_usize(club.addr() + club::RESERVE_DIVISION) != 0
            && read_usize(division) == read_usize(KEY_CLUB_COMP_ARGENTINE_THIRD_DIVISION) {
            write_usize(list + 4 * n as usize, club.addr());
            n += 1;
        }
        i += 1;
    }
    if n == 0 {
        exe::crt_free(list);
        return;
    }
    covered!("cx08_6 argentine second and third swap");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n as u32, 6);
    let mut moved: i8 = 0;
    let mut k = 0i32;
    while k < second.club_count() as i32 && moved < 4 {
        let row = LeagueTableRow(second.table() + k as usize * league_table_row::SIZE);
        if row.status() == 3 {
            moved += 1;
            exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_by_key(KEY_CLUB_COMP_ARGENTINE_THIRD_DIVISION), 1);
        }
        k += 1;
    }
    let mut j = 0usize;
    while j < n as usize && moved != 0 {
        let slot = list + 4 * j;
        exe::league_move_club_to_division(this, read_usize(slot), comp_record_by_key(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION), 1);
        moved -= 1;
        write_usize(slot, 0);
        j += 1;
    }
}

/// Comparer for `arg_prm_swap_second_and_third_division_clubs`: only the original (it moves clubs and draws).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_swap_second_and_third_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_SWAP_SECOND_AND_THIRD_DIVISION_CLUBS)(this)
}

/// Rule: the news of a club relegated from the Argentine Premier Division by its average: "{club} have been relegated
/// from the {competition} as a result of their poor average of points over the last three seasons."; any other fate,
/// the competitions' common text.
///
/// `ArgPrm::build_fate_news_text(club, outcome, stage, a4, fixture, a6, a7, a8, body, text)`: in the main stage (the
/// stage byte 0xff), outcome 3 and `body`: the line (0x987420, `FN_LANGLIB_SPRINTF` into `PRAISE_TEXT_BUFFER`) with the
/// club's short name and gender (`club::SHORT_GENDER_NAME`, twice) and the competition's (the record at
/// `league::COMPETITION`, `competition::SHORT_GENDER_NAME`, twice), the Text set to the buffer and the links of the club
/// (0x7d5) and the competition (0x7d0). Otherwise Comp::build_fate_news_text (`exe::comp_build_fate_news_text` with the
/// same arguments but a7 = 0).
/// Original: `ArgPrm::build_fate_news_text` (0x406aa0, arg_prm.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn arg_prm_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, body: u32, text: usize) {
    if stage as u8 != 0xff || outcome as u8 != 3 || body == 0 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, body, text);
    }
    covered!("cx08_6 argentine relegated by average text");
    relegated_by_average_text(this, club_id, 0x987420, text);
}

/// The text of a club relegated by its points average: the line `format` with the club's short name and gender
/// (twice) and the competition's (twice), the Text set to it and the links of the club (0x7d5) and the competition
/// (0x7d0).
pub(crate) unsafe fn relegated_by_average_text(this: usize, club_id: u32, format: usize, text: usize) {
    let comp = read_usize(this + league::COMPETITION);
    let club = club_at(club_id as isize);
    let (cg, kg) = (club.short_gender_name() as i8 as i32, read_i8(comp + competition::SHORT_GENDER_NAME) as i32);
    story_lang!(PRAISE_TEXT_BUFFER, format, cg, cg, kg, kg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club.addr());
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// Comparer for `arg_prm_build_fate_news_text`: side by side (`compare_text_writer`) when there is no fixture (the
/// league texts); a cup tie's text only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ARG_PRM_BUILD_FATE_NEWS_TEXT);
    if fixture != 0 || text == 0 {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text),
        |t| arg_prm_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, t),
        || format!("arg_prm_build_fate_news_text(club {}, outcome {}, stage {}, body {})", club_id, outcome as u8, stage as u8 as i8, body));
}

// ---------- cx08_7: the Argentine Second Division schedule (arg_second.cpp) ----------

/// The Argentine Second Division schedule: the first phase (the main stage) in 25 rounds from 7 August to 18 December,
/// weekly on weekday 5 with one TV slot and six midweek rounds; the three zones (stages 0 to 2) share 14 rounds from 2
/// February to 13 April of the next year; the promotion cup (stage 3) three two-legged rounds (quarter-finals drawn
/// 14 April and played from 20 April, semi-finals 27 April, final from 4 May); the two promotion play-offs (stages 4
/// and 5) one two-legged tie each, from 15 May.
///
/// `ArgSecond::create_schedule(stage, &rounds, &extra, &is_league)`. Stage −1: is_league (if asked) = 1, rounds = 25
/// (extra not written), the league table of 25 × 0x41 bytes (box of line 0xb1). Any other stage below 3 (signed): is_league
/// = 1, rounds = 14, extra = 0x3e8 + the stage, the 14 league rounds (box 0x148). Stage 3: is_league = 0, rounds = 3,
/// extra = 0x45a, the cup table of 3 × 0x68 bytes (box 0x1a3). Stages 4 and 5: is_league = 0, rounds = 1, extra 0x45b or
/// 0x45c, one cup round (boxes 0x1f1 and 0x219). Any other stage: 0 and nothing written. The tables come from
/// `exe::crt_malloc` (out of memory: the arg_second.cpp box and 0); league rounds by `fra_third_write_league_rounds`, cup
/// rounds by `eng_cc_cup_write_cup_round` with the year sign-extended.
/// Original: `ArgSecond::create_schedule` (0x406f00, arg_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn arg_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let s = stage as u8 as i8;
    let (is_league, n, row): (i32, i16, u32) = match s {
        -1 => (1, 0x19, 0xb1),
        3 => (0, 3, 0x1a3),
        4 => (0, 1, 0x1f1),
        5 => (0, 1, 0x219),
        _ if s < 3 => (1, 0xe, 0x148),
        _ => return 0,
    };
    if !league.is_null() {
        *league = is_league;
    }
    *rounds = n;
    match s {
        -1 => {}
        3 => *extra = 0x45a,
        4 => *extra = 0x45b,
        5 => *extra = 0x45c,
        _ => *extra = 0x3e8 + s as i16,
    }
    let t = exe::crt_malloc(n as u32 * if is_league != 0 { 0x41 } else { cup_round::SIZE as u32 });
    if t == 0 {
        show_error_at(ARG_SECOND_FILE, row);
        return 0;
    }
    covered!("cx08_7 argentine second schedule");
    let year = this.year();
    match s {
        -1 => fra_third_write_league_rounds(t, year as u16 as u32, 0, &ARG_SECOND_FIRST_PHASE_ROUNDS),
        3 => {
            for (i, r) in ARG_SECOND_PROMOTION_CUP_ROUNDS.iter().enumerate() {
                eng_cc_cup_write_cup_round(t, i as u32, r, year as i32 as u32);
            }
        }
        4 | 5 => eng_cc_cup_write_cup_round(t, 0, &ARG_SECOND_PLAYOFF_ROUND, year as i32 as u32),
        _ => fra_third_write_league_rounds(t, year as u16 as u32, 0, &ARG_SECOND_ZONE_ROUNDS),
    }
    t
}

/// Comparer for `arg_second_create_schedule`: side by side (`compare_staged_schedule`; the cup rounds at stages 3 to 5).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ARG_SECOND_CREATE_SCHEDULE);
    let kind = if matches!(stage as u8, 3..=5) { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("arg_second_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, l| arg_second_create_schedule(this, stage, r, e, l))
}

/// The promotion cup (stage 3): the quarter-finals, the semi-finals and the final, two-legged, no prizes.
pub(crate) const ARG_SECOND_PROMOTION_CUP_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((14, 3, 1, 6), (20, 3, 1, 5, 1, 0), 0x78, (0, 0xa00, 0x804), 8, (8, 4, 8, 0), (0, 2, 3), (0, 0, 0)),
    cql10r((24, 3, 1, 2), (27, 3, 1, 5, 1, 0), 0x82, (0, 0, 0x804), 8, (4, 2, 0, 0), (0, 2, 3), (0, 0, 0)),
    cql10r((1, 4, 1, 2), (4, 4, 1, 5, 1, 0), 0x96, (0, 0, 0x804), 8, (2, 1, 0, 0), (0, 2, 7), (0, 0, 0)),
];

/// A promotion play-off (stages 4 and 5): one two-legged tie between two clubs, from 15 May.
pub(crate) const ARG_SECOND_PLAYOFF_ROUND: EngCcCupCupRound = cql10r((12, 4, 1, 6), (15, 4, 1, 2, 2, 0), 0, (0, 0x200, 0x804), 6, (2, 1, 2, 0), (0, 2, 4), (0, 0, 0));

/// The first phase: 25 rounds (date, TV slots).
pub(crate) const ARG_SECOND_FIRST_PHASE_ROUNDS: [FraThirdLeagueRound; 25] = [
    (7, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 0: 7 Aug
    (14, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 1: 14 Aug
    (21, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 2: 21 Aug
    (24, 7, 0, 1, 2, &[(-1, -1, -1)]), // 3: 24 Aug
    (28, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 4: 28 Aug
    (4, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 5: 4 Sep
    (11, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 6: 11 Sep
    (14, 8, 0, 1, 2, &[(-1, -1, -1)]), // 7: 14 Sep
    (18, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 8: 18 Sep
    (25, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 9: 25 Sep
    (29, 8, 0, 1, 2, &[(-1, -1, -1)]), // 10: 29 Sep
    (2, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 11: 2 Oct
    (9, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 12: 9 Oct
    (12, 9, 0, 1, 2, &[(-1, -1, -1)]), // 13: 12 Oct
    (16, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 14: 16 Oct
    (23, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 15: 23 Oct
    (26, 9, 0, 1, 2, &[(-1, -1, -1)]), // 16: 26 Oct
    (30, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 17: 30 Oct
    (6, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 18: 6 Nov
    (13, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 19: 13 Nov
    (20, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 20: 20 Nov
    (27, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 21: 27 Nov
    (4, 11, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 22: 4 Dec
    (11, 11, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 23: 11 Dec
    (18, 11, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 24: 18 Dec
];

/// The zones: 14 rounds (date, TV slots).
pub(crate) const ARG_SECOND_ZONE_ROUNDS: [FraThirdLeagueRound; 14] = [
    (2, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 0: 2 Feb (+1 year)
    (9, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 1: 9 Feb (+1 year)
    (12, 1, 1, 1, 2, &[(-1, -1, -1)]), // 2: 12 Feb (+1 year)
    (16, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 3: 16 Feb (+1 year)
    (23, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 4: 23 Feb (+1 year)
    (2, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 5: 2 Mar (+1 year)
    (9, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 6: 9 Mar (+1 year)
    (12, 2, 1, 1, 2, &[(-1, -1, -1)]), // 7: 12 Mar (+1 year)
    (16, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 8: 16 Mar (+1 year)
    (23, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 9: 23 Mar (+1 year)
    (30, 2, 1, 5, 1, &[(-1, -1, -1)]), // 10: 30 Mar (+1 year)
    (2, 3, 1, 1, 2, &[(-1, -1, -1)]), // 11: 2 Apr (+1 year)
    (6, 3, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 12: 6 Apr (+1 year)
    (13, 3, 1, 5, 1, &[(-1, -1, -1)]), // 13: 13 Apr (+1 year)
];

// ---------- cx08_8: the Argentine Second Division table, rules and turnover (arg_second.cpp) ----------

/// The fixed 25th club of the Argentine Second Division (Huracán de Tres Arroyos), added when only 24 clubs match.
const ARG_SECOND_FIXED_CLUB: usize = 0x9d020c;

/// The clubs of the Argentine Second Division table, in database order: those with a division (`club::DIVISION`) whose
/// id is that of `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION` and with a `club::RESERVE_DIVISION`, up to `n`.
unsafe fn arg_second_division_clubs(n: usize) -> Vec<usize> {
    let mut v = Vec::new();
    let mut i: i16 = 0;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 && v.len() < n {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if division != 0 && read_usize(club.addr() + club::RESERVE_DIVISION) != 0 && read_usize(division) == read_usize(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION) {
            v.push(club.addr());
        }
        i += 1;
    }
    v
}

/// Rule: the Argentine Second Division (Nacional B) has 25 clubs; when only 24 are found, Huracán de Tres Arroyos is put
/// into the division as the 25th; no prize fund (prize mode 2).
///
/// `ArgSecond::fill_league_table()`: `league::CLUB_COUNT` = 25, the table (`exe::crt_malloc` of 25 × 0x3b; none: the
/// arg_second.cpp box of line 0x247 and 0) with `arg_second_division_clubs` in order (League::init_table_row
/// `exe::league_init_table_row`(row, club, 0, 0)). With exactly 24: the fixed club (`club_at` of the id at
/// `ARG_SECOND_FIXED_CLUB`) whose division is not this competition's record gets it (`club::DIVISION`) and the row 24,
/// and the count becomes 25. Not full: 0. Full: `league::PRIZE_FUND` = 0, `league::PRIZE_MODE` = 2 and 1.
/// Original: `ArgSecond::fill_league_table` (0x407cd0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_fill_league_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x19);
    let t = exe::crt_malloc(0x19 * 0x3b);
    this.set_table(t);
    if t == 0 {
        show_error_at(ARG_SECOND_FILE, 0x247);
        return 0;
    }
    let clubs = arg_second_division_clubs(0x19);
    for (k, &club) in clubs.iter().enumerate() {
        exe::league_init_table_row(this, k as u32, club, 0, 0);
    }
    let mut n = clubs.len() as i16;
    if n == 0x18 {
        let fixed = club_at(read_i32(ARG_SECOND_FIXED_CLUB) as isize);
        if fixed.division().addr() != this.competition().addr() {
            covered!("cx08_8 argentine second fixed club");
            write_usize(fixed.addr() + club::DIVISION, this.competition().addr());
            exe::league_init_table_row(this, 0x18, fixed, 0, 0);
            n = 0x19;
        }
    }
    if n != this.club_count() {
        return 0;
    }
    covered!("cx08_8 argentine second full table");
    this.set_prize_fund(0);
    this.set_prize_mode(2);
    1
}

/// Comparer for `arg_second_fill_league_table`: only the original runs (it allocates the table and may move the fixed
/// club), against the plan made beforehand (`arg_second_division_clubs`, the fixed club as the 25th when 24 match and it
/// is not in the division); the return, the count and the rows must match it.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_fill_league_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_SECOND_FILL_LEAGUE_TABLE);
    let l = League(this);
    let mut plan = arg_second_division_clubs(0x19);
    let fixed = club_at(read_i32(ARG_SECOND_FIXED_CLUB) as isize);
    if plan.len() == 0x18 && fixed.division().addr() != l.competition().addr() {
        plan.push(fixed.addr());
    }
    let r = o(this);
    let rows: Vec<usize> = if l.table() != 0 { (0..plan.len()).map(|k| read_usize(l.table() + k * 0x3b)).collect() } else { Vec::new() };
    let ok = r == (plan.len() == 0x19) as u32 && l.club_count() == 0x19 && rows == plan && (r == 0 || l.prize_mode() == 2);
    SCOREBOARD.record(ok, || format!("arg_second_fill_league_table({:#x}) returned {} plan {:x?} rows {:x?}", this, r, plan, rows));
    r
}

/// Sets up the rules of the Argentine Second Division: a single round, 3 points for a win and 1 for a draw, category
/// 2; one club promoted directly, no play-off or relegation places (relegation goes by the averages); above:
/// `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`; below: none; tie-breaker codes 1, 2, 3, 0; rule bits 3; 5 substitutes
/// named and 3 substitutions; then builds the main-stage round table through virtual +0x3c into `league::ROUND_DATES`
/// (`fra_first_apply_league_rules`). Returns 1.
/// Original: `ArgSecond::set_up_rules` (0x407e50, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_set_up_rules(this: usize) -> u32 {
    covered!("cx08_8 argentine second rules");
    fra_first_apply_league_rules(League(this), &arg_second_rules())
}

/// Comparer for `arg_second_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_SECOND_SET_UP_RULES);
    compare_nation_league_rules("arg_second_set_up_rules", League(this), arg_second_rules(), || o(this), || arg_second_set_up_rules(this))
}

/// The rule writes of the Argentine Second Division (offset, size, value), in the original's order.
pub(crate) unsafe fn arg_second_rules() -> Vec<(usize, u8, u32)> {
    vec![(league::LEGS, 2, 1), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::MATCH_RULES, 2, 0),
         (league::ROUND_DRAW_RULES, 2, 0), (league::CLUB_SIDES, 1, 1), (league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3),
         (league::TIEBREAKS + 3, 1, 0), (league::PROMOTED_COUNT, 1, 1), (league::PROMOTION_PLAYOFF_COUNT, 1, 0), (league::RELEGATION_PLAYOFF_COUNT, 1, 0),
         (league::RELEGATED_COUNT, 1, 0), (league::LEAGUE_FLAGS, 2, 3), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
         (league::UPPER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) as u32), (league::LOWER_DIVISION_ID, 4, 0xffff_ffff),
         (league::SUBSTITUTES_NAMED, 1, 5)]
}

/// Rule: the Argentine Second Division turnover (called by the Premier Division's): the season reopened and rebuilt like
/// the Belgian Second Division's (`rebuild_season` with ArgSecond::fill_league_table at 0x407cd0 and the boxes of
/// arg_second.cpp at lines 0x2ba, 0x2c1, 0x2c7, 0x2ce; then `set_expectations_and_renew_officials`). After a box: 0.
/// Original: `ArgSecond::start_new_season` (0x407f00, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x407cd0, ARG_SECOND_FILE, [0x2ba, 0x2c1, 0x2c7, 0x2ce], 1) {
        return 0;
    }
    covered!("cx08_8 argentine second turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `arg_second_start_new_season`: only the original runs; the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_SECOND_START_NEW_SEASON);
    compare_state_league_new_season("arg_second_start_new_season", League(this), || o(this))
}

// ---------- cx08_9: the Argentine Second Division stages and its three zones (arg_second.cpp) ----------

/// The League_Stage slot the Argentine Second Division asks before its promotion cup: the Premier Division's first
/// stage must be over (slot 0xc, Comp::all_stages_complete in the League vtable) [inference: the al it returns].
const STAGE_COMPLETE_SLOT: usize = 0xc;

/// Rule: the Argentine Second Division moves through its stages: the three zones after the first phase (stage 0), the
/// promotion cup after the zones (stage 3, only once the Premier Division's Clausura is over) and the promotion
/// play-offs (stage 4).
///
/// `ArgSecond::advance_stage()`: at the last stage (`league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1, signed) the
/// arg_second.cpp box of line 0x2eb and nothing else. At stage 3, when the Premier Division's (`G_COMP_OBJECT_TABLE` by
/// `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`) stage 0 answers 0 to `STAGE_COMPLETE_SLOT` (its al), nothing. Otherwise
/// the current stage + 1 and, by the new stage, 0: ArgSecond::create_zone_stages (0x4081b0), 3:
/// ArgSecond::create_promotion_cup_stage (0x408630), 4: ArgSecond::create_promotion_playoffs (0x408910) (thiscall, ret
/// 0, through their detours).
/// Original: `ArgSecond::advance_stage` (0x4080c0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(ARG_SECOND_FILE, 0x2eb);
    }
    if stage == 3 {
        let first = read_usize(League(comp_by_global(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION)).stages());
        let done: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(first) + STAGE_COMPLETE_SLOT));
        if done(first) as u8 == 0 {
            return;
        }
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    covered!("cx08_9 argentine second next stage");
    match stage {
        0 => call_on_league(0x4081b0, l),
        3 => call_on_league(0x408630, l),
        4 => call_on_league(0x408910, l),
        _ => {}
    }
}

/// Comparer for `arg_second_advance_stage`: only the original (it may build stages); afterwards the current stage
/// must be the same (at the last stage, or waiting at 3) or one more.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_ADVANCE_STAGE)(this);
    let after = l.current_stage() as i32;
    SCOREBOARD.record(after == before || after == before + 1, || format!("arg_second_advance_stage({:#x}) before={} after={}", this, before, after));
}

/// The first-phase table rows of each of the three zones (row 0, the first-phase winner, is in none).
const ARG_SECOND_ZONE_ROWS: [[usize; 8]; 3] = [[1, 10, 11, 12, 13, 14, 15, 24], [2, 7, 8, 9, 16, 17, 18, 23], [3, 4, 5, 6, 19, 20, 21, 22]];

/// Rule: after the first phase the 24 Argentine Second Division clubs below the leader are split into three zones of
/// eight by their place (zone A 2nd, 11th to 16th and 25th; zone B 3rd, 8th to 10th, 17th to 19th and 24th; zone C 4th
/// to 7th and 20th to 23rd), each a home-and-away league stage.
///
/// `ArgSecond::create_zone_stages()`: the list (`exe::crt_malloc` of 0x60; none: the arg_second.cpp box of line 0x31b
/// and nothing else) with the clubs of the table rows of `ARG_SECOND_ZONE_ROWS`, zone after zone; then for each zone g:
/// its round table (virtual `comp_vtable::CREATE_SCHEDULE`(g, &rounds, &label, 0)), a League_Stage
/// (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100, thiscall, ret 0x58: this league, 8 clubs, the
/// zone's part of the list, 2 legs, the competition, the table and its count, the win, draw and category bytes, the
/// tie-breaks, the places (1, 0, 0, 0), the year, g, the label, the importance, 1, 0, rule bits 8, −1, prize fund 0 and
/// prize mode 2; 0 without memory) into stage slot g and the round table freed. With all three stages,
/// `league::CURRENT_STAGE` = 2; otherwise the box of line 0x359.
/// Defect of the original: the zone list is never freed (96 bytes every season).
/// Original: `ArgSecond::create_zone_stages` (0x4081b0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_create_zone_stages(this: usize) {
    let this = League(this);
    let list = exe::crt_malloc(0x60);
    if list == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x31b);
    }
    for (g, rows) in ARG_SECOND_ZONE_ROWS.iter().enumerate() {
        for (k, &r) in rows.iter().enumerate() {
            write_usize(list + 0x20 * g + 4 * k, read_usize(this.table() + r * league_table_row::SIZE));
        }
    }
    covered!("cx08_9 argentine zones");
    let places: [u8; 4] = [1, 0, 0, 0];
    let (mut rounds, mut label) = (0i16, 0i16);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    for g in 0..3u32 {
        let table = schedule(this.addr(), g, &mut rounds, &mut label, 0);
        let p = exe::crt_operator_new(0xee);
        let s = if p != 0 {
            ctor(p, this.addr(), 8, list + 0x20 * g as usize, 2, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32,
                this.draw_points() as u32, this.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, this.year() as u16 as u32,
                g, label as u16 as u32, this.importance() as u32, 1, 0, 8, -1, 0, 2)
        } else {
            0
        };
        write_usize(this.stages() + 4 * g as usize, s);
        exe::crt_free(table);
    }
    if (0..3).all(|g| read_usize(this.stages() + 4 * g) != 0) {
        this.set_current_stage(2);
    } else {
        show_error_at(ARG_SECOND_FILE, 0x359);
    }
}

/// Comparer for `arg_second_create_zone_stages`: only the original (it builds the stages); afterwards the three zone
/// stages must hold the clubs of their rows (planned beforehand) and the current stage must be 2.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_zone_stages(this: usize) {
    let l = League(this);
    let plan: Vec<usize> = ARG_SECOND_ZONE_ROWS.iter().flatten().map(|&r| read_usize(l.table() + r * league_table_row::SIZE)).collect();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_CREATE_ZONE_STAGES)(this);
    let mut ok = l.current_stage() == 2;
    for g in 0..3usize {
        let s = League(read_usize(l.stages() + 4 * g));
        ok = ok && !s.is_null() && s.club_count() == 8;
        if ok {
            let mut zone: Vec<usize> = (0..8).map(|k| read_usize(s.table() + k * league_table_row::SIZE)).collect();
            let mut want = plan[8 * g..8 * g + 8].to_vec();
            zone.sort();
            want.sort();
            ok = zone == want;
        }
    }
    SCOREBOARD.record(ok, || format!("arg_second_create_zone_stages({:#x}): current {}", this, l.current_stage() as i32));
}

// ---------- cx08_12: the Argentine Second Division predicted positions and club progress (arg_second.cpp) ----------

/// The predicted place of each of the 25 Argentine Second Division clubs by strength: the strongest 1, then shared
/// places in threes (and the fifth alone at 4).
const ARG_SECOND_PREDICTED: [u32; 25] = [1, 2, 2, 2, 4, 6, 6, 8, 8, 8, 0xb, 0xb, 0xb, 0xe, 0xe, 0xe, 0x11, 0x11, 0x11, 0x14, 0x14, 0x14, 0x17, 0x17, 0x17];

/// Rule: the Argentine Second Division's predicted positions: the 25 clubs sorted by strength get the places 1, 2, 2,
/// 2, 4, 6, 6, 8, 8, 8 and then threes at 11, 14, 17, 20 and 23.
///
/// `ArgSecond::set_predicted_positions()`: without statistics (`league::COMP_STATS`) the arg_second.cpp box of line
/// 0x79e and nothing else; the list (`exe::crt_malloc` of 0x64; none: the box of line 0x7a6) with the table's clubs in
/// row order (`league::CLUB_COUNT`), sorted (`exe::comp_util_sort_clubs_by_strength`(list, 25)); each of the 25 gets its
/// place of `ARG_SECOND_PREDICTED` (Comp_Stats::set_club_final_position `exe::comp_stats_set_club_final_position`);
/// the list freed.
/// Original: `ArgSecond::set_predicted_positions` (0x409fe0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x79e);
    }
    let list = exe::crt_malloc(0x64);
    if list == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x7a6);
    }
    let mut k: i16 = 0;
    while k < l.club_count() {
        write_usize(list + 4 * k as usize, read_usize(l.table() + k as usize * league_table_row::SIZE));
        k += 1;
    }
    exe::comp_util_sort_clubs_by_strength(list, 0x19);
    covered!("cx08_12 argentine second predicted positions");
    for (k, &place) in ARG_SECOND_PREDICTED.iter().enumerate() {
        exe::comp_stats_set_club_final_position(l.comp_stats(), read_usize(list + 4 * k), place);
    }
    exe::crt_free(list);
}

/// The predicted position (`comp_stats_club::FINAL_POSITION`) of each club of the table in the statistics, 0 without
/// an entry.
unsafe fn table_predicted_positions(l: League) -> Vec<u8> {
    (0..l.club_count().max(0) as usize).map(|k| {
        let e = exe::comp_stats_find_club_entry(l.comp_stats(), read_usize(l.table() + k * league_table_row::SIZE));
        if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 }
    }).collect()
}

/// Comparer for `arg_second_set_predicted_positions`: the original runs, then the copy writes again over it; each
/// club's predicted position must come out the same.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_SET_PREDICTED_POSITIONS);
    let l = League(this);
    o(this);
    if l.comp_stats() == 0 || l.table() == 0 {
        return;
    }
    let original = table_predicted_positions(l);
    arg_second_set_predicted_positions(this);
    let copy = table_predicted_positions(l);
    SCOREBOARD.record(copy == original, || format!("arg_second_set_predicted_positions({:#x}): copy {:?} original {:?}", this, copy, original));
}

/// Rule: the Argentine Second Division progress codes: in the first phase and the zones (stages 0 to 2) each code is
/// multiplied by three (a byte); in the promotion cup (stage 3) the best code is 1 and the current and worst codes 1,
/// 2, 3, 4 become 1, 2, 5, 8; elsewhere as they come.
///
/// `ArgSecond::set_club_progress(club, stage, current, best, worst)`: the club's entry (`exe::comp_stats_find_club_entry`,
/// unchecked); the stage byte (signed) 0 to 2: × 3; 3: best = 1 and the jump tables 0x40a334 (current) and 0x40a324
/// (worst) for codes 1 to 4; below 0 or above 3, as they come. The bytes go to `comp_stats_club::CURRENT_POSITION`,
/// `BEST_POSITION` and `WORST_POSITION`.
/// Original: `ArgSecond::set_club_progress` (0x40a240, arg_second.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn arg_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    let cup = |v: u8| if (1..=4).contains(&v) { [1, 2, 5, 8][v as usize - 1] } else { v };
    match stage as u8 as i8 {
        0..=2 => {
            covered!("cx08_12 argentine second phase progress");
            (c, b, w) = (c.wrapping_mul(3), b.wrapping_mul(3), w.wrapping_mul(3));
        }
        3 => {
            covered!("cx08_12 argentine second cup progress");
            (c, b, w) = (cup(c), 1, cup(w));
        }
        _ => {}
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `arg_second_set_club_progress`: side by side on the 3 bytes (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ARG_SECOND_SET_CLUB_PROGRESS);
    compare_group_championship_progress("arg_second_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || arg_second_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx12_14: the Korean league schedule and table (kor_league.cpp) ----------

/// The K League schedule: only stage −1 (the byte; otherwise 0 with nothing written): `*out` (when given) = 1,
/// `*rounds` = 27, `*extra` = 0 and the table (`exe::crt_malloc` of 27 × 0x41; out of memory, the error box at line
/// 0xa1 of kor_league.cpp and 0) with `KOREAN_LEAGUE_2002` when the league's year is 2002 (the original passes the
/// literal 2002 as the year of round 0 there, the same value) and `KOREAN_LEAGUE_ROUNDS` otherwise
/// (`fra_third_write_league_rounds`). Returns the table.
/// Original: `KorLeague::create_schedule` (0x66b130, kor_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn kor_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    let this = League(this);
    if !out.is_null() {
        *out = 1;
    }
    *rounds = 0x1b;
    *extra = 0;
    let t = exe::crt_malloc(0x6db);
    if t == 0 {
        show_error_at(0x9eb120, 0xa1);
        return 0;
    }
    covered!("cx12_14 korean schedule");
    let table: &[FraThirdLeagueRound] = if this.year() == 0x7d2 { &KOREAN_LEAGUE_2002 } else { &KOREAN_LEAGUE_ROUNDS }; // cx12_14: the 2002 dates
    fra_third_write_league_rounds(t, this.year() as u16 as u32, 0, table);
    t
}

/// The K League table: 10 clubs (`league::CLUB_COUNT`), the table allocated (`exe::crt_malloc` of 10 × 0x3b; out of
/// memory, the error box at line 0x1a1 of kor_league.cpp and 0); every club of the database (`G_CLUB_COUNT`, re-read
/// each turn) whose `club::DIVISION` is this league's competition record (the pointer, not the id) takes the next row
/// (`exe::league_init_table_row`(row, club, 0, 0)) until the ten rows are full; with fewer, 0. Full: the prize fund for
/// a 10,000 share per place (`set_prize_fund`: `league::PRIZE_FUND`, `league::PRIZE_MODE` = 1) and 1.
/// Original: `KorLeague::create_table` (0x66bba0, kor_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0xa);
    let t = exe::crt_malloc(0x24e);
    this.set_table(t);
    if t == 0 {
        show_error_at(0x9eb120, 0x1a1);
        return 0;
    }
    let mut rows = 0u8;
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        let club = club_at(k as isize);
        let division = club.division().addr();
        if division != 0 && division == this.competition().addr() {
            exe::league_init_table_row(this, rows as u32, club, 0, 0);
            rows = rows.wrapping_add(1);
            if rows as i8 as i16 == this.club_count() {
                break;
            }
        }
        k += 1;
    }
    if rows as i8 as i16 != this.club_count() {
        return 0;
    }
    covered!("cx12_14 korean table");
    set_prize_fund(this, 0x2710); // cx12_14: the Korean quota
    1
}

/// Comparer for `kor_league_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_KOR_LEAGUE_CREATE_SCHEDULE);
    compare_c1_schedule("kor_league_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| kor_league_create_schedule(this, stage, r, e, l))
}

/// Comparer for `kor_league_create_table`: only the original runs (it allocates), against the plan
/// (`compare_japanese_table` with the Korean league's key, no clearing, the 10,000 share).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_CREATE_TABLE);
    compare_japanese_table("kor_league_create_table", League(this), 0xa, KEY_CLUB_COMP_KOREAN_LEAGUE, false, 0x2710, || o(this))
}

/// The K League rounds of the 2002 season: 28 July to 27 October.
pub(crate) const KOREAN_LEAGUE_2002: [FraThirdLeagueRound; 27] = [
    (28, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 28 jul
    (1, 7, 0, 2, 2, &[(-1, -1, -1)]), // 1: 1 aug
    (4, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 4 aug
    (8, 7, 0, 2, 2, &[(-1, -1, -1)]), // 3: 8 aug
    (11, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 11 aug
    (15, 7, 0, 2, 2, &[(-1, -1, -1)]), // 5: 15 aug
    (18, 7, 0, 5, 1, &[(-1, -1, -1)]), // 6: 18 aug
    (22, 7, 0, 2, 2, &[(-1, -1, -1)]), // 7: 22 aug
    (25, 7, 0, 5, 1, &[(-1, -1, -1)]), // 8: 25 aug
    (29, 7, 0, 2, 2, &[(-1, -1, -1)]), // 9: 29 aug
    (1, 8, 0, 5, 1, &[(-1, -1, -1)]), // 10: 1 sep
    (4, 8, 0, 2, 2, &[(-1, -1, -1)]), // 11: 4 sep
    (8, 8, 0, 5, 1, &[(-1, -1, -1)]), // 12: 8 sep
    (12, 8, 0, 2, 2, &[(-1, -1, -1)]), // 13: 12 sep
    (15, 8, 0, 5, 1, &[(-1, -1, -1)]), // 14: 15 sep
    (19, 8, 0, 2, 2, &[(-1, -1, -1)]), // 15: 19 sep
    (22, 8, 0, 5, 1, &[(-1, -1, -1)]), // 16: 22 sep
    (26, 8, 0, 2, 2, &[(-1, -1, -1)]), // 17: 26 sep
    (29, 8, 0, 5, 2, &[(-1, -1, -1)]), // 18: 29 sep
    (3, 9, 0, 2, 1, &[(-1, -1, -1)]), // 19: 3 oct
    (6, 9, 0, 5, 2, &[(-1, -1, -1)]), // 20: 6 oct
    (10, 9, 0, 2, 1, &[(-1, -1, -1)]), // 21: 10 oct
    (13, 9, 0, 5, 2, &[(-1, -1, -1)]), // 22: 13 oct
    (17, 9, 0, 2, 1, &[(-1, -1, -1)]), // 23: 17 oct
    (20, 9, 0, 5, 2, &[(-1, -1, -1)]), // 24: 20 oct
    (24, 9, 0, 2, 1, &[(-1, -1, -1)]), // 25: 24 oct
    (27, 9, 0, 5, 2, &[(-1, -1, -1)]), // 26: 27 oct
];

/// The K League rounds of any other season: 16 June to 27 October.
pub(crate) const KOREAN_LEAGUE_ROUNDS: [FraThirdLeagueRound; 27] = [
    (16, 5, 0, 5, 1, &[(-1, -1, -1)]), // 0: 16 jun
    (20, 5, 0, 2, 2, &[(-1, -1, -1)]), // 1: 20 jun
    (23, 5, 0, 5, 1, &[(-1, -1, -1)]), // 2: 23 jun
    (27, 5, 0, 2, 2, &[(-1, -1, -1)]), // 3: 27 jun
    (30, 5, 0, 5, 1, &[(-1, -1, -1)]), // 4: 30 jun
    (7, 6, 0, 5, 1, &[(-1, -1, -1)]), // 5: 7 jul
    (11, 6, 0, 2, 2, &[(-1, -1, -1)]), // 6: 11 jul
    (14, 6, 0, 5, 2, &[(-1, -1, -1)]), // 7: 14 jul
    (21, 6, 0, 5, 1, &[(-1, -1, -1)]), // 8: 21 jul
    (25, 6, 0, 2, 2, &[(-1, -1, -1)]), // 9: 25 jul
    (28, 6, 0, 5, 1, &[(-1, -1, -1)]), // 10: 28 jul
    (1, 7, 0, 2, 2, &[(-1, -1, -1)]), // 11: 1 aug
    (18, 7, 0, 5, 1, &[(-1, -1, -1)]), // 12: 18 aug
    (22, 7, 0, 2, 2, &[(-1, -1, -1)]), // 13: 22 aug
    (25, 7, 0, 5, 1, &[(-1, -1, -1)]), // 14: 25 aug
    (29, 7, 0, 2, 2, &[(-1, -1, -1)]), // 15: 29 aug
    (1, 8, 0, 5, 1, &[(-1, -1, -1)]), // 16: 1 sep
    (5, 8, 0, 2, 2, &[(-1, -1, -1)]), // 17: 5 sep
    (8, 8, 0, 5, 2, &[(-1, -1, -1)]), // 18: 8 sep
    (19, 8, 0, 2, 1, &[(-1, -1, -1)]), // 19: 19 sep
    (22, 8, 0, 5, 2, &[(-1, -1, -1)]), // 20: 22 sep
    (26, 8, 0, 2, 1, &[(-1, -1, -1)]), // 21: 26 sep
    (13, 9, 0, 5, 2, &[(-1, -1, -1)]), // 22: 13 oct
    (17, 9, 0, 2, 1, &[(-1, -1, -1)]), // 23: 17 oct
    (20, 9, 0, 5, 2, &[(-1, -1, -1)]), // 24: 20 oct
    (24, 9, 0, 2, 1, &[(-1, -1, -1)]), // 25: 24 oct
    (27, 9, 0, 5, 2, &[(-1, -1, -1)]), // 26: 27 oct
];

// ---------- sbH_1: the Argentine Second Division promotion cup and promotion play-offs (arg_second.cpp) ----------

/// The season column (a signed byte, 0..3) the by-season order of the averages rows compares
/// (`comp_compare_average_rows_by_season`, 0x48f450); the Argentine Second Division sets it to 2, the season being
/// played.
const ARG_AVERAGE_SORT_SEASON: usize = 0xadae04;
/// The qsort orders of the averages rows: by the points average (`comp_compare_average_rows`) and by the points of
/// one season (`comp_compare_average_rows_by_season`).
const ORDER_AVERAGE_ROWS: usize = 0x48f410;
const ORDER_AVERAGE_ROWS_BY_SEASON: usize = 0x48f450;
/// The last club the Argentine Second Division relegated by averages (a club pointer at League +0xee) [inference: only
/// written here].
const ARG_SECOND_RELEGATED_CLUB: usize = 0xee;

/// A knockout stage of a league: the round table of stage `stage` (virtual `comp_vtable::CREATE_SCHEDULE`(stage,
/// &rounds, &extra, 0), thiscall, ret 0x10) and the Cup_Stage (`exe::crt_operator_new`(0xb2); Cup_Stage::Cup_Stage
/// `FN_CUP_STAGE_CUP_STAGE`, thiscall, ret 0x3c: the league, `clubs`, the list, the rounds, the competition, the round
/// table, the year, `stage`, 1, the extra, 0x14, `flag`, 0, 0, no seeds; the original pushes the rounds, the extra and
/// the year with leftovers above the word, which the constructor does not read). Returns the stage (0 when the new
/// failed) and the round table; the caller stores the stage and frees the table.
pub(crate) unsafe fn league_knockout_stage(l: League, stage: u32, clubs: u32, list: usize, flag: u32) -> (usize, usize) {
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(l.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(l.addr(), stage, &mut rounds, &mut extra, 0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let p = exe::crt_operator_new(0xb2);
    let built = if p != 0 {
        construct(p, l.addr(), clubs, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, stage, 1, extra as u16 as u32, 0x14, flag, 0, 0, 0)
    } else {
        0
    };
    (built, table)
}

/// Sorts the averages rows of an Argentine league (`exe::crt_qsort`(rows, `ARG_AVERAGE_COUNT`, `ARG_AVERAGE_ROW_SIZE`,
/// `order`), cdecl).
unsafe fn sort_average_rows(l: League, order: usize) {
    exe::crt_qsort(read_usize(l.addr() + ARG_AVERAGES), this_average_count(l) as u32, ARG_AVERAGE_ROW_SIZE as u32, order);
}

/// A copy of the averages rows of an Argentine league in the by-season order of season 2 (for the comparers: the
/// league's own rows are left as they are).
unsafe fn average_rows_by_season(l: League) -> Vec<u8> {
    let n = this_average_count(l).max(0) as usize;
    let mut rows = vec![0u8; n * ARG_AVERAGE_ROW_SIZE];
    core::ptr::copy_nonoverlapping(read_usize(l.addr() + ARG_AVERAGES) as *const u8, rows.as_mut_ptr(), rows.len());
    write_u8(ARG_AVERAGE_SORT_SEASON, 2);
    exe::crt_qsort(rows.as_mut_ptr() as usize, n as u32, ARG_AVERAGE_ROW_SIZE as u32, ORDER_AVERAGE_ROWS_BY_SEASON);
    rows
}

/// Relegates the two Argentine Second Division clubs with the lowest averages: from the last averages row up (row
/// `ARG_AVERAGE_COUNT` − k − 1, for k below `league::CLUB_COUNT`), a club whose row in this league's table
/// (`exe::league_find_club_row`(this, club, 0)) is not yet status 3 gets status 3, its progress (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`(club, −2, 0x1e, 0x1e, 0x1e)), `ARG_SECOND_RELEGATED_CLUB` and the announcement
/// (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS`(club, 3, −1, 0, 0)); it stops after two. The club of a row is taken by
/// its id unchecked (`club_at`, as the original).
unsafe fn relegate_by_averages(l: League) {
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(l.addr()) + comp_vtable::SET_CLUB_PROGRESS));
    let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(l.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
    let mut relegated = 0;
    let mut k: i16 = 0;
    while k < l.club_count() && relegated < 2 {
        let club = club_at(arg_average_row_club(l, this_average_count(l) - k as i32 - 1) as isize).addr();
        let row = exe::league_find_club_row(l.addr(), club, 0);
        if row != 0 && LeagueTableRow(row).status() != 3 {
            covered!("sbH_1 argentine second division relegated by averages");
            LeagueTableRow(row).set_status(3);
            relegated += 1;
            progress(l.addr(), club, 0xffff_fffe, 0x1e, 0x1e, 0x1e);
            write_usize(l.addr() + ARG_SECOND_RELEGATED_CLUB, club);
            announce(l.addr(), club, 3, 0xffff_ffff, 0, 0);
        }
        k += 1;
    }
}

/// The eight clubs of the Argentine Second Division promotion cup: the leaders of the three zones (the first table
/// row of stages 0, 1 and 2) in slots 0, 2 and 4, then the free slots filled in the order of the averages rows `rows`
/// (`count` rows; the caller sorts them by this season's points) with the clubs not yet in the list, skipping the club
/// at the top of the Second Division's own table; it stops at the first club with no free slot left.
unsafe fn promotion_cup_clubs(l: League, rows: usize, count: i32) -> [usize; 8] {
    let mut clubs = [0usize; 8];
    for zone in 0..3 {
        clubs[2 * zone] = LeagueTableRow(League(read_usize(l.stages() + 4 * zone)).table()).club() as usize;
    }
    let leader = read_i32(LeagueTableRow(l.table()).club() as usize);
    for k in 0..count.max(0) as usize {
        let id = read_i32(rows + k * ARG_AVERAGE_ROW_SIZE);
        if id == leader || clubs.iter().any(|&c| c != 0 && read_i32(c) == id) {
            continue;
        }
        match clubs.iter().position(|&c| c == 0) {
            Some(free) => clubs[free] = club_at(id as isize).addr(),
            None => break,
        }
    }
    clubs
}

/// Rule: at the end of the Argentine Second Division the two clubs with the lowest points average go down, and the
/// promotion cup is drawn: the three zone winners and the five best clubs of the season's points (the table leader,
/// promoted directly, left out).
///
/// `ArgSecond::create_promotion_cup_stage()`: the averages up to date (`update_relegation_averages_virtual`(0));
/// `relegate_by_averages`; `ARG_AVERAGE_SORT_SEASON` = 2 and the rows sorted by season, the eight clubs
/// (`promotion_cup_clubs`), the rows sorted back by the average; the stage (`league_knockout_stage`(3, 8 clubs, flag 1))
/// into stage slot 3. Without a stage: the arg_second.cpp box of line 0x3e3 (the round table is not freed: a leak of
/// the original). With one: Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)), the round table freed and
/// `league::CURRENT_STAGE` = 3.
/// Original: `ArgSecond::create_promotion_cup_stage` (0x408630, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_create_promotion_cup_stage(this: usize) {
    let l = League(this);
    update_relegation_averages_virtual(l, 0);
    relegate_by_averages(l);
    write_u8(ARG_AVERAGE_SORT_SEASON, 2);
    sort_average_rows(l, ORDER_AVERAGE_ROWS_BY_SEASON);
    let clubs = promotion_cup_clubs(l, read_usize(l.addr() + ARG_AVERAGES), this_average_count(l));
    sort_average_rows(l, ORDER_AVERAGE_ROWS);
    let (stage, table) = league_knockout_stage(l, 3, 8, clubs.as_ptr() as usize, 1);
    write_usize(l.stages() + 4 * 3, stage);
    if stage == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x3e3);
    }
    covered!("sbH_1 argentine second division promotion cup");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(3);
}

/// The club of the first team of the cup stage `cup` (its `cup::TEAM_COUNT` entries of 6 bytes) whose
/// `cup_team_entry::STATUS` passes `wanted`.
unsafe fn cup_team_with_status(cup: Cup, wanted: impl Fn(u8) -> bool) -> Option<usize> {
    let teams = cup.team_table();
    (0..cup.team_count().max(0) as usize).map(|k| teams + 6 * k).find(|&e| wanted(read_u8(e + cup_team_entry::STATUS))).map(|e| read_usize(e + cup_team_entry::CLUB))
}

/// The Second Division club of the second promotion play-off: the first club, in the order of the averages rows `rows`
/// (`count` rows, sorted by this season's points), that played the promotion cup `cup` and whose outcome there
/// (`cup_team_entry::STATUS`) is neither 1 nor 2.
unsafe fn second_playoff_club(cup: Cup, rows: usize, count: i32) -> Option<usize> {
    let teams = cup.team_table();
    for k in 0..count.max(0) as usize {
        let id = read_i32(rows + k * ARG_AVERAGE_ROW_SIZE);
        for e in (0..cup.team_count().max(0) as usize).map(|j| teams + 6 * j) {
            let club = read_usize(e + cup_team_entry::CLUB);
            if read_i32(club) == id && !matches!(read_u8(e + cup_team_entry::STATUS), 1 | 2) {
                return Some(club);
            }
        }
    }
    None
}

/// The club of averages row `k` of the Argentine Premier Division (taken by its id unchecked, as the original).
unsafe fn premier_average_club(k: i32) -> usize {
    club_at(arg_average_row_club(League(comp_object_of_key(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION)), k) as isize).addr()
}

/// Rule: the two promotion play-offs of the Argentine Second Division against the Premier Division: the club 18th in
/// the Premier Division averages meets the promotion cup's club with outcome 2; the 17th meets the best club of the
/// season's points that played the cup with any other outcome but 1.
///
/// `ArgSecond::create_promotion_playoffs()`: the pair (`exe::crt_malloc`(8); none: the arg_second.cpp box of line
/// 0x407); the Premier Division (the object of [`KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`]) averages up to date
/// (`update_relegation_averages_virtual`(0)); pair[0] = the club of its averages row 17, pair[1] = the first team of
/// the promotion cup (stage 3) with status 2 (none: left as the malloc gave it, a defect of the original); stage 4
/// (`league_knockout_stage`(4, 2 clubs, flag 1)) into slot 4; without it the box of line 0x42b (the pair and the round
/// table not freed); with it Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)) and the table freed. Then pair[0] =
/// the club of row 16; `ARG_AVERAGE_SORT_SEASON` = 2 and this league's rows sorted by season; pair[1] =
/// `second_playoff_club` (none: as it was); the rows sorted back by the average; stage 5 into slot 5 (without it the box
/// of line 0x46a); Cup::set_up_round, the table and the pair freed and `league::CURRENT_STAGE` = 5.
/// Original: `ArgSecond::create_promotion_playoffs` (0x408910, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_create_promotion_playoffs(this: usize) {
    let l = League(this);
    let cup = Cup(read_usize(l.stages() + 4 * 3));
    let pair = exe::crt_malloc(8);
    if pair == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x407);
    }
    update_relegation_averages_virtual(League(comp_object_of_key(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION)), 0);
    write_usize(pair, premier_average_club(17));
    if let Some(club) = cup_team_with_status(cup, |s| s == 2) {
        write_usize(pair + 4, club);
    }
    let (stage, table) = league_knockout_stage(l, 4, 2, pair, 1);
    write_usize(l.stages() + 4 * 4, stage);
    if stage == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x42b);
    }
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    write_usize(pair, premier_average_club(16));
    write_u8(ARG_AVERAGE_SORT_SEASON, 2);
    sort_average_rows(l, ORDER_AVERAGE_ROWS_BY_SEASON);
    if let Some(club) = second_playoff_club(cup, read_usize(l.addr() + ARG_AVERAGES), this_average_count(l)) {
        write_usize(pair + 4, club);
    }
    sort_average_rows(l, ORDER_AVERAGE_ROWS);
    let (stage, table) = league_knockout_stage(l, 5, 2, pair, 1);
    write_usize(l.stages() + 4 * 5, stage);
    if stage == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x46a);
    }
    covered!("sbH_1 argentine second division promotion play-offs");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    exe::crt_free(pair);
    l.set_current_stage(5);
}

/// The clubs of the first `n` entries of a cup stage's team table, sorted (the order the constructor keeps is not
/// relied on).
unsafe fn cup_stage_clubs(stage: usize, n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).map(|k| read_usize(Cup(stage).team_table() + 6 * k + cup_team_entry::CLUB)).collect();
    v.sort();
    v
}

/// Comparer for `arg_second_create_promotion_cup_stage`: only the original (it relegates, announces and builds the
/// stage); afterwards stage 3 must exist and be the current one, with the copy's eight clubs (`promotion_cup_clubs` on
/// the rows sorted by season, worked out after).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_promotion_cup_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_CREATE_PROMOTION_CUP_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 3);
    let rows = average_rows_by_season(l);
    let mut plan = promotion_cup_clubs(l, rows.as_ptr() as usize, this_average_count(l)).to_vec();
    plan.sort();
    let got = if s != 0 { cup_stage_clubs(s, 8) } else { Vec::new() };
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 3 && got == plan,
        || format!("arg_second_create_promotion_cup_stage({:#x}): stage {:#x}, current {}, clubs {:x?} copy {:x?}", this, s, l.current_stage() as i32, got, plan));
}

/// Comparer for `arg_second_create_promotion_playoffs`: only the original (it builds the stages); afterwards stages 4
/// and 5 must exist, stage 5 be the current one, and each hold the copy's pair (the Premier Division's averages rows 17
/// and 16, the cup's club with outcome 2 and `second_playoff_club`, worked out after).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_promotion_playoffs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_CREATE_PROMOTION_PLAYOFFS)(this);
    let l = League(this);
    let cup = Cup(read_usize(l.stages() + 4 * 3));
    let rows = average_rows_by_season(l);
    let winner = cup_team_with_status(cup, |s| s == 2);
    let mut first = vec![premier_average_club(17), winner.unwrap_or(0)];
    let mut second = vec![premier_average_club(16), second_playoff_club(cup, rows.as_ptr() as usize, this_average_count(l)).or(winner).unwrap_or(0)];
    first.sort();
    second.sort();
    let (s4, s5) = (read_usize(l.stages() + 4 * 4), read_usize(l.stages() + 4 * 5));
    let got = |s: usize| if s != 0 { cup_stage_clubs(s, 2) } else { Vec::new() };
    SCOREBOARD.record(s4 != 0 && s5 != 0 && l.current_stage() as i32 == 5 && got(s4) == first && got(s5) == second,
        || format!("arg_second_create_promotion_playoffs({:#x}): stages {:#x} {:#x}, current {}, clubs {:x?} {:x?} copy {:x?} {:x?}", this, s4, s5, l.current_stage() as i32, got(s4), got(s5), first, second));
}

// ---------- sbD_9: the Argentine Second Division relegation averages (arg_second.cpp) ----------

/// The two seasons before 2001/02 of the Argentine Second Division (Primera B Nacional): the club (its global), the
/// points and games of the older season, then of the newer (the zones of 30, 32 or 34 games, 24 or 26 in the second
/// phase; 0 for a club that did not play it).
const ARG_SECOND_SEEDED_AVERAGES: [(usize, i16, u8, i16, u8); 25] = [
    (0x9d01a4, 0, 0, 71, 32),
    (0x9d01ec, 63, 34, 50, 26),
    (0x9d01e8, 63, 34, 0, 0),
    (0x9d021c, 62, 34, 0, 0),
    (0x9d0208, 55, 34, 44, 26),
    (0x9d01d8, 47, 30, 55, 32),
    (0x9d01d0, 50, 30, 51, 32),
    (0x9d01a8, 49, 30, 50, 32),
    (0x9d00fc, 0, 0, 50, 32),
    (0x9d01b0, 51, 30, 45, 32),
    (0x9d01b8, 40, 30, 50, 32),
    (0x9d00bc, 38, 30, 52, 32),
    (0x9d01dc, 46, 30, 43, 32),
    (0x9d01e0, 43, 30, 44, 32),
    (0x9d0204, 52, 34, 29, 24),
    (0x9d00c0, 41, 30, 43, 32),
    (0x9d00f0, 45, 34, 33, 24),
    (0x9d00b8, 45, 30, 35, 32),
    (0x9d022c, 45, 34, 26, 24),
    (0x9d0228, 50, 34, 20, 24),
    (0x9d01f0, 38, 34, 31, 24),
    (0x9d01c0, 41, 30, 32, 32),
    (0x9d01bc, 29, 30, 43, 32),
    (0x9d0210, 0, 0, 0, 0),
    (0x9d020c, 0, 0, 0, 0),
];

/// Rule: the Argentine Second Division relegation averages start from the real 1999/2000 and 2000/01 seasons of
/// twenty-five clubs; if any club of the table is not in the Second Division in the database, the table starts empty.
///
/// `ArgSecond::init_relegation_averages()`: `ARG_AVERAGE_COUNT` = `league::CLUB_COUNT`; the rows (`exe::crt_calloc`(count,
/// 0x13) into `ARG_AVERAGES`; none: the arg_second.cpp box of line 0x638 and nothing else), each below the count first
/// emptied (id −1, the year `league::YEAR`; the index a signed byte), then the 25 rows of `ARG_SECOND_SEEDED_AVERAGES`
/// (the id at each club's global, the first two season columns, the year) whatever the count. Then each row below the
/// count (read once): the club of its id (`club_at`, unchecked) must have a division (`club::DIVISION`) whose id is that
/// of `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`; at the first that has not, the rows are freed and a new empty table made
/// (`reset_relegation_averages`, the box of line 0x6d1).
/// Defects of the original: with fewer than 25 clubs the seeded rows are written past the block (the copy reserves 25
/// rows: correction, 24/11/2026); a row with id −1 is
/// looked up 0x245 bytes before the club table.
/// Original: `ArgSecond::init_relegation_averages` (0x4093f0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_init_relegation_averages(this: usize) {
    let this = League(this);
    write_i16(this.addr() + ARG_AVERAGE_COUNT, this.club_count());
    // correction of the original (24/11/2026, Lucas): the 25 seeded rows are written whatever the count, past the block
    // with fewer than 25 clubs (a heap overflow); the copy reserves at least 25 rows (docs/DEFEITOS_DO_ORIGINAL.md)
    let rows = exe::crt_calloc((this.club_count() as i32).max(ARG_SECOND_SEEDED_AVERAGES.len() as i32) as u32, ARG_AVERAGE_ROW_SIZE as u32);
    write_usize(this.addr() + ARG_AVERAGES, rows);
    if rows == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x638);
    }
    let row_at = |k: i8| rows.wrapping_add((k as isize as usize).wrapping_mul(ARG_AVERAGE_ROW_SIZE));
    if this_average_count(this) > 0 {
        let mut k: i8 = 0;
        loop {
            write_i32(row_at(k), -1);
            write_i16(row_at(k) + AVERAGE_ROW_YEAR, this.year());
            k = k.wrapping_add(1);
            if k as i32 >= this_average_count(this) {
                break;
            }
        }
    }
    for (k, &(global, p1, g1, p2, g2)) in ARG_SECOND_SEEDED_AVERAGES.iter().enumerate() {
        let row = rows + k * ARG_AVERAGE_ROW_SIZE;
        write_u32(row, read_u32(global));
        write_i16(row + AVERAGE_ROW_SEASONS, p1);
        write_u8(row + AVERAGE_ROW_SEASONS + 2, g1);
        write_i16(row + AVERAGE_ROW_SEASONS + 3, p2);
        write_u8(row + AVERAGE_ROW_SEASONS + 5, g2);
        write_i16(row + AVERAGE_ROW_YEAR, this.year());
    }
    let count = this_average_count(this);
    let mut k: i8 = 0;
    while (k as i32) < count {
        let club = club_at(arg_average_row_club(this, k as i32) as isize);
        let division = club.division().addr();
        if division == 0 || read_usize(division) != read_usize(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION) {
            covered!("sbD_9 argentine second division averages start empty");
            exe::crt_free(rows);
            reset_relegation_averages(this, ARG_SECOND_FILE, 0x6d1);
            return;
        }
        k = k.wrapping_add(1);
    }
    covered!("sbD_9 argentine second division averages seeded");
}

/// Adds each zone stage's points and games (stages 0 up to `league::CURRENT_STAGE`, `league::STAGES`) to the third
/// column of the clubs' averages rows (a new row, the first with id −1, for a club not yet in; none when full).
/// As the original, the stage index is the register reused by the row search: after a stage with clubs, the next stage
/// looked at is the last search's index (the row found, or the count, or 0 with an empty table) plus one. Defect of the
/// original: a stage whose last club lands on an averages row below the current stage minus one sends the loop back to
/// an earlier stage, and it can loop forever (both the original and the copy, under the emulator, with made-up data).
unsafe fn add_zone_points(this: League) {
    let mut stage: i32 = 0;
    if this.current_stage() as i32 <= 0 {
        return;
    }
    loop {
        let zone = League(read_usize(this.stages() + (stage as i16 as isize as usize).wrapping_mul(4)));
        let mut k: i16 = 0;
        while k < zone.club_count() {
            let row = LeagueTableRow(zone.table() + k as usize * league_table_row::SIZE);
            let id = read_i32(row.club() as usize);
            let n = this_average_count(this);
            let found = find_average_row(this, id);
            if found >= 0 {
                let a = read_usize(this.addr() + ARG_AVERAGES) + found as usize * ARG_AVERAGE_ROW_SIZE;
                write_i16(a + AVERAGE_ROW_SEASONS + 6, read_i16(a + AVERAGE_ROW_SEASONS + 6).wrapping_add(read_i16(row.addr() + league_table_row::POINTS)));
                write_u8(a + AVERAGE_ROW_SEASONS + 8, read_u8(a + AVERAGE_ROW_SEASONS + 8).wrapping_add(read_u8(row.addr() + league_table_row::PLAYED)));
                stage = found;
            } else {
                let free = find_average_row(this, -1);
                if free >= 0 {
                    let a = read_usize(this.addr() + ARG_AVERAGES) + free as usize * ARG_AVERAGE_ROW_SIZE;
                    write_i32(a, id);
                    write_i16(a + AVERAGE_ROW_SEASONS + 6, read_i16(row.addr() + league_table_row::POINTS));
                    write_u8(a + AVERAGE_ROW_SEASONS + 8, read_u8(row.addr() + league_table_row::PLAYED));
                    stage = free;
                } else {
                    stage = n.max(0);
                }
            }
            k += 1;
        }
        stage += 1;
        if (stage as i16 as i32) >= this.current_stage() as i32 {
            break;
        }
    }
}

/// On a new season, the averages row of each club of the league table that is not staying in this division is
/// cleared (zeroed, the id −1 and `year`): status 3 (relegated), status 0 (promoted) or a division other than this
/// competition (`club::DIVISION` against `league::COMPETITION`).
unsafe fn drop_clubs_leaving_second_division(this: League, year: i16) {
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
        let club = Club(row.club() as usize);
        let s = row.status();
        if s == 3 || club.division().addr() != this.competition().addr() || s == 0 {
            let j = find_average_row(this, read_i32(club.addr()));
            if j >= 0 {
                let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
                core::ptr::write_bytes(a as *mut u8, 0, ARG_AVERAGE_ROW_SIZE);
                write_i32(a, -1);
                write_i16(a + AVERAGE_ROW_YEAR, year);
            }
        }
        k += 1;
    }
}

/// Rule: the Argentine Second Division averages take each club's points and games of this season from the overall
/// table and add those of the zone stages played; on a new season the columns roll; the average is the points of the
/// three seasons over their games; the rows are sorted by the average; on a new season the clubs relegated, promoted
/// or gone from the division leave the table.
///
/// `ArgSecond::update_relegation_averages(roll)`: this league's own table into the third column (`take_season_points`
/// with this league as the source), the zone stages added (`add_zone_points`), the columns rolled with `roll`, the
/// averages worked out and the rows sorted (`average_seasons`); with `roll` the leaving clubs' rows cleared
/// (`drop_clubs_leaving_second_division`).
/// Original: `ArgSecond::update_relegation_averages` (0x409c20, arg_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn arg_second_update_relegation_averages(this: usize, roll: u32) {
    let this = League(this);
    covered!("sbD_9 argentine second division averages updated");
    take_season_points(this, this);
    add_zone_points(this);
    let year = average_seasons(this, roll);
    if roll != 0 {
        covered!("sbD_9 argentine second division averages roll");
        drop_clubs_leaving_second_division(this, year);
    }
}

/// Comparer for `arg_second_init_relegation_averages`: only the original runs (it allocates the rows); afterwards the
/// count must be the club count and the rows either the seeded ones (ids and season columns) or all empty.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_init_relegation_averages(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_INIT_RELEGATION_AVERAGES)(this);
    let l = League(this);
    let n = this_average_count(l);
    let rows = read_usize(this + ARG_AVERAGES);
    let seeded = rows != 0 && (0..n.min(25) as usize).all(|k| {
        let (g, p1, g1, p2, g2) = ARG_SECOND_SEEDED_AVERAGES[k];
        let r = rows + k * ARG_AVERAGE_ROW_SIZE;
        read_u32(r) == read_u32(g) && read_i16(r + AVERAGE_ROW_SEASONS) == p1 && read_u8(r + AVERAGE_ROW_SEASONS + 2) == g1
            && read_i16(r + AVERAGE_ROW_SEASONS + 3) == p2 && read_u8(r + AVERAGE_ROW_SEASONS + 5) == g2
    });
    let empty = rows != 0 && (0..n).all(|k| arg_average_row_club(l, k) == -1);
    SCOREBOARD.record(n == l.club_count() as i32 && (seeded || empty), || format!("arg_second_init_relegation_averages({:#x}): count {} rows {:#x} seeded {} empty {}", this, n, rows, seeded, empty));
}

/// Comparer for `arg_second_update_relegation_averages`: side by side over the averages rows; with `roll` only the
/// original (`compare_relegation_averages_update`).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_update_relegation_averages(this: usize, roll: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_ARG_SECOND_UPDATE_RELEGATION_AVERAGES);
    compare_relegation_averages_update("arg_second_update_relegation_averages", this, roll, || o(this, roll), || arg_second_update_relegation_averages(this, roll))
}

// ---------- rx07_1: the non-promotion clauses and the division clauses reset (contract_manager.cpp) ----------

/// The person's main contract (the staff state record's first index) when it is with `club`, else a null contract:
/// a null person, an id past `G_STAFF_COUNT`, no contract index or a contract with another club give none.
pub(crate) unsafe fn main_contract_at_club(this: usize, club: Club, p: usize) -> Contract {
    if p == 0 || read_i32(p) >= read_i32(G_STAFF_COUNT) {
        return Contract(0);
    }
    let i = read_i32(contract_manager_staff_state_record(read_usize(p)));
    if i < 0 {
        return Contract(0);
    }
    let c = Contract((i as usize).wrapping_mul(80).wrapping_add(read_usize(this)));
    if c.is_null() || c.club() != read_usize(club.addr()) {
        return Contract(0);
    }
    c
}

/// The main contracts with the club and with its linked B team (none for a B club), in squad order.
pub(crate) unsafe fn main_contracts_of_club_and_b_team(this: usize, club: usize) -> Vec<Contract> {
    let mut out = Vec::new();
    for c in club_and_b_team(club) {
        if c != 0 {
            for k in 0..50 {
                let contract = main_contract_at_club(this, Club(c), Club(c).squad(k));
                if !contract.is_null() {
                    out.push(contract);
                }
            }
        }
    }
    out
}

/// Whether the non-promotion clause of contract `c` is due: still to trigger (`.non_promotion_rc()` = 1) and the
/// current date at least 45 days after the contract started (the years compared unsigned, then the days signed).
pub(crate) unsafe fn non_promotion_clause_due(c: Contract) -> bool {
    if c.non_promotion_rc() != 1 {
        return false;
    }
    let mut due = [0u32; 2];
    let r = exe::date_add_days(c.addr() + contract::DATE_STARTED, due.as_mut_ptr() as usize, 0x2d);
    let (year, day) = (read_u16(G_CURRENT_DATE + 2), read_i16(G_CURRENT_DATE));
    let (due_year, due_day) = (read_u16(r + 2), read_i16(r));
    year > due_year || (year == due_year && day >= due_day)
}

/// Rule: the non-promotion clauses of a club that stayed down. At the club and at its linked B team (a B club hands
/// over to its A club: nothing is done), every squad member (`club::SQUAD`, 50 slots) whose main contract is with that
/// club and has a non-promotion clause still to trigger (`.non_promotion_rc()` = 1) that started at least 45 days ago
/// gets the clause triggered (2) and the release clause news is posted
/// (`exe::transfer_manager_post_release_clause_activated_news` over `G_TRANSFER_MANAGER`, with the league and type 0).
/// Original: `CONTRACT_MANAGER::trigger_non_promotion_clauses` (0x4cced0, contract_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn trigger_non_promotion_clauses(this: usize, club: usize, league: usize) {
    for c in club_and_b_team(club) {
        if c == 0 {
            continue;
        }
        for k in 0..50 {
            let p = Club(c).squad(k);
            let contract = main_contract_at_club(this, Club(c), p);
            if !contract.is_null() && non_promotion_clause_due(contract) {
                covered!("rx07_1 non-promotion clause");
                contract.set_non_promotion_rc(2); // the triggered clause
                exe::transfer_manager_post_release_clause_activated_news(read_usize(G_TRANSFER_MANAGER), p, league, 0, contract);
            }
        }
    }
}

/// Comparer for `trigger_non_promotion_clauses`: the plan before (each main contract's clause byte, 2 where due), then
/// only the original (the news goes to the clubs and is not posted twice); every byte must match the plan.
pub(crate) unsafe extern "thiscall" fn compare_trigger_non_promotion_clauses(this: usize, club: usize, league: usize) {
    let plan: Vec<(Contract, u8)> = main_contracts_of_club_and_b_team(this, club).into_iter()
        .map(|c| (c, if non_promotion_clause_due(c) { 2 } else { c.non_promotion_rc() })).collect();
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_TRIGGER_NON_PROMOTION_CLAUSES)(this, club, league);
    let wrong: Vec<(usize, u8, u8)> = plan.iter().filter(|(c, v)| c.non_promotion_rc() != *v).map(|(c, v)| (c.addr(), *v, c.non_promotion_rc())).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("trigger_non_promotion_clauses({:x}) {} contracts, (contract, expected, original) {:x?}", club, plan.len(), wrong));
}

/// The division clauses each main contract with the club and its B team keeps after the reset: (contract, relegation
/// clause, non-promotion clause), a clause still to trigger (1) going to 0.
pub(crate) unsafe fn division_clauses_after_reset(this: usize, club: usize) -> Vec<(Contract, u8, u8)> {
    let clear = |v: u8| if v == 1 { 0 } else { v };
    main_contracts_of_club_and_b_team(this, club).into_iter().map(|c| (c, clear(c.relegation_rc()), clear(c.non_promotion_rc()))).collect()
}

/// Rule: a club changing division forgets its pending division clauses. With `clear_numbers`, first every squad member
/// (`club::SQUAD`, 50 slots, a valid id) loses his squad number (`exe::squad_manager_set_squad_number` over
/// `G_SQUAD_MANAGER`, number 0); then, at the club and at its linked B team (a B club stops there), every main contract
/// with that club drops a relegation clause still to trigger (`.relegation_rc()` 1 -> 0) and a non-promotion clause
/// still to trigger (`.non_promotion_rc()` 1 -> 0).
/// Original: `CONTRACT_MANAGER::reset_division_clauses` (0x4cd120, contract_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn reset_division_clauses(this: usize, club: usize, clear_numbers: u32) {
    if club == 0 {
        return;
    }
    if clear_numbers != 0 {
        for k in 0..50 {
            let p = Club(club).squad(k);
            if p != 0 && read_i32(p) < read_i32(G_STAFF_COUNT) {
                covered!("rx07_1 squad number cleared");
                exe::squad_manager_set_squad_number(read_usize(G_SQUAD_MANAGER), p, club, 0);
            }
        }
    }
    for (contract, relegation, non_promotion) in division_clauses_after_reset(this, club) {
        covered!("rx07_1 division clauses reset");
        contract.set_relegation_rc(relegation);
        contract.set_non_promotion_rc(non_promotion);
    }
}

/// Comparer for `reset_division_clauses`: the plan before, then only the original (it clears the squad numbers through
/// the squad manager); each main contract's two clause bytes must match the plan.
pub(crate) unsafe extern "thiscall" fn compare_reset_division_clauses(this: usize, club: usize, clear_numbers: u32) {
    let plan = if club == 0 { Vec::new() } else { division_clauses_after_reset(this, club) };
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_RESET_DIVISION_CLAUSES)(this, club, clear_numbers);
    let wrong: Vec<(usize, u8, u8, u8, u8)> = plan.iter().filter(|(c, r, n)| c.relegation_rc() != *r || c.non_promotion_rc() != *n)
        .map(|(c, r, n)| (c.addr(), *r, *n, c.relegation_rc(), c.non_promotion_rc())).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("reset_division_clauses({:x}, {}) {} contracts, (contract, expected rel/np, original rel/np) {:x?}", club, clear_numbers, plan.len(), wrong));
}

// ---------- rx13_3: the Argentine awards: the object, its two team awards and the day (award/argentina_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\argentina_awards.cpp" (the error boxes).
const ARGENTINA_AWARDS_CPP: usize = 0x987924;
/// `ArgentinaAwards::init_awards(file)` (0x40a3e0, thiscall, ret 4), through its hook.
const FN_ARGENTINA_AWARDS_INIT: usize = 0x40a3e0;

/// The Argentine awards' class: the vtable 0x96748c, Argentina (`KEY_NATION_ARGENTINA`), nation id 3, type 1, no month
/// ratings.
const ARGENTINA_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96748c, nation_key: Some(KEY_NATION_ARGENTINA), nation_id: 3, kind: 1,
    month_ratings: None };

/// The Argentine team of the week awards in table order: the staff competition, the national reputation and the club
/// competition (the first and the second division).
const ARGENTINA_TEAM_AWARDS: [(usize, u32, usize); 2] = [
    (KEY_STAFF_COMP_ARGENTINIAN_PREMIER_DIVISION_TEAM_OF_THE, 2000, KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION),
    (KEY_STAFF_COMP_ARGENTINIAN_SECOND_DIVISION_TEAM_OF_THE, 1000, KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION),
];

/// rule: the Argentine awards object is built for Argentina; from a saved game it loads its awards, otherwise it
/// creates them
///
/// `nation_awards_construct` with `ARGENTINA_AWARDS`: the `NationAwards` base, the vtable, Argentina's record from
/// `G_NATION_TABLE`, the id 3 and the type 1 (the original writes the id and the type before the record: the fields do
/// not overlap); with a file, the saved awards; when they do not load (or without a file),
/// `ArgentinaAwards::init_awards(file)`. Returns this.
/// Original: `ArgentinaAwards::ArgentinaAwards` (0x40a350, argentina_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn argentina_awards_construct(this: usize, file: usize) -> usize {
    covered!("rx13_3 argentine awards object");
    nation_awards_construct(this, &ARGENTINA_AWARDS, file, core::mem::transmute(FN_ARGENTINA_AWARDS_INIT))
}

/// rule: Argentina has two awards, the team of the week of the first division (national reputation 2000) and of the
/// second division (1000), no world reputation, for players
///
/// The count +8 = 2 and the table (the error box at line 0x5b without it), then the two team awards
/// (`nation_awards_build`): nation id, slot, the staff competition of `ARGENTINA_TEAM_AWARDS`, the national
/// reputation, world reputation 0, the division, span 1, mode 0, the file, for players. The original counts the slot
/// index only when the first award's new succeeds; the copy keeps the fixed slots.
/// Original: `ArgentinaAwards::init_awards` (0x40a3e0, argentina_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn argentina_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let specs: Vec<AwardSpec> = ARGENTINA_TEAM_AWARDS.iter().enumerate()
        .map(|(k, &(key, national, comp))| AwardSpec::Team([n, k as u32, read_u32(key), national, 0, read_u32(comp), 1, 0, file as u32, 1]))
        .collect();
    covered!("rx13_3 argentine awards built");
    nation_awards_build(this, &specs, ARGENTINA_AWARDS_CPP, 0x5b);
}

/// rule: the Argentine awards' day is only the month change of every nation's awards
///
/// `nation_awards_base_daily_update(this, today)`.
/// Original: `ArgentinaAwards::daily_update` (0x40a550, argentina_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn argentina_awards_daily_update(this: usize, today: usize) {
    covered!("rx13_3 argentine awards day");
    nation_awards_base_daily_update(this, today)
}

pub(crate) unsafe extern "thiscall" fn compare_argentina_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_ARGENTINA_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &ARGENTINA_AWARDS, 2, "argentina_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_argentina_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ARGENTINA_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "argentina_awards_init");
}

/// Only the original (the month change gives the month awards once).
pub(crate) unsafe extern "thiscall" fn compare_argentina_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ARGENTINA_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx13_4: the Argentine awards' team of the week (award/argentina_awards.cpp) ----------

/// rule: each week, the team of the week of the Argentine first and second divisions, when the award asked for is one
/// of the two
///
/// `nation_awards_team_of_the_week_of` with the slots 0 and 1: when `award` is one of them, the team of the week of its
/// competition (`build_team_of_the_week`); any other award, nothing.
/// Original: `ArgentinaAwards::update_team_of_the_week` (0x40a560, argentina_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn argentina_awards_update_team_of_the_week(this: usize, award: usize) {
    covered!("rx13_4 argentine team of the week");
    nation_awards_team_of_the_week_of(this, award, &[0, 1]) // rx13_4: both divisions
}

/// Only the original (the team of the week is chosen once).
pub(crate) unsafe extern "thiscall" fn compare_argentina_awards_update_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ARGENTINA_AWARDS_UPDATE_TEAM_OF_THE_WEEK)(this, award)
}
