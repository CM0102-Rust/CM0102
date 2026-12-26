r"""unsign_addresses.py: the addresses held in an `i32` that the 64-bit build turns into a pointer with the sign (wrong
from 2 GB on). Reads the unoptimized 64-bit LLVM IR and writes `as u32 as *const T` at each place.

    cd x64\rust && CARGO_PROFILE_RELEASE_OPT_LEVEL=0 cargo rustc --release --lib --crate-type rlib --target-dir ..\ir0 -- --emit=llvm-ir -C codegen-units=1 -C debuginfo=1
"""
import collections, glob, os, re, sys
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ll = max(glob.glob(os.path.join(R, 'x64', 'ir0', '**', '*.ll'), recursive=True), key=os.path.getmtime)
hits, meta, signed = set(), {}, set()
for l in open(ll, encoding='utf-8', errors='replace'):
    if l.startswith('define'): signed = set(); continue
    if l.startswith('!'):
        if 'DILocation(' in l or 'DISubprogram(' in l or 'DILexicalBlock(' in l or 'DIFile(' in l: meta[l[1:l.index(' ')]] = l
        continue
    m = re.match(r'\s+(%\S+) = sext i32 \S+ to i64', l)
    if m: signed.add(m.group(1)); continue
    m = re.match(r'\s+(%\S+) = (?:add|sub|mul)\b.*?i64 (.*?)(?:, !dbg.*)?$', l)
    if m and any(x.strip(' ,') in signed for x in m.group(2).split(',')): signed.add(m.group(1)); continue
    m = re.search(r'inttoptr i64 (%\S+) to ptr.*!dbg !(\d+)', l)
    if m and m.group(1) in signed: hits.add(m.group(2))
def file(n):
    while n:
        l = meta[n]; f = re.search(r'file: !(\d+)', l)
        if f: return re.search(r'filename: "([^"]+)"', meta[f.group(1)]).group(1)
        n = re.search(r'scope: !(\d+)', l).group(1)
places = collections.defaultdict(set)
for h in hits:
    p = file(h).replace('\\\\', '/').replace('\\', '/').replace('//', '/')
    places[p[p.index('src/'):]].add(int(re.search(r'line: (\d+)', meta[h]).group(1)))
n = 0; left = []
for p, lines in sorted(places.items()):
    q = os.path.join(R, 'rust', p); t = open(q, encoding='utf-8', newline='').read().split('\n')
    for k in sorted(lines):
        for j in range(k - 1, min(k + 3, len(t))):  # the cast may be on a later line of the expression
            new = re.sub(r'(?<!u32) as (\*(?:const|mut) )', r' as u32 as \1', t[j])
            if new != t[j]: t[j] = new; n += 1; break
        else: left.append((p, k, t[k - 1].strip()[:150]))
    if '--write' in sys.argv: open(q, 'w', encoding='utf-8', newline='').write('\n'.join(t))
print(len(hits), 'places,', n, 'lines changed;', len(left), 'left')
for x in left: print(' ', *x)
