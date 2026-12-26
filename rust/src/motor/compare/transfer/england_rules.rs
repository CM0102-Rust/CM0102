use super::*;

// The comparers of the routines in ../transfer/england_rules.rs.

/// Comparer for `construct_england_rules`.
pub(crate) unsafe extern "thiscall" fn compare_construct_england_rules(this: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_CONSTRUCT_ENGLAND_RULES as u32);
    let mut r = 0u32;
    compare_transfer_rules_ctor("construct_england_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_england_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Comparer for `england_rules_can_loan_player`.
pub(crate) unsafe extern "thiscall" fn compare_england_rules_can_loan_player(this: u32, club: u32, player: u32, msg: u32, reason: *mut u16) -> u32 {
    england_rules_compare_can_loan(original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, *mut u16) -> u32>(IDX_ENGLAND_RULES_CAN_LOAN_PLAYER as u32), england_rules_can_loan_player, "england_rules_can_loan_player", this, club, player, msg, reason)
}

/// Comparador: lado a lado no byte da conta do clube da oferta.
pub(crate) unsafe extern "thiscall" fn compare_record_loan(this: u32, offer: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_RECORD_LOAN as u32);
    let club = read_usize(G_CLUB_TABLE).wrapping_add(read_usize(offer + 8).wrapping_mul(club::SIZE));
    let regions = [(season_loans_entry(Club(club)), 1u32)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, offer), || record_loan(this, offer));
    SCOREBOARD.record(igual, || format!("record_loan(offer {:#x}) original={:x?} rust={:x?}", offer, mo, mr));
}

/// Comparer for `england_rules_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_england_rules_daily_update(this: u32, data: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_ENGLAND_RULES_DAILY_UPDATE as u32);
    let mut d = [0u8; 8];
    let r = exe::date_date_549f70((d.as_mut_ptr() as u32) as u32 as *mut [u16; 4], (0x14) as i32 as u32, (5) as i32 as u32, 0x7ce, (-1) as i32 as u32);
    if read_i16(data) != read_i16(r) {
        o(this, data);
        return;
    }
    let n = (read_usize(G_CLUB_COUNT) as i32).max(0) as u32;
    let regions = [(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SEASON_LOAN_COUNTS), n * 16)];
    let (_, _, igual, _, _) = crate::comparison::side_by_side(&regions, || o(this, data), || england_rules_daily_update(this, data));
    SCOREBOARD.record(igual, || format!("england_rules_daily_update(rules {:#x}) table diverge", this));
}

/// Comparer for `england_rules_get_loan_period`.
pub(crate) unsafe extern "thiscall" fn compare_england_rules_get_loan_period(this: u32, club: u32, a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, player: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, *mut i8, *mut i16, *mut i8, *mut i16, u32)>(IDX_ENGLAND_RULES_GET_LOAN_PERIOD as u32);
    let regions = [(start_month as u32, 1u32), (start_year as u32, 2), (end_month as u32, 1), (end_year as u32, 2), (G_CONTRACT_LOOKUP_RESULT, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, a2, start_month, start_year, end_month, end_year, player), || england_rules_get_loan_period(this, club, a2, start_month, start_year, end_month, end_year, player));
    SCOREBOARD.record(igual, || format!("england_rules_get_loan_period(rules {:#x}, club {:#x}, player {:#x}) original={:x?} rust={:x?}", this, club, player, mo, mr));
}
