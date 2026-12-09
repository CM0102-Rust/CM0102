use super::*;

/// What changes from one English division to another in the constructor.
pub(crate) struct EnglishDivision {
    /// The vtable of the derived class.
    pub(crate) vtable: usize,
    /// The minimum stadium capacity (`+0xe2`) and the minimum seated places (`+0xe4`), when the division writes them.
    pub(crate) stadium: Option<(u16, u16)>,
    /// How many stages besides the league (+0x2c): 1 = the promotion play-off (the [+0xc] vector of 1 stage, malloc of 4).
    pub(crate) extra_stages: u32,
    /// The division’s set_up_rules and create_table (thiscall, ret 0; they return 0 on failure).
    pub(crate) set_up_rules: usize,
    pub(crate) create_table: usize,
    /// The source file and the lines of the five error boxes (rules, table, fixtures, order, statistics).
    pub(crate) source_file: usize,
    pub(crate) box_lines: [u32; 5],
}

/// The body of the four English division constructors (thiscall(this, year, record), ret 8, SEH frame only for the
/// operator new).
///
/// The base (League::League `exe::new_league`: mov ecx -> thiscall, ret 0), the year (+0x40, word), the competition record (+4),
/// the vtable, discipline rule 9 (+0x50) and the minimum stadium; tries to load the state from the temp file
/// (League::load_from_temp_file `exe::league_load_from_temp_file`: push 1; mov ecx -> thiscall, ret 4). Loaded: done.
///
/// Otherwise, the new league: stage 0xff (+0x44), current stage −1 (+0x30), +0x2c stages (and the vector [+0xc]), the
/// rules, the table, the fixtures (League::create_fixtures `create_fixtures`: mov ecx -> thiscall, ret 0), the table order
/// (League::sort_table `sort_table`: push 0; mov ecx -> thiscall, ret 4), the stats (operator new `exe::crt_operator_new` of 0x5ce: push;
/// add esp, 4 -> cdecl; Comp_Stats::Comp_Stats `exe::new_comp_stats`: push league; mov ecx, new -> thiscall, ret 4) in +8 and the
/// predicted positions (League::set_predicted_positions `league_set_predicted_positions`: mov ecx -> thiscall, ret 0).
///
/// Each step that fails shows its line's box and stops. Returns this.
pub(crate) unsafe fn construct_english_division(this: League, year: u32, registro: usize, p: &EnglishDivision) -> usize {
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.set_up_rules);
    let create_table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.create_table);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, registro);
    write_usize(this.addr(), p.vtable);
    this.set_year((year as u16) as i16);
    this.set_discipline_rule(discipline_rule::ENGLAND); // cql6: the discipline rule of the English leagues
    if let Some((capacidade, sentados)) = p.stadium {
        this.set_required_capacity(capacidade);
        this.set_required_seats(sentados);
    }
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("cql_6 new english division");
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage(0xffff_ffff);
    this.set_stage_count(p.extra_stages as usize);
    if p.extra_stages != 0 {
        let v = exe::crt_malloc(4);
        this.set_stages(v);
    } else {
        this.set_stages(0);
    }
    if set_up_rules(this.addr()) == 0 {
        show_error_at(p.source_file, p.box_lines[0]);
        return this.addr();
    }
    if create_table(this.addr()) == 0 {
        show_error_at(p.source_file, p.box_lines[1]);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(p.source_file, p.box_lines[2]);
        return this.addr();
    }
    if exe::league_sort_table(this, (0) as u32 as usize) == 0 {
        show_error_at(p.source_file, p.box_lines[3]);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(p.source_file, p.box_lines[4]);
        return this.addr();
    }
    exe::league_set_predicted_positions(this);
    this.addr()
}

pub(crate) const PREMIER_DIVISION: EnglishDivision = EnglishDivision {
    vtable: 0x969d1c,
    stadium: Some((0x2710, 0x2710)),
    extra_stages: 0,
    set_up_rules: 0x574b70,
    create_table: 0x574a20,
    source_file: 0x9c43b0,
    box_lines: [0x4d, 0x54, 0x5b, 0x64, 0x6b],
};
pub(crate) const FIRST_DIVISION: EnglishDivision = EnglishDivision {
    vtable: 0x969c68,
    stadium: None,
    extra_stages: 1, // cql6: the First Division play-off
    set_up_rules: 0x572d90,
    create_table: 0x572bf0,
    source_file: 0x9c4374,
    box_lines: [0x49, 0x50, 0x57, 0x60, 0x68],
};
pub(crate) const ENG_SECOND_DIVISION: EnglishDivision = EnglishDivision {
    vtable: 0x969dd0,
    stadium: None,
    extra_stages: 1, // cql6: the Second Division play-off
    set_up_rules: 0x576780,
    create_table: 0x576630,
    source_file: 0x9c43e8,
    box_lines: [0x4a, 0x51, 0x58, 0x61, 0x68],
};
pub(crate) const THIRD_DIVISION: EnglishDivision = EnglishDivision {
    vtable: 0x969e84,
    stadium: Some((0x1770, 0x3e8)),
    extra_stages: 1,
    set_up_rules: 0x5780c0,
    create_table: 0x577f70,
    source_file: 0x9c4424,
    box_lines: [0x4e, 0x55, 0x5c, 0x65, 0x6d],
};

/// the Premiership: discipline rule 9 (the English leagues one), minimum ground of 10,000 all seated, only the league
/// (no play-off); with no saved state, the rules, the table, the fixtures, the order, the stats and the predicted
/// positions
/// Original: `EngPrm::EngPrm` (0x573380, eng_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_eng_prm(this: usize, year: u32, record: usize) -> usize {
    construct_english_division(League(this), year, record, &PREMIER_DIVISION)
}

/// Comparer of the four constructors: runs only the original and checks return value, vtable, year, record, discipline,
/// stadium and, for a new league, stages and stats.
pub(crate) unsafe fn compare_english_constructor(name: &str, this: League, year: u32, record: usize, p: &EnglishDivision, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this.addr() && read_usize(this.addr()) == p.vtable && built_year_ok(this.year() as u16, year as u16)
        && this.competition().addr() == record && this.discipline_rule() == discipline_rule::ENGLAND;
    if let Some((c, s)) = p.stadium {
        ok = ok && this.required_capacity() == c && this.required_seats() == s;
    }
    if this.stage_index() == stage_index::MAIN && this.comp_stats() != 0 && !loaded {
        ok = ok && this.stage_count() == p.extra_stages as usize && (this.stages() != 0) == (p.extra_stages != 0);
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {} arg {}, record {:#x} arg {:#x}, discipline {}, importance {}, stage index {}]: returned {:#x}, vtable {:#x}, +0x2c = {}, +0xc = {:#x}, +8 = {:#x}", name, this.addr(), this.year(), year as u16, this.competition().addr(), record, this.discipline_rule(), this.importance(), this.stage_index() as i32, r, read_usize(this.addr()), this.stage_count(), this.stages(), this.comp_stats()));
    r
}

/// In the rehearsal (the comparer) the copy writes the rules and does not call virtual +0x3c (the round table, which
/// allocates).
pub(crate) static ENG_PRM_RULES_DRY_RUN: AtomicBool = AtomicBool::new(false);

/// Writes the rule fields (offset, size, value) into the league and builds the main-stage round table via virtual +0x3c
/// into +0xba (skipped in dry run); returns 1.
pub(crate) unsafe fn eng_prm_apply_league_rules(this: League, written: &[(usize, u8, u32)]) -> u32 {
    for &(d, t, v) in written {
        match t {
            1 => *((this.addr() + d) as *mut u8) = v as u8,
            2 => write_u16(this.addr() + d, v as u16),
            _ => write_u32(this.addr() + d, v),
        }
    }
    if !ENG_PRM_RULES_DRY_RUN.load(Relaxed) {
        let rounds: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
        let t = rounds(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0);
        this.set_round_dates(t);
    }
    1
}

/// The rules common to the four English divisions (the halves `+0x3c` and the win points `+0xc2` are set in each one).
///
/// 1 point for a draw (`+0xc3`), category 2 for the matches (`+0xc4`, league), national clubs (`+0x42` = 1),
/// tie-breakers 1, 2 and 3 (`+0xc5`..`+0xc7`: goal difference, goals scored and position [inference from the English
/// codes]) and `+0x52` = 2 [unnamed].
pub(crate) fn english_common_rules() -> Vec<(usize, u8, u32)> {
    vec![(0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 1), (0xc6, 1, 2), (0xc7, 1, 3), (0x52, 1, 2)]
}

/// the Premier (20 clubs): 2 rounds, 3 points for a win and 1 for a draw; nobody goes up, the bottom 3 go straight down
/// to the First; tie-breaks goal difference, goals for and position [inference from codes 1, 2, 3]; builds the round
/// schedule
/// Original: `EngPrm::set_up_rules` (0x574b70, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_set_up_rules(this: usize) -> u32 {
    covered!("cqi_4 premier rules");
    eng_prm_apply_league_rules(League(this), &premier_rules())
}

/// Rule writes for the Premier Division (2 rounds, 3 points, 3 relegated, lower division First).
pub(crate) unsafe fn premier_rules() -> Vec<(usize, u8, u32)> {
    let mut v = english_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqi4: a Premier, 2 turnos e 3 pontos
    v.extend_from_slice(&[(0xab, 2, 0), (0xdb, 2, 0), (0xbe, 1, 0), (0xbf, 1, 0), (0xc0, 1, 0)]);
    v.push((0xc1, 1, 3)); // cqi4: a Premier rebaixa 3
    v.extend_from_slice(&[(0x1c, 4, 0xffff_ffff), (0x20, 4, read_usize(KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) as u32)]);
    v
}

/// Rule writes for the First Division.
pub(crate) unsafe fn eng_prm_first_division_rules() -> Vec<(usize, u8, u32)> {
    let mut v = english_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqi4: a First joga 2 turnos
    v.extend_from_slice(&[(0xbe, 1, 2), (0xbf, 1, 4), (0xc0, 1, 0), (0xc1, 1, 3), (0x1c, 4, read_usize(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) as u32), (0x4a, 1, 3), (0x20, 4, read_usize(KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION) as u32), (0x49, 1, 5)]);
    v
}

/// Rule writes for the Second Division.
pub(crate) unsafe fn eng_prm_second_division_rules() -> Vec<(usize, u8, u32)> {
    let mut v = english_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqi4: the Second gives 3 points per win
    v.extend_from_slice(&[(0xbe, 1, 2), (0xbf, 1, 4), (0xc0, 1, 0), (0xc1, 1, 4), (0x1c, 4, read_usize(KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) as u32), (0x4a, 1, 3), (0x20, 4, read_usize(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION) as u32), (0x49, 1, 5)]);
    v
}

/// Rule writes for the Third Division (lower division Conference only when selected).
pub(crate) unsafe fn third_division_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = english_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqi4: a Third, 2 turnos e 3 pontos
    v.extend_from_slice(&[(0xbe, 1, 3), (0xbf, 1, 4), (0xc0, 1, 0), (0xc1, 1, 1), (0x1c, 4, read_usize(KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION) as u32)]);
    let nation = Nation(read_usize(read_usize(this + 4) + competition::NATION));
    let below = if nation.league_selected() & 4 != 0 { read_usize(KEY_CLUB_COMP_ENGLISH_CONFERENCE) as u32 } else { 0xffff_ffff };
    v.extend_from_slice(&[(0x20, 4, below), (0x4a, 1, 3), (0x49, 1, 5)]);
    v
}

/// The comparer of the four rule routines, as a dry run: the original builds the round table (it allocates; it does not
/// run twice).
///
/// The original runs in full; the range +0x1c..+0xec is restored to what it was and the copy writes the rules without
/// virtual +0x3c; the fields the copy writes must come out equal to the original's, and the return value must be 1; at
/// the end the original's range is kept (with its round table at +0xba, +0xa9 and +0x3a).
pub(crate) unsafe fn eng_prm_compare_league_rules(name: &str, this: League, written: Vec<(usize, u8, u32)>, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    let band = [(this.addr() + league::UPPER_DIVISION_ID, 0xd0)];
    let before = crate::comparison::MemorySnapshot::read(&band);
    let r = original();
    let mo = crate::comparison::MemorySnapshot::read(&band);
    before.write_back();
    ENG_PRM_RULES_DRY_RUN.store(true, Relaxed);
    let rr = crate::rng::pause_trace(copy);
    ENG_PRM_RULES_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&band);
    mo.write_back();
    let field = |m: &crate::comparison::MemorySnapshot, d: usize, t: u8| -> u32 {
        let b = &m.0[0].1[d - 0x1c..];
        match t {
            1 => b[0] as u32,
            2 => u16::from_le_bytes([b[0], b[1]]) as u32,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        }
    };
    let difs: Vec<(usize, u32, u32)> = written.iter().filter(|e| field(&mo, e.0, e.1) != field(&mr, e.0, e.1)).map(|e| (e.0, field(&mo, e.0, e.1), field(&mr, e.0, e.1))).collect();
    SCOREBOARD.record(difs.is_empty() && r == rr, || format!("{}({:#x}) original={} rust={} (offset, original, rust)={:x?}", name, this.addr(), r, rr, difs));
    r
}

/// Club competition record (0x6b bytes in G_CLUB_COMP_TABLE) of the id stored in global g.
pub(crate) unsafe fn comp_record_of(g: usize) -> usize {
    read_usize(G_CLUB_COMP_TABLE).wrapping_add((read_usize(g) as i32 as usize).wrapping_mul(0x6b))
}

/// True if the current game year is after 1999 (larger TV money).
pub(crate) unsafe fn is_after_1999() -> bool {
    read_u16(G_CURRENT_DATE_YEAR) > 0x7cf
}

/// League pay_tv_rights (`pay_tv_rights`): pays the value to every table club, or only those that came from competition
/// `filtro`.
pub(crate) unsafe fn eng_prm_pay_tv_rights(this: usize, value: i32, filter: usize) {
    exe::league_pay_tv_rights(this, value, filter);
}

/// The common table body: allocates the table and fills it with the division's clubs; when full, sets the prize fund,
/// `+0xe1` and pays the TV money; returns 1 if full.
///
/// `+0x3e` = `n` clubs; the table (malloc `0x944e46` of n × 0x3b; out of memory: the box of source file `arquivo` at
/// line `linha` and returns 0); the clubs of [`0xae23b4`] (0x245 bytes, [`0xae235c`] of them) whose competition
/// (`+0x57`, the id at `+0`) is that of global `g`, in database order, each in the next row (League::init_table_row
/// `0x687430`: thiscall(league, row, club, 0, 0), ret 0x10), until it is full.
///
/// Not full: 0. Full: the prize fund `+0x28` (League::calc_prize_fund `0x682f70`: thiscall(league, share), ret 4),
/// `+0xe1` = 1, the TV money (`pagar`) and 1.
pub(crate) unsafe fn eng_prm_fill_league_table(this: League, n: i16, file: usize, row: u32, g: usize, quota: i32, pay: impl FnOnce()) -> u32 {
    this.set_club_count(n);
    let t = exe::crt_malloc((n as i32 as u32).wrapping_mul(0x3b));
    this.set_table(t);
    if t == 0 {
        show_error_at(file, row);
        return 0;
    }
    let mut k: u8 = 0;
    let mut i: i16 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let comp = read_usize(club + club::DIVISION);
        if comp != 0 && read_usize(comp) == read_usize(g) {
            let row = k; // cqi5: row k receives the k-th club of the division
            // simplification: the original pushes the row in eax with the high bits of the competition id; 0x687430 only reads
            // o byte.
            exe::league_init_table_row(this, row as u32, club, 0, 0);
            k = k.wrapping_add(1);
            if k as i8 as i16 == this.club_count() {
                break;
            }
        }
        i = i.wrapping_add(1);
        club = club.wrapping_add(club::SIZE);
    }
    if k as i8 as i16 != this.club_count() {
        return 0;
    }
    covered!("cqi_5 full table");
    let f = exe::league_calc_prize_fund(this, quota);
    this.set_prize_fund(f);
    this.set_prize_mode(1);
    pay();
    1
}

/// the Premier has 20 clubs; the prize fund starts at 250,000 per place; TV pays 12,000,000 to each club (5,000,000 up
/// to 1999)
/// Original: `EngPrm::create_table` (0x574a20, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_create_table(this: usize) -> u32 {
    eng_prm_fill_league_table(League(this), 0x14, 0x9c43b0, 0x1ee, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, 0x3d090, || {
        let value = if is_after_1999() { 0xb71b00 } else { 0x4c4b40 }; // cqi5: the Premier TV money
        eng_prm_pay_tv_rights(this, value, 0)
    })
}

/// Comparer of the four: plans the division's clubs beforehand, runs only the original routine and checks the count,
/// return value, rows and prize fund.
///
/// The original allocates the table and pays the clubs (it cannot run twice), so only it runs. The plan, made
/// beforehand: the division's clubs in database order (up to `n`).
///
/// Afterwards: +0x3e = `n`, the return value = 1 if the plan filled up (otherwise 0) and the table rows hold the
/// planned clubs, in order; when full, +0xe1 = 1 and +0x28 = the share fund.
pub(crate) unsafe fn eng_prm_compare_league_table(name: &str, this: League, n: i16, g: usize, quota: i32, original: impl FnOnce() -> u32) -> u32 {
    let mut plan: Vec<usize> = Vec::new();
    let mut i: i32 = 0;
    while i < read_usize(G_CLUB_COUNT) as i32 && (plan.len() as i16) < n {
        let club = Club(read_usize(G_CLUB_TABLE) + (i as usize) * club::SIZE);
        let comp = club.division().addr();
        if comp != 0 && read_usize(comp) == read_usize(g) {
            plan.push(club.addr());
        }
        i += 1;
    }
    let r = original();
    let t = this.table();
    let expected = (plan.len() as i16 == n) as u32;
    let mut same = r == expected && this.club_count() == n && t != 0;
    let mut found: Vec<usize> = Vec::new();
    if same {
        found = (0..plan.len()).map(|k| read_usize(t + k * 0x3b)).collect();
        same = found == plan;
        if r == 1 {
            same = same && this.prize_mode() == 1 && this.prize_fund() == exe::league_calc_prize_fund(this, quota);
        }
    }
    SCOREBOARD.record(same, || format!("{}({:#x}) original={} plan={:x?} table={:x?}", name, this.addr(), r, plan, found));
    r
}

/// the Premiership schedule: 38 rounds (20 clubs), from 19 August to 20 May; Christmas (four fixed-date rounds) by the
/// day the 16 December round falls on; no play-offs (main stage only)
/// Original: `EngPrm::create_schedule` (0x573660, eng_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn eng_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    match stage as u8 {
        0xff => {
            if !league.is_null() {
                *league = 1;
            }
            *rounds = 38;
            *extra = 0;
            let t = exe::crt_malloc(0x9a6);
            if t == 0 {
                show_error_at(0x9c43b0, 0xa7);
                return 0;
            }
            covered!("cqp_5 premiership calendar");
            let year = (this.year() as u16) as u32;
            eng_first_set_christmas_rounds(t, year, &PREMIERSHIP_CHRISTMAS, 0x9c43b0);
            t
        }
        _ => 0,
    }
}

/// Without a played Conference: its strongest club goes up to the Third Division if its ground meets the Third
/// Division's requirements (and the Third Division's relegated clubs go down to the Conference); otherwise the Third
/// Division's bottom club is reprieved and the Conference club gets the news.
///
/// The Third Division is the object of [`KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION`] (`G_COMP_OBJECT_TABLE`). A list of
/// `G_CLUB_COUNT` × 4 bytes (`exe::crt_malloc`; out of memory, the box of eng_prm.cpp line 0x2a9 and it returns) takes,
/// in club table order (the index compared as a word), every club whose division has the id of
/// [`KEY_CLUB_COMP_ENGLISH_CONFERENCE`]. With none: the list is freed and the box of line 0x2be (sic: no Conference
/// clubs is an error). Otherwise the list is sorted by reputation (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n,
/// 1): no shuffle) and the first club's ground is checked (`exe::financetable_get_club_finance`(`G_FINANCE_TABLE`,
/// club), then Finance::upgrade_stadium_for_league `exe::finance_upgrade_stadium_for_league`(finance, the Third
/// Division's `league::REQUIRED_SEATS`, `league::REQUIRED_CAPACITY` (signed words), its competition id, 1)).
///
/// Failing: the Third Division's last row (`.club_count()` − 1) gets `league_table_row::STATUS` 0xfe (stays up) and the
/// news (Comp::send_promotion_relegation_override_news 0x48ece0, thiscall(Third, the Conference record, club, 0, 2), ret
/// 0x10). Passing: the club goes up (League::move_club_to_division `exe::league_move_club_to_division`, thiscall(this,
/// club, the Third Division record, 1), ret 0xc) and every Third Division row with status 3 sends its club down to the
/// Conference (League::relegate_club_to_division 0x6831a0, thiscall(this, club, the Conference record, 1), ret 0xc).
/// The list is freed.
/// Original: `EngPrm::exchange_conference_clubs_unplayed` (0x574e60, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_exchange_conference_clubs_unplayed(this: usize) {
    let this = League(this);
    let third = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION));
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0x9c43b0, 0x2a9);
        return;
    }
    let mut n = 0i16;
    let mut k = 0i16;
    if read_i32(G_CLUB_COUNT) > 0 {
        loop {
            let c = Club(read_usize(G_CLUB_TABLE) + k as u16 as usize * club::SIZE);
            let d = c.division().addr();
            if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_ENGLISH_CONFERENCE) {
                write_usize(list + n as usize * 4, c.addr());
                n = n.wrapping_add(1);
            }
            k = k.wrapping_add(1);
            if k as i32 >= read_i32(G_CLUB_COUNT) {
                break;
            }
        }
    }
    if n == 0 {
        exe::crt_free(list);
        show_error_at(0x9c43b0, 0x2be);
        return;
    }
    covered!("mwf_18 conference exchange");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n as u16 as u32, 1);
    let best = read_usize(list);
    let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), best);
    let seats = (third.required_seats() as i16) as i32;
    let capacity = (third.required_capacity() as i16) as i32;
    let ground_ok = exe::finance_upgrade_stadium_for_league(finance, seats, capacity, read_usize(third.competition().addr()), 1) != 0; // mwf18: the Conference club's ground
    if !ground_ok {
        covered!("mwf_18 conference club refused");
        write_u8(exe::league_get_table_row(third, third.club_count() as i32 - 1) + league_table_row::STATUS, 0xfe);
        let news: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) = core::mem::transmute(FN_COMP_SEND_PROMOTION_RELEGATION_OVERRIDE_NEWS);
        news(third.addr(), comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE), best, 0, 2);
        exe::crt_free(list);
        return;
    }
    covered!("mwf_18 conference club up");
    exe::league_move_club_to_division(this, best, comp_record_of_key(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION), 1);
    let mut i = 0i32;
    while i < third.club_count() as i32 {
        if read_u8(exe::league_get_table_row(third, i) + league_table_row::STATUS) == 3 {
            exe::league_relegate_club_to_division(this, read_usize(exe::league_get_table_row(third, i)), comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE), 1);
        }
        i += 1;
    }
    exe::crt_free(list);
}

/// Comparer for `eng_prm_exchange_conference_clubs_unplayed`: only the original runs (it may upgrade the stadium, move
/// clubs and send news); afterwards every club in a Third Division row marked relegated (status 3) must be in the
/// Conference, unless the Conference club was refused (the last row then has status 0xfe).
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_exchange_conference_clubs_unplayed(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ENG_PRM_EXCHANGE_CONFERENCE_CLUBS_UNPLAYED)(this);
    let third = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION));
    let conference = comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    let last = third.club_count() as i32 - 1;
    if last >= 0 && read_u8(exe::league_get_table_row(third, last) + league_table_row::STATUS) == 0xfe {
        return; // the refused case: nothing moved
    }
    let wrong: Vec<usize> = (0..third.club_count().max(0) as i32)
        .map(|i| exe::league_get_table_row(third, i))
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) != conference)
        .map(|row| read_usize(row))
        .collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("eng_prm_exchange_conference_clubs_unplayed({:#x}) relegated clubs not in the Conference: {:x?}", this, wrong));
}

/// Destroys the English Premier League (`drop_plain_league`).
/// Original: `EngPrm::~EngPrm` (0x5735d0, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_eng_prm(this: usize) {
    drop_plain_league(this, 0x969d1c);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_eng_prm(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ENG_PRM)(this)
}

/// The scalar deleting destructor of the English Premier League: `EngPrm::~EngPrm` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `EngPrm::scalar_deleting_destructor` (0x5735b0, eng_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_eng_prm(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5735d0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_eng_prm(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ENG_PRM)(this, flags)
}

/// The English season turnover, led by the Premier Division: `league::SEASON_CLOSED` = 0; the promotion and relegation
/// chain (virtual `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN` with 1); the Conference exchange
/// (EngPrm::exchange_conference_feeder_clubs 0x5750a0 when the Conference ([`KEY_CLUB_COMP_ENGLISH_CONFERENCE`]) is
/// loaded, otherwise EngPrm::exchange_conference_clubs_unplayed 0x574e60); League::free_table (`exe::league_free_table`
/// with 0); the round dates freed and zeroed; with statistics, `exe::comp_stats_archive_season_and_reset`(1); the year
/// + 1; then, each with the eng_prm.cpp box of its line and an early end: the rules (virtual
/// `comp_vtable::SET_UP_RULES`, 0x267), the table (EngPrm::create_table 0x574a20, 0x26e), the fixtures
/// (`exe::league_create_fixtures`, 0x274) and the order (`exe::league_sort_table`(0), 0x27b). Then the predicted
/// positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`); the division tier of the Third Division clubs capped
/// (`exe::league_limit_club_division_tier`(Third, 1, 3, −3, 1)) and, with the Conference, of its clubs (2, 0, −3, 1);
/// the First, Second and Third Divisions' turnovers (virtual `comp_vtable::START_NEW_SEASON`) and the Conference's
/// when loaded; the board expectations and the referee renewal, whose value is returned (0 after a box: the original
/// returns the box's eax, unread).
/// Original: `EngPrm::start_new_season` (0x574c10, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_start_new_season(this: usize) -> u32 {
    let l = League(this);
    l.set_season_closed(0);
    let chain: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this) + league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN));
    chain(this, 1);
    let exchange = if comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE) != 0 { 0x5750a0usize } else { 0x574e60 };
    let exchange: unsafe extern "thiscall" fn(usize) = core::mem::transmute(exchange);
    exchange(this);
    exe::league_free_table(this, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    l.set_year(l.year().wrapping_add(1));
    if bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x267);
        return 0;
    }
    if exe::engprm_create_table(this) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x26e);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x274);
        return 0;
    }
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(ENG_PRM_SOURCE, 0x27b);
        return 0;
    }
    covered!("cx09_15 english turnover");
    bra_nat_first_call_virtual_no_args(this, comp_vtable::SET_PREDICTED_POSITIONS);
    exe::league_limit_club_division_tier(comp_by_global(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION), 1, 3, -3, 1);
    let conference = comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    if conference != 0 {
        exe::league_limit_club_division_tier(conference, 2, 0, -3, 1);
    }
    for key in [KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, KEY_CLUB_COMP_ENGLISH_CONFERENCE] {
        let division = comp_by_global(key);
        if key != KEY_CLUB_COMP_ENGLISH_CONFERENCE || division != 0 {
            bra_nat_first_call_virtual_no_args(division, comp_vtable::START_NEW_SEASON);
        }
    }
    set_expectations_and_renew_officials(l)
}

/// The promotion and relegation chain of the Football League, run by the Premier Division: the final positions of the
/// Premier, First, Second and Third Divisions (virtual `league_vtable::RECORD_FINAL_POSITIONS`, in that order); the
/// exchanges Premier–First, First–Second and Second–Third (`exe::league_promote_and_relegate`(upper, lower, 1, `arg`,
/// −1, −1) on this league). With the Conference loaded: its final positions; then its champion (table row 0) must have
/// a ground fit for the Third Division (`exe::financetable_get_club_finance` on `G_FINANCE_TABLE`, then
/// `exe::finance_upgrade_stadium_for_league`(the Third Division's `league::REQUIRED_SEATS` and
/// `league::REQUIRED_CAPACITY`, signed words, its competition id, 1)): fit, the Third–Conference exchange as above;
/// otherwise the Third Division's last row (`league::CLUB_COUNT` − 1) gets `league_table_row::STATUS` 0xfe (it stays
/// up) and the override news (Comp::send_promotion_relegation_override_news on the Third Division with the Conference
/// record, the champion, 0 and 2).
/// Original: `EngPrm::process_promotion_relegation_chain` (0x5752e0, eng_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn eng_prm_process_promotion_relegation_chain(this: usize, arg: u32) {
    let conference = comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    let third = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION));
    let final_positions = |league: usize| {
        let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(league) + league_vtable::RECORD_FINAL_POSITIONS));
        f(league);
    };
    final_positions(this);
    for key in [KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION] {
        final_positions(comp_by_global(key));
    }
    let ladder = [KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION];
    for pair in ladder.windows(2) {
        exe::league_promote_and_relegate(this, comp_by_global(pair[0]), comp_by_global(pair[1]), 1, arg, -1, -1);
    }
    if conference == 0 {
        return;
    }
    final_positions(comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE));
    let champion = read_usize(exe::league_get_table_row(conference, 0));
    let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), champion);
    let seats = third.required_seats() as i16 as i32;
    let capacity = third.required_capacity() as i16 as i32;
    if exe::finance_upgrade_stadium_for_league(finance, seats, capacity, read_usize(third.competition().addr()), 1) != 0 {
        covered!("cx09_15 conference champion promoted");
        exe::league_promote_and_relegate(this, third, comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE), 1, arg, -1, -1);
        return;
    }
    covered!("cx09_15 conference champion refused");
    write_u8(exe::league_get_table_row(third, third.club_count() as i32 - 1) + league_table_row::STATUS, 0xfe);
    let champion = read_usize(exe::league_get_table_row(conference, 0));
    exe::comp_send_promotion_relegation_override_news(third, comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE), champion, 0usize, 2);
}

/// Comparer for `eng_prm_start_new_season`: only the original (it rebuilds the leagues); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_PRM_START_NEW_SEASON);
    compare_state_league_new_season("eng_prm_start_new_season", League(this), || o(this))
}

/// Comparer for `eng_prm_process_promotion_relegation_chain`: only the original (it moves the clubs).
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_process_promotion_relegation_chain(this: usize, arg: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_ENG_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, arg)
}

/// The eng_prm.cpp source path, for the error boxes.
pub(crate) const ENG_PRM_SOURCE: usize = 0x9c43b0;

/// rule: at the season turnover with a played Conference, the best English club of each of up to three feeder
/// divisions below it goes up to the Conference (one per division, the strongest first), and the Conference's
/// relegated clubs go down into those divisions, the first relegated to the first division that sent a club up, and so
/// on, three at most
///
/// The Conference is the object of [`KEY_CLUB_COMP_ENGLISH_CONFERENCE`] (`G_COMP_OBJECT_TABLE`). A list of
/// `G_CLUB_COUNT` × 4 bytes (`exe::crt_malloc`; out of memory, the box of eng_prm.cpp line 0x2f9 and it returns) takes,
/// in club table order, every `conference_candidate`. None: the list is freed. Otherwise it is sorted
/// (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 3)) and, in that order, a club whose division already sent one
/// is skipped; else its division takes the first free slot of three and the club goes up (League::move_club_to_division
/// `exe::league_move_club_to_division`(this, club, the Conference record, 1)); the loop ends when the third slot is
/// taken. Then, while a slot is left, every Conference row with `league_table_row::STATUS` 3 sends its club down to the
/// next slot's division (League::relegate_club_to_division `exe::league_relegate_club_to_division`(this, club, division,
/// 1)). The list is freed. Defect of the original: with fewer than three feeder divisions found, a relegated club gets
/// the empty slot (division 0); the original also keeps the first candidate's division in a register it never reads.
/// Original: `EngPrm::exchange_conference_feeder_clubs` (0x5750a0, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_exchange_conference_feeder_clubs(this: usize) {
    let this = League(this);
    let conference = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE));
    let mut feeders = [0usize; 3];
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0x9c43b0, 0x2f9);
        return;
    }
    let mut n = 0i16;
    for i in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let c = Club(read_usize(G_CLUB_TABLE) + i * club::SIZE);
        if conference_candidate(c) {
            write_usize(list + n as usize * 4, c.addr());
            n = n.wrapping_add(1);
        }
    }
    if n == 0 {
        exe::crt_free(list);
        return;
    }
    covered!("rx13_15 conference feeders");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n as u16 as u32, 3);
    let conference_record = comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    for k in 0..n.max(0) as usize {
        let c = read_usize(list + k * 4);
        let d = read_usize(c + club::DIVISION);
        if d != 0 && feeders.contains(&d) {
            continue; // rx13_15: one club per feeder division
        }
        let slot = feeders.iter().position(|&f| f == 0);
        if let Some(s) = slot {
            feeders[s] = d;
        }
        exe::league_move_club_to_division(this, c, conference_record, 1);
        if slot == Some(2) {
            break;
        }
    }
    let mut taken = 0usize;
    let mut i = 0i32;
    while i < conference.club_count() as i32 && taken < 3 {
        let row = exe::league_get_table_row(conference, i);
        if read_u8(row + league_table_row::STATUS) == 3 {
            covered!("rx13_15 conference relegated to a feeder");
            exe::league_relegate_club_to_division(this, read_usize(exe::league_get_table_row(conference, i)), feeders[taken], 1);
            taken += 1;
        }
        i += 1;
    }
    exe::crt_free(list);
}

/// Comparer for `eng_prm_exchange_conference_feeder_clubs`: only the original runs (it draws in the sort and moves
/// clubs); afterwards the first three Conference rows with status 3 must hold clubs no longer in the Conference.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_exchange_conference_feeder_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ENG_PRM_EXCHANGE_CONFERENCE_FEEDER_CLUBS)(this);
    let conference = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE));
    let record = comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    let wrong: Vec<usize> = (0..conference.club_count().max(0) as i32)
        .map(|i| exe::league_get_table_row(conference, i))
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3)
        .take(3)
        .map(|row| read_usize(row))
        .filter(|&c| read_usize(c + club::DIVISION) == record)
        .collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("eng_prm_exchange_conference_feeder_clubs({:#x}) relegated clubs still in the Conference: {:x?}", this, wrong));
}

/// Whether a club may go up to the Conference: it has a division and a nation, the division is not one of
/// `CONFERENCE_FEEDER_EXCLUDED` and the nation is England.
pub(crate) unsafe fn conference_candidate(c: Club) -> bool {
    let d = c.division().addr();
    let nation = c.nation().addr();
    d != 0 && nation != 0 && !CONFERENCE_FEEDER_EXCLUDED.iter().any(|&k| read_u32(d) == read_u32(k)) && read_u32(nation) == read_u32(KEY_NATION_ENGLAND)
}

/// The divisions whose clubs are not Conference candidates: the generic lower division, the four Football League
/// divisions and the Conference itself.
pub(crate) const CONFERENCE_FEEDER_EXCLUDED: [usize; 6] = [KEY_CLUB_COMP_A_LOWER_DIVISION, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION,
    KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, KEY_CLUB_COMP_ENGLISH_CONFERENCE];
