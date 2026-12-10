// ---------- fz_a_6: the table layout of the competition history ----------

/// Rule: the default table layout of a competition is 2.
///
/// `Comp::get_table_layout_type()`: returns 2 in `al` (only the low byte is written). Slot 0x50 of 182 competition
/// vtables; the competition history screens read it to add the Winners tab and choose its columns.
/// Original: `Comp::get_table_layout_type` (0x48e180, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn comp_get_table_layout_type(_this: usize) -> u8 {
    2
}

/// Rule: the Australian NSL, the Olympics and the World Cup use table layout 3.
///
/// `AusNsl::get_table_layout_type()`: returns 3 in `al` (only the low byte is written), so the history screens use a
/// column set unlike the Comp default of 2. Slot 0x50 of the vtables of the Australian NSL, the Olympics and the World
/// Cup.
/// Original: `AusNsl::get_table_layout_type` (0x4110b0, aus_nsl.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn aus_nsl_get_table_layout_type(_this: usize) -> u8 {
    3
}

// Comparer for `comp_get_table_layout_type`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_table_layout_type, comp_get_table_layout_type, %%I0%%, () -> u8);

// Comparer for `aus_nsl_get_table_layout_type`: the original and the copy side by side (the value).
compare_value!(compare_aus_nsl_get_table_layout_type, aus_nsl_get_table_layout_type, %%I1%%, () -> u8);
