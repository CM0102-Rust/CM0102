//! Parallel work for the performance branch (`desempenho`): independent items spread over the machine's threads.
//!
//! The rule of every parallel region: the items share nothing they write, and the code inside calls Rust functions
//! directly, never a game routine through its address (in the tests' simulation those detours run on one private
//! stack, `detours::isolate`). The result must not depend on the number of threads: `CM_THREADS=1` runs the same work
//! in order on the calling thread, which is the check.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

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

/// Runs the tasks `f(i)` for i in 0..n, spread over `workers` threads (1: in order on this thread), each a task:
/// its draws from its own stream (the caller's business), its allocations kept apart from the game's heap (`task_alloc`)
/// and the frees of the game's blocks it makes held until all are done, then made in task order (the heap the same
/// with any number of threads). The x87 and SSE control words of the calling thread are copied to the workers.
pub fn tasks(n: usize, workers: usize, f: impl Fn(usize) + Sync) {
    let (fcw, mxcsr) = control_words();
    let run = |i: usize| {
        TASK.with(|t| t.set(Some(i)));
        f(i);
        TASK.with(|t| t.set(None));
    };
    let workers = workers.min(n).max(1);
    if workers == 1 {
        (0..n).for_each(run);
    } else {
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..workers {
                let (run, next) = (&run, &next);
                s.spawn(move || {
                    set_control_words(fcw, mxcsr);
                    loop {
                        let i = next.fetch_add(1, Relaxed);
                        if i >= n {
                            break;
                        }
                        run(i);
                    }
                });
            }
        });
    }
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let mut list = core::mem::take(&mut *held);
    drop(held);
    list.sort_by_key(|&(t, k, _)| (t, k));
    for (_, _, f) in list {
        f();
    }
}

/// Inside a task: `f` is held and run after all the tasks, in task order (the game's shared state, written the same
/// with any number of threads). Outside a task it runs now.
pub fn defer(f: Box<dyn FnOnce() + Send>) {
    match TASK.with(|t| t.get()) {
        Some(t) => {
            let k = SEQ.with(|s| { let k = s.get(); s.set(k + 1); k });
            HELD.lock().unwrap_or_else(|e| e.into_inner()).push((t, k, f));
        }
        None => f(),
    }
}

/// The task this thread is running.
pub fn task_index() -> Option<usize> {
    TASK.with(|t| t.get())
}

thread_local! {
    /// The task this thread is running (`tasks`), if any.
    static TASK: Cell<Option<usize>> = const { Cell::new(None) };
    static SEQ: Cell<usize> = const { Cell::new(0) };
}

/// Whether this thread is running a task.
pub fn in_task() -> bool {
    TASK.with(|t| t.get()).is_some()
}

/// The blocks allocated inside tasks (address, size), alive.
static BLOCKS: Mutex<BTreeMap<usize, usize>> = Mutex::new(BTreeMap::new());
static LIVE: AtomicUsize = AtomicUsize::new(0);
/// What tasks held for after them: (task, order in the task, the action): the game's blocks freed, shared lists.
#[allow(clippy::type_complexity)]
static HELD: Mutex<Vec<(usize, usize, Box<dyn FnOnce() + Send>)>> = Mutex::new(Vec::new());

/// A zeroed block for a task, 16-aligned (as the game's heap), kept apart from the game's heap.
pub unsafe fn task_alloc(size: usize) -> usize {
    let n = (size.max(1) + 15) & !15;
    let p = std::alloc::alloc_zeroed(std::alloc::Layout::from_size_align_unchecked(n, 16)) as usize;
    if p != 0 {
        BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).insert(p, n);
        LIVE.fetch_add(1, Relaxed);
    }
    p
}

/// The size of a block allocated inside a task.
pub fn task_size(p: usize) -> Option<usize> {
    if LIVE.load(Relaxed) == 0 || p == 0 {
        return None;
    }
    BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).get(&p).copied()
}

/// Frees a block: a task's goes back to where it came from; a game's block freed inside a task is held (`tasks`).
/// False: a game's block outside a task, for the caller to free.
pub unsafe fn task_free(p: usize) -> bool {
    if p == 0 {
        return false;
    }
    if LIVE.load(Relaxed) != 0 {
        let n = BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).remove(&p);
        if let Some(n) = n {
            LIVE.fetch_sub(1, Relaxed);
            std::alloc::dealloc(p as *mut u8, std::alloc::Layout::from_size_align_unchecked(n, 16));
            return true;
        }
    }
    if TASK.with(|t| t.get()).is_some() {
        defer(Box::new(move || unsafe { crate::vc6crt::free(p) }));
        return true;
    }
    false
}

fn control_words() -> (u16, u32) {
    let (mut fcw, mut mxcsr) = (0u16, 0u32);
    unsafe {
        core::arch::asm!("fnstcw [{}]", in(reg) &mut fcw, options(nostack));
        core::arch::asm!("stmxcsr [{}]", in(reg) &mut mxcsr, options(nostack));
    }
    (fcw, mxcsr)
}

fn set_control_words(fcw: u16, mxcsr: u32) {
    unsafe {
        core::arch::asm!("fldcw [{}]", in(reg) &fcw, options(nostack));
        core::arch::asm!("ldmxcsr [{}]", in(reg) &mxcsr, options(nostack));
    }
}

/// Whether the day's matches are played at once (branch desempenho): in the Rust mode (not the comparison with the
/// original, not observing it), not in an exe patched by others (its ECX stub is one for all), and with virtual blocks
/// for them. Always the same in a career: the stream of draws of each match does not depend on the threads.
pub unsafe fn matches_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    let on = *ON.get_or_init(|| crate::rng::rust_mode() && !crate::detours::exe_is_patched());
    let blocks = crate::motor::parallel_fixture_blocks();
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        crate::registro::linha(&format!("parallel: matches at once {} (rust draw {}, patched exe {}, {} virtual blocks, {} threads)",
            on && blocks > 0, crate::rng::rust_mode(), crate::detours::exe_is_patched(), blocks, match_workers()));
    }
    on && blocks > 0
}

/// The threads of the matches played at once: one where the game's heap is not the Rust CRT's (the DLL without
/// `crt_rust.txt`, whose CRT heap takes no lock), else `threads()`.
pub fn match_workers() -> usize {
    if crate::vc6crt::heap_is_rust() { threads() } else { 1 }
}
