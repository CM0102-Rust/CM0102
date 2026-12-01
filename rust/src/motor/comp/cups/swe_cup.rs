use super::*;

/// Destroys the Swedish Cup (`drop_cup_with_stages`, the club pool freed before the stages).
/// Original: `SweCup::~SweCup` (0x88ce20, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_swe_cup(this: usize) {
    drop_cup_with_stages(this, 0x970044, ClubListFree::BeforeStages);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_swe_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_SWE_CUP)(this)
}

/// The scalar deleting destructor of the Swedish Cup: `SweCup::~SweCup` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `SweCup::scalar_deleting_destructor` (0x88ce00, swe_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_swe_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x88ce20)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_swe_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_SWE_CUP)(this, flags)
}
