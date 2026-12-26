"""to_u32_addresses.py: the game's addresses become `u32` in the source (4 bytes in a 32-bit and in a 64-bit build).

The engine kept every address of the game in a `usize`; in a 64-bit build that word has 8 bytes and the records, the
buffers and the wrapping sums change. This pass writes `u32`/`i32` instead of `usize`/`isize` in the engine's files; what
belongs to Rust itself (indices, lengths) gets its `as usize` from fix_u32_addresses.py, by the compiler's errors.
A second run changes the `usize` the fixer wrote: run it once per file (files given as arguments, or all).
"""
import re, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent / 'rust' / 'src'
NATIVE = {'allocator.rs', 'perf.rs', 'parallel.rs', 'competition_log.rs', 'detours.rs', 'standalone.rs', 'iat_hooks.rs', 'spy.rs',
          'stack_probe.rs', 'resolution.rs', 'lib.rs', 'simulation.rs', 'signatures.rs', 'registro.rs', 'extension.rs'}
TRANSMUTE = re.compile(r'\btransmute(::<[^;(){}]*?(?:\([^()]*\)[^;(){}]*?)*>)?\(')


def close(s, i):
    """The index of the `)` of the `(` at i."""
    d = 0
    while i < len(s):
        c = s[i]
        if c in '([{': d += 1
        elif c in ')]}':
            d -= 1
            if d == 0: return i
        elif c == '"':
            i += 1
            while s[i] != '"': i += 2 if s[i] == '\\' else 1
        i += 1
    raise ValueError


def words(s):
    out = []
    for line in s.split('\n'):
        k = line.find('//')
        code, tail = (line, '') if k < 0 or '"' in line[:k] else (line[:k], line[k:])
        code = re.sub(r'\b(0x[0-9a-fA-F_]+?|0b[01_]+?|\d[\d_]*?)_?usize\b', r'\1u32', code)
        code = re.sub(r'\b(0x[0-9a-fA-F_]+?|0b[01_]+?|\d[\d_]*?)_?isize\b', r'\1i32', code)
        code = re.sub(r'const (\w+): usize(?=[,>])', r'const \1: @NATIVE@', code)  # const generics are array lengths
        code = re.sub(r'\busize\b', 'u32', code)
        code = re.sub(r'\bisize\b', 'i32', code)
        code = re.sub(r'\bAtomicUsize\b', 'AtomicU32', code)
        code = re.sub(r'\bAtomicIsize\b', 'AtomicI32', code)
        code = code.replace('@NATIVE@', 'usize')
        if re.match(r'\s*(pub(\(crate\))? )?use ', code) and code.count('AtomicU32') > 1:
            a, b = code.split('AtomicU32', 1)
            code = a + 'AtomicU32' + b.replace(', AtomicU32', '')
        out.append(code + tail)
    return '\n'.join(out)


def transmutes(s):
    i, out = 0, []
    while m := TRANSMUTE.search(s, i):
        try: e = close(s, m.end() - 1)
        except (ValueError, IndexError): break
        g = re.sub(r'^::<\s*u32\s*,', '::<usize,', m.group(1) or '')
        inner = transmutes(s[m.end():e])
        # an address (or a function) turned into a function: through the pointer-sized word
        out.append(s[i:m.start()] + 'transmute' + g + '(' + (f'({inner}) as usize' if re.search(r'[^\w.:()]', inner) else f'{inner} as usize') + ')')
        i = e + 1
    return ''.join(out) + s[i:]


files = [pathlib.Path(a) for a in sys.argv[1:]] or [f for f in ROOT.rglob('*.rs') if f.name not in NATIVE]
for f in files:
    t = f.read_bytes().decode('utf-8')
    n = transmutes(words(t))
    if n != t: f.write_bytes(n.encode('utf-8'))
print(len(files), 'files')
