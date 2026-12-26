use super::*;

// The comparers of the routines in ../comp/leagues/ita_ser_c2a.rs.

/// Comparer for `ita_ser_c2a_update_staff_records_for_status`.
///
/// Comparer of `ita_ser_c2a_update_staff_records_for_status`: the records go to the people's history and change reputations and morale (they cannot run
/// twice), so only the original routine runs.
///
/// The plan, made beforehand, in stages 0 and 1: the club's first row with status 1, 2 or 0xff decides the +0x37 that
/// the routine writes (stage 0: 0 with 1, 0xfe with 2/0xff; stage 1: 0xfe with 1, 3 with 2/0xff); afterwards the row
/// must be like that. In the league it only records: return value 0.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_update_staff_records_for_status(this: u32, club: u32, status: u32, stage: u32, a4: u32, game: u32, a6: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_ITA_SER_C2A_UPDATE_STAFF_RECORDS_FOR_STATUS as u32);
    let (s, f) = (status as u8, stage as u8);
    let mut plan: Option<(u32, u8)> = None;
    if f <= 1 {
        let n = this.club_count() as i32;
        for i in 0..n.max(0) as u32 {
            let l = this.table() + i * league_table_row::SIZE;
            if read_usize(l) == club && (s == 1 || s == 2 || s == 0xff) {
                plan = Some((l, match (f, s) {
                    (0, 1) => 0,
                    (0, _) => 0xfe,
                    (_, 1) => 0xfe,
                    _ => 3,
                }));
                break;
            }
        }
    }
    let r = o(this.addr(), club, status, stage, a4, game, a6);
    let same = r == 0 && plan.map_or(true, |(l, v)| read_u8(l + league_table_row::STATUS) == v);
    SCOREBOARD.record(same, || format!("ita_ser_c2a_update_staff_records_for_status({:#x}, {:#x}, {}, {}) original={} plan={:x?}", this.addr(), club, s, f, r, plan));
    r
}
