use super::*;

// The comparers of the routines in ../award/month_award.rs.

/// Comparer for `award_best_rated_player`.
pub(crate) unsafe extern "thiscall" fn compare_award_best_rated_player(this: u32, notes: u32, age: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_AWARD_BEST_RATED_PLAYER as u32)(this, notes, age)
}

/// Comparer for `set_winner`.
pub(crate) unsafe extern "thiscall" fn compare_set_winner(this: u32, id: i32, club_id: i32, month: u32, year: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, i32, u32, u32)>(IDX_SET_WINNER as u32);
    let mut regions = vec![(this + month_award_fields::SLOT_WINNER_ID, 12 * 11)];
    if id > -1 {
        winner_reputation_regions(&mut regions, month_ratings_staff_by_id(id), if club_id > -1 { (month_award_club_by_id(club_id)).addr() } else { 0 });
    }
    compare_month_award("set_winner", &regions, || o(this, id, club_id, month, year), || set_winner(this, id, club_id, month, year));
}

