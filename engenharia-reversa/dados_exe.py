r"""The data of cm0102.exe as Rust code, for the standalone exe (docs/EXE_INDEPENDENTE.md).

Writes exe/src/data/{rdata,data,rsrc}.rs: every non-zero run of the `.rdata`, the initial values of the `.data` and the
`.rsrc` as `(virtual address, b"bytes")`, split at each address the Rust code already names
(`G_*`, `KEY_*`, `F64_*`... the `const NAME: usize = 0x...` of rust/src), with the name beside it. The exe copies them to
the same virtual addresses at start-up; the zeros (and the `.bss`) are the zeroed memory. `--conferir` rebuilds the
image from the generated files and compares it byte by byte with the exe (it is also run after writing).

Usage: python dados_exe.py [--exe PATH] [--conferir]
"""
import glob
import hashlib
import os
import re
import struct
import sys

import pefile

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PRINCIPAL = R if os.path.isdir(os.path.join(R, 'jogo')) else os.path.normpath(os.path.join(R, '..', '..', '..'))
EXE = os.path.join(PRINCIPAL, 'jogo', 'cm0102.exe')
SAIDA = os.path.join(R, 'exe', 'src', 'data')
MD5 = 'ed0cb3bc9bcc8ac3964dad52f6007cb8'
BASE = 0x400000
ZEROS = 16  # a zero run this long ends an item (the memory is zeroed)
POR_LINHA = 96
NOME = re.compile(r'const ([A-Z][A-Z0-9_]*): usize = (0x[0-9a-f]{6,7});')
TUPLA = re.compile(r'\((0x[0-9a-f]+), b"((?:[^"\\]|\\.)*)"\)')


def nomes():
    """address -> name, from every `const NAME: usize = 0x...` of rust/src (the first name wins)."""
    n = {}
    for p in sorted(glob.glob(os.path.join(R, 'rust', 'src', '**', '*.rs'), recursive=True)):
        for nome, a in NOME.findall(open(p, encoding='utf-8').read()):
            n.setdefault(int(a, 16), nome)
    return n


def partes(pe):
    """[(file name, what, start VA, bytes)]: the initialized part of each data section (the PE header is not mapped: the
    standalone exe's own header is at 0x400000; mod.rs gets the two directories it needs as constants)."""
    img = pe.get_memory_mapped_image()
    r = []
    for s in pe.sections:
        n = s.Name.rstrip(b'\0').decode()
        if n == '.text':
            continue
        va = BASE + s.VirtualAddress
        r.append((n[1:], f'the {n} section (initialized part; the rest of the {s.Misc_VirtualSize:#x} bytes is zero)', va,
                  img[s.VirtualAddress:s.VirtualAddress + min(s.SizeOfRawData, s.Misc_VirtualSize)]))
    return r


def thunks(pe):
    """The contiguous block of `jmp [import slot]` at 0x944c10 (the import thunks): [(address, slot)]."""
    img = pe.get_memory_mapped_image()
    r, a = [], 0x944c10
    while img[a - BASE:a - BASE + 2] == b'\xff\x25':
        slot = struct.unpack_from('<I', img, a - BASE + 2)[0]
        if not 0x967000 <= slot < 0x967300:
            break
        r.append((a, slot))
        a += 6
    return r


LEITURA_TEXT = [
    re.compile(r'\bread_(?:u8|u16|u32|i8|i16|i32|usize)\(\s*([^()]*?)\s*\)'),
    re.compile(r'\b((?:\w+::)?(?:0x[0-9a-f]{6}|[A-Z][A-Z0-9_]+)(?:usize)?(?:\s*\+\s*(?:0x[0-9a-f]+|\d+))?)\s+as\s+\*const\s+(?:u8|u16|u32|i8|i16|i32|usize|\[u8; \d+\])\b'),
]


# `.text` tables the engine reads with a variable index (the scan only sees a literal address with a literal offset):
# (address, bytes). A jump table's case bytes and targets, a switch's case table.
TABELAS_TEXT = [
    (0x6cb678, 0x45),  # match_eng.rs special_code: is_undisputed_action_code's targets (2) and case bytes (0x3d)
    (0x7356f4, 0x80),  # media.rs media_format_response_option_label: the switch's case bytes
    (0x72bd2c, 0x24),  # media.rs: the news story kinds that get a random slot 7
    (0x782b04, 0x38),  # news.rs: the Swedish genitive's letters (C, S, X, Z)
]


def leituras_text(nome):
    """The `.text` addresses the engine reads as data (immediates of the original's instructions: screen sizes,
    colours, call displacements): {address: first reader}. A literal address or a named constant, optionally + offset,
    in `read_*()` or `X as *const T` (rust/src/motor, comparers out). In the standalone exe `.text` is `int3`, so these
    bytes are written as data."""
    r = {}
    for p in sorted(glob.glob(os.path.join(R, 'rust', 'src', 'motor', '**', '*.rs'), recursive=True)):
        if os.sep + 'compare' + os.sep in p:
            continue
        t = open(p, encoding='utf-8').read()
        for pat in LEITURA_TEXT:
            for m in pat.finditer(t):
                e = re.fullmatch(r'(?:\w+::)?([A-Za-z_]\w*|0x[0-9a-f]+)(?:usize)?\s*(?:\+\s*(0x[0-9a-f]+|\d+))?', m.group(1).strip())
                if not e:
                    continue
                v = int(e.group(1), 16) if e.group(1).startswith('0x') else {n: a for a, n in nome.items()}.get(e.group(1))
                if v is None:
                    continue
                v += int(e.group(2), 0) if e.group(2) else 0
                if 0x401000 <= v < 0x967000:
                    r.setdefault(v, '%s:%d' % (os.path.relpath(p, R).replace(os.sep, '/'), t.count('\n', 0, m.start()) + 1))
    for a, n in TABELAS_TEXT:
        for k in range(0, n, 4):
            r.setdefault(a + k, 'table %#x' % a)
    return r


def literal(b):
    out = []
    for x in b:
        c = chr(x)
        if c in '"\\':
            out.append('\\' + c)
        elif 0x20 <= x < 0x7f:
            out.append(c)
        else:
            out.append('\\x%02x' % x)
    return ''.join(out)


def decodificar(t):
    out, i = bytearray(), 0
    while i < len(t):
        if t[i] == '\\':
            if t[i + 1] == 'x':
                out.append(int(t[i + 2:i + 4], 16))
                i += 4
            else:
                out.append(ord(t[i + 1]))
                i += 2
        else:
            out.append(ord(t[i]))
            i += 1
    return bytes(out)


def itens(va, dados, nome):
    """[(va, bytes, name)]: the non-zero runs, cut at each named address."""
    cortes = sorted(a for a in nome if va <= a < va + len(dados))
    r, i, n = [], 0, len(dados)
    while i < n:
        if dados[i] == 0:
            j = i
            while j < n and dados[j] == 0:
                j += 1
            if j - i >= ZEROS or j == n:
                i = j
                continue
        # the item runs until a long zero run or the next named address
        fim = i + 1
        while fim < n and (va + fim) not in nome:
            if dados[fim] == 0 and dados[fim:fim + ZEROS] == bytes(min(ZEROS, n - fim)):
                break
            fim += 1
        r.append((va + i, dados[i:fim], nome.get(va + i, '')))
        i = fim
    return r


def escrever(pe, nome):
    os.makedirs(SAIDA, exist_ok=True)
    for arq, o_que, va, dados in partes(pe):
        L = [f'// {o_que[0].upper()}{o_que[1:]} of cm0102.exe 3.9.68 (MD5 {MD5}), as (virtual address, bytes).',
             '// Generated by engenharia-reversa/dados_exe.py and checked byte by byte against the exe (`--conferir`); do not edit.',
             '// The name beside an item is the one rust/src gives its address.', '',
             f'pub static ITEMS: &[(usize, &[u8])] = &[']
        for a, b, n in itens(va, dados, nome):
            pedacos = [b[k:k + POR_LINHA] for k in range(0, len(b), POR_LINHA)]
            for k, p in enumerate(pedacos):
                L.append(f'    ({a + k * POR_LINHA:#x}, b"{literal(p)}"),' + (f' // {n}' if n and k == 0 else ''))
        L.append('];')
        open(os.path.join(SAIDA, arq + '.rs'), 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
    L = ['// The data of cm0102.exe the standalone exe maps at the original addresses (engenharia-reversa/dados_exe.py).', '']  # noqa
    for arq, o_que, va, dados in partes(pe):
        L.append(f'pub mod {arq};')
    L += ['', '/// Every item of every part, in address order of the parts.',
          'pub fn parts() -> [&\'static [(usize, &\'static [u8])]; %d] {' % len(partes(pe)),
          '    [' + ', '.join(f'{arq}::ITEMS' for arq, *_ in partes(pe)) + ']', '}', '',
          f'/// End of the original image (the last section, rounded to the page).',
          f'pub const IMAGE_END: usize = {BASE + pe.OPTIONAL_HEADER.SizeOfImage:#x};',
          f'/// The original\'s import directory (in its .rdata); the PE header itself is not mapped (the exe\'s own is there).',
          f'pub const IMPORT_DIRECTORY: usize = {BASE + pe.OPTIONAL_HEADER.DATA_DIRECTORY[1].VirtualAddress:#x};',
          '/// The `.text` bytes the engine reads as data (4 from each address, the original\'s), with the first reader.',
          'pub static TEXT_READS: &[(usize, [u8; 4])] = &[',
          *['    (%#x, [%s]), // %s' % (a, ', '.join('0x%02x' % x for x in pe.get_memory_mapped_image()[a - BASE:a - BASE + 4]), q)
            for a, q in sorted(leituras_text(nome).items())],
          '];',
          '/// The import thunks (`jmp [slot]`, 6 bytes each) the linker put before the C runtime: (address, import slot).',
          'pub const IMPORT_THUNKS: &[(usize, usize)] = &[' + ', '.join('(%#x, %#x)' % t for t in thunks(pe)) + '];',
          *texto_1080(pe, nome),
          f'/// The original\'s resource directory (its .rsrc).',
          f'pub const RESOURCE_DIRECTORY: usize = {BASE + pe.OPTIONAL_HEADER.DATA_DIRECTORY[2].VirtualAddress:#x};']
    open(os.path.join(SAIDA, 'mod.rs'), 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')


# the 1920x1080 exe (resolucao.py over the portable copy): the bytes it reads differently, for the exe's 1080 mode
EXE_1080 = os.path.join(os.path.dirname(EXE), 'cm0102-1080.exe')
# code bytes the engine reads through a pointer the 1080 exe loads (not a literal read the scan sees): the Select Team
# list's column weights (`mov eax, 0x601ef7` at 0x82259e)
# and the squad tab's positions view (club_screen_squad_tab_header): 12 column weights at `mov edx, 0x601eeb` (0x459a22).
# The only two immediates of the 1080 exe that point at data inside its code (scanned: 0x459a23, 0x82259f).
LEITURAS_1080_EXTRA = [(0x601ef7, 12), (0x601eeb, 12)]


def texto_1080(pe, nome):
    """TEXT_READS_1080 (the same addresses with the 1080 exe's bytes, plus LEITURAS_1080_EXTRA) and DATA_1080 (the
    .data bytes the 1080 exe changes), as Rust lines for mod.rs; empty tables without cm0102-1080.exe."""
    if not os.path.exists(EXE_1080):
        print(f'{EXE_1080} not found: the 1080 tables are empty')
        return ['pub static TEXT_READS_1080: &[(usize, &[u8])] = &[];', 'pub static DATA_1080: &[(usize, &[u8])] = &[];']
    b = open(EXE_1080, 'rb').read()
    md5 = hashlib.md5(b).hexdigest()
    lidos = [(a, 4) for a in sorted(leituras_text(nome))] + LEITURAS_1080_EXTRA
    L = [f'/// The 1080 mode (cm0102-1080.exe, MD5 {md5}): the `.text` bytes the engine reads, from that exe.',
         'pub static TEXT_READS_1080: &[(usize, &[u8])] = &[']
    L += ['    (%#x, b"%s"),' % (a, literal(b[a - BASE:a - BASE + n])) for a, n in lidos]
    L += ['];', '/// The 1080 mode: the `.data` bytes cm0102-1080.exe has differently from cm0102.exe.',
          'pub static DATA_1080: &[(usize, &[u8])] = &[']
    orig = pe.__data__
    for s in pe.sections:
        if s.Name.rstrip(b'\0') != b'.data':
            continue
        o0, n = s.PointerToRawData, s.SizeOfRawData
        i = o0
        while i < o0 + n:
            if orig[i] != b[i]:
                j = i
                while j < o0 + n and orig[j] != b[j]:
                    j += 1
                va = BASE + s.VirtualAddress + (i - o0)
                L.append('    (%#x, b"%s"),' % (va, literal(b[i:j])))
                i = j
            else:
                i += 1
    L.append('];')
    return L


def conferir(pe):
    erros = 0
    for arq, o_que, va, dados in partes(pe):
        img = bytearray(len(dados))
        texto = open(os.path.join(SAIDA, arq + '.rs'), encoding='utf-8').read()
        n = 0
        for a, t in TUPLA.findall(texto):
            b = decodificar(t)
            o = int(a, 16) - va
            img[o:o + len(b)] = b
            n += len(b)
        ok = bytes(img) == dados
        erros += not ok
        print(f'{arq}: {len(dados)} bytes, {n} written as Rust, {"equal" if ok else "DIFFERENT"} to the exe')
    return erros


def main():
    exe = sys.argv[sys.argv.index('--exe') + 1] if '--exe' in sys.argv else EXE
    if hashlib.md5(open(exe, 'rb').read()).hexdigest() != MD5:
        sys.exit(f'{exe}: not cm0102.exe 3.9.68 (MD5 {MD5})')
    pe = pefile.PE(exe)
    if '--conferir' not in sys.argv:
        escrever(pe, nomes())
    sys.exit(1 if conferir(pe) else 0)


if __name__ == '__main__':
    main()
