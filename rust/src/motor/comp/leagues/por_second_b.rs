use super::*;

/// Destroys the Portuguese Second Division B (`drop_stats_league` with the vtable 0x96e858).
/// Original: `PorSecondB::~PorSecondB` (0x7d1b80, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_por_second_b(this: usize) {
    drop_stats_league(this, 0x96e858);
}

/// The scalar deleting destructor of the Portuguese Second Division B (`delete_through`).
/// Original: `PorSecondB::scalar_deleting_destructor` (0x7d1b60, por_second_b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_por_second_b(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7d1b80)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_por_second_b(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_POR_SECOND_B)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_por_second_b(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_POR_SECOND_B)(this, flags)
}
