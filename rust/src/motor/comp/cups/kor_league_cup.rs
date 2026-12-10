use super::*;

/// Rule: the Korean League Cup at career creation: the year and the database competition, 5 substitutes on the bench
/// and 3 substitutions, discipline rule 42, importance 12; with nothing saved, flags 8, two stages (group B and the
/// knockout), the ten clubs, the statistics, the predicted positions, the rules, group A's table (the cup is itself the
/// league of group A), its fixtures and order, and group B's stage.
///
/// The ItaCCup/IreLgeCup body (`construct_irish_league_cup`), checked instruction by instruction: over League::League
/// (`exe::new_league`, thiscall, ret 0) the record, the vtable 0x96ce84, the year, the bench, the discipline rule and
/// importance 0xc; the saved state (`exe::league_load_from_temp_file`(this, 1); nonzero: returns this). Otherwise
/// `league::LEAGUE_FLAGS` = 8 (0x28 in the Irish and Italian cups), the main stage, current stage −1, two stages and
/// their array (`exe::crt_malloc` of 8, unchecked); KorLeagueCup::select_teams (0x66cf20, unchecked); the statistics
/// (`ita_cups_create_comp_stats`; the box at line 0x53); KorLeagueCup::set_predicted_positions (0x66d3a0, unchecked);
/// KorLeagueCup::set_up_rules (0x66c870; 0: line 0x5d); KorLeagueCup::create_group_a_table (0x66c770; 0: line 0x64);
/// the fixtures (`exe::league_create_fixtures`; 0: line 0x6a); the order (`exe::league_sort_table`(this, 0); 0: line
/// 0x71); KorLeagueCup::create_group_b_stage(0) (0x66cb60: push 0; mov ecx, this -> thiscall, ret 4). Every routine
/// called is thiscall, ret 0 unless said. Each box returns this. Returns this.
/// Original: `KorLeagueCup::KorLeagueCup` (0x66bf00, kor_league_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_kor_league_cup(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), 0x96ce84);
    this.set_year(year as u16 as i16);
    this.set_substitutions_allowed(3);
    this.set_substitutes_named(5);
    this.set_discipline_rule(discipline_rule::KOREA);
    this.set_importance(0xc);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("mwf_22 korean league cup new");
    this.set_league_flags(8); // mwf22: the Korean League Cup flags
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    this.set_stage_count(2);
    this.set_stages(exe::crt_malloc(8));
    let call = |f: usize| {
        let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(f);
        f(this.addr())
    };
    call(0x66cf20);
    if !ita_cups_create_comp_stats(this) {
        show_error_at(KOR_LEAGUE_CUP_FILE, 0x53);
        return this.addr();
    }
    call(0x66d3a0);
    if call(0x66c870) == 0 {
        show_error_at(KOR_LEAGUE_CUP_FILE, 0x5d);
        return this.addr();
    }
    if call(0x66c770) == 0 {
        show_error_at(KOR_LEAGUE_CUP_FILE, 0x64);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(KOR_LEAGUE_CUP_FILE, 0x6a);
        return this.addr();
    }
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(KOR_LEAGUE_CUP_FILE, 0x71);
        return this.addr();
    }
    exe::korleaguecup_create_group_b_stage(this, 0);
    this.addr()
}

/// Comparer for `construct_kor_league_cup`: only the original runs (it allocates, draws and reads the save file); the
/// plan is checked (`ita_cups_check_constructor_plan`: this, the vtable, the record, the year and, on a new cup, the
/// fixed fields and the statistics).
pub(crate) unsafe extern "thiscall" fn compare_construct_kor_league_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_KOR_LEAGUE_CUP)(this, year, record);
    let error = ita_cups_check_constructor_plan(this, r, year, record, 0x96ce84, &KOREAN_LEAGUE_CUP_FIELDS, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_kor_league_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// The ten Korean League Cup clubs: every K League club, sorted by last season's position.
///
/// `+0xf2` = 10 and the list at `+0xee` (`exe::crt_calloc`(4, 10): push 10; push 4 -> cdecl; out of memory, the box of
/// kor_league_cup.cpp line 0x2ab and 0). In club table order (the index compared as a word with `G_CLUB_COUNT`), every
/// club whose division has the id of [`KEY_CLUB_COMP_KOREAN_LEAGUE`] enters the list (not checked against the ten
/// places: an eleventh K League club writes past the list, a defect of the original [inference]). The list is sorted
/// (`exe::crt_qsort`(list, n, 4, 0x4b0780), the comparer of last season's position); with fewer than `+0xf2` clubs, the
/// box of line 0x2bf (and it goes on). Returns 1.
/// Original: `KorLeagueCup::select_teams` (0x66cf20, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_select_teams(this: usize) -> u32 {
    write_u32(this + kor_league_cup_fields::ENTRANT_CLUB_COUNT, 10);
    let list = exe::crt_calloc(4, 10);
    write_usize(this + kor_league_cup_fields::ENTRANT_CLUBS, list);
    if list == 0 {
        show_error_at(0x9eb15c, 0x2ab);
        return 0;
    }
    let mut n = 0u32;
    let mut k = 0i16;
    if read_i32(G_CLUB_COUNT) > 0 {
        loop {
            let c = Club(read_usize(G_CLUB_TABLE) + k as u16 as usize * club::SIZE);
            let d = c.division().addr();
            if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_KOREAN_LEAGUE) {
                n += 1;
                write_usize(read_usize(this + kor_league_cup_fields::ENTRANT_CLUBS) + (n as usize - 1) * 4, c.addr());
            }
            k = k.wrapping_add(1);
            if k as i32 >= read_i32(G_CLUB_COUNT) {
                break;
            }
        }
    }
    covered!("mwf_19 korean league cup clubs");
    exe::crt_qsort(read_usize(this + kor_league_cup_fields::ENTRANT_CLUBS), n, 4, 0x4b0780usize); // mwf19: by last season's position
    if (n as i32) < read_i32(this + kor_league_cup_fields::ENTRANT_CLUB_COUNT) {
        show_error_at(0x9eb15c, 0x2bf);
    }
    1
}

/// Comparer for `kor_league_cup_select_teams`: only the original runs (it allocates the list); the plan, made before,
/// is the K League clubs in club table order sorted by the same comparer, and the original's list must hold them.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_select_teams(this: usize) -> u32 {
    let mut plan: Vec<usize> = (0..read_i32(G_CLUB_COUNT).max(0) as usize)
        .map(|k| read_usize(G_CLUB_TABLE) + k * club::SIZE)
        .filter(|&c| { let d = read_usize(c + club::DIVISION); d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_KOREAN_LEAGUE) })
        .collect();
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_CUP_SELECT_TEAMS)(this);
    if r == 0 || plan.len() > 10 {
        return r; // simplification: out of memory, or more clubs than places (the original writes past the list)
    }
    exe::crt_qsort(plan.as_mut_ptr() as usize, plan.len() as u32, 4, 0x4b0780usize);
    let list = read_usize(this + kor_league_cup_fields::ENTRANT_CLUBS);
    let got: Vec<usize> = (0..plan.len()).map(|k| read_usize(list + k * 4)).collect();
    SCOREBOARD.record(got == plan && read_u32(this + kor_league_cup_fields::ENTRANT_CLUB_COUNT) == 10, || format!("kor_league_cup_select_teams({:#x}) plan {:x?} list {:x?}", this, plan, got));
    r
}

/// Korean League Cup group A: the cup itself is group A, with the five even-numbered seeds (list places 0, 2, 4, 6 and
/// 8), each taken out of the list.
///
/// `.club_count()` = 5; the table (`exe::crt_malloc` of 0x127 = 5 rows of 0x3b; out of memory, the box of line 0x17f
/// and 0) into `.table()`. For i = 0..4 (a signed byte compared with the word `.club_count()`): row i gets the club at
/// list place 2i (League::init_table_row `exe::league_init_table_row`, thiscall(this, i, club, 0, 0), ret 0x10; the
/// original pushes the dword of the local byte, with stack garbage above it, and the callee reads the byte) and that
/// place is zeroed. Then the group draw news (League::send_group_draw_news `exe::league_send_group_draw_news`). Returns
/// 1.
/// Original: `KorLeagueCup::create_group_a_table` (0x66c770, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_group_a_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(5);
    let t = exe::crt_malloc(0x127);
    this.set_table(t);
    if t == 0 {
        show_error_at(0x9eb15c, 0x17f);
        return 0;
    }
    covered!("mwf_19 korean league cup group a");
    let mut i: i8 = 0;
    while (i as i16) < this.club_count() {
        let slot = read_usize(this.addr() + kor_league_cup_fields::ENTRANT_CLUBS) + i as isize as usize * 8; // the even-numbered seeds
        exe::league_init_table_row(this, i as u8 as u32, read_usize(slot), 0, 0); // mwf19: row i
        write_usize(slot, 0);
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(this);
    1
}

/// Comparer for `kor_league_cup_create_group_a_table`: only the original runs (init_table_row allocates and the news
/// goes to the human managers); the plan is the clubs at list places 0, 2, 4, 6 and 8, which must be in the table rows
/// in order, with those places zeroed.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_group_a_table(this: usize) -> u32 {
    let list = read_usize(this + kor_league_cup_fields::ENTRANT_CLUBS);
    let plan: Vec<usize> = (0..5).map(|k| read_usize(list + k * 8)).collect();
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_CUP_CREATE_GROUP_A_TABLE)(this);
    let l = League(this);
    let t = l.table();
    let ok = r == 1 && l.club_count() == 5 && t != 0 && plan.iter().enumerate().all(|(k, &c)| read_usize(t + k * 0x3b) == c && read_usize(list + k * 8) == 0);
    SCOREBOARD.record(ok, || format!("kor_league_cup_create_group_a_table({:#x}) returned {}; plan {:x?}", this, r, plan));
    r
}

/// The Korean League Cup next stage: the group stage moves on and, when it leaves stage 0 for stage 1, the knockout
/// stage is built; past the last stage it is an error (the box).
///
/// At the last stage (`.current_stage()` ≥ `.stage_count()` − 1, signed) the box of line 0x21e and nothing else;
/// otherwise `league::CURRENT_STAGE` goes up by one and, when it was 0, KorLeagueCup::create_knockout_stage (0x66cd50,
/// thiscall, ret 0).
/// Original: `KorLeagueCup::advance_stage` (0x66cad0, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_advance_stage(this: usize) {
    let this = League(this);
    let stage = this.current_stage() as i32;
    if stage >= (this.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9eb15c, 0x21e);
    }
    this.set_current_stage((stage + 1) as usize);
    if stage == 0 {
        covered!("mwf_19 korean league cup knockout");
        exe::korleaguecup_create_knockout_stage(this);
    }
}

/// Comparer for `kor_league_cup_advance_stage`: only the original (it may build the knockout stage); the stage must
/// stay at the last one or go up by one.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_KOR_LEAGUE_CUP_ADVANCE_STAGE);
    compare_state_league_advance_stage("kor_league_cup_advance_stage", League(this), || o(this))
}

/// The season turnover of the Korean League Cup: the season archived, last season's stages and team list dropped, the
/// year plus one, the ten K League clubs selected again (KorLeagueCup::select_teams, sorted by last season's
/// position), the predicted positions, the rules, group A (KorLeagueCup::create_group_a_table: the even-numbered seeds,
/// the cup itself), its fixtures and order, and the group B stage (KorLeagueCup::create_group_b_stage: the odd-numbered
/// seeds).
///
/// `ita_group_cup_start_new_season` with 0x66cf20, 0x66c770, 0x66cb60 (push 0: the one group stage, ret 4) and the
/// kor_league_cup.cpp boxes at lines 0x1f1, 0x1f8, 0x1fe and 0x205.
/// Original: `KorLeagueCup::start_new_season` (0x66c900, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_start_new_season(this: usize) -> u32 {
    ita_group_cup_start_new_season(League(this), 0x66cf20, 0x66c770, 0x66cb60, 1, 0x9eb15c, [0x1f1, 0x1f8, 0x1fe, 0x205], 1, "mwf_9 korean league cup rollover") // mwf9: the Korean League Cup turnover
}

/// Comparer for `kor_league_cup_start_new_season` (original only; the year plus one).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_CUP_START_NEW_SEASON);
    compare_state_league_new_season("kor_league_cup_start_new_season", League(this), || o(this))
}

/// The Korean League Cup group rules: a double round robin, 3 points a win and 1 a draw, tiebreakers 1 and 2, the top
/// two of each group through, no league above or below, club sides, cup category (4), match rule bits 0x83 and a prize
/// fund of 100,000; then the group schedule. The substitutes and changes are not set here.
///
/// Writes the bytes and words of `set_korean_league_cup_rules` (`+0xc7` and `+0xbf`..`+0xc1` 0, `+0x3c` word 2,
/// `+0xc6` 2, `+0xbe` 2, `+0x1c` and `+0x20` −1, `+0xc2` 3, `+0xc3` 1, `+0xc4` 4, `+0xc5` 1, `+0x42` 1, `+0xab` word
/// 0x83, `+0x28` 100,000), then the round table of stage −1 (virtual +0x3c: push 0; push &`+0x3a`; push &`+0xa9`; push
/// −1 -> thiscall, ret 0x10) into `.round_dates()` (`create_main_schedule`). Returns 1.
/// Original: `KorLeagueCup::set_up_rules` (0x66c870, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_set_up_rules(this: usize) -> u32 {
    set_korean_league_cup_rules(this);
    covered!("mwf_11 korean league cup rules");
    create_main_schedule(League(this));
    1
}

/// Comparer for `kor_league_cup_set_up_rules`: side by side over the league object without the schedule outputs.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_set_up_rules(this: usize) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_CUP_SET_UP_RULES)(this), || {
        set_korean_league_cup_rules(this);
        1
    });
    SCOREBOARD.record(same && r == n, || format!("kor_league_cup_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}

/// Writes the Korean League Cup rule fields (what `kor_league_cup_set_up_rules` writes before the schedule).
pub(crate) unsafe fn set_korean_league_cup_rules(o: usize) {
    write_u8_at(o, 0xc7, 0);
    write_u8_at(o, 0xbf, 0);
    write_u8_at(o, 0xc0, 0);
    write_u8_at(o, 0xc1, 0);
    write_u16_at(o, 0x3c, 2); // a double round robin
    write_u8_at(o, 0xc6, 2);
    write_u8_at(o, 0xbe, 2); // the top two of each group go through
    write_u32_at(o, 0x1c, 0xffff_ffff);
    write_u32_at(o, 0x20, 0xffff_ffff);
    write_u8_at(o, 0xc2, 3); // mwf11: the League Cup points per win
    write_u8_at(o, 0xc3, 1); // points per draw
    write_u8_at(o, 0xc4, 4); // match category: cup
    write_u8_at(o, 0xc5, 1);
    write_u8_at(o, 0x42, 1); // club sides
    write_u16_at(o, 0xab, 0x83); // match rule bits
    write_u32_at(o, 0x28, 0x186a0); // prize fund 100,000
}

/// The statistics (`exe::crt_operator_new` of 0x5ce, cdecl; `exe::new_comp_stats`(new, this), thiscall, ret 4) into
/// `league::COMP_STATS`; the original's SEH frame covers only that `new`. Returns whether they were created.
pub(crate) unsafe fn ita_cups_create_comp_stats(this: League) -> bool {
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    this.set_comp_stats(s);
    s != 0
}

/// The source file of the Korean League Cup's error boxes.
pub(crate) const KOR_LEAGUE_CUP_FILE: usize = 0x9eb15c;

/// The fixed fields the Korean League Cup constructor writes on a new cup (offset, width, value).
pub(crate) const KOREAN_LEAGUE_CUP_FIELDS: [(usize, u8, u32); 7] = [(league::STAGE_COUNT, 4, 2), (league::STAGE_INDEX, 1, 0xff), (league::SUBSTITUTES_NAMED, 1, 5), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
    (league::DISCIPLINE_RULE, 1, discipline_rule::KOREA as u32), (league::IMPORTANCE, 1, 0xc), (league::LEAGUE_FLAGS, 2, 8)];

/// The Korean League Cup entrant list (`load_group_cup_entrants`, kor_league_cup.cpp lines 0x320, 0x328 and 0x330).
/// Original: `KorLeagueCup::load_extra_data` (0x66d1e0, kor_league_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_load_extra_data(this: usize, file: usize) -> u32 {
    load_group_cup_entrants(this, file, 0x9eb15c, (0x320, 0x328, 0x330), false)
}

pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_KOR_LEAGUE_CUP_LOAD_EXTRA_DATA);
    compare_group_cup_entrants_load("kor_league_cup_load_extra_data", this, file, || o(this, file), || kor_league_cup_load_extra_data(this, file))
}

/// Destroys the Korean League Cup (`drop_group_cup` with its entrant list).
/// Original: `KorLeagueCup::~KorLeagueCup` (0x66c160, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_kor_league_cup(this: usize) {
    drop_group_cup(this, 0x96ce84, true);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_kor_league_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_KOR_LEAGUE_CUP)(this)
}

/// The scalar deleting destructor of the Korean League Cup: `KorLeagueCup::~KorLeagueCup` (0x66c160),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `KorLeagueCup::scalar_deleting_destructor` (0x66c140, kor_league_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_kor_league_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x66c160)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_kor_league_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_KOR_LEAGUE_CUP)(this, flags)
}

/// Rule: the Korean League Cup's two groups of five (the cup's own group A and stage 0, group B) play ten matchdays
/// from 25 March to 28 April, each group a league stage (is_league = 1, label 0x420 + stage); the knockout (stage 1):
/// single-match semi-finals on 5 May and a two-legged final from 9 May.
///
/// `create_schedule` with the knockout at stage 1, the label 0x420, `KOREAN_LEAGUE_CUP_GROUP_ROUNDS`,
/// `KOREAN_LEAGUE_CUP_KNOCKOUT_ROUNDS` and the boxes at lines 0xbf and 0xfa of kor_league_cup.cpp (checked by
/// emulation of the original for every stage −128..127 in an odd and an even year: the same calls and the same 16
/// fields per round as ItaCup::create_schedule). Above stage 1: 0.
/// Original: `KorLeagueCup::create_schedule` (0x66c240, kor_league_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_schedule(League(this), stage, rounds, extra, league, 1, 0x420, &KOREAN_LEAGUE_CUP_GROUP_ROUNDS, &KOREAN_LEAGUE_CUP_KNOCKOUT_ROUNDS, KOR_LEAGUE_CUP_FILE, 0xbf, 0xfa,
        "sbF_4 korean league cup groups", "sbF_4 korean league cup knockout rounds")
}

/// Comparer for `kor_league_cup_create_schedule` (side by side: `ita_cup_compare_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_KOR_LEAGUE_CUP_CREATE_SCHEDULE);
    ita_cup_compare_schedule("kor_league_cup_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| kor_league_cup_create_schedule(this, stage, r, e, l), 1)
}

/// Rule: in the Korean League Cup a manager whose club goes through its group gets a qualification record (round 0x82,
/// the semi-finals) and one whose club goes out a failure record; in the knockout (stage 1), an elimination or a
/// qualification weighted by the round (of two), the cup win or the runner-up place.
///
/// `group_cup_staff_records` with the knockout at stage 1, the group qualification round 0x82 and two rounds.
/// Original: `KorLeagueCup::update_staff_records_for_status` (0x66d090, kor_league_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    group_cup_staff_records(this, club, outcome, stage, game, final_, 1, 0x82, 2, "sbF_4 korean league cup group qualified")
}

/// Comparer for `kor_league_cup_update_staff_records_for_status`: only the original (it writes the staff histories);
/// returns 0.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_KOR_LEAGUE_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("kor_league_cup_update_staff_records_for_status({:#x}) returned {}", this, r));
    r
}

/// Rule: the Korean League Cup group B is a league stage of the five odd seeds (list places 1, 3, 5, 7 and 9), which
/// leave the list, played over the cup's group schedule; the group draw news follows.
///
/// `build_cup_group_stage` for stage 0 with `KOREAN_LEAGUE_CUP_GROUP_B`, club k from list place 1 + 2k, zeroed (checked
/// instruction by instruction against WelPrmCup::create_group_stage: the stage is always 0, the argument is not read;
/// five clubs with stride 2 and the 18th argument 0x82).
/// Original: `KorLeagueCup::create_group_b_stage` (0x66cb60, kor_league_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_group_b_stage(this: usize, _g: u32) -> u32 {
    let this = League(this);
    build_cup_group_stage(this, 0, &KOREAN_LEAGUE_CUP_GROUP_B, |k| {
        let e = cup_pool_entry(this, 1 + 2 * k); // sbF5: the odd seeds
        let c = read_usize(e);
        write_usize(e, 0);
        c
    }, "sbF_5 korean league cup group b")
}

/// Comparer for `kor_league_cup_create_group_b_stage`: the plan (the odd seeds), then only the original (it builds a
/// stage with its fixtures and sends the news); returns 1, the stage in slot 0 with five clubs and the cup's year, the
/// current stage 0, the stage table holding the planned clubs (in any order: the constructor sorts it) and their list
/// places zeroed.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_group_b_stage(this: usize, g: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_KOR_LEAGUE_CUP_CREATE_GROUP_B_STAGE);
    let t = League(this);
    let list = read_usize(this + ita_cup_fields::ENTRANT_CLUBS);
    let mut plan: Vec<usize> = (0..5).map(|k| read_usize(list + 4 * (1 + 2 * k))).collect();
    let r = o(this, g);
    let f = League(read_usize(t.stages()));
    let mut ok = r == 1 && !f.is_null() && t.current_stage() == 0 && f.club_count() == 5 && f.year() == t.year() && (0..5).all(|k| read_usize(list + 4 * (1 + 2 * k)) == 0);
    if ok && f.table() != 0 {
        let mut found: Vec<usize> = (0..5).map(|k| read_usize(f.table() + k * league_table_row::SIZE)).collect();
        found.sort_unstable();
        plan.sort_unstable();
        ok = found == plan;
    }
    SCOREBOARD.record(ok, || format!("kor_league_cup_create_group_b_stage({:#x}, {}) returned {}, stage {:#x}, plan {:x?}", this, g, r, f.addr(), plan));
    r
}

/// Rule: the Korean League Cup semi-finals pair each group winner with the other group's runner-up: group A's winner
/// against group B's runner-up and group A's runner-up against group B's winner; the first draw is made at once.
///
/// The club vector (`exe::crt_malloc` of 0x10; out of memory, the box at line 0x279 and nothing more): slot 0 the first
/// row of the cup's own table (group A), slot 1 the second row of the group B stage's table (stage slot 0, read
/// directly), slot 2 group A's second row, slot 3 group B's first row; then `create_knockout_stage` (4 clubs, stage 1,
/// no seeds, the box at line 0x290): the round table of stage 1, the Cup_Stage into stage slot 1, the vector and the
/// round table freed and the first round drawn (checked instruction by instruction against
/// NirLgeCup::create_knockout_stage: the vector filled by hand and the stage, the lines and the file change).
/// Original: `KorLeagueCup::create_knockout_stage` (0x66cd50, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_create_knockout_stage(this: usize) {
    let this = League(this);
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        return show_error_at(KOR_LEAGUE_CUP_FILE, 0x279);
    }
    covered!("sbF_5 korean league cup knockout");
    let group_b = League(read_usize(this.stages())).table();
    write_usize(teams, read_usize(this.table()));
    write_usize(teams + 4, read_usize(group_b + league_table_row::SIZE)); // sbF5: group B's runner-up meets group A's winner
    write_usize(teams + 8, read_usize(this.table() + league_table_row::SIZE));
    write_usize(teams + 0xc, read_usize(group_b));
    create_knockout_stage(this, 4, teams, 1, core::ptr::null(), KOR_LEAGUE_CUP_FILE, 0x290);
}

/// Comparer for `kor_league_cup_create_knockout_stage`: the plan (the two winners and runners-up), then only the
/// original (it builds the stage and draws its first round); the stage in slot 1 with four clubs, the planned ones (as a
/// set: the draw places them).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_KOR_LEAGUE_CUP_CREATE_KNOCKOUT_STAGE);
    let t = League(this);
    let group_b = League(read_usize(t.stages())).table();
    let row = |table: usize, r: usize| read_usize(table + r * league_table_row::SIZE);
    let mut plan = vec![row(t.table(), 0), row(group_b, 1), row(t.table(), 1), row(group_b, 0)];
    o(this);
    let s = Cup(read_usize(t.stages() + 4));
    let mut ok = !s.is_null() && s.team_count() == 4 && s.team_table() != 0;
    if ok {
        let mut teams: Vec<usize> = (0..4).map(|k| read_usize(s.team_table() + k * 6)).collect();
        teams.sort_unstable();
        plan.sort_unstable();
        ok = teams == plan;
    }
    SCOREBOARD.record(ok, || format!("kor_league_cup_create_knockout_stage({:#x}) stage {:#x} plan {:x?}", this, s.addr(), plan));
}

/// The staff records of a cup played as a league with groups and a knockout (`update_staff_records_for_status(club,
/// outcome, stage, _, fixture, final)`, the virtual +0x44); returns 0. The body of the Italian, Greek, Dutch and Korean
/// cups (`italian_cup_staff_records` with the round count of the weight as a parameter; the Korean one checked
/// instruction by instruction against GreCup's: only the knockout stage, the group qualification round and the round
/// count change).
///
/// Stage (signed byte) below `limit`, the groups: outcome 6, the qualification (`european_cup_add_qualified_record`:
/// stage 0, round `group_round`, weight 0x28); 0xfe, the failure (`european_cup_add_failed_to_qualify_record`: 0x41c,
/// 0x28). Stage `limit`, the knockout, weight = `scale_by_round`(0x32, 0x64, the fixture's `round_number()`,
/// `rounds`): 0xff, the elimination (`european_cup_add_knocked_out_record`: the fixture's `round_prefix()` and
/// `round_name()`); 0, the qualification with `round_prefix()` and the code of the next round in the knockout stage's
/// round table ([`cup::STAGES`][`limit`]; the high 16 bits the original pushes are the stage pointer's); 1, the
/// winner (Staff_Records 0x86a800); 2, the runner-up (0x86b0b0). Anything else: nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn group_cup_staff_records(this: usize, club: usize, outcome: u32, stage: u32, game: usize, final_: u32, limit: i8, group_round: u32, rounds: u32, label: &'static str) -> u32 {
    let game = Fixture(game);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < limit {
        if d == 6 {
            covered!(label);
            european_cup_add_qualified_record(club, comp, 0, group_round, 0x28);
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x28);
        }
    } else if f == limit {
        match d {
            0xff => {
                let weight = scale_by_round(0x32, 0x64, game.round_number(), rounds);
                european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
            }
            0 => {
                let weight = scale_by_round(0x32, 0x64, game.round_number(), rounds);
                let knockout = read_usize(read_usize(this + cup::STAGES) + limit as usize * 4);
                let r = game.round_number() as isize;
                let name = read_u16(read_usize(knockout + cup::ROUND_TABLE).wrapping_add((r * cup_round::SIZE as isize) as usize) + cup_round::ROUND_CODE + cup_round::SIZE) as u32;
                european_cup_add_qualified_record(club, comp, game.round_prefix() as u16 as u32, (knockout as u32 & 0xffff_0000) | name, weight);
            }
            1 => cup_record_final_result(0x86a800, club, game, final_),
            2 => cup_record_final_result(0x86b0b0, club, game, final_),
            _ => {}
        }
    }
    0
}

/// The Korean League Cup groups: ten matchdays from 25 March to 28 April (twice a week: weekday 6 or 5 with code 1,
/// weekday 2 with code 2).
pub(crate) const KOREAN_LEAGUE_CUP_GROUP_ROUNDS: [ItaCupGroupRound; 10] = [(0x19, 2, 6, 1), (0x1c, 2, 2, 2), (0x1f, 2, 5, 1), (4, 3, 2, 2), (7, 3, 5, 1),
    (0xb, 3, 2, 2), (0xe, 3, 5, 1), (0x12, 3, 2, 2), (0x15, 3, 5, 1), (0x1c, 3, 5, 1)]; // sbF4: the Korean League Cup group matchdays

/// The Korean League Cup knockout: the semi-finals drawn on 29 April and played on 5 May (4 clubs, 2 single-match
/// ties, tie rules 0x283), the final drawn on 6 May and played over two legs 4 days apart from 9 May (two-leg tie
/// rules 0x83); category 6, no prize per round (−1).
pub(crate) const KOREAN_LEAGUE_CUP_KNOCKOUT_ROUNDS: [EngCcCupCupRound; 2] = [
    cql10r((0x1d, 3, 0, 6), (5, 4, 0, 5, 1, 0), 0x82, (0, 0x283, 0), 6, (4, 2, 4, 0), (0, 1, 0), (0, 0xffff_ffff, 0)), // sbF4: the Korean League Cup semi-finals
    cql10r((6, 4, 0, 6), (9, 4, 0, 2, 2, 0), 0x96, (0, 0, 0x83), 6, (2, 1, 0, 0), (0, 2, 4), (0, 0xffff_ffff, 0)),
];

/// The Korean League Cup group B: five clubs, the local tie-break 2, 2 as the 4th argument and 0x82 as the 18th of
/// League_Stage::League_Stage, the boxes at lines 0x245 and 0x25b of kor_league_cup.cpp.
pub(crate) const KOREAN_LEAGUE_CUP_GROUP_B: CupGroupStage = CupGroupStage { clubs: 5, tiebreak: 2, arg4: 2, arg18: 0x82, file: KOR_LEAGUE_CUP_FILE, rows: (0x245, 0x25b) };

/// The points a club takes from a fixture in the J1, the J2 and the Korean League Cup (the shared virtual): the win
/// points (`WIN_POINTS`) for a win in normal time, 0 for a defeat; level after normal time, with extra time
/// (`MATCH_RULES` bit 2) and a winner there, 2 for the extra-time winner and 0 for the loser; still level, with
/// penalties (bits 0x21) and a winner there, the draw points (`DRAW_POINTS`) for the shoot-out winner and 0 for the
/// loser; otherwise the draw points. The goals are compared as signed bytes. Only al is written: the 3 high bytes of
/// eax are the fixture's address.
/// Original: `KorLeagueCup::points_for_result` (0x66d770, kor_league_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_points_for_result(this: usize, club: usize, fixture: usize) -> u32 {
    let (league, p) = (League(this), Fixture(fixture));
    let (home, away) = (p.home_club(), p.away_club());
    let won = |a: i8, b: i8| (club == home.addr() && a > b) || (club == away.addr() && a < b);
    let rules = league.match_rules() as u8;
    let v = if p.home_goals() != p.away_goals() {
        if won(p.home_goals(), p.away_goals()) { league.win_points() } else { 0 }
    } else if rules & 2 != 0 && p.home_goals_extra_time() != p.away_goals_extra_time() {
        covered!("cx02_7 j league extra time");
        if won(p.home_goals_extra_time(), p.away_goals_extra_time()) { 2 } else { 0 }
    } else if rules & 0x21 != 0 && p.home_penalties() != p.away_penalties() {
        if won(p.home_penalties(), p.away_penalties()) { league.draw_points() } else { 0 }
    } else {
        league.draw_points()
    };
    (fixture as u32 & 0xffff_ff00) | v as u32
}

/// Comparer for `kor_league_cup_points_for_result`: the query only reads; the returned byte (the caller reads al) must
/// match.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_points_for_result(this: usize, club: usize, fixture: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_KOR_LEAGUE_CUP_POINTS_FOR_RESULT)(this, club, fixture);
    let c = kor_league_cup_points_for_result(this, club, fixture);
    SCOREBOARD.record(r as u8 == c as u8, || format!("kor_league_cup_points_for_result({:#x}, {:#x}) original {} copy {}", club, fixture, r as u8, c as u8));
    r
}

/// The Korean League Cup predicted positions: `italian_cup_predicted_positions` with the knockout at stage 1, bands of
/// 2 and the boxes at lines 0x38d and 0x395 of kor_league_cup.cpp (checked instruction by instruction against
/// WelPrmCup::set_predicted_positions: only the file and the lines change).
/// Original: `KorLeagueCup::set_predicted_positions` (0x66d3a0, kor_league_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_set_predicted_positions(this: usize) {
    italian_cup_predicted_positions(this, 0x9eb15c, (0x38d, 0x395), 1, 2, "cx02_23 korean league cup predicted")
}

/// The Korean League Cup progress codes (`set_group_cup_club_progress` with `KOREAN_LEAGUE_CUP_PROGRESS`).
/// Original: `KorLeagueCup::set_club_progress` (0x66d650, kor_league_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn kor_league_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &KOREAN_LEAGUE_CUP_PROGRESS)
}

/// The Korean League Cup fate news: `group_cup_fate_news_text` with the knockout at stage 1 and "through to semi
/// finals" (0x9a7dac).
/// Original: `KorLeagueCup::build_fate_news_text` (0x66c650, kor_league_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn kor_league_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 1, 0x9a7dac)
}

pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_KOR_LEAGUE_CUP_SET_PREDICTED_POSITIONS);
    compare_italian_cup_predicted("kor_league_cup_set_predicted_positions", this, kor_league_cup_set_predicted_positions, || o(this));
}

pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_KOR_LEAGUE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("kor_league_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || kor_league_cup_set_club_progress(this, club, stage, current, best, worst));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_kor_league_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("kor_league_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_KOR_LEAGUE_CUP_BUILD_FATE_NEWS_TEXT), kor_league_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 1)
}

/// The Korean League Cup: two groups (stage 0); the group places 1 to 5 become 1, 1 (the worst, 3), 5, 7 and 9.
pub(crate) const KOREAN_LEAGUE_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 1, current: &[1, 1, 5, 7, 9], best: &[1, 1, 5, 7, 9], worst: &[3, 3, 5, 7, 9] };
