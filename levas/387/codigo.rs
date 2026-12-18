// ---------- fz_f_1: the last three tiny bodies ----------

/// Rule: in the European cups no fixture clash counts.
///
/// `shared_return_zero_ret8(a, b)`: returns 0 and drops its two arguments. Vtable slot 0x60 of the European cups
/// (`counts_for_fixture_clash`).
/// Original: `shared_return_zero_ret8` (0x5839d0, european_cup.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn shared_return_zero_ret8(_this: usize, _a: u32, _b: u32) -> u32 {
    0
}

/// Rule: a default method that reports 0.
///
/// `stub_return_zero_ret4(a)`: returns 0 and drops its argument. Vtable slot 0x64 (the French CFA and others).
/// Original: `stub_return_zero_ret4` (0x5b9430, fra_cfa.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn stub_return_zero_ret4(_this: usize, _a: u32) -> u32 {
    0
}

/// Rule: a friendly keeps no result.
///
/// `Friendly::add_result(fixture, update_stats)`: returns 0 and drops its two arguments.
/// Original: `Friendly::add_result` (0x5c6b60, friendly.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn friendly_add_result(_this: usize, _fixture: usize, _update: u32) -> u32 {
    0
}

// Comparer for `shared_return_zero_ret8`: the original and the copy side by side (the value).
compare_value!(compare_shared_return_zero_ret8, shared_return_zero_ret8, IDX_SHARED_RETURN_ZERO_RET8, (a: u32, b: u32) -> u32);

// Comparer for `stub_return_zero_ret4`: the original and the copy side by side (the value).
compare_value!(compare_stub_return_zero_ret4, stub_return_zero_ret4, IDX_STUB_RETURN_ZERO_RET4, (a: u32) -> u32);

// Comparer for `friendly_add_result`: the original and the copy side by side (the value).
compare_value!(compare_friendly_add_result, friendly_add_result, IDX_FRIENDLY_ADD_RESULT, (fixture: usize, update: u32) -> u32);
