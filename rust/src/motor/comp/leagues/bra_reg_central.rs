use super::*;

/// Writes the rule set common to the Brazilian state leagues (3 pts win, 1 draw, tiebreakers, no league above/below, 7
/// subs, 3 substitutions), with rounds, top places (+0xbe) and relegated (+0xc1) as parameters.
pub(crate) unsafe fn bra_reg_central_set_state_league_rules(o: usize, rounds: u16, cima: u8, relegated: u8) {
    write_u16_at(o, 0xab, 0);
    write_u16_at(o, 0xdb, 0);
    write_u8_at(o, 0xc7, 0);
    write_u8_at(o, 0xbf, 0);
    write_u8_at(o, 0xc0, 0);
    write_u8_at(o, 0xc2, 3);
    write_u8_at(o, 0xc5, 3);
    write_u8_at(o, 0xc1, relegated);
    write_u8_at(o, 0x4a, 3);
    write_u8_at(o, 0xbe, cima);
    write_u16_at(o, 0xd9, 8);
    write_u16_at(o, 0x3c, rounds);
    write_u8_at(o, 0xc3, 1);
    write_u8_at(o, 0xc4, 2);
    write_u8_at(o, 0x42, 1);
    write_u8_at(o, 0xc6, 1);
    write_u32_at(o, 0x1c, 0xffff_ffff);
    write_u32_at(o, 0x20, 0xffff_ffff);
    write_u8_at(o, 0x49, 7);
}

/// State league rules for Centro-Oeste (`bra_reg_central_set_up_rules`): single round, 8 top places, 3 relegated.
pub(crate) unsafe fn centro_oeste_rules(o: usize) {
    bra_reg_central_set_state_league_rules(o, 1, 8, 3); // cqi8: o Centro-Oeste
}

/// State league rules for Gaucho (`bra_reg_gaucho_set_up_rules`, also Nordeste and Paulista): single round, 4 top places, 2 relegated.
pub(crate) unsafe fn gaucho_rules(o: usize) {
    bra_reg_central_set_state_league_rules(o, 1, 4, 2); // cqi8: o Gaúcho
}

/// State league rules for Catarinense (`bra_reg_santa_set_up_rules`, also Baiano): two rounds, 4 top places, 1 relegated.
pub(crate) unsafe fn catarinense_rules(o: usize) {
    bra_reg_central_set_state_league_rules(o, 2, 4, 1); // cqi8: o Catarinense
}

/// Centre-West: single round robin; 8 top places (the 8-club knockout [inference: the slot 11 stage]); 3 relegated; win
/// 3, draw 1; tie-break by head-to-head, then goal difference; no play-offs in the table; no league above or below (the
/// relegated go to the non-playable pool [inference]); rule word 8 (the top places lead to the next stage; no champion
/// band: the champion comes from the final stage); 7 bench substitutes and 3 substitutions; category 2 (league)
/// matches. Then the main stage schedule
/// Original: `BraRegCentral::set_up_rules` (0x430ff0, bra_reg_central.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_set_up_rules(this: usize) -> u32 {
    centro_oeste_rules(this);
    covered!("cqi_8 centro-oeste rules");
    create_main_schedule(League(this));
    1
}

/// League stage (-1) of the state leagues: qualified clubs (status 6) get the qualification record, relegated (3) the
/// relegation record; `fazer` false is a dry run.
pub(crate) unsafe fn record_state_league_stage(this: usize, club: usize, st: u8, fazer: bool) {
    let comp = read_usize(this + 4);
    if st == 6 {
        if fazer {
            covered!("cqk_7 state league qualified");
            bra_nat_first_add_qualified_record(club, comp, 0, 0x82, 0x32); // cqk7: the state championship qualifier
        }
    } else if st == 3 && fazer {
        covered!("cqk_7 state league relegated");
        bra_nat_first_add_relegation_record(club, comp); // cqk7: the club relegated from the state championship
    }
}

/// State league knockout: finds the club's table row; champion gets the champion record and destination 5, eliminated
/// get the knocked-out record (weight scaled by round) and destination -2; returns (row, destination).
pub(crate) unsafe fn record_state_knockout(this: League, club: usize, st: u8, game: usize, rounds: u32, fazer: bool) -> (usize, u8) {
    let game = Fixture(game);
    let comp = this.competition().addr();
    let n = this.club_count() as i32;
    let mut i = 0i32;
    while i < n {
        if read_usize(this.table() + league_table_row::SIZE * i as usize) == club {
            if st == 1 {
                if fazer {
                    covered!("cqk_7 state league champion");
                    add_champions_record(club, comp); // cqk7: the state champion record
                }
                let l = this.table() + league_table_row::SIZE * i as usize;
                if fazer {
                    write_u8(l + league_table_row::STATUS, 5);
                }
                return (l, 5);
            }
            if st == 2 || st == 0xff {
                if fazer {
                    // simplification: the original pushes eax (caller garbage above the word) and whole ecx/edx; the
                    // 0x4bf850 and 0x86c000 only read the words: the words are passed.
                    covered!("cqk_7 state league eliminated");
                    let weight = exe::comp_util_scale_by_round(0x1e, 0x32, game.round_number() as u16 as u32, rounds) as u32;
                    exe::staff_records_add_knocked_out_record(read_usize(G_STAFF_RECORDS), club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight); // cqk7: the eliminated club record
                }
                let l = this.table() + league_table_row::SIZE * i as usize;
                if fazer {
                    write_u8(l + league_table_row::STATUS, 0xfe);
                }
                return (l, 0xfe);
            }
        }
        i += 1;
    }
    (0, 0)
}

/// Centro-Oeste and Goiano (`bra_reg_central_update_staff_records_for_status`) stage handler: league stage -1, knockout at stage 0 (3-round scale); returns
/// (result, row, destination).
pub(crate) unsafe fn centro_oeste_end_of_stage(this: usize, club: usize, status: u32, stage: u32, game: usize, fazer: bool) -> (u32, usize, u8) {
    let (st, fa) = (status as u8, stage as u8);
    if fa == 0xff {
        record_state_league_stage(this, club, st, fazer);
        return (0, 0, 0);
    }
    if fa != 0 {
        return (0, 0, 0);
    }
    let (l, d) = record_state_knockout(League(this), club, st, game, 3, fazer);
    (0, l, d)
}

/// Mineiro, Paranaense and Carioca (`bra_reg_minas_gerais_update_staff_records_for_status`) stage handler: league stage -1, stages 0-1 return -1, knockout at stage
/// 2; returns (result, row, destination).
pub(crate) unsafe fn mineiro_end_of_stage(this: usize, club: usize, status: u32, stage: u32, game: usize, fazer: bool) -> (u32, usize, u8) {
    let (st, fa) = (status as u8, stage as u8 as i8);
    if fa == -1 {
        record_state_league_stage(this, club, st, fazer);
        return (0, 0, 0);
    }
    if fa < 2 {
        return (u32::MAX, 0, 0);
    }
    if fa != 2 {
        return (0, 0, 0);
    }
    let (l, d) = record_state_knockout(League(this), club, st, game, 1, fazer);
    (0, l, d)
}

/// NSL (`aus_nsl_update_staff_records_for_status`) stage handler: qualification records in the regular season and final stage, failed-to-qualify record,
/// champion record; returns (result, 0, 0).
pub(crate) unsafe fn nsl_end_of_stage(this: usize, club: usize, status: u32, stage: u32, fazer: bool) -> (u32, usize, u8) {
    let (st, fa) = (status as u8, stage as u8);
    let comp = read_usize(this + 4);
    if fa == 0xff {
        // a temporada regular
        if st == 6 {
            if fazer {
                covered!("cqk_7 nsl qualified");
                bra_nat_first_add_qualified_record(club, comp, 0x435, 0, 0x28); // cqk7: the NSL qualifier
            }
            return (0, 0, 0);
        }
        if st == 0xfe {
            return (u32::MAX, 0, 0);
        }
        return (0, 0, 0);
    }
    if fa == 0 {
        // a fase final
        if st == 6 {
            if fazer {
                bra_nat_first_add_qualified_record(club, comp, 0, 0x96, 0x28);
            }
            return (0, 0, 0);
        }
        if st == 0xfe {
            if fazer {
                exe::staff_records_add_failed_to_qualify_record(read_usize(G_STAFF_RECORDS), club, comp, 0x435, 0x28);
            }
            return (u32::MAX, 0, 0);
        }
        return (0, 0, 0);
    }
    if st == 1 && fazer {
        add_champions_record(club, comp);
    }
    (0, 0, 0)
}

/// Centre-West and Goias: at the end of the round robin, the clubs through to the knockout get the qualification record
/// (round 0x82, weight 0x32) and the relegated the relegation record; in the knockout (stage 0), the champion gets the
/// champion record and fate 5; the eliminated, the knocked-out record weighted 30 to 50 by round (over 3 rounds:
/// quarter-finals, semi-finals, final) and fate -2
/// Original: `BraRegCentral::update_staff_records_for_status` (0x4314e0, bra_reg_central.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let _ = (a4, a6);
    centro_oeste_end_of_stage(this, club, status, stage, game, true).0
}

/// The Centre-West state league at career creation: the year and the database competition, disciplinary rule 7 and,
/// with no saved state, importance 15, a round robin and the knockout (one stage besides the league), the rules, the
/// table with the state clubs, the fixtures, the order, the statistics and the predicted positions
/// Original: `BraRegCentral::BraRegCentral` (0x4304b0, bra_reg_central.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_bra_reg_central(this: usize, year: u32, record: usize) -> usize {
    bra_reg_bahia_construct_state_league(League(this), year, record, &CENTRO_OESTE_STATE_CHAMPIONSHIP, 7, true, "cqt_1 centro_oeste novo") // cqt1: the discipline and expected positions of the Centro-Oeste
}

/// The Centre-West turnover: archives the season in the statistics, clears the previous table and stages, moves to the
/// next year and rebuilds the rules, the table with the state clubs, the fixtures (round robin) and the table order;
/// then the predicted positions and the renewal of the state referees
/// Original: `BraRegCentral::start_new_season` (0x431090, bra_reg_central.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_start_new_season(this: usize) -> u32 {
    state_league_new_season(League(this), 0x430ef0, 0x98ae10, [0x1cb, 0x1d2, 0x1d8, 0x1df], 1, "cqp_7 virada do centro_oeste") // cqp7: the next year of the Centro-Oeste
}

/// The Centre-West next stage: the round robin is stage −1; when it ends, the stage becomes 0 and the top 8 go to the
/// quarter-finals (1st v 8th, 3rd v 6th, 7th v 2nd, 5th v 4th); past the last stage it is an error (the box)
/// Original: `BraRegCentral::advance_stage` (0x431240, bra_reg_central.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_advance_stage(this: usize) {
    state_league_advance_stage(League(this), 0x98ae10, 0x1f9, 0x4312d0);
}

/// the Centre-West league has 15 clubs: those with it as their reserve division in the database (the field that holds
/// the state or regional league), in database order; the table only counts when full; no TV money nor prize fund
/// Original: `BraRegCentral::load_region_clubs` (0x430ef0, bra_reg_central.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_load_region_clubs(this: usize) -> u32 {
    fill_state_league_table(League(this), 0xf, 0x98ae10, 0x168, KEY_CLUB_COMP_BRAZILIAN_CENTRAL_STATE_CHAMPIONSHIP, 0, "cql_8 centro_oeste cheio")
}

/// Centre-West: after the round robin, the top 8 go to the quarter-finals: 1st v 8th, 3rd v 6th, 7th v 2nd, 5th v 4th
/// (the seeds are the positions [inference: two legs])
/// Original: `BraRegCentral::create_knockout_stage` (0x4312d0, bra_reg_central.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_create_knockout_stage(this: usize) {
    create_knockout_from_table(League(this), &[0, 7, 2, 5, 6, 1, 4, 3], &[0, 7, 2, 5, 6, 1, 4, 3], 0x98ae10, 0x21c, 0x234, "cqn_9 centro_oeste"); // cqn9: 1º × 8º, 3º × 6º, 7º × 2º, 5º × 4º Centro-Oeste
}

/// The predicted positions of the Centre-West league (at creation and at the season turnover): the clubs sorted by strength; the
/// first ones get the knockout places, 1, 2, 3, 3, 5, 5, 5, 5, and the others their place in the order (`state_league_predicted_positions`
/// with `CENTRAL_PREDICTED`); it is the board and press expectation for each club [inference]. The error boxes at
/// lines 0x30c (no statistics) and 0x314 (no memory).
/// Original: `BraRegCentral::set_predicted_positions` (0x431610, bra_reg_central.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_set_predicted_positions(this: usize) {
    state_league_predicted_positions(this, &CENTRAL_PREDICTED)
}

/// Comparer for `bra_reg_central_set_predicted_positions` (`compare_state_league_predicted`, side by side).
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_central_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BRA_REG_CENTRAL_SET_PREDICTED_POSITIONS);
    compare_state_league_predicted("bra_reg_central_set_predicted_positions", this, &CENTRAL_PREDICTED, || o(this));
}

/// The Centre-West state league schedule (the virtual `comp_vtable::CREATE_SCHEDULE`): the stage from
/// `bra_reg_central_schedule_stage`, run by the schedule machine of cqp_11 (`create_round_table`: the outputs, the table of
/// 0x41 bytes per round and, for each round, its date (day, month, years after the season's, weekday and code) and its
/// fixtures; the rest of the table is left as allocated); a stage without a table returns 0 and writes nothing.
/// Original: `BraRegCentral::create_schedule` (0x4307b0, bra_reg_central.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn bra_reg_central_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_round_table(Cup(this), bra_reg_central_schedule_stage(stage), rounds, extra, league, 0x98ae10)
}

pub(crate) unsafe extern "thiscall" fn compare_bra_reg_central_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_BRA_REG_CENTRAL_CREATE_SCHEDULE);
    asia_club_champ_compare_round_table("bra_reg_central_create_schedule", stage, bra_reg_central_schedule_stage(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| bra_reg_central_create_schedule(this, stage, r, e, l))
}

/// The stages of the Centre-West round table: the round-robin stage (-1) (a league): 15 rounds, from 11 January to 6 April; stage 0
/// (knockout or final stage): 3 rounds, from 7 April to 10 May.
pub(crate) fn bra_reg_central_schedule_stage(stage: u32) -> Option<ScheduleStage> {
    match stage as u8 as i8 {
        -1 => Some(ScheduleStage { league: 1, rounds: 15, extra: 0, extra_check: false, size: 0x3cf, row: 0xa4,
            ops: &CENTRAL_LEAGUE_STAGE_OPS, name: "cqw_1 centre-west league" }),
        0 => Some(ScheduleStage { league: 0, rounds: 3, extra: 0, extra_check: false, size: 0x138, row: 0x114,
            ops: &CENTRAL_STAGE_0_OPS, name: "cqw_1 centre-west stage 0" }),
        _ => None,
    }
}

/// The Centre-West league: the fixed places 1, 2, 3, 3, 5, 5, 5, 5 (the quarter-finals).
pub(crate) const CENTRAL_PREDICTED: StateLeaguePredicted = StateLeaguePredicted { file: 0x98ae10, lines: [0x30c, 0x314], places: &[1, 2, 3, 3, 5, 5, 5, 5], label: "cqx_3 centre-west predicted" }; // cqx3: the centre-west places

/// The Centre-West state league, the round-robin stage: 15 rounds (from 11 January to 6 April), 975 bytes, 56 operations.
pub(crate) const CENTRAL_LEAGUE_STAGE_OPS: [AsiaClubChampScheduleOp; 56] = [
    Cqp11D(0, 0xb, 1, 0, 6, 1, 0), Cqp11L(0, 0, 5, 1, 1, 0), Cqp11L(0, 1, 5, 1, 1, 0), Cqp11L(0, 2, -1, -1, -1, 0),
    Cqp11D(1, 0x12, 1, 0, 6, 2, 0), Cqp11L(1, 0, 5, 1, 1, 0), Cqp11L(1, 1, 5, 1, 1, 0), Cqp11L(1, 2, -1, -1, -1, 0),
    Cqp11D(2, 0x19, 1, 0, 6, 1, 0), Cqp11L(2, 0, 5, 1, 1, 0), Cqp11L(2, 1, 5, 1, 1, 0), Cqp11L(2, 2, -1, -1, -1, 0),
    Cqp11D(3, 4, 2, 0, 6, 1, 0), Cqp11L(3, 0, 5, 1, 1, 0), Cqp11L(3, 1, 5, 1, 1, 0), Cqp11L(3, 2, -1, -1, -1, 0),
    Cqp11D(4, 0xb, 2, 0, 6, 1, 0), Cqp11L(4, 0, 5, 1, 1, 0), Cqp11L(4, 1, 5, 1, 1, 0), Cqp11L(4, 2, -1, -1, -1, 0),
    Cqp11D(5, 0x12, 2, 0, 6, 1, 0), Cqp11L(5, 0, 5, 1, 1, 0), Cqp11L(5, 1, 5, 1, 1, 0), Cqp11L(5, 2, -1, -1, -1, 0),
    Cqp11D(6, 0x19, 2, 0, 6, 1, 0), Cqp11L(6, 0, 5, 1, 1, 0), Cqp11L(6, 1, 5, 1, 1, 0), Cqp11L(6, 2, -1, -1, -1, 0),
    Cqp11D(7, 1, 3, 0, 6, 1, 0), Cqp11L(7, 0, 5, 1, 1, 0), Cqp11L(7, 1, 5, 1, 1, 0), Cqp11L(7, 2, -1, -1, -1, 0),
    Cqp11D(8, 4, 3, 0, 2, 2, 0), Cqp11L(8, 0, -1, -1, -1, 0), Cqp11D(9, 8, 3, 0, 6, 1, 0), Cqp11L(9, 0, 5, 1, 1, 0),
    Cqp11L(9, 1, 5, 1, 1, 0), Cqp11L(9, 2, -1, -1, -1, 0), Cqp11D(0xa, 0xf, 3, 0, 6, 1, 0),
    Cqp11L(0xa, 0, 5, 1, 1, 0), Cqp11L(0xa, 1, 5, 1, 1, 0), Cqp11L(0xa, 2, -1, -1, -1, 0),
    Cqp11D(0xb, 0x16, 3, 0, 6, 1, 0), Cqp11L(0xb, 0, 5, 1, 1, 0), Cqp11L(0xb, 1, 5, 1, 1, 0),
    Cqp11L(0xb, 2, -1, -1, -1, 0), Cqp11D(0xc, 0x19, 3, 0, 2, 2, 0), Cqp11L(0xc, 0, -1, -1, -1, 0),
    Cqp11D(0xd, 0x1d, 3, 0, 6, 1, 0), Cqp11L(0xd, 0, 5, 1, 1, 0), Cqp11L(0xd, 1, 5, 1, 1, 0),
    Cqp11L(0xd, 2, -1, -1, -1, 0), Cqp11D(0xe, 6, 4, 0, 6, 1, 0), Cqp11L(0xe, 0, 5, 1, 1, 0),
    Cqp11L(0xe, 1, 5, 1, 1, 0), Cqp11L(0xe, 2, -1, -1, -1, 0),
];

/// The Centre-West state league, stage 0: 3 rounds (from 7 April to 10 May), 312 bytes, 54 operations.
pub(crate) const CENTRAL_STAGE_0_OPS: [AsiaClubChampScheduleOp; 54] = [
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

/// Destroys the Central regional championship (`drop_regional_league`).
/// Original: `BraRegCentral::~BraRegCentral` (0x4306f0, bra_reg_central.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_bra_reg_central(this: usize) {
    drop_regional_league(this, 0x968068);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_bra_reg_central(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_BRA_REG_CENTRAL)(this)
}

/// The scalar deleting destructor of the Central regional championship: `BraRegCentral::~BraRegCentral` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `BraRegCentral::scalar_deleting_destructor` (0x4306d0, bra_reg_central.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_bra_reg_central(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x4306f0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_bra_reg_central(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_BRA_REG_CENTRAL)(this, flags)
}
