use super::*;

// The comparers of the routines in ../comp/eurocomp/inter_amer_cup.rs.

/// Comparer for `inter_amer_cup_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_inter_amer_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_INTER_AMER_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("inter_amer_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| inter_amer_cup_create_round_table(this, stage, r, e, s))
}
