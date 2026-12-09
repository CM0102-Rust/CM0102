use super::*;

/// Constructs the Croatia transfer rules (rule 5): one window, from 1 June to 30 March.
///
/// `CROATIA_RULES::CROATIA_RULES`; SEH frame only for the `new`, no destructor on the normal path: the transfer rules
/// of Croatia (rule 5): the base (`exe::new_transfer_rules`), the vtable 0x969394, 1 window from `CROATIA_TRANSFER_WINDOWS`. Returns the
/// object.
/// Original: `CROATIA_RULES::CROATIA_RULES` (0x518500, croatia_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_croatia_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("cqm_1 croatia");
    construct_nation_rules(this, [a1, a2, a3, a4, a5], 0x969394, 1, &CROATIA_TRANSFER_WINDOWS, 0x9b5570, 0x4e);
    this
}

/// Croatia's squad limits of a match: four foreign players (byte +0) in every competition.
///
/// `CROATIA_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +0 [inference: the
/// foreign limit] 4. The fixture is not read.
/// Original: `CROATIA_RULES::fill_squad_restrictions` (0x518620, croatia_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn croatia_rules_fill_squad_restrictions(_this: usize, _fixture: usize, out: usize) {
    covered!("sx21_10 croatia squad limits");
    fill_squad_restrictions_with(out, &[(0, 4)]); // sx21_10: four foreign players in Croatia
}

/// Comparer for `croatia_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_croatia_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_CROATIA_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("croatia_rules_fill_squad_restrictions", o, croatia_rules_fill_squad_restrictions, this, fixture, out);
}
