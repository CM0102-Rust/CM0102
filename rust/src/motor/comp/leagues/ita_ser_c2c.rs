use super::*;

/// Destroys the Italian Serie C2/C: the table, the round dates, every stage up to the current one, the stage vector
/// (not tested nor cleared) and the statistics, then League::~League (`drop_stage_league_unchecked` with the vtable
/// 0x96c804).
/// Original: `ItaSerC2c::~ItaSerC2c` (0x65b730, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_c2c(this: usize) {
    covered!("cx12_1 italian serie c2/c destroyed");
    drop_stage_league_unchecked(League(this), 0x96c804);
}

/// The scalar deleting destructor of the Italian Serie C2/C (`delete_through`).
/// Original: `ItaSerC2c::scalar_deleting_destructor` (0x65b710, ita_ser_c2c.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_c2c(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x65b730)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_c2c(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ITA_SER_C2C)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_c2c(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ITA_SER_C2C)(this, flags)
}
