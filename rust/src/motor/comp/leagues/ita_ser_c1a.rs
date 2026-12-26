use super::*;

/// Club of row i of the league table (+0xb1, 0x3b bytes).
pub(crate) unsafe fn ita_ser_c1a_league_row_club(league: League, i: u32) -> u32 {
    read_usize(league.table() + i * league_table_row::SIZE)
}

/// Stage advance of the three (League::advance_stage, slot +0x28; the body of `ita_ser_c1a_advance_stage`, `ita_ser_c1b_advance_stage` and `eng_third_advance_stage`): error
/// box at the last stage, otherwise the next stage, creating the end-of-league stages on reaching stage 0.
///
/// With the current stage (+0x30) already at the last one (+0x2c − 1, signed), the error box of source file `arquivo`
/// at line `linha`; otherwise +0x30 + 1 and, on reaching stage 0 (the first after the league), it creates the stages
/// (`criar`: mov ecx, this -> thiscall, ret 0).
pub(crate) unsafe fn ita_ser_c1a_advance_stage_cql5_advance_stage(this: League, file: u32, row: u32, create: u32) {
    let stage = this.current_stage() as i32;
    if stage >= (this.stage_count() as i32).wrapping_sub(1) {
        show_error_at(file, row);
        return;
    }
    let new = stage.wrapping_add(1);
    this.set_current_stage(new as u32);
    if new == 0 {
        covered!("cql_5 league end stages");
        let f: unsafe extern "thiscall" fn(u32) = core::mem::transmute(create as usize);
        f(this.addr()); // cql5: the end-of-league stages
    }
}

/// after the league, the current stage goes up; on the first, the play-off and the play-out are created; past the last,
/// the error box
/// Original: `ItaSerC1a::advance_stage` (0x64b9e0, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_advance_stage(this: u32) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea474, 0x250, 0x64ba70)
}

/// Comparer of advance_stage: side by side on +0x30 when no stage is created; else only the original.
pub(crate) unsafe fn ita_ser_c1a_compare_advance_stage(name: &str, this: League, original: impl FnOnce(), copy: impl FnOnce()) {
    let stage = this.current_stage() as i32;
    if stage >= (this.stage_count() as i32).wrapping_sub(1) || stage.wrapping_add(1) == 0 {
        return original();
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[((this.addr() + league::CURRENT_STAGE) as usize as u32, 4)], original, copy);
    SCOREBOARD.record(igual, || format!("{}({:#x}) original={:x?} rust={:x?}", name, this.addr(), mo, mr));
}

/// The rows of the 4 clubs of the promotion play-off (2nd v 5th, 3rd v 4th: the list is 5th, 2nd, 4th, 3rd) and of the
/// relegation play-out (14th v 17th, 15th v 16th: 17th, 14th, 16th, 15th), in the order of the list that goes to the
/// stage.
pub(crate) const PROMOTION_PLAYOFF_ROWS: [u32; 4] = [4, 1, 3, 2]; // cql5: the promotion play-off rows
pub(crate) const PLAYOUT_ROWS: [u32; 4] = [16, 13, 15, 14]; // cql5: the play-out rows

/// Creates the end-of-league stages: the champion goes to the Serie C1 Super Cup, and the play-off and play-out
/// Cup_Stages are built with their first-round draw. Body of both `create_playoff_stages` and `create_play_off_stages`, identical except for the
/// source file, the line numbers and the order in which the lists are freed at the end.
///
/// 1) The champion (row 0) goes to the Serie C1 Super Cup (competition [[0xadadfc] + [0x9cf938] × 4], entrant list
/// [+0xa7] of 6 bytes): in slot 0 if empty, otherwise in slot 1.
///
/// 2) The 4-club list (malloc `exe::crt_malloc` of 0x10: push; add esp, 4 -> cdecl; out of memory: the error box for line
/// `linhas[0]` and return) with those in the play-off rows (PROMOTION_PLAYOFF_ROWS).
///
/// 3) The stage 0 schedule (virtual +0x3c: push 0; push &extra; push &rodadas; push 0; mov ecx, this -> thiscall, ret
/// 0x10; returns the template; `rodadas` and `extra` are words).
///
/// 4) The stage (operator new `exe::crt_operator_new` of 0xb2: push; add esp, 4 -> cdecl; Cup_Stage::Cup_Stage `construct_cup_stage`: 15 arguments
/// pushed, mov ecx, new -> thiscall, ret 0x3c: the league, the clubs (+0xbf, signed byte), the list, the rounds, the
/// competition record (+4), the template, the year (+0x40), 0, 1, the `extra`, 0x14, 0, 0, 0 and the table positions of
/// the 4 (local 4-byte record: 4, 1, 3, 2)) goes to [+0xc][0]; no stage: the error box for line `linhas[1]` and return;
/// otherwise the first-round draw (Cup::set_up_round `set_up_round`: push 0; mov ecx, stage -> thiscall, ret 4) and the
/// template is freed (`exe::crt_free`: push; add esp, 4 -> cdecl).
///
/// 5) The same with stage 1 and the play-out clubs (PLAYOUT_ROWS; positions 16, 13, 15, 14 in the local record and 1, 1
/// in the two bytes) at [+0xc][1]; frees the list and the template (in `lista_primeiro` order); no stage: the error box
/// for line `linhas[2]`; otherwise the first-round draw and +0x30 = 1.
///
/// The high bits of the words the original pushes as dwords (the clubs, the rounds, the year and the `extra`) are
/// garbage from the stack or other registers; the constructor reads only the word (`construct_cup_stage`: mov ax, word ptr [esp +
/// ...]) and the copy passes zero there.
pub(crate) unsafe fn create_end_of_league_stages(this: League, file: u32, rows: [u32; 3], list_first: bool) {
    let stage_of_cup: unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> u32 =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE as usize);
    let calendario: unsafe extern "thiscall" fn(u32, u32, *mut u32, *mut u32, u32) -> u32 = core::mem::transmute((read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE)) as usize);
    // the Série C1 Super Cup
    let cup = Cup(read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_ITALIAN_C1_SUPER_CUP) * 4));
    let entrants = cup.team_table();
    let champion = ita_ser_c1a_league_row_club(this, 0);
    if read_usize(entrants) != 0 {
        write_usize(entrants + 6, champion);
    } else {
        write_usize(entrants, champion);
    }
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(file, rows[0]);
        return;
    }
    for (k, &i) in PROMOTION_PLAYOFF_ROWS.iter().enumerate() {
        write_usize(list + ((k * 4) as u32), ita_ser_c1a_league_row_club(this, i));
    }
    let clubs = (this.promotion_playoff_count() as i8) as i16 as u16 as u32;
    let year = (this.year() as u16) as u32;
    let record = this.competition().addr();
    let (mut rodadas, mut extra) = (0u32, 0u32);
    let gabarito = calendario(this.addr(), 0, &mut rodadas, &mut extra, 0);
    let positions: [u8; 4] = [4, 1, 3, 2]; // cql5: the play-off positions
    let mut stage = exe::crt_operator_new(0xb2);
    if stage != 0 {
        stage = stage_of_cup(stage, this.addr(), clubs, list, rodadas & 0xffff, record, gabarito, year, 0, 1, extra & 0xffff, 0x14, 0, 0, 0, positions.as_ptr());
    }
    write_usize(this.stages(), stage);
    if read_usize(this.stages()) == 0 {
        show_error_at(file, rows[1]);
        return;
    }
    exe::cup_set_up_round(read_usize(this.stages()), 0);
    exe::crt_free(gabarito);
    let (mut rodadas, mut extra) = (0u32, 0u32);
    let calendario: unsafe extern "thiscall" fn(u32, u32, *mut u32, *mut u32, u32) -> u32 = core::mem::transmute((read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE)) as usize);
    let gabarito = calendario(this.addr(), 1, &mut rodadas, &mut extra, 0);
    for (k, &i) in PLAYOUT_ROWS.iter().enumerate() {
        write_usize(list + ((k * 4) as u32), ita_ser_c1a_league_row_club(this, i));
    }
    let positions: [u8; 4] = [0x10, 0xd, 0xf, 0xe];
    let mut stage = exe::crt_operator_new(0xb2);
    if stage != 0 {
        stage = stage_of_cup(stage, this.addr(), clubs, list, rodadas & 0xffff, record, gabarito, year, 1, 1, extra & 0xffff, 0x14, 0, 0, 0, positions.as_ptr());
    }
    write_usize(this.stages() + 4, stage);
    if list_first {
        exe::crt_free(list);
        exe::crt_free(gabarito);
    } else {
        exe::crt_free(gabarito);
        exe::crt_free(list);
    }
    if read_usize(this.stages() + 4) == 0 {
        show_error_at(file, rows[2]);
        return;
    }
    exe::cup_set_up_round(read_usize(this.stages() + 4), 0);
    this.set_current_stage(1);
}

/// the C1/A rule (18 clubs): the champion goes up directly and enters the Serie C1 Super Cup; 2nd v 5th and 3rd v 4th
/// play the promotion play-off (the second place); 14th v 17th and 15th v 16th play the play-out (the losers go down
/// with the 18th [inference]); each is a cup stage with the league's own schedule
/// Original: `ItaSerC1a::create_playoff_stages` (0x64ba70, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn create_playoff_stages(this: u32) {
    create_end_of_league_stages(League(this), 0x9ea474, [0x27c, 0x290, 0x2b3], true)
}

/// Comparer of the end-of-league stages: runs only the original and checks the Super Cup slot, both stages and +0x30 =
/// 1.
pub(crate) unsafe fn compare_end_of_league_stages(name: &str, this: League, original: impl FnOnce()) {
    let cup = Cup(read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_ITALIAN_C1_SUPER_CUP) * 4));
    let entrants = cup.team_table();
    let champion = ita_ser_c1a_league_row_club(this, 0);
    let slot = if read_usize(entrants) != 0 { entrants + 6 } else { entrants };
    original();
    let stages = this.stages();
    let ok = read_usize(slot) == champion && stages != 0 && read_usize(stages) != 0 && read_usize(stages + 4) != 0 && this.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("{}({:#x}): slot da Supercopa {:#x} (champion {:#x}), stages {:#x}, +0x30 = {}", name, this.addr(), read_usize(slot), champion, stages, this.current_stage() as i32));
}

/// the Serie C1 schedule (each group of 18): 34 rounds from 5 September to 7 May, nearly all on the same weekday (6)
/// and two midweek; no TV slots. The promotion play-offs (stage 0): two-legged semi-finals on 21 and 28 May (4 clubs,
/// no draw) and the final on 4 and 11 June; the play-outs (stage 1) [inference: relegation]: 2 two-legged ties on the
/// semi-final dates, no draw
/// Original: `ItaSerC1a::create_schedule` (0x64ad80, ita_ser_c1a.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea474, rows: [0xab, 0x155, 0x18f] })
}

/// the club's place forecast in C1/A: in the league, best and worst place become bands (2 to 5 = the promotion
/// play-off: best 2, worst 5; 14 to 17 = the play-out: best 14, worst 17); in the play-off, places + 1; in the
/// play-out, the winner stays at 14 and the loser at 16
/// Original: `ItaSerC1a::set_club_progress` (0x64bd80, ita_ser_c1a.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_set_club_progress(this: u32, club: u32, stage: u32, current: u32, best: u32, worst: u32) {
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8)
}

/// the 2001/02 C1/A: the 306 matches (34 rounds of 9) fixed by club name; with a name missing from the database, the
/// list is dropped and the league draws its schedule
/// Original: `ItaSerC1a::set_up_fixed_fixtures` (0x64be90, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_set_up_fixed_fixtures(this: u32) {
    set_up_fixed_fixtures_body(League(this), &C1A_FIXTURES, 0x9ea474, 0x3fd)
}

/// C1/A: discipline 0x11, the league and 2 stages (the promotion play-off and the play-out), the real 2001/02 fixture
/// list
/// Original: `ItaSerC1a::ItaSerC1a` (0x64aa70, ita_ser_c1a.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c1a(this: u32, year: u32, record: u32) -> u32 {
    construct_italian_division(League(this), year, record, &SERIE_C1A_DIVISION)
}

/// Serie C1/A (18): the champion goes up to B, 2nd to 5th go to the promotion play-off, 14th to 17th to the relegation
/// play-out and the last goes down; tie-breaks 1 and 2; the league below stored is C1/B (as in the original)
/// Original: `ItaSerC1a::set_up_rules` (0x64b770, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_set_up_rules(this: u32) -> u32 {
    covered!("cqi_6 c1a rules");
    ita_ser_a_apply_league_rules(League(this), &serie_c1a_rules(this))
}

/// Serie C1/A has 18 clubs; no prize fund and no TV money
/// Original: `ItaSerC1a::create_table` (0x64b670, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_create_table(this: u32) -> u32 {
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea474, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C1_A).unwrap_or(false) as u32
}

/// The season turnover of Serie C1 A: the season archived in the statistics, the table, the round dates and the stages
/// cleared, the year moved on by one and the rules, the table, the fixtures and the order rebuilt; then the predicted
/// positions, the board expectations and the referee renewal.
///
/// The league turnover template of Brazil's Series B (`bra_nat_second_start_new_season`, checked instruction by
/// instruction): `league::SEASON_CLOSED` = 0, then `rebuild_season`: the table freed (League::free_table
/// `exe::league_free_table`, thiscall(this, 0), ret 4); `.round_dates()` freed (`exe::crt_free`) and zeroed; with
/// statistics, Comp_Stats::archive_season_and_reset (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1),
/// ret 4); with a current stage ≥ 0, the stages 0..=`.current_stage()` destroyed (virtual 0 with 1; the stage array
/// itself is kept); the year up by one and `league::CURRENT_STAGE` = −1. Then, each with its own box (ita_ser_c1a.cpp, lines 0x220, 0x227,
/// 0x22d and 0x234) when it returns 0: the rules (virtual `comp_vtable::SET_UP_RULES`), the table (ItaSerC1a::create_table at 0x64b670, thiscall, ret 0),
/// the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the order (League::sort_table
/// `exe::league_sort_table`, thiscall(this, 0), ret 4); then the predicted positions (virtual
/// `comp_vtable::SET_PREDICTED_POSITIONS`), the board expectations (League::set_club_season_expectations) and the
/// referee renewal (OfficialsManager::renew_officials `exe::officialsmanager_renew_officials`,
/// thiscall([`G_OFFICIALS_MANAGER`], `.competition()`), ret 4), whose eax it returns. After a box the copy returns 0
/// (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `ItaSerC1a::start_new_season` (0x64b820, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c1a_start_new_season(this: u32) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x64b670, 0x9ea474, [0x220, 0x227, 0x22d, 0x234], 1) { // mwf7: the turnover of Serie C1 A
        return 0;
    }
    covered!("mwf_7 Serie C1 A rollover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_c1a_start_new_season`: only the original runs (it frees and rebuilds the league); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_SER_C1A_START_NEW_SEASON as u32);
    compare_state_league_new_season("ita_ser_c1a_start_new_season", League(this), || o(this))
}

/// Destroys the Italian Serie C1/A (`drop_stage_league_unchecked` with the vtable 0x96c534).
/// Original: `ItaSerC1a::~ItaSerC1a` (0x64acc0, ita_ser_c1a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_c1a(this: u32) {
    drop_stage_league_unchecked(League(this), 0x96c534);
}

/// The scalar deleting destructor of the Italian Serie C1/A (`delete_through`).
/// Original: `ItaSerC1a::scalar_deleting_destructor` (0x64aca0, ita_ser_c1a.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_c1a(this: u32, flags: u32) -> u32 {
    delete_through(this, flags, 0x64acc0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_c1a(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DROP_ITA_SER_C1A as u32)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_c1a(this: u32, flags: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_DELETE_ITA_SER_C1A as u32)(this, flags)
}

/// Destroys a league whose stage vector is freed unchecked (thiscall, ret 0; the SEH frame only covers the base on the
/// exception path): the class vtable back, the table freed (`exe::league_free_table` with 0), the round dates freed and
/// cleared, every stage 0..=`current_stage` (signed, read again each time) destroyed through its virtual 0 with 1, the
/// stage vector freed without a test and left as it is (the current stage too), the statistics destroyed (left as they
/// are), then League::~League (`exe::drop_league`). Unlike `drop_stats_league`, the vector is not tested nor cleared.
pub(crate) unsafe fn drop_stage_league_unchecked(this: League, vtable: u32) {
    write_usize(this.addr(), vtable);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + 4 * k as u32);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(u32, u32) -> u32 = core::mem::transmute((read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR)) as usize);
            destroy(stage, 1);
        }
        k += 1;
    }
    exe::crt_free(this.stages());
    delete_comp_stats(this.comp_stats());
    exe::drop_league(this);
}
