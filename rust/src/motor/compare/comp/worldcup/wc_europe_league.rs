use super::*;

// The comparers of the routines in ../comp/worldcup/wc_europe_league.rs.

/// Comparer for `wc_europe_league_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_wc_europe_league_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_WC_EUROPE_LEAGUE_SET_UP_RULES as u32);
    check_qualifier_rules("wc_europe_league_set_up_rules", this, &EUROPE_RULE_FIELDS, (0x19, 2, 5), 0, || o(this))
}

