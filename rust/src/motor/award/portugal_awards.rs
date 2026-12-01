use super::*;

/// Builds the team of the week of a team award of Portugal: only for the Premier and Second Division teams of the week (awards 0 and 6) (`PORTUGAL_TEAMS_OF_THE_WEEK`).
/// Original: `PortugalAwards::update_team_of_the_week` (0x7d3d60, portugal_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn portugal_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &PORTUGAL_TEAMS_OF_THE_WEEK);
}

pub(crate) unsafe extern "thiscall" fn compare_portugal_awards_team_of_the_week(this: usize, award: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_PORTUGAL_AWARDS_TEAM_OF_THE_WEEK);
    compare_team_of_the_week_of(this, award, &PORTUGAL_TEAMS_OF_THE_WEEK, || o(this, award), "portugal_awards_team_of_the_week");
}

/// The team awards of Portugal: the Premier and Second Division teams of the week (awards 0 and 6).
pub(crate) const PORTUGAL_TEAMS_OF_THE_WEEK: [usize; 2] = [0, 6];
