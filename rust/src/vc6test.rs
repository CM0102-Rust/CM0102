//! Self-test of the C runtime in Rust against the original's (DLL only, `crt_selftest.txt` in the game folder, at the
//! first DirectDrawCreate): each routine of vc6crt.rs, vc6print.rs and vc6stdio.rs and the original at the same
//! address run side by side on random cases; every difference goes to the log (`crt selftest`).

use crate::registro::linha;
use crate::{vc6crt, vc6print, vc6spawn, vc6stdio};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

fn report(what: &str, cases: u32, diffs: u32) {
    linha(&format!("crt selftest {}: {} cases, {} differences", what, cases, diffs));
}

fn first_diffs(diffs: &mut u32, text: impl FnOnce() -> String) {
    *diffs += 1;
    if *diffs <= 10 {
        linha(&format!("crt selftest DIFFERENCE {}", text()));
    }
}

unsafe extern "C" fn cmp_key(a: u32, b: u32) -> i32 {
    let (x, y) = (*(a as *const i32), *(b as *const i32));
    (x > y) as i32 - (x < y) as i32
}

unsafe extern "C" fn cmp_key_desc(a: u32, b: u32) -> i32 {
    cmp_key(b, a)
}

unsafe fn test_qsort(rng: &mut Rng) {
    let original: unsafe extern "C" fn(u32, u32, u32, u32) = core::mem::transmute(0x945333u32 as usize);
    let mut diffs = 0;
    let cases = 20_000;
    for case in 0..cases {
        let n = rng.below(400) as u32;
        let width = [4u32, 8, 12, 70][rng.below(4) as u32 as usize];
        let range = [2u64, 5, 50, 1 << 30][rng.below(4) as u32 as usize];
        let mut a = vec![0u8; (n * width + 1) as usize];
        for k in 0..n {
            let key = rng.below(range) as i32 - (range / 2) as i32;
            a[(k * width) as usize..(k * width + 4) as usize].copy_from_slice(&key.to_le_bytes());
            if width > 4 {
                a[(k * width + 4) as usize..(k * width + 8) as usize].copy_from_slice(&(k as u32).to_le_bytes()); // which element it was
            }
        }
        let mut b = a.clone();
        let comp = if rng.below(2) == 0 { cmp_key as *const () as u32 } else { cmp_key_desc as *const () as u32 };
        original(a.as_mut_ptr() as u32, n, width, comp);
        vc6crt::qsort(b.as_mut_ptr() as u32, n, width, comp);
        if a != b {
            first_diffs(&mut diffs, || format!("qsort case {} n {} width {}", case, n, width));
        }
    }
    report("qsort", cases, diffs);
}

/// A random C string from an alphabet that exercises case, separators, dots and extensions.
fn word(rng: &mut Rng, max: u64) -> Vec<u8> {
    const A: &[u8] = b"aAbBzZ09._-\\/:  .exe.EXE.cmd";
    let n = rng.below(max);
    let mut v: Vec<u8> = (0..n).map(|_| A[rng.below(A.len() as u64) as u32 as usize]).collect();
    v.push(0);
    v
}

unsafe fn test_strings(rng: &mut Rng) {
    let o_strchr: unsafe extern "C" fn(u32, i32) -> u32 = core::mem::transmute(0x946540u32 as usize);
    let o_strstr: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(0x945a60u32 as usize);
    let o_strncmp: unsafe extern "C" fn(u32, u32, u32) -> i32 = core::mem::transmute(0x946fa0u32 as usize);
    let o_stricmp: unsafe extern "C" fn(u32, u32) -> i32 = core::mem::transmute(crate::motor::FN_CRT_STRICMP as usize);
    let o_strnicmp: unsafe extern "C" fn(u32, u32, u32) -> i32 = core::mem::transmute(0x947120u32 as usize);
    let o_atol: unsafe extern "C" fn(u32) -> i32 = core::mem::transmute(0x947311u32 as usize);
    let o_strncpy: unsafe extern "C" fn(u32, u32, u32) -> u32 = core::mem::transmute(0x9466d0u32 as usize);
    let o_splitpath: unsafe extern "C" fn(u32, u32, u32, u32, u32) = core::mem::transmute(0x944cffu32 as usize);
    let o_makepath: unsafe extern "C" fn(u32, u32, u32, u32, u32) = core::mem::transmute(0x945b13u32 as usize);
    let mut diffs = 0;
    let cases = 50_000;
    let sign = |x: i32| x.signum();
    for case in 0..cases {
        let (a, b) = (word(rng, 12), word(rng, 12));
        let (pa, pb) = (a.as_ptr() as u32, b.as_ptr() as u32);
        let c = [0, b'a', b'.', b'\\', b'Z'][rng.below(5) as u32 as usize] as i32;
        let n = rng.below(14) as u32;
        let num: Vec<u8> = format!("{}{}{}\0", [" ", "\t", "", "  "][rng.below(4) as u32 as usize], ["-", "+", ""][rng.below(3) as u32 as usize], rng.next() as i64 % 100_000_000_000).into_bytes();
        let checks = [
            (o_strchr(pa, c) as i64, vc6crt::strchr(pa, c) as i64),
            (o_strstr(pa, pb) as i64, vc6crt::strstr(pa, pb) as i64),
            (sign(o_strncmp(pa, pb, n)) as i64, sign(vc6crt::strncmp(pa, pb, n)) as i64),
            (sign(o_stricmp(pa, pb)) as i64, sign(vc6crt::stricmp(pa, pb)) as i64),
            (sign(o_strnicmp(pa, pb, n)) as i64, sign(vc6crt::strnicmp(pa, pb, n)) as i64),
            (o_atol(num.as_ptr() as u32) as i64, vc6crt::atol(num.as_ptr() as u32) as i64),
        ];
        if let Some(k) = checks.iter().position(|(x, y)| x != y) {
            first_diffs(&mut diffs, || format!("strings case {} check {} {:?} {:?}", case, k, String::from_utf8_lossy(&a), String::from_utf8_lossy(&b)));
        }
        let (mut x, mut y) = ([0x55u8; 32], [0x55u8; 32]);
        o_strncpy(x.as_mut_ptr() as u32, pa, n);
        vc6crt::strncpy(y.as_mut_ptr() as u32, pa, n);
        let mut parts = [[0x55u8; 0x110]; 8];
        let p = |k: u32, parts: &mut [[u8; 0x110]; 8]| parts[k as usize].as_mut_ptr() as u32;
        let (d0, d1, d2, d3) = (p(0, &mut parts), p(1, &mut parts), p(2, &mut parts), p(3, &mut parts));
        let (e0, e1, e2, e3) = (p(4, &mut parts), p(5, &mut parts), p(6, &mut parts), p(7, &mut parts));
        o_splitpath(pa, d0, d1, d2, d3);
        vc6crt::splitpath(pa, e0, e1, e2, e3);
        let (mut m1, mut m2) = ([0x55u8; 0x80], [0x55u8; 0x80]);
        o_makepath(m1.as_mut_ptr() as u32, pa, pb, pa, pb);
        vc6crt::makepath(m2.as_mut_ptr() as u32, pa, pb, pa, pb);
        if x != y || parts[0..4] != parts[4..8] || m1 != m2 {
            first_diffs(&mut diffs, || format!("strings case {} strncpy/splitpath/makepath {:?} {:?}", case, String::from_utf8_lossy(&a), String::from_utf8_lossy(&b)));
        }
    }
    report("strings", cases, diffs);
}

/// One side of the file script: the original's routines or the Rust ones.
struct Io {
    fopen: unsafe extern "C" fn(u32, u32) -> u32,
    fclose: unsafe extern "C" fn(u32) -> i32,
    fread: unsafe extern "C" fn(u32, u32, u32, u32) -> u32,
    fwrite: unsafe extern "C" fn(u32, u32, u32, u32) -> u32,
    fseek: unsafe extern "C" fn(u32, i32, u32) -> i32,
    ftell: unsafe extern "C" fn(u32) -> i32,
    fgetc: unsafe extern "C" fn(u32) -> i32,
    fgets: unsafe extern "C" fn(u32, i32, u32) -> u32,
}

unsafe fn test_files(rng: &mut Rng) {
    let original = Io {
        fopen: core::mem::transmute(0x945b00u32 as usize),
        fclose: core::mem::transmute(0x945a09u32 as usize),
        fread: core::mem::transmute(0x945bfeu32 as usize),
        fwrite: core::mem::transmute(0x945ce6u32 as usize),
        fseek: core::mem::transmute(0x946a22u32 as usize),
        ftell: core::mem::transmute(0x946aaeu32 as usize),
        fgetc: core::mem::transmute(0x9469e0u32 as usize),
        fgets: core::mem::transmute(0x94700cu32 as usize),
    };
    let rust = Io {
        fopen: vc6stdio::fopen,
        fclose: vc6stdio::fclose,
        fread: vc6stdio::fread,
        fwrite: vc6stdio::fwrite,
        fseek: vc6stdio::fseek,
        ftell: vc6stdio::ftell,
        fgetc: vc6stdio::fgetc,
        fgets: vc6stdio::fgets,
    };
    let modes: [&[u8]; 10] = [b"w\0", b"wb\0", b"w+\0", b"w+b\0", b"a\0", b"ab\0", b"r\0", b"rb\0", b"r+\0", b"r+b\0"];
    let mut diffs = 0;
    let cases = 3000;
    for case in 0..cases {
        // the same script on two files, one per side; the files start equal
        let seed = rng.next();
        let initial: Vec<u8> = {
            let mut r = Rng(seed | 1);
            (0..r.below(6000)).map(|_| [b'a', b'\n', b'\r', 0x1a, b'z', 0][r.below(6) as u32 as usize]).collect()
        };
        let mut logs: Vec<Vec<(u8, i64)>> = Vec::new();
        let mut mode_used = 0u32;
        let mut contents = Vec::new();
        for (side, io) in [&original, &rust].iter().enumerate() {
            let name = format!("crt_selftest_{}.crt\0", side);
            let _ = std::fs::write(&name[..name.len() - 1], &initial);
            let mut r = Rng(seed | 1);
            let mut log = Vec::new();
            let mi = r.below(modes.len() as u64) as u32;
            mode_used = mi;
            let mode = modes[mi as usize];
            let f = (io.fopen)(name.as_ptr() as u32, mode.as_ptr() as u32);
            log.push((b'o', (f != 0) as i64));
            if f != 0 {
                let mut last = 0u64; // 1 read, 2 write: C asks for a seek between the two
                for _ in 0..r.below(40) {
                    let mut buf = [0u8; 0x2000];
                    let n = r.below(0x1800) as u32;
                    let mut op = r.below(6);
                    // only what the mode allows (reading a write-only stream reads the leftovers of its buffer)
                    if matches!(mi, 0 | 1 | 4 | 5) && matches!(op, 1 | 4 | 5) {
                        op = 0;
                    } else if matches!(mi, 6 | 7) && op == 0 {
                        op = 1;
                    }
                    let dir = match op { 0 => 2, 1 | 4 | 5 => 1, _ => 0 };
                    if dir != 0 && last != 0 && dir != last {
                        log.push((b'S', (io.fseek)(f, 0, 1) as i64));
                    }
                    if dir != 0 {
                        last = dir;
                    } else if op == 2 {
                        last = 0;
                    }
                    match op {
                        0 => {
                            for k in 0..n as u32 {
                                buf[k as usize] = [b'x', b'\n', b'\r', 0x1a][r.below(4) as u32 as usize];
                            }
                            log.push((b'w', (io.fwrite)(buf.as_ptr() as u32, 1, n, f) as i64));
                        }
                        1 => {
                            log.push((b'r', (io.fread)(buf.as_mut_ptr() as u32, 1, n, f) as i64));
                            log.extend(buf[..n as u32 as usize].iter().map(|&c| (b'R', c as i64)));
                        }
                        2 => {
                            let (off, wh) = (r.below(8000) as i32 - 1000, r.below(3) as u32);
                            log.push((b's', (io.fseek)(f, off, wh) as i64 * 1_000_000 + off as i64 * 10 + wh as i64));
                        }
                        3 => log.push((b't', (io.ftell)(f) as i64)),
                        4 => log.push((b'c', (io.fgetc)(f) as i64)),
                        _ => {
                            let got = (io.fgets)(buf.as_mut_ptr() as u32, (r.below(300) + 1) as i32, f);
                            log.push((b'g', (got != 0) as i64));
                            log.extend(buf[..300].iter().map(|&c| (b'G', c as i64)));
                        }
                    }
                }
                log.push((b'x', (io.fclose)(f) as i64));
            }
            logs.push(log);
            contents.push(std::fs::read(&name[..name.len() - 1]).unwrap_or_default());
            let _ = std::fs::remove_file(&name[..name.len() - 1]);
        }
        if logs[0] != logs[1] || contents[0] != contents[1] {
            let at = logs[0].iter().zip(logs[1].iter()).position(|(a, b)| a != b);
            let ops: String = logs[0].iter().filter(|(o, _)| !matches!(o, b'R' | b'G')).map(|(o, _)| *o as char).collect();
            let show = |k: Option<usize>, l: &Vec<(u8, i64)>| k.and_then(|k| l.get(k as usize)).map(|(o, v)| format!("{}={}", *o as char, v)).unwrap_or_default();
            let before = |l: &Vec<(u8, i64)>| -> String {
                let k = at.unwrap_or(l.len()).min(l.len());
                l[..k].iter().filter(|(o, _)| !matches!(o, b'R' | b'G')).rev().take(6).map(|(o, v)| format!("{}={}", *o as char, v)).collect::<Vec<_>>().join(" ")
            };
            let ra = logs[0][..at.unwrap_or(0)].iter().rev().take_while(|(o, _)| matches!(o, b'R' | b'G')).count();
            first_diffs(&mut diffs, || format!("files case {} mode {:?} ops {}: at {:?} (byte {} of the read) original {} rust {}; before (latest first) original [{}] rust [{}]; initial {} bytes, contents {} / {} bytes",
                case, String::from_utf8_lossy(modes[mode_used as usize]), ops, at, ra, show(at, &logs[0]), show(at, &logs[1]), before(&logs[0]), before(&logs[1]), initial.len(), contents[0].len(), contents[1].len()));
        }
    }
    report("files", cases, diffs);
}

unsafe fn test_status() {
    let o_stat: unsafe extern "C" fn(u32, u32) -> i32 = core::mem::transmute(0x9475b5u32 as usize);
    let o_access: unsafe extern "C" fn(u32, u32) -> i32 = core::mem::transmute(0x9478d8u32 as usize);
    let o_getcwd: unsafe extern "C" fn(u32, i32) -> u32 = core::mem::transmute(0x946da0u32 as usize);
    let o_findfirst: unsafe extern "C" fn(u32, u32) -> i32 = core::mem::transmute(0x9467ceu32 as usize);
    let o_findnext: unsafe extern "C" fn(i32, u32) -> i32 = core::mem::transmute(0x946898u32 as usize);
    let o_findclose: unsafe extern "C" fn(i32) -> i32 = core::mem::transmute(0x94695du32 as usize);
    let paths: [&[u8]; 14] = [b".\0", b"..\0", b"Data\0", b"Data\\\0", b"C:\\\0", b"C:\0", b"C:.\0", b"nothing\0", b"cm0102.exe\0",
        b"ddraw.dll\0", b"*.exe\0", b"Data\\index.dat\0", b"\\\0", b"game.cfg\0"];
    let mut diffs = 0;
    for p in paths.iter() {
        let (mut a, mut b) = ([0x55u8; 0x30], [0x55u8; 0x30]);
        let (ra, rb) = (o_stat(p.as_ptr() as u32, a.as_mut_ptr() as u32), vc6crt::stat(p.as_ptr() as u32, b.as_mut_ptr() as u32));
        let (xa, xb) = (o_access(p.as_ptr() as u32, 2), vc6crt::access(p.as_ptr() as u32, 2));
        if ra != rb || a != b || xa != xb {
            first_diffs(&mut diffs, || format!("status {:?}: stat {} / {}, access {} / {}", String::from_utf8_lossy(p), ra, rb, xa, xb));
        }
    }
    let (mut a, mut b) = ([0u8; 0x110], [0u8; 0x110]);
    o_getcwd(a.as_mut_ptr() as u32, 0x104);
    vc6crt::getcwd(b.as_mut_ptr() as u32, 0x104);
    if a != b {
        first_diffs(&mut diffs, || "getcwd".to_string());
    }
    for spec in [&b"*.*\0"[..], b"Data\\*.*\0", b"*.exe\0", b"zzz*\0"] {
        let (mut a, mut b) = ([0u8; 0x120], [0u8; 0x120]);
        let (ha, hb) = (o_findfirst(spec.as_ptr() as u32, a.as_mut_ptr() as u32), vc6crt::findfirst(spec.as_ptr() as u32, b.as_mut_ptr() as u32));
        let mut same = (ha == -1) == (hb == -1) && a == b;
        if ha != -1 && hb != -1 {
            loop {
                let (na, nb) = (o_findnext(ha, a.as_mut_ptr() as u32), vc6crt::findnext(hb, b.as_mut_ptr() as u32));
                if na != nb || a != b {
                    same = false;
                    break;
                }
                if na != 0 {
                    break;
                }
            }
            o_findclose(ha);
            vc6crt::findclose(hb);
        }
        if !same {
            first_diffs(&mut diffs, || format!("findfirst {:?}", String::from_utf8_lossy(spec)));
        }
    }
    report("status and finding", paths.len() as u32 + 5, diffs);
}

unsafe fn test_scan(rng: &mut Rng) {
    let original: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(0x946fd8u32 as usize);
    const PIECES: [&str; 37] = ["%d", "%hd", "%ld", "%x", "%4x", "%2d", "%i", "%o", "%u", "%*d", "%n", "%%", " ", ".", "#",
        "%hhd", "%3i", "%hx", "%p", "%1d", "%0d", "%Nd", "%Fx", "%lx", "%5o", "-", "%s", "%3s", "%c", "%2c", "%[abc]",
        "%[^.]", "%*s", "%[a-f]", "%[]a]", "%hs", "%[-a]"];
    const TEXT: &[u8] = b"0123456789abcdefABxX+- \t#.%";
    let mut diffs = 0;
    let cases = 300_000;
    for case in 0..cases {
        let mut format = String::new();
        for _ in 0..rng.below(7) {
            format.push_str(PIECES[rng.below(PIECES.len() as u64) as u32 as usize]);
        }
        format.push('\0');
        let mut text: Vec<u8> = (0..rng.below(16)).map(|_| TEXT[rng.below(TEXT.len() as u64) as u32 as usize]).collect();
        if rng.below(4) == 0 {
            text = format!("{} {} {}", rng.next() as i32 % 100000, rng.next() as i16, rng.below(4000) as i32 - 2000).into_bytes();
        }
        text.push(0);
        let (mut a, mut b) = ([[0x55u8; 64]; 8], [[0x55u8; 64]; 8]);
        let pa: Vec<u32> = (0..8).map(|k| a[k].as_mut_ptr() as u32).collect();
        let pb: Vec<u32> = (0..8).map(|k| b[k].as_mut_ptr() as u32).collect();
        let (t, f) = (text.as_ptr() as u32, format.as_ptr() as u32);
        let ra = original(t, f, pa[0], pa[1], pa[2], pa[3], pa[4], pa[5], pa[6], pa[7]);
        let rb = vc6crt::sscanf_v(t, f, pb.as_ptr() as u32);
        if ra != rb || a != b {
            first_diffs(&mut diffs, || format!("sscanf case {} {:?} on {:?}: {} / {}, {:x?} / {:x?}", case, &format[..format.len() - 1],
                String::from_utf8_lossy(&text[..text.len() - 1]), ra, rb, &a[0][..8], &b[0][..8]));
        }
    }
    report("sscanf", cases, diffs);
}

unsafe fn test_time(rng: &mut Rng) {
    let o_localtime: unsafe extern "C" fn(u32) -> u32 = core::mem::transmute(0x946c40u32 as usize);
    let o_gmtime: unsafe extern "C" fn(u32) -> u32 = core::mem::transmute(0x94cf0du32 as usize);
    let tm = |p: u32| if p == 0 { [0i32; 9] } else { *(p as *const [i32; 9]) };
    let mut diffs = 0;
    let cases = 200_000;
    for case in 0..cases {
        let t: i32 = match rng.below(4) {
            0 => rng.next() as i32,
            1 => rng.below(300_000) as i32 - 10_000,
            2 => 0x7ffc_0b7f - rng.below(300_000) as i32,
            _ => 1_000_000_000 + rng.below(1_000_000_000) as i32,
        };
        for k in 0..2 {
            let (o, r): (unsafe extern "C" fn(u32) -> u32, unsafe extern "C" fn(u32) -> u32) =
                if k == 0 { (o_localtime, vc6crt::localtime) } else { (o_gmtime, vc6crt::gmtime) };
            let (ta, tb) = (t, t);
            let a = tm(o(&ta as *const i32 as u32));
            let b = tm(r(&tb as *const i32 as u32));
            if a != b {
                first_diffs(&mut diffs, || format!("{} case {} time {}: {:?} / {:?}", if k == 0 { "localtime" } else { "gmtime" }, case, t, a, b));
            }
        }
    }
    report("localtime and gmtime", cases, diffs);
}

// A jump through `setjmp(buf, 0)` and `longjmp(buf, value)` with the given pair: returns what setjmp returned the second
// time, and copies the buffer right after the first setjmp to `out` (0x40 bytes).
core::arch::global_asm!(
    ".globl _vc6test_jump",
    "_vc6test_jump:", // (setjmp, longjmp, value, out) -> eax
    "push ebp",
    "mov ebp, esp",
    "push ebx",
    "push esi",
    "push edi",
    "sub esp, 0x40",
    "mov ebx, esp",
    "push 0",
    "push ebx",
    "call dword ptr [ebp + 8]",
    "add esp, 8",
    "test eax, eax",
    "jne 2f",
    "mov esi, ebx",
    "mov edi, dword ptr [ebp + 0x14]",
    "mov ecx, 0x10",
    "rep movsd",
    "push dword ptr [ebp + 0x10]",
    "push ebx",
    "call dword ptr [ebp + 0xc]",
    "2:",
    "add esp, 0x40",
    "pop edi",
    "pop esi",
    "pop ebx",
    "pop ebp",
    "ret",
);

extern "C" {
    fn vc6test_jump(setjmp: u32, longjmp: u32, value: i32, out: *mut [u32; 16]) -> i32;
}

unsafe fn test_jump() {
    let mut diffs = 0;
    let values = [0, 1, 7, -1, i32::MAX];
    for &v in values.iter() {
        let (mut a, mut b) = ([0u32; 16], [0u32; 16]);
        let ra = vc6test_jump(0x947998, 0x94791c, v, &mut a);
        let rb = vc6test_jump(crate::vc6crt::vc6_setjmp3 as *const () as u32, crate::vc6crt::vc6_longjmp as *const () as u32, v, &mut b);
        if ra != rb || a != b {
            first_diffs(&mut diffs, || format!("setjmp/longjmp value {}: {} / {}, buffers {:x?} / {:x?}", v, ra, rb, a, b));
        }
    }
    report("setjmp and longjmp", values.len() as u32, diffs);
}

/// `system` and `_spawnlp`: a few child processes that exit at once (cmd.exe opens a console for a moment).
unsafe fn test_spawn() {
    const ERRNO: *mut i32 = 0xde2f8c as *mut i32;
    let o_system: unsafe extern "C" fn(u32) -> i32 = core::mem::transmute(0x9473eau32 as usize);
    let o_spawnlp: unsafe extern "C" fn(i32, u32, ...) -> i32 = core::mem::transmute(0x9533cau32 as usize);
    let r_spawnlp: unsafe extern "C" fn(i32, u32, ...) -> i32 = core::mem::transmute(vc6spawn::spawnlp_entry() as usize);
    let mut diffs = 0;
    let mut cases = 0;
    let commands: [&[u8]; 3] = [b"\0", b"exit 3\0", b"echo x > nul\0"];
    for (k, c) in commands.iter().enumerate() {
        let c = if k == 0 { 0 } else { c.as_ptr() as u32 };
        *ERRNO = 0;
        let ra = o_system(c);
        let ea = *ERRNO;
        *ERRNO = 0;
        let rb = vc6spawn::system(c);
        let eb = *ERRNO;
        cases += 1;
        if ra != rb || ea != eb {
            first_diffs(&mut diffs, || format!("system #{}: {} errno {} / {} errno {}", k, ra, ea, rb, eb));
        }
    }
    let cmd = b"C:\\Windows\\System32\\cmd.exe\0".as_ptr() as u32;
    let (a0, a1, a2) = (b"cmd\0".as_ptr() as u32, b"/c\0".as_ptr() as u32, b"exit 5\0".as_ptr() as u32);
    let missing = b"crt_selftest_missing\0".as_ptr() as u32;
    let mut out = [(0, 0, 0, 0); 2];
    for (k, f) in [o_spawnlp, r_spawnlp].iter().enumerate() {
        *ERRNO = 0;
        let r = f(0, cmd, a0, a1, a2, 0u32);
        let e = *ERRNO;
        *ERRNO = 0;
        let rm = f(0, missing, missing, 0u32);
        out[k] = (r, e, rm, *ERRNO);
    }
    cases += 2;
    if out[0] != out[1] {
        first_diffs(&mut diffs, || format!("spawnlp (exit 5, missing): original {:?} / rust {:?}", out[0], out[1]));
    }
    report("system and spawnlp", cases, diffs);
}

/// `_CIpow` (st1 ^ st0, result in st0) through the routine at `f`, with errno and the FPU status after it.
unsafe fn pow_at(f: u32, base: f64, exp: f64) -> (u64, i32) {
    *(0xde2f8c as *mut i32) = 0;
    let mut v = [base, exp, 0.0];
    core::arch::asm!(
        "fld qword ptr [edi]",
        "fld qword ptr [edi + 8]",
        "call {f}",
        "fstp qword ptr [edi + 16]",
        in("edi") v.as_mut_ptr(),
        f = in(reg) f,
        clobber_abi("C"),
    );
    (v[2].to_bits(), *(0xde2f8c as *const i32))
}

/// `_ftol` (st0 to edx:eax) through the routine at `f`.
unsafe fn ftol_at(f: u32, x: f64) -> u64 {
    let v = [x];
    let (lo, hi): (u32, u32);
    core::arch::asm!(
        "fld qword ptr [ecx]",
        "call {f}",
        in("ecx") v.as_ptr(),
        f = in(reg) f,
        lateout("eax") lo,
        lateout("edx") hi,
        clobber_abi("C"),
    );
    (hi as u64) << 32 | lo as u64
}

unsafe fn test_math(rng: &mut Rng) {
    let mut diffs = 0;
    let cases = 400_000;
    let special = [0.0, -0.0, 1.0, -1.0, 2.0, 0.5, -2.5, 10.0, 1e308, -1e308, 1e-310, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 3.0, 100.0];
    let pick = |rng: &mut Rng| -> f64 {
        match rng.below(5) {
            0 => special[rng.below(special.len() as u64) as u32 as usize],
            1 => (rng.below(2001) as f64 - 1000.0) / 8.0,
            2 => rng.below(40) as f64 - 10.0,
            _ => f64::from_bits(rng.next()),
        }
    };
    for case in 0..cases {
        let (b, e) = (pick(rng), pick(rng));
        let o = pow_at(0x945ff0, b, e);
        let r = pow_at(crate::vc6math::entry(0x945ff0), b, e);
        if o != r {
            first_diffs(&mut diffs, || format!("pow case {} {:e} ^ {:e}: {:#x} errno {} / {:#x} errno {}", case, b, e, o.0, o.1, r.0, r.1));
        }
        let x = pick(rng);
        let (o, r) = (ftol_at(0x945640, x), ftol_at(crate::vc6math::entry(0x945640), x));
        if o != r {
            first_diffs(&mut diffs, || format!("ftol case {} {:e}: {:#x} / {:#x}", case, x, o, r));
        }
    }
    report("pow and ftol", cases, diffs);
}

/// Runs every self-test.
pub unsafe fn run() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    vc6print::self_test(2_000_000);
    test_qsort(&mut rng);
    test_strings(&mut rng);
    test_status();
    test_jump();
    test_math(&mut rng);
    test_scan(&mut rng);
    test_time(&mut rng);
    test_files(&mut rng);
    test_spawn();
}
