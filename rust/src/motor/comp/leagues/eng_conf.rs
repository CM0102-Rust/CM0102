use super::*;

/// Destroys the Football Conference (`drop_group_cup` without an entrant list).
/// Original: `EngConf::~EngConf` (0x56dda0, eng_conf.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_eng_conf(this: usize) {
    drop_group_cup(this, 0x969a74, false);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_eng_conf(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ENG_CONF)(this)
}

/// The scalar deleting destructor of the Football Conference: `EngConf::~EngConf` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `EngConf::scalar_deleting_destructor` (0x56dd80, eng_conf.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_eng_conf(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x56dda0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_eng_conf(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ENG_CONF)(this, flags)
}
