use super::*;

/// Constructs the USA transfer rules (rule 25): one window, from 7 January (moved to the Wednesday [inference]) to 15
/// August; +0x13 = 4 (default 50) [inference: the foreign squad limit].
///
/// `USA_RULES::USA_RULES`; SEH frame only for the `new`, no destructor on the normal path: the transfer rules of the
/// USA (rule 25): the base (`exe::new_transfer_rules`), the vtable 0x970a38, 1 window from `USA_TRANSFER_WINDOWS` and +0x13 = 4 (the
/// base default is 50) [inference: the foreign player limit]. Returns the object.
/// Original: `USA_RULES::USA_RULES` (0x90b940, usa_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_usa_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("cqk_1 usa");
    construct_nation_rules(this, [a1, a2, a3, a4, a5], 0x970a38, 1, &USA_TRANSFER_WINDOWS, 0xaa211c, 0x54);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 4);
    this
}

/// The USA's squad limits of a match: four foreign players (byte +2), except in the MLS All-Star game.
///
/// `USA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and, with a fixture whose `comp_id()`
/// is not `KEY_CLUB_COMP_AMERICAN_MLS_ALL_STARS`, byte +2 [inference: the foreign limit in the match squad] 4.
/// Original: `USA_RULES::fill_squad_restrictions` (0x90ba60, usa_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn usa_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_12 usa squad limits");
    fill_squad_restrictions_with(out, &[]);
    if fixture != 0 && Fixture(fixture).comp_id() as u32 != read_u32(KEY_CLUB_COMP_AMERICAN_MLS_ALL_STARS) {
        write_u8(out + 2, 4); // sx21_12: four foreign players in the USA
    }
}

/// Comparer for `usa_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_usa_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_USA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("usa_rules_fill_squad_restrictions", o, usa_rules_fill_squad_restrictions, this, fixture, out);
}
