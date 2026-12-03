use super::*;

/// Destroys the Italian Serie C2/C: the table, the round dates, every stage up to the current one, the stage vector
/// (not tested nor cleared) and the statistics, then League::~League (`drop_stage_league_unchecked` with the vtable
/// 0x96c804).
/// Original: `ItaSerC2c::~ItaSerC2c` (0x65b730, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_c2c(this: usize) {
    covered!("cx12_1 italian serie c2/c destroyed");
    drop_stage_league_unchecked(League(this), 0x96c804);
}

/// The scalar deleting destructor of the Italian Serie C2/C (`delete_through`).
/// Original: `ItaSerC2c::scalar_deleting_destructor` (0x65b710, ita_ser_c2c.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_c2c(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x65b730)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_c2c(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ITA_SER_C2C)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_c2c(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ITA_SER_C2C)(this, flags)
}

/// Builds the Italian Serie C2/C (`construct_italian_division`), as C2/A (`construct_ita_ser_c2a`): the league base, the
/// database record, the vtable, the year and discipline rule 0x11; with no saved state, stage 0xff, current stage −1, 2
/// stages, the rules, the table, the real 2001/02 calendar by club names, the fixtures, the order, the statistics and the
/// predicted positions. Each step that returns 0 shows its error box (ita_ser_c2c.cpp, lines 0x49, 0x50, 0x5a, 0x63 and
/// 0x6a) and stops. Returns this.
/// Original: `ItaSerC2c::ItaSerC2c` (0x65b4e0, ita_ser_c2c.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c2c(this: usize, year: u32, record: usize) -> usize {
    covered!("cx12_3 serie c2 c built");
    construct_italian_division(League(this), year, record, &SERIE_C2C_DIVISION)
}

/// Serie C2/C has 18 clubs, those whose division is `KEY_CLUB_COMP_ITALIAN_SERIE_C2_C`, in database order; no prize
/// fund and no TV money (`ita_ser_a_fill_league_table`: out of memory the ita_ser_c2c.cpp box of line 0x1bd). Returns 1
/// when the table filled up, otherwise 0.
/// Original: `ItaSerC2c::init_team_list` (0x65c0e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_create_table(this: usize) -> u32 {
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea83c, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C).unwrap_or(false) as u32
}

/// Sets up the Serie C2/C rules (`serie_c2c_rules`: 2 legs, 3 points for a win and 1 for a draw, tie-breaks 1 and 2,
/// 1 promoted, 4 in the promotion play-off, 4 in the relegation play-out and 1 relegated, below Serie C2/B and above
/// nothing) and builds the main-stage round table through virtual +0x3c into +0xba (`ita_ser_a_apply_league_rules`);
/// returns 1.
/// Original: `ItaSerC2c::set_up_rules` (0x65c1e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_set_up_rules(this: usize) -> u32 {
    covered!("cx12_3 serie c2 c rules");
    ita_ser_a_apply_league_rules(League(this), &serie_c2c_rules(this))
}

/// Comparer for `construct_ita_ser_c2c`: only the original runs (it allocates), checked by `compare_italian_constructor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c2c(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_SER_C2C);
    compare_italian_constructor("construct_ita_ser_c2c", League(this), year, record, &SERIE_C2C_DIVISION, || o(this, year, record))
}

/// Comparer for `ita_ser_c2c_create_table`: only the original runs (it allocates), against the plan
/// (`ita_ser_a_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2C_CREATE_TABLE);
    ita_ser_a_compare_league_table("ita_ser_c2c_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C, None, || o(this))
}

/// Comparer for `ita_ser_c2c_set_up_rules`: a dry run side by side on the written fields (`ita_ser_a_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2C_SET_UP_RULES);
    ita_ser_a_compare_league_rules("ita_ser_c2c_set_up_rules", League(this), serie_c2c_rules(this), || o(this), || ita_ser_c2c_set_up_rules(this))
}

/// The Serie C2/C schedule, the same as C2/A's (`create_c1_schedule`, checked instruction by instruction: only the
/// source file changes; the box lines are C1/A's). By stage: −1, the league (34 rounds from 5 September to 7 May, extra
/// 0); 0, the promotion play-off (2 two-legged rounds, the semi-finals on 21 and 28 May and the final on 4 and 11 June,
/// extra 0xa0); 1, the relegation play-out (1 two-legged round on the semi-final dates, extra 0); any other stage
/// returns 0 and writes nothing. Out of memory: the ita_ser_c2c.cpp box of the stage's line (0xab, 0x155, 0x18f) and 0.
/// Original: `ItaSerC2c::create_schedule` (0x65b7f0, ita_ser_c2c.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    covered!("cx12_4 serie c2 c schedule");
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea83c, rows: [0xab, 0x155, 0x18f] }) // cx12_4: the C2/C schedule
}

/// The season turnover of Serie C2/C, as C2/A's (`ita_ser_c2a_start_new_season`, checked instruction by instruction:
/// only the table routine ItaSerC2c::init_team_list (0x65c0e0) and the source file change; the box lines 0x220, 0x227,
/// 0x22d and 0x234 are the same): `league::SEASON_CLOSED` = 0, `rebuild_season` and
/// `set_expectations_and_renew_officials`, whose eax it returns. After a box the copy returns 0 (the original returns the
/// box's eax; the turnover's caller does not read it).
/// Original: `ItaSerC2c::start_new_season` (0x65c290, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x65c0e0, 0x9ea83c, [0x220, 0x227, 0x22d, 0x234], 1) { // cx12_4: the turnover of Serie C2 C
        return 0;
    }
    covered!("cx12_4 serie c2 c rollover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_c2c_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ITA_SER_C2C_CREATE_SCHEDULE);
    compare_c1_schedule("ita_ser_c2c_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c2c_create_schedule(this, stage, r, e, l))
}

/// Comparer for `ita_ser_c2c_start_new_season`: only the original runs (it frees and rebuilds the league); the year
/// must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2C_START_NEW_SEASON);
    compare_state_league_new_season("ita_ser_c2c_start_new_season", League(this), || o(this))
}

/// The Serie C2/C stage advance (`ita_ser_c1a_advance_stage_cql5_advance_stage`, Serie C1's body, checked instruction
/// by instruction): at the last stage the ita_ser_c2c.cpp box of line 0x250; otherwise the next stage and, on reaching
/// stage 0 (the league is over), the play-off and the play-out (`ita_ser_c2c_create_playoff_stages`, 0x65c4e0).
/// Original: `ItaSerC2c::advance_stage` (0x65c450, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_advance_stage(this: usize) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea83c, 0x250, 0x65c4e0)
}

/// The Serie C2/C end-of-league stages, as the other C2 groups' (`create_serie_c2_playoff_stages`, ita_ser_c2c.cpp box
/// lines 0x275, 0x289 and 0x2ac): 2nd v 5th and 3rd v 4th play the promotion play-off; 14th v 17th and 15th v 16th play
/// the relegation play-out.
/// Original: `ItaSerC2c::create_playoff_stages` (0x65c4e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_create_playoff_stages(this: usize) {
    covered!("cx12_5 serie c2 c end stages");
    create_serie_c2_playoff_stages(League(this), 0x9ea83c, [0x275, 0x289, 0x2ac]) // cx12_5: the C2/C end stages
}

/// The club's place forecast in Serie C2/C, the same rule as Serie C1's and the other C2 groups' (`set_c1_club_progress`,
/// checked instruction by instruction, jump tables included): in the league, best and worst place become bands (2 to 5,
/// the promotion play-off: best 2, worst 5; 14 to 17, the play-out: best 14, worst 17); in the play-off, the three
/// places + 1; in the play-out, best 1 becomes 14 and 2 becomes 16; written to the club's entry in the competition
/// statistics (current, best, worst).
/// Original: `ItaSerC2c::set_club_progress` (0x65c7d0, ita_ser_c2c.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_5 serie c2 c progress");
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8) // cx12_5: the C2/C progress
}

/// Comparer for `ita_ser_c2c_advance_stage`: side by side on `league::CURRENT_STAGE` when no stage is created, else
/// only the original (`ita_ser_c1a_compare_advance_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2C_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_c2c_advance_stage", League(this), || o(this), || ita_ser_c2c_advance_stage(this))
}

/// Comparer for `ita_ser_c2c_create_playoff_stages`: only the original (`compare_serie_c2_playoff_stages`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_create_playoff_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2C_CREATE_PLAYOFF_STAGES);
    compare_serie_c2_playoff_stages("ita_ser_c2c_create_playoff_stages", League(this), || o(this))
}

/// Comparer for `ita_ser_c2c_set_club_progress`: side by side on the 3 bytes of the club's entry
/// (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_SER_C2C_SET_CLUB_PROGRESS);
    compare_c1_club_progress("ita_ser_c2c_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c2c_set_club_progress(this, club, stage, current, best, worst))
}

/// The 2001/02 Serie C2/C: the 306 matches (34 rounds of 9) fixed by club name (`set_up_fixed_fixtures_body`, Serie
/// C1's body, checked instruction by instruction: only the table, the source file and the box line 0x3cd change); with
/// a name missing from the database the list is dropped and the league draws its schedule.
/// Original: `ItaSerC2c::load_fixed_fixtures` (0x65c8e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_set_up_fixed_fixtures(this: usize) {
    covered!("cx12_6 serie c2 c fixed calendar");
    set_up_fixed_fixtures_body(League(this), &SERIE_C2C_FIXTURES, 0x9ea83c, 0x3cd)
}

/// Comparer for `ita_ser_c2c_set_up_fixed_fixtures`: only the original runs (it allocates); afterwards the list is
/// either dropped or has every fixture with both clubs found (`fra_first_compare_fixed_fixtures`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_set_up_fixed_fixtures(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2C_SET_UP_FIXED_FIXTURES);
    fra_first_compare_fixed_fixtures("ita_ser_c2c_set_up_fixed_fixtures", League(this), || o(this))
}

/// The rule writes of Serie C2/C: those of the other C2 groups (`serie_c2_rules`) with Serie C2/B above and nothing
/// below (`league::LOWER_DIVISION_ID` = −1): C2/C is the last of the Italian divisions.
pub(crate) unsafe fn serie_c2c_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B);
    *v.last_mut().unwrap() = (league::LOWER_DIVISION_ID, 4, 0xffff_ffff); // cx12_3: nothing below Serie C2/C
    v
}

/// What the Serie C2/C constructor passes to `construct_italian_division`: the vtable, the league and 2 stages (the
/// promotion play-off and the relegation play-out), its rules, table and real 2001/02 calendar, the source file and the
/// box lines (the same as Serie C1/A's).
pub(crate) const SERIE_C2C_DIVISION: ItalianDivision = ItalianDivision {
    vtabela: 0x96c804,
    series: false,
    stages: 2,
    rules: 0x65c1e0,
    table: 0x65c0e0,
    fixed: 0x65c8e0, // cx12_3: the real 2001/02 C2/C calendar
    file: 0x9ea83c,
    rows: [0x49, 0x50, 0x5a, 0x63, 0x6a],
};

/// The 306 fixed matches of the 2001/02 Serie C2/C (day, month with 0 = January, year, home, away), with the club
/// names in the exe's `.rdata`, in the original routine's order (extracted from the disassembly and checked: the vector
/// positions go in steps of 16; the same extraction gives back `SERIE_C2B_FIXTURES` exactly).
pub(crate) const SERIE_C2C_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea918, 0x9ea924), // Acireale × Fidelis Andria
    (2, 8, 2001, 0x9ea900, 0x9ea90c), // Campobasso × Igea Virtus
    (2, 8, 2001, 0x9ea8e8, 0x9ea8f4), // Catanzaro × Giugliano
    (2, 8, 2001, 0x9ea8d8, 0x9ea8e0), // Cavese × Martina
    (2, 8, 2001, 0x9ea8c4, 0x9ea8cc), // Foggia × Puteolana
    (2, 8, 2001, 0x9ea8b0, 0x9ea8bc), // Frosinone × Paternò
    (2, 8, 2001, 0x9ea8a0, 0x9ea8a8), // Gela × Fasano
    (2, 8, 2001, 0x9ea890, 0x9ea898), // Nardò × Palmese
    (2, 8, 2001, 0x9ea878, 0x9ea880), // Tricase × Sant'Anastasia
    (9, 8, 2001, 0x9ea8a8, 0x9ea890), // Fasano × Nardò
    (9, 8, 2001, 0x9ea924, 0x9ea8b0), // Fidelis Andria × Frosinone
    (9, 8, 2001, 0x9ea8f4, 0x9ea918), // Giugliano × Acireale
    (9, 8, 2001, 0x9ea90c, 0x9ea8c4), // Igea Virtus × Foggia
    (9, 8, 2001, 0x9ea8e0, 0x9ea8a0), // Martina × Gela
    (9, 8, 2001, 0x9ea898, 0x9ea8e8), // Palmese × Catanzaro
    (9, 8, 2001, 0x9ea8bc, 0x9ea900), // Paternò × Campobasso
    (9, 8, 2001, 0x9ea8cc, 0x9ea878), // Puteolana × Tricase
    (9, 8, 2001, 0x9ea880, 0x9ea8d8), // Sant'Anastasia × Cavese
    (16, 8, 2001, 0x9ea918, 0x9ea8bc), // Acireale × Paternò
    (16, 8, 2001, 0x9ea900, 0x9ea8cc), // Campobasso × Puteolana
    (16, 8, 2001, 0x9ea8e8, 0x9ea8a8), // Catanzaro × Fasano
    (16, 8, 2001, 0x9ea924, 0x9ea8e0), // Fidelis Andria × Martina
    (16, 8, 2001, 0x9ea8c4, 0x9ea8f4), // Foggia × Giugliano
    (16, 8, 2001, 0x9ea8b0, 0x9ea90c), // Frosinone × Igea Virtus
    (16, 8, 2001, 0x9ea8a0, 0x9ea880), // Gela × Sant'Anastasia
    (16, 8, 2001, 0x9ea890, 0x9ea8d8), // Nardò × Cavese
    (16, 8, 2001, 0x9ea878, 0x9ea898), // Tricase × Palmese
    (23, 8, 2001, 0x9ea8d8, 0x9ea8a0), // Cavese × Gela
    (23, 8, 2001, 0x9ea8a8, 0x9ea878), // Fasano × Tricase
    (23, 8, 2001, 0x9ea8f4, 0x9ea8b0), // Giugliano × Frosinone
    (23, 8, 2001, 0x9ea90c, 0x9ea924), // Igea Virtus × Fidelis Andria
    (23, 8, 2001, 0x9ea8e0, 0x9ea8e8), // Martina × Catanzaro
    (23, 8, 2001, 0x9ea898, 0x9ea900), // Palmese × Campobasso
    (23, 8, 2001, 0x9ea8bc, 0x9ea8c4), // Paternò × Foggia
    (23, 8, 2001, 0x9ea8cc, 0x9ea918), // Puteolana × Acireale
    (23, 8, 2001, 0x9ea880, 0x9ea890), // Sant'Anastasia × Nardò
    (30, 8, 2001, 0x9ea918, 0x9ea880), // Acireale × Sant'Anastasia
    (30, 8, 2001, 0x9ea900, 0x9ea8a8), // Campobasso × Fasano
    (30, 8, 2001, 0x9ea8e8, 0x9ea8a0), // Catanzaro × Gela
    (30, 8, 2001, 0x9ea924, 0x9ea8f4), // Fidelis Andria × Giugliano
    (30, 8, 2001, 0x9ea8c4, 0x9ea898), // Foggia × Palmese
    (30, 8, 2001, 0x9ea8b0, 0x9ea878), // Frosinone × Tricase
    (30, 8, 2001, 0x9ea890, 0x9ea8e0), // Nardò × Martina
    (30, 8, 2001, 0x9ea8bc, 0x9ea90c), // Paternò × Igea Virtus
    (30, 8, 2001, 0x9ea8cc, 0x9ea8d8), // Puteolana × Cavese
    (7, 9, 2001, 0x9ea8d8, 0x9ea900), // Cavese × Campobasso
    (7, 9, 2001, 0x9ea8a8, 0x9ea8b0), // Fasano × Frosinone
    (7, 9, 2001, 0x9ea8a0, 0x9ea8c4), // Gela × Foggia
    (7, 9, 2001, 0x9ea90c, 0x9ea8f4), // Igea Virtus × Giugliano
    (7, 9, 2001, 0x9ea8e0, 0x9ea8bc), // Martina × Paternò
    (7, 9, 2001, 0x9ea890, 0x9ea8e8), // Nardò × Catanzaro
    (7, 9, 2001, 0x9ea898, 0x9ea924), // Palmese × Fidelis Andria
    (7, 9, 2001, 0x9ea880, 0x9ea8cc), // Sant'Anastasia × Puteolana
    (7, 9, 2001, 0x9ea878, 0x9ea918), // Tricase × Acireale
    (14, 9, 2001, 0x9ea918, 0x9ea8a0), // Acireale × Gela
    (14, 9, 2001, 0x9ea900, 0x9ea890), // Campobasso × Nardò
    (14, 9, 2001, 0x9ea924, 0x9ea8c4), // Fidelis Andria × Foggia
    (14, 9, 2001, 0x9ea8b0, 0x9ea8e8), // Frosinone × Catanzaro
    (14, 9, 2001, 0x9ea8f4, 0x9ea8cc), // Giugliano × Puteolana
    (14, 9, 2001, 0x9ea90c, 0x9ea880), // Igea Virtus × Sant'Anastasia
    (14, 9, 2001, 0x9ea898, 0x9ea8d8), // Palmese × Cavese
    (14, 9, 2001, 0x9ea8bc, 0x9ea8a8), // Paternò × Fasano
    (14, 9, 2001, 0x9ea878, 0x9ea8e0), // Tricase × Martina
    (21, 9, 2001, 0x9ea8e8, 0x9ea918), // Catanzaro × Acireale
    (21, 9, 2001, 0x9ea8d8, 0x9ea878), // Cavese × Tricase
    (21, 9, 2001, 0x9ea8a8, 0x9ea8f4), // Fasano × Giugliano
    (21, 9, 2001, 0x9ea8c4, 0x9ea900), // Foggia × Campobasso
    (21, 9, 2001, 0x9ea8a0, 0x9ea8bc), // Gela × Paternò
    (21, 9, 2001, 0x9ea8e0, 0x9ea90c), // Martina × Igea Virtus
    (21, 9, 2001, 0x9ea890, 0x9ea924), // Nardò × Fidelis Andria
    (21, 9, 2001, 0x9ea8cc, 0x9ea8b0), // Puteolana × Frosinone
    (21, 9, 2001, 0x9ea880, 0x9ea898), // Sant'Anastasia × Palmese
    (28, 9, 2001, 0x9ea918, 0x9ea8c4), // Acireale × Foggia
    (28, 9, 2001, 0x9ea924, 0x9ea900), // Fidelis Andria × Campobasso
    (28, 9, 2001, 0x9ea8b0, 0x9ea890), // Frosinone × Nardò
    (28, 9, 2001, 0x9ea8f4, 0x9ea8a0), // Giugliano × Gela
    (28, 9, 2001, 0x9ea90c, 0x9ea8d8), // Igea Virtus × Cavese
    (28, 9, 2001, 0x9ea898, 0x9ea8a8), // Palmese × Fasano
    (28, 9, 2001, 0x9ea8bc, 0x9ea8cc), // Paternò × Puteolana
    (28, 9, 2001, 0x9ea880, 0x9ea8e0), // Sant'Anastasia × Martina
    (28, 9, 2001, 0x9ea878, 0x9ea8e8), // Tricase × Catanzaro
    (4, 10, 2001, 0x9ea900, 0x9ea918), // Campobasso × Acireale
    (4, 10, 2001, 0x9ea8e8, 0x9ea8bc), // Catanzaro × Paternò
    (4, 10, 2001, 0x9ea8d8, 0x9ea8f4), // Cavese × Giugliano
    (4, 10, 2001, 0x9ea8a8, 0x9ea880), // Fasano × Sant'Anastasia
    (4, 10, 2001, 0x9ea8c4, 0x9ea8b0), // Foggia × Frosinone
    (4, 10, 2001, 0x9ea8a0, 0x9ea878), // Gela × Tricase
    (4, 10, 2001, 0x9ea8e0, 0x9ea898), // Martina × Palmese
    (4, 10, 2001, 0x9ea890, 0x9ea90c), // Nardò × Igea Virtus
    (4, 10, 2001, 0x9ea8cc, 0x9ea924), // Puteolana × Fidelis Andria
    (11, 10, 2001, 0x9ea8d8, 0x9ea8a8), // Cavese × Fasano
    (11, 10, 2001, 0x9ea8b0, 0x9ea918), // Frosinone × Acireale
    (11, 10, 2001, 0x9ea8f4, 0x9ea900), // Giugliano × Campobasso
    (11, 10, 2001, 0x9ea90c, 0x9ea8cc), // Igea Virtus × Puteolana
    (11, 10, 2001, 0x9ea8e0, 0x9ea8c4), // Martina × Foggia
    (11, 10, 2001, 0x9ea898, 0x9ea8a0), // Palmese × Gela
    (11, 10, 2001, 0x9ea8bc, 0x9ea924), // Paternò × Fidelis Andria
    (11, 10, 2001, 0x9ea880, 0x9ea8e8), // Sant'Anastasia × Catanzaro
    (11, 10, 2001, 0x9ea878, 0x9ea890), // Tricase × Nardò
    (18, 10, 2001, 0x9ea918, 0x9ea90c), // Acireale × Igea Virtus
    (18, 10, 2001, 0x9ea900, 0x9ea8b0), // Campobasso × Frosinone
    (18, 10, 2001, 0x9ea8e8, 0x9ea8d8), // Catanzaro × Cavese
    (18, 10, 2001, 0x9ea8a8, 0x9ea8e0), // Fasano × Martina
    (18, 10, 2001, 0x9ea924, 0x9ea880), // Fidelis Andria × Sant'Anastasia
    (18, 10, 2001, 0x9ea8c4, 0x9ea878), // Foggia × Tricase
    (18, 10, 2001, 0x9ea8a0, 0x9ea890), // Gela × Nardò
    (18, 10, 2001, 0x9ea8f4, 0x9ea8bc), // Giugliano × Paternò
    (18, 10, 2001, 0x9ea8cc, 0x9ea898), // Puteolana × Palmese
    (25, 10, 2001, 0x9ea8e8, 0x9ea900), // Catanzaro × Campobasso
    (25, 10, 2001, 0x9ea8d8, 0x9ea8bc), // Cavese × Paternò
    (25, 10, 2001, 0x9ea8a8, 0x9ea918), // Fasano × Acireale
    (25, 10, 2001, 0x9ea8a0, 0x9ea8b0), // Gela × Frosinone
    (25, 10, 2001, 0x9ea8e0, 0x9ea8cc), // Martina × Puteolana
    (25, 10, 2001, 0x9ea890, 0x9ea8c4), // Nardò × Foggia
    (25, 10, 2001, 0x9ea898, 0x9ea90c), // Palmese × Igea Virtus
    (25, 10, 2001, 0x9ea880, 0x9ea8f4), // Sant'Anastasia × Giugliano
    (25, 10, 2001, 0x9ea878, 0x9ea924), // Tricase × Fidelis Andria
    (2, 11, 2001, 0x9ea918, 0x9ea8e0), // Acireale × Martina
    (2, 11, 2001, 0x9ea900, 0x9ea8a0), // Campobasso × Gela
    (2, 11, 2001, 0x9ea924, 0x9ea8a8), // Fidelis Andria × Fasano
    (2, 11, 2001, 0x9ea8c4, 0x9ea8e8), // Foggia × Catanzaro
    (2, 11, 2001, 0x9ea8b0, 0x9ea8d8), // Frosinone × Cavese
    (2, 11, 2001, 0x9ea8f4, 0x9ea898), // Giugliano × Palmese
    (2, 11, 2001, 0x9ea90c, 0x9ea878), // Igea Virtus × Tricase
    (2, 11, 2001, 0x9ea8bc, 0x9ea880), // Paternò × Sant'Anastasia
    (2, 11, 2001, 0x9ea8cc, 0x9ea890), // Puteolana × Nardò
    (9, 11, 2001, 0x9ea8e8, 0x9ea8cc), // Catanzaro × Puteolana
    (9, 11, 2001, 0x9ea8d8, 0x9ea924), // Cavese × Fidelis Andria
    (9, 11, 2001, 0x9ea8a8, 0x9ea8c4), // Fasano × Foggia
    (9, 11, 2001, 0x9ea8a0, 0x9ea90c), // Gela × Igea Virtus
    (9, 11, 2001, 0x9ea8e0, 0x9ea8b0), // Martina × Frosinone
    (9, 11, 2001, 0x9ea890, 0x9ea918), // Nardò × Acireale
    (9, 11, 2001, 0x9ea898, 0x9ea8bc), // Palmese × Paternò
    (9, 11, 2001, 0x9ea880, 0x9ea900), // Sant'Anastasia × Campobasso
    (9, 11, 2001, 0x9ea878, 0x9ea8f4), // Tricase × Giugliano
    (16, 11, 2001, 0x9ea918, 0x9ea898), // Acireale × Palmese
    (16, 11, 2001, 0x9ea900, 0x9ea878), // Campobasso × Tricase
    (16, 11, 2001, 0x9ea924, 0x9ea8e8), // Fidelis Andria × Catanzaro
    (16, 11, 2001, 0x9ea8c4, 0x9ea8d8), // Foggia × Cavese
    (16, 11, 2001, 0x9ea8b0, 0x9ea880), // Frosinone × Sant'Anastasia
    (16, 11, 2001, 0x9ea8f4, 0x9ea8e0), // Giugliano × Martina
    (16, 11, 2001, 0x9ea90c, 0x9ea8a8), // Igea Virtus × Fasano
    (16, 11, 2001, 0x9ea8bc, 0x9ea890), // Paternò × Nardò
    (16, 11, 2001, 0x9ea8cc, 0x9ea8a0), // Puteolana × Gela
    (23, 11, 2001, 0x9ea8e8, 0x9ea90c), // Catanzaro × Igea Virtus
    (23, 11, 2001, 0x9ea8d8, 0x9ea918), // Cavese × Acireale
    (23, 11, 2001, 0x9ea8a8, 0x9ea8cc), // Fasano × Puteolana
    (23, 11, 2001, 0x9ea8a0, 0x9ea924), // Gela × Fidelis Andria
    (23, 11, 2001, 0x9ea8e0, 0x9ea900), // Martina × Campobasso
    (23, 11, 2001, 0x9ea890, 0x9ea8f4), // Nardò × Giugliano
    (23, 11, 2001, 0x9ea898, 0x9ea8b0), // Palmese × Frosinone
    (23, 11, 2001, 0x9ea880, 0x9ea8c4), // Sant'Anastasia × Foggia
    (23, 11, 2001, 0x9ea878, 0x9ea8bc), // Tricase × Paternò
    (6, 0, 2002, 0x9ea924, 0x9ea918), // Fidelis Andria × Acireale
    (6, 0, 2002, 0x9ea90c, 0x9ea900), // Igea Virtus × Campobasso
    (6, 0, 2002, 0x9ea8f4, 0x9ea8e8), // Giugliano × Catanzaro
    (6, 0, 2002, 0x9ea8e0, 0x9ea8d8), // Martina × Cavese
    (6, 0, 2002, 0x9ea8cc, 0x9ea8c4), // Puteolana × Foggia
    (6, 0, 2002, 0x9ea8bc, 0x9ea8b0), // Paternò × Frosinone
    (6, 0, 2002, 0x9ea8a8, 0x9ea8a0), // Fasano × Gela
    (6, 0, 2002, 0x9ea898, 0x9ea890), // Palmese × Nardò
    (6, 0, 2002, 0x9ea880, 0x9ea878), // Sant'Anastasia × Tricase
    (13, 0, 2002, 0x9ea890, 0x9ea8a8), // Nardò × Fasano
    (13, 0, 2002, 0x9ea8b0, 0x9ea924), // Frosinone × Fidelis Andria
    (13, 0, 2002, 0x9ea918, 0x9ea8f4), // Acireale × Giugliano
    (13, 0, 2002, 0x9ea8c4, 0x9ea90c), // Foggia × Igea Virtus
    (13, 0, 2002, 0x9ea8a0, 0x9ea8e0), // Gela × Martina
    (13, 0, 2002, 0x9ea8e8, 0x9ea898), // Catanzaro × Palmese
    (13, 0, 2002, 0x9ea900, 0x9ea8bc), // Campobasso × Paternò
    (13, 0, 2002, 0x9ea878, 0x9ea8cc), // Tricase × Puteolana
    (13, 0, 2002, 0x9ea8d8, 0x9ea880), // Cavese × Sant'Anastasia
    (20, 0, 2002, 0x9ea8bc, 0x9ea918), // Paternò × Acireale
    (20, 0, 2002, 0x9ea8cc, 0x9ea900), // Puteolana × Campobasso
    (20, 0, 2002, 0x9ea8a8, 0x9ea8e8), // Fasano × Catanzaro
    (20, 0, 2002, 0x9ea8e0, 0x9ea924), // Martina × Fidelis Andria
    (20, 0, 2002, 0x9ea8f4, 0x9ea8c4), // Giugliano × Foggia
    (20, 0, 2002, 0x9ea90c, 0x9ea8b0), // Igea Virtus × Frosinone
    (20, 0, 2002, 0x9ea880, 0x9ea8a0), // Sant'Anastasia × Gela
    (20, 0, 2002, 0x9ea8d8, 0x9ea890), // Cavese × Nardò
    (20, 0, 2002, 0x9ea898, 0x9ea878), // Palmese × Tricase
    (27, 0, 2002, 0x9ea8a0, 0x9ea8d8), // Gela × Cavese
    (27, 0, 2002, 0x9ea878, 0x9ea8a8), // Tricase × Fasano
    (27, 0, 2002, 0x9ea8b0, 0x9ea8f4), // Frosinone × Giugliano
    (27, 0, 2002, 0x9ea924, 0x9ea90c), // Fidelis Andria × Igea Virtus
    (27, 0, 2002, 0x9ea8e8, 0x9ea8e0), // Catanzaro × Martina
    (27, 0, 2002, 0x9ea900, 0x9ea898), // Campobasso × Palmese
    (27, 0, 2002, 0x9ea8c4, 0x9ea8bc), // Foggia × Paternò
    (27, 0, 2002, 0x9ea918, 0x9ea8cc), // Acireale × Puteolana
    (27, 0, 2002, 0x9ea890, 0x9ea880), // Nardò × Sant'Anastasia
    (3, 1, 2002, 0x9ea880, 0x9ea918), // Sant'Anastasia × Acireale
    (3, 1, 2002, 0x9ea8a8, 0x9ea900), // Fasano × Campobasso
    (3, 1, 2002, 0x9ea8a0, 0x9ea8e8), // Gela × Catanzaro
    (3, 1, 2002, 0x9ea8f4, 0x9ea924), // Giugliano × Fidelis Andria
    (3, 1, 2002, 0x9ea898, 0x9ea8c4), // Palmese × Foggia
    (3, 1, 2002, 0x9ea878, 0x9ea8b0), // Tricase × Frosinone
    (3, 1, 2002, 0x9ea8e0, 0x9ea890), // Martina × Nardò
    (3, 1, 2002, 0x9ea90c, 0x9ea8bc), // Igea Virtus × Paternò
    (3, 1, 2002, 0x9ea8d8, 0x9ea8cc), // Cavese × Puteolana
    (10, 1, 2002, 0x9ea900, 0x9ea8d8), // Campobasso × Cavese
    (10, 1, 2002, 0x9ea8b0, 0x9ea8a8), // Frosinone × Fasano
    (10, 1, 2002, 0x9ea8c4, 0x9ea8a0), // Foggia × Gela
    (10, 1, 2002, 0x9ea8f4, 0x9ea90c), // Giugliano × Igea Virtus
    (10, 1, 2002, 0x9ea8bc, 0x9ea8e0), // Paternò × Martina
    (10, 1, 2002, 0x9ea8e8, 0x9ea890), // Catanzaro × Nardò
    (10, 1, 2002, 0x9ea924, 0x9ea898), // Fidelis Andria × Palmese
    (10, 1, 2002, 0x9ea8cc, 0x9ea880), // Puteolana × Sant'Anastasia
    (10, 1, 2002, 0x9ea918, 0x9ea878), // Acireale × Tricase
    (17, 1, 2002, 0x9ea8a0, 0x9ea918), // Gela × Acireale
    (17, 1, 2002, 0x9ea890, 0x9ea900), // Nardò × Campobasso
    (17, 1, 2002, 0x9ea8c4, 0x9ea924), // Foggia × Fidelis Andria
    (17, 1, 2002, 0x9ea8e8, 0x9ea8b0), // Catanzaro × Frosinone
    (17, 1, 2002, 0x9ea8cc, 0x9ea8f4), // Puteolana × Giugliano
    (17, 1, 2002, 0x9ea880, 0x9ea90c), // Sant'Anastasia × Igea Virtus
    (17, 1, 2002, 0x9ea8d8, 0x9ea898), // Cavese × Palmese
    (17, 1, 2002, 0x9ea8a8, 0x9ea8bc), // Fasano × Paternò
    (17, 1, 2002, 0x9ea8e0, 0x9ea878), // Martina × Tricase
    (24, 1, 2002, 0x9ea918, 0x9ea8e8), // Acireale × Catanzaro
    (24, 1, 2002, 0x9ea878, 0x9ea8d8), // Tricase × Cavese
    (24, 1, 2002, 0x9ea8f4, 0x9ea8a8), // Giugliano × Fasano
    (24, 1, 2002, 0x9ea900, 0x9ea8c4), // Campobasso × Foggia
    (24, 1, 2002, 0x9ea8bc, 0x9ea8a0), // Paternò × Gela
    (24, 1, 2002, 0x9ea90c, 0x9ea8e0), // Igea Virtus × Martina
    (24, 1, 2002, 0x9ea924, 0x9ea890), // Fidelis Andria × Nardò
    (24, 1, 2002, 0x9ea8b0, 0x9ea8cc), // Frosinone × Puteolana
    (24, 1, 2002, 0x9ea898, 0x9ea880), // Palmese × Sant'Anastasia
    (3, 2, 2002, 0x9ea8c4, 0x9ea918), // Foggia × Acireale
    (3, 2, 2002, 0x9ea900, 0x9ea924), // Campobasso × Fidelis Andria
    (3, 2, 2002, 0x9ea890, 0x9ea8b0), // Nardò × Frosinone
    (3, 2, 2002, 0x9ea8a0, 0x9ea8f4), // Gela × Giugliano
    (3, 2, 2002, 0x9ea8d8, 0x9ea90c), // Cavese × Igea Virtus
    (3, 2, 2002, 0x9ea8a8, 0x9ea898), // Fasano × Palmese
    (3, 2, 2002, 0x9ea8cc, 0x9ea8bc), // Puteolana × Paternò
    (3, 2, 2002, 0x9ea8e0, 0x9ea880), // Martina × Sant'Anastasia
    (3, 2, 2002, 0x9ea8e8, 0x9ea878), // Catanzaro × Tricase
    (10, 2, 2002, 0x9ea918, 0x9ea900), // Acireale × Campobasso
    (10, 2, 2002, 0x9ea8bc, 0x9ea8e8), // Paternò × Catanzaro
    (10, 2, 2002, 0x9ea8f4, 0x9ea8d8), // Giugliano × Cavese
    (10, 2, 2002, 0x9ea880, 0x9ea8a8), // Sant'Anastasia × Fasano
    (10, 2, 2002, 0x9ea8b0, 0x9ea8c4), // Frosinone × Foggia
    (10, 2, 2002, 0x9ea878, 0x9ea8a0), // Tricase × Gela
    (10, 2, 2002, 0x9ea898, 0x9ea8e0), // Palmese × Martina
    (10, 2, 2002, 0x9ea90c, 0x9ea890), // Igea Virtus × Nardò
    (10, 2, 2002, 0x9ea924, 0x9ea8cc), // Fidelis Andria × Puteolana
    (24, 2, 2002, 0x9ea8a8, 0x9ea8d8), // Fasano × Cavese
    (24, 2, 2002, 0x9ea918, 0x9ea8b0), // Acireale × Frosinone
    (24, 2, 2002, 0x9ea900, 0x9ea8f4), // Campobasso × Giugliano
    (24, 2, 2002, 0x9ea8cc, 0x9ea90c), // Puteolana × Igea Virtus
    (24, 2, 2002, 0x9ea8c4, 0x9ea8e0), // Foggia × Martina
    (24, 2, 2002, 0x9ea8a0, 0x9ea898), // Gela × Palmese
    (24, 2, 2002, 0x9ea924, 0x9ea8bc), // Fidelis Andria × Paternò
    (24, 2, 2002, 0x9ea8e8, 0x9ea880), // Catanzaro × Sant'Anastasia
    (24, 2, 2002, 0x9ea890, 0x9ea878), // Nardò × Tricase
    (30, 2, 2002, 0x9ea90c, 0x9ea918), // Igea Virtus × Acireale
    (30, 2, 2002, 0x9ea8b0, 0x9ea900), // Frosinone × Campobasso
    (30, 2, 2002, 0x9ea8d8, 0x9ea8e8), // Cavese × Catanzaro
    (30, 2, 2002, 0x9ea8e0, 0x9ea8a8), // Martina × Fasano
    (30, 2, 2002, 0x9ea880, 0x9ea924), // Sant'Anastasia × Fidelis Andria
    (30, 2, 2002, 0x9ea878, 0x9ea8c4), // Tricase × Foggia
    (30, 2, 2002, 0x9ea890, 0x9ea8a0), // Nardò × Gela
    (30, 2, 2002, 0x9ea8bc, 0x9ea8f4), // Paternò × Giugliano
    (30, 2, 2002, 0x9ea898, 0x9ea8cc), // Palmese × Puteolana
    (7, 3, 2002, 0x9ea900, 0x9ea8e8), // Campobasso × Catanzaro
    (7, 3, 2002, 0x9ea8bc, 0x9ea8d8), // Paternò × Cavese
    (7, 3, 2002, 0x9ea918, 0x9ea8a8), // Acireale × Fasano
    (7, 3, 2002, 0x9ea8b0, 0x9ea8a0), // Frosinone × Gela
    (7, 3, 2002, 0x9ea8cc, 0x9ea8e0), // Puteolana × Martina
    (7, 3, 2002, 0x9ea8c4, 0x9ea890), // Foggia × Nardò
    (7, 3, 2002, 0x9ea90c, 0x9ea898), // Igea Virtus × Palmese
    (7, 3, 2002, 0x9ea8f4, 0x9ea880), // Giugliano × Sant'Anastasia
    (7, 3, 2002, 0x9ea924, 0x9ea878), // Fidelis Andria × Tricase
    (14, 3, 2002, 0x9ea8e0, 0x9ea918), // Martina × Acireale
    (14, 3, 2002, 0x9ea8a0, 0x9ea900), // Gela × Campobasso
    (14, 3, 2002, 0x9ea8a8, 0x9ea924), // Fasano × Fidelis Andria
    (14, 3, 2002, 0x9ea8e8, 0x9ea8c4), // Catanzaro × Foggia
    (14, 3, 2002, 0x9ea8d8, 0x9ea8b0), // Cavese × Frosinone
    (14, 3, 2002, 0x9ea898, 0x9ea8f4), // Palmese × Giugliano
    (14, 3, 2002, 0x9ea878, 0x9ea90c), // Tricase × Igea Virtus
    (14, 3, 2002, 0x9ea880, 0x9ea8bc), // Sant'Anastasia × Paternò
    (14, 3, 2002, 0x9ea890, 0x9ea8cc), // Nardò × Puteolana
    (21, 3, 2002, 0x9ea8cc, 0x9ea8e8), // Puteolana × Catanzaro
    (21, 3, 2002, 0x9ea924, 0x9ea8d8), // Fidelis Andria × Cavese
    (21, 3, 2002, 0x9ea8c4, 0x9ea8a8), // Foggia × Fasano
    (21, 3, 2002, 0x9ea90c, 0x9ea8a0), // Igea Virtus × Gela
    (21, 3, 2002, 0x9ea8b0, 0x9ea8e0), // Frosinone × Martina
    (21, 3, 2002, 0x9ea918, 0x9ea890), // Acireale × Nardò
    (21, 3, 2002, 0x9ea8bc, 0x9ea898), // Paternò × Palmese
    (21, 3, 2002, 0x9ea900, 0x9ea880), // Campobasso × Sant'Anastasia
    (21, 3, 2002, 0x9ea8f4, 0x9ea878), // Giugliano × Tricase
    (28, 3, 2002, 0x9ea898, 0x9ea918), // Palmese × Acireale
    (28, 3, 2002, 0x9ea878, 0x9ea900), // Tricase × Campobasso
    (28, 3, 2002, 0x9ea8e8, 0x9ea924), // Catanzaro × Fidelis Andria
    (28, 3, 2002, 0x9ea8d8, 0x9ea8c4), // Cavese × Foggia
    (28, 3, 2002, 0x9ea880, 0x9ea8b0), // Sant'Anastasia × Frosinone
    (28, 3, 2002, 0x9ea8e0, 0x9ea8f4), // Martina × Giugliano
    (28, 3, 2002, 0x9ea8a8, 0x9ea90c), // Fasano × Igea Virtus
    (28, 3, 2002, 0x9ea890, 0x9ea8bc), // Nardò × Paternò
    (28, 3, 2002, 0x9ea8a0, 0x9ea8cc), // Gela × Puteolana
    (5, 4, 2002, 0x9ea90c, 0x9ea8e8), // Igea Virtus × Catanzaro
    (5, 4, 2002, 0x9ea918, 0x9ea8d8), // Acireale × Cavese
    (5, 4, 2002, 0x9ea8cc, 0x9ea8a8), // Puteolana × Fasano
    (5, 4, 2002, 0x9ea924, 0x9ea8a0), // Fidelis Andria × Gela
    (5, 4, 2002, 0x9ea900, 0x9ea8e0), // Campobasso × Martina
    (5, 4, 2002, 0x9ea8f4, 0x9ea890), // Giugliano × Nardò
    (5, 4, 2002, 0x9ea8b0, 0x9ea898), // Frosinone × Palmese
    (5, 4, 2002, 0x9ea8c4, 0x9ea880), // Foggia × Sant'Anastasia
    (5, 4, 2002, 0x9ea8bc, 0x9ea878), // Paternò × Tricase
];
