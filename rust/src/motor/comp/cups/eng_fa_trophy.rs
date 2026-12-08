use super::*;

/// The rounds of the FA Trophy and the Charity Shield (the same virtual): a prize fund of 300,000 and the round table
/// (`set_up_prize_rounds`). Returns 1.
/// Original: `EngFaTrophy::set_up_rounds` (0x571650, eng_fa_trophy.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_fa_trophy_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_4 cup rounds with a 300,000 prize fund");
    set_up_prize_rounds(Cup(this), 300_000)
}

pub(crate) unsafe extern "thiscall" fn compare_eng_fa_trophy_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_ENG_FA_TROPHY_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("eng_fa_trophy_set_up_rounds", Cup(this), || o(this), || eng_fa_trophy_set_up_rounds(this))
}

/// The body of the cups' `set_up_rounds` (virtual `comp_vtable::SET_UP_RULES`) that only set the prize fund: the prize
/// fund (`cup::PRIZE_FUND`) first, then the round table of stage −1 built through the class's own virtual
/// `comp_vtable::CREATE_SCHEDULE` into `cup::ROUND_TABLE` (`build_cup_round_table_by_vtable`; the table is not
/// checked). The bench is not touched. Returns 1.
pub(crate) unsafe fn set_up_prize_rounds(this: Cup, prize: i32) -> i32 {
    this.set_prize_fund(prize);
    build_cup_round_table_by_vtable(this);
    1
}

/// Comparer of the `set_up_rounds` that build the round table: side by side over the prize fund, the stage label and
/// round count (the two words the virtual writes) and the bench bytes, the returns and the bytes the round tables
/// write (`eng_cc_cup_written_round_bytes`); the copy's table is freed and the original's kept.
pub(crate) unsafe fn compare_set_up_prize_rounds(name: &str, this: Cup, original: impl FnOnce() -> i32, copy: impl FnOnce() -> i32) -> i32 {
    let (to, tr) = (core::cell::Cell::new(0usize), core::cell::Cell::new(0usize));
    let before = this.round_table();
    // the generator too: FraSuper::create_round_table (0x5bf5d0) draws the venue (utils_random(6)) outside 2001, so both
    // runs start from the same state and the game goes on with the original's (batch 376); and the round count, so the
    // tables are compared over the original's
    let g = crate::rng::STATE_REGIONS;
    let regions = [(this.addr() + cup::PRIZE_FUND, 4usize), (this.addr() + cup::STAGE_LABEL, 4), (this.addr() + cup::SUBSTITUTES_NAMED, 2),
        (this.addr() + cup::ROUND_COUNT, 2), g[0], g[1]];
    let (a, b, same, _, _) = crate::comparison::side_by_side(&regions, || {
        let r = original();
        to.set(this.round_table());
        this.set_round_table(before);
        r
    }, || {
        let r = crate::rng::without_counting(copy);
        tr.set(this.round_table());
        this.set_round_table(to.get());
        r
    });
    let (to, tr) = (to.get(), tr.get());
    let n = this.round_count();
    let table = if to != 0 && tr != 0 { eng_cc_cup_written_round_bytes(to, n) == eng_cc_cup_written_round_bytes(tr, n) } else { to == 0 && tr == 0 };
    if tr != 0 && tr != to {
        exe::crt_free(tr);
    }
    SCOREBOARD.record(same && a == b && table, || format!("{}({:#x}) returned {} x {} memory {} table {}", name, this.addr(), a, b, same, table));
    a
}

/// Destroys the FA Trophy (`drop_national_cup`).
/// Original: `EngFaTrophy::~EngFaTrophy` (0x570df0, eng_fa_trophy.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_eng_fa_trophy(this: usize) {
    drop_national_cup(this, 0x969bc8);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_eng_fa_trophy(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ENG_FA_TROPHY)(this)
}

/// The scalar deleting destructor of the FA Trophy: `EngFaTrophy::~EngFaTrophy` (0x570df0),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `EngFaTrophy::scalar_deleting_destructor` (0x570dd0, eng_fa_trophy.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_eng_fa_trophy(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x570df0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_eng_fa_trophy(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ENG_FA_TROPHY)(this, flags)
}
