use super::*;

/// Rule: the Argentine Premier Division at career creation: discipline rule 3 and, with no saved state, importance 15,
/// two stages (the Apertura and the Clausura), the rules (ArgPrm::set_up_rules 0x405670; 0: the box at line 0x4e), the
/// table (ArgPrm::create_table 0x405540; line 0x55), the fixtures (`exe::league_create_fixtures`; line 0x5b), the
/// statistics (line 0x62), the two half-season stages (ArgPrm::create_stages 0x405950, unchecked), the order
/// (`exe::league_sort_table`(this, 0); line 0x6c), the relegation averages (ArgPrm::init_relegation_averages 0x405ef0)
/// and the predicted positions (`exe::league_set_predicted_positions`). Every box returns this; returns this.
/// Original: `ArgPrm::ArgPrm` (0x404250, arg_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_arg_prm(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    if argentine_league_start(this, year, record, 0x967324, 2) {
        return this.addr();
    }
    covered!("mwf_23 argentine premier new");
    if argentine_league_call(this, 0x405670) == 0 {
        show_error_at(ARG_PRM_FILE, 0x4e);
        return this.addr();
    }
    if argentine_league_call(this, 0x405540) == 0 {
        show_error_at(ARG_PRM_FILE, 0x55);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ARG_PRM_FILE, 0x5b);
        return this.addr();
    }
    if !argentine_league_stats(this) {
        show_error_at(ARG_PRM_FILE, 0x62);
        return this.addr();
    }
    argentine_league_call(this, 0x405950);
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(ARG_PRM_FILE, 0x6c);
        return this.addr();
    }
    argentine_league_call(this, 0x405ef0);
    exe::league_set_predicted_positions(this);
    this.addr()
}

/// Comparer for `construct_arg_prm`.
pub(crate) unsafe extern "thiscall" fn compare_construct_arg_prm(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ARG_PRM);
    compare_argentine_league_ctor("construct_arg_prm", League(this), year, record, 0x967324, 2, || o(this, year, record))
}

/// The fixed part of the Argentine league constructors (thiscall(this, year, record), ret 8): League::League
/// (`exe::new_league`, thiscall, ret 0), the record (+4), the vtable, the year (`league::YEAR`, word) and discipline rule
/// 3 (`discipline_rule::ARGENTINA`); the saved state (`exe::league_load_from_temp_file`(this, 1), thiscall, ret 4).
/// Returns true when it loaded. Otherwise importance 0xf, the main stage, current stage −1 and `stages` stages with their
/// array (`exe::crt_malloc` of 4 × stages, cdecl, unchecked).
pub(crate) unsafe fn argentine_league_start(this: League, year: u32, record: usize, vtable: usize, stages: u32) -> bool {
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), vtable);
    write_u16(this.addr() + league::YEAR, year as u16);
    this.set_discipline_rule(discipline_rule::ARGENTINA);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return true;
    }
    this.set_importance(0xf);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    write_u32(this.addr() + league::STAGE_COUNT, stages);
    this.set_stages(exe::crt_malloc(stages * 4));
    false
}

/// The statistics of a new league (operator new `exe::crt_operator_new` of 0x5ce, cdecl; Comp_Stats::Comp_Stats
/// `exe::new_comp_stats`, push league -> thiscall, ret 4; 0 when out of memory) into `league::COMP_STATS`; false
/// without them.
pub(crate) unsafe fn argentine_league_stats(this: League) -> bool {
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    this.set_comp_stats(s);
    s != 0
}

/// Calls a routine of the league (thiscall, ret 0) and returns its eax.
pub(crate) unsafe fn argentine_league_call(this: League, f: usize) -> u32 {
    let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
    f(this.addr())
}

/// The comparer of the Argentine league constructors: only the original runs (it allocates and reads the save file);
/// checks the return, the vtable, the year, the record, the discipline rule and, for a new league with statistics, the
/// stage count, the stage array and the importance.
pub(crate) unsafe fn compare_argentine_league_ctor(name: &str, this: League, year: u32, record: usize, vtable: usize, stages: u32, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this.addr() && read_usize(this.addr()) == vtable && built_year_ok(this.year() as u16, year as u16) && this.competition().addr() == record
        && this.discipline_rule() == discipline_rule::ARGENTINA;
    if !loaded && this.comp_stats() != 0 {
        ok = ok && this.stage_count() == stages as usize && this.stages() != 0 && this.importance() == 0xf;
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {}, record {:#x}, loaded {}]: returned {:#x}, vtable {:#x}, discipline {}, stages {}, importance {}", name, this.addr(), year as u16,
        record, loaded, r, read_usize(this.addr()), this.discipline_rule(), this.stage_count(), this.importance()));
    r
}

/// The source files of the Argentine leagues' error boxes.
pub(crate) const ARG_PRM_FILE: usize = 0x9873e8;

/// Destroys the Argentine Premier Division (`drop_argentine_league` with the vtable 0x967324).
/// Original: `ArgPrm::~ArgPrm` (0x4044b0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_arg_prm(this: usize) {
    covered!("cx08_1 argentine premier destroyed");
    drop_argentine_league(League(this), 0x967324);
}

/// The scalar deleting destructor of the Argentine Premier Division: `ArgPrm::~ArgPrm` and, with bit 0 of `flags`, the
/// object (`delete_through`).
/// Original: `ArgPrm::scalar_deleting_destructor` (0x404490, arg_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_arg_prm(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x4044b0)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_arg_prm(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ARG_PRM)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_arg_prm(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ARG_PRM)(this, flags)
}

/// The body of the Argentine leagues' destructors (thiscall, ret 0; the SEH frame only covers the base on the exception
/// path): the class vtable back, the table freed (`exe::league_free_table` with 0), the round dates freed and cleared,
/// every stage 0..=`current_stage` (signed, read again each time) destroyed through its virtual 0 with 1, the current
/// stage set to −1 and the stage vector freed (unchecked, and left as it is), the statistics destroyed (left as they
/// are), then League::~League (`exe::drop_league`).
pub(crate) unsafe fn drop_argentine_league(this: League, vtable: usize) {
    write_usize(this.addr(), vtable);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    this.set_current_stage(0xffff_ffff);
    exe::crt_free(this.stages());
    delete_comp_stats(this.comp_stats());
    exe::drop_league(this);
}
