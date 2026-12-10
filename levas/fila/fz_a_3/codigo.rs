// ---------- fz_a_3: the friendly's defaults: importance, schedule and announcement ----------

/// Rule: a match of a competition without its own rule has importance 20.
///
/// `Comp::get_match_importance(fixture, side, out)`: returns 20 in `al` (only the low byte is written) and leaves `out`
/// alone. Slot `comp_vtable::GET_MATCH_IMPORTANCE` of Comp, Friendly, the two France sub-competitions and the two
/// CD-check placeholders; League and Cup override it. The only reader is `get_fixture_match_importance` (0x48e190),
/// called by `record_match_result`, which returns early for friendlies.
/// Original: `Comp::get_match_importance` (0x48c5f0, comp.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn comp_get_match_importance(_this: usize, _fixture: usize, _side: u32, _out: usize) -> u8 {
    20
}

/// Rule: a competition without its own schedule has none.
///
/// `Comp::create_schedule(stage, &rounds, &extra, &league)`: returns null and writes none of the three outputs. Slot
/// `comp_vtable::CREATE_SCHEDULE` of Comp, Friendly, the two France sub-competitions and the two CD-check placeholders;
/// League and Cup override it.
/// Original: `Comp::create_schedule` (0x48c6a0, comp.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn comp_create_schedule(_this: usize, _stage: u32, _rounds: usize, _extra: usize, _league: usize) -> usize {
    0
}

/// Rule: a competition without its own announcements announces nothing.
///
/// `Comp::announce_team_status(a, b, c, d, e)`: returns 0 and touches nothing. Slot
/// `comp_vtable::ANNOUNCE_TEAM_STATUS` of Comp, Friendly, the two France sub-competitions and the two CD-check
/// placeholders; League and Cup override it (and call their own).
/// Original: `Comp::announce_team_status` (0x48c6b0, comp.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn comp_announce_team_status(_this: usize, _a: u32, _b: u32, _c: u32, _d: u32, _e: u32) -> u32 {
    0
}

// Comparer for `comp_get_match_importance`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_match_importance, comp_get_match_importance, %%I0%%, (fixture: usize, side: u32, out: usize) -> u8);

// Comparer for `comp_create_schedule`: the original and the copy side by side (the value).
compare_value!(compare_comp_create_schedule, comp_create_schedule, %%I1%%, (stage: u32, rounds: usize, extra: usize, league: usize) -> usize);

// Comparer for `comp_announce_team_status`: the original and the copy side by side (the value).
compare_value!(compare_comp_announce_team_status, comp_announce_team_status, %%I2%%, (a: u32, b: u32, c: u32, d: u32, e: u32) -> u32);
