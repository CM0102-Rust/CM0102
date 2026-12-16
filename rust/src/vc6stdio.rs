//! The C runtime's files (Visual C++ 6: the stream layer, fopen.c, _file.c, _filbuf.c, _flsbuf.c, fread.c, fwrite.c,
//! fseek.c, ftell.c, fgets.c, fprintf.c, _sftbuf.c; and the low-level layer, open.c, close.c, read.c, write.c,
//! lseek.c, lseeki64.c, osfinfo.c, chsize.c, setmode.c), for the standalone exe (docs/EXE_INDEPENDENTE.en.md §1.2).
//!
//! On the CRT's own tables at their original addresses (`__piob` and the `_iob` streams, `__pioinfo` and its blocks
//! of 32 handles) and through the original's import table. The buffers come from the heap as in the original (a
//! FILE of 0x20 bytes for each stream past the 20 static ones, 0x1000 bytes of buffer at the first read or write,
//! 0x100 bytes for each block of 32 handles), so the heap sees the same requests.

use crate::vc6crt::{dosmaperr, free, iat, malloc};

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

unsafe fn rdi(a: usize) -> i32 {
    *(a as *const i32)
}

unsafe fn wri(a: usize, v: i32) {
    *(a as *mut i32) = v;
}

// the CRT's globals
const ERRNO: usize = 0xde2f8c;
const DOSERRNO: usize = 0xde2f90;
const NSTREAM: usize = 0xde42c0;
const PIOB: usize = 0xde32bc;
const PIOINFO: usize = 0xde42e0; // __pioinfo[64]
const PIOINFO_END: usize = 0xde43e0;
const NHANDLE: usize = 0xde43e0;
const CFLUSH: usize = 0xde3144; // _cflush
const COMMODE: usize = 0xde3290; // _commode
const FMODE: usize = 0xde32b8; // _fmode
const UMASKVAL: usize = 0xde2f94; // _umaskval
const APP_TYPE: usize = 0xad6c44; // __app_type
const BADIOINFO: usize = 0xad91f0; // __badioinfo
const STDOUT: usize = 0xad92e0; // &_iob[1]
const STDERR: usize = 0xad9300; // &_iob[2]
const STDBUF: usize = 0xde3034; // _stdbuf[2]

// FILE: _ptr, _cnt, _base, _flag, _file, _charbuf, _bufsiz, _tmpfname
const PTR: usize = 0;
const CNT: usize = 4;
const BASE: usize = 8;
const FLAG: usize = 0xc;
const FILE: usize = 0x10;
const CHARBUF: usize = 0x14;
const BUFSIZ: usize = 0x18;
const TMPFNAME: usize = 0x1c;

const IOREAD: i32 = 1;
const IOWRT: i32 = 2;
const IONBF: i32 = 4;
const IOMYBUF: i32 = 8;
const IOEOF: i32 = 0x10;
const IOERR: i32 = 0x20;
const IOSTRG: i32 = 0x40;
const IORW: i32 = 0x80;
const IOYOURBUF: i32 = 0x100;
const IOSETVBUF: i32 = 0x400;
const IOFLRTN: i32 = 0x1000;
const IOCTRLZ: i32 = 0x2000;
const IOCOMMIT: i32 = 0x4000;

// osfile bits
const FOPEN: u8 = 1;
const FEOFLAG: u8 = 2;
const FCRLF: u8 = 4;
const FPIPE: u8 = 8;
const FNOINHERIT: u8 = 0x10;
const FAPPEND: u8 = 0x20;
const FDEV: u8 = 0x40;
const FTEXT: u8 = 0x80;

/// The ioinfo entry of a handle (8 bytes: osfhnd, osfile, pipech), or `__badioinfo` for -1.
unsafe fn pioinfo(fh: i32) -> usize {
    if fh == -1 {
        return BADIOINFO;
    }
    rd(PIOINFO + (fh as usize >> 5) * 4) + (fh as usize & 0x1f) * 8
}

unsafe fn osfile(fh: i32) -> u8 {
    rd8(pioinfo(fh) + 4)
}

unsafe fn set_osfile(fh: i32, v: u8) {
    wr8(pioinfo(fh) + 4, v);
}

unsafe fn valid(fh: i32) -> bool {
    (fh as u32) < rd(NHANDLE) as u32 && osfile(fh) & FOPEN != 0
}

unsafe fn ebadf() -> i32 {
    wr(DOSERRNO, 0);
    wr(ERRNO, 9);
    -1
}

type GetLastError = unsafe extern "system" fn() -> u32;

unsafe fn last_error() -> u32 {
    iat::<GetLastError>(0x9670e8)()
}

// ---------- the low-level layer ----------

/// Original: `_alloc_osfhnd` (0x94fc67): the first free handle, opening a new block of 32 when all are taken.
unsafe fn alloc_osfhnd() -> i32 {
    let mut slot = PIOINFO;
    let mut first = 0i32;
    while slot < PIOINFO_END {
        let block = rd(slot);
        if block == 0 {
            let b = malloc(0x100);
            if b == 0 {
                return -1;
            }
            wr(NHANDLE, rd(NHANDLE) + 0x20);
            wr(slot, b);
            let mut e = b;
            while e < b + 0x100 {
                wr8(e + 4, 0);
                wr(e, usize::MAX);
                wr8(e + 5, 10);
                e += 8;
            }
            return first;
        }
        let mut e = block;
        while e < block + 0x100 {
            if rd8(e + 4) & FOPEN == 0 {
                wr(e, usize::MAX);
                return ((e - block) >> 3) as i32 + first;
            }
            e += 8;
        }
        slot += 4;
        first += 0x20;
    }
    -1
}

unsafe fn set_std_handle(fh: i32, h: usize) {
    if rdi(APP_TYPE) == 1 && (0..=2).contains(&fh) {
        type SetStdHandle = unsafe extern "system" fn(i32, usize) -> i32;
        iat::<SetStdHandle>(0x967068)(-10 - fh, h);
    }
}

/// Original: `_set_osfhnd` (0x94fcfc).
unsafe fn set_osfhnd(fh: i32, h: usize) -> i32 {
    if (fh as u32) < rd(NHANDLE) as u32 && rd(pioinfo(fh)) == usize::MAX {
        set_std_handle(fh, h);
        wr(pioinfo(fh), h);
        return 0;
    }
    ebadf()
}

/// Original: `_free_osfhnd` (0x94fd73).
unsafe fn free_osfhnd(fh: i32) -> i32 {
    if valid(fh) && rd(pioinfo(fh)) != usize::MAX {
        set_std_handle(fh, 0);
        wr(pioinfo(fh), usize::MAX);
        return 0;
    }
    ebadf()
}

/// Original: `_get_osfhandle` (0x94fded, cdecl).
pub unsafe extern "C" fn get_osfhandle(fh: i32) -> isize {
    if valid(fh) {
        return rd(pioinfo(fh)) as isize;
    }
    ebadf() as isize
}

/// Original: `_close` (0x94ae85, cdecl): the handle is closed unless stdout and stderr share it.
pub unsafe extern "C" fn close(fh: i32) -> i32 {
    if !valid(fh) {
        return ebadf();
    }
    let mut err = 0;
    if get_osfhandle(fh) != -1 && !((fh == 1 || fh == 2) && get_osfhandle(2) == get_osfhandle(1)) {
        type CloseHandle = unsafe extern "system" fn(isize) -> i32;
        if iat::<CloseHandle>(0x9670ec)(get_osfhandle(fh)) == 0 {
            err = last_error();
        }
    }
    free_osfhnd(fh);
    set_osfile(fh, 0);
    if err != 0 {
        dosmaperr(err);
        return -1;
    }
    0
}

/// Original: `_lseek` (0x94c552, cdecl).
pub unsafe extern "C" fn lseek(fh: i32, pos: i32, method: u32) -> i32 {
    if !valid(fh) {
        return ebadf();
    }
    let h = get_osfhandle(fh);
    if h == -1 {
        wr(ERRNO, 9);
        return -1;
    }
    type SetFilePointer = unsafe extern "system" fn(isize, i32, usize, u32) -> u32;
    let r = iat::<SetFilePointer>(0x9670a0)(h, pos, 0, method);
    let err = if r == u32::MAX { last_error() } else { 0 };
    if err != 0 {
        dosmaperr(err);
        return -1;
    }
    set_osfile(fh, osfile(fh) & !FEOFLAG);
    r as i32
}

/// Original: `_lseeki64` (0x951183, cdecl).
pub unsafe extern "C" fn lseeki64(fh: i32, pos: i64, method: u32) -> i64 {
    if !valid(fh) {
        return ebadf() as i64;
    }
    let h = get_osfhandle(fh);
    if h == -1 {
        wr(ERRNO, 9);
        return -1;
    }
    let mut hi = (pos >> 32) as i32;
    type SetFilePointer = unsafe extern "system" fn(isize, i32, *mut i32, u32) -> u32;
    let lo = iat::<SetFilePointer>(0x9670a0)(h, pos as i32, &mut hi, method);
    if lo == u32::MAX {
        let err = last_error();
        if err != 0 {
            dosmaperr(err);
            return -1;
        }
    }
    set_osfile(fh, osfile(fh) & !FEOFLAG);
    (hi as i64) << 32 | lo as i64
}

type ReadFile = unsafe extern "system" fn(isize, usize, u32, *mut u32, usize) -> i32;

/// Original: `_read` (0x94b3e0, cdecl): text mode turns CR LF into LF and stops at ^Z.
pub unsafe extern "C" fn read(fh: i32, buf: usize, cnt: u32) -> i32 {
    if !valid(fh) {
        return ebadf();
    }
    let info = pioinfo(fh);
    let mut bytes = 0u32;
    let mut cnt = cnt;
    let mut p = buf;
    if cnt == 0 || rd8(info + 4) & FEOFLAG != 0 {
        return 0;
    }
    if rd8(info + 4) & (FPIPE | FDEV) != 0 && rd8(info + 5) != 10 {
        // a character left by the previous read of a pipe or a device
        cnt -= 1;
        wr8(p, rd8(info + 5));
        p += 1;
        bytes = 1;
        wr8(pioinfo(fh) + 5, 10);
    }
    let mut got = 0u32;
    let read_file = iat::<ReadFile>(0x9670e4);
    if read_file(rd(pioinfo(fh)) as isize, p, cnt, &mut got, 0) == 0 {
        let e = last_error();
        if e == 5 {
            wr(ERRNO, 9);
            wr(DOSERRNO, 5);
            return -1;
        }
        if e == 0x6d {
            return 0; // a broken pipe is the end of the file
        }
        dosmaperr(e);
        return -1;
    }
    bytes += got;
    let info = pioinfo(fh);
    if rd8(info + 4) & FTEXT == 0 {
        return bytes as i32;
    }
    // text mode
    if got != 0 && rd8(buf) == b'\n' {
        wr8(info + 4, rd8(info + 4) | FCRLF);
    } else {
        wr8(info + 4, rd8(info + 4) & !FCRLF);
    }
    let mut src = buf;
    let end = buf + bytes as usize;
    let mut dst = buf;
    while src < end {
        let c = rd8(src);
        if c == 0x1a {
            // ^Z: the end of the text (a device keeps reading)
            let info = pioinfo(fh);
            if rd8(info + 4) & FDEV == 0 {
                wr8(info + 4, rd8(info + 4) | FEOFLAG);
            }
            break;
        }
        if c != b'\r' {
            wr8(dst, c);
            dst += 1;
            src += 1;
            continue;
        }
        if src < end - 1 {
            if rd8(src + 1) == b'\n' {
                src += 2;
                wr8(dst, b'\n');
            } else {
                wr8(dst, b'\r');
                src += 1;
            }
            dst += 1;
            continue;
        }
        // a CR at the end of the buffer: look at the next byte
        src += 1;
        let mut peek = 0u8;
        let mut n = 0u32;
        let ok = read_file(rd(pioinfo(fh)) as isize, &mut peek as *mut u8 as usize, 1, &mut n, 0);
        if (ok == 0 && last_error() != 0) || n == 0 {
            wr8(dst, b'\r');
        } else if rd8(pioinfo(fh) + 4) & (FDEV | FPIPE) != 0 {
            if peek == b'\n' {
                wr8(dst, b'\n');
            } else {
                wr8(dst, b'\r');
                wr8(pioinfo(fh) + 5, peek);
            }
        } else if dst == buf && peek == b'\n' {
            wr8(dst, b'\n');
        } else {
            // a CR LF split by the buffer: back one byte; the LF is read again next time and the CR goes
            lseek(fh, -1, 1);
            if peek == b'\n' {
                continue;
            }
            wr8(dst, b'\r');
        }
        dst += 1;
    }
    (dst - buf) as i32
}

/// Original: `_write` (0x94b5d6, cdecl): text mode writes LF as CR LF, through a 1 KB buffer.
pub unsafe extern "C" fn write(fh: i32, buf: usize, cnt: u32) -> i32 {
    if !valid(fh) {
        return ebadf();
    }
    let (mut written, mut lfcount, mut err) = (0u32, 0u32, 0u32);
    if cnt == 0 {
        return 0;
    }
    if osfile(fh) & FAPPEND != 0 {
        lseek(fh, 0, 2);
    }
    type WriteFile = unsafe extern "system" fn(isize, usize, u32, *mut u32, usize) -> i32;
    let write_file = iat::<WriteFile>(0x9670e0);
    if osfile(fh) & FTEXT != 0 {
        let mut p = buf;
        let mut lnbuf = [0u8; 0x402]; // a LF in the last place becomes CR LF
        while p - buf < cnt as usize {
            let mut q = 0usize;
            while p - buf < cnt as usize && q < 0x400 {
                let c = rd8(p);
                p += 1;
                if c == b'\n' {
                    lfcount += 1;
                    lnbuf[q] = b'\r';
                    q += 1;
                }
                lnbuf[q] = c;
                q += 1;
            }
            let mut n = 0u32;
            if write_file(rd(pioinfo(fh)) as isize, lnbuf.as_ptr() as usize, q as u32, &mut n, 0) == 0 {
                err = last_error();
                break;
            }
            written += n;
            if (n as i32) < q as i32 {
                break;
            }
        }
    } else {
        let mut n = 0u32;
        if write_file(rd(pioinfo(fh)) as isize, buf, cnt, &mut n, 0) != 0 {
            err = 0;
            written = n;
        } else {
            err = last_error();
        }
    }
    if written == 0 {
        if err != 0 {
            if err == 5 {
                wr(ERRNO, 9);
                wr(DOSERRNO, 5);
            } else {
                dosmaperr(err);
            }
            return -1;
        }
        if osfile(fh) & FDEV != 0 && rd8(buf) == 0x1a {
            return 0;
        }
        wr(ERRNO, 0x1c);
        wr(DOSERRNO, 0);
        return -1;
    }
    (written - lfcount) as i32
}

/// Original: `_setmode_lk` (0x953222): text (0x4000) or binary (0x8000); returns the previous mode.
unsafe fn setmode(fh: i32, mode: u32) -> i32 {
    if !valid(fh) {
        return ebadf();
    }
    let old = osfile(fh);
    if mode == 0x8000 {
        set_osfile(fh, old & 0x7f);
    } else if mode == 0x4000 {
        set_osfile(fh, old | 0x80);
    } else {
        wr(ERRNO, 22);
        return -1;
    }
    if old & 0x80 != 0 { 0x4000 } else { 0x8000 }
}

/// Original: `_chsize` (0x95288c): the file's new size, padding with zeros in binary mode.
unsafe fn chsize(fh: i32, size: i32) -> i32 {
    if !valid(fh) {
        wr(ERRNO, 9);
        return -1;
    }
    let mut r = 0;
    let filepos = lseek(fh, 0, 1);
    if filepos == -1 {
        return -1;
    }
    let filend = lseek(fh, 0, 2);
    if filend == -1 {
        return -1;
    }
    let mut extend = size - filend;
    if extend > 0 {
        let blanks = [0u8; 0x1000];
        let old = setmode(fh, 0x8000);
        loop {
            let n = extend.min(0x1000);
            let w = write(fh, blanks.as_ptr() as usize, n as u32);
            if w == -1 {
                if rd(DOSERRNO) == 5 {
                    wr(ERRNO, 0xd);
                }
                r = -1;
                break;
            }
            extend -= w;
            if extend <= 0 {
                break;
            }
        }
        setmode(fh, old as u32);
    } else if extend < 0 {
        lseek(fh, size, 0);
        type SetEndOfFile = unsafe extern "system" fn(isize) -> i32;
        r = if iat::<SetEndOfFile>(0x967078)(get_osfhandle(fh)) != 0 { 0 } else { -1 };
        if r == -1 {
            wr(ERRNO, 0xd);
            wr(DOSERRNO, last_error() as usize);
        }
    }
    lseek(fh, filepos, 0);
    r
}

/// Original: `_sopen` (0x94fe81): the Windows file for the CRT's flags.
unsafe fn sopen(path: usize, oflag: u32, shflag: u32, pmode: u32) -> i32 {
    let mut sa: [u32; 3] = [0xc, 0, 0];
    let mut fileflags: u8;
    if oflag & 0x80 != 0 {
        sa[2] = 0;
        fileflags = FNOINHERIT;
    } else {
        sa[2] = 1;
        fileflags = 0;
    }
    if oflag & 0x8000 == 0 && (oflag & 0x4000 != 0 || rd(FMODE) != 0x8000) {
        fileflags |= FTEXT;
    }
    let einval = || {
        wr(ERRNO, 22);
        wr(DOSERRNO, 0);
        -1
    };
    let mut access: u32 = match oflag & 3 {
        0 => 0x8000_0000,
        1 => 0x4000_0000,
        2 => 0xc000_0000,
        _ => return einval(),
    };
    let share: u32 = match shflag {
        0x10 => 0,
        0x20 => 1,
        0x30 => 2,
        0x40 => 3,
        _ => return einval(),
    };
    let create: u32 = match oflag & 0x700 {
        0 | 0x400 => 3,
        0x100 => 4,
        0x200 | 0x600 => 5,
        0x300 => 2,
        0x500 | 0x700 => 1,
        _ => return einval(),
    };
    let mut attrib: u32 = 0x80;
    if oflag & 0x100 != 0 && (!(rd(UMASKVAL) as u32) & pmode) & 0x80 == 0 {
        attrib = 1;
    }
    if oflag & 0x40 != 0 {
        attrib |= 0x0400_0000;
        access |= 0x10000;
    }
    if oflag & 0x1000 != 0 {
        attrib |= 0x100;
    }
    if oflag & 0x20 != 0 {
        attrib |= 0x0800_0000;
    } else if oflag & 0x10 != 0 {
        attrib |= 0x1000_0000;
    }
    let fh = alloc_osfhnd();
    if fh == -1 {
        wr(DOSERRNO, 0);
        wr(ERRNO, 24);
        return -1;
    }
    type CreateFileA = unsafe extern "system" fn(usize, u32, u32, *mut u32, u32, u32, usize) -> isize;
    let h = iat::<CreateFileA>(0x967060)(path, access, share, sa.as_mut_ptr(), create, attrib, 0);
    let file_type = if h != -1 {
        type GetFileType = unsafe extern "system" fn(isize) -> u32;
        let t = iat::<GetFileType>(0x967094)(h);
        if t == 0 {
            type CloseHandle = unsafe extern "system" fn(isize) -> i32;
            iat::<CloseHandle>(0x9670ec)(h);
        }
        t
    } else {
        0
    };
    if h == -1 || file_type == 0 {
        dosmaperr(last_error());
        return -1;
    }
    if file_type == 2 {
        fileflags |= FDEV;
    } else if file_type == 3 {
        fileflags |= FPIPE;
    }
    set_osfhnd(fh, h as usize);
    fileflags |= FOPEN;
    set_osfile(fh, fileflags);
    if fileflags & (FDEV | FPIPE) == 0 && fileflags & FTEXT != 0 && oflag & 2 != 0 {
        // a text file open for reading and writing: a ^Z at its end goes
        let filepos = lseek(fh, -1, 2);
        let mut ok = true;
        if filepos == -1 {
            if rd(DOSERRNO) != 0x83 {
                ok = false;
            }
        } else {
            let mut ch = 0u8;
            if read(fh, &mut ch as *mut u8 as usize, 1) == 0 && ch == 0x1a && chsize(fh, filepos) == -1 {
                ok = false;
            }
            if ok && lseek(fh, 0, 0) == -1 {
                ok = false;
            }
        }
        if !ok {
            close(fh);
            return -1;
        }
    }
    if fileflags & (FDEV | FPIPE) == 0 && oflag & 8 != 0 {
        set_osfile(fh, osfile(fh) | FAPPEND);
    }
    fh
}

// ---------- the stream layer ----------

/// Original: `_getstream` (0x94b1e0): a free stream (`__piob`), a new FILE of 0x20 bytes past the static ones.
unsafe fn getstream() -> usize {
    let n = rdi(NSTREAM);
    let mut stream = 0usize;
    for i in 0..n.max(0) as usize {
        let slot = rd(PIOB) + i * 4;
        let s = rd(slot);
        if s == 0 {
            let f = malloc(0x20);
            wr(rd(PIOB) + i * 4, f);
            if f == 0 {
                return 0;
            }
            stream = f;
            break;
        }
        if rdi(s + FLAG) & (IOREAD | IOWRT | IORW) == 0 {
            stream = s;
            break;
        }
    }
    if stream != 0 {
        wri(stream + FILE, -1);
        wr(stream + CNT, 0);
        wr(stream + FLAG, 0);
        wr(stream + BASE, 0);
        wr(stream + PTR, 0);
        wr(stream + TMPFNAME, 0);
    }
    stream
}

/// Original: `_openfile` (0x94b070): the mode string to the flags, then `_sopen`.
unsafe fn openfile(path: usize, mode: usize, shflag: u32, stream: usize) -> usize {
    let mut streamflag = rdi(COMMODE);
    let mut oflag: u32;
    let mut p = mode;
    match rd8(p) {
        b'a' => {
            oflag = 0x109;
            streamflag |= IOWRT;
        }
        b'r' => {
            oflag = 0;
            streamflag |= IOREAD;
        }
        b'w' => {
            oflag = 0x301;
            streamflag |= IOWRT;
        }
        _ => return 0,
    }
    let (mut whileflag, mut scanset, mut commodeset) = (true, false, false);
    loop {
        p += 1;
        let c = rd8(p);
        if c == 0 || !whileflag {
            break;
        }
        match c {
            b'+' => {
                if oflag & 2 != 0 {
                    whileflag = false;
                } else {
                    oflag = (oflag & !1) | 2;
                    streamflag = (streamflag & !(IOREAD | IOWRT)) | IORW;
                }
            }
            b'D' => {
                if oflag & 0x40 != 0 {
                    whileflag = false;
                } else {
                    oflag |= 0x40;
                }
            }
            b'R' | b'S' => {
                if scanset {
                    whileflag = false;
                } else {
                    scanset = true;
                    oflag |= if c == b'R' { 0x10 } else { 0x20 };
                }
            }
            b'T' => {
                if oflag & 0x1000 != 0 {
                    whileflag = false;
                } else {
                    oflag |= 0x1000;
                }
            }
            b'b' | b't' => {
                if oflag & 0xc000 != 0 {
                    whileflag = false;
                } else {
                    oflag |= if c == b'b' { 0x8000 } else { 0x4000 };
                }
            }
            b'c' | b'n' => {
                if commodeset {
                    whileflag = false;
                } else {
                    commodeset = true;
                    if c == b'c' {
                        streamflag |= IOCOMMIT;
                    } else {
                        streamflag &= !IOCOMMIT;
                    }
                }
            }
            _ => whileflag = false,
        }
    }
    let fh = sopen(path, oflag, shflag, 0x1a4);
    if fh < 0 {
        return 0;
    }
    wr(CFLUSH, rd(CFLUSH) + 1);
    wri(stream + FLAG, streamflag);
    wr(stream + CNT, 0);
    wr(stream + PTR, 0);
    wr(stream + BASE, 0);
    wr(stream + TMPFNAME, 0);
    wri(stream + FILE, fh);
    stream
}

/// Original: `fopen` (0x945b00, cdecl), through `_fsopen` with sharing for everyone.
pub unsafe extern "C" fn fopen(path: usize, mode: usize) -> usize {
    let stream = getstream();
    if stream == 0 {
        return 0;
    }
    openfile(path, mode, 0x40, stream)
}

/// Original: `_getbuf` (0x94ec37): a buffer of 0x1000 bytes from the heap, or the stream's own 2 bytes.
unsafe fn getbuf(stream: usize) {
    wr(CFLUSH, rd(CFLUSH) + 1);
    let b = malloc(0x1000);
    wr(stream + BASE, b);
    if b != 0 {
        wri(stream + FLAG, rdi(stream + FLAG) | IOMYBUF);
        wr(stream + BUFSIZ, 0x1000);
    } else {
        wri(stream + FLAG, rdi(stream + FLAG) | IONBF);
        wr(stream + BASE, stream + CHARBUF);
        wr(stream + BUFSIZ, 2);
    }
    wr(stream + PTR, rd(stream + BASE));
    wr(stream + CNT, 0);
}

/// Original: `_isatty` (0x94ec7b, cdecl).
pub unsafe extern "C" fn isatty(fh: i32) -> i32 {
    if (fh as u32) >= rd(NHANDLE) as u32 {
        return 0;
    }
    (osfile(fh) & FDEV) as i32
}

/// Original: `_filbuf` (0x94b307, cdecl): refills the buffer and returns the first byte (EOF at the end or on error).
pub unsafe extern "C" fn filbuf(stream: usize) -> i32 {
    let mut flag = rdi(stream + FLAG);
    if flag & (IOREAD | IOWRT | IORW) == 0 || flag & IOSTRG != 0 {
        return -1;
    }
    if flag & IOWRT != 0 {
        wri(stream + FLAG, flag | IOERR);
        return -1;
    }
    flag |= IOREAD;
    wri(stream + FLAG, flag);
    if flag & (IOMYBUF | IONBF | IOYOURBUF) == 0 {
        getbuf(stream);
    } else {
        wr(stream + PTR, rd(stream + BASE));
    }
    let n = read(rdi(stream + FILE), rd(stream + BASE), rd(stream + BUFSIZ) as u32);
    wri(stream + CNT, n);
    if n == 0 || n == -1 {
        wri(stream + FLAG, rdi(stream + FLAG) | if n == 0 { IOEOF } else { IOERR });
        wr(stream + CNT, 0);
        return -1;
    }
    let f = rdi(stream + FLAG);
    if f & (IOWRT | IORW) == 0 && osfile(rdi(stream + FILE)) & (FTEXT | FEOFLAG) == FTEXT | FEOFLAG {
        wri(stream + FLAG, f | IOCTRLZ);
    }
    let f = rdi(stream + FLAG);
    if rd(stream + BUFSIZ) == 0x200 && f & IOMYBUF != 0 && f & IOSETVBUF == 0 {
        wr(stream + BUFSIZ, 0x1000);
    }
    wri(stream + CNT, n - 1);
    let p = rd(stream + PTR);
    wr(stream + PTR, p + 1);
    rd8(p) as i32
}

/// Original: `_flsbuf` (0x947b52, cdecl): writes the buffer (or the byte, unbuffered) and puts `ch`.
pub unsafe extern "C" fn flsbuf(ch: i32, stream: usize) -> i32 {
    let mut flag = rdi(stream + FLAG);
    let fh = rdi(stream + FILE);
    if flag & (IOWRT | IORW) == 0 || flag & IOSTRG != 0 {
        wri(stream + FLAG, flag | IOERR);
        return -1;
    }
    if flag & IOREAD != 0 {
        wr(stream + CNT, 0);
        if flag & IOEOF == 0 {
            wri(stream + FLAG, flag | IOERR);
            return -1;
        }
        wr(stream + PTR, rd(stream + BASE));
        flag &= !IOREAD;
        wri(stream + FLAG, flag);
    }
    flag = rdi(stream + FLAG);
    wr(stream + CNT, 0);
    let mut written = 0i32;
    flag = (flag & !IOEOF) | IOWRT;
    wri(stream + FLAG, flag);
    if flag & (IOMYBUF | IONBF | IOYOURBUF) == 0 && !((stream == STDOUT || stream == STDERR) && isatty(fh) != 0) {
        getbuf(stream);
    }
    let charcount;
    if rdi(stream + FLAG) & (IOMYBUF | IOYOURBUF) != 0 {
        let base = rd(stream + BASE);
        let n = rd(stream + PTR) as i32 - base as i32;
        wr(stream + PTR, base + 1);
        wri(stream + CNT, rdi(stream + BUFSIZ) - 1);
        if n > 0 {
            written = write(fh, base, n as u32);
        } else if osfile(fh) & FAPPEND != 0 {
            lseek(fh, 0, 2);
        }
        wr8(base, ch as u8);
        charcount = n;
    } else {
        let c = ch as u8;
        charcount = 1;
        written = write(fh, &c as *const u8 as usize, 1);
    }
    if written != charcount {
        wri(stream + FLAG, rdi(stream + FLAG) | IOERR);
        return -1;
    }
    ch & 0xff
}

/// Original: `_flush` (0x94af9e): writes what the buffer holds; 0, or -1 on error. Hooked too: the save
/// container (cm0102-base, conteiner.rs) calls it by address.
pub unsafe extern "C" fn flush(stream: usize) -> i32 {
    let mut r = 0;
    let flag = rdi(stream + FLAG);
    if flag & (IOREAD | IOWRT) == IOWRT && flag & (IOMYBUF | IOYOURBUF) != 0 {
        let base = rd(stream + BASE);
        let n = rd(stream + PTR) as i32 - base as i32;
        if n > 0 {
            if write(rdi(stream + FILE), base, n as u32) == n {
                let f = rdi(stream + FLAG);
                if f & IORW != 0 {
                    wri(stream + FLAG, f & !IOWRT);
                }
            } else {
                wri(stream + FLAG, rdi(stream + FLAG) | IOERR);
                r = -1;
            }
        }
    }
    wr(stream + PTR, rd(stream + BASE));
    wr(stream + CNT, 0);
    r
}

/// Original: `_commit` (0x94fe2a, cdecl): `FlushFileBuffers` on the handle; -1 with errno EBADF (and the Windows
/// error in `_doserrno`) when it fails or the handle is not open.
pub unsafe extern "C" fn commit(fh: i32) -> i32 {
    if valid(fh) {
        type FlushFileBuffers = unsafe extern "system" fn(isize) -> i32;
        let err = if iat::<FlushFileBuffers>(0x967064)(get_osfhandle(fh)) == 0 { last_error() } else { 0 };
        if err == 0 {
            return 0;
        }
        wr(DOSERRNO, err as usize);
    }
    wr(ERRNO, 9);
    -1
}

/// Original: `fflush` (0x94af63, cdecl): null flushes every stream (`flsall(0)`); otherwise `_flush`, and with
/// `_IOCOMMIT` the handle's `_commit`.
pub unsafe extern "C" fn fflush(stream: usize) -> i32 {
    if stream == 0 {
        return flsall(0);
    }
    if flush(stream) != 0 {
        return -1;
    }
    if rdi(stream + FLAG) & IOCOMMIT != 0 {
        return if commit(rdi(stream + FILE)) != 0 { -1 } else { 0 };
    }
    0
}

/// Original: `flsall` (0x94b003, cdecl): every open stream of `__piob`; mode 1 (`_flushall`) flushes them all and
/// returns how many went well, mode 0 (`fflush(NULL)`) only the ones being written and returns -1 if any failed.
pub unsafe extern "C" fn flsall(mode: i32) -> i32 {
    let (mut count, mut err) = (0i32, 0i32);
    let mut i = 0;
    while i < rdi(NSTREAM) {
        let stream = rd(rd(PIOB) + i as usize * 4);
        if stream != 0 {
            let flag = rdi(stream + FLAG);
            if flag & (IOREAD | IOWRT | IORW) != 0 {
                if mode == 1 {
                    if fflush(stream) != -1 {
                        count += 1;
                    }
                } else if mode == 0 && flag & IOWRT != 0 && fflush(stream) == -1 {
                    err = -1;
                }
            }
        }
        i += 1;
    }
    if mode == 1 { count } else { err }
}

/// Original: `_flushall` (0x94affa, cdecl).
pub unsafe extern "C" fn flushall() -> i32 {
    flsall(1)
}

/// Original: `_fcloseall` (0x951234, cdecl): closes every open stream past stdin, stdout and stderr and frees the
/// FILEs past the 20 static ones; returns how many were closed.
pub unsafe extern "C" fn fcloseall() -> i32 {
    let mut count = 0;
    let mut i = 3;
    while i < rdi(NSTREAM) {
        let slot = rd(PIOB) + i as usize * 4;
        let stream = rd(slot);
        if stream != 0 {
            if rdi(stream + FLAG) & (IOREAD | IOWRT | IORW) != 0 && fclose(stream) != -1 {
                count += 1;
            }
            if i >= 0x14 {
                free(rd(slot));
                wr(rd(PIOB) + i as usize * 4, 0);
            }
        }
        i += 1;
    }
    count
}

/// Original: `__endstdio` (0x94dbcd, a pre-terminator of the CRT's exit): `_flushall`, and `_fcloseall` when
/// `_exitflag` is set.
pub unsafe extern "C" fn endstdio() {
    flushall();
    if *(0xde2fcc as *const u8) != 0 {
        fcloseall();
    }
}

/// Original: `_freebuf` (0x94af38).
unsafe fn freebuf(stream: usize) {
    let flag = rdi(stream + FLAG);
    if flag & (IOREAD | IOWRT | IORW) != 0 && flag & IOMYBUF != 0 {
        free(rd(stream + BASE));
        *((stream + FLAG) as *mut u16) &= !((IOMYBUF | IOSETVBUF) as u16);
        wr(stream + PTR, 0);
        wr(stream + BASE, 0);
        wr(stream + CNT, 0);
    }
}

/// Original: `fclose` (0x945a09, cdecl).
pub unsafe extern "C" fn fclose(stream: usize) -> i32 {
    let mut result = -1;
    let flag = rdi(stream + FLAG);
    if flag & IOSTRG != 0 {
        wr(stream + FLAG, 0);
        return -1;
    }
    if flag & (IOREAD | IOWRT | IORW) != 0 {
        result = flush(stream);
        freebuf(stream);
        if close(rdi(stream + FILE)) < 0 {
            result = -1;
        } else if rd(stream + TMPFNAME) != 0 {
            free(rd(stream + TMPFNAME));
            wr(stream + TMPFNAME, 0);
        }
    }
    wr(stream + FLAG, 0);
    result
}

/// Original: `fread` (0x945bfe, cdecl).
pub unsafe extern "C" fn fread(buf: usize, size: u32, num: u32, stream: usize) -> u32 {
    let total = size.wrapping_mul(num);
    if total == 0 {
        return 0;
    }
    let mut data = buf;
    let mut count = total;
    let mut bufsize = if rdi(stream + FLAG) & (IOMYBUF | IONBF | IOYOURBUF) != 0 { rd(stream + BUFSIZ) as u32 } else { 0x1000 };
    while count != 0 {
        let cnt = rdi(stream + CNT) as u32;
        if rdi(stream + FLAG) & (IOMYBUF | IONBF | IOYOURBUF) != 0 && cnt != 0 {
            let n = count.min(cnt);
            core::ptr::copy(rd(stream + PTR) as *const u8, data as *mut u8, n as usize);
            count -= n;
            wri(stream + CNT, rdi(stream + CNT) - n as i32);
            wr(stream + PTR, rd(stream + PTR) + n as usize);
            data += n as usize;
        } else if count >= bufsize {
            let n = if bufsize != 0 { count - count % bufsize } else { count };
            let r = read(rdi(stream + FILE), data, n);
            if r == 0 {
                wri(stream + FLAG, rdi(stream + FLAG) | IOEOF);
                return (total - count) / size;
            }
            if r == -1 {
                wri(stream + FLAG, rdi(stream + FLAG) | IOERR);
                return (total - count) / size;
            }
            count -= r as u32;
            data += r as usize;
        } else {
            let c = filbuf(stream);
            if c == -1 {
                return (total - count) / size;
            }
            wr8(data, c as u8);
            data += 1;
            count -= 1;
            bufsize = rd(stream + BUFSIZ) as u32;
        }
    }
    num
}

/// Original: `fwrite` (0x945ce6, cdecl).
pub unsafe extern "C" fn fwrite(buf: usize, size: u32, num: u32, stream: usize) -> u32 {
    let total = size.wrapping_mul(num);
    if total == 0 {
        return 0;
    }
    let mut data = buf;
    let mut count = total;
    let mut bufsize = if rdi(stream + FLAG) & (IOMYBUF | IONBF | IOYOURBUF) != 0 { rd(stream + BUFSIZ) as u32 } else { 0x1000 };
    while count != 0 {
        let buffered = rdi(stream + FLAG) & (IOMYBUF | IOYOURBUF);
        let cnt = rdi(stream + CNT) as u32;
        if buffered != 0 && cnt != 0 {
            let n = count.min(cnt);
            core::ptr::copy(data as *const u8, rd(stream + PTR) as *mut u8, n as usize);
            wri(stream + CNT, rdi(stream + CNT) - n as i32);
            wr(stream + PTR, rd(stream + PTR) + n as usize);
            count -= n;
            data += n as usize;
        } else if count >= bufsize {
            if buffered != 0 && flush(stream) != 0 {
                return (total - count) / size;
            }
            let n = if bufsize != 0 { count - count % bufsize } else { count };
            let w = write(rdi(stream + FILE), data, n);
            if w == -1 {
                wri(stream + FLAG, rdi(stream + FLAG) | IOERR);
                return (total - count) / size;
            }
            data += w as usize;
            count -= w as u32;
            if (w as u32) < n {
                wri(stream + FLAG, rdi(stream + FLAG) | IOERR);
                return (total - count) / size;
            }
        } else {
            if flsbuf(rd8(data) as i8 as i32, stream) == -1 {
                return (total - count) / size;
            }
            data += 1;
            count -= 1;
            bufsize = rd(stream + BUFSIZ) as u32;
            if bufsize as i32 <= 0 {
                bufsize = 1;
            }
        }
    }
    num
}

/// Original: `ftell` (0x946aae, cdecl): the position, counting the CRs text mode took out of the buffer.
pub unsafe extern "C" fn ftell(stream: usize) -> i32 {
    let fh = rdi(stream + FILE);
    if rdi(stream + CNT) < 0 {
        wr(stream + CNT, 0);
    }
    let mut filepos = lseek(fh, 0, 1);
    if filepos < 0 {
        return -1;
    }
    let flag = rdi(stream + FLAG);
    if flag & (IOMYBUF | IOYOURBUF) == 0 {
        return filepos - rdi(stream + CNT);
    }
    let (ptr, base) = (rd(stream + PTR), rd(stream + BASE));
    let mut offset = ptr as i32 - base as i32;
    if flag & (IOREAD | IOWRT) != 0 {
        if osfile(fh) & FTEXT != 0 {
            let mut p = base;
            while p < ptr {
                if rd8(p) == b'\n' {
                    offset += 1;
                }
                p += 1;
            }
        }
    } else if flag & IORW == 0 {
        wr(ERRNO, 22);
        return -1;
    }
    if filepos == 0 {
        return offset;
    }
    if flag & IOREAD != 0 {
        let cnt = rdi(stream + CNT);
        if cnt == 0 {
            offset = 0;
        } else {
            let mut rdcnt = cnt + (ptr as i32 - base as i32);
            if osfile(fh) & FTEXT != 0 {
                if lseek(fh, 0, 2) == filepos {
                    let mut p = base;
                    let end = base + rdcnt as usize;
                    while p < end {
                        if rd8(p) == b'\n' {
                            rdcnt += 1;
                        }
                        p += 1;
                    }
                    if rdi(stream + FLAG) & IOCTRLZ != 0 {
                        rdcnt += 1;
                    }
                } else {
                    lseek(fh, filepos, 0);
                    let f = rdi(stream + FLAG);
                    rdcnt = if rdcnt as u32 <= 0x200 && f & IOMYBUF != 0 && f & IOSETVBUF == 0 { 0x200 } else { rdi(stream + BUFSIZ) };
                    if osfile(fh) & FCRLF != 0 {
                        rdcnt += 1;
                    }
                }
            }
            filepos -= rdcnt;
        }
    }
    filepos + offset
}

/// Original: `_ftelli64` (0x94c827): `ftell` with 64-bit positions.
unsafe fn ftelli64(stream: usize) -> i64 {
    let fh = rdi(stream + FILE);
    if rdi(stream + CNT) < 0 {
        wr(stream + CNT, 0);
    }
    let mut filepos = lseeki64(fh, 0, 1);
    if filepos < 0 {
        return -1;
    }
    let flag = rdi(stream + FLAG);
    if flag & (IOMYBUF | IOYOURBUF) == 0 {
        return filepos - rdi(stream + CNT) as i64;
    }
    let (ptr, base) = (rd(stream + PTR), rd(stream + BASE));
    let mut offset = ptr as i32 - base as i32;
    if flag & (IOREAD | IOWRT) != 0 {
        if osfile(fh) & FTEXT != 0 {
            let mut p = base;
            while p < ptr {
                if rd8(p) == b'\n' {
                    offset += 1;
                }
                p += 1;
            }
        }
    } else if flag & IORW == 0 {
        wr(ERRNO, 22);
        return -1;
    }
    if filepos == 0 {
        return offset as i64;
    }
    if flag & IOREAD != 0 {
        let cnt = rdi(stream + CNT);
        if cnt == 0 {
            offset = 0;
        } else {
            let mut rdcnt = cnt + (ptr as i32 - base as i32);
            if osfile(fh) & FTEXT != 0 {
                if lseeki64(fh, 0, 2) == filepos {
                    let mut p = base;
                    let end = base + rdcnt as usize;
                    while p < end {
                        if rd8(p) == b'\n' {
                            rdcnt += 1;
                        }
                        p += 1;
                    }
                    if rdi(stream + FLAG) & IOCTRLZ != 0 {
                        rdcnt += 1;
                    }
                } else {
                    lseeki64(fh, filepos, 0);
                    let f = rdi(stream + FLAG);
                    rdcnt = if rdcnt as u32 <= 0x200 && f & IOMYBUF != 0 && f & IOSETVBUF == 0 { 0x200 } else { rdi(stream + BUFSIZ) };
                    if osfile(fh) & FCRLF != 0 {
                        rdcnt += 1;
                    }
                }
            }
            filepos -= rdcnt as u32 as i64;
        }
    }
    offset as u32 as i64 + filepos
}

/// Original: `fseek` (0x946a22, cdecl).
pub unsafe extern "C" fn fseek(stream: usize, offset: i32, whence: u32) -> i32 {
    let flag = rdi(stream + FLAG);
    if flag & (IOREAD | IOWRT | IORW) == 0 || whence > 2 {
        wr(ERRNO, 22);
        return -1;
    }
    wri(stream + FLAG, flag & !IOEOF);
    let (mut offset, mut whence) = (offset, whence);
    if whence == 1 {
        offset = offset.wrapping_add(ftell(stream));
        whence = 0;
    }
    flush(stream);
    let f = rdi(stream + FLAG);
    if f & IORW != 0 {
        wri(stream + FLAG, f & !(IOWRT | IOREAD));
    } else if f & IOREAD != 0 && f & IOMYBUF != 0 && f & IOSETVBUF == 0 {
        wr(stream + BUFSIZ, 0x200);
    }
    if lseek(rdi(stream + FILE), offset, whence) == -1 { -1 } else { 0 }
}

/// Original: `_fseeki64` (0x94c797).
unsafe fn fseeki64(stream: usize, offset: i64, whence: u32) -> i32 {
    let flag = rdi(stream + FLAG);
    if flag & (IOREAD | IOWRT | IORW) == 0 || whence > 2 {
        wr(ERRNO, 22);
        return -1;
    }
    wri(stream + FLAG, flag & !IOEOF);
    let (mut offset, mut whence) = (offset, whence);
    if whence == 1 {
        offset = offset.wrapping_add(ftelli64(stream));
        whence = 0;
    }
    flush(stream);
    let f = rdi(stream + FLAG);
    if f & IORW != 0 {
        wri(stream + FLAG, f & !(IOWRT | IOREAD));
    } else if f & IOREAD != 0 && f & IOMYBUF != 0 && f & IOSETVBUF == 0 {
        wr(stream + BUFSIZ, 0x200);
    }
    if lseeki64(rdi(stream + FILE), offset, whence) == -1 { -1 } else { 0 }
}

/// Original: `fsetpos` (0x946c06, cdecl).
pub unsafe extern "C" fn fsetpos(stream: usize, pos: *const i64) -> i32 {
    fseeki64(stream, *pos, 0)
}

/// Original: `fgetpos` (0x946c1e, cdecl).
pub unsafe extern "C" fn fgetpos(stream: usize, pos: *mut i64) -> i32 {
    *pos = ftelli64(stream);
    if *pos == -1 { -1 } else { 0 }
}

/// Original: `fgetc`/`getc` (0x9469e0, cdecl).
pub unsafe extern "C" fn fgetc(stream: usize) -> i32 {
    let cnt = rdi(stream + CNT) - 1;
    wri(stream + CNT, cnt);
    if cnt < 0 {
        return filbuf(stream);
    }
    let p = rd(stream + PTR);
    wr(stream + PTR, p + 1);
    rd8(p) as i32
}

/// Original: `fgets` (0x94700c, cdecl).
pub unsafe extern "C" fn fgets(s: usize, n: i32, stream: usize) -> usize {
    if n <= 0 {
        return 0;
    }
    let mut p = s;
    let mut left = n - 1;
    while left != 0 {
        let c = fgetc(stream);
        if c == -1 {
            if p == s {
                return 0;
            }
            break;
        }
        wr8(p, c as u8);
        p += 1;
        if c as u8 == b'\n' {
            break;
        }
        left -= 1;
    }
    wr8(p, 0);
    s
}

/// Original: `_stbuf` (0x94c034): a temporary buffer for stdout or stderr on a console (for one printf).
unsafe fn stbuf(stream: usize) -> i32 {
    if isatty(rdi(stream + FILE)) == 0 {
        return 0;
    }
    let index = if stream == STDOUT {
        0
    } else if stream == STDERR {
        1
    } else {
        return 0;
    };
    wr(CFLUSH, rd(CFLUSH) + 1);
    if rdi(stream + FLAG) & (IOMYBUF | IONBF | IOYOURBUF) != 0 {
        return 0;
    }
    let slot = STDBUF + index * 4;
    if rd(slot) == 0 {
        let b = malloc(0x1000);
        wr(slot, b);
        if b == 0 {
            wr(stream + BASE, stream + CHARBUF);
            wr(stream + PTR, stream + CHARBUF);
            wr(stream + BUFSIZ, 2);
            wr(stream + CNT, 2);
            *((stream + FLAG) as *mut u16) |= (IOWRT | IOYOURBUF | IOFLRTN) as u16;
            return 1;
        }
    }
    let b = rd(slot);
    wr(stream + BUFSIZ, 0x1000);
    wr(stream + BASE, b);
    wr(stream + PTR, b);
    wr(stream + CNT, 0x1000);
    *((stream + FLAG) as *mut u16) |= (IOWRT | IOYOURBUF | IOFLRTN) as u16;
    1
}

/// Original: `_ftbuf` (0x94c0c1): undoes `_stbuf`.
unsafe fn ftbuf(flag: i32, stream: usize) {
    if flag != 0 {
        if rdi(stream + FLAG) & IOFLRTN != 0 {
            flush(stream);
            *((stream + 0xd) as *mut u8) &= 0xee;
            wr(stream + BUFSIZ, 0);
            wr(stream + PTR, 0);
            wr(stream + BASE, 0);
        }
    } else if rdi(stream + FLAG) & IOFLRTN != 0 {
        flush(stream);
    }
}

/// `fprintf`'s body: `vfprintf` as the original inlines it (0x9464f0).
pub unsafe extern "C" fn vfprintf(stream: usize, format: usize, ap: usize) -> i32 {
    let buffing = stbuf(stream);
    let r = crate::vc6print::output(stream, format, ap);
    ftbuf(buffing, stream);
    r
}

// `fprintf` (0x9464f0, cdecl, variadic): the address of its first variable argument is the `va_list`.
core::arch::global_asm!(
    ".globl _vc6_fprintf_entry",
    "_vc6_fprintf_entry:",
    "lea eax, [esp + 12]",
    "push eax",
    "push dword ptr [esp + 12]",
    "push dword ptr [esp + 12]",
    "call {vfprintf}",
    "add esp, 12",
    "ret",
    vfprintf = sym vfprintf,
);

extern "C" {
    fn vc6_fprintf_entry();
}

/// The routines hooked at their original addresses (standalone exe).
pub fn routines() -> Vec<(usize, usize)> {
    vec![
        (0x945b00, fopen as *const () as usize),
        (0x945a09, fclose as *const () as usize),
        (0x945bfe, fread as *const () as usize),
        (0x945ce6, fwrite as *const () as usize),
        (0x946a22, fseek as *const () as usize),
        (0x946aae, ftell as *const () as usize),
        (0x9469e0, fgetc as *const () as usize),
        (0x94700c, fgets as *const () as usize),
        (0x9464f0, vc6_fprintf_entry as *const () as usize),
        (0x946c06, fsetpos as *const () as usize),
        (0x946c1e, fgetpos as *const () as usize),
        (0x947b52, flsbuf as *const () as usize),
        (0x94b307, filbuf as *const () as usize),
        (0x94b3e0, read as *const () as usize),
        (0x94b5d6, write as *const () as usize),
        (0x94c552, lseek as *const () as usize),
        (0x951183, lseeki64 as *const () as usize),
        (0x94ae85, close as *const () as usize),
        (0x94af9e, flush as *const () as usize),
        (0x94af63, fflush as *const () as usize),
        (0x94b003, flsall as *const () as usize),
        (0x94affa, flushall as *const () as usize),
        (0x951234, fcloseall as *const () as usize),
        (0x94dbcd, endstdio as *const () as usize),
        (0x94fe2a, commit as *const () as usize),
        (0x94fded, get_osfhandle as *const () as usize),
        (0x94ec7b, isatty as *const () as usize),
    ]
}
