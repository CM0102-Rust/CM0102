//! Parallel work for the performance branch (`desempenho`): independent items spread over the machine's threads.
//!
//! The rule of every parallel region: the items share nothing they write. A game routine called through its address
//! from a worker runs its Rust copy directly (the tests' private-stack stub lets threads other than the game's through,
//! `detours::isolate`); in the DLL, where a routine may still be the original's, the regions run on one thread
//! (`match_workers`). The result must not depend on the number of threads: `CM_THREADS=1` runs the same work in order on
//! the calling thread, which is the check.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::sync::{Mutex, OnceLock};

/// Threads used by the parallel regions: `CM_THREADS` when set (1 = no parallelism), else the machine's.
pub fn threads() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("CM_THREADS").ok().and_then(|v| v.parse().ok()).filter(|&n: &usize| n >= 1)
            .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1))
    })
}

/// The engine keeps addresses of its local buffers in 4 bytes: a thread whose stack Windows put above 4 GB (the 64-bit
/// build with the low 4 GB full) must not run it.
fn low_stack() {
    let here = 0u8;
    if (&here as *const u8 as usize as u64) >> 32 != 0 {
        crate::registro::linha("x64: a thread got its stack above 4 GB (no memory left below); the game stops");
        std::process::exit(4);
    }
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
            s.spawn(move || {
                low_stack();
                part.iter().for_each(f)
            });
        }
    });
}

/// Runs the tasks `f(i)` for i in 0..n, spread over `workers` threads (1: in order on this thread), each a task:
/// its draws from its own stream (the caller's business), its allocations kept apart from the game's heap (`task_alloc`)
/// and the frees of the game's blocks it makes held until all are done, then made in task order (the heap the same
/// with any number of threads). The x87 and SSE control words of the calling thread are copied to the workers.
pub fn tasks(n: usize, workers: usize, f: impl Fn(usize) + Sync) {
    let (fcw, mxcsr) = control_words();
    let call = CALLS.fetch_add(1, Relaxed) + 1;
    let run = |i: usize| {
        TASK.with(|t| t.set(Some(i)));
        CALL.with(|c| c.set(call));
        f(i);
        TASK.with(|t| t.set(None));
    };
    let workers = workers.min(n).max(1);
    if workers == 1 {
        (0..n).for_each(run);
    } else {
        pool_run(n, &run, fcw, mxcsr);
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

/// The task this thread is running and its call of `tasks` (the task numbers start again at every call, and the pool's
/// threads keep their thread-locals from one call to the next).
pub fn task_key() -> Option<(u64, usize)> {
    TASK.with(|t| t.get()).map(|i| (CALL.with(|c| c.get()), i))
}

/// The calls of `tasks` so far.
static CALLS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// The task this thread is running (`tasks`), if any.
    static TASK: Cell<Option<usize>> = const { Cell::new(None) };
    static SEQ: Cell<usize> = const { Cell::new(0) };
    /// The call of `tasks` the task this thread runs belongs to.
    static CALL: Cell<u64> = const { Cell::new(0) };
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
        defer(Box::new(move || unsafe { crate::vc6crt::free(p as u32) }));
        return true;
    }
    false
}

/// The worker threads, started on the first parallel region and kept between regions (starting 24 threads costs about
/// a millisecond, more than many regions take: the AI's shortlist search runs thousands a day). A worker that finishes
/// spins for `SPIN` before it sleeps, and the caller works too: waking sleeping threads costs about 0.15 ms, so a
/// worker joins a job only while it is open (`active` counts those that joined), and the caller closes it when its
/// items run out, waiting only for those still on one.
struct Pool {
    state: Mutex<Option<Job>>,
    start: std::sync::Condvar,
    generation: AtomicU64,
    active: AtomicUsize,
    next: AtomicUsize,
}

#[derive(Clone, Copy)]
struct Job {
    n: usize,
    f: &'static (dyn Fn(usize) + Sync),
    fcw: u16,
    mxcsr: u32,
}

const SPIN: std::time::Duration = std::time::Duration::from_micros(100);

static POOL: OnceLock<&'static Pool> = OnceLock::new();

fn pool() -> &'static Pool {
    POOL.get_or_init(|| {
        let pool: &'static Pool = Box::leak(Box::new(Pool {
            state: Mutex::new(None),
            start: std::sync::Condvar::new(),
            generation: AtomicU64::new(0),
            active: AtomicUsize::new(0),
            next: AtomicUsize::new(0),
        }));
        for _ in 1..threads() {
            std::thread::spawn(move || {
                low_stack();
                let mut seen = 0u64;
                loop {
                    let t0 = std::time::Instant::now();
                    let mut k = 0u32;
                    while pool.generation.load(Acquire) == seen {
                        core::hint::spin_loop();
                        k += 1;
                        if k % 256 == 0 && t0.elapsed() > SPIN {
                            let mut st = pool.state.lock().unwrap_or_else(|e| e.into_inner());
                            while pool.generation.load(Acquire) == seen {
                                st = pool.start.wait(st).unwrap_or_else(|e| e.into_inner());
                            }
                            break;
                        }
                    }
                    let job = {
                        let st = pool.state.lock().unwrap_or_else(|e| e.into_inner());
                        seen = pool.generation.load(Acquire);
                        if st.is_some() {
                            pool.active.fetch_add(1, Relaxed);
                        }
                        *st
                    };
                    if let Some(job) = job {
                        work(pool, job);
                        pool.active.fetch_sub(1, Release);
                    }
                }
            });
        }
        pool
    })
}

fn work(pool: &Pool, job: Job) {
    set_control_words(job.fcw, job.mxcsr);
    loop {
        let i = pool.next.fetch_add(1, Relaxed);
        if i >= job.n {
            break;
        }
        (job.f)(i);
    }
}

/// Runs f(0..n) on the pool's threads and on this one, and returns when all are done.
fn pool_run(n: usize, f: &(dyn Fn(usize) + Sync), fcw: u16, mxcsr: u32) {
    let pool = pool();
    // SAFETY: the job is closed and every worker that joined it is done before this returns
    let f: &'static (dyn Fn(usize) + Sync) = unsafe { core::mem::transmute(f) };
    let job = Job { n, f, fcw, mxcsr };
    {
        let mut st = pool.state.lock().unwrap_or_else(|e| e.into_inner());
        pool.next.store(0, Relaxed);
        *st = Some(job);
        pool.generation.fetch_add(1, Release);
        pool.start.notify_all();
    }
    work(pool, job);
    *pool.state.lock().unwrap_or_else(|e| e.into_inner()) = None;
    while pool.active.load(Acquire) != 0 {
        core::hint::spin_loop();
    }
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
