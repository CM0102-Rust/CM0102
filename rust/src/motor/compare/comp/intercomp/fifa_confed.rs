use super::*;

// The comparers of the routines in ../comp/intercomp/fifa_confed.rs.

/// Comparer for `fifa_confed_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_fifa_confed_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_FIFA_CONFED_CREATE_SCHEDULE as u32);
    compare_phase_table("fifa_confed_create_schedule", stage, confed_cup_phase(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| fifa_confed_create_schedule(this, stage, r, e, l))
}
