// ---------- fz_a_8: the shared return-zero: the season reset test and the kit test ----------

/// Rule: a shared body that returns 0.
///
/// `shared_return_zero()`: returns 0 in `eax` and pops nothing (so it serves thiscall slots with no arguments and cdecl
/// calls alike). Slot 0x2c of 183 competition vtables: the season reset test that `game_season_update_pass` (0x5d5ae0)
/// asks of every competition before its season update (non-zero: the competition is skipped), also read by
/// `update_transfer_window_news` (0x8c6bc0); and called cdecl with the two colours of each kit by the kit choice
/// (`kit`, 0x6d47e0), where non-zero would call `shared_return_one` on them (which changes nothing).
/// Original: `shared_return_zero` (0x48ce70, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn comp_shared_return_zero(_this: usize) -> u32 {
    covered!("fz_a_8 shared zero");
    0 // fz_a_8: the shared zero
}

// Comparer for `comp_shared_return_zero`: the original and the copy side by side (the value).
compare_value!(compare_comp_shared_return_zero, comp_shared_return_zero, %%I0%%, () -> u32);
