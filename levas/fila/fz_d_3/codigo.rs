// ---------- fz_d_3: three out-of-line contract accessors of game.cpp (read by the staff profile's Transfer tab) ----------

/// The contract's playing-time mood (`contract::HAPPINESS`, a signed byte, returned in AL).
///
/// An out-of-line accessor of game.cpp (`mov al, [ecx+0x3d]; ret`), called by the staff profile's Transfer tab
/// (0x87dd80, in the original) and by the daily person pass (0x5ce2d0, already in Rust, which reads the field itself).
/// Original: `contract_get_playing_time_mood` (0x5d5a30, game.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn contract_get_playing_time_mood(this: usize) -> u8 {
    Contract(this).happiness() as u8
}

/// The contract's rotation complaints byte (`contract::UNHAPPY_FLAG`, signed, returned in AL).
///
/// An out-of-line accessor of game.cpp (`mov al, [ecx+0x3e]; ret`), with the same callers as
/// `contract_get_playing_time_mood`.
/// Original: `contract_get_rotation_complaints` (0x5d5a40, game.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn contract_get_rotation_complaints(this: usize) -> u8 {
    Contract(this).unhappy_flag() as u8
}

/// The contract's grievance and transfer status bits (`contract::GRIEVANCES`, the whole dword).
///
/// An out-of-line accessor of game.cpp (`mov eax, [ecx+0x45]; ret`), called by the staff profile's Transfer tab
/// (0x87dd80, in the original; 40 sites) and by the daily person pass (0x5ce2d0, already in Rust).
/// Original: `contract_get_status_flags` (0x5d5a50, game.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn contract_get_status_flags(this: usize) -> u32 {
    Contract(this).grievances()
}

compare_value!(compare_contract_get_playing_time_mood, contract_get_playing_time_mood, %%I0%%, () -> u8);
compare_value!(compare_contract_get_rotation_complaints, contract_get_rotation_complaints, %%I1%%, () -> u8);
compare_value!(compare_contract_get_status_flags, contract_get_status_flags, %%I2%%, () -> u32);
