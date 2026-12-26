"""x64_tree.py: the source for the 64-bit build, in x64/ (not versioned): rust/, exe/ and cm0102-base/ with the calling
conventions of 32-bit Windows (thiscall, stdcall) written as the only one 64-bit Windows has. Only changed files are
written, so cargo recompiles only those."""
import pathlib, re, shutil
DEFINITION = re.compile(r'extern "(?:C|system|thiscall|stdcall)" fn \w+(?:<[^>()]*>)?\(')
FN_TYPE = re.compile(r'(?:unsafe )?(?:extern "\w+" )?fn\(')


def split(s):
    out, d, k = [], 0, 0
    for i, c in enumerate(s):
        if c in '([{<': d += 1
        elif c in ')]}' or c == '>' and s[i - 1] != '-': d -= 1
        elif c == ',' and d == 0: out.append(s[k:i]); k = i + 1
    return out + [s[k:]]


def narrow_pointers(s):
    """A routine that takes a pointer is called with the 4-byte address in an 8-byte slot, and nobody promises the other
    4 bytes are zero: each such parameter is cut to its address on entry (on the line of the `{`: line numbers stay)."""
    out, at = [], 0
    for m in DEFINITION.finditer(s):
        d, i = 0, m.end() - 1
        while i < len(s):
            d += s[i] == '('; d -= s[i] == ')'
            if d == 0: break
            i += 1
        e = re.compile(r'\s*(?:->\s*[^{;=]+?)?\s*\{').match(s, i + 1)
        if not e or 'naked' in s[max(0, m.start() - 120):m.start()].rsplit('}', 1)[-1]: continue
        cut = ''
        for p in split(s[m.end():i]):
            n, _, ty = p.partition(':'); n, ty = n.strip(), ty.strip()
            if ty.startswith('*'): cut += f' let {n} = ({n.removeprefix("mut ")} as usize as u32 as usize) as {ty};'
            elif FN_TYPE.match(ty): cut += f' let {n}: {ty} = core::mem::transmute({n.removeprefix("mut ")} as usize as u32 as usize);'
        out.append(s[at:e.end()] + cut); at = e.end()
    return ''.join(out) + s[at:]


ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / 'x64'
kept = set()
for part in ('rust', 'exe', 'cm0102-base'):
    for f in (ROOT / part).rglob('*'):
        rel = f.relative_to(ROOT)
        if not f.is_file() or 'target' in rel.parts or '.cargo' in rel.parts: continue
        b = f.read_bytes()
        if f.suffix == '.rs': b = re.sub(rb'extern "(thiscall|stdcall)"', b'extern "C"', b)
        if f.suffix == '.rs' and part != 'exe': b = narrow_pointers(b.decode('utf-8')).encode('utf-8')
        # the inline assembly names an address register by its 32-bit name
        if b'asm!' in b: b = re.sub(rb'\[e(di|ax|cx)\b', rb'[r\1', b).replace(b'"call eax"', b'"call rax"')
        if f.name == 'Cargo.toml': b = b.replace(b'"cdylib", ', b'')  # no DLL in 64 bits: the original exe that loads it has 32
        o = OUT / rel; kept.add(o)
        if not o.exists() or o.read_bytes() != b:
            o.parent.mkdir(parents=True, exist_ok=True); o.write_bytes(b)
for f in OUT.rglob('*.rs'):
    if 'target' not in f.relative_to(OUT).parts and f not in kept: f.unlink()
for part in ('rust', 'exe'):
    c = OUT / part / '.cargo' / 'config.toml'; c.parent.mkdir(exist_ok=True)
    c.write_text('[build]\ntarget = "x86_64-pc-windows-msvc"\n[target.x86_64-pc-windows-msvc]\nrustflags = ["-C", "target-feature=+crt-static"]\n')
print('x64 tree:', len(kept), 'files')
