use super::*;

// The comparers of the routines in ../comp/intercomp/euro_champ_qual.rs.

/// Comparer for `euro_champ_qual_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_set_up_rules(this: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_EURO_CHAMP_QUAL_SET_UP_RULES as u32);
    let before = this.round_dates();
    let reg = [(this.addr() + league::STAGE_ID, 0x80u32), (this.addr() + league::PROMOTED_COUNT, 0xb)];
    let to = core::cell::Cell::new(0u32);
    let tr = core::cell::Cell::new(0u32);
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, || {
        let r = o(this.addr());
        to.set(this.round_dates());
        this.set_round_dates((before as u32) as u32);
        r
    }, || {
        let r = set_up_rules(this);
        tr.set(this.round_dates());
        this.set_round_dates((to.get() as u32) as u32);
        r
    });
    let (to, tr) = (to.get(), tr.get());
    // the table is built by virtual +0x3c (original on both sides) and has bytes it does not write (malloc leftover):
    // checks only that both sides built it
    let table = to != 0 && tr != 0;
    if tr != 0 && tr != to {
        exe::crt_free(tr);
    }
    SCOREBOARD.record(igual && a == b && table, || format!("euro_champ_qual_set_up_rules({:#x}) returned {} x {} memory {} table {}", this.addr(), a, b, igual, table));
    a
}

/// Comparer for `get_group_team_count`.
pub(crate) unsafe extern "thiscall" fn compare_get_group_team_count(this: u32, g: u32) -> i16 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> i16>(IDX_GET_GROUP_TEAM_COUNT as u32);
    let r = o(this, g);
    if !matches!(read_i8(this + euro_champ_qual::GROUP_FORMAT), 1 | 2) {
        return r; // simplification: the unknown format shows the message box: original only
    }
    let n = group_team_count(this, g);
    SCOREBOARD.record(r == n, || format!("get_group_team_count(formato {}, group {}) original={} rust={}", read_i8(this + euro_champ_qual::GROUP_FORMAT), g as u8, r, n));
    r
}

/// Comparer for `get_qualification_status`.
pub(crate) unsafe extern "thiscall" fn compare_get_qualification_status(this: u32, club: u32) -> i16 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> i16>(IDX_GET_QUALIFICATION_STATUS as u32);
    let r = o(this, club);
    let n = qualification_status(this, club);
    SCOREBOARD.record(r == n, || format!("get_qualification_status({:#x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `init_group_one_table` (comparison mode: see the header of motor.rs): only the original routine runs
/// (`0x687430` allocates the form and the head-to-head of each row, and the news goes to the humans), checking the plan
/// made beforehand.
///
/// It returns 1, `+0x3e` = the group size −1, `+0xa7` = (`+0x3e` − 1) × `+0x3c` and the national teams of `+0xf7` in
/// the rows, in order.
pub(crate) unsafe extern "thiscall" fn compare_init_group_one_table(this: u32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_INIT_GROUP_ONE_TABLE as u32);
    let n = if matches!(read_i8(this.addr() + euro_champ_qual::GROUP_FORMAT), 1 | 2) { 5i16 } else { return o(this.addr()) };
    let plan: Vec<u32> = (0..n as u32).map(|k| read_usize(read_usize(this.addr() + euro_champ_qual::DRAWN_TEAMS) + k * 4)).collect();
    let r = o(this.addr());
    let t = this.table();
    let ok = r == 1 && this.club_count() == n && this.games_per_club() == (n - 1).wrapping_mul(this.legs()) && t != 0
        && plan.iter().enumerate().all(|(k, &c)| read_usize(t + ((k * 0x3b) as u32)) == c);
    SCOREBOARD.record(ok, || format!("init_group_one_table({:#x}) returned {}; plan {:x?}", this.addr(), r, plan));
    r
}
