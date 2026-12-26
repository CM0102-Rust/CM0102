//! Reproducible heap for the batch simulation (only with CM_PARAR_EM).
//!
//! Windows changes the heap's address on every run and, with the low-fragmentation allocator, the
//! order of small blocks. The game breaks some ties by pointer order (on day
//! 2001-093 the line-up changed with an identical generator), so the same seed did not give the same
//! career. Here the exe's Heap* functions (IAT) switch to a fixed-address region with a
//! deterministic allocator: same sequence of requests => same addresses.
//!
//! The DLL memory the game sees (DirectDraw objects, surfaces and their pixels) goes to
//! a second fixed region (`visivel`): the game keeps pointers to it and the address in the process
//! heap varied (day 2001-271). The rest of the DLL goes to a third fixed region, its own (`DLL_REGION`):
//! far from the game's, so that comparisons, scoreboards and logging (which change with the mode) do not shift what the
//! game sees, and at a fixed address, because its pointers end up on the private stack (01/11/2026).
//!
//! Blocks: 16-byte header {capacity, requested size} + data aligned to 16.
//! Up to 4 KB: classes in steps of 16 bytes; above: classes per page (up to 256 MB). Each class has
//! a free list linked inside the blocks themselves (the last freed comes out first; nothing
//! is allocated for bookkeeping, which lets it serve as the global allocator); with no free block, the top advances.
//! Neighbouring free blocks are only merged when the region runs out (`alloc_merging`).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use crate::registro::linha;

const HEADER: u32 = 16;
const SMALL: u32 = 4096;
const REGION: u32 = 0x4000_0000; // 1 GB reserved and committed
/// 09/12/2026: a career to late 2004 with 8 leagues ran out of the 1 GB even after merging the free blocks (batch
/// 380, day 2004-170): a second fixed region serves what the first can no longer give. The careers that fit in 1 GB
/// never touch it, so they do not change.
/// The free gaps of a 32-bit game process between the system DLLs (mapped on 09/12/2026: 0x5ea2a000..0x65cb0000,
/// 0x674ea000..0x6cf50000, 0x6cfd4000..0x74ea0000, 0x775f4000..0x7fea0000); each one reserved if free, used in order.
/// Off since 10/12/2026: reserving them at load took address space the game itself needed (batch 380: out of memory in
/// PLAYER_STATS::create_stats in February 2003, earlier than without them). Kept for a later, measured attempt.
const OVERFLOW: [(u32, u32); 0] = [];
/// The game's region of a big career (`alto.txt` next to the exe): the upper half of the 4 GB, 1.75 GB in one piece, which
/// the standalone exes reach and the original exe (the DLL) does not. Every league with the MAXIMUM database fills the
/// 1 GB in its first year. Also the proof of addresses above 2 GB. (As an overflow region it was used up without reuse.)
const HIGH: (u32, u32) = (0x8000_0000, 0x7000_0000);
const BASES: [u32; 1] = [0x1800_0000];

const HEAP_ZERO_MEMORY: u32 = 0x08;
const HEAP_REALLOC_IN_PLACE_ONLY: u32 = 0x10;

pub struct Allocator {
    start: u32,
    top: u32,
    end: u32,
    free: [u32; CLASSES as usize], // head of each class's free list (0 = empty)
    peak: u32,
    overflow: [(u32, u32); 4], // (top, end) of each overflow region, (0, 0) without it
    overflow_used: bool,
    /// (free, top) of the last `merge_free`, for the caller to log after releasing the lock (logging allocates, and the
    /// DLL's allocator cannot allocate with its own lock held: the Mutex is not reentrant)
    merged: Option<(u32, u32)>,
    /// diagnosis (jogo\guarda.txt, 10/12/2026): the whole pages of each freed block are PAGE_NOACCESS until it is reused,
    /// so whoever writes into a freed block faults on the spot and `record_exception` logs it. Only protection: the
    /// addresses, and so the career, stay the same.
    guard: bool,
}

const CLASSES: u32 = SMALL / 16 + 65536 + 1;

fn capacity(n: u32) -> u32 {
    let n = n.max(1);
    if n <= SMALL { (n + 15) & !15 } else { (n + 4095) & !4095 }
}

/// Class of a capacity (None: too large to reuse).
fn class_of(cap: u32) -> Option<u32> {
    let c = if cap <= SMALL { cap / 16 } else { SMALL / 16 + cap / 4096 };
    (c < CLASSES).then_some(c)
}

impl Allocator {
    pub const fn new(start: u32, size: u32) -> Self {
        Allocator { start, top: start, end: start + size, free: [0; CLASSES as usize], peak: 0, overflow: [(0, 0); 4], overflow_used: false, merged: None, guard: false }
    }

    /// Switches to the given region (without moving the structure, which is large for the stack).
    fn activate(&mut self, start: u32, size: u32) {
        (self.start, self.top, self.end) = (start, start, start + size);
    }

    fn active(&self) -> bool {
        self.end != 0
    }

    /// The guard (see `guard`): the whole pages of a free block from its 17th byte on (the free list's link and the
    /// header stay reachable).
    unsafe fn protect(&self, p: u32, cap: u32, on: bool) {
        let (a, b) = ((p + 16 + 4095) & !4095, (p + cap) & !4095);
        if self.guard && b > a {
            let mut old = 0;
            crate::win::VirtualProtect(a as *mut _, (b - a) as usize, if on { 0x01 } else { crate::win::PAGE_READWRITE }, &mut old);
        }
    }

    pub unsafe fn alocar(&mut self, n: u32, zero: bool) -> u32 {
        let cap = capacity(n);
        let free_head = class_of(cap).map_or(0, |c| self.free[c as usize]);
        let p = match free_head {
            p if p != 0 => {
                self.free[class_of(cap).unwrap() as usize] = *(p as *const u32);
                // the block keeps its own capacity: after `merge_free` a page class also holds larger merged blocks
                // (the class rounds down), whose tail was lost when the header got `cap` (10/12/2026)
                self.protect(p, *((p - 16) as *const u32), false);
                p
            }
            _ => {
                if self.end - self.top < HEADER + cap {
                    // only with the region exhausted (the careers that fit in it do not change): merges the free blocks and tries again
                    return self.alloc_merging(n, cap, zero);
                }
                let p = self.top + HEADER;
                self.top += HEADER + cap;
                if self.top - self.start > self.peak {
                    self.peak = self.top - self.start;
                }
                *((p - 16) as *mut u32) = cap;
                p
            }
        };
        *((p - 12) as *mut u32) = n;
        if zero {
            core::ptr::write_bytes(p as *mut u8, 0, n as usize);
        }
        p
    }

    /// Region exhausted: merges neighbouring free blocks (those at the end go back to the top) and serves the request from the top or
    /// from the smallest free block that fits, splitting off the rest. Deterministic (by address order). The wide career
    /// (8 leagues) exhausted 1 GB in April 2002: the players' statistics list grows 100 at a time and the
    /// old copies were never reused (27/10/2026).
    /// simplification: scans all lists on each exhaustion; if it gets slow, merge only after N bytes freed.
    unsafe fn alloc_merging(&mut self, n: u32, cap: u32, zero: bool) -> u32 {
        // 09/12/2026: the overflow regions come first. Merging and splitting reuse memory the exact classes never gave
        // back, and a career to late 2004 then fell over on a free list pointer of 7 (batch 380, day 2004-170): a
        // write into a block after it was freed, harmless while big freed blocks were never reused. Bumping in the
        // overflow keeps the reuse as before; merging stays the last resort
        if let Some(o) = self.overflow.iter_mut().find(|o| o.1 - o.0 >= HEADER + cap) {
            let p = o.0 + HEADER;
            o.0 += HEADER + cap;
            *((p - 16) as *mut u32) = cap;
            *((p - 12) as *mut u32) = n;
            if zero {
                core::ptr::write_bytes(p as *mut u8, 0, n as usize);
            }
            self.overflow_used = true;
            return p;
        }
        let mut p = self.smallest_free(cap);
        // with the overflow region in use, merging on every request would scan all the free lists each time
        if p == 0 && !self.overflow_used {
            self.merge_free();
            if self.end - self.top >= HEADER + cap {
                p = self.top + HEADER;
                self.top += HEADER + cap;
                *((p - 16) as *mut u32) = cap;
            } else {
                p = self.smallest_free(cap);
            }
        }
        if p == 0 {
            if let Some(o) = self.overflow.iter_mut().find(|o| o.1 - o.0 >= HEADER + cap) {
                p = o.0 + HEADER;
                o.0 += HEADER + cap;
                *((p - 16) as *mut u32) = cap;
                self.overflow_used = true;
            }
        }
        if p != 0 {
            *((p - 12) as *mut u32) = n;
            if zero {
                core::ptr::write_bytes(p as *mut u8, 0, n as usize);
            }
        }
        p
    }

    /// The smallest free block with capacity >= `cap` (the first of each list), split if there is room left; 0 if none.
    unsafe fn smallest_free(&mut self, cap: u32) -> u32 {
        let Some(c0) = class_of(cap) else { return 0 };
        let Some(c) = (c0..CLASSES).find(|&c| self.free[c as usize] != 0 && *((self.free[c as usize] - 16) as *const u32) >= cap) else {
            return 0;
        };
        let p = self.free[c as usize];
        self.free[c as usize] = *(p as *const u32);
        let total = *((p - 16) as *const u32);
        self.protect(p, total, false);
        if total - cap >= HEADER + 16 {
            let rest = p + cap + HEADER;
            *((rest - 16) as *mut u32) = total - cap - HEADER;
            self.liberar(rest);
            *((p - 16) as *mut u32) = cap;
        }
        p
    }

    /// Merges neighbouring free blocks; those that reach the top go back to it. Does not go through the global allocator (the list goes
    /// straight to the Windows heap) nor logs: it also serves the DLL region, which runs with its own lock held.
    unsafe fn merge_free(&mut self) {
        let mut n = 0;
        for c in 0..CLASSES {
            let mut p = self.free[c as usize];
            while p != 0 {
                n += 1;
                p = *(p as *const u32);
            }
        }
        let layout = Layout::array::<u32>(n.max(1)).unwrap();
        let buf = System.alloc(layout) as *mut u32;
        if buf.is_null() {
            return;
        }
        let free = core::slice::from_raw_parts_mut(buf, n);
        let mut i = 0;
        for c in 0..CLASSES {
            let mut p = self.free[c as usize];
            while p != 0 {
                free[i] = p;
                i += 1;
                if p >= self.start + HEADER && p < self.top {
                    self.protect(p, *((p - 16) as *const u32), false);
                }
                p = *(p as *const u32);
            }
            self.free[c as usize] = 0;
        }
        free.sort_unstable();
        // 09/12/2026 (batch 380, day 2004-170): a block freed twice or whose header was overwritten made the merge
        // build blocks past the top, and the next request read a free list pointer from unmapped memory. Only sane
        // blocks are merged: inside the region, below the top, each once; the others are dropped (leaked)
        let (start, top) = (self.start, self.top);
        let mut m = 0;
        for i in 0..n {
            let p = free[i];
            let c = if p >= start + HEADER && p < top { *((p - 16) as *const u32) } else { 0 };
            if c == 0 || c > top - p || (m > 0 && free[m - 1] == p) {
                continue;
            }
            free[m] = p;
            m += 1;
        }
        let n = m;
        // neighbours merged in place: the first of each run gets the summed capacity
        let mut k = 0;
        for i in 0..n {
            let (p, c) = (free[i], *((free[i] - 16) as *const u32));
            if k > 0 {
                let q = free[k - 1];
                let cq = *((q - 16) as *const u32);
                if q + cq == p - HEADER {
                    *((q - 16) as *mut u32) = cq + HEADER + c;
                    continue;
                }
            }
            free[k] = p;
            k += 1;
        }
        if k > 0 && free[k - 1] + *((free[k - 1] - 16) as *const u32) == self.top {
            self.top = free[k - 1] - HEADER;
            k -= 1;
        }
        for i in (0..k).rev() {
            self.liberar(free[i]);
        }
        System.dealloc(buf as *mut u8, layout);
        self.merged = Some((k as u32, self.top));
    }

    /// Logs the notice of the last `merge_free` (call after releasing the lock).
    fn log_merged(notice: Option<(u32, u32)>, which: &str) {
        if let Some((k, top)) = notice {
            linha(&format!("allocator: region {} exhausted; {} free after merging, top at {:#x}", which, k, top));
        }
    }

    pub unsafe fn liberar(&mut self, p: u32) {
        if let Some(c) = class_of(*((p - 16) as *const u32)) {
            *(p as *mut u32) = self.free[c as usize];
            self.free[c as usize] = p;
            self.protect(p, *((p - 16) as *const u32), true);
        }
    }

    pub unsafe fn tamanho(&self, p: u32) -> u32 {
        *((p - 12) as *const u32)
    }

    pub unsafe fn realocar(&mut self, p: u32, n: u32, flags: u32) -> u32 {
        let (cap, old_size) = (*((p - 16) as *const u32), self.tamanho(p));
        if capacity(n) <= cap {
            // fits in the same block
            if flags & HEAP_ZERO_MEMORY != 0 && n > old_size {
                core::ptr::write_bytes((p + old_size) as *mut u8, 0, (n - old_size) as usize);
            }
            *((p - 12) as *mut u32) = n;
            return p;
        }
        if flags & HEAP_REALLOC_IN_PLACE_ONLY != 0 {
            return 0;
        }
        let q = self.alocar(n, flags & HEAP_ZERO_MEMORY != 0);
        if q != 0 {
            core::ptr::copy_nonoverlapping(p as *const u8, q as *mut u8, old_size.min(n) as usize);
            self.liberar(p);
        }
        q
    }

    pub fn contem(&self, p: u32) -> bool {
        p >= self.start && p < self.end
    }
}

static HEAP: Mutex<Allocator> = Mutex::new(Allocator::new(0, 0));
static mut ORIGINALS: [u32; 6] = [0; 6]; // Create, Alloc, Free, ReAlloc, Size, Destroy
static mut HANDLE: u32 = 0; // "handle" returned by HeapCreate (= start of the region)

fn with_heap<R>(f: impl FnOnce(&mut Allocator) -> R) -> R {
    let mut g = HEAP.lock().unwrap_or_else(|e| e.into_inner());
    let r = f(&mut g);
    let notice = g.merged.take();
    drop(g);
    Allocator::log_merged(notice, "do jogo");
    r
}

/// Diagnosis (second line of jogo\guarda.txt, "lo hi" in hex): every game block operation touching [lo, hi) is logged
/// with the date and the code addresses found on the stack (exe and DLL).
static WATCH: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

#[inline(never)]
unsafe fn watch(what: &str, p: u32, n: u32) {
    let (lo, hi) = (WATCH[0].load(Ordering::Relaxed), WATCH[1].load(Ordering::Relaxed));
    if p == 0 || lo == hi {
        return;
    }
    let cap = with_heap(|a| if a.contem(p) { *((p - 16) as *const u32) } else { 0 });
    if p + cap <= lo || p - 16 >= hi {
        return;
    }
    extern "C" {
        static __ImageBase: u8;
    }
    let dll = core::ptr::addr_of!(__ImageBase) as u32;
    let esp: u32;
    #[cfg(target_arch = "x86")]
    core::arch::asm!("mov {}, esp", out(reg) esp);
    #[cfg(target_arch = "x86_64")]
    core::arch::asm!("mov {:e}, esp", out(reg) esp);
    let code: Vec<String> = (0..256).map(|i| *((esp + 4 * i) as *const u32))
        .filter_map(|v| if (0x401000..0x980000).contains(&v) { Some(format!("{:x}", v)) } else if v > dll && v - dll < 0x0100_0000 { Some(format!("d+{:x}", v - dll)) } else { None })
        .take(14).collect();
    let [d, y] = *(0xae2c90 as *const [u16; 2]);
    linha(&format!("watch {} {:#x} cap {:#x} n {:#x} date {}-{:03} return_to {:#x} stack {}", what, p, cap, n, y, d, crate::detours::RETURN_TO, code.join(" ")));
}

unsafe fn is_ours(h: u32) -> bool {
    h == HANDLE && HANDLE != 0
}

unsafe extern "system" fn heap_create(_flags: u32, _initial: u32, _maximum: u32) -> u32 {
    HANDLE
}
unsafe extern "system" fn heap_alloc(h: u32, flags: u32, n: u32) -> u32 {
    if !is_ours(h) {
        let f: unsafe extern "system" fn(u32, u32, u32) -> u32 = core::mem::transmute((ORIGINALS[1]) as usize);
        return f(h, flags, n);
    }
    if IN_SIDE.load(Ordering::Relaxed) {
        let p = SIDE.lock().unwrap_or_else(|e| e.into_inner()).alocar(n, flags & HEAP_ZERO_MEMORY != 0);
        if p != 0 {
            SIDE_COUNT.fetch_add(1, Ordering::Relaxed);
            return p;
        }
    }
    let p = with_heap(|a| a.alocar(n, flags & HEAP_ZERO_MEMORY != 0));
    if p == 0 {
        linha(&format!("allocator: region exhausted asking for {} bytes", n));
    }
    watch("alloc", p, n);
    p
}
unsafe extern "system" fn heap_free(h: u32, flags: u32, p: u32) -> i32 {
    if !is_ours(h) {
        let f: unsafe extern "system" fn(u32, u32, u32) -> i32 = core::mem::transmute((ORIGINALS[2]) as usize);
        return f(h, flags, p);
    }
    if in_side(p) {
        SIDE.lock().unwrap_or_else(|e| e.into_inner()).liberar(p);
        return 1;
    }
    if p != 0 {
        // the match engine (0xf63b bytes, 0xf640 with the CRT's rounding; players on the pitch included) goes into the match fingerprint
        if with_heap(|a| a.tamanho(p)) == 0xf640 {
            crate::simulation::match_finished(p);
        }
        watch("free", p, 0);
        with_heap(|a| a.liberar(p));
    }
    1
}
unsafe extern "system" fn heap_realloc(h: u32, flags: u32, p: u32, n: u32) -> u32 {
    if !is_ours(h) {
        let f: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute((ORIGINALS[3]) as usize);
        return f(h, flags, p, n);
    }
    if in_side(p) {
        return SIDE.lock().unwrap_or_else(|e| e.into_inner()).realocar(p, n, flags);
    }
    watch("realloc-from", p, n);
    let q = with_heap(|a| a.realocar(p, n, flags));
    watch("realloc-to", q, n);
    q
}
unsafe extern "system" fn heap_size(h: u32, flags: u32, p: u32) -> u32 {
    if !is_ours(h) {
        let f: unsafe extern "system" fn(u32, u32, u32) -> u32 = core::mem::transmute((ORIGINALS[4]) as usize);
        return f(h, flags, p);
    }
    if in_side(p) {
        return SIDE.lock().unwrap_or_else(|e| e.into_inner()).tamanho(p);
    }
    with_heap(|a| a.tamanho(p))
}
unsafe extern "system" fn heap_destroy(h: u32) -> i32 {
    if !is_ours(h) {
        let f: unsafe extern "system" fn(u32) -> i32 = core::mem::transmute((ORIGINALS[5]) as usize);
        return f(h);
    }
    1
}

/// Used range of the game region (start, top), for the simulation's daily hash.
pub fn game_region() -> (u32, u32) {
    let a = HEAP.lock().unwrap_or_else(|e| e.into_inner());
    (a.start, a.top)
}

// ---------- the side region (CM_TEXTO_NOTICIAS) ----------
//
// The test mode that writes every news text (motor/news.rs, `news_texts_posting`) must not move the game heap: its
// Text strings would take addresses and change the free lists, and the game breaks ties by pointer order. Inside
// `aside` the game's new blocks come from a region of their own, freed by address; the VC6 CRT's small-block heap
// (SBH, with its own free lists inside the game's memory) is bypassed by setting its thresholds to 0, so every malloc
// reaches HeapAlloc. A block of the game freed or grown inside `aside` still goes to the game region (by address).
// When the side region runs out, the block comes from the game region (the career may then change).

const SIDE_REGION: u32 = 0x0400_0000; // 64 MB; the Texts are freed after each news item
static SIDE: Mutex<Allocator> = Mutex::new(Allocator::new(0, 0));
static SIDE_RANGE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static IN_SIDE: AtomicBool = AtomicBool::new(false);
/// Blocks the game got from the side region (inside `aside`), for the simulation's log.
pub static SIDE_COUNT: AtomicU32 = AtomicU32::new(0);
const SBH_THRESHOLD: *mut u32 = 0xde43fc as *mut u32; // __sbh_threshold (V6 heap, [0xde4404] = 3)
const OLD_SBH_THRESHOLD: *mut u32 = 0xad8d7c as *mut u32; // __old_sbh_threshold (V5 heap, [0xde4404] = 2)

fn in_side(p: u32) -> bool {
    (SIDE_RANGE[0].load(Ordering::Relaxed)..SIDE_RANGE[1].load(Ordering::Relaxed)).contains(&p)
}

/// Runs `f` with the game heap's new blocks in the side region (see above). Outside the simulation (the game heap is
/// Windows') `f` just runs. None, without running `f`, only when the side region cannot be reserved.
pub unsafe fn aside<R>(f: impl FnOnce() -> R) -> Option<R> {
    if HANDLE == 0 {
        return Some(f());
    }
    {
        let mut s = SIDE.lock().unwrap_or_else(|e| e.into_inner());
        if !s.active() {
            let p = crate::win::VirtualAlloc(core::ptr::null_mut(), SIDE_REGION as usize, crate::win::MEM_COMMIT | crate::win::MEM_RESERVE, crate::win::PAGE_READWRITE) as u32;
            if p == 0 {
                return None;
            }
            s.activate(p, SIDE_REGION);
            SIDE_RANGE[0].store(p, Ordering::Relaxed);
            SIDE_RANGE[1].store(p + SIDE_REGION, Ordering::Relaxed);
        }
    }
    let thresholds = (*SBH_THRESHOLD, *OLD_SBH_THRESHOLD);
    (*SBH_THRESHOLD, *OLD_SBH_THRESHOLD) = (0, 0);
    let before = IN_SIDE.swap(true, Ordering::Relaxed);
    let r = f();
    IN_SIDE.store(before, Ordering::Relaxed);
    (*SBH_THRESHOLD, *OLD_SBH_THRESHOLD) = thresholds;
    Some(r)
}

/// Peak usage of the region (bytes), for the simulation's log.
pub fn pico() -> u32 {
    HEAP.lock().unwrap_or_else(|e| e.into_inner()).peak
}

// ---------- the DLL's global allocator ----------

const VISIBLE_REGION: u32 = 0x0800_0000; // 128 MB, just below the game region
const VISIBLE_BASES: [u32; 1] = [0x1000_0000];
static VISIBLE: Mutex<Allocator> = Mutex::new(Allocator::new(0, 0));
static IN_VISIBLE: AtomicBool = AtomicBool::new(false);

/// The `visivel` pair for the hook of `cm0102-base` (the video layer's allocations): what is created in between
/// is allocated in the region visible to the game (when the simulation switched it on).
pub fn enter_visible() -> bool {
    IN_VISIBLE.swap(true, Ordering::Relaxed)
}

pub fn leave_visible(before: bool) {
    IN_VISIBLE.store(before, Ordering::Relaxed);
}

#[allow(dead_code)]
pub fn visivel<R>(f: impl FnOnce() -> R) -> R {
    let before = IN_VISIBLE.swap(true, Ordering::Relaxed);
    let r = f();
    IN_VISIBLE.store(before, Ordering::Relaxed);
    r
}

// The rest of the DLL's memory (Vec, String, format!, Box: log, daily log, comparisons, tapes) also goes to a
// fixed region in the simulation, its own and of the thread that loaded the DLL (the game's). In the process heap, which changes
// address on every run, those pointers ended up on the private stack and an original routine that reads a variable without
// a value found them: the career changed between identical runs (item cqc_6, 01/11/2026). Like the game heap and the
// visible region, it writes nothing on the stack: it only fixes where the DLL's memory lives. Outside the simulation, nothing changes. What
// does not fit (region exhausted even after merging) goes to the Windows heap, with a WARNING.
// Comparison mode stays on the Windows heap: its snapshots and tapes reach 143 MB live up to 2002-01-01 (the Rust career,
// 96 KB), there is no free low space with room for that, and its criterion is divergence, not the fingerprint.
const DLL_REGION: u32 = 0x0400_0000; // 64 MB; the career up to 2002-06-01 uses 145 KB
const DLL_BASES: [u32; 1] = [0x0b00_0000]; // up to 0x0f000000, below the private stack (0x0ff00000)
static DLL: Mutex<Allocator> = Mutex::new(Allocator::new(0, 0));
static DLL_RANGE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)]; // (start, end): dealloc checks without the lock
static DLL_THREAD: AtomicU32 = AtomicU32::new(0);
static DLL_EXHAUSTED: AtomicBool = AtomicBool::new(false);
static DLL_LIVE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)]; // (bytes live now, maximum)

/// The DLL's global allocator: the process heap; in the simulation, the visible region inside `visivel(...)` and the DLL
/// region for the rest.
pub struct Global;

unsafe fn in_visible_region(l: Layout, zero: bool) -> Option<*mut u8> {
    if !IN_VISIBLE.load(Ordering::Relaxed) || l.align() > 16 {
        return None;
    }
    let mut a = VISIBLE.lock().unwrap_or_else(|e| e.into_inner());
    a.active().then(|| a.alocar(l.size() as u32, zero) as *mut u8)
}

unsafe fn in_dll_region(l: Layout, zero: bool) -> Option<*mut u8> {
    let t = DLL_THREAD.load(Ordering::Relaxed);
    if t == 0 || l.align() > 16 || crate::win::GetCurrentThreadId() != t {
        return None;
    }
    let mut a = DLL.lock().unwrap_or_else(|e| e.into_inner());
    let p = a.alocar(l.size() as u32, zero);
    let notice = a.merged.take();
    drop(a);
    Allocator::log_merged(notice, "da DLL");
    if p == 0 && !DLL_EXHAUSTED.swap(true, Ordering::Relaxed) {
        linha(&format!("allocator: WARNING the DLL region is exhausted asking for {} bytes; what does not fit goes to the Windows heap", l.size()));
    }
    if p == 0 {
        return None;
    }
    let live = DLL_LIVE[0].fetch_add(l.size() as u32, Ordering::Relaxed) + (l.size() as u32);
    DLL_LIVE[1].fetch_max(live, Ordering::Relaxed);
    Some(p as *mut u8)
}

/// The Windows heap, for what the game may see: in the 64-bit build a block above 4 GB is refused (out of memory).
unsafe fn windows_heap(l: Layout, zero: bool) -> *mut u8 {
    let p = if zero { System.alloc_zeroed(l) } else { System.alloc(l) };
    #[cfg(target_arch = "x86_64")]
    if (p as usize + l.size()) >> 32 != 0 {
        System.dealloc(p, l);
        return core::ptr::null_mut();
    }
    p
}

unsafe impl GlobalAlloc for Global {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        in_visible_region(l, false).or_else(|| in_dll_region(l, false)).unwrap_or_else(|| windows_heap(l, false))
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        in_visible_region(l, true).or_else(|| in_dll_region(l, true)).unwrap_or_else(|| windows_heap(l, true))
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let mut a = VISIBLE.lock().unwrap_or_else(|e| e.into_inner());
        if a.contem(p as u32) {
            a.liberar(p as u32);
            return;
        }
        drop(a);
        if (DLL_RANGE[0].load(Ordering::Relaxed)..DLL_RANGE[1].load(Ordering::Relaxed)).contains(&(p as u32)) {
            DLL.lock().unwrap_or_else(|e| e.into_inner()).liberar(p as u32);
            DLL_LIVE[0].fetch_sub(l.size() as u32, Ordering::Relaxed);
        } else {
            System.dealloc(p, l)
        }
    }
}

/// Peak usage of the DLL region and maximum bytes live in it (0 without it), for the simulation's log. The peak exceeds
/// the live bytes because free blocks are only merged when the region runs out.
pub fn dll_peak() -> (u32, u32) {
    (DLL.lock().unwrap_or_else(|e| e.into_inner()).peak, DLL_LIVE[1].load(Ordering::Relaxed))
}

unsafe fn reserve(bases: &[u32], size: u32) -> u32 {
    for &b in bases {
        let p = crate::win::VirtualAlloc(b as *mut _, size as usize, crate::win::MEM_COMMIT | crate::win::MEM_RESERVE, crate::win::PAGE_READWRITE);
        if !p.is_null() {
            if p as u32 != bases[0] {
                linha(&format!("allocator: WARNING region at {:#x} and not at {:#x}", p as u32, bases[0]));
            }
            return p as u32;
        }
    }
    0
}

// ---------- the exe's VirtualAlloc ----------
//
// The VC6 CRT's small-block allocator (SBH) reserves 1 MB regions with VirtualAlloc(NULL)
// and Windows picks the address (day 2001-254: pointers at 0x045xxxxx changing between runs).
// Reservations without an address go to sequential addresses in a fixed range.

const VIRTUAL_RANGE: (u32, u32) = (0x5800_0000, 0x5f00_0000);
static NEXT_VIRTUAL: Mutex<u32> = Mutex::new(VIRTUAL_RANGE.0);
static mut VIRTUAL_ALLOC_ORIGINAL: u32 = 0;

unsafe extern "system" fn virtual_alloc(end: u32, size: u32, kind: u32, prot: u32) -> u32 {
    let f: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute(VIRTUAL_ALLOC_ORIGINAL as usize);
    if end != 0 || kind & crate::win::MEM_RESERVE == 0 {
        return f(end, size, kind, prot);
    }
    let mut next = NEXT_VIRTUAL.lock().unwrap_or_else(|e| e.into_inner());
    while *next + size <= VIRTUAL_RANGE.1 {
        let candidate = *next;
        *next += (size + 0xffff) & !0xffff;
        let r = f(candidate, size, kind, prot);
        if r != 0 {
            return r;
        }
    }
    linha("allocator: WARNING the fixed VirtualAlloc band is exhausted; Windows address");
    f(0, size, kind, prot)
}

// ---------- the exe's GlobalAlloc ----------
//
// Database.cpp allocates the whole database with GlobalAlloc (0x529cdf) and the game keeps pointers
// into it (day 2001-254). The exe only imports GlobalAlloc/GlobalFree (no GlobalLock), that
// is, always GMEM_FIXED: the handle is the pointer itself.

const GMEM_ZEROINIT: u32 = 0x40;

/// The live GlobalAlloc blocks (the game's database), for the memory fingerprint.
static DATABASE_BLOCKS: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());

/// The size of the block that starts at `p` in the fixed region, if `p` really looks like the start of a block
/// (consistent header: a class capacity, not smaller than that of the requested size; realloc keeps
/// the capacity when shrinking).
pub unsafe fn block_at(p: u32) -> Option<u32> {
    let (start, top) = game_region();
    if p < start + HEADER || p >= top || p & 15 != 0 {
        return None;
    }
    let (cap, n) = (*((p - 16) as *const u32), *((p - 12) as *const u32));
    (n > 0 && cap >= capacity(n) && capacity(cap) == cap && p + cap <= top).then_some(n)
}

pub fn database_blocks() -> Vec<(u32, u32)> {
    DATABASE_BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

unsafe extern "system" fn global_alloc(flags: u32, n: u32) -> u32 {
    let p = with_heap(|a| a.alocar(n, flags & GMEM_ZEROINIT != 0));
    if p != 0 {
        DATABASE_BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).push((p, n));
    }
    p
}
unsafe extern "system" fn global_free(p: u32) -> u32 {
    if p != 0 {
        DATABASE_BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).retain(|b| b.0 != p);
        with_heap(|a| a.liberar(p));
    }
    0
}

/// Reserves the fixed region and swaps the exe's Heap* functions. Called when the DLL loads, before the game's CRT.
pub unsafe fn instalar() {
    let high = std::env::current_exe().map(|p| p.with_file_name("alto.txt").exists()).unwrap_or(false);
    let size = if high { HIGH.1 } else { REGION };
    let start = if high { reserve(&[HIGH.0], size) } else { reserve(&BASES, size) };
    if start == 0 {
        linha("allocator: WARNING no free fixed region; Windows heap (simulation not reproducible)");
        return;
    }
    let vis = reserve(&VISIBLE_BASES, VISIBLE_REGION);
    if vis != 0 {
        VISIBLE.lock().unwrap_or_else(|e| e.into_inner()).activate(vis, VISIBLE_REGION);
        linha(&format!("alocador: memoria visivel da DLL em regiao fixa {:#x}..{:#x}", vis, vis + VISIBLE_REGION));
    }
    let compare = crate::win::ambiente("CM_COMPARAR");
    let dll = if compare { 0 } else { reserve(&DLL_BASES, DLL_REGION) };
    if compare {
        linha("allocator: comparison mode, the rest of the DLL memory stays on the Windows heap");
    } else if dll != 0 {
        DLL.lock().unwrap_or_else(|e| e.into_inner()).activate(dll, DLL_REGION);
        DLL_RANGE[0].store(dll, Ordering::Relaxed);
        DLL_RANGE[1].store(dll + DLL_REGION, Ordering::Relaxed);
        DLL_THREAD.store(crate::win::GetCurrentThreadId(), Ordering::Relaxed);
        linha(&format!("allocator: rest of the DLL memory in fixed region {:#x}..{:#x}", dll, dll + DLL_REGION));
    } else {
        linha("allocator: WARNING the DLL region is taken; the rest of the DLL memory stays on the Windows heap");
    }
    HEAP.lock().unwrap_or_else(|e| e.into_inner()).activate(start, size);
    if std::env::current_exe().map(|p| p.with_file_name("guarda.txt").exists()).unwrap_or(false) {
        HEAP.lock().unwrap_or_else(|e| e.into_inner()).guard = true;
        linha("allocator: guard on (freed blocks' whole pages without access)");
        let t = std::fs::read_to_string(std::env::current_exe().unwrap().with_file_name("guarda.txt")).unwrap_or_default();
        let w: Vec<u32> = t.lines().nth(1).unwrap_or("").split_whitespace().filter_map(|x| u32::from_str_radix(x, 16).ok()).collect();
        if w.len() == 2 {
            WATCH[0].store(w[0], Ordering::Relaxed);
            WATCH[1].store(w[1], Ordering::Relaxed);
            linha(&format!("allocator: watching {:#x}..{:#x}", w[0], w[1]));
        }
    }
    for (k, &(b, n)) in OVERFLOW.iter().enumerate() {
        let o = crate::win::VirtualAlloc(b as *mut _, n as usize, crate::win::MEM_RESERVE | crate::win::MEM_COMMIT, crate::win::PAGE_READWRITE) as u32;
        if o == b {
            HEAP.lock().unwrap_or_else(|e| e.into_inner()).overflow[k] = (o, o + n);
            linha(&format!("allocator: overflow region {:#x}..{:#x}", o, o + n));
        }
    }
    HANDLE = start;
    let swaps: [(&str, u32); 6] = [
        ("HeapCreate", heap_create as *const () as u32),
        ("HeapAlloc", heap_alloc as *const () as u32),
        ("HeapFree", heap_free as *const () as u32),
        ("HeapReAlloc", heap_realloc as *const () as u32),
        ("HeapSize", heap_size as *const () as u32),
        ("HeapDestroy", heap_destroy as *const () as u32),
    ];
    crate::iat_hooks::replace_import("KERNEL32.dll", "GlobalAlloc", global_alloc as *const () as u32);
    crate::iat_hooks::replace_import("KERNEL32.dll", "GlobalFree", global_free as *const () as u32);
    match crate::iat_hooks::replace_import("KERNEL32.dll", "VirtualAlloc", virtual_alloc as *const () as u32) {
        Some(a) => VIRTUAL_ALLOC_ORIGINAL = a,
        None => linha("allocator: WARNING VirtualAlloc not replaced"),
    }
    for (i, (name, new_fn)) in swaps.iter().enumerate() {
        match crate::iat_hooks::replace_import("KERNEL32.dll", name, *new_fn) {
            Some(a) => ORIGINALS[i] = a,
            None => linha(&format!("allocator: {} not replaced", name)),
        }
    }
    linha(&format!("alocador: regiao fixa {:#x}..{:#x}", start, start + size));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproducible_and_reuses() {
        let mut mem = vec![0u8; 1 << 20];
        let base = (mem.as_mut_ptr() as u32 + 15) & !15;
        let run = |base: u32| unsafe {
            let mut a = Allocator::new(base, (1 << 20) - 16);
            let x = a.alocar(10, false);
            let y = a.alocar(5000, true);
            assert_eq!((x % 16, a.tamanho(x), a.tamanho(y)), (0, 10, 5000));
            a.liberar(x);
            let z = a.alocar(16, false); // same class as x: reused
            assert_eq!(z, x);
            *(z as *mut u8) = 7;
            let w = a.realocar(z, 12, 0); // fits: same block
            assert_eq!(w, z);
            let v = a.realocar(w, 100, HEAP_ZERO_MEMORY); // does not fit: copies
            assert_ne!(v, w);
            assert_eq!(*(v as *const u8), 7);
            assert_eq!(*((v + 99) as *const u8), 0);
            assert_eq!(a.realocar(v, 5000, HEAP_REALLOC_IN_PLACE_ONLY), 0);
            assert_eq!(a.alocar(1 << 21, false), 0); // exhausted
            vec![x - base, y - base, z - base, v - base]
        };
        assert_eq!(run(base), run(base));
    }

    #[test]
    fn exhausted_merges_free_blocks() {
        let mut mem = vec![0u8; 1 << 20];
        let base = (mem.as_mut_ptr() as u32 + 15) & !15;
        unsafe {
            let mut a = Allocator::new(base, (1 << 20) - 16);
            let fixed = a.alocar(100, false); // at the start, never freed
            // the list that grows 3200 bytes at a time (like the players' statistics one): without merging, it runs out
            let mut p = a.alocar(3200, false);
            *(p as *mut u32) = 0x1234;
            for k in 2..300 {
                p = a.realocar(p, 3200 * k, 0);
                assert_ne!(p, 0, "esgotou em {}", k);
                assert_eq!(*(p as *const u32), 0x1234);
                if 3200 * (k + 1) > (1 << 18) { // without merging, it runs out near k = 25
                    break;
                }
            }
            assert_eq!(a.tamanho(fixed), 100);
        }
    }

    #[test]
    fn merged_block_keeps_its_capacity() {
        // two freed neighbours of 8192 merge into one of 16400 (class of 16384); reusing it from the free list
        // must not shrink the header to 16384, or the tail is lost for good (8-league careers to 2004, 10/12/2026)
        let size = 2 * (HEADER + 8192) + HEADER + 16;
        let mut mem = vec![0u8; (size + 16) as usize];
        let base = (mem.as_mut_ptr() as u32 + 15) & !15;
        unsafe {
            let mut a = Allocator::new(base, size);
            let (x, y) = (a.alocar(8192, false), a.alocar(8192, false));
            a.alocar(16, false); // fills the region
            a.liberar(x);
            a.liberar(y);
            let p = a.alocar(16384, false); // exhausted: merges x and y
            assert_eq!(p, x);
            assert_eq!(*((p - 16) as *const u32), 16400);
            a.liberar(p);
            let q = a.alocar(16384, false); // from the free list
            assert_eq!(q, x);
            assert_eq!(*((q - 16) as *const u32), 16400);
        }
    }
}
