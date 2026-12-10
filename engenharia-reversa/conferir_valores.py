"""Exact check that a renaming diff kept every offset value: per diff hunk, the multiset of `+ <offset>` values
(names resolved to their numbers, `A + B` folded) must be the same before and after.
Usage: python conferir_valores.py OLD_REV [NEW_REV]   (NEW_REV omitted = working tree)"""
import re, subprocess, collections, sys, os, glob
old = sys.argv[1]; new = sys.argv[2] if len(sys.argv) > 2 else None
def fontes(rev):
    if rev is None:
        return {p.replace('\\', '/'): open(p, encoding='utf-8').read() for p in glob.glob('rust/src/**/*.rs', recursive=True)}
    ps = subprocess.run(['git', 'ls-tree', '-r', '--name-only', rev, 'rust/src'], capture_output=True, text=True).stdout.split()
    return {p: subprocess.run(['git', 'show', rev + ':' + p], capture_output=True, text=True, encoding='utf-8').stdout for p in ps if p.endswith('.rs')}
def valores(src):
    vals = collections.defaultdict(dict)
    for m in re.finditer(r'\bmod (\w+) \{(.*?)\n\s*\}', '\n'.join(src.values()), re.S):
        for c in re.finditer(r'const (\w+): (?:usize|u32|i32|isize|u16|u8) = (0x[0-9a-fA-F_]+|\d+)\s*;', m.group(2)):
            vals[m.group(1)].setdefault(c.group(1), int(c.group(2).replace('_', ''), 0))
    return vals
vo, vn = valores(fontes(old)), valores(fontes(new))
def seq(l, vals):
    l = l.split('//')[0]
    # `(A::X as isize)`: the cast the type fixes add (a doubled field hid behind it, 10/12/2026)
    l = re.sub(r'\((\w+)::([A-Z][A-Z0-9_]*) as \w+\)', lambda m: hex(vals[m.group(1)][m.group(2)]) if m.group(2) in vals.get(m.group(1), {}) else m.group(0), l)
    l = re.sub(r'\b(\w+)::([A-Z][A-Z0-9_]*)\b', lambda m: hex(vals[m.group(1)][m.group(2)]) if m.group(2) in vals.get(m.group(1), {}) else m.group(0), l)
    prev = None
    while prev != l:
        prev = l; l = re.sub(r'\b(0x[0-9a-f]+|\d+) \+ (0x[0-9a-f]+|\d+)\b(?! \*)', lambda m: hex(int(m.group(1), 0) + int(m.group(2), 0)), l, count=1)
    return [hex(int(x, 0)) for x in re.findall(r'\+ (0x[0-9a-f]+|\d+)\b(?! \*)', l)]
args = ['git', 'diff', '-U0', old] + ([new] if new else []) + ['--', 'rust/src']
diff = subprocess.run(args, capture_output=True, text=True, encoding='utf-8').stdout
ruins = 0; arq = None; rem = []; add = []
def fechar():
    global ruins
    a = collections.Counter(x for l in rem for x in seq(l, vo)); b = collections.Counter(x for l in add for x in seq(l, vn))
    if rem and add and a != b:
        # only offsets that changed value, not lines that came or went (an integrated batch adds whole routines)
        so, sn = a - b, b - a
        if so and sn:
            ruins += 1; print(arq, 'antes', dict(so), 'depois', dict(sn)); [print('   -', l.strip()[:150]) for l in rem[:3]]; [print('   +', l.strip()[:150]) for l in add[:3]]
for l in diff.split('\n'):
    if l.startswith('+++ ') or l.startswith('@@'):
        fechar(); rem = []; add = []
        if l.startswith('+++ '): arq = l[6:]
        continue
    if l.startswith('-') and not l.startswith('---'): rem.append(l[1:])
    elif l.startswith('+') and not l.startswith('+++'): add.append(l[1:])
fechar(); print('TOTAL', ruins)
