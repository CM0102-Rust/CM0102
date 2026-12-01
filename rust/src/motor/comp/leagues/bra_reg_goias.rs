use super::*;

/// Describes one state league.
///
/// It holds the vtable, the stages beyond the league (+0x2c: 1 in the round-robin ones with a knockout, 3 in the ones
/// with two rounds and a final; the vector [+0xc] = malloc of 4 × stages), the rules (thiscall, ret 0), the table
/// (thiscall, ret 0), the predicted positions (thiscall, ret 0), the source file and the error-box lines (rules, table,
/// fixtures, order, statistics).
pub(crate) struct BraRegGoiasStateChampionship {
    pub(crate) vtabela: usize,
    pub(crate) stages: u32,
    pub(crate) rules: usize,
    pub(crate) table: usize,
    pub(crate) predicted: usize,
    pub(crate) file: usize,
    pub(crate) rows: [u32; 5],
}

/// The constructor of a Brazilian state league (the same 544-byte template in all twelve, checked instruction by
/// instruction: only the vtable, the stages, the three own routines, the source file and the line numbers change).
///
/// League::League (`exe::new_league`, thiscall, ret 0); +4 = the competition record; the vtable; the year (+0x40, word) = `ano`;
/// the discipline rule (+0x50) = 7. If the saved state loads (League::load_from_temp_file `exe::league_load_from_temp_file`, thiscall(this, 1),
/// ret 4; returns ≠ 0), returns this.
///
/// Otherwise (new career): +0x51 = 0xf (the importance), +0x44 = 0xff, +0x30 = −1, +0x2c = the stages and their array
/// (malloc `exe::crt_malloc`, unchecked); then, each with its own error box (returning this) if it returns 0: the rules, the
/// table, the fixtures (League::create_fixtures `create_fixtures`, thiscall, ret 0) and the sort (League::sort_table `sort_table`,
/// thiscall(this, 0), ret 4); the stats (operator new `exe::crt_operator_new` of 0x5ce and Comp_Stats::Comp_Stats `exe::new_comp_stats`,
/// thiscall(new, this), ret 4; the original's SEH frame covers only that new) at +8 (without them: the error box);
/// finally the predicted positions.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn bra_reg_goias_construct_state_league(this: League, year: u32, registro: usize, e: &BraRegGoiasStateChampionship, discipline: u8, predicted_yes: bool, ramo: &'static str) -> usize {
    let regras: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(e.rules);
    let tabela: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(e.table);
    let previstas: unsafe extern "thiscall" fn(usize) = core::mem::transmute(e.predicted);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, registro);
    write_usize(this.addr(), e.vtabela);
    write_u16(this.addr() + league::YEAR, year as u16);
    this.set_discipline_rule(discipline);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!(ramo);
    this.set_importance(0xf);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    write_u32(this.addr() + league::STAGE_COUNT, e.stages);
    let v = exe::crt_malloc(e.stages * 4);
    this.set_stages(v);
    if regras(this.addr()) == 0 {
        show_error_at(e.file, e.rows[0]);
        return this.addr();
    }
    if tabela(this.addr()) == 0 {
        show_error_at(e.file, e.rows[1]);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(e.file, e.rows[2]);
        return this.addr();
    }
    if exe::league_sort_table(this, (0) as u32 as usize) == 0 {
        show_error_at(e.file, e.rows[3]);
        return this.addr();
    }
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(e.file, e.rows[4]);
        return this.addr();
    }
    if predicted_yes {
        previstas(this.addr());
    }
    this.addr()
}

/// Comparer for state league constructors: runs only the original and checks return, vtable, year, record, discipline
/// and, for a new league, stages, stage vector and importance.
pub(crate) unsafe fn bra_reg_goias_compare_state_league_ctor(name: &str, this: League, year: u32, record: usize, e: &BraRegGoiasStateChampionship, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this.addr() && read_usize(this.addr()) == e.vtabela && built_year_ok(this.year() as u16, year as u16)
        && this.competition().addr() == record && this.discipline_rule() == discipline_rule::BRAZIL_REGIONAL;
    if this.stage_index() == stage_index::MAIN && this.comp_stats() != 0 && !loaded {
        ok = ok && this.stage_count() == e.stages as usize && this.stages() != 0 && this.importance() == 0xf;
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {} arg {}, record {:#x} arg {:#x}, discipline {}, importance {}, stage index {}]: returned {:#x}, vtable {:#x}, +0x2c = {}, +0xc = {:#x}, +8 = {:#x}", name, this.addr(), this.year(), year as u16, this.competition().addr(), record, this.discipline_rule(), this.importance(), this.stage_index() as i32, r, read_usize(this.addr()), this.stage_count(), this.stages(), this.comp_stats()));
    r
}

pub(crate) const GOIANO_STATE_CHAMPIONSHIP: BraRegGoiasStateChampionship = BraRegGoiasStateChampionship {
    vtabela: 0x9681d0,
    stages: 1,
    rules: 0x433640,
    table: 0x433540,
    predicted: 0x433b40,
    file: 0x98ae90,
    rows: [0x4c, 0x53, 0x59, 0x60, 0x67],
};

pub(crate) const MINEIRO_STATE_LEAGUE: BraRegGoiasStateChampionship = BraRegGoiasStateChampionship {
    vtabela: 0x968284,
    stages: 3,
    rules: 0x43a600,
    table: 0x434810,
    predicted: 0x434f80,
    file: 0x98aed0,
    rows: [0x4e, 0x55, 0x5b, 0x62, 0x69],
};

pub(crate) const NORTH_CHAMPIONSHIP: BraRegGoiasStateChampionship = BraRegGoiasStateChampionship {
    vtabela: 0x968338,
    stages: 1,
    rules: 0x439430,
    table: 0x435d80,
    predicted: 0x436280,
    file: 0x98af14,
    rows: [0x4d, 0x54, 0x5b, 0x64, 0x6b],
};

/// The Goias state league at career creation: the year and the database competition, disciplinary rule 7 and, with no
/// saved state, importance 15, a round robin and the knockout (one stage besides the league), the rules, the table with
/// the state clubs, the fixtures, the order, the statistics and the predicted positions
/// Original: `BraRegGoias::BraRegGoias` (0x432b50, bra_reg_goias.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_bra_reg_goias(this: usize, year: u32, record: usize) -> usize {
    bra_reg_goias_construct_state_league(League(this), year, record, &GOIANO_STATE_CHAMPIONSHIP, 7, true, "cqt_2 goiano novo") // cqt2: the discipline and expected positions of the Goiano
}

/// The Goias turnover: archives the season in the statistics, clears the previous table and stages, moves to the next
/// year and rebuilds the rules, the table with the state clubs, the fixtures (round robin) and the table order; then
/// the predicted positions and the renewal of the state referees
/// Original: `BraRegGoias::start_new_season` (0x4336f0, bra_reg_goias.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_start_new_season(this: usize) -> u32 {
    state_league_new_season(League(this), 0x433540, 0x98ae90, [0x1c3, 0x1ca, 0x1d0, 0x1d7], 1, "cqp_8 virada do goiano") // cqp8: the next year of the Goiano
}

/// The Goias next stage: the round robin is stage −1; when it ends, the stage becomes 0 and the top 8 go to the
/// quarter-finals (1st v 8th, 3rd v 6th, 7th v 2nd, 5th v 4th); past the last stage it is an error (the box)
/// Original: `BraRegGoias::advance_stage` (0x4338a0, bra_reg_goias.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_advance_stage(this: usize) {
    state_league_advance_stage(League(this), 0x98ae90, 0x1f1, 0x433930);
}

/// the Goias league has 14 clubs: those with it as their reserve division in the database (the field that holds the
/// state or regional league), in database order; the table only counts when full; no TV money nor prize fund
/// Original: `BraRegGoias::create_table` (0x433540, bra_reg_goias.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_create_table(this: usize) -> u32 {
    fill_state_league_table(League(this), 0xe, 0x98ae90, 0x160, KEY_CLUB_COMP_BRAZILIAN_GOIAS_STATE_CHAMPIONSHIP, 0, "cql_9 goiano cheio")
}

/// Writes the Goiano league rules (what `bra_reg_goias_set_up_rules` writes before the calendar): points, tiebreaks, 8 qualifiers,
/// substitutions.
pub(crate) unsafe fn goiano_rules(o: usize) {
    write_u16_at(o, 0xab, 0);
    write_u16_at(o, 0xdb, 0);
    write_u8_at(o, 0xc7, 0);
    write_u8_at(o, 0xbf, 0);
    write_u8_at(o, 0xc0, 0);
    write_u8_at(o, 0xc2, 3);
    write_u8_at(o, 0xc5, 3); // cqj7: the first tiebreaker of the Goiano
    write_u8_at(o, 0x4a, 3);
    write_u8_at(o, 0xbe, 8); // the 8 qualified
    write_u16_at(o, 0xd9, 8);
    write_u16_at(o, 0x3c, 1);
    write_u8_at(o, 0xc3, 1);
    write_u8_at(o, 0xc4, 2);
    write_u8_at(o, 0x42, 1);
    write_u8_at(o, 0xc6, 1);
    write_u8_at(o, 0xc1, 4);
    write_u32_at(o, 0x1c, 0xffff_ffff);
    write_u32_at(o, 0x20, 0xffff_ffff);
    write_u8_at(o, 0x49, 7);
}

/// Writes the Japanese J1 rules (`jap_j1_set_up_rules`): two rounds, points, tiebreaks, two relegated to J2.
pub(crate) unsafe fn j1_rules(o: usize) {
    write_u16_at(o, 0x3c, 2);
    write_u8_at(o, 0xc2, 3);
    write_u8_at(o, 0xc3, 1); // cqj7: the J1 points per draw
    write_u8_at(o, 0xc4, 2);
    write_u16_at(o, 0xab, 0x82);
    write_u16_at(o, 0xdb, 0);
    write_u8_at(o, 0x42, 1);
    write_u8_at(o, 0xc5, 1); // tiebreakers: goal difference, goals for, away goals, none
    write_u8_at(o, 0xc6, 2);
    write_u8_at(o, 0xc7, 4);
    write_u8_at(o, 0xc8, 0);
    write_u8_at(o, 0xbe, 0);
    write_u8_at(o, 0xbf, 0);
    write_u8_at(o, 0xc0, 0);
    write_u8_at(o, 0xc1, 2); // two go down to J2
    write_u32_at(o, 0x1c, 0xffff_ffff);
    write_u8_at(o, 0x52, 2);
    write_u8_at(o, 0x4a, 3);
    write_u32_at(o, 0x20, read_u32(KEY_CLUB_COMP_JAPANESE_J_LEAGUE_2)); // falls to J2
    write_u16_at(o, 0xd9, 8);
    write_u8_at(o, 0x49, 5);
}

/// Writes the Japanese J2 rules (`jap_j2_set_up_rules`): four rounds, points, tiebreaks, two promoted to J1; leaves +0x52 and +0xd9
/// as League::League set them.
pub(crate) unsafe fn j2_rules(o: usize) {
    write_u16_at(o, 0x3c, 4); // quatro turnos
    write_u8_at(o, 0xc2, 3); // cqj7: the J2 points per win
    write_u8_at(o, 0xc3, 1);
    write_u8_at(o, 0xc4, 2);
    write_u16_at(o, 0xab, 0x82);
    write_u16_at(o, 0xdb, 0);
    write_u8_at(o, 0x42, 1);
    write_u8_at(o, 0xc5, 1);
    write_u8_at(o, 0xc6, 2);
    write_u8_at(o, 0xc7, 4);
    write_u8_at(o, 0xc8, 0);
    write_u8_at(o, 0xbe, 2); // two go up to the J1
    write_u8_at(o, 0xbf, 0);
    write_u8_at(o, 0xc0, 0);
    write_u8_at(o, 0xc1, 0);
    write_u32_at(o, 0x1c, read_u32(KEY_CLUB_COMP_JAPANESE_J_LEAGUE_1)); // promoted to J1
    write_u8_at(o, 0x4a, 3);
    write_u32_at(o, 0x20, 0xffff_ffff);
    write_u8_at(o, 0x49, 5);
}

/// Goias: single round robin; win 3, draw 1; tie-break by head-to-head, then goal difference; 8 top places (rule word
/// 8: they lead to the next stage, the knockout [inference]); 4 relegated, no league above or below; 7 bench
/// substitutes, 3 substitutions; category 2 matches. Then the schedule
/// Original: `BraRegGoias::set_up_rules` (0x433640, bra_reg_goias.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_set_up_rules(this: usize) -> u32 {
    goiano_rules(this);
    covered!("cqj_7 goiano rules");
    create_main_schedule(League(this));
    1
}

/// Goias: after the round robin, the top 8 go to the quarter-finals: 1st v 8th, 3rd v 6th, 7th v 2nd, 5th v 4th (the
/// seeds are the positions [inference: two legs])
/// Original: `BraRegGoias::create_knockout_stage` (0x433930, bra_reg_goias.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_create_knockout_stage(this: usize) {
    create_knockout_from_table(League(this), &[0, 7, 2, 5, 6, 1, 4, 3], &[0, 7, 2, 5, 6, 1, 4, 3], 0x98ae90, 0x214, 0x22c, "cqn_9 goiano"); // cqn9: 1º × 8º, 3º × 6º, 7º × 2º, 5º × 4º Goiano
}

/// The predicted positions of the Goiás state league (at creation and at the season turnover): the clubs sorted by strength; the
/// first ones get the knockout places, 1, 2, 3, 3, 5, 5, 5, 5, and the others their place in the order (`state_league_predicted_positions`
/// with `GOIAS_PREDICTED`); it is the board and press expectation for each club [inference]. The error boxes at
/// lines 0x304 (no statistics) and 0x30c (no memory).
/// Original: `BraRegGoias::set_predicted_positions` (0x433b40, bra_reg_goias.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_set_predicted_positions(this: usize) {
    state_league_predicted_positions(this, &GOIAS_PREDICTED)
}

/// Comparer for `bra_reg_goias_set_predicted_positions` (`compare_state_league_predicted`, side by side).
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_goias_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BRA_REG_GOIAS_SET_PREDICTED_POSITIONS);
    compare_state_league_predicted("bra_reg_goias_set_predicted_positions", this, &GOIAS_PREDICTED, || o(this));
}

/// The Goiás state league schedule (the virtual `comp_vtable::CREATE_SCHEDULE`): the stage from
/// `bra_reg_goias_schedule_stage`, run by the schedule machine of cqp_11 (`create_round_table`: the outputs, the table of
/// 0x41 bytes per round and, for each round, its date (day, month, years after the season's, weekday and code) and its
/// fixtures; the rest of the table is left as allocated); a stage without a table returns 0 and writes nothing.
/// Original: `BraRegGoias::create_schedule` (0x432e50, bra_reg_goias.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_round_table(Cup(this), bra_reg_goias_schedule_stage(stage), rounds, extra, league, 0x98ae90)
}

pub(crate) unsafe extern "thiscall" fn compare_bra_reg_goias_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_BRA_REG_GOIAS_CREATE_SCHEDULE);
    asia_club_champ_compare_round_table("bra_reg_goias_create_schedule", stage, bra_reg_goias_schedule_stage(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| bra_reg_goias_create_schedule(this, stage, r, e, l))
}

/// The stages of the Goiás round table: the round-robin stage (-1) (a league): 13 rounds, from 11 January to 6 April; stage 0
/// (knockout or final stage): 3 rounds, from 7 April to 10 May.
pub(crate) fn bra_reg_goias_schedule_stage(stage: u32) -> Option<ScheduleStage> {
    match stage as u8 as i8 {
        -1 => Some(ScheduleStage { league: 1, rounds: 13, extra: 0, extra_check: false, size: 0x34d, row: 0xa4,
            ops: &GOIAS_LEAGUE_STAGE_OPS, name: "cqw_1 goias league" }),
        0 => Some(ScheduleStage { league: 0, rounds: 3, extra: 0, extra_check: false, size: 0x138, row: 0x10c,
            ops: &GOIAS_STAGE_0_OPS, name: "cqw_1 goias stage 0" }),
        _ => None,
    }
}

/// The Goiás state league: the fixed places 1, 2, 3, 3, 5, 5, 5, 5 (the quarter-finals).
pub(crate) const GOIAS_PREDICTED: StateLeaguePredicted = StateLeaguePredicted { file: 0x98ae90, lines: [0x304, 0x30c], places: &[1, 2, 3, 3, 5, 5, 5, 5], label: "cqx_4 goiás predicted" }; // cqx4: the goiás places

/// The Goiás state league, the round-robin stage: 13 rounds (from 11 January to 6 April), 845 bytes, 52 operations.
pub(crate) const GOIAS_LEAGUE_STAGE_OPS: [AsiaClubChampScheduleOp; 52] = [
    Cqp11D(0, 0xb, 1, 0, 6, 1, 0), Cqp11L(0, 0, 5, 1, 1, 0), Cqp11L(0, 1, 5, 1, 1, 0), Cqp11L(0, 2, -1, -1, -1, 0),
    Cqp11D(1, 0x12, 1, 0, 6, 2, 0), Cqp11L(1, 0, 5, 1, 1, 0), Cqp11L(1, 1, 5, 1, 1, 0), Cqp11L(1, 2, -1, -1, -1, 0),
    Cqp11D(2, 0x19, 1, 0, 6, 1, 0), Cqp11L(2, 0, 5, 1, 1, 0), Cqp11L(2, 1, 5, 1, 1, 0), Cqp11L(2, 2, -1, -1, -1, 0),
    Cqp11D(3, 4, 2, 0, 6, 1, 0), Cqp11L(3, 0, 5, 1, 1, 0), Cqp11L(3, 1, 5, 1, 1, 0), Cqp11L(3, 2, -1, -1, -1, 0),
    Cqp11D(4, 0xb, 2, 0, 6, 1, 0), Cqp11L(4, 0, 5, 1, 1, 0), Cqp11L(4, 1, 5, 1, 1, 0), Cqp11L(4, 2, -1, -1, -1, 0),
    Cqp11D(5, 0x12, 2, 0, 6, 1, 0), Cqp11L(5, 0, 5, 1, 1, 0), Cqp11L(5, 1, 5, 1, 1, 0), Cqp11L(5, 2, -1, -1, -1, 0),
    Cqp11D(6, 0x19, 2, 0, 6, 1, 0), Cqp11L(6, 0, 5, 1, 1, 0), Cqp11L(6, 1, 5, 1, 1, 0), Cqp11L(6, 2, -1, -1, -1, 0),
    Cqp11D(7, 1, 3, 0, 6, 1, 0), Cqp11L(7, 0, 5, 1, 1, 0), Cqp11L(7, 1, 5, 1, 1, 0), Cqp11L(7, 2, -1, -1, -1, 0),
    Cqp11D(8, 8, 3, 0, 6, 1, 0), Cqp11L(8, 0, 5, 1, 1, 0), Cqp11L(8, 1, 5, 1, 1, 0), Cqp11L(8, 2, -1, -1, -1, 0),
    Cqp11D(9, 0xf, 3, 0, 6, 1, 0), Cqp11L(9, 0, 5, 1, 1, 0), Cqp11L(9, 1, 5, 1, 1, 0), Cqp11L(9, 2, -1, -1, -1, 0),
    Cqp11D(0xa, 0x16, 3, 0, 6, 1, 0), Cqp11L(0xa, 0, 5, 1, 1, 0), Cqp11L(0xa, 1, 5, 1, 1, 0),
    Cqp11L(0xa, 2, -1, -1, -1, 0), Cqp11D(0xb, 0x1d, 3, 0, 6, 1, 0), Cqp11L(0xb, 0, 5, 1, 1, 0),
    Cqp11L(0xb, 1, 5, 1, 1, 0), Cqp11L(0xb, 2, -1, -1, -1, 0), Cqp11D(0xc, 6, 4, 0, 6, 1, 0),
    Cqp11L(0xc, 0, 5, 1, 1, 0), Cqp11L(0xc, 1, 5, 1, 1, 0), Cqp11L(0xc, 2, -1, -1, -1, 0),
];

/// The Goiás state league, stage 0: 3 rounds (from 7 April to 10 May), 312 bytes, 54 operations.
pub(crate) const GOIAS_STAGE_0_OPS: [AsiaClubChampScheduleOp; 54] = [
    Cqp11S(0, 7, 4, 0, 0), Cqp11J(0, 0xd, 4, 0, 6, 1, 0), Cqp11W(0x7, 0x78), Cqp11W(0x9, 0), Cqp11W(0xb, 0),
    Cqp11W(0xd, 0x200), Cqp11B(0x17, 8), Cqp11W(0x18, 8), Cqp11W(0x1a, 4), Cqp11W(0x1c, 8), Cqp11W(0xf, 0x804),
    Cqp11W(0x1e, 0), Cqp11B(0x20, 0), Cqp11B(0x21, 2), Cqp11B(0x22, 7), Cqp11X(0x5c, 0), Cqp11X(0x60, 0),
    Cqp11X(0x64, 0), Cqp11S(1, 0x15, 4, 0, 0), Cqp11J(1, 0x1b, 4, 0, 6, 1, 0), Cqp11W(0x6f, 0x82), Cqp11W(0x71, 1),
    Cqp11W(0x73, 0), Cqp11W(0x75, 0x200), Cqp11B(0x7f, 8), Cqp11W(0x80, 4), Cqp11W(0x82, 2), Cqp11W(0x84, 0),
    Cqp11W(0x77, 0x804), Cqp11W(0x86, 0), Cqp11B(0x88, 0), Cqp11B(0x89, 2), Cqp11B(0x8a, 7), Cqp11X(0xc4, 0),
    Cqp11X(0xc8, 0), Cqp11X(0xcc, 0), Cqp11S(2, 4, 5, 0, 0), Cqp11J(2, 0xa, 5, 0, 6, 1, 0), Cqp11W(0xd9, 2),
    Cqp11W(0xe8, 2), Cqp11W(0xd7, 0x96), Cqp11W(0xdb, 0), Cqp11W(0xdd, 0), Cqp11B(0xe7, 8), Cqp11W(0xea, 1),
    Cqp11W(0xec, 0), Cqp11W(0xdf, 0x804), Cqp11W(0xee, 0), Cqp11B(0xf0, 0), Cqp11B(0xf1, 2), Cqp11B(0xf2, 7),
    Cqp11X(0x12c, 0), Cqp11X(0x130, 0x3d090), Cqp11X(0x134, 0x186a0),
];

/// Stores a club's progress in the Goias state championship (`league_stage_progress`: in the league a best code below 9
/// becomes 1 and a worst code below 9 becomes 5).
/// Original: `BraRegGoias::set_club_progress` (0x433cf0, bra_reg_goias.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn bra_reg_goias_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) -> usize {
    covered!("cx09_17 goias progress");
    league_stage_progress(this, club, stage, current, best, worst, 9, 5)
}

pub(crate) unsafe extern "thiscall" fn compare_bra_reg_goias_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> usize>(IDX_BRA_REG_GOIAS_SET_CLUB_PROGRESS);
    compare_league_stage_progress("bra_reg_goias_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || bra_reg_goias_set_club_progress(this, club, stage, current, best, worst))
}

/// Destroys the Goias state championship (`drop_regional_league`).
/// Original: `BraRegGoias::~BraRegGoias` (0x432d90, bra_reg_goias.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_bra_reg_goias(this: usize) {
    drop_regional_league(this, 0x9681d0);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_bra_reg_goias(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_BRA_REG_GOIAS)(this)
}

/// The scalar deleting destructor of the Goias state championship: `BraRegGoias::~BraRegGoias` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `BraRegGoias::scalar_deleting_destructor` (0x432d70, bra_reg_goias.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_bra_reg_goias(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x432d90)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_bra_reg_goias(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_BRA_REG_GOIAS)(this, flags)
}
