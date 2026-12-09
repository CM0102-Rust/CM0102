use super::*;

/// Constructs the Poland transfer rules (rule 18): one window, from 1 July to 20 February;
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` = 5 (base default 50) [inference: the foreign player limit];
/// `transfer_rules::NON_EU_PLAYER_LIMIT` = 5 (default 30). Ret 0x14, `POLAND_RULES::POLAND_RULES`; SEH frame only for
/// the `new`, no destructor on the normal path: the base (`exe::new_transfer_rules`), vtable 0x96e61c, 1 window from
/// `POLAND_TRANSFER_WINDOWS`; `transfer_rules::FOREIGN_PLAYER_LIMIT` = 5 (the base default is 50) [inference: the
/// foreign player limit]; `transfer_rules::NON_EU_PLAYER_LIMIT` = 5 (the default is 30). Returns the object.
/// Original: `POLAND_RULES::POLAND_RULES` (0x7cd830, poland_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_poland_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("cqm_3 poland");
    construct_nation_rules(this, [a1, a2, a3, a4, a5], 0x96e61c, 1, &POLAND_TRANSFER_WINDOWS, 0xa786b8, 0x51);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 5);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 5);
    this
}

/// Poland's squad limits of a match: five foreign players (byte +2) in every competition.
///
/// `POLAND_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +2 [inference: the
/// foreign limit in the match squad] 5. The fixture is not read.
/// Original: `POLAND_RULES::fill_squad_restrictions` (0x7cd960, poland_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn poland_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_10 poland squad limits");
    fill_squad_restrictions_with(out, &[(2, 5)]); // sx21_10: five foreign players in Poland
}

/// Comparer for `poland_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_poland_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POLAND_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("poland_rules_fill_squad_restrictions", o, poland_rules_fill_squad_restrictions, this, fixture, out);
}
