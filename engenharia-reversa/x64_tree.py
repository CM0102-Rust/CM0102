"""x64_tree.py: the source for the 64-bit build, in x64/ (not versioned): rust/, exe/ and cm0102-base/ with the calling
conventions of 32-bit Windows (thiscall, stdcall) written as the only one 64-bit Windows has. Only changed files are
written, so cargo recompiles only those."""
import pathlib, re, shutil
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / 'x64'
kept = set()
for part in ('rust', 'exe', 'cm0102-base'):
    for f in (ROOT / part).rglob('*'):
        rel = f.relative_to(ROOT)
        if not f.is_file() or 'target' in rel.parts or '.cargo' in rel.parts: continue
        b = f.read_bytes()
        if f.suffix == '.rs': b = re.sub(rb'extern "(thiscall|stdcall)"', b'extern "C"', b)
        o = OUT / rel; kept.add(o)
        if not o.exists() or o.read_bytes() != b:
            o.parent.mkdir(parents=True, exist_ok=True); o.write_bytes(b)
for f in OUT.rglob('*.rs'):
    if 'target' not in f.relative_to(OUT).parts and f not in kept: f.unlink()
for part in ('rust', 'exe'):
    c = OUT / part / '.cargo' / 'config.toml'; c.parent.mkdir(exist_ok=True)
    c.write_text('[build]\ntarget = "x86_64-pc-windows-msvc"\n[target.x86_64-pc-windows-msvc]\nrustflags = ["-C", "target-feature=+crt-static"]\n')
print('x64 tree:', len(kept), 'files')
