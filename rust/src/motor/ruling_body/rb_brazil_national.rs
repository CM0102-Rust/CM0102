use super::*;

/// Builds the Brazilian national ruling body (`ruling_body_class_construct` with `BRAZIL_NATIONAL_RULING_BODY`).
/// Returns this.
/// Original: `RbBrazilNational::RbBrazilNational` (0x7dc080, rb_brazil_national.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_brazil_national_construct(this: usize, file: usize) -> usize {
    covered!("sx18_7 brazilian national body built");
    ruling_body_class_construct(this, file, &BRAZIL_NATIONAL_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_national_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_BRAZIL_NATIONAL_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &BRAZIL_NATIONAL_RULING_BODY, "rb_brazil_national_construct")
}

/// Applies a player's cards of one match under the Brazilian national rules (`brazil_card_verdict`).
/// Original: `RbBrazilNational::process_match_cards` (0x7dc0d0, rb_brazil_national.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_brazil_national_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| brazil_national_card_verdict(this, row, fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_national_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_BRAZIL_NATIONAL_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| brazil_national_card_verdict(this, row, fixture, e), "rb_brazil_national_process_match_cards");
}

/// The Brazilian card rules' verdict (national and regional, with their `rules`). A red card (exactly one) counts in
/// the entry; from the second one it also queues a points ban (`pending_points_ban`) from a week after today; it bans
/// for one match on the spot (reason 2, amount 1) and the match's bookings are not counted. Otherwise the match's
/// bookings add to the entry's count and every third one bans for one match (reason 1, amount 3), taking three off the
/// count. The ban starts today.
pub(crate) unsafe fn brazil_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize, rules: [u8; 4]) -> CardVerdict {
    let mut pending = Vec::new();
    let (reason, amount) = if row.red_card() == 1 {
        covered!("sx18_9 brazilian red card");
        let reds = read_u8(entry + ruling_body_entry::RED_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::RED_CARDS, reds);
        if reds > 1 { // sx18_9: the points ban from the second red card
            pending.extend(pending_points_ban(this, row, fixture, rules, || ban_start_in(7)));
        }
        (2, 1)
    } else {
        let bookings = row.yellow_cards();
        if bookings == 0 {
            return CardVerdict { pending, ban: None };
        }
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(bookings);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 != 0 {
            return CardVerdict { pending, ban: None };
        }
        covered!("sx18_9 brazilian booking ban");
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count.wrapping_sub(3));
        (1, 3)
    };
    CardVerdict { pending, ban: Some(ImmediateBan { matches: 1, reason, amount, rules, start: ban_start_today() }) }
}

/// The Brazilian national rules (`brazil_card_verdict` under the national rule set in the first slot).
pub(crate) unsafe fn brazil_national_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    brazil_card_verdict(this, MatchRecordRow(row), fixture, e, [BRAZIL_NATIONAL_RULING_BODY.rule_set, 0xff, 0xff, 0xff])
}

/// The Brazilian national ruling body: vtable 0x96ea94, record slot 0, rule set 6, ban scale 5, Brazil in South
/// America, league rule 6, cup rule 7, the South American rule 2.
pub(crate) const BRAZIL_NATIONAL_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ea94, record_slot: 0, rule_set: 6, scale: 5,
    nation: Some(KEY_NATION_BRAZIL), continent: Some(KEY_CONTINENT_SOUTH_AMERICA), league_rule: 6, cup_rule: 7, continental_rule: 2 };

/// Writes "Brazilian national" into the buffer as the body's name (`ruling_body_name`; under 20 bytes, the error box at line 0xbe).
/// Original: `RbBrazilNational::get_name` (0x7dc320, rb_brazil_national.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn rb_brazil_national_get_name(_this: usize, out: usize, len: i32, form: u32) -> u32 {
    ruling_body_name(out, len, form, RulingBodyName::Text(0xa79628), 0xa7963c, 0xbe)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_brazil_national_get_name(this: usize, out: usize, len: i32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32) -> u32>(IDX_RB_BRAZIL_NATIONAL_GET_NAME);
    compare_ruling_body_name(out, len, || o(this, out, len, form), |b| rb_brazil_national_get_name(this, b, len, form), "rb_brazil_national_get_name")
}
