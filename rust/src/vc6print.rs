//! The C runtime's formatted output (Visual C++ 6: output.c, cvt.c, x10fout.c, tenpow.c, mantold.c), for the
//! standalone exe (docs/EXE_INDEPENDENTE.en.md §1.2): `sprintf`, `vsprintf` and the `_output` engine they share,
//! with the floating-point conversion the original makes (a double to 80 bits, 17 significant digits through 96-bit
//! mantissas and the power-of-ten tables of `.rdata`, then the digit string rounded half up). The text goes into
//! screens, news and the save, so it must come out byte for byte as the original's.
//!
//! Everything works on the CRT's own globals at their original addresses (`g_fmt`, `g_pflt`, the static FOS and STRFLT
//! of `_fltout2`...), and the format state machine reads the original's tables (`__lookuptable`, 0x971434/0x971454).

use crate::registro::linha;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

unsafe fn rd(a: u32) -> u32 {
    *(a as *const u32)
}

unsafe fn rd8(a: u32) -> u8 {
    *(a as *const u8)
}

unsafe fn wr8(a: u32, v: u8) {
    *(a as *mut u8) = v;
}

/// The text of a `%s`. Windows never maps the first 64 KB of a process, so a value there is a gender or a stray word that
/// a call gives in a text's place, and the original closes the game reading it. Here it is written as a null text is,
/// with a line in the log.
unsafe fn text_or_null(p: u32, null: u32) -> u32 {
    static SEEN: AtomicU32 = AtomicU32::new(0);
    if p >= 0x10000 {
        return p;
    }
    if p != 0 && SEEN.fetch_add(1, Relaxed) < 10 {
        linha(&format!("fix 0x947c67: a %s was given {p:#x}: written as a null text"));
    }
    rd(null)
}

#[test]
fn a_gender_in_the_place_of_a_text_is_a_null_text() {
    let null = 0x12345678u32;
    let at = core::ptr::addr_of!(null) as u32;
    unsafe { assert_eq!([text_or_null(0, at), text_or_null(1, at), text_or_null(at, at)], [null, null, at]) };
}

unsafe fn strlen(p: u32) -> u32 {
    let mut n = 0;
    while rd8(p + n) != 0 {
        n += 1;
    }
    n
}

const LC_HANDLE_CTYPE: u32 = 0xde3048;
const LC_CODEPAGE: u32 = 0xde3058;
const MB_CUR_MAX: u32 = 0xad91dc;
const PCTYPE_PTR: u32 = 0xad8fd0; // _pctype
const DECIMAL_POINT: u32 = 0xad91e0; // *__decimal_point
const ERRNO: u32 = 0xde2f8c;
const NULL_STRING: u32 = 0xad6c48; // "(null)"
const NULL_WIDE_STRING: u32 = 0xad6c4c; // L"(null)"
const G_FMT: u32 = 0xde3028; // g_fmt (byte)
const G_PFLT: u32 = 0xde3024; // g_pflt
const G_MAGNITUDE: u32 = 0xde302c; // g_magnitude
const G_ROUND_EXPANSION: u32 = 0xde3030; // g_round_expansion (byte)
const FOS: u32 = 0xde3260; // the static FOS of _fltout2: exp (i16), sign, ManLen, man[]
const STRFLT: u32 = 0xde3280; // the static STRFLT of _fltout2: sign, decpt, flag, mantissa
const FLSBUF: u32 = 0x947b52; // _flsbuf

// ---------- 96-bit mantissas (_LDBL12) ----------

type Ld12 = [u8; 12];

fn w16(x: &Ld12, o: u32) -> u16 {
    u16::from_le_bytes([x[o as usize], x[(o + 1) as usize]])
}

fn set16(x: &mut Ld12, o: u32, v: u16) {
    x[o as usize..(o + 2) as usize].copy_from_slice(&v.to_le_bytes());
}

fn w32(x: &Ld12, o: u32) -> u32 {
    u32::from_le_bytes([x[o as usize], x[(o + 1) as usize], x[(o + 2) as usize], x[(o + 3) as usize]])
}

fn set32(x: &mut Ld12, o: u32, v: u32) {
    x[o as usize..(o + 4) as usize].copy_from_slice(&v.to_le_bytes());
}

/// `__addl` (0x951f87): the sum and whether it carried.
fn addl(x: u32, y: u32, sum: &mut u32) -> bool {
    let r = x.wrapping_add(y);
    *sum = r;
    r < x || r < y
}

/// `__add_12` (0x951fa8).
fn add_12(x: &mut Ld12, y: &Ld12) {
    let mut s = 0;
    if addl(w32(x, 0), w32(y, 0), &mut s) {
        set32(x, 0, s);
        let mut t = 0;
        if addl(w32(x, 4), 1, &mut t) {
            { let v = w32(x, 8).wrapping_add(1); set32(x, 8, v); }
        }
        set32(x, 4, t);
    } else {
        set32(x, 0, s);
    }
    let mut t = 0;
    if addl(w32(x, 4), w32(y, 4), &mut t) {
        { let v = w32(x, 8).wrapping_add(1); set32(x, 8, v); }
    }
    set32(x, 4, t);
    let mut u = 0;
    addl(w32(x, 8), w32(y, 8), &mut u);
    set32(x, 8, u);
}

/// `__shl_12` (0x952006).
fn shl_12(x: &mut Ld12) {
    let (a, b, c) = (w32(x, 0), w32(x, 4), w32(x, 8));
    set32(x, 0, a << 1);
    set32(x, 4, b << 1 | a >> 31);
    set32(x, 8, c << 1 | b >> 31);
}

/// `__shr_12` (0x952034).
fn shr_12(x: &mut Ld12) {
    let (a, b, c) = (w32(x, 0), w32(x, 4), w32(x, 8));
    set32(x, 4, b >> 1 | c << 31);
    set32(x, 0, a >> 1 | b << 31);
    set32(x, 8, c >> 1);
}

/// `__ld12mul` (0x952f86): x *= y, as the original (16-bit partial products, sticky bit, round to nearest).
fn ld12mul(px: &mut Ld12, py: &Ld12) {
    let mut temp: Ld12 = [0; 12];
    let mut sticky = 0u32;
    let mut expx = w16(px, 10);
    let mut expy = w16(py, 10);
    let sign = (expx ^ expy) & 0x8000;
    expx &= 0x7fff;
    expy &= 0x7fff;
    let mut expsum = expx as u32 + expy as u32;
    if expx >= 0x7fff || expy >= 0x7fff || expsum as u16 > 0xbffd {
        set32(px, 4, 0);
        set32(px, 0, 0);
        set32(px, 8, if sign != 0 { 0xffff_8000 } else { 0x7fff_8000 });
        return;
    }
    if expsum as u16 <= 0x3fbf {
        *px = [0; 12];
        return;
    }
    let zero = |x: &Ld12| w32(x, 8) & 0x7fff_ffff == 0 && w32(x, 4) == 0 && w32(x, 0) == 0;
    if expx == 0 {
        expsum += 1;
        if zero(px) {
            set16(px, 10, 0);
            return;
        }
    }
    if expy == 0 {
        expsum += 1;
        if zero(py) {
            *px = [0; 12];
            return;
        }
    }
    let mut roffs = 0u32;
    for i in 0..5u32 {
        let (mut poffs, mut qoffs) = (i * 2, 8u32);
        for _ in 0..5 - i {
            let prod = w16(px, poffs) as u32 * w16(py, qoffs) as u32;
            let mut r = 0;
            if addl(w32(&temp, roffs), prod, &mut r) {
                set32(&mut temp, roffs, r);
                { let v = w16(&temp, roffs + 4).wrapping_add(1); set16(&mut temp, roffs + 4, v); }
            } else {
                set32(&mut temp, roffs, r);
            }
            poffs += 2;
            qoffs -= 2;
        }
        roffs += 2;
    }
    let mut e = expsum.wrapping_add(0xc002) as u16 as i16; // - LD_BIASM1, as a 16-bit value
    while e > 0 && temp[11] & 0x80 == 0 {
        shl_12(&mut temp);
        e = e.wrapping_sub(1);
    }
    if e <= 0 {
        e = e.wrapping_sub(1);
        if e < 0 {
            let mut n = -(e as i32);
            e = 0;
            while n > 0 {
                if temp[0] & 1 != 0 {
                    sticky += 1;
                }
                shr_12(&mut temp);
                n -= 1;
            }
            if sticky != 0 {
                temp[0] |= 1;
            }
        }
    }
    if w16(&temp, 0) > 0x8000 || w32(&temp, 0) & 0x1ffff == 0x18000 {
        if w32(&temp, 2) == u32::MAX {
            set32(&mut temp, 2, 0);
            if w32(&temp, 6) == u32::MAX {
                set32(&mut temp, 6, 0);
                if w16(&temp, 10) == 0xffff {
                    e = e.wrapping_add(1);
                    set16(&mut temp, 10, 0x8000);
                } else {
                    { let v = w16(&temp, 10).wrapping_add(1); set16(&mut temp, 10, v); }
                }
            } else {
                { let v = w32(&temp, 6).wrapping_add(1); set32(&mut temp, 6, v); }
            }
        } else {
            { let v = w32(&temp, 2).wrapping_add(1); set32(&mut temp, 2, v); }
        }
    }
    if e as u16 >= 0x7fff {
        set32(px, 4, 0);
        set32(px, 0, 0);
        set32(px, 8, if sign != 0 { 0xffff_8000 } else { 0x7fff_8000 });
        return;
    }
    set16(px, 0, w16(&temp, 2));
    set32(px, 2, w32(&temp, 4));
    set32(px, 6, w32(&temp, 8));
    set16(px, 10, e as u16 | sign);
}

/// `__multtenpow12` (0x9531a6): x *= 10^pow through the original's tables (`_pow10pos`, `_pow10neg`).
unsafe fn multtenpow12(x: &mut Ld12, pow: i32, mult12: bool) {
    let mut table = 0xad9998u32 - 0x60;
    let mut pow = pow;
    if pow == 0 {
        return;
    }
    if pow < 0 {
        pow = -pow;
        table = 0xad9af8 - 0x60;
    }
    if !mult12 {
        set16(x, 0, 0);
    }
    while pow != 0 {
        table += 0x54;
        let last3 = (pow & 7) as u32;
        pow >>= 3;
        if last3 == 0 {
            continue;
        }
        let mut entry: Ld12 = *((table + last3 * 12) as *const Ld12);
        if w16(&entry, 0) >= 0x8000 {
            { let v = w32(&entry, 2).wrapping_sub(1); set32(&mut entry, 2, v); } // the unrounded value
        }
        ld12mul(x, &entry);
    }
}

/// `__dtold` (0x94fba8): a double to the 10-byte long double (lo, hi, exponent and sign).
fn dtold(d: u64) -> (u32, u32, u16) {
    let hiw = (d >> 32) as u32;
    let sign = ((hiw >> 16) & 0x8000) as u16;
    let e11 = (hiw >> 20) & 0x7ff;
    let mut lo = d as u32;
    let mut mh = hiw & 0xfffff;
    let mut intbit = 0x8000_0000u32;
    let mut exp: u32;
    if e11 == 0 {
        if mh == 0 && lo == 0 {
            return (0, 0, 0);
        }
        exp = 0x3c01;
        intbit = 0;
    } else if e11 == 0x7ff {
        exp = 0x7fff;
    } else {
        exp = e11 + 0x3c00;
    }
    let mut hi = (mh << 11) | (lo >> 21) | intbit;
    lo <<= 11;
    while hi & 0x8000_0000 == 0 {
        hi = hi << 1 | lo >> 31;
        lo <<= 1;
        exp = exp.wrapping_add(0xffff);
    }
    mh = 0;
    let _ = mh;
    (lo, hi, (exp as u16) | sign)
}

/// `$I10_OUTPUT` (0x9525f9): `ndigits` significant digits of the long double into the FOS at `fos` (exponent, sign,
/// length, digits), rounded half up on the string. Returns 0 for the special values (INF, NAN...), else 1.
unsafe fn i10_output(lo: u32, hi: u32, exp_sign: u16, ndigits: i32, flags: u32, fos: u32) -> i32 {
    let one_tenth: Ld12 = [0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xfb, 0x3f];
    let mut retval = 1;
    let expn = exp_sign & 0x7fff;
    wr8(fos + 2, if exp_sign & 0x8000 != 0 { b'-' } else { b' ' });
    let man = fos + 4;
    let zero_result = |fos: u32| {
        *(fos as *mut i16) = 0;
        wr8(fos + 2, b' ');
        wr8(fos + 3, 1);
        wr8(fos + 4, b'0');
        wr8(fos + 5, 0);
        1
    };
    if expn == 0 && hi == 0 && lo == 0 {
        return zero_result(fos);
    }
    if expn == 0x7fff {
        *(fos as *mut i16) = 1;
        let inf = hi == 0x8000_0000 && lo == 0;
        let (s, n): (&[u8], u8) = if !inf && hi & 0x4000_0000 == 0 {
            (b"1#SNAN\0", 6)
        } else if exp_sign & 0x8000 != 0 && hi == 0xc000_0000 && lo == 0 {
            (b"1#IND\0", 5)
        } else if inf {
            (b"1#INF\0", 5)
        } else {
            (b"1#QNAN\0", 6)
        };
        core::ptr::copy_nonoverlapping(s.as_ptr(), man as *mut u8, s.len());
        wr8(fos + 3, n);
        return 0;
    }
    // the decimal exponent's estimate
    let e = expn as u32;
    let est = ((e >> 8) + (hi >> 24) * 2).wrapping_mul(0x4d).wrapping_add(e.wrapping_mul(0x4d10)).wrapping_sub(0x134312f4) as i32 >> 16;
    let mut r = est as i16;
    let mut tmp: Ld12 = [0; 12];
    set32(&mut tmp, 2, lo);
    set32(&mut tmp, 6, hi);
    set16(&mut tmp, 10, expn);
    multtenpow12(&mut tmp, -(r as i32), true);
    if w16(&tmp, 10) >= 0x3fff {
        r += 1;
        ld12mul(&mut tmp, &one_tenth);
    }
    *(fos as *mut i16) = r;
    let mut nd = ndigits;
    if flags & 1 != 0 {
        nd += r as i32;
        if nd <= 0 {
            return zero_result(fos);
        }
    }
    if nd > 21 {
        nd = 21;
    }
    let mut shift = w16(&tmp, 10) as i32 - 0x3ffe;
    set16(&mut tmp, 10, 0);
    for _ in 0..8 {
        shl_12(&mut tmp);
    }
    if shift < 0 {
        shift = (-shift) & 0xff;
        while shift > 0 {
            shr_12(&mut tmp);
            shift -= 1;
        }
    }
    let mut p = man;
    for _ in 0..nd + 1 {
        let copy = tmp;
        shl_12(&mut tmp);
        shl_12(&mut tmp);
        add_12(&mut tmp, &copy);
        shl_12(&mut tmp);
        let digit = tmp[11];
        tmp[11] = 0;
        wr8(p, digit + b'0');
        p += 1;
    }
    let mut q = p - 2;
    if rd8(p - 1) >= b'5' {
        while q >= man && rd8(q) == b'9' {
            wr8(q, b'0');
            q -= 1;
        }
        if q < man {
            q += 1;
            *(fos as *mut i16) += 1;
        }
        wr8(q, rd8(q) + 1);
    } else {
        while q >= man && rd8(q) == b'0' {
            q -= 1;
        }
        if q < man {
            return zero_result(fos);
        }
    }
    let len = (q - man + 1) as u8;
    wr8(fos + 3, len);
    wr8(man + len as u32, 0);
    let _ = &mut retval;
    retval
}

/// `_fltout2` (0x94fb44): the STRFLT of a double (17 digits), in the static FOS and STRFLT.
unsafe fn fltout2(d: u64) -> u32 {
    // the callers pass the value through the x87 (`fld`/`fstp qword`), which makes a signalling NaN quiet
    let d = if d >> 52 & 0x7ff == 0x7ff && d & 0xf_ffff_ffff_ffff != 0 { d | 1 << 51 } else { d };
    let (lo, hi, es) = dtold(d);
    let flag = i10_output(lo, hi, es, 17, 0, FOS);
    *((STRFLT + 8) as *mut i32) = flag;
    *(STRFLT as *mut i32) = rd8(FOS + 2) as i8 as i32;
    *((STRFLT + 4) as *mut i32) = *(FOS as *const i16) as i32;
    *((STRFLT + 0xc) as *mut u32) = FOS + 4;
    STRFLT
}

fn sign_of(pflt: u32) -> u32 {
    unsafe { (*(pflt as *const i32) == b'-' as i32) as u32 }
}

fn decpt(pflt: u32) -> i32 {
    unsafe { *((pflt + 4) as *const i32) }
}

/// `_shift` (0x94ab27): moves the string `dist` places to the right (with its null).
unsafe fn shift(s: u32, dist: u32) {
    if dist != 0 {
        core::ptr::copy(s as *const u8, (s + dist) as *mut u8, (strlen(s) + 1) as usize);
    }
}

/// `_fptostr` (0x94facd): `digits` digits of the mantissa into `buf` (after a leading '0' for the carry), rounded
/// half up; a carry into the leading '0' raises `decpt`, otherwise the '0' is dropped.
unsafe fn fptostr(buf: u32, digits: i32, pflt: u32) {
    let mut mantissa = rd(pflt + 0xc);
    wr8(buf, b'0');
    let mut p = buf + 1;
    if digits > 0 {
        for _ in 0..digits {
            let c = rd8(mantissa);
            if c != 0 {
                wr8(p, c);
                mantissa += 1;
            } else {
                wr8(p, b'0');
            }
            p += 1;
        }
    }
    wr8(p, 0);
    if digits >= 0 && rd8(mantissa) >= b'5' {
        p -= 1;
        while rd8(p) == b'9' {
            wr8(p, b'0');
            p -= 1;
        }
        wr8(p, rd8(p) + 1);
    }
    if rd8(buf) == b'1' {
        *((pflt + 4) as *mut i32) += 1;
    } else {
        core::ptr::copy((buf + 1) as *const u8, buf as *mut u8, (strlen(buf + 1) + 1) as usize);
    }
}

/// `_cftoe2`: the exponent form of the digits already in `buf`.
unsafe fn cftoe2(buf: u32, ndec: i32, caps: i32, pflt: u32, g_fmt: bool) {
    let mut p = buf;
    if sign_of(pflt) == 1 {
        wr8(p, b'-');
        p += 1;
    }
    if ndec > 0 {
        wr8(p, rd8(p + 1));
        p += 1;
        wr8(p, rd8(DECIMAL_POINT));
    }
    let e = p + ndec as u32 + (!g_fmt) as u32;
    core::ptr::copy_nonoverlapping(b"e+000\0".as_ptr(), e as *mut u8, 6);
    let mut q = e;
    if caps != 0 {
        wr8(q, b'E');
    }
    q += 1;
    if rd8(rd(pflt + 0xc)) != b'0' {
        let mut exp = decpt(pflt) - 1;
        if exp < 0 {
            exp = -exp;
            wr8(q, b'-');
        }
        q += 1;
        if exp >= 100 {
            wr8(q, rd8(q) + (exp / 100) as u8);
            exp %= 100;
        }
        q += 1;
        if exp >= 10 {
            wr8(q, rd8(q) + (exp / 10) as u8);
            exp %= 10;
        }
        wr8(q + 1, rd8(q + 1) + exp as u8);
    }
}

/// `_cftoe` (0x94a80f).
unsafe fn cftoe(value: u32, buf: u32, ndec: i32, caps: i32) -> u32 {
    let pflt;
    if rd8(G_FMT) != 0 {
        pflt = rd(G_PFLT);
        shift(buf + sign_of(pflt), (ndec > 0) as u32);
    } else {
        pflt = fltout2(*(value as *const u64));
        fptostr(buf + sign_of(pflt) + (ndec > 0) as u32, ndec + 1, pflt);
    }
    cftoe2(buf, ndec, caps, pflt, rd8(G_FMT) != 0);
    buf
}

/// `_cftof` (0x94a913).
unsafe fn cftof(value: u32, buf: u32, ndec: i32) -> u32 {
    let pflt;
    let mut ndec = ndec;
    if rd8(G_FMT) != 0 {
        pflt = rd(G_PFLT);
        if rd(G_MAGNITUDE) as i32 == ndec {
            let p = rd(G_MAGNITUDE).wrapping_add(buf + sign_of(pflt));
            wr8(p, b'0');
            wr8(p + 1, 0);
        }
    } else {
        pflt = fltout2(*(value as *const u64));
        fptostr(buf + sign_of(pflt), ndec + decpt(pflt), pflt);
    }
    let mut p = buf;
    if sign_of(pflt) == 1 {
        wr8(p, b'-');
        p += 1;
    }
    if decpt(pflt) <= 0 {
        shift(p, 1);
        wr8(p, b'0');
        p += 1;
    } else {
        p += decpt(pflt) as u32;
    }
    if ndec > 0 {
        shift(p, 1);
        wr8(p, rd8(DECIMAL_POINT));
        p += 1;
        let d = decpt(pflt);
        if d < 0 {
            if rd8(G_FMT) != 0 || ndec >= -d {
                ndec = -d;
            }
            shift(p, ndec as u32);
            core::ptr::write_bytes(p as *mut u8, b'0', ndec as u32 as usize);
        }
    }
    buf
}

/// `_cftog` (0x94a9f1): `%g`, through `_cftoe` or `_cftof` with the digits already made (`g_fmt`).
unsafe fn cftog(value: u32, buf: u32, ndec: i32, caps: i32) -> u32 {
    let pflt = fltout2(*(value as *const u64));
    *(G_PFLT as *mut u32) = pflt;
    *(G_MAGNITUDE as *mut i32) = decpt(pflt) - 1;
    let mut p = buf + sign_of(pflt);
    fptostr(p, ndec, pflt);
    let expansion = (rd(G_MAGNITUDE) as i32) < decpt(pflt) - 1;
    wr8(G_ROUND_EXPANSION, expansion as u8);
    let mag = decpt(pflt) - 1;
    *(G_MAGNITUDE as *mut i32) = mag;
    if mag < -4 || mag >= ndec {
        wr8(G_FMT, 1);
        cftoe(value, buf, ndec, caps);
        wr8(G_FMT, 0);
    } else {
        if expansion {
            // the rounding added a digit: drop the last one
            while rd8(p) != 0 {
                p += 1;
            }
            wr8(p - 1, 0);
        }
        wr8(G_FMT, 1);
        cftof(value, buf, ndec);
        wr8(G_FMT, 0);
    }
    buf
}

/// `_cfltcvt` (0x94aad6): 'e'/'E', 'f', or 'g'/'G'.
unsafe extern "C" fn cfltcvt(value: u32, buf: u32, format: i32, precision: i32, caps: i32) -> u32 {
    if format == b'e' as i32 || format == b'E' as i32 {
        cftoe(value, buf, precision, caps)
    } else if format == b'f' as i32 {
        cftof(value, buf, precision)
    } else {
        cftog(value, buf, precision, caps)
    }
}

/// `_cropzeros` (0x94a76b): the trailing zeros of the fraction (and a lone decimal point) go.
unsafe extern "C" fn cropzeros(buf: u32) {
    let dp = rd8(DECIMAL_POINT);
    let mut p = buf;
    while rd8(p) != 0 && rd8(p) != dp {
        p += 1;
    }
    if rd8(p) == 0 {
        return;
    }
    p += 1;
    while rd8(p) != 0 && rd8(p) != b'e' && rd8(p) != b'E' {
        p += 1;
    }
    let mut stop = p;
    p -= 1;
    while rd8(p) == b'0' {
        p -= 1;
    }
    if rd8(p) == dp {
        p -= 1;
    }
    loop {
        p += 1;
        let c = rd8(stop);
        wr8(p, c);
        stop += 1;
        if c == 0 {
            break;
        }
    }
}

/// `_forcdecpt` (0x94a711): a decimal point after the integer digits ('#' with precision 0).
unsafe extern "C" fn forcdecpt(buf: u32) {
    let mut p = buf;
    let lower = |c: u8| if c.is_ascii_uppercase() { c + 0x20 } else { c };
    if lower(rd8(p)) != b'e' {
        loop {
            p += 1;
            let digit = if rd(MB_CUR_MAX) > 1 { stop_locale() } else { *((rd(PCTYPE_PTR) + rd8(p) as i8 as i32 as u32 * 2) as *const u16) & 4 != 0 };
            if !digit {
                break;
            }
        }
    }
    let mut hold = rd8(p);
    wr8(p, rd8(DECIMAL_POINT));
    loop {
        p += 1;
        let next = rd8(p);
        wr8(p, hold);
        hold = next;
        if rd8(p) == 0 {
            break;
        }
    }
}

unsafe fn stop_locale() -> bool {
    linha("crt: a multibyte locale is in use in the formatted output, which the port does not cover");
    if crate::standalone::active() {
        crate::standalone::stop(0x947c67, true)
    }
    std::process::abort()
}

// ---------- _output ----------

/// `wctomb` (0x94eca1, cdecl).
pub unsafe extern "C" fn wctomb(s: u32, wc: u32) -> i32 {
    if s == 0 {
        return 0;
    }
    let wc = wc as u16;
    if rd(LC_HANDLE_CTYPE) == 0 {
        if wc > 0xff {
            *(ERRNO as *mut u32) = 42;
            return -1;
        }
        wr8(s, wc as u8);
        return 1;
    }
    let mut defused = 0i32;
    type W2M = unsafe extern "system" fn(u32, u32, *const u16, i32, u32, i32, u32, *mut i32) -> i32;
    let w2m: W2M = core::mem::transmute(rd(0x9670d8) as usize);
    let n = w2m(rd(LC_CODEPAGE) as u32, 0x220, &wc, 1, s, rd(MB_CUR_MAX) as i32, 0, &mut defused);
    if n == 0 || defused != 0 {
        *(ERRNO as *mut u32) = 42;
        return -1;
    }
    n
}

/// `write_char` (0x9483a8): one byte into the stream (`_flsbuf` when its buffer is full).
unsafe fn write_char(ch: i32, stream: u32, count: &mut i32) {
    let cnt = (stream + 4) as *mut i32;
    *cnt -= 1;
    let r = if *cnt >= 0 {
        let ptr = stream as *mut u32;
        wr8(*ptr, ch as u8);
        *ptr += 1;
        ch as u8 as i32
    } else {
        core::mem::transmute::<usize, unsafe extern "C" fn(i32, u32) -> i32>(FLSBUF as usize)(ch, stream)
    };
    if r == -1 {
        *count = -1;
    } else {
        *count += 1;
    }
}

unsafe fn write_multi_char(ch: i32, n: i32, stream: u32, count: &mut i32) {
    let mut n = n;
    while n > 0 {
        n -= 1;
        write_char(ch, stream, count);
        if *count == -1 {
            break;
        }
    }
}

unsafe fn write_string(s: u32, n: i32, stream: u32, count: &mut i32) {
    let mut n = n;
    let mut p = s;
    while n > 0 {
        n -= 1;
        write_char(rd8(p) as i8 as i32, stream, count);
        p += 1;
        if *count == -1 {
            break;
        }
    }
}

const FL_SIGN: u32 = 0x1;
const FL_SIGNSP: u32 = 0x2;
const FL_LEFT: u32 = 0x4;
const FL_LEADZERO: u32 = 0x8;
const FL_LONG: u32 = 0x10;
const FL_SHORT: u32 = 0x20;
const FL_SIGNED: u32 = 0x40;
const FL_ALTERNATE: u32 = 0x80;
const FL_NEGATIVE: u32 = 0x100;
const FL_FORCEOCTAL: u32 = 0x200;
const FL_WIDECHAR: u32 = 0x800;
const FL_I64: u32 = 0x8000;

/// Original: `_output` (0x947c67, cdecl): the printf engine. `ap` is the address of the first variable argument.
pub unsafe extern "C" fn output(stream: u32, format: u32, ap: u32) -> i32 {
    let mut ap = ap;
    let mut arg32 = || {
        let v = *(ap as *const u32);
        ap += 4;
        v
    };
    let mut fmt = format;
    let mut count: i32 = 0;
    let mut state: u32 = 0;
    let (mut flags, mut precision, mut width, mut prefixlen, mut textlen, mut text) = (0u32, 0i32, 0i32, 0i32, 0i32, 0u32);
    let (mut bufferiswide, mut no_output, mut capexp, mut hexadd, mut radix) = (false, false, 0i32, 0u8, 0u32);
    let mut prefix = [0u8; 2];
    let mut buffer = [0u8; 0x200];
    let buf = buffer.as_mut_ptr() as u32;
    loop {
        let ch = rd8(fmt);
        fmt += 1;
        if ch == 0 || count < 0 {
            break;
        }
        let class = if (0x20..=0x78).contains(&ch) { rd8(0x971434 + ch as u32) & 0xf } else { 0 };
        state = (rd8(0x971454 + class as u32 * 8 + state) as i8 >> 4) as u32;
        match state {
            0 => {
                // ST_NORMAL: the character itself (a lead byte with its trail)
                bufferiswide = false;
                if *((rd(PCTYPE_PTR) + ch as u32 * 2) as *const u16) & 0x8000 != 0 {
                    write_char(ch as i8 as i32, stream, &mut count);
                    let next = rd8(fmt);
                    fmt += 1;
                    write_char(next as i8 as i32, stream, &mut count);
                } else {
                    write_char(ch as i8 as i32, stream, &mut count);
                }
            }
            1 => {
                // ST_PERCENT
                precision = -1;
                capexp = 0;
                no_output = false;
                width = 0;
                prefixlen = 0;
                flags = 0;
                bufferiswide = false;
            }
            2 => {
                flags |= match ch {
                    b' ' => FL_SIGNSP,
                    b'#' => FL_ALTERNATE,
                    b'+' => FL_SIGN,
                    b'-' => FL_LEFT,
                    b'0' => FL_LEADZERO,
                    _ => 0,
                };
            }
            3 => {
                if ch == b'*' {
                    width = arg32() as i32;
                    if width < 0 {
                        flags |= FL_LEFT;
                        width = -width;
                    }
                } else {
                    width = width.wrapping_mul(10).wrapping_add(ch as i32 - 0x30);
                }
            }
            4 => precision = 0,
            5 => {
                if ch == b'*' {
                    precision = arg32() as i32;
                    if precision < 0 {
                        precision = -1;
                    }
                } else {
                    precision = precision.wrapping_mul(10).wrapping_add(ch as i32 - 0x30);
                }
            }
            6 => match ch {
                b'I' => {
                    if rd8(fmt) == b'6' && rd8(fmt + 1) == b'4' {
                        fmt += 2;
                        flags |= FL_I64;
                    } else {
                        // `I` not followed by 64: the original falls back to ST_NORMAL and writes the character
                        state = 0;
                        bufferiswide = false;
                        write_char(ch as i8 as i32, stream, &mut count);
                    }
                }
                b'h' => flags |= FL_SHORT,
                b'l' => flags |= FL_LONG,
                b'w' => flags |= FL_WIDECHAR,
                _ => {}
            },
            7 => {
                let mut c = ch;
                let mut integer = false;
                match c {
                    b'S' | b's' => {
                        if c == b'S' && flags & (FL_SHORT | FL_LONG | FL_WIDECHAR) == 0 {
                            flags |= FL_WIDECHAR;
                        }
                        let mut n = if precision == -1 { i32::MAX } else { precision };
                        let p = arg32() as u32;
                        if flags & (FL_LONG | FL_WIDECHAR) != 0 {
                            text = text_or_null(p, NULL_WIDE_STRING);
                            bufferiswide = true;
                            let mut q = text;
                            while n != 0 && *(q as *const u16) != 0 {
                                n -= 1;
                                q += 2;
                            }
                            textlen = ((q - text) >> 1) as i32;
                        } else {
                            text = text_or_null(p, NULL_STRING);
                            let mut q = text;
                            while n != 0 && rd8(q) != 0 {
                                n -= 1;
                                q += 1;
                            }
                            textlen = (q - text) as i32;
                        }
                    }
                    b'C' | b'c' => {
                        if c == b'C' && flags & (FL_SHORT | FL_LONG | FL_WIDECHAR) == 0 {
                            flags |= FL_WIDECHAR;
                        }
                        if flags & (FL_LONG | FL_WIDECHAR) != 0 {
                            let wc = arg32() & 0xffff;
                            textlen = wctomb(buf, wc);
                            if textlen < 0 {
                                no_output = true;
                            }
                        } else {
                            buffer[0] = arg32() as u8;
                            textlen = 1;
                        }
                        text = buf;
                    }
                    b'Z' => {
                        // ANSI_STRING / UNICODE_STRING
                        let p = arg32() as u32;
                        if p == 0 || rd(p + 4) == 0 {
                            text = rd(NULL_STRING);
                            textlen = strlen(text) as i32;
                        } else if flags & FL_WIDECHAR != 0 {
                            text = rd(p + 4);
                            textlen = (*(p as *const i16) as i32) >> 1;
                            bufferiswide = true;
                        } else {
                            bufferiswide = false;
                            text = rd(p + 4);
                            textlen = *(p as *const i16) as i32;
                        }
                    }
                    b'e' | b'f' | b'g' | b'E' | b'G' => {
                        if c == b'E' || c == b'G' {
                            capexp = 1;
                            c += 0x20;
                        }
                        flags |= FL_SIGNED;
                        text = buf;
                        if precision < 0 {
                            precision = 6;
                        } else if precision == 0 && c == b'g' {
                            precision = 1;
                        }
                        let value = [arg32(), arg32()];
                        cfltcvt(value.as_ptr() as u32, buf, c as i32, precision, capexp);
                        if flags & FL_ALTERNATE != 0 && precision == 0 {
                            forcdecpt(buf);
                        }
                        if c == b'g' && flags & FL_ALTERNATE == 0 {
                            cropzeros(buf);
                        }
                        if buffer[0] == b'-' {
                            flags |= FL_NEGATIVE;
                            text = buf + 1;
                        }
                        textlen = strlen(text) as i32;
                    }
                    b'd' | b'i' => {
                        flags |= FL_SIGNED;
                        radix = 10;
                        integer = true;
                    }
                    b'u' => {
                        radix = 10;
                        integer = true;
                    }
                    b'o' => {
                        radix = 8;
                        if flags & FL_ALTERNATE != 0 {
                            flags |= FL_FORCEOCTAL;
                        }
                        integer = true;
                    }
                    b'p' | b'X' | b'x' => {
                        if c == b'p' {
                            precision = 8;
                        }
                        hexadd = if c == b'x' { 0x27 } else { 7 };
                        radix = 16;
                        if flags & FL_ALTERNATE != 0 {
                            prefix = [b'0', hexadd + 0x51];
                            prefixlen = 2;
                        }
                        integer = true;
                    }
                    b'n' => {
                        let p = arg32() as u32;
                        if flags & FL_SHORT != 0 {
                            *(p as *mut u16) = count as u16;
                        } else {
                            *(p as *mut i32) = count;
                        }
                        no_output = true;
                    }
                    _ => {}
                }
                if integer {
                    let mut number: u64 = if flags & FL_I64 != 0 {
                        let lo = arg32() as u64;
                        let hi = arg32() as u64;
                        hi << 32 | lo
                    } else {
                        let v = arg32();
                        if flags & FL_SHORT != 0 {
                            if flags & FL_SIGNED != 0 { v as u16 as i16 as i64 as u64 } else { v as u16 as u64 }
                        } else if flags & FL_SIGNED != 0 {
                            v as i32 as i64 as u64
                        } else {
                            v as u64
                        }
                    };
                    if flags & FL_SIGNED != 0 && (number as i64) < 0 {
                        number = (number as i64).wrapping_neg() as u64;
                        flags |= FL_NEGATIVE;
                    }
                    if flags & FL_I64 == 0 {
                        number &= 0xffff_ffff;
                    }
                    if precision < 0 {
                        precision = 1;
                    } else {
                        flags &= !FL_LEADZERO;
                    }
                    if number == 0 {
                        prefixlen = 0;
                    }
                    let end = buf + 0x1ff;
                    let mut p = end;
                    loop {
                        let more = precision > 0;
                        precision -= 1;
                        if !more && number == 0 {
                            break;
                        }
                        let mut digit = (number % radix as u64) as u8 + b'0';
                        number /= radix as u64;
                        if digit > b'9' {
                            digit += hexadd;
                        }
                        wr8(p, digit);
                        p -= 1;
                    }
                    textlen = (end - p) as i32;
                    text = p + 1;
                    if flags & FL_FORCEOCTAL != 0 && (rd8(text) != b'0' || textlen == 0) {
                        text -= 1;
                        wr8(text, b'0');
                        textlen += 1;
                    }
                }
                if !no_output {
                    if flags & FL_SIGNED != 0 {
                        if flags & FL_NEGATIVE != 0 {
                            prefix[0] = b'-';
                            prefixlen = 1;
                        } else if flags & FL_SIGN != 0 {
                            prefix[0] = b'+';
                            prefixlen = 1;
                        } else if flags & FL_SIGNSP != 0 {
                            prefix[0] = b' ';
                            prefixlen = 1;
                        }
                    }
                    let padding = width - prefixlen - textlen;
                    if flags & (FL_LEFT | FL_LEADZERO) == 0 {
                        write_multi_char(b' ' as i32, padding, stream, &mut count);
                    }
                    write_string(prefix.as_ptr() as u32, prefixlen, stream, &mut count);
                    if flags & FL_LEADZERO != 0 && flags & FL_LEFT == 0 {
                        write_multi_char(b'0' as i32, padding, stream, &mut count);
                    }
                    if bufferiswide && textlen > 0 {
                        let mut p = text;
                        let mut n = textlen;
                        while n > 0 {
                            n -= 1;
                            let mut mb = [0u8; 8];
                            let k = wctomb(mb.as_mut_ptr() as u32, *(p as *const u16) as u32);
                            p += 2;
                            if k <= 0 {
                                break;
                            }
                            write_string(mb.as_ptr() as u32, k, stream, &mut count);
                        }
                    } else {
                        write_string(text, textlen, stream, &mut count);
                    }
                    if flags & FL_LEFT != 0 {
                        write_multi_char(b' ' as i32, padding, stream, &mut count);
                    }
                }
            }
            _ => {}
        }
    }
    count
}

/// Original: `vsprintf` (0x9470ce, cdecl): `_output` into a string stream of unlimited room, then the null.
pub unsafe extern "C" fn vsprintf(out: u32, format: u32, ap: u32) -> i32 {
    // FILE: _ptr, _cnt, _base, _flag (_IOWRT | _IOSTRG)
    let mut stream: [u32; 8] = [out, 0x7fff_ffff, out, 0x42, 0, 0, 0, 0];
    let s = stream.as_mut_ptr() as u32;
    let r = output(s, format, ap);
    stream[1] = stream[1].wrapping_sub(1);
    if (stream[1] as i32) >= 0 {
        wr8(stream[0], 0);
    } else {
        core::mem::transmute::<usize, unsafe extern "C" fn(i32, u32) -> i32>(FLSBUF as usize)(0, s);
    }
    r
}

// `sprintf` (0x944c9f, cdecl, variadic): the address of its first variable argument is the `va_list` of `vsprintf`.
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".globl _vc6_sprintf_entry",
    "_vc6_sprintf_entry:",
    "lea eax, [esp + 12]",
    "push eax",
    "push dword ptr [esp + 12]",
    "push dword ptr [esp + 12]",
    "call {vsprintf}",
    "add esp, 12",
    "ret",
    vsprintf = sym vsprintf,
);

#[cfg(target_arch = "x86")]
extern "C" {
    fn vc6_sprintf_entry();
}

/// The address of the `sprintf` entry (the trampoline above).
pub fn sprintf_entry() -> u32 {
    #[cfg(target_arch = "x86_64")]
    use crate::variadic_x64::sprintf as vc6_sprintf_entry;
    vc6_sprintf_entry as *const () as u32
}

// ---------- self-test against the original (DLL only) ----------

/// `crt_selftest.txt` next to the exe (DLL, first DirectDrawCreate): `n` random formats and values through the
/// original `vsprintf` and through this one; every difference goes to the log (the first 20 in full).
pub unsafe fn self_test(n: u32) {
    let original: unsafe extern "C" fn(u32, u32, u32) -> i32 = core::mem::transmute(0x9470ceu32 as usize);
    let mut seed = 0x1234_5678u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let flags = [&b""[..], b"-", b"+", b" ", b"#", b"0", b"-0", b"+0", b"# ", b"-#"];
    let widths = [&b""[..], b"1", b"5", b"8", b"12", b"20"];
    let precisions = [&b""[..], b".", b".0", b".1", b".2", b".3", b".6", b".10", b".15", b".17", b".20"];
    let kinds = [b'd', b'i', b'u', b'x', b'X', b'o', b'f', b'e', b'E', b'g', b'G', b'c', b's', b'p', b'%'];
    let words: [&[u8]; 6] = [b"Flamengo\0", b"\0", b"a\0", b"CM 01/02\0", b"Copa do Brasil 2001\0", b"\xe9t\xe9\0"];
    let (mut diffs, mut float_cases) = (0u32, 0u32);
    for case in 0..n {
        let k = kinds[(next() % kinds.len() as u64) as u32 as usize];
        let mut fmt: Vec<u8> = b"<%".to_vec();
        fmt.extend_from_slice(flags[(next() % flags.len() as u64) as u32 as usize]);
        fmt.extend_from_slice(widths[(next() % widths.len() as u64) as u32 as usize]);
        fmt.extend_from_slice(precisions[(next() % precisions.len() as u64) as u32 as usize]);
        let long64 = matches!(k, b'd' | b'i' | b'u' | b'x' | b'X' | b'o') && next() % 4 == 0;
        if long64 {
            fmt.extend_from_slice(b"I64");
        } else if matches!(k, b'd' | b'i' | b'u' | b'x' | b'X' | b'o') && next() % 4 == 0 {
            fmt.push(if next() % 2 == 0 { b'h' } else { b'l' });
        }
        fmt.push(k);
        fmt.extend_from_slice(b">\0");
        let mut args = [0u32; 4];
        match k {
            b'f' | b'e' | b'E' | b'g' | b'G' => {
                float_cases += 1;
                let bits = match next() % 6 {
                    0 => next(), // any pattern: NaN, infinities, subnormals included
                    1 => (((next() % 2000) as f64 - 1000.0) / [1.0, 2.0, 4.0, 8.0, 10.0, 100.0, 1000.0][(next() % 7) as u32 as usize]).to_bits(),
                    2 => ((next() % 10_000_000) as f64 * 0.001).to_bits(),
                    3 => (next() as i64 as f64 * 1e-12).to_bits(),
                    4 => [0.0f64, -0.0, 0.5, 1.5, 2.5, 0.125, 0.375, 9.995, 99.995, 1e21, 1e-5, 123456789.0][(next() % 12) as u32 as usize].to_bits(),
                    _ => f64::from_bits(next()).to_bits() & 0x7fff_ffff_ffff_ffff | (next() & 1) << 63,
                };
                args[0] = bits as u32;
                args[1] = (bits >> 32) as u32;
            }
            b's' => args[0] = words[(next() % words.len() as u64) as u32 as usize].as_ptr() as u32,
            b'c' => args[0] = (next() % 256) as u32,
            _ => {
                args[0] = next() as u32;
                args[1] = next() as u32;
                if next() % 3 == 0 {
                    args[0] %= 1000;
                    args[1] = 0;
                }
            }
        }
        let (mut a, mut b) = ([0u8; 0x200], [0u8; 0x200]);
        let ra = original(a.as_mut_ptr() as u32, fmt.as_ptr() as u32, args.as_ptr() as u32);
        let rb = vsprintf(b.as_mut_ptr() as u32, fmt.as_ptr() as u32, args.as_ptr() as u32);
        if ra != rb || a != b {
            diffs += 1;
            if diffs <= 20 {
                let s = |x: &[u8]| String::from_utf8_lossy(&x[..x.iter().position(|&c| c == 0).unwrap_or(x.len())]).into_owned();
                linha(&format!("crt selftest DIFFERENCE case {}: format {} args {:08x} {:08x}: original {:?} ({}), rust {:?} ({})",
                    case, s(&fmt), args[0], args[1], s(&a), ra, s(&b), rb));
            }
        }
    }
    linha(&format!("crt selftest: {} formats ({} with floating point), {} differences", n, float_cases, diffs));
}
