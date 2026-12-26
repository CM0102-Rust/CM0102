use super::*;

// The comparers of the routines in ../fine.rs.

/// Comparer for `post_fine_reaction_news`.
pub(crate) unsafe extern "stdcall" fn compare_post_fine_reaction_news(player: u32, reason: u32, reaction: u32, deadline: u32, efeitos: u32) {
    let o = original_fn::<unsafe extern "stdcall" fn(u32, u32, u32, u32, u32)>(IDX_POST_FINE_REACTION_NEWS as u32);
    let mut regions = vec![(G_CONTRACT_LOOKUP_RESULT, 4)];
    regions.extend(crate::rng::STATE_REGIONS);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    FINE_NEWS_DRY_RUN.store(true, Relaxed);
    FINE_NEWS_WOULD_BUILD.store(false, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| post_fine_reaction_news(player, reason, reaction, deadline, efeitos)));
    FINE_NEWS_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    o(player, reason, reaction, deadline, efeitos);
    let mo = crate::comparison::MemorySnapshot::read(&regions);
    let montaria = FINE_NEWS_WOULD_BUILD.load(Relaxed);
    let same = if montaria { mo.0[0].1 == mr.0[0].1 } else { mo == mr };
    SCOREBOARD.record(same, || format!("post_fine_reaction_news(player {:#x}) montaria={} original={:x?} rust={:x?}", player, montaria, mo, mr));
}

/// Comparer for `post_coach_fine_feedback_news`.
pub(crate) unsafe extern "stdcall" fn compare_post_coach_fine_feedback_news(player: u32, coach: u32, outcome: u32) {
    original_fn::<unsafe extern "stdcall" fn(u32, u32, u32)>(IDX_POST_COACH_FINE_FEEDBACK_NEWS as u32)(player, coach, outcome)
}
