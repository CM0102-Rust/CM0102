// ---------- sx04c_13: the Russian players of the month (award/russia_awards.cpp) ----------

/// The Russian month: except when the month ratings cover June (month 5), the player of the month of the Premier
/// Division (award 3) and of the First Division (award 6), each the best of the month ratings in its division with no
/// age limit (`award_month_best_player`). Never runs in the game: the Russian awards have no month ratings, so the base
/// daily update never calls it (defect of the original).
/// Original: `RussiaAwards::on_month_change` (0x7ec6c0, russia_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn russia_awards_on_month_change(this: usize) {
    if read_u8(read_usize(this + nation_awards_fields::MONTH_RATINGS) + month_ratings_fields::MONTH) == 5 {
        return;
    }
    covered!("sx04c_13 russian players of the month");
    award_month_best_player(this, nation_award(this, 3), KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION, -1);
    award_month_best_player(this, nation_award(this, 6), KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION, -1);
}

/// Comparer for `russia_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_russia_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUSSIA_AWARDS_ON_MONTH_CHANGE)(this)
}

// ---------- sx04c_15: the Scottish month awards (award/scotland_awards.cpp) ----------

/// The Scottish month: the manager of the month of each division (`award_month_manager`, awards 4, 10, 16 and 22),
/// then, division by division, the player of the month (no age limit) and the young player of the month (up to 21),
/// each the best of the month ratings in its division (`award_month_best_player`; awards 5 and 6, 11 and 12, 17 and
/// 18, 23 and 24).
/// Original: `ScotlandAwards::on_month_change` (0x7f6010, scotland_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn scotland_awards_on_month_change(this: usize) {
    covered!("sx04c_15 scottish month awards");
    for (d, key) in SCOTLAND_DIVISIONS.iter().enumerate() {
        award_month_manager(nation_award(this, scotland_block(d) + 1), *key);
    }
    for (d, key) in SCOTLAND_DIVISIONS.iter().enumerate() {
        award_month_best_player(this, nation_award(this, scotland_block(d) + 2), *key, -1);
        award_month_best_player(this, nation_award(this, scotland_block(d) + 3), *key, 0x15);
    }
}

/// Comparer for `scotland_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_scotland_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SCOTLAND_AWARDS_ON_MONTH_CHANGE)(this)
}

// ---------- sx21_10: the squad limits of Greek, Croatian and Polish matches (greece_rules.cpp, croatia_rules.cpp, poland_rules.cpp) ----------

/// Greece's squad limits of a match: five non-EU players (byte +5) in the Greek Premier Division, four elsewhere.
///
/// `GREECE_RULES::fill_squad_restrictions(fixture, out)`, the vtable slot
/// `transfer_rules_vtable::FILL_SQUAD_RESTRICTIONS` of Greece: the 42-byte record at 0xff, then byte +5
/// [inference: the non-EU limit] 5 when the fixture's `comp_id()` is `KEY_CLUB_COMP_GREEK_PREMIER_DIVISION`, else 4
/// (also without a fixture).
/// Original: `GREECE_RULES::fill_squad_restrictions` (0x5ed020, greece_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn greece_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_10 greece squad limits");
    let top = fixture != 0 && Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_GREEK_PREMIER_DIVISION);
    fill_squad_restrictions_with(out, &[(5, if top { 5 } else { 4 })]); // sx21_10: five in the top flight, else four
}

/// Comparer for `greece_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_greece_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_GREECE_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("greece_rules_fill_squad_restrictions", o, greece_rules_fill_squad_restrictions, this, fixture, out);
}

/// Croatia's squad limits of a match: four foreign players (byte +0) in every competition.
///
/// `CROATIA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +0 [inference: the
/// foreign limit] 4. The fixture is not read.
/// Original: `CROATIA_RULES::fill_squad_restrictions` (0x518620, croatia_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn croatia_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_10 croatia squad limits");
    fill_squad_restrictions_with(out, &[(0, 4)]); // sx21_10: four foreign players in Croatia
}

/// Comparer for `croatia_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_croatia_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_CROATIA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("croatia_rules_fill_squad_restrictions", o, croatia_rules_fill_squad_restrictions, this, fixture, out);
}

/// Poland's squad limits of a match: five foreign players (byte +2) in every competition.
///
/// `POLAND_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +2 [inference: the
/// foreign limit in the match squad] 5. The fixture is not read.
/// Original: `POLAND_RULES::fill_squad_restrictions` (0x7cd960, poland_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn poland_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_10 poland squad limits");
    fill_squad_restrictions_with(out, &[(2, 5)]); // sx21_10: five foreign players in Poland
}

/// Comparer for `poland_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_poland_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POLAND_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("poland_rules_fill_squad_restrictions", o, poland_rules_fill_squad_restrictions, this, fixture, out);
}

// ---------- sx21_11: the squad limits of Russian and Turkish matches and the Greek loan check (russia_rules.cpp, turkey_rules.cpp, greece_rules.cpp) ----------

/// Russia's squad limits of a match: three foreign players (byte +2) in the Russian First Division, no limit elsewhere.
///
/// `RUSSIA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and, with a fixture whose
/// `comp_id()` is `KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION`, byte +2 [inference: the foreign limit in the match squad] 3.
/// Original: `RUSSIA_RULES::fill_squad_restrictions` (0x7ec950, russia_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn russia_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_11 russia squad limits");
    fill_squad_restrictions_with(out, &[]);
    if fixture != 0 && Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION) {
        write_u8(out + 2, 3); // sx21_11: three foreign players in the Russian top flight
    }
}

/// Comparer for `russia_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_russia_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RUSSIA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("russia_rules_fill_squad_restrictions", o, russia_rules_fill_squad_restrictions, this, fixture, out);
}

/// Turkey's squad limits of a match: six foreign players (byte +2) in the Premier Division and the FA Cup, none in the
/// division below, and an age rule in reserve matches.
///
/// `TURKEY_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff; by the fixture's `comp_id()`:
/// `KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION` or `KEY_CLUB_COMP_TURKISH_FA_CUP`, byte +2 [inference: the foreign limit in
/// the match squad] 6; `KEY_CLUB_COMP_TURKISH_UNMATCHED_A` (the division below), byte +2 0; otherwise, when the id of
/// the fixture's `competition()` is `KEY_CLUB_COMP_RESERVE`: byte +0x16 21 and +0x17 0 [inference: an age limit and how
/// many may be older] and the dword +0x26 that key's value [inference: the competition the rule belongs to].
/// Original: `TURKEY_RULES::fill_squad_restrictions` (0x9021d0, turkey_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn turkey_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_11 turkey squad limits");
    fill_squad_restrictions_with(out, &[]);
    let game = Fixture(fixture);
    let id = game.comp_id() as u32;
    if id == read_u32(KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION) || id == read_u32(KEY_CLUB_COMP_TURKISH_FA_CUP) {
        write_u8(out + 2, 6); // sx21_11: six foreign players in the Turkish top flight
    } else if id == read_u32(KEY_CLUB_COMP_TURKISH_UNMATCHED_A) {
        write_u8(out + 2, 0);
    } else if read_u32(game.competition().addr()) == read_u32(KEY_CLUB_COMP_RESERVE) {
        write_u8(out + 0x16, 0x15); // sx21_11: the reserve age rule
        write_u8(out + 0x17, 0);
        write_u32(out + 0x26, read_u32(KEY_CLUB_COMP_RESERVE));
    }
}

/// Comparer for `turkey_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_turkey_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_TURKEY_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("turkey_rules_fill_squad_restrictions", o, turkey_rules_fill_squad_restrictions, this, fixture, out);
}

/// Greece's loan check: every loan is allowed.
///
/// `GREECE_RULES::can_loan_player(_club, _player, _msg, _reason)`, the vtable slot `transfer_rules_vtable::CAN_LOAN_PLAYER`
/// shared by the Greek, Croatian and Polish rules: returns 1.
/// Original: `GREECE_RULES::can_loan_player` (0x5ed060, greece_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn greece_rules_can_loan_player(_this: usize, _club: usize, _player: usize, _msg: usize, _reason: *mut u16) -> u32 {
    covered!("sx21_11 greece loan check");
    1 // sx21_11: Greek loans are allowed
}

/// Comparer for `greece_rules_can_loan_player`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_greece_rules_can_loan_player(this: usize, club: usize, player: usize, msg: usize, reason: *mut u16) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_GREECE_RULES_CAN_LOAN_PLAYER)(this, club, player, msg, reason);
    let c = greece_rules_can_loan_player(this, club, player, msg, reason);
    SCOREBOARD.record(r == c, || format!("greece_rules_can_loan_player(club {:#x}, player {:#x}) original={} rust={}", club, player, r, c));
    r
}

// ---------- cx02_19: the Greek Cup staff records, progress codes and bench (gre_cup.cpp) ----------

/// The Greek Cup staff records: `italian_cup_staff_records` with the knockout at stage 10 and the group qualification
/// round 0x14 (checked instruction by instruction against ItaCup::update_staff_records_for_status: only the stage and
/// the round change). Returns 0.
/// Original: `GreCup::update_staff_records_for_status` (0x5e9ca0, gre_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn gre_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    italian_cup_staff_records(this, club, outcome, stage, game, final_, 10, 0x14, "cx02_19 greek cup group qualified")
}

/// The Greek Cup: ten groups (stages 0 to 9); the group places 1 and 2 become 1 (best) or 17, 3 and 4 become 21 and 30.
pub(crate) const GREEK_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 10, current: &[17, 17, 21, 30], best: &[1, 1, 21, 30], worst: &[17, 17, 21, 30] };

/// The Greek Cup progress codes (`set_group_cup_club_progress` with `GREEK_CUP_PROGRESS`).
/// Original: `GreCup::set_club_progress` (0x5ea2d0, gre_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn gre_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &GREEK_CUP_PROGRESS)
}

/// The Greek Cup bench for a fixture: the low byte of the fixture's `SQUAD_RULES` becomes 0x77 (7 substitutes named, 7
/// substitutions) in the rounds named 0xa (`fixture::ROUND_NAME`) and 0x37 (7 named, 3 substitutions) in the others;
/// the high byte kept.
/// Original: `GreCup::set_fixture_substitutes` (0x5ea3d0, gre_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn gre_cup_set_fixture_substitutes(_this: usize, fixture: usize) {
    let fixture = Fixture(fixture);
    let bench = if fixture.round_name() == 0xa { 0x77 } else { 0x37 };
    fixture.set_squad_rules((fixture.squad_rules() & 0xff00) | bench);
}

pub(crate) unsafe extern "thiscall" fn compare_gre_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_GRE_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("gre_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_gre_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_GRE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("gre_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || gre_cup_set_club_progress(this, club, stage, current, best, worst));
}

/// Comparer for `gre_cup_set_fixture_substitutes`: the fixture's `SQUAD_RULES` word side by side.
pub(crate) unsafe extern "thiscall" fn compare_gre_cup_set_fixture_substitutes(this: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_GRE_CUP_SET_FIXTURE_SUBSTITUTES);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(fixture + fixture::SQUAD_RULES, 2)], || o(this, fixture), || gre_cup_set_fixture_substitutes(this, fixture));
    SCOREBOARD.record(same, || format!("gre_cup_set_fixture_substitutes({:#x}): original {:x?} rust {:x?}", fixture, mo, mr));
}

// ---------- cx02_20: the Greek Cup fate news (gre_cup.cpp) ----------

/// The Greek Cup fate news: `group_cup_fate_news_text` with the knockout at stage 10 and "through to second round"
/// (0x9a7e24).
/// Original: `GreCup::build_fate_news_text` (0x5e9140, gre_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn gre_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 10, 0x9a7e24)
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_gre_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("gre_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_GRE_CUP_BUILD_FATE_NEWS_TEXT), gre_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 10)
}
