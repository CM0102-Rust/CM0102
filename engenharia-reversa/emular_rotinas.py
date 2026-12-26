"""Runs every routine of ours beside the original's machine code, in an emulator, and compares what they do: also what no career and
no click ever ran, which the comparison inside the game (CM_COMPARAR=1) never sees.

Both get the same arguments (a region of memory of its own for each pointer; small numbers, single bits and -1 for the numbers) and
the same memory (zeros, or pointers and small numbers mixed). The routines that they call are stubs: who was called and with what is
written down, and the same question gets the same answer on both sides; only the short ones that call nobody, and what ours do not
replace, really run. Then the calls, the memory changed and the value returned are compared. A routine that only one of the two calls
(the other does its work by itself) is then really run too, on both sides, and so on until nothing like that is left.

  SWAP    ours does what the original does only with two of its arguments changed over: they are the wrong way round
  CALL    ours makes a call of the original's with the arguments in another order
  other   the memory left, the value returned or the functions called are not the same: to be read against the original
  read    the same, of a routine that was read already: levas/reorganizacao/emulacao_lida.json says why it is harmless
  same    the same calls, memory and value in every run that came to its end
  RECORD  only with --records: what is in a record of the routine's own, or in the memory it asked the game for, is not the same

With --records the routines that get the address of a record on the stack really run too, with the original's code on both sides (as deep
as three calls): a field that ours writes somewhere else in it shows. Most of what is accused there are bytes nobody sets nor reads
(the texts of the news): read each against the original. The other kinds are not told in that mode.

What it does not see: what depends on the work of a stub; the value returned after the game's own error box; a loop of more than
20000 instructions.

Usage: python emular_rotinas.py [--exe EXE] [--dll DLL] [--pdb FOLDER] [--only NAME,NAME | --only @FILE] [--but @FILE]
                                [--workers N] [--turns N] [--sweep] [--records] [--out FILE.jsonl]
       (default: jogo\\cm0102.exe, the release build of rust/ and the .pdb beside it, 4 workers of some 300 MB; all of them take
       about an hour with --workers 6 --turns 5 --sweep, which tries each bit of every number). Needs unicorn, numpy, pefile and
       capstone. Exit code 1 when there is a SWAP or a CALL."""
import bisect
import collections
import ctypes
import ctypes.wintypes as w
import glob
import itertools
import json
import multiprocessing
import os
import re
import struct
import sys
import time
import zlib

import capstone
import numpy as np
import pefile
from unicorn import (UC_ARCH_X86, UC_HOOK_INTR, UC_HOOK_MEM_READ, UC_HOOK_MEM_UNMAPPED, UC_HOOK_MEM_WRITE, UC_MEM_FETCH_UNMAPPED,
                     UC_MODE_32, UC_PROT_ALL, UC_PROT_READ, UC_PROT_WRITE, Uc, UcError)
from unicorn.x86_const import (UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EBX, UC_X86_REG_ECX, UC_X86_REG_EDI, UC_X86_REG_EDX,
                               UC_X86_REG_EFLAGS, UC_X86_REG_EIP, UC_X86_REG_ESI, UC_X86_REG_ESP, UC_X86_REG_FPCW, UC_X86_REG_FPSW,
                               UC_X86_REG_FPTAG)

import convencoes

R = convencoes.R
TWO = convencoes.TWO_WORDS
A = sys.argv[1:]


def option(name, default):
    return A[A.index(name) + 1] if name in A else default


EXE = convencoes.EXE
DLL = option('--dll', os.path.join(R, 'rust', 'target', 'i686-pc-windows-msvc', 'release', 'ddraw.dll'))
PDB = option('--pdb', os.path.dirname(DLL))
TURNS, SWEEP, RECORDS = int(option('--turns', '4')), '--sweep' in A, '--records' in A
VARIANTS = 4   # the memory: zeros, mostly pointers, mostly small numbers, half and half
PIECE = 30     # the routines of a process: what the emulator translates stays in its memory until it ends

DLL_BASE, STACK, ARGS, HEAP, NEW, END = 0x60000000, 0x2f000000, 0x30000000, 0x38000000, 0x3a000000, 0x2e000000
STEP, STACK_SIZE, HEAP_SIZE, NEW_SIZE = 0x40000, 0x100000, 0x100000, 0x400000   # STEP: the region of each argument
TEXT, LIBRARY, TEXT_END = 0x401000, 0x944000, 0x960000   # the game's code, then the C library's
DATES = 0x549e00, 0x54d200   # date.cpp: it really runs too, whoever calls it
DATA = 0x9b0000   # the exe's variables, up to its end
NOTHING = 0xad9c64   # the empty text of the whole game
SMALL = ('i8', 'u8', 'i16', 'u16', 'i32', 'u32', 'bool', 'f32')
MEMORY = {0x944cf1: 'new', 0x944e46: 'new', 0x945501: 'calloc', 0x945667: 'realloc', 0x9452ca: 'free', 0x944c94: 'free', 0x945934: 'exit'}
KEPT = 0x785830, 0x7ff010   # the slot of a news item and the parameter of a screen: to read one and not use it is nothing
BOX = 0x5e8290   # the game's own error box: what a routine returns after it is what the box left
# what our DLL asks of Windows on the way: the bytes it takes and the answer
WINDOWS = {'GetEnvironmentVariableW': (12, 0), 'GetLastError': (0, 203), 'SetLastError': (4, 0), 'GetProcessHeap': (0, 1), 'HeapFree': (12, 1),
           'TlsGetValue': (4, 0), 'TlsSetValue': (8, 1), 'TlsAlloc': (0, 1), 'AcquireSRWLockExclusive': (4, 0), 'ReleaseSRWLockExclusive': (4, 0),
           'TryAcquireSRWLockExclusive': (4, 1), 'GetCurrentThreadId': (0, 1), 'GetTickCount': (0, 0), 'GetModuleFileNameW': (12, 0),
           'CreateFileW': (28, 0xffffffff), 'GetFileAttributesW': (4, 0xffffffff), 'GetCurrentDirectoryW': (8, 0), 'GetFullPathNameW': (16, 0),
           'CloseHandle': (4, 1), 'FindFirstFileW': (8, 0xffffffff), 'FindFirstFileExW': (24, 0xffffffff)}
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


READ = {n for group in json.load(open(os.path.join(R, 'levas', 'reorganizacao', 'emulacao_lida.json'), encoding='utf-8')).values() for n in group}


class Num(int):
    """The value of an argument that is a number, not an address."""


def parts(x):
    return {x, x & 0xff, x & 0xffff, (x & 0xff ^ 0x80) - 0x80 & 0xffffffff, (x & 0xffff ^ 0x8000) - 0x8000 & 0xffffffff}


def near(x, y):
    """Two values of an argument: the original often pushes a register with only its low byte or half written (a colour), and ours an
    empty record of its own for a club or a person that is not there (index -1)."""
    if y == 'ours' or isinstance(y, int) and DLL_BASE <= y < DLL_BASE + 0x2000000:
        return x == y or isinstance(x, int)
    return x == y or isinstance(x, Num) and isinstance(y, Num) and (
        int(y) in parts(x) or int(x) in parts(y) or all(STACK <= v < STACK + STACK_SIZE for v in (x, y)))


def alike(x, y):
    return x == y or x is not None and y is not None and x[0] == y[0] and len(x[1]) == len(y[1]) and all(map(near, x[1], y[1]))


def rough(call):
    """A call with what a half written register leaves uncertain taken out, for calls in another order or made once more."""
    return call[0], tuple('stack' if STACK <= v < STACK + STACK_SIZE else ('n', v & 0xff) if isinstance(v, Num) else v for v in
                          (0 if isinstance(v, str) else v for v in call[1]))


def ended(e):
    return 'dies' if re.match(r'int \d|fault|import|panic', e or '') else e


def listed(name):
    """The routines an option names: NAME,NAME or @FILE with one a line."""
    text = option(name, '')
    return set((open(text[1:], encoding='utf-8').read() if text[:1] == '@' else text.replace(',', ' ')).split())


def symbols():
    """The functions of our DLL by their names, from the .pdb: name -> addresses from the base."""
    class Symbol(ctypes.Structure):
        _fields_ = [('SizeOfStruct', w.ULONG), ('TypeIndex', w.ULONG), ('Reserved', ctypes.c_ulonglong * 2), ('Index', w.ULONG), ('Size', w.ULONG),
                    ('ModBase', ctypes.c_ulonglong), ('Flags', w.ULONG), ('Value', ctypes.c_ulonglong), ('Address', ctypes.c_ulonglong),
                    ('Register', w.ULONG), ('Scope', w.ULONG), ('Tag', w.ULONG), ('NameLen', w.ULONG), ('MaxNameLen', w.ULONG), ('Name', ctypes.c_char * 2000)]
    dbg, me, base, out = ctypes.WinDLL('dbghelp'), w.HANDLE(0x4321), 0x10000000, collections.defaultdict(set)
    dbg.SymSetOptions(2)   # (undecorated)
    dbg.SymInitialize(me, PDB.encode(), False)
    dbg.SymLoadModuleEx.restype = ctypes.c_ulonglong
    dbg.SymLoadModuleEx.argtypes = [w.HANDLE, w.HANDLE, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_ulonglong, w.DWORD, ctypes.c_void_p, w.DWORD]
    if not dbg.SymLoadModuleEx(me, None, DLL.encode(), b'ddraw', base, pefile.PE(DLL, fast_load=True).OPTIONAL_HEADER.SizeOfImage, None, 0):
        sys.exit('no debug names: ' + PDB)
    call = ctypes.WINFUNCTYPE(w.BOOL, ctypes.POINTER(Symbol), w.ULONG, ctypes.c_void_p)

    def one(p, _size, _context):
        if p.contents.Tag == 5:   # (a function)
            out[p.contents.Name.decode(errors='replace')].add(p.contents.Address - base)
        return True
    dbg.SymEnumSymbols.argtypes = [w.HANDLE, ctypes.c_ulonglong, ctypes.c_char_p, call, ctypes.c_void_p]
    dbg.SymEnumSymbols(me, base, b'*', call(one), None)
    return dict(out)


def image(path, base):
    """A program as it is in memory at `base`, and its imports (where each address goes -> the name)."""
    pe = pefile.PE(path, fast_load=True)
    b = bytearray(pe.get_memory_mapped_image())
    b += bytes(max(0, pe.OPTIONAL_HEADER.SizeOfImage - len(b)))
    d, delta = pe.OPTIONAL_HEADER.DATA_DIRECTORY[5], base - pe.OPTIONAL_HEADER.ImageBase
    at = d.VirtualAddress
    while delta and at < d.VirtualAddress + d.Size:
        page, size = struct.unpack_from('<II', b, at)
        for (e,) in struct.iter_unpack('<H', b[at + 8:at + size]):
            if e >> 12 == 3:
                k = page + (e & 0xfff)
                struct.pack_into('<I', b, k, struct.unpack_from('<I', b, k)[0] + delta & 0xffffffff)
        at += size
    pe.parse_data_directories([1])
    return b, {i.address - pe.OPTIONAL_HEADER.ImageBase: (i.name or b'?').decode() for e in getattr(pe, 'DIRECTORY_ENTRY_IMPORT', []) for i in e.imports}


def pops(code, base, start, cache):
    """The bytes the routine at `start` takes off the stack when it returns."""
    if start not in cache:
        seen, todo, cache[start] = set(), [start], 0
        while todo and len(seen) < 4000:
            at = todo.pop()
            while at not in seen and 0 <= at - base < len(code):
                seen.add(at)
                i = next(md.disasm(bytes(code[at - base:at - base + 16]), at, 1), None)
                if i is None or i.mnemonic == 'int3':
                    break
                to = int(i.op_str, 16) if i.op_str.startswith('0x') else 0
                if i.mnemonic == 'ret':
                    cache[start], todo = int(i.op_str or '0', 0), []
                    break
                if i.mnemonic == 'jmp':
                    todo += [to] if to else []
                    break
                if i.mnemonic[0] == 'j':
                    todo.append(to)
                at += i.size
    return cache[start]


def lengths():
    """The length of each routine of the original that ours replace (rust/src/signatures.rs)."""
    text = open(os.path.join(R, 'rust', 'src', 'signatures.rs'), encoding='utf-8').read()
    return {int(a, 16): int(n) for a, n in re.findall(r'^    \((0x[0-9a-f]+), (\d+), ', text, re.M)}


def alone(code, start, size):
    """Whether a routine of the original is short and calls nobody."""
    return size <= 0x100 and not any(i.mnemonic == 'call' or i.mnemonic == 'jmp' and not i.op_str.startswith('0x')
                                     for i in md.disasm(code[start - 0x400000:start - 0x400000 + size], start))


class Bench:
    """The emulator with both programs in it."""
    def __init__(self, places, size, names):
        self.places, self.variant, self.turn, self.open = places, None, 0, set()
        self.known = {a for a, p in places.items() if p[0] in READ}
        self.code, imports = image(EXE, 0x400000)
        self.dll, dll_imports = image(DLL, DLL_BASE)
        # (the original keeps its exception handlers at fs:[0], which here is the place of a null pointer: somewhere else)
        self.code = re.sub(rb'(\x64(?:\xa1|\xa3|[\x89\x8b][\x05\x0d\x15\x1d\x25\x2d\x35\x3d]))\0\0\0\0', lambda m: m[1] + b'\0\x7f\0\0', bytes(self.code))
        self.dll_code = None
        self.pops_exe, self.pops_dll = {}, {}
        self.closed = {a for a, n in size.items() if TEXT <= a < LIBRARY and not alone(self.code, a, n) and not DATES[0] <= a < DATES[1]}
        short = collections.defaultdict(set)
        for s, at in names.items():
            if s.startswith('ddraw::'):
                short[s.split('::')[-1]] |= at
        self.ours = {a: DLL_BASE + next(iter(short[p[0]])) for a, p in places.items() if len(short[p[0]]) == 1 and a in size}
        self.entry = {}
        for a, at in self.ours.items():
            self.entry.setdefault(at, a)
        silent = re.compile(r'registro::|comparison::(branch|note_fix)|fmt::format::format_inner$')
        panic = re.compile(r'core::panicking::|rust_panic|raw_vec::(capacity_overflow|handle_error)|handle_alloc_error|slice_\w+_fail|option::(unwrap|expect)_failed')
        self.silent = {DLL_BASE + a for s, at in names.items() if silent.search(s) for a in at}
        self.panic = {DLL_BASE + a for s, at in names.items() if panic.search(s) for a in at}
        blank = bytearray(self.code)   # (an int3 at the entrance of each routine that is a stub)
        for a in list(self.closed) + list(MEMORY):
            blank[a - 0x400000] = 0xcc
        self.imports = {}
        for table, where, first in ((imports, blank, 0xa000), (dll_imports, self.dll, 0x8000)):
            for k, (at, name) in enumerate(table.items()):
                struct.pack_into('<I', where, at, first + 4 * k)
                self.imports[first + 4 * k] = name
        self.dll_code = bytes(self.dll)
        for at in [at for at, a in self.entry.items() if a in self.closed] + list(self.silent) + list(self.panic):
            self.dll[at - DLL_BASE] = 0xcc
        self.blank = blank
        self.u = u = Uc(UC_ARCH_X86, UC_MODE_32)
        for a, n, runs in ((0, 0x8000, 0), (0x8000, 0x8000, 1), (0x400000, len(blank), 1), (DLL_BASE, len(self.dll), 1), (STACK, STACK_SIZE, 0),
                           (ARGS, 32 * STEP, 0), (HEAP, HEAP_SIZE, 0), (NEW, NEW_SIZE, 0), (END, 0x1000, 1)):
            u.mem_map(a, n + 0xfff & ~0xfff, UC_PROT_ALL if runs else UC_PROT_READ | UC_PROT_WRITE)
        u.mem_write(DLL_BASE, bytes(self.dll))
        u.mem_write(0x8000, b'\xcc' * 0x8000)
        u.mem_write(END, b'\xf4' * 0x1000)

        self.dirty, self.lazy, self.reads, self.stop, self.fresh, self.freshest = [], set(), set(), None, 0, 0
        u.hook_add(UC_HOOK_INTR, self.on_int)
        for lo, hi in ((0, STACK - 1), (ARGS, NEW - 1), (NEW + NEW_SIZE, 0xffffffff)):   # (not the stack, nor what was just allocated)
            u.hook_add(UC_HOOK_MEM_WRITE, self.on_write, None, lo, hi)
        u.hook_add(UC_HOOK_MEM_READ, self.on_read, None, ARGS, ARGS + 32 * STEP - 1)
        u.hook_add(UC_HOOK_MEM_UNMAPPED, self.on_unmapped)

    def on_int(self, u, number, _):
        self.stop = number
        u.emu_stop()

    def on_write(self, _u, _kind, a, size, _v, _):
        self.dirty.append((a, size))

    def on_read(self, _u, _kind, a, size, _v, _):
        self.reads.add(((a - ARGS) // STEP, (a - ARGS) % STEP, size))

    def on_unmapped(self, u, kind, a, size, _v, _):
        """A place outside everything (a small number taken for an address): a page like the others, the same for both."""
        if kind == UC_MEM_FETCH_UNMAPPED:
            return False
        for p in {a & 0xfffff000, a + size - 1 & 0xfffff000} - self.lazy:
            u.mem_map(p, 0x1000, UC_PROT_READ | UC_PROT_WRITE)
            u.mem_write(p, self.page)
            self.lazy.add(p)
        return True

    def fill(self, variant):
        """The memory both start from."""
        r = np.random.default_rng(variant)

        def words(n):
            if variant == 0:
                return bytes(4 * n)
            small = r.choice(np.array([0, 0, 1, 1, 2, 3, 5, 9], dtype='u1'), 4 * n).view('<u4')
            address = (HEAP + 4 * r.integers(0, 0x30000, n)).astype('<u4')
            return np.where(r.random(n) < (0, 0.75, 0.2, 0.5)[variant], address, small).astype('<u4').tobytes()
        self.args, self.heap = words(32 * STEP // 4), words(HEAP_SIZE // 4)
        self.page, self.variant, self.now = self.heap[:0x1000], variant, bytearray(self.blank)
        if variant:   # the variables that start at zero
            lo, hi = DATA - 0x400000, len(self.now) & ~3
            x, y = np.frombuffer(bytes(self.now[lo:hi]), dtype='<u4').copy(), np.frombuffer(words((hi - lo) // 4), dtype='<u4')
            self.now[lo:hi] = np.where(x == 0, y, x).astype('<u4').tobytes()
            self.now[NOTHING - 0x400000:NOTHING - 0x400000 + 4] = bytes(4)
        for a, b in ((0x400000, self.now), (ARGS, self.args), (HEAP, self.heap), (0, bytes(0x8000))):
            self.u.mem_write(a, bytes(b))

    def restore(self):
        for a, n in self.dirty:
            for base, b in ((0x400000, self.now), (ARGS, self.args), (HEAP, self.heap), (DLL_BASE, self.dll), (0, bytes(0x8000))):
                if base <= a < base + len(b):
                    self.u.mem_write(a, bytes(b[a - base:a - base + n]))
                    break
        for p in self.lazy:
            self.u.mem_unmap(p, 0x1000)
        self.dirty, self.lazy = [], set()

    def value(self, v):
        """An address as both would say it."""
        for a, n, s in ((STACK, STACK_SIZE, 'stack'), (NEW, NEW_SIZE, 'new'), (DLL_BASE, len(self.dll), 'ours')):
            if a <= v < a + n:
                return s
        return v

    def answer(self, a, said, times, sp):
        """What the stub of `a` returns: the same for the same question; a list comes to its end, and each draw is another."""
        name, _abi, _types, ret = self.places.get(a, ('', '', [], 'u32'))[:4]
        goes_on = re.search(r'next|prev|rand|draw', name)
        times[a] += 1
        if self.variant == 0 and not self.turn or re.search('next|prev', name) and times[a] % 5 == 4:
            return 0
        question = [('stack' if sp <= v < STACK + STACK_SIZE else int(v) & 0xff) if isinstance(v, Num) else v for v in said]   # (`near`)
        h = zlib.crc32(repr((self.variant, self.turn, a, times[a] if goes_on else 0, question)).encode())
        if ret in SMALL and not re.search('next|prev', name):
            return (0, 1, 1, 0, 2, 3, h >> 8 & 0x7f, 0xffffffff)[h & 7]
        return (HEAP + 4 * (h % 0x30000)) if h & 7 else 0

    def entrance(self, at, away):
        """Takes the int3 away from the entrance of a routine, or puts it back."""
        base, whole, now = (DLL_BASE, self.dll_code, self.dll) if at >= DLL_BASE else (0x400000, self.code, self.now)
        self.u.mem_write(at, bytes((whole if away else now)[at - base:at - base + 1]))
        self.u.ctl_remove_cache(at, at + 16)

    def run(self, address, ours, args):
        """What one of the two does: the calls, the memory changed, the value returned, how it ended and what it read of its arguments."""
        u, (_name, abi, _types, ret) = self.u, self.places[address][:4]
        start, *others = [self.ours.get(a, a) if ours and (not RECORDS or a == address) else a for a in [address, *self.open]]
        for at in {start, *others}:
            self.entrance(at, True)
        regs = {'thiscall': 1, 'fastcall': 2}.get(abi, 0)
        esp = STACK + STACK_SIZE - 0x1000
        u.mem_write(esp - 0x10000, bytes(0x11000))
        u.mem_write(esp, struct.pack('<%dI' % (1 + len(args[regs:])), END, *args[regs:]))
        for r in (UC_X86_REG_EAX, UC_X86_REG_EBX, UC_X86_REG_ECX, UC_X86_REG_EDX, UC_X86_REG_ESI, UC_X86_REG_EDI, UC_X86_REG_EBP):
            u.reg_write(r, 0)
        for r, v in zip((UC_X86_REG_ECX, UC_X86_REG_EDX), args[:regs]):
            u.reg_write(r, v)
        for r, v in ((UC_X86_REG_ESP, esp), (UC_X86_REG_EFLAGS, 2), (UC_X86_REG_FPCW, 0x27f), (UC_X86_REG_FPSW, 0), (UC_X86_REG_FPTAG, 0xffff)):
            u.reg_write(r, v)   # (the run before may have been cut in the middle of a copy backwards, or of a sum)
        self.reads, calls, pc, end, new, times = set(), [], start, 'long', NEW, collections.Counter()
        mine = NEW + NEW_SIZE // 2
        u.mem_write(NEW, bytes(self.fresh))
        u.mem_write(NEW + NEW_SIZE // 2, bytes(self.freshest))
        for _ in range(300):
            self.stop = None
            try:
                u.emu_start(pc, END, count=20000)
            except UcError:
                pc = u.reg_read(UC_X86_REG_EIP)
                k, off = divmod(pc - ARGS, STEP)
                if off or not 0 <= k < 32:
                    end = 'virtual call' if ARGS <= pc < NEW or pc < 0x8000 else 'fault'
                    break
                sp = u.reg_read(UC_X86_REG_ESP)   # (an argument that is a function: the comparer of a sort)
                pc, *top = struct.unpack('<3I', bytes(u.mem_read(sp, 12)))
                calls.append((k, tuple(map(self.value, top))))
                u.reg_write(UC_X86_REG_EAX, 0)
                u.reg_write(UC_X86_REG_ESP, sp + 4)
                continue
            pc = u.reg_read(UC_X86_REG_EIP)
            if self.stop is None:
                end = 'ret' if pc == END else 'long'
                break
            if self.stop != 3:
                end = 'int %d' % self.stop
                break
            at, sp = pc - 1, u.reg_read(UC_X86_REG_ESP)
            if RECORDS and ours and self.entry.get(at, 0) in self.open:
                pc = self.entry[at]
                continue
            if not RECORDS and ours and at in self.open and at in self.ours:   # (called by its place in the exe: ours is what runs in the game)
                pc = self.ours[at]
                continue
            pc, *top = struct.unpack('<25I', bytes(u.mem_read(sp, 100)))
            a, pop, answer = self.entry.get(at, at), 0, 0
            if at in self.silent:
                pop = pops(self.dll_code, DLL_BASE, at, self.pops_dll)
            elif at in self.panic:
                end = 'panic'
                break
            elif a in MEMORY or self.imports.get(at) in ('HeapAlloc', 'HeapReAlloc'):
                kind = MEMORY.get(a) or self.imports[at]
                if kind == 'exit':
                    end = 'exit'
                    break
                want = {'new': top[0], 'calloc': top[0] * top[1], 'realloc': top[1], 'HeapAlloc': top[2], 'HeapReAlloc': top[3], 'free': 0}[kind]
                if RECORDS and kind in ('HeapAlloc', 'HeapReAlloc'):
                    answer, mine = mine, mine + min(want, 0x20000) + 15 & ~15
                    if mine > NEW + NEW_SIZE - 0x40000:
                        break
                elif kind != 'free':
                    answer, new = new, new + min(want, 0x20000) + 15 & ~15
                    if new > NEW + (NEW_SIZE // 2 if RECORDS else NEW_SIZE) - 0x40000:
                        break
                pop = {'HeapAlloc': 12, 'HeapReAlloc': 16}.get(kind, 0)
            elif at in self.imports:
                if self.imports[at] not in WINDOWS:
                    end = 'import ' + self.imports[at]
                    break
                pop, answer = WINDOWS[self.imports[at]]
            elif TEXT <= a < TEXT_END:
                p, pop = self.places.get(a), pops(self.code, 0x400000, a, self.pops_exe)
                raw = top[:pop // 4]
                if p:
                    kinds = [t for t in p[2] for _ in range(2 if t in TWO else 1)]
                    in_regs = {'thiscall': 1, 'fastcall': 2}.get(p[1], 0)
                    raw = [u.reg_read(r) for r in (UC_X86_REG_ECX, UC_X86_REG_EDX)[:in_regs]] + top[:max(0, len(kinds) - in_regs)]
                    said = [v & (0xff if t in ('i8', 'u8') else 0xffff) if t in ('i8', 'u8', 'i16', 'u16') else Num(v) if t in ('i32', 'u32') else self.value(v)
                            for v, t in zip(raw, kinds)]
                    said = said[:2] if 'LanglibArgs' in p[2] else said   # (a text with what goes in it: how much, only the text says)
                    said = ['unread', *said[1:]] if p[-1] is True else said
                else:
                    said = [v if isinstance(v, str) or ARGS <= v < NEW else Num(v) for v in map(self.value, raw)]
                calls.append((a, tuple(said)))
                answer = self.answer(a, said, times, sp)
                if p and p[3] in ('f32', 'f64'):   # (the answer goes on the stack of the numbers with a point: two instructions do it)
                    u.mem_write(END + 0x800, b'\xd9\x05' + struct.pack('<I', END + 0x900) + b'\xc2' + struct.pack('<H', pop))
                    u.mem_write(END + 0x900, struct.pack('<f', (0.0, 1.0, 2.5, 6.5, -1.0, 40.0, 100.0)[zlib.crc32(b'%d' % answer) % 7] if answer else 0.0))
                    u.ctl_remove_cache(END + 0x800, END + 0x810)
                    pc = END + 0x800
                    continue
            else:
                end = 'fault'
                break
            for r, v in ((UC_X86_REG_EAX, answer), (UC_X86_REG_ECX, 0), (UC_X86_REG_EDX, 0), (UC_X86_REG_ESP, sp + 4 + pop)):
                u.reg_write(r, v)
            if pc == END:
                end = 'ret'
                break
        eax, change = u.reg_read(UC_X86_REG_EAX), {}
        self.fresh, self.freshest = min(new - NEW + 0x20000, NEW_SIZE // 2), min(mine - NEW - NEW_SIZE // 2 + 0x20000, NEW_SIZE // 2)
        made = self.made(bytes(u.mem_read(NEW, new - NEW))) if RECORDS else b''
        for a, n in self.dirty:
            for base, b in ((DATA, self.now[DATA - 0x400000:] if DATA <= a < 0x400000 + len(self.now) else b''), (ARGS, self.args), (HEAP, self.heap)):
                if base <= a < base + len(b):
                    change.update((a + k, v) for k, v in enumerate(u.mem_read(a, n)) if b[a - base + k] != v)
            if a & 0xfffff000 in self.lazy:
                change.update((a + k, v) for k, v in enumerate(u.mem_read(a, n)) if self.page[a + k & 0xfff] != v)
        for a in {a & ~3 for a in change}:   # (an address of the stack, of our DLL or just allocated is only that)
            v = self.value(struct.unpack('<I', bytes(u.mem_read(a, 4)))[0]) if a & 0xfffff000 in self.lazy or 0x400000 <= a < NEW else 0
            if isinstance(v, str):
                change.update((a + k, v) for k in range(4))
        wide = {'': 0, 'i8': 0xff, 'u8': 0xff, 'bool': 0xff, 'i16': 0xffff, 'u16': 0xffff, 'f32': 0, 'f64': 0, '!': 0}.get(ret, 0xffffffff)
        self.restore()
        for at in {start, *others}:
            self.entrance(at, False)
        return dict(calls=calls, change=change, ret=self.value(eax & wide), end=end, reads=set(self.reads), made=made)

    def made(self, b):
        """What was written in the memory a run allocated, with the addresses of its own stack and program taken out."""
        out = bytearray(b)
        for k in range(0, len(b) - 3):
            if b[k + 3] in (0x2f, 0x60, 0x61):
                v = struct.unpack_from('<I', b, k)[0]
                if STACK <= v < STACK + STACK_SIZE or DLL_BASE <= v < DLL_BASE + len(self.dll):
                    out[k:k + 4] = b'\xee' * 4
        return bytes(out)

    def both(self, address, args):
        """The two of them and the verdict."""
        self.open, self.depth = set(), 0
        while True:
            o, r = self.run(address, False, args), self.run(address, True, args)
            verdict = judge(o, r)
            if RECORDS and verdict in ('same', 'order') and o['end'] in ('ret', 'exit'):
                if o['made'] != r['made']:
                    return o, r, 'record'
                # the routines that get a record of the routine's own really run, so that what is in it is seen
                deeper = {c[0] for e in (o, r) for c in e['calls'] if 'stack' in c[1]} & self.closed - self.open - self.known
                if deeper and self.depth < 3:
                    self.depth += 1
                    self.open |= deeper
                    continue
                return o, r, verdict
            if RECORDS and self.depth and verdict == 'other':
                return o, r, 'record'
            x, y = (collections.Counter(c[0] for c in e['calls']) for e in (o, r))
            more = {a for a in x.keys() | y.keys() if x[a] != y[a]} & self.closed - self.open
            if verdict != 'other' or not more:
                return o, r, verdict
            self.open |= more

    def given(self, types, null=None):
        """The dwords of the arguments: a region for each pointer (none for the argument `null`), a number for each number."""
        out = []
        for k, t in enumerate(types):
            h = zlib.crc32(b'%d %d %d' % (self.variant, self.turn, k))
            wild = (0, 1, 2, 3, 100, 1 << h % 25, 1 << h % 25 | 1 << (h >> 8) % 25, 0x30 | 1 << (h >> 8) % 25, h >> 12 & 0xff, 0xffffffff)[(h >> 20) % 10]
            number = k + 1 if self.variant < 2 and not self.turn else (k * 3 + 1) % 5 if self.turn % 3 == 0 else wild
            out.append([number] if t in SMALL else [k + 1, 0] if t in TWO else [0 if k == null else ARGS + k * STEP])
        return out


def returned(x, y):
    """The same value returned: of the original's whole register its low byte or half may be all that it means."""
    return x == y or x == 'stack' or isinstance(x, int) and isinstance(y, int) and y in parts(x)


def judge(o, r):
    """'same', 'order' (the same work in another order or with a question asked again), 'cut' (no judgement: a loop, or a call through
    a pointer of the memory made up) or 'other'."""
    whole = [e['end'] in ('ret', 'exit') for e in (o, r)]
    n = min(len(o['calls']), len(r['calls']))
    if all(map(alike, o['calls'][:n], r['calls'][:n])) and not all(whole) and (ended(o['end']) != ended(r['end']) or 'long' in (o['end'], r['end'])):
        return 'cut'
    whatever = o['end'] != 'ret' or any(c[0] == BOX for c in o['calls'])
    work = o['change'] == r['change'] and (whatever or returned(o['ret'], r['ret'])) and ended(o['end']) == ended(r['end'])
    if work and len(o['calls']) == len(r['calls']) and all(map(alike, o['calls'], r['calls'])):
        return 'same'
    x, y = ({rough(c) for c in e['calls'] if c[0] not in KEPT} for e in (o, r))
    return 'order' if work and x == y else 'cut' if 'long' in (o['end'], r['end']) else 'other'


def tell(b, o, r):
    def one(c):
        return c and '%s%s' % (b.places[c[0]][0] if c[0] in b.places else hex(c[0]), tuple(hex(v) if isinstance(v, int) else v for v in c[1]))
    first = next(((x, y) for x, y in itertools.zip_longest(o['calls'], r['calls']) if not alike(x, y)), None)
    where = sorted(k for k in o['change'].keys() | r['change'].keys() if o['change'].get(k) != r['change'].get(k))
    return 'calls %d/%d%s; memory %d/%d%s; returns %s/%s; ends %s/%s' % (
        len(o['calls']), len(r['calls']), ', first %s ours %s' % (one(first[0]), one(first[1])) if first else '', len(o['change']), len(r['change']),
        ', first at %#x: %s ours %s' % (where[0], o['change'].get(where[0]), r['change'].get(where[0])) if where else '', o['ret'], r['ret'], o['end'], r['end'])


def try_one(b, address, given, out, swap):
    if len(out['why']) == 4:   # (enough to be read)
        return
    types, flat = b.places[address][2], [x for y in given for x in y]
    o, r, verdict = b.both(address, flat)
    out['runs'][verdict] += 1
    if verdict not in ('other', 'record') or RECORDS and verdict == 'other':
        return
    if verdict == 'record':
        k = next((k for k, (x, y) in enumerate(zip(o['made'], r['made'])) if x != y), None)
        out['why'].append('RECORD memory %d turn %d (%s), really run %s: %s%s' % (b.variant, b.turn, ', '.join(map(hex, flat)), sorted(b.places[a][0] if a in b.places else hex(a) for a in b.open), tell(b, o, r),
                          '' if k is None else '; allocated, first at %#x: %s ours %s' % (k, o['made'][k & ~3:(k & ~3) + 24].hex(' ', 4), r['made'][k & ~3:(k & ~3) + 24].hex(' ', 4))))
        return
    out['why'].append('memory %d turn %d (%s): %s' % (b.variant, b.turn, ', '.join(map(hex, flat)), tell(b, o, r)))
    for (ca, x), (cb, y) in zip(o['calls'], r['calls']):
        if ca != cb:
            break
        if not alike((ca, x), (cb, y)):
            if len(x) == len(y) and sorted(map(str, x)) == sorted(map(str, y)):
                out['call'][b.places[ca][0] if ca in b.places else hex(ca)] = '%s ours %s' % (x, y)
            break
    work = len(o['calls']) + len(o['change']) + len(o['reads']) + bool(o['ret'])
    for i, j in itertools.combinations(range(len(types)), 2) if swap and work else ():
        if len(given[i]) == len(given[j]) and given[i] != given[j]:
            g = list(given)
            g[i], g[j] = g[j], g[i]
            if judge(o, b.run(address, True, [x for y in g for x in y])) in ('same', 'order'):
                out['swap']['%d and %d' % (i + 1, j + 1)] += 1


def piece(job):
    places, size, names, todo = job
    b = Bench(places, size, names)
    done = {a: dict(address=hex(a), name=places[a][0], file=places[a][4], runs=collections.Counter(), why=[], call={}, swap=collections.Counter()) for a in todo}
    for v in range(VARIANTS):   # (the memory is filled once for all of them)
        b.fill(v)
        for a in todo:
            types, out = places[a][2], done[a]
            try:
                b.turn = 0
                nulls = [k for k, t in enumerate(types) if k and t not in SMALL and t not in TWO] if v == 1 else []
                for null in [None] + nulls:
                    try_one(b, a, b.given(types, null), out, True)
                for b.turn in range(1, 1 + (TURNS if v else 0)):
                    try_one(b, a, b.given(types), out, b.turn < 3)
                b.turn = 0
                for k, t in enumerate(types):
                    for bit in range(int(t[1:])) if SWEEP and v in (0, 2) and t in ('i16', 'u16', 'i32', 'u32') and (v == 0 or len(types) < 6) else ():
                        given = b.given(types)
                        given[k] = [1 << bit]
                        try_one(b, a, given, out, False)
            except (UcError, OSError, struct.error) as e:   # (the emulator itself)
                out['why'].append('not run to the end: %r' % e)
                b = Bench(places, size, names)
                b.fill(v)
    return list(done.values())


def main():
    t, size = time.time(), lengths()
    # (ours that do not read their `this`: whoever calls them may give them anything there)
    deaf = {n for p in glob.glob(os.path.join(R, 'rust', 'src', '**', '*.rs'), recursive=True)
            for n in re.findall(r'extern "thiscall" fn (\w+)\(_', open(p, encoding='utf-8').read())}
    places = {a: (name, abi, types, ret, path, name in deaf) for a, name, abi, types, ret, path in convencoes.routines() if abi}
    names, only, but = symbols(), listed('--only'), listed('--but')
    read = json.load(open(os.path.join(R, 'levas', 'reorganizacao', 'emulacao_lida.json'), encoding='utf-8'))
    read = {n for group in read.values() for n in group}
    short = collections.Counter(s.split('::')[-1] for s, at in names.items() if s.startswith('ddraw::') for _ in at)
    todo = sorted(a for a, p in places.items() if a in size and short[p[0]] == 1 and (not only or p[0] in only) and p[0] not in but)
    print('%d routines to run of %d' % (len(todo), len(places)), flush=True)
    cut = range(0, len(todo), PIECE)
    jobs = ((places, size, names, todo[k:k + PIECE]) for k in cut)
    tally, accused, others, out = collections.Counter(), [], [], open(option('--out', os.devnull), 'w', encoding='utf-8')
    with multiprocessing.Pool(min(len(cut), int(option('--workers', '4'))), maxtasksperchild=1) as pool:
        for k, done in enumerate(pool.imap_unordered(piece, jobs)):
            for r in done:
                kind = 'RECORD' if r['runs']['record'] else 'SWAP' if r['swap'] else 'CALL' if r['call'] else 'other' if r['runs']['other'] else 'same' if r['runs']['same'] + r['runs']['order'] else 'not judged'
                kind = 'read' if kind in ('SWAP', 'CALL', 'other') and r['name'] in read else kind
                tally[kind] += 1
                accused += [(kind, r)] if kind in ('SWAP', 'CALL') else []
                others += [r] if kind in ('other', 'RECORD') else []
                out.write(json.dumps(dict(r, kind=kind)) + '\n')
            out.flush()
            print('%d of %d pieces, %.0f s' % (k + 1, len(cut), time.time() - t), flush=True)
    for kind, r in accused:
        print(kind, r['address'], r['name'], '(%s)' % r['file'], dict(r['swap']) or r['call'], dict(r['runs']), r['why'][:1])
    for r in others:
        print('other', r['address'], r['name'], '(%s)' % r['file'], dict(r['runs']), '\n   ' + '\n   '.join(r['why']))
    print(', '.join('%d %s' % (n, k) for k, n in tally.most_common()))
    return 1 if accused else 0


if __name__ == '__main__':
    sys.exit(main())
