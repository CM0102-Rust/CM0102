// The match-engine macros (textual scope: included first).

/// Test coverage marker, not game logic: counts how often this path ran (ddraw.log, `branch NAME: N`), so the mutation
/// tests (engenharia-reversa/mutacoes.py) skip a mutation whose path never ran. Compiled out without the `coverage`
/// feature (on by default; `cargo build --release --no-default-features` builds the DLL without the markers).
macro_rules! covered {
    // performance (branch desempenho): a literal name counts on a counter of its own (no lock, no search through every
    // name, which cost a mutex and a linear scan on every pass, hot loops and qsort comparators included); the log
    // lines ("branch <name>: N" at each power of 2) are the same
    ($name:literal) => {
        if cfg!(feature = "coverage") {
            static N: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
            let n = N.fetch_add(1, core::sync::atomic::Ordering::Relaxed) + 1;
            if n.is_power_of_two() {
                crate::registro::linha(&format!("branch {}: {}", $name, n));
            }
        }
    };
    ($name:expr) => {
        if cfg!(feature = "coverage") {
            crate::comparison::branch($name)
        }
    };
}

/// A fix of a defect of the original (docs/DEFEITOS_DO_ORIGINAL.md) changed the result: logs
/// `fix <item>: <detail>` in ddraw.log on the 1st, 2nd, 3rd, 10th, 100th... time, with the count (the proof that the
/// defective path is taken in a career, and what the original would have done there).
macro_rules! fixed {
    ($item:expr, $($arg:tt)*) => {{
        static HITS: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
        let n = HITS.fetch_add(1, core::sync::atomic::Ordering::Relaxed) + 1;
        crate::comparison::note_fix();
        if n <= 3 || (n % 10 == 0 && 10u32.pow(n.ilog10()) == n) {
            crate::registro::linha(&format!("fix {} (#{}): {}", $item, n, format!($($arg)*)));
        }
    }};
}

macro_rules! reader {
    ($nome:ident, $campo:expr) => {
        /// Leitor de um byte do estado da partida no motor (match_pl.cpp, 0x7003xx).
        pub(crate) unsafe extern "thiscall" fn $nome(this: usize) -> u8 {
            *((this + $campo) as *const u8)
        }
    };
}

macro_rules! recorder {
    ($nome:ident, $campo:expr) => {
        /// Gravador de um byte do estado da partida no motor (match_pl.cpp, 0x7003xx).
        pub(crate) unsafe extern "thiscall" fn $nome(this: usize, v: u8) {
            *((this + $campo) as *mut u8) = v;
        }
    };
}

macro_rules! compare_reader {
    ($nome:ident, $rust:ident, $i:expr) => {
        pub(crate) unsafe extern "thiscall" fn $nome(this: usize) -> u8 {
            let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u8>($i)(this);
            let n = $rust(this);
            SCOREBOARD.record(r == n, || format!("{} original={} rust={}", stringify!($rust), r, n));
            r
        }
    };
}

macro_rules! compare_recorder {
    ($nome:ident, $rust:ident, $i:expr, $campo:expr, $t:ty) => {
        pub(crate) unsafe extern "thiscall" fn $nome(this: usize, v: $t) {
            let f = original_fn::<unsafe extern "thiscall" fn(usize, $t)>($i);
            let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(this + $campo, core::mem::size_of::<$t>())], || f(this, v), || $rust(this, v));
            SCOREBOARD.record(igual, || format!("{} original={:x?} rust={:x?}", stringify!($rust), mo, mr));
        }
    };
}

macro_rules! compare_split {
    ($nome:ident, $rust:ident, $i:expr) => {
        pub(crate) unsafe extern "thiscall" fn $nome(this: usize, l: i8, delta: i16) {
            let f = original_fn::<unsafe extern "thiscall" fn(usize, i8, i16)>($i);
            let reg: Vec<(usize, usize)> = (0..20).map(|k| (Engine(this).player(l, k).addr() + match_player::MATCH_RATING, 2)).collect();
            let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || f(this, l, delta), || $rust(this, l, delta));
            SCOREBOARD.record(igual, || format!("{}({}, {}) original={:x?} rust={:x?}", stringify!($rust), l, delta, mo, mr));
        }
    };
}

macro_rules! compare_value {
    ($nome:ident, $rust:ident, $i:expr, ($($a:ident: $t:ty),*) -> $r:ty) => {
        pub(crate) unsafe extern "thiscall" fn $nome(this: usize $(, $a: $t)*) -> $r {
            let r = original_fn::<unsafe extern "thiscall" fn(usize $(, $t)*) -> $r>($i)(this $(, $a)*);
            let n = $rust(this $(, $a)*);
            SCOREBOARD.record(r == n, || format!("{}({:#x}{}) original={:#x} rust={:#x}", stringify!($rust), this, String::new() $(+ &format!(", {:?}", $a))*, r, n));
            r
        }
    };
}

macro_rules! compare_order {
    ($nome:ident, $rust:ident, $i:expr) => {
        pub(crate) unsafe extern "C" fn $nome(a: *const usize, b: *const usize) -> i32 {
            let r = original_fn::<unsafe extern "C" fn(*const usize, *const usize) -> i32>($i)(a, b);
            let v = $rust(a, b);
            SCOREBOARD.record(r == v, || format!("{} original={} rust={}", stringify!($rust), r, v));
            r
        }
    };
}

/// The game's text formatter (`FN_LANGLIB_SPRINTF`, cdecl, variadic: every argument a dword).
macro_rules! story_lang {
    ($buf:expr, $tpl:expr $(, $a:expr)* $(,)?) => {{
        let f: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        f(($buf) as usize, ($tpl) as usize $(, ($a) as usize)*);
    }};
}

/// The C runtime's sprintf (`FN_CRT_SPRINTF`).
macro_rules! story_crt {
    ($buf:expr, $tpl:expr $(, $a:expr)* $(,)?) => {{
        let f: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
        f(($buf) as usize, ($tpl) as usize $(, ($a) as usize)*);
    }};
}
