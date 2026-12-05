// ---------- sx18_16: the Irish ruling body (constructor and card rules) and the Northern Irish body's constructor (ruling_body/rb_ireland.cpp, rb_northern_ireland.cpp) ----------

/// The Irish ruling body: vtable 0x96ec54, record slot 0, rule set 0x10, ban scale 10, the Republic of Ireland in
/// Europe, league rule 0x10, no cup rule, the European rule 1.
pub(crate) const IRELAND_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ec54, record_slot: 0, rule_set: 0x10, scale: 0xa,
    nation: Some(KEY_NATION_REPUBLIC_OF_IRELAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x10, cup_rule: 0xff, continental_rule: 1 };

/// The Northern Irish ruling body: vtable 0x96ed14, record slot 0, rule set 0x24, ban scale 5, Northern Ireland in
/// Europe, league rule 0x24, no cup rule, the European rule 1.
pub(crate) const NORTHERN_IRELAND_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed14, record_slot: 0, rule_set: 0x24, scale: 5,
    nation: Some(KEY_NATION_NORTHERN_IRELAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x24, cup_rule: 0xff, continental_rule: 1 };

/// Builds the Irish ruling body (`ruling_body_class_construct` with `IRELAND_RULING_BODY`). Returns this.
/// Original: `RbIreland::RbIreland` (0x7df480, rb_ireland.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_ireland_construct(this: usize, file: usize) -> usize {
    covered!("sx18_16 irish body built");
    ruling_body_class_construct(this, file, &IRELAND_RULING_BODY)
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
    let history = read_u8(entry + 0xa); // the five-match card history
    let history = (history & 0xe0) | ((history >> 1) & 0xf) | ((cards as u8) << 4);
    write_u8(entry + 0xa, history);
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

/// Applies a player's cards of one match under the Irish rules (`ireland_card_verdict`), for every player of the match.
/// Original: `RbIreland::process_match_cards` (0x7df4d0, rb_ireland.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_ireland_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_entry_card_rules(this, row, fixture, |e| ireland_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// Builds the Northern Irish ruling body (`ruling_body_class_construct` with `NORTHERN_IRELAND_RULING_BODY`). Returns
/// this.
/// Original: `RbNorthernIreland::RbNorthernIreland` (0x7e0af0, rb_northern_ireland.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_northern_ireland_construct(this: usize, file: usize) -> usize {
    covered!("sx18_16 northern irish body built");
    ruling_body_class_construct(this, file, &NORTHERN_IRELAND_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_IRELAND_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &IRELAND_RULING_BODY, "rb_ireland_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_ireland_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_IRELAND_PROCESS_MATCH_CARDS);
    compare_entry_card_rules(this, row, || o(this, row, fixture), |e| ireland_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_ireland_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_northern_ireland_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_NORTHERN_IRELAND_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &NORTHERN_IRELAND_RULING_BODY, "rb_northern_ireland_construct")
}

// ---------- sx18_17: the Northern Irish points rules and new season (ruling_body/rb_northern_ireland.cpp) ----------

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

// ---------- cx02_9: the Irish cups' rounds and the Leinster test (nir_cup.cpp, ire_chal_cup.cpp, ire_pres_cup.cpp) ----------

/// The Northern Irish Cup rounds: no prize fund (0) and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `NirCup::set_up_rounds` (0x78afe0, nir_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nir_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_9 northern irish cup rounds");
    set_up_prize_rounds(Cup(this), 0)
}

/// The rounds of the cups that share this virtual (the Irish Challenge Cup, the Leinster and Munster Cups and the
/// Croatian Cup): a prize fund of 100,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `IreChalCup::set_up_rounds` (0x634c10, ire_chal_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ire_chal_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_9 irish challenge cup rounds");
    set_up_prize_rounds(Cup(this), 100_000)
}

/// Whether the zero-terminated text at `at` equals `text`.
unsafe fn c_text_is(at: usize, text: &[u8]) -> bool {
    text.iter().enumerate().all(|(k, &c)| read_u8(at + k) == c) && read_u8(at + text.len()) == 0
}

/// Whether a club plays in Leinster, by its stadium's city name (+4 of the city record): a name starting with "Dubl"
/// (strncmp of 4) or equal to Bray, Longford, Dundalk, Drogheda, Athlone or Kilkenny. No club, stadium or city: 0.
/// Original: `ire_club_is_in_leinster` (0x6399c0, ire_pres_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn ire_pres_cup_club_is_in_leinster(club: usize) -> u32 {
    if club == 0 {
        return 0;
    }
    let stadium = Club(club).stadium();
    if stadium.is_null() || stadium.city() == 0 {
        return 0;
    }
    let name = stadium.city() + 4; // the city's name
    if (0..4).all(|k| read_u8(name + k) == b"Dubl"[k]) {
        covered!("cx02_9 dublin club");
        return 1;
    }
    let towns: [&[u8]; 6] = [b"Bray", b"Longford", b"Dundalk", b"Drogheda", b"Athlone", b"Kilkenny"];
    towns.iter().any(|t| c_text_is(name, t)) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_nir_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_NIR_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("nir_cup_set_up_rounds", Cup(this), || o(this), || nir_cup_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_ire_chal_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_IRE_CHAL_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("ire_chal_cup_set_up_rounds", Cup(this), || o(this), || ire_chal_cup_set_up_rounds(this))
}

/// Comparer for `ire_pres_cup_club_is_in_leinster`: the test only reads; the answers must match.
pub(crate) unsafe extern "C" fn compare_ire_pres_cup_club_is_in_leinster(club: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_IRE_PRES_CUP_CLUB_IS_IN_LEINSTER)(club);
    let c = ire_pres_cup_club_is_in_leinster(club);
    SCOREBOARD.record(r == c, || format!("ire_pres_cup_club_is_in_leinster({:#x}) original {} copy {}", club, r, c));
    r
}

// ---------- cx02_10: the Irish and Northern Irish League Cups' fate news (ire_lge_cup.cpp, nir_lge_cup.cpp) ----------

/// The fate news text of the cups built on a league with group stages (the Irish, Northern Irish and Korean League
/// Cups, the Serie C cup and the Greek and Dutch Cups; the Coppa Italia's is the same with its own copy), identical
/// apart from the knockout stage and the "through to" template. In the groups (stage, a signed byte, below `knockout`):
/// qualification (outcome 6) with a news object goes to the generic group news
/// (`exe::comp_util_write_group_qualify_news`(club id, a4, the competition record, 6, news, text)); without one, the
/// club (`club_at`) gets the line from `template` (`FN_LANGLIB_SPRINTF` into 0xde1f64 with its gender byte +0x52 twice
/// and its name +0x38) set into `text` with a link to the club (0x7d5); elimination (0xfe) goes to the generic group
/// news with −2; other outcomes, nothing. In the knockout stage: with a news object the cup tie result news
/// (`exe::comp_util_write_cup_tie_result_news`(club id, a5, a8, outcome, a6, text)), without one the win or defeat
/// news (`exe::comp_util_write_cup_win_or_defeat_news`(club id, a5, outcome, text)). Later stages: nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn group_cup_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a8: u32, news: u32, text: usize,
    knockout: i8, template: usize) {
    let (outcome_byte, stage) = (outcome as u8, stage as u8 as i8);
    let competition = League(this).competition().addr();
    if stage < knockout {
        if outcome_byte == 6 {
            if news != 0 {
                return exe::comp_util_write_group_qualify_news(club_id, a4, competition, 6, news, text);
            }
            covered!("cx02_10 group cup through to the next round");
            let club = club_at(club_id as isize);
            let gender = read_i8(club.addr() + 0x52) as i32; // the name's gender byte
            story_lang!(0xde1f64, template, gender, gender, club.addr() + 0x38);
            exe::text_set_string(text, 0xde1f64usize as *const u8);
            exe::text_add_link(text, (club.addr() + 0x38) as *const u8, 0x7d5, club.addr());
        } else if outcome_byte == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, a4, competition, -2, news, text);
        }
    } else if stage == knockout {
        if news != 0 {
            exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
        } else {
            exe::comp_util_write_cup_win_or_defeat_news(club_id, a5, outcome, text);
        }
    }
}

/// The original of a fate news routine, called with its ten arguments.
pub(crate) type FateNewsText = unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize);

/// Comparer of the group cups' fate news: the "through to" line (a group qualifier without a news object) side by side
/// with `compare_text_writer` (the original into the caller's Text, the copy into a local one); the paths that pass
/// the news object or the text to the generic news, only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_group_cup_fate_news_text(name: &str, original: FateNewsText, copy: FateNewsText, this: usize, club_id: u32, outcome: u32, stage: u32,
    a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize, knockout: i8) {
    if (stage as u8 as i8) < knockout && outcome as u8 == 6 && news == 0 && text != 0 {
        return compare_text_writer(text, || original(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| copy(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("{}(club {}, outcome {}, stage {})", name, club_id, outcome as u8, stage as u8 as i8));
    }
    original(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

/// The Irish League Cup fate news: `group_cup_fate_news_text` with the knockout at stage 7 and "through to quarter
/// finals" (0x9a7e9c).
/// Original: `IreLgeCup::build_fate_news_text` (0x6374a0, ire_lge_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn ire_lge_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 7, 0x9a7e9c)
}

/// The Northern Irish League Cup fate news: `group_cup_fate_news_text` with the knockout at stage 3 and "through to
/// quarter finals" (0x9a7e9c).
/// Original: `NirLgeCup::build_fate_news_text` (0x78ceb0, nir_lge_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn nir_lge_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 3, 0x9a7e9c)
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_ire_lge_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("ire_lge_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_IRE_LGE_CUP_BUILD_FATE_NEWS_TEXT), ire_lge_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 7)
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_nir_lge_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("nir_lge_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_NIR_LGE_CUP_BUILD_FATE_NEWS_TEXT), nir_lge_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 3)
}

// ---------- cx02_11: the Irish and Northern Irish League Cups' progress codes (ire_lge_cup.cpp, nir_lge_cup.cpp) ----------

/// The group-stage progress tables of a cup built on a league with group stages: in the groups, a code k from 1 to
/// the table's length becomes the table's entry k − 1 (the group place on the cup-wide scale), any other code stays.
pub(crate) struct GroupCupProgress {
    /// The stages below this one are groups.
    pub(crate) knockout: i8,
    pub(crate) current: &'static [u8],
    pub(crate) best: &'static [u8],
    pub(crate) worst: &'static [u8],
}

/// Code `code` through `table` (1-based); outside it, unchanged.
fn group_progress_code(code: u8, table: &[u8]) -> u8 {
    if code >= 1 && code as usize <= table.len() { table[code as usize - 1] } else { code }
}

/// The body of the group cups' `set_club_progress` (identical apart from the stage and the tables): the club's entry
/// in the statistics (`Comp_Stats::find_club_entry`, not checked); in the groups (stage, a signed byte, below
/// `progress.knockout`) the three codes through their tables (`group_progress_code`), in the knockout as they come;
/// the best code to `comp_stats_club::BEST_POSITION`, the current to `CURRENT_POSITION`, the worst to
/// `WORST_POSITION`.
pub(crate) unsafe fn set_group_cup_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32, progress: &GroupCupProgress) {
    let entry = CompStatsClub(exe::comp_stats_find_club_entry(League(this).comp_stats(), club));
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < progress.knockout {
        covered!("cx02_11 group cup progress in the groups");
        best = group_progress_code(best, progress.best);
        worst = group_progress_code(worst, progress.worst);
        current = group_progress_code(current, progress.current);
    }
    entry.set_best_position(best);
    entry.set_current_position(current);
    entry.set_worst_position(worst);
}

/// The Irish League Cup: seven groups (stages 0 to 6); the group places 1 to 4 become 1, 9, 17 and 25 (the worst place
/// 1 becomes 5).
pub(crate) const IRISH_LEAGUE_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 7, current: &[1, 9, 17, 25], best: &[1, 9, 17, 25], worst: &[5, 9, 17, 25] };

/// The Northern Irish League Cup: three groups (stages 0 to 2); the group places 1 to 5 become 1, 5, 9, 13 and 17 (the
/// best place 2 and the worst place 1 become 1 and 5).
pub(crate) const NORTHERN_IRISH_LEAGUE_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 3, current: &[1, 5, 9, 13, 17], best: &[1, 1, 9, 13, 17], worst: &[5, 5, 9, 13, 17] };

/// The Irish League Cup progress codes (`set_group_cup_club_progress` with `IRISH_LEAGUE_CUP_PROGRESS`).
/// Original: `IreLgeCup::set_club_progress` (0x638690, ire_lge_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ire_lge_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &IRISH_LEAGUE_CUP_PROGRESS)
}

/// The Northern Irish League Cup progress codes (`set_group_cup_club_progress` with
/// `NORTHERN_IRISH_LEAGUE_CUP_PROGRESS`).
/// Original: `NirLgeCup::set_club_progress` (0x78df40, nir_lge_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nir_lge_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &NORTHERN_IRISH_LEAGUE_CUP_PROGRESS)
}

pub(crate) unsafe extern "thiscall" fn compare_ire_lge_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_IRE_LGE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("ire_lge_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ire_lge_cup_set_club_progress(this, club, stage, current, best, worst));
}

pub(crate) unsafe extern "thiscall" fn compare_nir_lge_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NIR_LGE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("nir_lge_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || nir_lge_cup_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx12_9: the Northern Irish First Division staff records, fate news text and club progress (nir_first.cpp) ----------

/// The divisions of a First Division whose champion plays the Premier Division's second last for a place (Northern
/// Ireland, Norway): the database keys of the Premier and the First Division, the key whose competition record names
/// the relegation of a Premier club that loses the play-off, and the progress codes of the play-off (a Premier club's
/// best, worst and current code 1 and 2 become `premier_codes`; the league band starts at `band`).
pub(crate) struct FirstDivisionPlayOff {
    pub(crate) premier: usize,
    pub(crate) first: usize,
    pub(crate) relegated_from: usize,
    pub(crate) band: u8,
    pub(crate) premier_codes: [u8; 2],
}

/// The Northern Irish First Division and Premier Division. Defect of the original: the relegation record of a Premier
/// club that loses the play-off names the Republic of Ireland's Premier Division (`KEY_CLUB_COMP_IRISH_PREMIER_DIVISION`)
/// instead of the Northern Irish one.
pub(crate) const NORTHERN_IRISH_PLAY_OFF_DIVISIONS: FirstDivisionPlayOff = FirstDivisionPlayOff {
    premier: KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION,
    first: KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION,
    relegated_from: KEY_CLUB_COMP_IRISH_PREMIER_DIVISION, // cx12_9: the original's key (the Republic's)
    band: 2,
    premier_codes: [8, 0xa],
};

/// The staff record a First Division outcome adds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum FirstDivisionRecord {
    None,
    Champions,
    /// Promotion with the given weight (0x64 for the title race, 0x32 through the play-off).
    Promotion(u32),
    /// A play-off place (Staff_Records::add_qualified_for_round_record with 0, 0xa0, 0x28).
    PlayOffPlace,
    /// Relegation from the given competition record.
    Relegation(usize),
}

/// What the First Division status update does: the record, the row (0 for none) and its new status, and the value
/// returned.
#[derive(Clone, Copy, Debug)]
struct FirstDivisionPlan {
    record: FirstDivisionRecord,
    row: usize,
    status: Option<u8>,
    result: u32,
}

/// The club's row in a league table (`league::CLUB_COUNT` rows, signed), or 0.
unsafe fn first_division_table_row(l: League, club: usize) -> usize {
    (0..l.club_count().max(0) as usize).map(|k| l.table() + k * league_table_row::SIZE).find(|&r| LeagueTableRow(r).club() as usize == club).unwrap_or(0)
}

/// The plan of the First Division status update (no side effects); the status and the stage are bytes.
///
/// Stage 0xff (the league): status 5 is the title, 0 promotion (weight 0x64), 1 a play-off place, 3 relegation from this
/// division; 0. Any other stage (the play-off): a First Division club (its `club::DIVISION` id is the First's) in this
/// table (none: 0) goes up with status 1 (promotion weight 0x32, row status 0) or stays (row 0xfe), returning the First
/// Division's id; any other club, in the Premier Division's table (none: 0), stays up with status 1 (row 0xfe) or goes
/// down (relegation from the `relegated_from` record, row status 3), returning the Premier Division's id.
unsafe fn first_division_status_plan(l: League, club: usize, status: u8, stage: u8, d: &FirstDivisionPlayOff) -> FirstDivisionPlan {
    let plan = |record, row, status, result| FirstDivisionPlan { record, row, status, result };
    if stage == 0xff {
        let record = match status {
            5 => FirstDivisionRecord::Champions,
            0 => FirstDivisionRecord::Promotion(0x64),
            1 => FirstDivisionRecord::PlayOffPlace,
            3 => FirstDivisionRecord::Relegation(l.competition().addr()),
            _ => FirstDivisionRecord::None,
        };
        return plan(record, 0, None, 0);
    }
    let first_id = read_u32(d.first);
    if read_u32(Club(club).division().addr()) == first_id {
        let row = first_division_table_row(l, club);
        if row == 0 {
            return plan(FirstDivisionRecord::None, 0, None, 0);
        }
        return if status == 1 {
            plan(FirstDivisionRecord::Promotion(0x32), row, Some(0), first_id)
        } else {
            plan(FirstDivisionRecord::None, row, Some(0xfe), first_id)
        };
    }
    let premier_id = read_u32(d.premier);
    let row = first_division_table_row(League(comp_object_of_key(d.premier)), club);
    if row == 0 {
        return plan(FirstDivisionRecord::None, 0, None, 0);
    }
    if status == 1 {
        plan(FirstDivisionRecord::None, row, Some(0xfe), premier_id)
    } else {
        let record = read_usize(G_CLUB_COMP_TABLE) + read_usize(d.relegated_from) * 0x6b; // the competition record
        plan(FirstDivisionRecord::Relegation(record), row, Some(3), premier_id) // cx12_9: the Premier club goes down
    }
}

/// The body of the First Division status updates (`first_division_status_plan`): the record on the Staff_Records object
/// (`G_STAFF_RECORDS`) with this competition unless named, then the row status; returns the plan's value.
pub(crate) unsafe fn first_division_update_staff_records(this: usize, club: usize, status: u32, stage: u32, d: &FirstDivisionPlayOff) -> u32 {
    let l = League(this);
    let p = first_division_status_plan(l, club, status as u8, stage as u8, d);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match p.record {
        FirstDivisionRecord::None => {}
        FirstDivisionRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
        FirstDivisionRecord::Promotion(weight) => {
            covered!("cx12_9 first division promotion");
            exe::staff_records_add_promotion_record(records, club, comp, weight);
        }
        FirstDivisionRecord::PlayOffPlace => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0, 0xa0, 0x28),
        FirstDivisionRecord::Relegation(from) => {
            covered!("cx12_9 relegation record");
            exe::staff_records_add_relegation_record(records, club, from);
        }
    }
    if let Some(s) = p.status {
        LeagueTableRow(p.row).set_status(s);
    }
    p.result
}

/// The comparer of the First Division status updates: only the original (it adds the records); the plan, made before,
/// must give the same return and row status.
pub(crate) unsafe fn compare_first_division_update_staff_records(name: &str, this: usize, club: usize, status: u32, stage: u32, d: &FirstDivisionPlayOff, original: impl FnOnce() -> u32) -> u32 {
    let p = first_division_status_plan(League(this), club, status as u8, stage as u8, d);
    let r = original();
    let row_ok = p.status.map_or(true, |s| LeagueTableRow(p.row).status() == s);
    SCOREBOARD.record(r == p.result && row_ok, || format!("{}({:#x}, {:#x}, status {}, stage {}): original {:#x} copy {:?}", name, this, club, status as u8, stage as u8, r, p));
    r
}

/// Updates the staff records by a club's outcome in the Northern Irish First Division and its play-off against the
/// Premier Division (`first_division_update_staff_records` with `NORTHERN_IRISH_PLAY_OFF_DIVISIONS`).
/// Original: `NirFirst::update_staff_records_for_status` (0x78c300, nir_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn nir_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    first_division_update_staff_records(this, club, status, stage, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS)
}

/// "{club} avoid relegation", "{club} win promotion", "{club} relegated".
const PLAY_OFF_AVOID_RELEGATION_TEXT: usize = 0x987594;
const PLAY_OFF_WIN_PROMOTION_TEXT: usize = 0x989c18;
const PLAY_OFF_RELEGATED_TEXT: usize = 0x989d78;

/// The play-off text a fate gets (`first_division_fate_news_text`), or None for the base text.
fn first_division_fate_template(outcome: u8, stage: u8, premier_club: bool) -> Option<usize> {
    match (outcome, stage, premier_club) {
        (1, 0, true) => Some(PLAY_OFF_AVOID_RELEGATION_TEXT),
        (1, 0, false) => Some(PLAY_OFF_WIN_PROMOTION_TEXT), // cx12_9: the First Division club goes up
        (_, _, true) => Some(PLAY_OFF_RELEGATED_TEXT),
        _ => None,
    }
}

/// The body of the First Division fate news texts. With a news item (`news`) the base text first
/// (`exe::comp_build_fate_news_text` with a7 = 0), and then, without returning: when `division` (the 7th argument, the
/// status update's result) is the Premier Division's id, outcome 1 in the play-off (stage 0) "{club} avoid relegation"
/// and any other "{club} relegated"; otherwise outcome 1 at stage 0 "{club} win promotion" (`group_qualify_text`: the
/// club's gender twice and short name, set as the text with the club's link) and anything else the base text again.
///
/// Defect of the original: with a news item and a fate of none of the play-off texts, the base text runs twice; with
/// a play-off text, the base text is written first and then replaced.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn first_division_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize, d: &FirstDivisionPlayOff) {
    if news != 0 {
        exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, news, text);
    }
    match first_division_fate_template(outcome as u8, stage as u8, division == read_u32(d.premier)) {
        Some(template) => {
            covered!("cx12_9 play-off fate text");
            group_qualify_text(club_id, template, text)
        }
        None => exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, news, text),
    }
}

/// The comparer of the First Division fate texts: without a news item, on the play-off texts, side by side
/// (`compare_text_writer`); the other paths only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_first_division_fate_news_text(name: &str, this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize,
        d: &FirstDivisionPlayOff, original: impl Fn(usize)) {
    if news != 0 || text == 0 || first_division_fate_template(outcome as u8, stage as u8, division == read_u32(d.premier)).is_none() {
        return original(text);
    }
    compare_text_writer(text, || original(text), |t| first_division_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, t, d),
        || format!("{}(club {}, outcome {}, stage {}, division {})", name, club_id, outcome as u8, stage as u8, division));
}

/// Writes the news text of a club's fate in the Northern Irish First Division and its play-off
/// (`first_division_fate_news_text` with `NORTHERN_IRISH_PLAY_OFF_DIVISIONS`).
/// Original: `NirFirst::build_fate_news_text` (0x78c4f0, nir_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn nir_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    first_division_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS)
}

/// The body of the First Division club progress: the club's entry in this competition's statistics
/// (`exe::comp_stats_find_club_entry`, unchecked) gets the current, best and worst codes. Stage 0xff (the league):
/// best `band` becomes `band` − 1 and worst `band` becomes `band` + 1. Stage 0 (the play-off): a Premier Division club
/// (its `club::DIVISION` id is the Premier's) writes into its entry in the Premier Division's statistics, each code 1
/// becoming `premier_codes[0]` and 2 `premier_codes[1]`; a First Division club doubles its three codes. Other stages:
/// the codes as they come.
pub(crate) unsafe fn first_division_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32, d: &FirstDivisionPlayOff) {
    let mut e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            if b == d.band {
                b = d.band - 1;
            }
            if w == d.band {
                w = d.band + 1;
            }
        }
        0 if read_u32(Club(club).division().addr()) == read_u32(d.premier) => {
            covered!("cx12_9 premier club play-off progress");
            e = exe::comp_stats_find_club_entry(League(comp_object_of_key(d.premier)).comp_stats(), club);
            let map = |v: u8| match v {
                1 => d.premier_codes[0],
                2 => d.premier_codes[1],
                _ => v,
            };
            (c, b, w) = (map(c), map(b), map(w));
        }
        0 => {
            covered!("cx12_9 first division club play-off progress");
            (c, b, w) = (c << 1, b << 1, w << 1); // cx12_9: the First Division club doubles its codes
        }
        _ => {}
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// The club's progress codes in the Northern Irish First Division (`first_division_set_club_progress` with
/// `NORTHERN_IRISH_PLAY_OFF_DIVISIONS`: the league band 2, best 2 → 1 and worst 2 → 3; a Premier club in the play-off 1 → 8 and
/// 2 → 10, in the Premier's statistics).
/// Original: `NirFirst::set_club_progress` (0x78c670, nir_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nir_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    first_division_set_club_progress(this, club, stage, current, best, worst, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS)
}

/// The comparer of the First Division club progress: side by side on the 3 bytes of the entry written (the Premier
/// Division's for a Premier club in the play-off).
pub(crate) unsafe fn compare_first_division_club_progress(name: &str, this: usize, club: usize, stage: u32, d: &FirstDivisionPlayOff, original: impl FnOnce(), copy: impl FnOnce()) {
    let premier_club = stage as u8 == 0 && read_u32(Club(club).division().addr()) == read_u32(d.premier);
    let stats = if premier_club { League(comp_object_of_key(d.premier)).comp_stats() } else { League(this).comp_stats() };
    let e = exe::comp_stats_find_club_entry(stats, club);
    if e == 0 {
        return original();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e + comp_stats_club::CURRENT_POSITION, 3)], original, copy);
    SCOREBOARD.record(same, || format!("{}({:#x}, {:#x}, stage {}) original={:x?} rust={:x?}", name, this, club, stage as u8, mo, mr));
}

/// Comparer for `nir_first_update_staff_records_for_status` (`compare_first_division_update_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_nir_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_NIR_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_first_division_update_staff_records("nir_first_update_staff_records_for_status", this, club, status, stage, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS, || o(this, club, status, stage, a4, a5, a6))
}

/// Comparer for `nir_first_build_fate_news_text` (`compare_first_division_fate_news_text`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_nir_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_NIR_FIRST_BUILD_FATE_NEWS_TEXT);
    compare_first_division_fate_news_text("nir_first_build_fate_news_text", this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS,
        |t| o(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, t));
}

/// Comparer for `nir_first_set_club_progress` (`compare_first_division_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nir_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NIR_FIRST_SET_CLUB_PROGRESS);
    compare_first_division_club_progress("nir_first_set_club_progress", this, club, stage, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS, || o(this, club, stage, current, best, worst),
        || nir_first_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx12_10: the Northern Irish Premier Division club progress (nir_prm.cpp) ----------

/// The body of the club progress of a Premier Division with a play-off place against the First Division (Northern
/// Ireland, Norway): the club's entry in this competition's statistics (`exe::comp_stats_find_club_entry`,
/// unchecked) gets the current code as it comes, the best code `play_off` becoming `best` and the worst code
/// `play_off` becoming `worst`, whatever the stage.
pub(crate) unsafe fn premier_play_off_progress(this: usize, club: usize, current: u32, best_code: u32, worst_code: u32, play_off: u8, best: u8, worst: u8) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let b = if best_code as u8 == play_off { best } else { best_code as u8 };
    let w = if worst_code as u8 == play_off { worst } else { worst_code as u8 };
    write_u8(e + comp_stats_club::CURRENT_POSITION, current as u8);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// The club's progress codes in the Northern Irish Premier Division (`premier_play_off_progress`): code 9 (the
/// play-off place) becomes 8 as the best and 10 as the worst.
/// Original: `NirPrm::set_club_progress` (0x78efe0, nir_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nir_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_10 northern irish premier progress");
    premier_play_off_progress(this, club, current, best, worst, 9, 8, 0xa) // cx12_10: the play-off place
}

/// Comparer for `nir_prm_set_club_progress`: side by side on the 3 bytes of the club's entry (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nir_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NIR_PRM_SET_CLUB_PROGRESS);
    compare_c1_club_progress("nir_prm_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || nir_prm_set_club_progress(this, club, stage, current, best, worst))
}
