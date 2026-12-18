//! Parallel work for the performance branch (`desempenho`): independent items spread over the machine's threads.
//!
//! The rule of every parallel region: the items share nothing they write, and the code inside calls Rust functions
//! directly, never a game routine through its address (in the tests' simulation those detours run on one private
//! stack, `detours::isolate`). The result must not depend on the number of threads: `CM_THREADS=1` runs the same work
//! in order on the calling thread, which is the check.

use std::sync::OnceLock;

/// Threads used by the parallel regions: `CM_THREADS` when set (1 = no parallelism), else the machine's.
pub fn threads() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("CM_THREADS").ok().and_then(|v| v.parse().ok()).filter(|&n: &usize| n >= 1)
            .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1))
    })
}

/// Runs `f` on every item, the items split in contiguous chunks over `threads()` threads.
pub fn each<T: Sync>(items: &[T], f: impl Fn(&T) + Sync) {
    let n = threads().min(items.len());
    if n <= 1 {
        items.iter().for_each(&f);
        return;
    }
    let chunk = items.len().div_ceil(n);
    std::thread::scope(|s| {
        for part in items.chunks(chunk) {
            let f = &f;
            s.spawn(move || part.iter().for_each(f));
        }
    });
}
