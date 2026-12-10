// ---------- fz_b_1: the Date word getters and the shared empty body (club_records.cpp, Fine.cpp) ----------

/// Returns the day of the year of a date (0 = January 1st): the word at +0 of the 8-byte `Date`.
///
/// `Date::get_day()`: `mov ax, [ecx]; ret`. Only ax is written; the high word of eax is whatever the caller left in it
/// (the copy returns it as 0). Its only callers, the record news writers of club_records.cpp and comp_screens.cpp,
/// pass it on as a `short` (Match_Stats::fixture_entry_matches), so the high word is never read.
/// Original: `Date::get_day` (0x450a70, club_records.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn date_get_day(this: *const GameDate) -> u32 {
    covered!("fz_b_1 day of the year");
    (*this).day as u16 as u32 // fz_b_1: the day word
}

/// Returns the year of a date: the word at +2 of the 8-byte `Date`.
///
/// `Date::get_year()`: `mov ax, [ecx+2]; ret`. Only ax is written; the high word of eax is the caller's (0 in the
/// copy), never read by the callers (the same two record news writers, which pass it on as a `short`).
/// Original: `Date::get_year` (0x450a80, club_records.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn date_get_year(this: *const GameDate) -> u32 {
    covered!("fz_b_1 year");
    (*this).year as u32 // fz_b_1: the year word
}

/// Does nothing: the shared empty body (`ret` with no stack cleanup) the compiler folded every empty method into.
///
/// Many virtual slots, empty destructors and direct calls land here, all with no stack arguments for the callee to
/// pop (callers that push arguments are cdecl and pop them themselves). Registers are left as they came: eax keeps
/// the caller's value, which the callers never read as a result.
/// Original: `shared_noop_ret0_5a8f60` (0x5a8f60, Fine.cpp, cdecl/thiscall with no stack arguments, ret 0).
pub(crate) unsafe extern "C" fn shared_noop_ret0_5a8f60() {
    covered!("fz_b_1 empty body");
}

/// Comparer for `date_get_day`: the low word, side by side (the high word of the original's eax is the caller's).
pub(crate) unsafe extern "thiscall" fn compare_date_get_day(this: *const GameDate) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(*const GameDate) -> u32>(%%I0%%)(this);
    let n = date_get_day(this);
    SCOREBOARD.record(r as u16 == n as u16, || format!("date_get_day({:?}) original {:#x} rust {:#x}", *this, r as u16, n as u16));
    r
}

/// Comparer for `date_get_year`: the low word, side by side.
pub(crate) unsafe extern "thiscall" fn compare_date_get_year(this: *const GameDate) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(*const GameDate) -> u32>(%%I1%%)(this);
    let n = date_get_year(this);
    SCOREBOARD.record(r as u16 == n as u16, || format!("date_get_year({:?}) original {:#x} rust {:#x}", *this, r as u16, n as u16));
    r
}

/// Comparer for `shared_noop_ret0_5a8f60`: the original only (nothing to compare).
pub(crate) unsafe extern "C" fn compare_shared_noop_ret0_5a8f60() {
    original_fn::<unsafe extern "C" fn()>(%%I2%%)()
}
