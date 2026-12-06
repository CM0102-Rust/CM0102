use super::*;

/// Destroys the German Regional League (`drop_stats_league` with the vtable 0x96b250).
/// Original: `GerRegional::~GerRegional` (0x5dce30, ger_regional.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ger_regional(this: usize) {
    drop_stats_league(this, 0x96b250);
}

/// The scalar deleting destructor of the German Regional League (`delete_through`).
/// Original: `GerRegional::scalar_deleting_destructor` (0x5dce10, ger_regional.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ger_regional(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5dce30)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ger_regional(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_GER_REGIONAL)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ger_regional(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_GER_REGIONAL)(this, flags)
}

/// Stores a club's three progress codes in its statistics entry (`store_club_progress`) as odd values: each code c
/// becomes 2c − 1 (byte arithmetic), the two Regional sections sharing one table of positions.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14), the
/// codes are bytes; the stage is not read.
/// Original: `GerRegional::set_club_progress` (0x5de2a0, ger_regional.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ger_regional_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let odd = |c: u32| (c as u8).wrapping_mul(2).wrapping_sub(1);
    store_club_progress(this, club, odd(current), odd(best), odd(worst));
}

pub(crate) unsafe extern "thiscall" fn compare_ger_regional_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_GER_REGIONAL_SET_CLUB_PROGRESS);
    compare_club_progress("ger_regional_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ger_regional_set_club_progress(this, club, stage, current, best, worst));
}
