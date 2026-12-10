use super::*;

/// Builds the Finnish First Division: discipline rule 10 (the Finnish league one) and four stages after the North
/// group; with no saved state, the rules, the North group table, the fixtures, the order and the stats; then the South
/// group stage and the predicted positions of both groups.
///
/// `FinFirst::FinFirst(year, record)`: `construct_league_with_stages` with vtable 0x96a400, discipline byte 0xa, four
/// extra stages (malloc of 0x10), `FinFirst::set_up_rules` (0x593b80) and `FinFirst::create_table` (0x593a70); the
/// boxes of fin_first.cpp lines 0x4a, 0x51, 0x58, 0x61, 0x68; at the end FinFirst::create_south_group_stage (0x594cd0)
/// and FinFirst::set_predicted_positions (0x594ff0), direct calls (thiscall, ret 0), instead of
/// League::set_predicted_positions.
/// Original: `FinFirst::FinFirst` (0x592eb0, fin_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fin_first(this: usize, year: u32, record: usize) -> usize {
    construct_league_with_stages(League(this), year, record, &FINNISH_FIRST_DIVISION)
}

/// Comparer for `construct_fin_first`.
pub(crate) unsafe extern "thiscall" fn compare_construct_fin_first(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_FIN_FIRST);
    compare_league_with_stages_ctor("construct_fin_first", League(this), year, record, &FINNISH_FIRST_DIVISION, || o(this, year, record))
}

/// Sets up the rules of the Finnish First Division (Ykkönen): three legs, 3 points for a win; 2 go up, 1 plays the
/// relegation play-off and 2 go down; 7 substitutes and 3 substitutions.
///
/// `FinFirst::set_up_rules()`: the writes of `finnish_first_rules` and the main-stage round table (virtual
/// `comp_vtable::CREATE_SCHEDULE`) into `league::ROUND_DATES`. Returns 1.
/// Original: `FinFirst::set_up_rules` (0x593b80, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_set_up_rules(this: usize) -> u32 {
    covered!("mwe_5 ykkonen rules");
    eng_prm_apply_league_rules(League(this), &finnish_first_rules())
}

/// Comparer for `fin_first_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIN_FIRST_SET_UP_RULES);
    eng_prm_compare_league_rules("fin_first_set_up_rules", League(this), finnish_first_rules(), || o(this), || fin_first_set_up_rules(this))
}

/// Creates the Finnish First Division table of the league stage: the North group, 10 clubs (those of the division
/// whose regional group is the North one, in database order); no prize fund nor TV money.
///
/// `FinFirst::create_table()`: `.set_club_count()` = 10, the table (`exe::crt_malloc` of 0x24e; out of memory: the box
/// of fin_first.cpp (0x9c818c) line 0x1ad and 0), the clubs of `club_in_finnish_north_group` in database order;
/// returns 1 if it filled, otherwise 0. (The South group is a separate stage, FinFirst::create_south_group_stage.)
/// Original: `FinFirst::create_table` (0x593a70, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0xa);
    if !allocate_first_division_table(this, 0x24e, 0x9c818c, 0x1ad) {
        return 0;
    }
    covered!("mwe_7 ykkonen north table");
    fill_first_division_rows(this, |c| club_in_finnish_north_group(c)) as u32 // mwe7: the North group clubs
}

/// Comparer for `fin_first_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIN_FIRST_CREATE_TABLE);
    compare_first_division_table("fin_first_create_table", League(this), 0xa, |c| club_in_finnish_north_group(c), || o(this))
}

/// The Ykkönen turnover: archives the season, clears the table, the round dates and the stages (and their vector, which
/// is allocated again), moves to the next year and rebuilds the rules, the North group table, the fixtures and the
/// order; then the board expectations, the referee renewal, the South group stage and the predicted positions.
///
/// `FinFirst::start_new_season()`: `league::SEASON_CLOSED` = 0, `exe::league_free_table`(0), the round dates freed
/// and zeroed, `exe::comp_stats_archive_season_and_reset`(1) when there are statistics, the stages 0..=current (when
/// current ≥ 0) destroyed by their virtual 0 with 1; the current stage −1, the stage vector freed (`exe::crt_free`),
/// the year + 1 and a new vector of 4 × `.stage_count()` bytes (`exe::crt_malloc`; 0 when there are no stages). Then,
/// each with the box of fin_first.cpp (0x9c818c) when it returns 0 (lines 0x21b, 0x222, 0x228, 0x22f, and 0 is
/// returned): the rules (virtual `comp_vtable::SET_UP_RULES`), `FinFirst::create_table` (0x593a70),
/// `exe::league_create_fixtures` and `exe::league_sort_table`(0). Then League::set_club_season_expectations,
/// OfficialsManager::renew_officials(record) on `G_OFFICIALS_MANAGER`, FinFirst::create_south_group_stage (0x594cd0,
/// thiscall, ret 0) and the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), whose eax is
/// returned.
/// Original: `FinFirst::start_new_season` (0x593c20, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    let l = this.round_dates();
    if l != 0 {
        exe::crt_free(l);
        this.set_round_dates(0);
    }
    let stats = this.comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    if (this.current_stage() as i32) >= 0 {
        let mut i = 0i32;
        loop {
            let f = read_usize(this.stages() + 4 * i as usize);
            if f != 0 {
                let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f)));
                destroy(f, 1);
            }
            i += 1;
            if i > this.current_stage() as i32 {
                break;
            }
        }
    }
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    exe::crt_free(this.stages());
    this.set_year(this.year().wrapping_add(1)); // mwe9: the Ykkonen next year
    let n = this.stage_count() as i32;
    let v = if n > 0 { exe::crt_malloc((n as u32).wrapping_mul(4)) } else { 0 };
    this.set_stages(v);
    let file = 0x9c818c;
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(file, 0x21b);
        return 0;
    }
    if exe::finfirst_create_table(this) == 0 {
        show_error_at(file, 0x222);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(file, 0x228);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(file, 0x22f);
        return 0;
    }
    covered!("mwe_9 ykkonen turnover");
    exe::league_set_club_season_expectations(this);
    exe::officialsmanager_renew_officials(read_usize(G_OFFICIALS_MANAGER), this.competition().addr());
    exe::finfirst_create_south_group_stage(this);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS)
}

/// Comparer for `fin_first_start_new_season`: the year + 1, and the stage vector allocated again when there are
/// stages.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FIN_FIRST_START_NEW_SEASON);
    let r = compare_state_league_new_season("fin_first_start_new_season", League(this), || o(this));
    let l = League(this);
    let ok = (l.stages() != 0) == (l.stage_count() as i32 > 0);
    SCOREBOARD.record(ok, || format!("fin_first_start_new_season({:#x}) stages {} vector {:#x}", this, l.stage_count(), l.stages()));
    r
}

/// Moves the Ykkönen to its next stage: after the North group (and the South group stage 0) the play-off stages are
/// built at stage 1; stage 2 waits for the Veikkausliiga to finish and then the Premier Division play-off is built at
/// stage 3; at the last stage, the error box (line 0x2ce).
///
/// `FinFirst::advance_stage()`: at the last stage (`.current_stage()` ≥ `.stage_count()` − 1, signed), the box of
/// fin_first.cpp (0x9c818c) line 0x2ce and nothing else. At stage 2, only when the Veikkausliiga
/// (`KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`) is complete (virtual `comp_vtable::CHECK_COMPLETE` with (0, 1)), after
/// its virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`; otherwise nothing. Then the current stage goes up by one: on
/// reaching 1, FinFirst::create_play_off_stages (0x594080); on reaching 3, FinFirst::create_premier_play_off_stage
/// (0x594610) (direct calls, thiscall, ret 0).
/// Original: `FinFirst::advance_stage` (0x593f90, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_advance_stage(this: usize) {
    let this = League(this);
    let stage = this.current_stage() as i32;
    if stage >= (this.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9c818c, 0x2ce);
    }
    if stage == 2 {
        let p = comp_by_global(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION);
        let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(p) + comp_vtable::CHECK_COMPLETE));
        if complete(p, 0, 1) == 0 {
            return;
        }
        let update: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(p) + league_vtable::UPDATE_POSITIONS_AND_STATUS));
        update(p); // mwe11: the Veikkausliiga statuses brought up to date
    }
    let stage = stage.wrapping_add(1);
    this.set_current_stage(stage as usize);
    let next: usize = match stage {
        1 => 0x594080,
        3 => 0x594610,
        _ => return,
    };
    covered!("mwe_11 ykkonen next stage built");
    let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(next);
    f(this.addr());
}

/// Writes a club's current, best and worst progress codes in its Comp_Stats entry, interleaving the two groups and
/// mapping the play-off results to the codes after the league places.
///
/// `FinFirst::set_club_progress(club, stage, current, best, worst)`: the entry of the club in the league's Comp_Stats
/// (`exe::comp_stats_find_club_entry`, thiscall, ret 4). Stage (a signed byte) below 1 (the groups): each value v
/// becomes 2v − 1 (a byte; the North and South places interleave). Stage 1: as they come. Stage 3: for a club whose
/// division (`club::DIVISION`, read without a null check) is the Veikkausliiga, the entry of the Veikkausliiga's
/// Comp_Stats (`G_COMP_OBJECT_TABLE` by `KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`, its `league::COMP_STATS`) with 1 → 11
/// and 2 → 12; any other club, as they come in the Ykkönen entry. Stage 2: for an Ykkönen club
/// (`KEY_CLUB_COMP_FINNISH_FIRST_DIVISION`), 1 → 15 and 3 → 17; any other club, nothing is written. Other stages: as
/// they come. The bytes go to `comp_stats_club::CURRENT_POSITION`, `::BEST_POSITION` and `::WORST_POSITION` (the entry
/// is not checked for null).
/// Original: `FinFirst::set_club_progress` (0x593e10, fin_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn fin_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let this = League(this);
    let club = Club(club);
    let mut e = exe::comp_stats_find_club_entry(this.comp_stats(), club);
    let s = stage as u8 as i8;
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    if s < 1 {
        covered!("mwe_11 ykkonen group progress");
        c = c.wrapping_shl(1).wrapping_sub(1); // mwe11: the group places interleaved
        b = b.wrapping_shl(1).wrapping_sub(1);
        w = w.wrapping_shl(1).wrapping_sub(1);
    } else if s == 3 {
        if read_usize(club.division().addr()) == read_usize(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION) {
            e = exe::comp_stats_find_club_entry(read_usize(comp_by_global(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION) + league::COMP_STATS), club);
            c = finnish_progress_code(3, c);
            b = finnish_progress_code(3, b);
            w = finnish_progress_code(3, w);
        }
    } else if s == 2 {
        if read_usize(club.division().addr()) != read_usize(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION) {
            return;
        }
        c = finnish_progress_code(2, c);
        b = finnish_progress_code(2, b);
        w = finnish_progress_code(2, w);
    }
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `fin_first_advance_stage`: only the original runs (it builds stages); the current stage stays (at the
/// last stage, or at stage 2 with the Veikkausliiga still playing) or goes up by one.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_ADVANCE_STAGE);
    let l = League(this);
    let before = l.current_stage() as i32;
    let last = before >= (l.stage_count() as i32).wrapping_sub(1);
    o(this);
    let after = l.current_stage() as i32;
    // A fase sobe 1 e, quando a nova e 1 ou 3, a rotina chama o construtor da fase seguinte (0x594080 / 0x594610),
    // que avanca de novo: de 0 o original para em 2 (visto no jogo real da 304). Entao a invariante verdadeira e "a
    // fase subiu ao menos 1", nao "subiu exatamente 1" (17/11/2026).
    let ok = if last {
        after == before
    } else if before == 2 {
        after == 2 || after >= 3
    } else {
        after >= before + 1 && after <= (l.stage_count() as i32).wrapping_sub(1)
    };
    SCOREBOARD.record(ok, || format!("fin_first_advance_stage({:#x}) before={} after={}", this, before, after));
}

/// Comparer for `fin_first_set_club_progress`: side by side on the 3 bytes of the entry the routine writes (the
/// Veikkausliiga's at stage 3 for a Veikkausliiga club); only the original without an entry.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let this = League(this);
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_FIN_FIRST_SET_CLUB_PROGRESS);
    let premier_club = club.division().addr() != 0 && read_usize(club.division().addr()) == read_usize(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION);
    let stats = if stage as u8 as i8 == 3 && premier_club { read_usize(comp_by_global(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION) + league::COMP_STATS) } else { this.comp_stats() };
    let e = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if e == 0 || club.division().addr() == 0 {
        return o(this.addr(), club.addr(), stage, current, best, worst);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e + comp_stats_club::CURRENT_POSITION, 3)], || o(this.addr(), club.addr(), stage, current, best, worst), || fin_first_set_club_progress(this.addr(), club.addr(), stage, current, best, worst));
    SCOREBOARD.record(same, || format!("fin_first_set_club_progress({:#x}, {:#x}, stage {}, {} {} {}) original={:x?} rust={:x?}", this.addr(), club.addr(), stage as u8 as i8, current as u8, best as u8, worst as u8, mo, mr));
}

/// The Ykkonen schedule: the two groups (stages −1 and 0) have the same 27 rounds (three legs of 10 clubs), from 29 April
/// to 6 October, with the stage code 0x41d for the North group and 0x41e for the South one; stage 1 is the promotion
/// play-off (two-legged semi-finals of four clubs from 5 October and a two-legged final from 12 October); stage 2 the
/// relegation play-off (two two-legged ties from 5 October); stage 3 the play-off against the Veikkausliiga (one
/// two-legged tie from 19 October).
///
/// `FinFirst::create_schedule(stage, &rounds, &extra, &league)`: stage below 1 (a signed byte: −1 or 0): `*league` = 1
/// (when given), 27 rounds, extra 0x41d (stage −1) or 0x41e (any other, i.e. 0), the table (`exe::crt_malloc` of
/// 0x6db; out of memory: the box of fin_first.cpp (0x9c818c) line 0xb5 and 0) filled from `YKKONEN_ROUNDS`
/// (`eng_first_set_league_rounds`). Stage 1: `*league` = 0, 2 rounds, extra 0x458, malloc 0xd0 (box line 0x11d), the
/// rounds `YKKONEN_PLAY_OFF_SEMI` and `YKKONEN_PLAY_OFF_FINAL`. Stage 2: `*league` = 0, 1 round, extra 0x452, malloc
/// 0x68 (box 0x158), `YKKONEN_RELEGATION_PLAY_OFF`. Stage 3: `*league` = 0, 1 round, extra 0, malloc 0x68 (box 0x180),
/// `YKKONEN_PREMIER_PLAY_OFF`. The cup rounds by `write_play_off_round` (the dates with the year sign-extended).
/// Any other stage: 0.
/// Original: `FinFirst::create_schedule` (0x5931c0, fin_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fin_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let s = stage as u8 as i8;
    if s < 1 {
        if !league.is_null() {
            *league = 1;
        }
        *rounds = 0x1b;
        *extra = if s as u8 == 0xff { 0x41d } else { 0x41e }; // mwe13: the North and South group codes
        let t = exe::crt_malloc(0x6db);
        if t == 0 {
            show_error_at(0x9c818c, 0xb5);
            return 0;
        }
        covered!("mwe_13 ykkonen group schedule");
        eng_first_set_league_rounds(t, (this.year() as u16) as u32, 0, &YKKONEN_ROUNDS);
        return t;
    }
    let (n, code, bytes, row, table): (i16, i16, u32, u32, &[&EngCcCupCupRound]) = match s {
        1 => (2, 0x458, 0xd0, 0x11d, &[&YKKONEN_PLAY_OFF_SEMI, &YKKONEN_PLAY_OFF_FINAL]),
        2 => (1, 0x452, 0x68, 0x158, &[&YKKONEN_RELEGATION_PLAY_OFF]),
        3 => (1, 0, 0x68, 0x180, &[&YKKONEN_PREMIER_PLAY_OFF]),
        _ => return 0,
    };
    if !league.is_null() {
        *league = 0;
    }
    *rounds = n;
    *extra = code;
    let t = exe::crt_malloc(bytes);
    if t == 0 {
        show_error_at(0x9c818c, row);
        return 0;
    }
    covered!("mwe_13 ykkonen play-off rounds");
    for (i, r) in table.iter().enumerate() {
        write_play_off_round(this, t, i as u32, r);
    }
    t
}

/// Comparer for `fin_first_create_schedule`: side by side as `compare_league_round_table`, but the league bytes are
/// compared at both group stages (−1 and 0) and the cup round bytes at stages 1 to 3.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_FIN_FIRST_CREATE_SCHEDULE);
    let (mut r2, mut e2, mut l2) = (0i16, 0i16, 0i32);
    let pl2 = if league.is_null() { core::ptr::null_mut() } else { &mut l2 as *mut i32 };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], || o(this, stage, rounds, extra, league), || fin_first_create_schedule(this, stage, &mut r2, &mut e2, pl2));
    let outs = (a == 0 && b == 0) || (*rounds == r2 && *extra == e2 && (league.is_null() || *league == l2));
    let table = if a != 0 && b != 0 {
        if (stage as u8 as i8) < 1 {
            written_league_round_bytes(a, a, *rounds as usize) == written_league_round_bytes(b, a, *rounds as usize)
        } else {
            eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, *rounds)
        }
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("fin_first_create_schedule(stage {}): outs {} table {}", stage as u8 as i8, outs, table));
    a
}

/// The body of the three constructors (thiscall(this, year, record), ret 8; SEH frame only for the operator new of
/// the statistics).
///
/// League::League (`exe::new_league`), the record (`league::COMPETITION`), the vtable, the year (`.set_year()`,
/// word) and the discipline rule (`.set_discipline_rule()`); the saved state (`exe::league_load_from_temp_file`,
/// push 1 -> thiscall, ret 4) ends it. Otherwise the new league: stage index 0xff, current stage −1, `stages`
/// extra stages (`.set_stage_count()`) and their vector (`exe::crt_malloc` of 4 × stages, not checked); the rules
/// and the table (direct calls, thiscall, ret 0), `exe::league_create_fixtures`, `exe::league_sort_table`(0) and the
/// Comp_Stats (operator new of 0x5ce, `exe::new_comp_stats`) into `+8`; each step that fails shows the box of its
/// line and returns. Last, the predicted positions (`exe::league_set_predicted_positions`) or the two calls of
/// `finish`. Returns this.
pub(crate) unsafe fn construct_league_with_stages(this: League, year: u32, record: usize, p: &LeagueWithStages) -> usize {
    let d = &p.division;
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(d.rules);
    let table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(d.table);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), d.vtabela);
    this.set_year((year as u16) as i16);
    this.set_discipline_rule(d.discipline);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("mwe_2 new league with stages");
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage(0xffff_ffff);
    this.set_stage_count(p.stages as usize);
    let v = exe::crt_malloc(p.stages.wrapping_mul(4));
    this.set_stages(v);
    if rules(this.addr()) == 0 {
        show_error_at(d.file, d.rows[0]);
        return this.addr();
    }
    if table(this.addr()) == 0 {
        show_error_at(d.file, d.rows[1]);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(d.file, d.rows[2]);
        return this.addr();
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(d.file, d.rows[3]);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(d.file, d.rows[4]);
        return this.addr();
    }
    match p.finish {
        None => exe::league_set_predicted_positions(this),
        Some((a, b)) => {
            let a: unsafe extern "thiscall" fn(usize) = core::mem::transmute(a);
            let b: unsafe extern "thiscall" fn(usize) = core::mem::transmute(b);
            a(this.addr());
            b(this.addr());
        }
    }
    this.addr()
}

/// The comparer of the three constructors: only the original runs (it allocates the league, the stage vector and the
/// statistics); checks the return value, the vtable, the year, the record, the discipline and, for a new league, the
/// stage count and its vector.
pub(crate) unsafe fn compare_league_with_stages_ctor(name: &str, this: League, year: u32, record: usize, p: &LeagueWithStages, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let d = &p.division;
    let mut ok = r == this.addr() && read_usize(this.addr()) == d.vtabela && built_year_ok(this.year() as u16, year as u16)
        && this.competition().addr() == record && this.discipline_rule() == d.discipline;
    if this.comp_stats() != 0 && !loaded {
        ok = ok && this.stage_count() == p.stages as usize && this.stages() != 0;
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {} arg {}, record {:#x} arg {:#x}, discipline {}, stage index {}]: returned {:#x}, vtable {:#x}, +0x2c = {}, +0xc = {:#x}, +8 = {:#x}", name, this.addr(), this.year(), year as u16, this.competition().addr(), record, this.discipline_rule(), this.stage_index() as i32, r, read_usize(this.addr()), this.stage_count(), this.stages(), this.comp_stats()));
    r
}

/// The rule writes of the Finnish First Division (Ykkönen, the North group of 10 in the league stage), in the
/// original's order.
///
/// Three legs, 3 points for a win and 1 for a draw, league matches, club sides; tie-breaks goal difference, goals for
/// and code 3; 2 promoted, no promotion play-off, 1 to the relegation play-off and 2 relegated (no division below:
/// −1); 3 substitutions, the Premier Division above, the squad flags 2, `league::LEAGUE_FLAGS` = 8 (promotion status
/// 6) and 7 substitutes named. It does not touch the match rule flags nor the round draw rules.
pub(crate) unsafe fn finnish_first_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(league::LEGS, 2, 3), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::CLUB_SIDES, 1, 1)];
    v.extend_from_slice(&[(league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3)]);
    v.push((league::PROMOTED_COUNT, 1, 2)); // mwe5: the Ykkonen promotes 2
    v.extend_from_slice(&[(league::PROMOTION_PLAYOFF_COUNT, 1, 0), (league::RELEGATION_PLAYOFF_COUNT, 1, 1), (league::RELEGATED_COUNT, 1, 2)]);
    v.extend_from_slice(&[(league::SUBSTITUTIONS_ALLOWED, 1, 3), (league::UPPER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION) as u32), (league::SQUAD_FLAGS, 1, 2)]);
    v.extend_from_slice(&[(league::LOWER_DIVISION_ID, 4, 0xffff_ffff), (league::LEAGUE_FLAGS, 2, 8), (league::SUBSTITUTES_NAMED, 1, 7)]);
    v
}

/// Allocates a league table of `bytes` bytes into `league::TABLE`; out of memory, the box of `file` at `row` and
/// false.
pub(crate) unsafe fn allocate_first_division_table(this: League, bytes: u32, file: usize, row: u32) -> bool {
    let t = exe::crt_malloc(bytes);
    this.set_table(t);
    if t == 0 {
        show_error_at(file, row);
        return false;
    }
    true
}

/// True if the club is in the Finnish First Division and its reserve division (`club::RESERVE_DIVISION`, here the
/// regional group) is the North group (`KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH`); a club without either is out.
pub(crate) unsafe fn club_in_finnish_north_group(c: usize) -> bool {
    let c = Club(c);
    let comp = c.division().addr();
    let group = c.reserve_division().addr();
    comp != 0 && group != 0 && read_usize(comp) == read_usize(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION) && read_usize(group) == read_usize(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH)
}

/// The comparer of the three tables: only the original runs (it allocates the table); checked against a plan made
/// beforehand.
///
/// The plan: the accepted clubs in database order, up to `n`; afterwards the count `.club_count()` = `n`, the return
/// value 1 if the plan filled (otherwise 0) and the rows with the planned clubs, in order.
pub(crate) unsafe fn compare_first_division_table(name: &str, this: League, n: i16, belongs: impl Fn(usize) -> bool, original: impl FnOnce() -> u32) -> u32 {
    let mut plan: Vec<usize> = Vec::new();
    let mut c = read_usize(G_CLUB_TABLE);
    for _ in 0..(read_usize(G_CLUB_COUNT) as i32).max(0) {
        if (plan.len() as i16) < n && belongs(c) {
            plan.push(c);
        }
        c += club::SIZE;
    }
    let r = original();
    let t = this.table();
    let mut found: Vec<usize> = Vec::new();
    let mut same = r == (plan.len() as i16 == n) as u32 && this.club_count() == n && t != 0;
    if same {
        found = (0..plan.len()).map(|k| read_usize(t + k * league_table_row::SIZE)).collect();
        same = found == plan;
    }
    SCOREBOARD.record(same, || format!("{}({:#x}) original={} n={} plan={:x?} table={:x?}", name, this.addr(), r, this.club_count(), plan, found));
    r
}

/// The Ykkönen progress code for one value at one stage: at stage 3 (the Premier Division play-off, for a Veikkausliiga
/// club) 1 → 11 and 2 → 12; at stage 2 (the play-offs, for an Ykkönen club) 1 → 15 and 3 → 17; otherwise the value.
pub(crate) fn finnish_progress_code(stage: i8, v: u8) -> u8 {
    match (stage, v) {
        (3, 1) => 0xb,
        (3, 2) => 0xc,
        (2, 1) => 0xf, // mwe11: the play-off winner's code
        (2, 3) => 0x11,
        _ => v,
    }
}

/// Writes cup round `i` of table `t` (the draw and match dates and the round fields, `eng_cc_cup_write_cup_round`) with
/// the league's year sign-extended (the original's movsx of `.year()`).
pub(crate) unsafe fn write_play_off_round(this: League, t: usize, i: u32, r: &EngCcCupCupRound) {
    eng_cc_cup_write_cup_round(t, i, r, this.year() as i32 as u32);
}

/// The Finnish First Division (Ykkönen): discipline rule 10 (the Finnish league one), four stages after the North
/// group (the South group and the play-offs), fin_first.cpp (0x9c818c) lines 0x4a, 0x51, 0x58, 0x61, 0x68; it ends
/// with FinFirst::create_south_group_stage (0x594cd0) and FinFirst::set_predicted_positions (0x594ff0).
pub(crate) const FINNISH_FIRST_DIVISION: LeagueWithStages = LeagueWithStages {
    division: LeagueDivision { vtabela: 0x96a400, discipline: discipline_rule::FINLAND_LEAGUE, rules: 0x593b80, table: 0x593a70, file: 0x9c818c, rows: [0x4a, 0x51, 0x58, 0x61, 0x68], low: false },
    stages: 4,
    finish: Some((0x594cd0, 0x594ff0)), // mwe2: the Finnish South group and predicted positions
};

/// The Ykkonen groups: the 27 rounds (three legs of 10 clubs), from 29 April to 6 October, on Sundays (weekday 6),
/// with midweek rounds on Wednesdays, Thursdays or a Monday (weekdays 2, 3 and 0, code 2) and two Saturdays; no TV
/// slots.
pub(crate) const YKKONEN_ROUNDS: [EngFirstScheduleRound; 27] = [
    (29, 3, 0, 6, 1, &[(-1, -1, -1)]), // 0: 29/abr
    (6, 4, 0, 6, 1, &[(-1, -1, -1)]), // 1: 6/mai
    (12, 4, 0, 5, 1, &[(-1, -1, -1)]), // 2: 12/mai
    (20, 4, 0, 6, 1, &[(-1, -1, -1)]), // 3: 20/mai
    (24, 4, 0, 3, 2, &[(-1, -1, -1)]), // 4: 24/mai
    (27, 4, 0, 6, 1, &[(-1, -1, -1)]), // 5: 27/mai
    (3, 5, 0, 6, 1, &[(-1, -1, -1)]), // 6: 3/jun
    (6, 5, 0, 2, 2, &[(-1, -1, -1)]), // 7: 6/jun
    (10, 5, 0, 6, 1, &[(-1, -1, -1)]), // 8: 10/jun
    (13, 5, 0, 2, 2, &[(-1, -1, -1)]), // 9: 13/jun
    (17, 5, 0, 6, 1, &[(-1, -1, -1)]), // 10: 17/jun (mwe13: the Ykkonen June round)
    (8, 6, 0, 6, 1, &[(-1, -1, -1)]), // 11: 8/jul
    (11, 6, 0, 2, 2, &[(-1, -1, -1)]), // 12: 11/jul
    (15, 6, 0, 6, 1, &[(-1, -1, -1)]), // 13: 15/jul
    (22, 6, 0, 6, 1, &[(-1, -1, -1)]), // 14: 22/jul
    (29, 6, 0, 6, 1, &[(-1, -1, -1)]), // 15: 29/jul
    (2, 7, 0, 3, 2, &[(-1, -1, -1)]), // 16: 2/ago
    (6, 7, 0, 0, 2, &[(-1, -1, -1)]), // 17: 6/ago
    (12, 7, 0, 6, 1, &[(-1, -1, -1)]), // 18: 12/ago
    (19, 7, 0, 6, 1, &[(-1, -1, -1)]), // 19: 19/ago
    (26, 7, 0, 6, 1, &[(-1, -1, -1)]), // 20: 26/ago
    (2, 8, 0, 6, 1, &[(-1, -1, -1)]), // 21: 2/set
    (9, 8, 0, 6, 1, &[(-1, -1, -1)]), // 22: 9/set
    (16, 8, 0, 6, 1, &[(-1, -1, -1)]), // 23: 16/set
    (23, 8, 0, 6, 1, &[(-1, -1, -1)]), // 24: 23/set
    (29, 8, 0, 5, 1, &[(-1, -1, -1)]), // 25: 29/set
    (6, 9, 0, 6, 1, &[(-1, -1, -1)]), // 26: 6/out
];

/// The Ykkonen play-off stage (stage 1), round 0: draw on 30 September, two ties (four clubs, two legs, 3 days apart)
/// from 5 October, code 0x82, tie rules 0x200, category 5.
pub(crate) const YKKONEN_PLAY_OFF_SEMI: EngCcCupCupRound = cql10r((0x1e, 9, 0, 0), (5, 0xa, 0, 6, 1, 0), 0x82, (0, 0x200, 3), 5, (4, 2, 4, 0), (0, 2, 3), (0, 0, 0));

/// The Ykkonen play-off stage (stage 1), round 1: draw on 9 October (weekday 3), one tie (two legs, 3 days apart) from
/// 12 October, code 0x96, no tie rules, category 5.
pub(crate) const YKKONEN_PLAY_OFF_FINAL: EngCcCupCupRound = cql10r((9, 0xa, 0, 3), (0xc, 0xa, 0, 6, 1, 0), 0x96, (0, 0, 3), 5, (2, 1, 0, 0), (0, 2, 3), (0, 0, 0));

/// The Ykkonen relegation play-off round (stage 2): draw on 30 September, two ties (four clubs, two legs, 7 days
/// apart) from 5 October, code 0, tie rules 0x200, category 5.
pub(crate) const YKKONEN_RELEGATION_PLAY_OFF: EngCcCupCupRound = cql10r((0x1e, 9, 0, 0), (5, 0xa, 0, 6, 1, 0), 0, (0, 0x200, 3), 5, (4, 2, 4, 0), (0, 2, 7), (0, 0, 0));

/// The play-off against the Veikkausliiga (stage 3): draw on 16 October (weekday 3), one tie (two clubs, two legs, 4 days
/// apart) from 19 October, code 0xa0, tie rules 0x200, category 5.
pub(crate) const YKKONEN_PREMIER_PLAY_OFF: EngCcCupCupRound = cql10r((0x10, 0xa, 0, 3), (0x13, 0xa, 0, 6, 1, 0), 0xa0, (0, 0x200, 3), 5, (2, 1, 2, 0), (0, 2, 4), (0, 0, 0));

/// Reads the Finnish First Division's own data from the saved game: the four stored Second Division club ids (four
/// 4-byte items, `exe::crt_fread`, unchecked). Returns 1.
/// Original: `FinFirst::load_extra_data` (0x594fb0, fin_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fin_first_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_7 finnish first division data loaded");
    exe::crt_fread(this + FIN_FIRST_STORED_CLUBS, 4, 4, file);
    1
}

/// Writes the Finnish First Division's own data to the saved game: the four stored Second Division club ids
/// (`exe::crt_fwrite`, unchecked). Returns the write's count.
/// Original: `FinFirst::save_extra_data` (0x594fd0, fin_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fin_first_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_7 finnish first division data saved");
    exe::crt_fwrite(this + FIN_FIRST_STORED_CLUBS, 4, 4, file)
}

pub(crate) unsafe extern "thiscall" fn compare_fin_first_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_FIN_FIRST_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("fin_first_load_extra_data", this, file, &[(FIN_FIRST_STORED_CLUBS, 0x10)], || o(this, file), || fin_first_load_extra_data(this, file))
}

/// Comparer for `fin_first_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_FIN_FIRST_SAVE_EXTRA_DATA)(this, file)
}

/// The Finnish First Division's four stored Second Division club ids (4 bytes each), picked for promotion by
/// FinFirst::create_play_off_stages.
pub(crate) const FIN_FIRST_STORED_CLUBS: usize = 0xee;

/// Destroys the Finnish First Division (`drop_group_cup` without an entrant list).
/// Original: `FinFirst::~FinFirst` (0x593100, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fin_first(this: usize) {
    drop_group_cup(this, 0x96a400, false);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fin_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FIN_FIRST)(this)
}

/// The scalar deleting destructor of the Finnish First Division: `FinFirst::~FinFirst` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `FinFirst::scalar_deleting_destructor` (0x5930e0, fin_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fin_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x593100)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fin_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FIN_FIRST)(this, flags)
}

/// Updates the staff records by a club's outcome in the Finnish First Division (`fin_first_status_plan`): the record on
/// the Staff_Records object (`G_STAFF_RECORDS`) first, with this competition unless named, then the row status.
/// Returns the plan's value.
/// Original: `FinFirst::update_staff_records_for_status` (0x594810, fin_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn fin_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> i32 {
    let l = League(this);
    let p = fin_first_status_plan(l, club, status as u8, stage as u8);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match p.record {
        FinFirstRecord::None => {}
        FinFirstRecord::Qualified => {
            covered!("cx09_14 finnish play-off place");
            exe::staff_records_add_qualified_for_round_record(records, club, comp, 0x458, 0x82, 0x28);
        }
        FinFirstRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
        FinFirstRecord::Relegation(from) => exe::staff_records_add_relegation_record(records, club, from),
        FinFirstRecord::Promotion => {
            covered!("cx09_14 finnish promotion to the veikkausliiga");
            exe::staff_records_add_promotion_record(records, club, comp, 0x32);
        }
    }
    if let Some(s) = p.status {
        LeagueTableRow(p.row).set_status(s);
    }
    p.result
}

/// Gives the Finnish First Division clubs their predicted positions: a list of 10 (malloc of 0x28; without statistics
/// `league::COMP_STATS` the fin_first.cpp box of line 0x593, without memory the box of line 0x59b), then
/// `two_group_predicted_positions` with each group's own club count and 2k + 1, stored through
/// Comp_Stats::set_club_final_position (`exe::comp_stats_set_club_final_position`); the list freed.
/// Original: `FinFirst::set_predicted_positions` (0x594ff0, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x593);
    }
    let list = exe::crt_malloc(0x28);
    if list == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x59b);
    }
    covered!("cx09_14 finnish predicted positions");
    two_group_predicted_positions(l, list, true, 2, |club, position| {
        exe::comp_stats_set_club_final_position(l.comp_stats(), club, position as u32);
    });
    exe::crt_free(list);
}

/// Records the Finnish First Division's season honours through its second stage (the promotion play-off, stage 1): that
/// stage's virtual `comp_vtable::RECORD_SEASON_HONOURS` (a tail jump in the original), whose value is returned.
/// Original: `FinFirst::record_season_honours` (0x595160, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_record_season_honours(this: usize) -> usize {
    covered!("cx09_14 finnish season honours");
    let stage = read_usize(League(this).stages() + 4);
    let honours: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::RECORD_SEASON_HONOURS));
    honours(stage)
}

/// Comparer for `fin_first_update_staff_records_for_status`: only the original (it adds the records); the copy's plan,
/// made before, must give the same return and the same row status.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> i32 {
    let p = fin_first_status_plan(League(this), club, status as u8, stage as u8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> i32>(IDX_FIN_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    let row_ok = p.status.map_or(true, |s| LeagueTableRow(p.row).status() == s);
    SCOREBOARD.record(r == p.result && row_ok, || format!("fin_first_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} {:?} row {:#x} status {:?}", this, club, status as u8, stage as u8, r, p.result, p.record, p.row, p.status));
    r
}

/// Comparer for `fin_first_set_predicted_positions`: only the original (it writes the statistics); afterwards each club's
/// `comp_stats_club::FINAL_POSITION` must be the copy's (its sort on a local list).
pub(crate) unsafe extern "thiscall" fn compare_fin_first_set_predicted_positions(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_SET_PREDICTED_POSITIONS)(this);
    let l = League(this);
    if l.comp_stats() == 0 {
        return;
    }
    let most = l.club_count().max(League(read_usize(l.stages())).club_count()).max(0) as usize;
    let mut list = vec![0usize; most];
    let mut plan = Vec::new();
    two_group_predicted_positions(l, list.as_mut_ptr() as usize, true, 2, |c, p| plan.push((c, p)));
    let wrong: Vec<(usize, u8, u8)> = plan.iter().filter_map(|&(c, p)| {
        let e = exe::comp_stats_find_club_entry(l.comp_stats(), c);
        let got = if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 };
        (got != p).then_some((c, p, got))
    }).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("fin_first_set_predicted_positions({:#x}): (club, copy, original) {:x?}", this, wrong));
}

/// Comparer for `fin_first_record_season_honours`: only the original (it writes the history).
pub(crate) unsafe extern "thiscall" fn compare_fin_first_record_season_honours(this: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_FIN_FIRST_RECORD_SEASON_HONOURS)(this)
}

/// Builds the Finnish First Division south group (`create_second_group_stage`): the clubs whose reserve division is
/// the South group ([`KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH`]), three legs, with the fin_first.cpp boxes of lines
/// 0x52f, 0x540, 0x54d and 0x558.
/// Original: `FinFirst::create_south_group_stage` (0x594cd0, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_south_group_stage(this: usize) {
    if create_second_group_stage(League(this), KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH, 3, FIN_FIRST_SOURCE, [0x52f, 0x540, 0x54d, 0x558]) {
        covered!("cx09_20 finnish south group");
    }
}

/// Builds the Finnish play-off against the Veikkausliiga (stage 3): a pair (malloc of 8; none: the fin_first.cpp box of
/// line 0x3bb) with the First Division's play-off winner and the Veikkausliiga's play-off club
/// (`fin_first_premier_playoff_pair`); the round table through virtual `comp_vtable::CREATE_SCHEDULE` (3, &rounds,
/// &extra, 0) and a Cup_Stage (`exe::crt_operator_new`(0xb2); 0x522e00: this league, 2 clubs, the pair, the rounds,
/// the competition, the table, the year, stage 3, 1, the extra, 0x14, 0, 0, 0, no seeds) into stage slot 3. Without a
/// stage: the box of line 0x3e0 (the table and the pair are not freed). With one: the table and the pair freed and
/// `league::CURRENT_STAGE` = 3 (no Cup::set_up_round here, unlike the other play-offs).
/// Original: `FinFirst::create_premier_play_off_stage` (0x594610, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_premier_play_off_stage(this: usize) {
    let l = League(this);
    let pair = exe::crt_malloc(8);
    if pair == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x3bb);
    }
    fin_first_premier_playoff_pair(l, pair);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 3, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: BelThirdCupStageCtor = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 2, pair, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 3, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 3, stage);
    if stage == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x3e0);
    }
    covered!("cx09_20 finnish play-off against the veikkausliiga");
    exe::crt_free(table);
    exe::crt_free(pair);
    l.set_current_stage(3);
}

/// Comparer for `fin_first_create_south_group_stage`: only the original (it builds the stage); afterwards stage 0 must
/// exist and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_south_group_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_CREATE_SOUTH_GROUP_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages());
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 0, || format!("fin_first_create_south_group_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Comparer for `fin_first_create_premier_play_off_stage`: the copy's pair is worked out before; only the original runs
/// (it builds the stage); afterwards stage 3 must exist, be the current one and hold the copy's pair (its team table's
/// first two clubs, in either order).
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_premier_play_off_stage(this: usize) {
    let l = League(this);
    let mut pair = [0usize; 2];
    fin_first_premier_playoff_pair(l, pair.as_mut_ptr() as usize);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_CREATE_PREMIER_PLAY_OFF_STAGE)(this);
    let s = read_usize(l.stages() + 4 * 3);
    let got = if s != 0 { [read_usize(Cup(s).team_table()), read_usize(Cup(s).team_table() + 6)] } else { [0, 0] };
    let (mut a, mut b) = (got, pair);
    a.sort();
    b.sort();
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 3 && a == b, || format!("fin_first_create_premier_play_off_stage({:#x}): stage {:#x}, current {}, teams {:x?} copy {:x?}", this, s, l.current_stage() as i32, got, pair));
}

/// Rule: the Finnish First Division (Ykkönen) play-offs. Four Kakkonen clubs go up: two from the north and two from
/// the south (by latitude), among the strongest by reputation shuffled, completed by any. The promotion play-off pairs
/// the top two of the north group with the top two of the south group, crossed (first against second); the relegation
/// play-off pairs the eighth of each group with a remaining Kakkonen club from the north and one from the south.
///
/// `FinFirst::create_play_off_stages()`: `kakkonen_clubs`; fewer than 6 (or no index to look at): the fin_first.cpp box
/// of line 0x312. `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 6) (cdecl); `pick_promoted_kakkonen_clubs`. The
/// list of four (`exe::crt_malloc`(0x10); none: the box of line 0x33f): this league's (the north group) table rows 0
/// and 1 and stage 0's (the south group) rows 1 and 0, as [this 0, south 1, this 1, south 0]; stage 1
/// (`league_knockout_stage`(1, 4 clubs, flag 0)) into slot 1 (without it the box of line 0x352; the list and the round
/// table not freed); the table freed. The list again: this row 7, the first Kakkonen club left in the north, stage 0's
/// row 7, the first left in the south; an empty slot of the two takes the first club left, in order; stage 2 into slot
/// 2 (the box of line 0x393); the table freed, Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)) on stages 1 and
/// 2, the list freed and `league::CURRENT_STAGE` = 2.
/// Original: `FinFirst::create_play_off_stages` (0x594080, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_play_off_stages(this: usize) {
    let l = League(this);
    let (mut list, n) = kakkonen_clubs();
    if n < 6 {
        return show_error_at(FIN_FIRST_SOURCE, 0x312);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(list.as_mut_ptr() as usize, n as u32, 6);
    pick_promoted_kakkonen_clubs(l, &mut list, n);
    let pair = exe::crt_malloc(0x10);
    if pair == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x33f);
    }
    let south = League(read_usize(l.stages()));
    for (k, club) in [table_club(l, 0), table_club(south, 1), table_club(l, 1), table_club(south, 0)].into_iter().enumerate() {
        write_usize(pair + 4 * k, club);
    }
    let (promotion, table) = league_knockout_stage(l, 1, 4, pair, 0);
    write_usize(l.stages() + 4, promotion);
    if promotion == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x352);
    }
    exe::crt_free(table);
    let mut clubs = [table_club(l, 7), 0, table_club(south, 7), 0];
    clubs[1] = take_club(&mut list, n, |c| finnish_club_is_north(c) == Some(true)).unwrap_or(0);
    clubs[3] = take_club(&mut list, n, |c| finnish_club_is_north(c) == Some(false)).unwrap_or(0);
    for slot in [1, 3] {
        if clubs[1] != 0 && clubs[3] != 0 {
            break;
        }
        if clubs[slot] == 0 {
            clubs[slot] = take_club(&mut list, n, |_| true).unwrap_or(0);
        }
    }
    for (k, &club) in clubs.iter().enumerate() {
        write_usize(pair + 4 * k, club);
    }
    let (relegation, table) = league_knockout_stage(l, 2, 4, pair, 0);
    write_usize(l.stages() + 8, relegation);
    if relegation == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x393);
    }
    covered!("sbH_2 finnish first division play-offs");
    exe::crt_free(table);
    exe::cup_set_up_round(read_usize(l.stages() + 4), 0);
    exe::cup_set_up_round(read_usize(l.stages() + 8), 0);
    exe::crt_free(pair);
    l.set_current_stage(2);
}

/// Comparer for `fin_first_create_play_off_stages`: only the original (the Kakkonen clubs are shuffled by the game's
/// random numbers, and it builds the stages); afterwards stages 1 and 2 must exist, 2 be the current one, stage 1 hold
/// the four group clubs, stage 2 the two eighths, and the four promoted ids be four different Kakkonen clubs.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_play_off_stages(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_CREATE_PLAY_OFF_STAGES)(this);
    let l = League(this);
    let south = League(read_usize(l.stages()));
    let (s1, s2) = (read_usize(l.stages() + 4), read_usize(l.stages() + 8));
    let teams = |s: usize| -> Vec<usize> { (0..4).map(|k| read_usize(Cup(s).team_table() + 6 * k + cup_team_entry::CLUB)).collect() };
    let (mut plan1, mut got1) = (vec![table_club(l, 0), table_club(south, 1), table_club(l, 1), table_club(south, 0)], if s1 != 0 { teams(s1) } else { Vec::new() });
    plan1.sort();
    got1.sort();
    let got2 = if s2 != 0 { teams(s2) } else { Vec::new() };
    let eighths = got2.contains(&table_club(l, 7)) && got2.contains(&table_club(south, 7));
    let (list, n) = kakkonen_clubs();
    let mut ids: Vec<u32> = (0..4).map(|k| read_u32(this + FIN_FIRST_PROMOTED_IDS + 4 * k)).collect();
    let kakkonen = ids.iter().all(|&id| list[..n].iter().any(|&c| read_u32(c) == id));
    ids.sort();
    ids.dedup();
    SCOREBOARD.record(s1 != 0 && s2 != 0 && l.current_stage() as i32 == 2 && got1 == plan1 && eighths && kakkonen && ids.len() == 4,
        || format!("fin_first_create_play_off_stages({:#x}): stages {:#x} {:#x}, current {}, stage 1 {:x?} copy {:x?}, stage 2 {:x?}, promoted {:x?}", this, s1, s2, l.current_stage() as i32, got1, plan1, got2, ids));
}

/// rule: the Finnish First Division news of a club's fate: a club through to the promotion play-offs ("{club} have
/// qualified for the promotion playoffs of the {league}." with the full news, else "{club} qualify for playoffs");
/// in the relegation play-off, "{club} avoid relegation" or "{club} relegated"; in the promotion play-off against the
/// Premier Division's club, "{club} avoid relegation" for that club and "{club} win promotion" for the First
/// Division's; with the full news, the play-offs go through the generic tie result and the base text
///
/// `FinFirst::build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28).
/// The headlines of `fin_first_headline` (`fate_headline`; the play-off headline with both links, the others only the
/// club's). Otherwise: stage 1, the base text with stage 1; stage 2 with `news`, the tie result
/// (`exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6, text)); stage 3 with `news`, the base text
/// with stage 3; anything else, nothing.
/// Original: `FinFirst::build_fate_news_text` (0x594a10, fin_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn fin_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let comp = read_usize(this + 4);
    if let Some((t, comp_words)) = fin_first_headline(outcome, stage, a7, news) {
        covered!("rx13_11 finnish first headline");
        return fate_headline(text, club_id, comp, competition::SHORT_NAME, t, comp_words, t == FIN_PLAYOFFS_TEXT || t == FIN_PLAYOFFS_SHORT_TEXT);
    }
    match stage as u8 as i8 {
        1 => fate_base_text(this, club_id, outcome, 1, a4, a5, a6, a8, news, text),
        2 if news != 0 => exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text),
        3 if news != 0 => fate_base_text(this, club_id, outcome, 3, a4, a5, a6, a8, news, text),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_fin_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_FIN_FIRST_BUILD_FATE_NEWS_TEXT);
    compare_fate_text("fin_first_build_fate_news_text", fin_first_headline(outcome, stage, a7, news).is_some(), club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| fin_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

/// The plan of the Finnish First Division status update (no side effects). The stage is a signed byte. Below stage 1
/// (the groups): status 6 is the play-off qualification, 0; any other −1. Stage 1 (the promotion play-off): status 1 is
/// the champions record and the club's group row (if any) status 5; 0. Stage 2 (the relegation play-off): status 2 is
/// the group row (if any) status 3 and relegation; 0. Stage 3 (the play-off against the Veikkausliiga): a club of the
/// Veikkausliiga (its `club::DIVISION` id is [`KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`]) found in that league's table
/// (scanned row by row; none: 0) stays up with status 1 (row 0xfe) or goes down (relegation from the Veikkausliiga
/// record, row 3), returning the Veikkausliiga id; any other club, in its group row (none: 0), goes up with status 1
/// (promotion weighing 0x32, row 0) or stays (row 0xfe), returning the First Division id
/// ([`KEY_CLUB_COMP_FINNISH_FIRST_DIVISION`]). Other stages, or another status where none is named: 0.
pub(crate) unsafe fn fin_first_status_plan(l: League, club: usize, status: u8, stage: u8) -> FinFirstStatusPlan {
    let plan = |record: FinFirstRecord, row: usize, status: Option<u8>, result: i32| FinFirstStatusPlan { record, row, status, result };
    let nothing = plan(FinFirstRecord::None, 0, None, 0);
    match stage as i8 {
        s if s < 1 => {
            if status == 6 {
                plan(FinFirstRecord::Qualified, 0, None, 0)
            } else {
                plan(FinFirstRecord::None, 0, None, -1)
            }
        }
        1 if status == 1 => {
            let row = fin_first_group_row(l, club);
            plan(FinFirstRecord::Champions, row, (row != 0).then_some(5), 0)
        }
        2 if status == 2 => {
            let row = fin_first_group_row(l, club);
            plan(FinFirstRecord::Relegation(l.competition().addr()), row, (row != 0).then_some(3), 0)
        }
        3 => {
            let premier_id = read_i32(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION);
            if read_i32(Club(club).division().addr()) == premier_id {
                let premier = League(comp_object_of_key(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION));
                let Some(k) = (0..premier.club_count() as i32).find(|&k| LeagueTableRow(premier.table() + k as usize * league_table_row::SIZE).club() as usize == club) else {
                    return nothing;
                };
                let row = premier.table() + k as usize * league_table_row::SIZE;
                if status == 1 {
                    plan(FinFirstRecord::None, row, Some(0xfe), premier_id)
                } else {
                    let record = read_usize(G_CLUB_COMP_TABLE) + premier_id as usize * 0x6b; // the Veikkausliiga competition record
                    plan(FinFirstRecord::Relegation(record), row, Some(3), premier_id)
                }
            } else {
                let row = fin_first_group_row(l, club);
                if row == 0 {
                    return nothing;
                }
                let id = read_i32(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION);
                if status == 1 {
                    plan(FinFirstRecord::Promotion, row, Some(0), id)
                } else {
                    plan(FinFirstRecord::None, row, Some(0xfe), id)
                }
            }
        }
        _ => nothing,
    }
}

/// The pair of the Finnish play-off against the Veikkausliiga, written into `pair` (two slots): the first entry of the
/// promotion play-off (stage 1, a cup stage) whose `cup_team_entry::STATUS` is 2, among its team count (+0x3e), and the
/// first Veikkausliiga ([`KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`]) table row with `league_table_row::STATUS` 2. A slot
/// with nobody found is left as it was (the original's fresh malloc, uninitialised: a defect).
pub(crate) unsafe fn fin_first_premier_playoff_pair(l: League, pair: usize) {
    let stage = read_usize(l.stages() + 4);
    let teams = Cup(stage).team_table();
    let count = read_i16(stage + cup::TEAM_COUNT) as i32; // the stage's team count
    if let Some(k) = (0..count).find(|&k| read_u8(teams + 6 * k as usize + cup_team_entry::STATUS) == 2) {
        write_usize(pair, read_usize(teams + 6 * k as usize + cup_team_entry::CLUB));
    }
    let premier = League(comp_by_global(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION));
    if let Some(k) = (0..premier.club_count() as i32).find(|&k| LeagueTableRow(premier.table() + k as usize * league_table_row::SIZE).status() == 2) {
        write_usize(pair + 4, LeagueTableRow(premier.table() + k as usize * league_table_row::SIZE).club() as usize);
    }
}

/// The side of the Finnish split a club lies on, by the latitude of its stadium's city (`club::STADIUM`,
/// `stadium::CITY`, `city::LATITUDE`): `Some(true)` north (above `FINNISH_NORTH_LATITUDE`), `Some(false)` south (at or
/// below it, or not a number: the x87 compare of the original), `None` without a stadium or a city.
pub(crate) unsafe fn finnish_club_is_north(club: usize) -> Option<bool> {
    let stadium = Club(club).stadium();
    if stadium.0 == 0 || stadium.city() == 0 {
        return None;
    }
    Some(City(stadium.city()).latitude() > read_f64(FINNISH_NORTH_LATITUDE))
}

/// The Kakkonen clubs, at most 50 in club table order (indexes below `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`): those with
/// a nation (`club::NATION`) and a division (`club::DIVISION`) whose id is that of one of the four Kakkonen groups
/// ([`KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_NORTH`], `_SOUTH`, `_WEST`, `_EAST`).
pub(crate) unsafe fn kakkonen_clubs() -> ([usize; 50], usize) {
    let groups = [KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_NORTH, KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_SOUTH,
                  KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_WEST, KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_EAST];
    let (mut list, mut n) = ([0usize; 50], 0);
    for i in 0..read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT) {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if club.nation().addr() != 0 && division != 0 && groups.iter().any(|&g| read_u32(division) == read_u32(g)) {
            list[n] = club.addr();
            n += 1;
            if n == list.len() {
                break;
            }
        }
    }
    (list, n)
}

/// Takes from `list` (its first `n` slots) the first club that `pick` accepts: the slot is emptied and the club
/// returned.
pub(crate) fn take_club(list: &mut [usize; 50], n: usize, pick: impl Fn(usize) -> bool) -> Option<usize> {
    let k = (0..n).find(|&k| list[k] != 0 && pick(list[k]))?;
    Some(core::mem::replace(&mut list[k], 0))
}

/// Picks the four Kakkonen clubs going up (their ids into `FIN_FIRST_PROMOTED_IDS`, in this order): up to two from the
/// north, then from the south up to two in all, then any up to four; each club taken leaves `list`.
pub(crate) unsafe fn pick_promoted_kakkonen_clubs(l: League, list: &mut [usize; 50], n: usize) {
    let mut done = 0;
    for (side, upto) in [(Some(true), 2), (Some(false), 2), (None, 4)] {
        while done < upto {
            let Some(club) = take_club(list, n, |c| side.is_none() || finnish_club_is_north(c) == side) else { break };
            write_u32(l.addr() + FIN_FIRST_PROMOTED_IDS + 4 * done, read_u32(club));
            done += 1;
        }
    }
}

/// The headline a Finnish First Division fate gets, with whether it carries the competition's words and link, or None:
/// a club through (6) in the first stage (signed byte below 1): the play-off headline (the long one with the
/// competition's words with `news`, else the short one; both links); without `news`, in the relegation play-off (2)
/// outcome 1 "avoid relegation" and outcomes 2 and 0xff "relegated", and in the promotion play-off (3) outcome 1 "avoid
/// relegation" for the Premier Division's own club (`a7`, the club's division [inference], equal to
/// `KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`) and "win promotion" for the First Division's (only the club's words and
/// link).
pub(crate) unsafe fn fin_first_headline(outcome: u32, stage: u32, a7: u32, news: u32) -> Option<(usize, bool)> {
    let (o, s) = (outcome as u8, stage as u8 as i8);
    if o == 6 && s < 1 {
        return Some(if news != 0 { (FIN_PLAYOFFS_TEXT, true) } else { (FIN_PLAYOFFS_SHORT_TEXT, false) });
    }
    if news != 0 {
        return None;
    }
    match (s, o) {
        (2, 1) => Some((FIN_AVOID_RELEGATION_TEXT, false)),
        (2, 2) | (2, 0xff) => Some((FIN_RELEGATED_TEXT, false)),
        (3, 1) if a7 == read_u32(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION) => Some((FIN_AVOID_RELEGATION_TEXT, false)), // rx13_11: the Premier club stays up
        (3, 1) => Some((FIN_PROMOTION_TEXT, false)),
        _ => None,
    }
}

/// The club's table row in the North group (this league) or else the South group (stage 0), by League::find_club_row
/// (`exe::league_find_club_row`(league, club, 0)); 0 when in neither.
pub(crate) unsafe fn fin_first_group_row(l: League, club: usize) -> usize {
    let row = exe::league_find_club_row(l, club, 0);
    if row != 0 {
        row
    } else {
        exe::league_find_club_row(read_usize(l.stages()), club, 0)
    }
}

/// The fin_first.cpp source path, for the error boxes.
pub(crate) const FIN_FIRST_SOURCE: usize = 0x9c818c;

/// What `fin_first_update_staff_records_for_status` does for an outcome: the record first, then the row status (if
/// any), and the value returned.
pub(crate) struct FinFirstStatusPlan {
    pub(crate) record: FinFirstRecord,
    pub(crate) row: usize,
    pub(crate) status: Option<u8>,
    pub(crate) result: i32,
}

/// The latitude splitting the Finnish clubs into north and south (the double 61.08 at 0x96a4b8).
pub(crate) const FINNISH_NORTH_LATITUDE: usize = 0x96a4b8;

/// The ids of the four Kakkonen clubs promoted to the Ykkönen (four dwords at League +0xee of the Ykkönen; read by
/// FinPrm::refresh_first_division_clubs on the turnover).
pub(crate) const FIN_FIRST_PROMOTED_IDS: usize = 0xee;

/// "{club} have qualified for the promotion playoffs of the {league}." and "{club} qualify for playoffs" (the first
/// stage); "{club} avoid relegation", "{club} relegated" and "{club} win promotion" (the play-offs).
pub(crate) const FIN_PLAYOFFS_TEXT: usize = 0x9c81f0;

pub(crate) const FIN_PLAYOFFS_SHORT_TEXT: usize = 0x9c81c8;

pub(crate) const FIN_AVOID_RELEGATION_TEXT: usize = 0x987594;

pub(crate) const FIN_RELEGATED_TEXT: usize = 0x987564;

pub(crate) const FIN_PROMOTION_TEXT: usize = 0x989c18;

/// The staff record an outcome of the Finnish First Division adds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum FinFirstRecord {
    None,
    /// Qualified for the play-offs (0x458, 0x82, 0x28).
    Qualified,
    Champions,
    /// Relegation from the given competition record.
    Relegation(usize),
    Promotion,
}
