use super::*;

/// Destroys the Italian Serie C2/B (`drop_stage_league_unchecked` with the vtable 0x96c750).
/// Original: `ItaSerC2b::~ItaSerC2b` (0x6575a0, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_c2b(this: usize) {
    drop_stage_league_unchecked(League(this), 0x96c750);
}

/// The scalar deleting destructor of the Italian Serie C2/B (`delete_through`).
/// Original: `ItaSerC2b::scalar_deleting_destructor` (0x657580, ita_ser_c2b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_c2b(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x6575a0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_c2b(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ITA_SER_C2B)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_c2b(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ITA_SER_C2B)(this, flags)
}

/// Builds the Italian Serie C2/B, as C2/A (ita_ser_c2b.cpp, the same box lines).
/// Original: `ItaSerC2b::ItaSerC2b` (0x657350, ita_ser_c2b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c2b(this: usize, year: u32, record: usize) -> usize {
    construct_italian_division(League(this), year, record, &SERIE_C2B_DIVISION)
}

/// Comparer for `construct_ita_ser_c2b`: the same.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c2b(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_SER_C2B);
    compare_italian_constructor("construct_ita_ser_c2b", League(this), year, record, &SERIE_C2B_DIVISION, || o(this, year, record))
}

/// Serie C2/B has 18 clubs, those whose division is `KEY_CLUB_COMP_ITALIAN_SERIE_C2_B`, in database order; no prize
/// fund and no TV money (`ita_ser_a_fill_league_table`: out of memory the ita_ser_c2b.cpp box of line 0x1bd). Returns 1
/// when the table filled up, otherwise 0.
/// Original: `ItaSerC2b::init_team_list` (0x657f50, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_create_table(this: usize) -> u32 {
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea75c, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B).unwrap_or(false) as u32
}

/// Comparer for `ita_ser_c2b_create_table`: only the original runs (it allocates), against the plan
/// (`ita_ser_a_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2B_CREATE_TABLE);
    ita_ser_a_compare_league_table("ita_ser_c2b_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, None, || o(this))
}

/// Sets up the Serie C2/B rules (`serie_c2_rules`) and builds the main-stage round table through virtual +0x3c into
/// +0xba (`ita_ser_a_apply_league_rules`); returns 1. In the list of Italian divisions (`ita_ser_c2a_set_up_rules`)
/// the previous one is Serie C2/A and the next one Serie C2/C.
/// Original: `ItaSerC2b::set_up_rules` (0x658050, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_set_up_rules(this: usize) -> u32 {
    covered!("cx11_4 serie c2 b rules");
    let rules = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C); // cx11_4: the C2/B links
    ita_ser_a_apply_league_rules(League(this), &rules)
}

/// Comparer for `ita_ser_c2b_set_up_rules`: a dry run side by side on the written fields (`ita_ser_a_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2B_SET_UP_RULES);
    let rules = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C);
    ita_ser_a_compare_league_rules("ita_ser_c2b_set_up_rules", League(this), rules, || o(this), || ita_ser_c2b_set_up_rules(this))
}

/// The Serie C2/B schedule, the same as C2/A's (ita_ser_c2b.cpp, the same box lines).
/// Original: `ItaSerC2b::create_schedule` (0x657660, ita_ser_c2b.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea75c, rows: [0xab, 0x155, 0x18f] }) // cx11_5: the C2/B schedule
}

/// Comparer for `ita_ser_c2b_create_schedule`: the same.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ITA_SER_C2B_CREATE_SCHEDULE);
    compare_c1_schedule("ita_ser_c2b_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c2b_create_schedule(this, stage, r, e, l))
}

/// The season turnover of Serie C2/B, as C2/A's with ItaSerC2b::init_team_list (0x657f50) and the ita_ser_c2b.cpp box
/// lines 0x226, 0x22d, 0x233 and 0x23a.
/// Original: `ItaSerC2b::start_new_season` (0x658100, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x657f50, 0x9ea75c, [0x226, 0x22d, 0x233, 0x23a], 1) { // cx11_6: the turnover of Serie C2 B
        return 0;
    }
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_c2b_start_new_season`: the same.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2B_START_NEW_SEASON);
    compare_state_league_new_season("ita_ser_c2b_start_new_season", League(this), || o(this))
}

/// The Serie C2/B stage advance, as C2/A's (`ita_ser_c1a_advance_stage_cql5_advance_stage`): the ita_ser_c2b.cpp box of
/// line 0x256 at the last stage; on reaching stage 0, the play-off and the play-out
/// (`ita_ser_c2b_create_playoff_stages`, 0x658350).
/// Original: `ItaSerC2b::advance_stage` (0x6582c0, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_advance_stage(this: usize) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea75c, 0x256, 0x658350)
}

/// The Serie C2/B end-of-league stages, as C2/A's (`create_serie_c2_playoff_stages`, ita_ser_c2b.cpp box lines 0x27b,
/// 0x28f and 0x2b2).
/// Original: `ItaSerC2b::create_playoff_stages` (0x658350, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_create_playoff_stages(this: usize) {
    covered!("cx11_8 serie c2 b end stages");
    create_serie_c2_playoff_stages(League(this), 0x9ea75c, [0x27b, 0x28f, 0x2b2]) // cx11_8: the C2/B end stages
}

/// Comparer for `ita_ser_c2b_advance_stage`: side by side on `league::CURRENT_STAGE` when no stage is created, else
/// only the original (`ita_ser_c1a_compare_advance_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2B_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_c2b_advance_stage", League(this), || o(this), || ita_ser_c2b_advance_stage(this))
}

/// Comparer for `ita_ser_c2b_create_playoff_stages`: only the original (`compare_serie_c2_playoff_stages`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_create_playoff_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2B_CREATE_PLAYOFF_STAGES);
    compare_serie_c2_playoff_stages("ita_ser_c2b_create_playoff_stages", League(this), || o(this))
}

/// The same rule in Serie C2/B.
/// Original: `ItaSerC2b::set_club_progress` (0x658640, ita_ser_c2b.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8) // cx11_9: the C2/B progress
}

/// Comparer for `ita_ser_c2b_set_club_progress`: the same.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_SER_C2B_SET_CLUB_PROGRESS);
    compare_c1_club_progress("ita_ser_c2b_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c2b_set_club_progress(this, club, stage, current, best, worst))
}

/// The 2001/02 Serie C2/B: the 306 matches (34 rounds of 9) fixed by club name (`set_up_fixed_fixtures_body`, Serie
/// C1's body, checked instruction by instruction: only the table, the source file and the box line 0x3d3 change); with a
/// name missing from the database the list is dropped and the league draws its schedule.
/// Original: `ItaSerC2b::load_fixed_fixtures` (0x658750, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_set_up_fixed_fixtures(this: usize) {
    covered!("cx11_12 serie c2 fixed calendar");
    set_up_fixed_fixtures_body(League(this), &SERIE_C2B_FIXTURES, 0x9ea75c, 0x3d3)
}

/// Comparer for `ita_ser_c2b_set_up_fixed_fixtures`: only the original runs (it allocates); afterwards the list is either dropped or has every
/// fixture with both clubs found (`fra_first_compare_fixed_fixtures`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_set_up_fixed_fixtures(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2B_SET_UP_FIXED_FIXTURES);
    fra_first_compare_fixed_fixtures("ita_ser_c2b_set_up_fixed_fixtures", League(this), || o(this))
}

/// The same for Serie C2/B (the box lines are also Serie C1/A's).
pub(crate) const SERIE_C2B_DIVISION: ItalianDivision = ItalianDivision {
    vtabela: 0x96c750,
    series: false,
    stages: 2,
    rules: 0x658050,
    table: 0x657f50,
    fixed: 0x658750, // cx11_2: the real 2001/02 C2/B calendar
    file: 0x9ea75c,
    rows: [0x49, 0x50, 0x5a, 0x63, 0x6a],
};
