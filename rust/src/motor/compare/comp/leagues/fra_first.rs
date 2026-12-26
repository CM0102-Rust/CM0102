use super::*;

// The comparers of the routines in ../comp/leagues/fra_first.rs.

/// Comparer for `construct_fra_first`.
pub(crate) unsafe extern "thiscall" fn compare_construct_fra_first(this: u32, year: u32, record: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_FRA_FIRST as u32);
    let loaded = league_will_load_saved_state(record);
    let r = o(this.addr(), year, record);
    let marker = |m: League, vt: u32, g: u32| m.is_null() || (read_usize(m.addr()) == vt && m.competition().addr() == comp_record_of_key(g) && m.discipline_rule() == discipline_rule::NONE);
    let mut ok = r == this.addr() && read_usize(this.addr()) == 0x96aa24 && built_year_ok(this.year() as u16, year as u16)
        && this.competition().addr() == record && this.discipline_rule() == discipline_rule::FRANCE
        && marker(League(read_usize(this.addr() + fra_first::CFA_MARKER)), 0x96a994, KEY_CLUB_COMP_FRENCH_CFA) && marker(League(read_usize(this.addr() + fra_first::LOWER_MARKER)), 0x96a904, KEY_CLUB_COMP_FRENCH_LOWER_DIVISION);
    if this.stage_index() == stage_index::MAIN && this.comp_stats() != 0 && !loaded {
        ok = ok && this.stage_count() == 0 && this.stages() == 0;
    }
    SCOREBOARD.record(ok, || format!("construct_fra_first({:#x}): returned {:#x}, vtable {:#x}, +0xee = {:#x}, +0xf2 = {:#x}, +8 = {:#x}", this.addr(), r, read_usize(this.addr()), read_usize(this.addr() + fra_first::CFA_MARKER), read_usize(this.addr() + fra_first::LOWER_MARKER), this.comp_stats()));
    r
}

/// Comparer for `stub_return_one_ret8`.
pub(crate) unsafe extern "thiscall" fn compare_stub_return_one_ret8(this: u32, a: u32, b: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_STUB_RETURN_ONE_RET8 as u32)(this, a, b);
    let n = stub_return_one_ret8(this, a, b);
    SCOREBOARD.record(r == n, || format!("stub_return_one_ret8: original={} rust={}", r, n));
    r
}

/// Comparer for `stub_return_one_ret4`.
pub(crate) unsafe extern "thiscall" fn compare_stub_return_one_ret4(this: u32, a: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_STUB_RETURN_ONE_RET4 as u32)(this, a);
    let n = stub_return_one_ret4(this, a);
    SCOREBOARD.record(r == n, || format!("stub_return_one_ret4: original={} rust={}", r, n));
    r
}

/// Comparer for `fra_first_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_fra_first_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FRA_FIRST_SET_UP_RULES as u32);
    fra_first_compare_league_rules("fra_first_set_up_rules", League(this), fra_first_first_division_rules(this), || o(this), || fra_first_set_up_rules(this))
}

/// Comparer for `fra_first_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_fra_first_create_table(this: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FRA_FIRST_CREATE_TABLE as u32);
    let n: i16 = if (this.year() as u16) == 0x7d1 { 0x12 } else { 0x14 };
    fra_first_compare_league_table("fra_first_create_table", this, n, KEY_CLUB_COMP_FRENCH_FIRST_DIVISION, Some(0x30d40), || o(this.addr()))
}

/// Comparer for `fra_first_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_fra_first_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_FRA_FIRST_CREATE_SCHEDULE as u32);
    compare_cfa_schedule("fra_first_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| fra_first_create_schedule(this, stage, r, e, l))
}
