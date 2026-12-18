//! Time measurement of the game's phases (the performance work, branch `desempenho`): each `timed!` site adds its
//! elapsed time and call count to a slot; `report` writes the table to ddraw.log (`perf` lines, the most expensive
//! first). Always on: an `Instant` pair per call costs well under a microsecond.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

pub struct Slot {
    pub name: &'static str,
    nanos: AtomicU64,
    calls: AtomicU64,
    registered: std::sync::atomic::AtomicBool,
}

static SLOTS: Mutex<Vec<&'static Slot>> = Mutex::new(Vec::new());

impl Slot {
    pub const fn new(name: &'static str) -> Self {
        Slot { name, nanos: AtomicU64::new(0), calls: AtomicU64::new(0), registered: std::sync::atomic::AtomicBool::new(false) }
    }

    pub fn add(&'static self, nanos: u64) {
        if !self.registered.swap(true, Relaxed) {
            SLOTS.lock().unwrap_or_else(|e| e.into_inner()).push(self);
        }
        self.nanos.fetch_add(nanos, Relaxed);
        self.calls.fetch_add(1, Relaxed);
    }
}

/// Times an expression into a named slot.
#[macro_export]
macro_rules! timed {
    ($name:expr, $e:expr) => {{
        static SLOT: $crate::perf::Slot = $crate::perf::Slot::new($name);
        let t0 = std::time::Instant::now();
        let r = $e;
        SLOT.add(t0.elapsed().as_nanos() as u64);
        r
    }};
}

/// The table: name, seconds, calls, ms per call, the most expensive first.
pub fn table() -> Vec<(&'static str, f64, u64)> {
    let slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<_> = slots.iter().map(|s| (s.name, s.nanos.load(Relaxed) as f64 / 1e9, s.calls.load(Relaxed))).collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(core::cmp::Ordering::Equal));
    v
}

/// Writes the table to ddraw.log under a heading.
pub fn report(heading: &str) {
    crate::registro::linha(&format!("perf {}", heading));
    for (name, secs, calls) in table() {
        let per = if calls > 0 { secs * 1000.0 / calls as f64 } else { 0.0 };
        crate::registro::linha(&format!("perf {:>10.3} s {:>9} calls {:>10.3} ms/call  {}", secs, calls, per, name));
    }
}

/// A slot by a name made at run time (one per distinct name; the name is kept for the whole run).
pub fn add_named(name: String, nanos: u64) {
    static NAMED: Mutex<Vec<&'static Slot>> = Mutex::new(Vec::new());
    let mut named = NAMED.lock().unwrap_or_else(|e| e.into_inner());
    let slot = match named.iter().find(|s| s.name == name) {
        Some(s) => *s,
        None => {
            let s: &'static Slot = Box::leak(Box::new(Slot::new(Box::leak(name.into_boxed_str()))));
            named.push(s);
            s
        }
    };
    drop(named);
    slot.add(nanos);
}

/// Seconds since the first call (the process's first perf report or `since_start` call).
pub fn since_start() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs()
}
