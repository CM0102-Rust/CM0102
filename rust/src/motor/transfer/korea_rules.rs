use super::*;

/// Constructs the South Korea transfer rules (rule 27): one window, from 25 November (moved to the Sunday [inference])
/// to 25 July; +0x13 = 7 (base default 50) [inference: the foreign limit].
///
/// `KOREA_RULES::KOREA_RULES`; SEH frame only for the `new`, no destructor on the normal path: the transfer rules of
/// South Korea (rule 27): the base (`exe::new_transfer_rules`), the vtable 0x96cfec, 1 window from `SOUTH_KOREA_TRANSFER_WINDOWS`; +0x13
/// = 7 (the base default is 50) [inference: the foreign player limit]. Returns the object.
/// Original: `KOREA_RULES::KOREA_RULES` (0x66e630, korea_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_korea_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("cqn_1 korea");
    construct_nation_rules(this, [a1, a2, a3, a4, a5], 0x96cfec, 1, &SOUTH_KOREA_TRANSFER_WINDOWS, 0x9eb20c, 0x51);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 7);
    this
}

/// South Korea's squad limits of a match: three foreign players (byte +0) in every competition.
///
/// `KOREA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +0 [inference: the foreign
/// limit] 3. The fixture is not read.
/// Original: `KOREA_RULES::fill_squad_restrictions` (0x66e750, korea_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn korea_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_15 korea squad limits");
    fill_squad_restrictions_with(out, &[(0, 3)]); // sx21_15: three foreign players in South Korea
}

/// Comparer for `korea_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_korea_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_KOREA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("korea_rules_fill_squad_restrictions", o, korea_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a South Korean match: the base rules, unchanged.
///
/// `KOREA_RULES::get_ineligibility_code(player, fixture)`: passes both straight to the base answer
/// (`base_ineligibility_code`) and returns its code.
/// Original: `KOREA_RULES::get_ineligibility_code` (0x66e770, korea_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn korea_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    covered!("sx21_15 korea eligibility");
    base_ineligibility_code(this, player, fixture) // sx21_15: the base answer
}

/// Comparer for `korea_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_korea_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_KOREA_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("korea_rules_get_ineligibility_code", o, korea_rules_get_ineligibility_code, this, player, fixture)
}
