use super::*;

/// Builds the German cup ruling body (`ruling_body_class_construct` with `GERMANY_CUP_RULING_BODY`). Returns this.
/// Original: `RbGermanyCup::RbGermanyCup` (0x7de2e0, rb_germany_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_germany_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_14 german cup body built");
    ruling_body_class_construct(this, file, &GERMANY_CUP_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_GERMANY_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &GERMANY_CUP_RULING_BODY, "rb_germany_cup_construct")
}

/// Applies a player's cards of one match under the German cup rules (`germany_card_verdict`).
/// Original: `RbGermanyCup::process_match_cards` (0x7de330, rb_germany_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_germany_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    covered!("sx18_15 german cup cards");
    run_card_rules(this, row, fixture, |e| germany_cup_card_verdict(this, row, fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_GERMANY_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| germany_cup_card_verdict(this, row, fixture, e), "rb_germany_cup_process_match_cards");
}

/// The German card rules' verdict (league and cup). A booking adds one to the entry's count and every fifth bans for
/// one match (reason 1, amount 5). A red card (exactly one) queues a points ban (`pending_points_ban`, under
/// `pending_rules`) from a week after today and bans for one more match (reason 2, amount 1). The ban starts today,
/// under `rules(straight)`: whether the red card came with no booking (a straight red card also counts in the other
/// competition).
pub(crate) unsafe fn germany_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize, pending_rules: [u8; 4], rules: impl FnOnce(bool) -> [u8; 4]) -> CardVerdict {
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 5 == 0 { // sx18_14: every fifth German booking
            covered!("sx18_14 german booking ban");
            matches = 1;
            reason = 1;
            amount = 5;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_14 german red card");
        reason = 2;
        pending.extend(pending_points_ban(this, row, fixture, pending_rules, || ban_start_in_weeks(1)));
        matches += 1;
        amount = 1;
    }
    let straight = row.red_card() != 0 && row.yellow_cards() == 0;
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules: rules(straight), start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// The German cup rules: the pending ban under the cup rule set; the ban under the cup rule set, and the league's too
/// for a straight red card.
pub(crate) unsafe fn germany_cup_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    let (league, cup) = (GERMANY_LEAGUE_RULING_BODY.rule_set, GERMANY_CUP_RULING_BODY.rule_set);
    germany_card_verdict(this, MatchRecordRow(row), fixture, e, [0xff, cup, 0xff, 0xff],
        |straight| [if straight { league } else { 0xff }, cup, 0xff, 0xff]) // sx18_15: a straight red card counts in the league too
}

/// Writes "German cup" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xba).
/// Original: `RbGermanyCup::get_name` (0x7de580, rb_germany_cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_germany_cup_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79898), 0xa798a4, 0xba)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_germany_cup_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_GERMANY_CUP_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_germany_cup_get_name(this, b, len, form), "rb_germany_cup_get_name")
}
