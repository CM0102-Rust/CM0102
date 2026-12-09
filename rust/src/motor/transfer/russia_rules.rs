use super::*;

/// the Russia rule (20): two windows, from 15 December to 24 March (moved to the Thursday [inference]); from 28 June
/// (moved to the Tuesday [inference]) to 4 August
/// Original: `RUSSIA_RULES::init_transfer_windows` (0x7ec7e0, russia_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn russia_rules_init_transfer_windows(this: usize) {
    covered!("cqn_2 russia");
    set_transfer_windows(this, 2, &RUSSIA_TRANSFER_WINDOWS, 0xa7ad38, 0x4d);
}

/// Returns the loan period of the rules whose loan starts three months ahead: from today's month + 3 to the season end
/// month of the club's nation.
///
/// `RUSSIA_RULES::get_loan_period(club, a2, start_month, start_year, end_month, end_year, player)`, the vtable slot
/// `transfer_rules_vtable::GET_LOAN_PERIOD` of Brazil, Poland and Russia, from `transfer_manager_get_loan_period` with
/// the borrowing club's nation. The start is today's month (`exe::date_get_month` of `G_CURRENT_DATE`) + 3 of this year
/// (`G_CURRENT_DATE_YEAR`), past December 12 months back and a year on; the end month is the season end month of the
/// club's nation (`exe::contract_manager_season_end_month`); the start month (signed) below it: the end year is the start
/// year, otherwise today's year + 1. A defect of the original: when the start wraps into next year (October to
/// December) and the season ends in an earlier month (January or February), the end lands before the start (the
/// Northern Irish copy of this routine clamps it). `a2` and `player` are not read.
/// Original: `RUSSIA_RULES::get_loan_period` (0x7ec8e0, russia_rules.cpp, thiscall, ret 0x1c).
pub(crate) unsafe extern "thiscall" fn russia_rules_get_loan_period(_this: usize, club: usize, _a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, _player: usize) {
    *start_month = (exe::date_get_month(G_CURRENT_DATE) as i8).wrapping_add(3); // mkc3: Russia, three months ahead
    *start_year = read_i16(G_CURRENT_DATE_YEAR);
    if *start_month > 0xb {
        *start_month = (*start_month).wrapping_sub(0xc);
        *start_year = (*start_year).wrapping_add(1);
    }
    let end = exe::contract_manager_season_end_month(read_usize(G_CONTRACT_MANAGER), club) as i8;
    *end_month = end;
    covered!("mkc_3 russia period");
    *end_year = if *start_month < end { *start_year } else { read_i16(G_CURRENT_DATE_YEAR).wrapping_add(1) };
}

pub(crate) unsafe extern "thiscall" fn compare_russia_rules_get_loan_period(this: usize, club: usize, a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, player: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, *mut i8, *mut i16, *mut i8, *mut i16, usize)>(IDX_RUSSIA_RULES_GET_LOAN_PERIOD);
    nation_rules_compare_loan_period(o, russia_rules_get_loan_period, "russia_rules_get_loan_period", this, club, a2, start_month, start_year, end_month, end_year, player)
}

/// Side-by-side comparer of a nation's `get_loan_period`: the four outputs.
pub(crate) unsafe fn nation_rules_compare_loan_period(o: unsafe extern "thiscall" fn(usize, usize, u32, *mut i8, *mut i16, *mut i8, *mut i16, usize), r: unsafe extern "thiscall" fn(usize, usize, u32, *mut i8, *mut i16, *mut i8, *mut i16, usize), name: &str, this: usize, club: usize, a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, player: usize) {
    let regions = [(start_month as usize, 1usize), (start_year as usize, 2), (end_month as usize, 1), (end_year as usize, 2)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, a2, start_month, start_year, end_month, end_year, player), || r(this, club, a2, start_month, start_year, end_month, end_year, player));
    SCOREBOARD.record(equal, || format!("{}(rules {:#x}, club {:#x}) original={:x?} rust={:x?}", name, this, club, mo, mr));
}

/// Builds Russia's transfer rules: two windows, the base limits.
///
/// `RUSSIA_RULES::RUSSIA_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments (`construct_country_rules`), the vtable 0x96f340 and the two windows (`russia_rules_init_transfer_windows`).
/// Returns the object.
/// Original: `RUSSIA_RULES::RUSSIA_RULES` (0x7ec770, russia_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_russia_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_9 russia rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96f340, russia_rules_init_transfer_windows); // sx21_9: the Russia vtable
    this
}

/// Comparer for `construct_russia_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_russia_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_RUSSIA_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_russia_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_russia_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Russia's squad limits of a match: three foreign players (byte +2) in the Russian First Division, no limit elsewhere.
///
/// `RUSSIA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and, with a fixture whose
/// `comp_id()` is `KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION`, byte +2 [inference: the foreign limit in the match squad] 3.
/// Original: `RUSSIA_RULES::fill_squad_restrictions` (0x7ec950, russia_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn russia_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_11 russia squad limits");
    fill_squad_restrictions_with(out, &[]);
    if fixture != 0 && Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION) {
        write_u8(out + 2, 3); // sx21_11: three foreign players in the Russian top flight
    }
}

/// Comparer for `russia_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_russia_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RUSSIA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("russia_rules_fill_squad_restrictions", o, russia_rules_fill_squad_restrictions, this, fixture, out);
}
