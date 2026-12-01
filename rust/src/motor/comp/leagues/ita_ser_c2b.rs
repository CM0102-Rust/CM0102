use super::*;

/// Destroys the Italian Serie C2/B (`drop_stage_league_unchecked` with the vtable 0x96c750).
/// Original: `ItaSerC2b::~ItaSerC2b` (0x6575a0, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_c2b(this: usize) {
    drop_stage_league_unchecked(League(this), 0x96c750);
}

/// The scalar deleting destructor of the Italian Serie C2/B (`delete_through`).
/// Original: `ItaSerC2b::scalar_deleting_destructor` (0x657580, ita_ser_c2b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_c2b(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x6575a0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_c2b(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ITA_SER_C2B)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_c2b(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ITA_SER_C2B)(this, flags)
}
