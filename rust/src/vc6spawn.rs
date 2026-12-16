//! The C runtime's child processes (Visual C++ 6: system.c, spawnlp.c, spawnvp.c, spawnve.c, dospawn.c, cenvarg.c,
//! getpath.c, and the MBCS searches _mbschr/_mbsrchr they use), for the standalone exe (docs/EXE_INDEPENDENTE.en.md
//! §1.2).
//!
//! On the CRT's own globals at their original addresses (`errno`, `_doserrno`, `_osver`, `__pioinfo`, `_aenvptr`) and
//! the original's constant strings, and through the original's import table, so Windows sees the same calls (command
//! line, inherited handle block in `lpReserved2`, creation flags) and the heap the same requests, in the same order.
//! The only callers in the game are `system` (0x9473ea) and `_spawnlp` (0x9533ca), which never pass an environment:
//! `envp` is always null on these paths.

use crate::vc6crt::{access, calloc, dosmaperr, free, getenv, iat, malloc, quick_exit, strchr};

unsafe fn rd(a: usize) -> usize {
    *(a as *const usize)
}

unsafe fn wr(a: usize, v: usize) {
    *(a as *mut usize) = v;
}

unsafe fn rd8(a: usize) -> u8 {
    *(a as *const u8)
}

unsafe fn wr8(a: usize, v: u8) {
    *(a as *mut u8) = v;
}

// the CRT's globals
const ERRNO: usize = 0xde2f8c;
const DOSERRNO: usize = 0xde2f90;
const OSVER_HI: usize = 0xde2f99; // high byte of _osver: 0x80 on Windows 9x
const AENVPTR: usize = 0xde2ff8; // _aenvptr
const ISMBCODEPAGE: usize = 0xde441c; // __ismbcodepage
const MBCTYPE: usize = 0xde4520; // _mbctype[257] (index c + 1)
const PIOINFO: usize = 0xde42e0; // __pioinfo[64]
const NHANDLE: usize = 0xde43e0; // _nhandle

// the original's strings
const S_COMSPEC: usize = 0x971414;
const S_SLASH_C: usize = 0x971410; // "/c"
const S_COMMAND_COM: usize = 0x971404;
const S_CMD_EXE: usize = 0x9713fc;
const S_PATH: usize = 0x97165c;
const S_DOT_BACKSLASH: usize = 0x971664; // ".\\"
const S_BACKSLASH: usize = 0x9c3730;
const EXT_FIRST: usize = 0xad9540; // .com .bat .exe .cmd: tried from the last
const EXT_LAST: usize = 0xad954c;

// the import table
const IAT_CREATE_PROCESS_A: usize = 0x967054;
const IAT_WAIT_FOR_SINGLE_OBJECT: usize = 0x967058;
const IAT_GET_EXIT_CODE_PROCESS: usize = 0x96705c;
const IAT_GET_LAST_ERROR: usize = 0x9670e8;
const IAT_CLOSE_HANDLE: usize = 0x9670ec;

const P_WAIT: i32 = 0;
const P_OVERLAY: i32 = 2;
const P_DETACH: i32 = 4;
const ENOENT: i32 = 2;
const EACCES: i32 = 13;

unsafe fn errno() -> i32 {
    rd(ERRNO) as i32
}

// strlen, strcpy and strcat (0x9488e0, 0x94c3a0, 0x94c3b0) as the routines below use them
unsafe fn strlen(p: usize) -> usize {
    let mut n = 0;
    while rd8(p + n) != 0 {
        n += 1;
    }
    n
}

unsafe fn strcpy(d: usize, s: usize) {
    let mut i = 0;
    loop {
        let c = rd8(s + i);
        wr8(d + i, c);
        if c == 0 {
            break;
        }
        i += 1;
    }
}

unsafe fn strcat(d: usize, s: usize) {
    strcpy(d + strlen(d), s);
}

unsafe fn lead_byte(c: u8) -> bool {
    rd8(MBCTYPE + 1 + c as usize) & 4 != 0
}

/// Original: `strrchr` (0x951ce0, cdecl): the last `c` (as a byte), the null included.
pub unsafe extern "C" fn strrchr(s: usize, c: i32) -> usize {
    let c = c as u8;
    let mut p = s + strlen(s);
    loop {
        if rd8(p) == c {
            return p;
        }
        if p == s {
            return 0;
        }
        p -= 1;
    }
}

/// Original: `_mbschr` (0x951300, cdecl): `strchr` unless the code page is multibyte; a lead byte pair is one character.
pub unsafe extern "C" fn mbschr(s: usize, c: u32) -> usize {
    if rd(ISMBCODEPAGE) == 0 {
        return strchr(s, c as i32);
    }
    let mut p = s;
    loop {
        let a = rd8(p) as u32;
        if a == 0 {
            return if c == 0 { p } else { 0 };
        }
        if lead_byte(a as u8) {
            let b = rd8(p + 1) as u32;
            p += 1;
            if b == 0 {
                return 0;
            }
            if c == (a << 8) | b {
                return p - 1;
            }
        } else if c == a {
            return p;
        }
        p += 1;
    }
}

/// Original: `_mbsrchr` (0x94e0f9, cdecl): `strrchr` unless the code page is multibyte. A lead byte before the null
/// counts as the null's match only when nothing was found before.
pub unsafe extern "C" fn mbsrchr(s: usize, c: u32) -> usize {
    if rd(ISMBCODEPAGE) == 0 {
        return strrchr(s, c as i32);
    }
    let mut found = 0;
    let mut p = s;
    loop {
        let mut b = rd8(p);
        let a = b as u32;
        if lead_byte(b) {
            b = rd8(p + 1);
            p += 1;
            if b == 0 {
                if found == 0 {
                    found = p;
                }
            } else if c == (a << 8) | b as u32 {
                found = p - 1;
            }
        } else if c == a {
            found = p;
        }
        p += 1;
        if b == 0 {
            return found;
        }
    }
}

/// Original: `_getpath` (0x95128c, cdecl): the next directory of a `;` list into `dst` (at most `n - 1` characters,
/// quotes removed); the rest of the list, or null at its end or when the directory does not fit.
pub unsafe extern "C" fn getpath(src: usize, dst: usize, n: u32) -> usize {
    let mut s = src;
    while rd8(s) == b';' {
        s += 1;
    }
    let mut save = s;
    let mut d = dst;
    let mut n = n.wrapping_sub(1);
    if n != 0 {
        'list: while rd8(s) != 0 && rd8(s) != b';' {
            if rd8(s) == b'"' {
                s += 1;
                loop {
                    let c = rd8(s);
                    if c == 0 || c == b'"' {
                        if c != 0 {
                            s += 1;
                        }
                        break;
                    }
                    wr8(d, c);
                    d += 1;
                    s += 1;
                    n -= 1;
                    if n == 0 {
                        save = s;
                        break 'list;
                    }
                }
            } else {
                wr8(d, rd8(s));
                d += 1;
                s += 1;
                n -= 1;
                if n == 0 {
                    save = s;
                    break 'list;
                }
            }
        }
        if save != s {
            while rd8(s) == b';' {
                s += 1;
            }
        }
    }
    wr8(d, 0);
    if save != s {
        s
    } else {
        0
    }
}

/// Original: `_cenvarg` (0x951552, cdecl): the command line (the arguments joined; the first ends in a null that
/// `_dospawn` turns into a space) and the environment block. Out of memory: `ENOMEM`, -1.
pub unsafe extern "C" fn cenvarg(argv: usize, envp: usize, argblk: *mut usize, envblk: *mut usize, _name: usize) -> i32 {
    let mut size = 2;
    let mut a = argv;
    while rd(a) != 0 {
        size += strlen(rd(a)) + 1;
        a += 4;
    }
    *argblk = malloc(size);
    if *argblk == 0 {
        *envblk = 0;
        wr(ERRNO, 12);
        wr(DOSERRNO, 8);
        return -1;
    }
    // ponytail: no caller passes an environment (see the module's header); the original's envp branch (which copies
    // the drive variables "=C:=..." of _aenvptr and the strings of envp) is not ported.
    debug_assert!(envp == 0);
    *envblk = 0;
    let mut p = *argblk;
    let mut a = argv;
    if rd(a) != 0 {
        strcpy(p, rd(a));
        p += strlen(rd(a)) + 1;
        a += 4;
    } else {
        p += 1;
    }
    while rd(a) != 0 {
        strcpy(p, rd(a));
        p += strlen(rd(a));
        wr8(p, b' ');
        a += 4;
        p += 1;
    }
    wr8(p - 1, 0);
    wr8(p, 0);
    free(rd(AENVPTR));
    wr(AENVPTR, 0);
    0
}

/// Original: `_dospawn` (0x951373, cdecl): `CreateProcessA` with the command line, inheriting the handles, whose
/// `_osfile` flags and handles go to the child in `lpReserved2`; `P_WAIT` waits and gives the exit code,
/// `P_OVERLAY` ends this process, `P_DETACH` runs it detached, the others give the process handle.
pub unsafe extern "C" fn dospawn(mode: i32, name: usize, argblk: usize, envblk: usize) -> i32 {
    let detach = mode == P_DETACH;
    if mode < 0 || mode > P_DETACH {
        wr(ERRNO, 22);
        wr(DOSERRNO, 0);
        return -1;
    }
    let mut p = argblk;
    while rd8(p) != 0 {
        while rd8(p) != 0 {
            p += 1;
        }
        if rd8(p + 1) != 0 {
            wr8(p, b' ');
        }
        p += 1;
    }
    let mut si = [0u32; 17]; // STARTUPINFOA
    si[0] = 0x44;
    let ioinfo = |fh: usize| rd(PIOINFO + (fh >> 5) * 4) + (fh & 0x1f) * 8;
    let mut nh = rd(NHANDLE);
    while nh != 0 && rd8(ioinfo(nh - 1) + 4) == 0 {
        nh -= 1;
    }
    let cb = (nh * 5 + 4) as u16;
    let reserved = calloc(cb as usize, 1);
    si[12] = (cb as u32) << 16; // cbReserved2 at 0x32
    si[13] = reserved as u32; // lpReserved2 at 0x34
    wr(reserved, nh);
    let flags = reserved + 4;
    let handles = reserved + 4 + nh;
    for fh in 0..nh {
        let e = ioinfo(fh);
        let f = rd8(e + 4);
        if f & 0x10 == 0 {
            wr8(flags + fh, f);
            ((handles + fh * 4) as *mut usize).write_unaligned(rd(e));
        } else {
            wr8(flags + fh, 0);
            ((handles + fh * 4) as *mut usize).write_unaligned(usize::MAX);
        }
    }
    let mut creation = 0u32;
    if detach {
        for fh in 0..nh.min(3) {
            wr8(flags + fh, 0);
            ((handles + fh * 4) as *mut usize).write_unaligned(usize::MAX);
        }
        creation = 8; // DETACHED_PROCESS
    }
    wr(ERRNO, 0);
    wr(DOSERRNO, 0);
    let mut pi = [0usize; 4]; // PROCESS_INFORMATION
    type CreateProcessA = unsafe extern "system" fn(usize, usize, usize, usize, i32, u32, usize, usize, usize, usize) -> i32;
    let ok = iat::<CreateProcessA>(IAT_CREATE_PROCESS_A)(name, argblk, 0, 0, 1, creation, envblk, 0, si.as_mut_ptr() as usize, pi.as_mut_ptr() as usize);
    let err = iat::<unsafe extern "system" fn() -> u32>(IAT_GET_LAST_ERROR)();
    free(reserved);
    if ok == 0 {
        dosmaperr(err);
        return -1;
    }
    if mode == P_OVERLAY {
        quick_exit(0);
    }
    let close = iat::<unsafe extern "system" fn(usize) -> i32>(IAT_CLOSE_HANDLE);
    let mut ret = argblk; // the original keeps the exit code in the argument's slot
    if mode == P_WAIT {
        iat::<unsafe extern "system" fn(usize, u32) -> u32>(IAT_WAIT_FOR_SINGLE_OBJECT)(pi[0], u32::MAX);
        iat::<unsafe extern "system" fn(usize, *mut usize) -> i32>(IAT_GET_EXIT_CODE_PROCESS)(pi[0], &mut ret);
        close(pi[0]);
    } else if mode == P_DETACH {
        close(pi[0]);
        ret = 0;
    } else {
        ret = pi[0];
    }
    close(pi[1]);
    ret as i32
}

/// Original: `_comexecmd` (0x94de8d, cdecl): `_cenvarg`, `_dospawn`, and the two blocks freed.
pub unsafe extern "C" fn comexecmd(mode: i32, name: usize, argv: usize, envp: usize) -> i32 {
    let (mut argblk, mut envblk) = (0, 0);
    if cenvarg(argv, envp, &mut argblk, &mut envblk, name) == -1 {
        return -1;
    }
    let r = dospawn(mode, name, argblk, envblk);
    free(envblk);
    free(argblk);
    r
}

/// Original: `_spawnve` (0x94dd44, cdecl): the program as given (".\" in front when it has no directory nor drive);
/// without an extension, `.cmd`, `.exe`, `.bat` and `.com` in this order, the first that exists.
pub unsafe extern "C" fn spawnve(mode: i32, name: usize, argv: usize, envp: usize) -> i32 {
    let mut path = name;
    let mut last = mbsrchr(name, b'\\' as u32);
    let slash = mbsrchr(name, b'/' as u32);
    if slash == 0 {
        if last == 0 {
            last = mbschr(name, b':' as u32);
            if last == 0 {
                path = malloc(strlen(name) + 3);
                if path == 0 {
                    return -1;
                }
                strcpy(path, S_DOT_BACKSLASH);
                strcat(path, name);
                last = path + 2;
            }
        }
    } else if last == 0 || slash > last {
        last = slash;
    }
    let mut rc = -1;
    if mbsrchr(last, b'.' as u32) != 0 {
        if access(path, 0) != -1 {
            rc = comexecmd(mode, path, argv, envp);
        }
    } else {
        let buf = malloc(strlen(path) + 5);
        if buf == 0 {
            return -1; // as the original: `path` is not freed here
        }
        strcpy(buf, path);
        let ext = buf + strlen(path);
        let mut e = EXT_LAST;
        while e >= EXT_FIRST {
            strcpy(ext, rd(e));
            if access(buf, 0) != -1 {
                rc = comexecmd(mode, buf, argv, envp);
                break;
            }
            e -= 4;
        }
        free(buf);
    }
    if path != name {
        free(path);
    }
    rc
}

/// Original: `_spawnvpe` (0x94dbe1, cdecl): `_spawnve`, and when the program is not found and has no '/', again in
/// each directory of `PATH` (a UNC directory goes on to the next one whatever the error).
pub unsafe extern "C" fn spawnvpe(mode: i32, name: usize, argv: usize, envp: usize) -> i32 {
    let mut rc = spawnve(mode, name, argv, envp);
    if rc != -1 || errno() != ENOENT || mbschr(name, b'/' as u32) != 0 {
        return rc;
    }
    let mut env = getenv(S_PATH);
    if env == 0 {
        return rc;
    }
    let buf = malloc(0x104);
    if buf == 0 {
        return rc;
    }
    loop {
        env = getpath(env, buf, 0x103);
        if env == 0 || rd8(buf) == 0 {
            break;
        }
        let end = buf + strlen(buf) - 1;
        let c = rd8(end);
        let separated = if c == b'\\' { end == mbsrchr(buf, b'\\' as u32) } else { c == b'/' };
        if !separated {
            strcat(buf, S_BACKSLASH);
        }
        if strlen(buf) + strlen(name) >= 0x104 {
            break;
        }
        strcat(buf, name);
        rc = spawnve(mode, buf, argv, envp);
        if rc != -1 {
            break;
        }
        if errno() != ENOENT {
            let at = |p: usize| mbschr(p, b'\\' as u32) == p || mbschr(p, b'/' as u32) == p;
            if !(at(buf) && at(buf + 1)) {
                break;
            }
        }
    }
    free(buf);
    rc
}

/// Original: `_spawnvp` (0x95345b, cdecl): `_spawnvpe` with the inherited environment.
pub unsafe extern "C" fn spawnvp(mode: i32, name: usize, argv: usize) -> i32 {
    spawnvpe(mode, name, argv, 0)
}

/// Original: `system` (0x9473ea, cdecl): `%COMSPEC% /c command`, and `command.com` or `cmd.exe` through `PATH` when
/// `COMSPEC` is missing or its program cannot run. A null command asks whether the interpreter exists.
pub unsafe extern "C" fn system(command: usize) -> i32 {
    let comspec = getenv(S_COMSPEC);
    if command == 0 {
        if comspec == 0 {
            return 0;
        }
        return (access(comspec, 0) == 0) as i32;
    }
    let mut argv = [comspec, S_SLASH_C, command, 0];
    if comspec != 0 {
        let r = spawnve(P_WAIT, comspec, argv.as_ptr() as usize, 0);
        if r != -1 || (errno() != ENOENT && errno() != EACCES) {
            return r;
        }
    }
    argv[0] = if rd8(OSVER_HI) & 0x80 != 0 { S_COMMAND_COM } else { S_CMD_EXE };
    spawnvpe(P_WAIT, argv[0], argv.as_ptr() as usize, 0)
}

// `_spawnlp` (0x9533ca, cdecl, variadic: mode, name, arg0, ..., null): the address of arg0 is the `argv`.
core::arch::global_asm!(
    ".globl _vc6_spawnlp_entry",
    "_vc6_spawnlp_entry:",
    "lea eax, [esp + 12]",
    "push eax",
    "push dword ptr [esp + 12]",
    "push dword ptr [esp + 12]",
    "call {spawnvp}",
    "add esp, 12",
    "ret",
    spawnvp = sym spawnvp,
);

extern "C" {
    fn vc6_spawnlp_entry();
}

/// The address of the Rust `_spawnlp` (for the self-test).
pub fn spawnlp_entry() -> usize {
    vc6_spawnlp_entry as *const () as usize
}

/// The routines hooked at their original addresses (standalone exe).
pub fn routines() -> Vec<(usize, usize)> {
    vec![
        (0x9473ea, system as *const () as usize),
        (0x9533ca, spawnlp_entry()),
        (0x95345b, spawnvp as *const () as usize),
        (0x94dbe1, spawnvpe as *const () as usize),
        (0x94dd44, spawnve as *const () as usize),
        (0x94de8d, comexecmd as *const () as usize),
        (0x951552, cenvarg as *const () as usize),
        (0x951373, dospawn as *const () as usize),
        (0x95128c, getpath as *const () as usize),
        (0x951300, mbschr as *const () as usize),
        (0x94e0f9, mbsrchr as *const () as usize),
        (0x951ce0, strrchr as *const () as usize),
    ]
}
