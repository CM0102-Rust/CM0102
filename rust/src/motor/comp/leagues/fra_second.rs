use super::*;

/// What changes from one division to another in the constructor.
pub(crate) struct LeagueDivision {
    pub(crate) vtabela: usize,
    /// a regra de disciplina (+0x50): 0xc a francesa, 0x1a a espanhola
    pub(crate) discipline: u8,
    pub(crate) rules: usize,
    pub(crate) table: usize,
    pub(crate) file: usize,
    /// as caixas: regras, tabela, jogos, ordem, estatísticas
    pub(crate) rows: [u32; 5],
    /// a Primera cria no fim a divisão de baixo espanhola (+0xee)
    pub(crate) low: bool,
}

/// The body of the four league constructors (thiscall(this, ano, registro), ret 8, SEH frame only for the operator new
/// calls): loads the saved state or builds a new league; for the Primera also the Spanish lower division at `+0xee`.
///
/// The base (League::League `0x682200`: mov ecx -> thiscall, ret 0), the record (`+4`), the vtable, the year (`+0x40`)
/// and the discipline (`+0x50`); tries to load the state (League::load_from_temp_file `0x687b10`: push 1; mov ecx ->
/// thiscall, ret 4). Loaded: done.
///
/// Otherwise, the new league, the league only: stage 0xff (`+0x44`), current stage −1 (`+0x30`), `+0x2c` = 0, `+0xc` =
/// 0; the rules, the table, the fixtures (League::create_fixtures `0x6835c0`), the order (League::sort_table
/// `0x6827d0`: push 0 -> thiscall, ret 4), the statistics (operator new `0x944cf1` of 0x5ce: push; add esp, 4 -> cdecl;
/// Comp_Stats `0x49ee70`: push league; mov ecx, new -> thiscall, ret 4) into `+8` and the predicted positions
/// (`0x68a850`: mov ecx -> thiscall, ret 0); each step that fails shows the box of its line and ends.
///
/// In the Primera, finally: if the competition's nation ([`+4`]+`0x5d`) does not have bit 4 of `+0x11c` [inference: the
/// playable lower division], the Spanish lower division (operator new of 0xee; SpaLower::SpaLower `0x851020`: push
/// year; mov ecx, new -> thiscall, ret 4) goes into `+0xee` (0 when out of memory); with the bit, `+0xee` = 0. Returns
/// this.
pub(crate) unsafe fn construct_division_league(this: League, ano: u32, registro: usize, p: &LeagueDivision) -> usize {
    let regras: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.rules);
    let tabela: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.table);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, registro);
    write_usize(this.addr(), p.vtabela);
    this.set_year((ano as u16) as i16);
    this.set_discipline_rule(p.discipline);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("cqm_5 new division");
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage(0xffff_ffff);
    this.set_stage_count(0);
    this.set_stages(0);
    if regras(this.addr()) == 0 {
        show_error_at(p.file, p.rows[0]);
        return this.addr();
    }
    if tabela(this.addr()) == 0 {
        show_error_at(p.file, p.rows[1]);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(p.file, p.rows[2]);
        return this.addr();
    }
    if exe::league_sort_table(this, (0) as u32 as usize) == 0 {
        show_error_at(p.file, p.rows[3]);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(p.file, p.rows[4]);
        return this.addr();
    }
    exe::league_set_predicted_positions(this);
    if p.low {
        let nacao = this.competition().nation();
        if nacao.league_selected() & 4 == 0 { // cqm5: the Spanish lower division
            covered!("cqm_5 spanish lower division");
            let e = exe::crt_operator_new(0xee);
            // simplification: the original pushes the year in the low word of ecx, with the rest of the record pointer in
            // above; 0x851020 only reads the word (mov ax, word ptr [esp + 0x21c]).
            let b = if e != 0 { exe::new_spalower(e, (this.year() as u16) as u32) } else { 0 };
            write_usize(this.addr() + spa_first_fields::LOWER_DIVISION, b);
        } else {
            write_usize(this.addr() + spa_first_fields::LOWER_DIVISION, 0);
        }
    }
    this.addr()
}

pub(crate) const FRENCH_SECOND_DIVISION: LeagueDivision = LeagueDivision {
    vtabela: 0x96ac2c,
    discipline: 0xc, // cqm5: the French discipline rule
    rules: 0x5bf0a0,
    table: 0x5bef10,
    file: 0x9ccc0c,
    rows: [0x43, 0x4a, 0x51, 0x5a, 0x61],
    low: false,
};
pub(crate) const FRENCH_THIRD_DIVISION: LeagueDivision = LeagueDivision {
    vtabela: 0x96ad80,
    discipline: 0xc,
    rules: 0x5c0700,
    table: 0x5c05d0,
    file: 0x9ccc80,
    rows: [0x42, 0x49, 0x50, 0x59, 0x60],
    low: false,
};
pub(crate) const SPANISH_SEGUNDA: LeagueDivision = LeagueDivision {
    vtabela: 0x96fbd0,
    discipline: 0x1a, // cqm5: the Spanish discipline rule
    rules: 0x855cc0,
    table: 0x855b40,
    file: 0xa828bc,
    rows: [0x46, 0x4d, 0x54, 0x5b, 0x62],
    low: false,
};
pub(crate) const SPAIN_PRIMERA_DIVISION: LeagueDivision = LeagueDivision {
    vtabela: 0x96fa68,
    discipline: 0x1a,
    rules: 0x84fdf0,
    table: 0x84fc70,
    file: 0xa82844,
    rows: [0x47, 0x4e, 0x55, 0x5c, 0x63],
    low: true,
};

/// the French second division: discipline rule 0xc (the French one), only the league; with no saved state, the rules,
/// the table, the fixtures, the order, the stats and the predicted positions
/// Original: `FraSecond::FraSecond` (0x5be330, fra_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fra_second(this: usize, year: u32, record: usize) -> usize {
    construct_division_league(League(this), year, record, &FRENCH_SECOND_DIVISION)
}

/// Comparer for the four constructors: only the original runs; checks return, vtable, year, record, discipline, stage
/// fields and the lower division at +0xee.
pub(crate) unsafe fn compare_division_league_ctor(name: &str, this: League, year: u32, record: usize, p: &LeagueDivision, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this.addr() && read_usize(this.addr()) == p.vtabela && built_year_ok(this.year() as u16, year as u16)
        && this.competition().addr() == record && this.discipline_rule() == p.discipline;
    if this.stage_index() == stage_index::MAIN && this.comp_stats() != 0 && !loaded {
        ok = ok && this.stage_count() == 0 && this.stages() == 0;
        if p.low {
            let nation = this.competition().nation();
            let has = read_usize(this.addr() + spa_first_fields::LOWER_DIVISION) != 0;
            ok = ok && has == (nation.league_selected() & 4 == 0);
        }
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {} arg {}, record {:#x} arg {:#x}, discipline {}, importance {}, stage index {}]: returned {:#x}, vtable {:#x}, +0x2c = {}, +8 = {:#x}", name, this.addr(), this.year(), year as u16, this.competition().addr(), record, this.discipline_rule(), this.importance(), this.stage_index() as i32, r, read_usize(this.addr()), this.stage_count(), this.comp_stats()));
    r
}

/// Sets up the rules of the French second division: 4 go up and 2 go down in 2001, then 3 up and 3 down; the rest as
/// the top division. `FraSecond::set_up_rules()`: the common rules, 2 rounds, 3 points; in 2001, 4 promoted (`+0xbe`)
/// and 2 relegated (`+0xc1`), afterwards 3 up and 3 down; the first division above
/// (`KEY_CLUB_COMP_FRENCH_FIRST_DIVISION`), the third below (`KEY_CLUB_COMP_FRENCH_NATIONAL`), `+0x52` = 2 and 5
/// substitutes.
/// Original: `FraSecond::set_up_rules` (0x5bf0a0, fra_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_second_set_up_rules(this: usize) -> u32 {
    covered!("cqj_5 second division rules");
    fra_first_apply_league_rules(League(this), &fra_first_second_division_rules(this))
}

/// the second has 20 clubs; no prize fund; TV pays by the division the club came from: 2,000,000 to those relegated
/// from the top flight and 1,500,000 to those who stayed and those promoted from the National
/// Original: `FraSecond::create_table` (0x5bef10, fra_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_second_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x14);
    if fra_first_fill_league_table(this, 0x9ccc0c, 0x171, KEY_CLUB_COMP_FRENCH_SECOND_DIVISION) != Some(true) {
        return 0;
    }
    covered!("cqj_6 second division fixtures");
    this.set_prize_fund(0);
    this.set_prize_mode(2);
    eng_prm_pay_tv_rights(this.addr(), 0x1e8480, comp_record_of(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION)); // cqj6: the TV money of those relegated from the first division
    eng_prm_pay_tv_rights(this.addr(), 0x16e360, comp_record_of(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION));
    eng_prm_pay_tv_rights(this.addr(), 0x16e360, comp_record_of(KEY_CLUB_COMP_FRENCH_NATIONAL));
    1
}

/// the second division schedule: 38 rounds, from 31 July to 20 May; in 18 rounds one match goes to a TV slot (day 5,
/// slot 1) [inference: the televised match]
/// Original: `FraSecond::create_schedule` (0x5be620, fra_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fra_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_league_schedule(League(this), stage, rounds, extra, league, &FRENCH_SECOND_DIVISION_LEAGUE)
}

/// The season turnover of the French Second Division: the season archived in the statistics, the table, the round dates and the stages
/// cleared, the year moved on by one and the rules, the table, the fixtures and the order rebuilt; then the predicted
/// positions, the board expectations and the referee renewal.
///
/// The league turnover template of Brazil's Series B (`bra_nat_second_start_new_season`, checked instruction by
/// instruction): `league::SEASON_CLOSED` = 0, then `rebuild_season`: the table freed (League::free_table
/// `exe::league_free_table`, thiscall(this, 0), ret 4); `.round_dates()` freed (`exe::crt_free`) and zeroed; with
/// statistics, Comp_Stats::archive_season_and_reset (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1),
/// ret 4); with a current stage ≥ 0, the stages 0..=`.current_stage()` destroyed (virtual 0 with 1; the stage array
/// itself is kept); the year up by one and `league::CURRENT_STAGE` = −1. Then, each with its own box (fra_second.cpp, lines 0x1e4, 0x1ec,
/// 0x1f2 and 0x1f9) when it returns 0: the rules (virtual `comp_vtable::SET_UP_RULES`), the table (FraSecond::create_table at 0x5bef10, thiscall, ret 0),
/// the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the order (League::sort_table
/// `exe::league_sort_table`, thiscall(this, 0), ret 4); then the predicted positions (virtual
/// `comp_vtable::SET_PREDICTED_POSITIONS`), the board expectations (League::set_club_season_expectations) and the
/// referee renewal (OfficialsManager::renew_officials `exe::officialsmanager_renew_officials`,
/// thiscall([`G_OFFICIALS_MANAGER`], `.competition()`), ret 4), whose eax it returns. After a box the copy returns 0
/// (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `FraSecond::start_new_season` (0x5bf160, fra_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_second_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x5bef10, 0x9ccc0c, [0x1e4, 0x1ec, 0x1f2, 0x1f9], 1) { // mwf7: the turnover of the French Second Division
        return 0;
    }
    covered!("mwf_7 French Second Division rollover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `fra_second_start_new_season`: only the original runs (it frees and rebuilds the league); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_fra_second_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FRA_SECOND_START_NEW_SEASON);
    compare_state_league_new_season("fra_second_start_new_season", League(this), || o(this))
}

/// Destroys the French Second Division (`drop_stats_league` with the vtable 0x96ac2c).
/// Original: `FraSecond::~FraSecond` (0x5be560, fra_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fra_second(this: usize) {
    covered!("cx10_2 french second division destroyed");
    drop_stats_league(this, 0x96ac2c);
}

/// The scalar deleting destructor of the French Second Division (`delete_through`).
/// Original: `FraSecond::scalar_deleting_destructor` (0x5be540, fra_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fra_second(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5be560)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_fra_second(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRA_SECOND)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fra_second(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRA_SECOND)(this, flags)
}
