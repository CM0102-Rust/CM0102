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
