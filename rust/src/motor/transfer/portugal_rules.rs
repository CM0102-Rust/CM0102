use super::*;

/// the Portugal rule (19): two windows, from 1 June to 1 September; from 15 December to 15 January
/// Original: `PORTUGAL_RULES::init_transfer_windows` (0x7d3df0, portugal_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn portugal_rules_init_transfer_windows(this: usize) {
    covered!("cqn_1 portugal");
    set_transfer_windows(this, 2, &PORTUGAL_TRANSFER_WINDOWS, 0xa78844, 0x4f);
}

/// Builds Portugal's transfer rules: two windows, the base limits.
///
/// `PORTUGAL_RULES::PORTUGAL_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96e9c0 and the two windows (`portugal_rules_init_transfer_windows`). Returns the object.
/// Original: `PORTUGAL_RULES::PORTUGAL_RULES` (0x7d3d80, portugal_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_portugal_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_8 portugal rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96e9c0, portugal_rules_init_transfer_windows); // sx21_8: the Portugal vtable
    this
}

/// Comparer for `construct_portugal_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_portugal_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_PORTUGAL_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_portugal_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_portugal_rules(s, a1, a2, a3, a4, a5);
    });
    r
}
