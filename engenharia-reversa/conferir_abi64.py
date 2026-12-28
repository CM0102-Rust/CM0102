r"""conferir_abi64.py [FILE.ll]: every call the engine makes to an address of the original against the Rust routine hooked
there, for the 64-bit build, where the 32-bit conventions become one.

In 32 bits a caller and a routine may disagree and still work: a thiscall routine that does not read `this` answers a
stdcall caller, and a double can be pushed as two dwords. In 64 bits each argument has its own register or slot, so both
must list the same arguments. Reads the i686 LLVM IR (the only place with the convention and the type of every call after
the constants are known):

    cd rust && cargo rustc --release --lib --crate-type rlib --target-dir ..\x64\ir -- --emit=llvm-ir -C codegen-units=1 -C debuginfo=0
"""
import bisect, collections, glob, os, re, sys
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(R, 'engenharia-reversa'))
import tabela_motor
ll = next((a for a in sys.argv[1:] if a.endswith('.ll')), None) or max(glob.glob(os.path.join(R, 'x64', 'ir', '**', '*.ll'), recursive=True), key=os.path.getmtime)
at = {a: r.split('::')[-1] for a, _, r, _, _ in tabela_motor.rotinas()}
for f in glob.glob(os.path.join(R, 'rust', 'src', '**', '*.rs'), recursive=True) + glob.glob(os.path.join(R, 'exe', 'src', '*.rs')):
    s = open(f, encoding='utf-8').read()
    for a, r in re.findall(r'\((?:lib\()?(0x[0-9a-f]{6})\)?, (?:crate::)?([\w:]+) as \*const \(\) as u32', s) + re.findall(r'hook\((0x[0-9a-f]{6}), ([\w:]+) as \*const \(\) as u32', s):
        at.setdefault(int(a, 16), r.split('::')[-1])
CONV = {'x86_thiscallcc': 'this', 'x86_stdcallcc': 'std', '': 'c'}
LIST = {0x66f4e0, 0x5ed070, 0x944c9f, 0x9464f0, 0x946fd8, 0x9533ca}  # the argument lists (variadic_x64.rs)


def split(s):
    out, d, cur = [], 0, ''
    for c in s:
        if c in '([{<': d += 1
        elif c in ')]}>': d -= 1
        if c == ',' and d == 0: out.append(cur.strip()); cur = ''
        else: cur += c
    if cur.strip(): out.append(cur.strip())
    return out


def kind(t):
    w = t.split(' ', 1)[0]
    if w in ('i1', 'i8', 'i16', 'i32', 'ptr'):
        return 'struct' if 'byval' in t else 'sret' if 'sret' in t else 'w'
    return {'i64': 'q', 'double': 'd', 'float': 'f', 'void': 'void'}.get(w, w)


def body(s, i):
    d = 0
    for k in range(i, len(s)):
        if s[k] == '(': d += 1
        elif s[k] == ')':
            d -= 1
            if d == 0: return s[i + 1:k], k
    return s[i + 1:], len(s)


HEAD = re.compile(r'\b(?:define|call)\b(.*)')
defs, calls, fn = {}, collections.defaultdict(list), ''
RET = re.compile(r'\b(void|i1|i8|i16|i32|i64|double|float|ptr|\{[^}]*\}|\[[^\]]*\])\s+(?:\([^()]*\)\s+)?$')
for line in open(ll, encoding='utf-8', errors='replace'):
    if line.startswith('define'):
        m = re.search(r'@"?([\w.$]+)"?\(', line)
        fn = m.group(1)
        conv = next((c for c in CONV if c and c in line[:m.start()]), '')
        r = RET.search(line[:m.start()])
        defs.setdefault(fn, (CONV[conv], [kind(a) for a in split(body(line, m.end() - 1)[0])], kind(r.group(1)) if r else '?'))
    elif ' call ' in line and 'inttoptr (i32 ' in line:
        m = re.search(r'inttoptr \(i32 (\d+) to ptr\)\(', line)
        if not m: continue
        conv = next((c for c in CONV if c and c in line[:m.start()]), '')
        head = line[:m.start()]
        r = re.search(r'\b(void|i1|i8|i16|i32|i64|double|float|ptr)\b(?=[^%@]*$)', head[head.index(' call ') + 5:])
        calls[int(m.group(1))].append((fn, CONV[conv], [kind(a) for a in split(body(line, m.end() - 1)[0])], kind(r.group(1)) if r else '?'))
ends = collections.defaultdict(list)
for f in defs:  # a mangled name ends in <length><name>
    for m in re.finditer(r'\d+', f):
        tail = len(f) - m.end()
        if any(m.group()[-k:] == str(tail) for k in (1, 2, 3)): ends[f[m.end():]].append(f); break
    else: ends[f.lstrip('_')].append(f)
bad = collections.defaultdict(list); unknown = collections.Counter(); n = 0
for a, cs in sorted(calls.items()):
    if a in LIST or not 0x401000 <= a < 0x967000: continue
    f = at.get(a)
    if not f: unknown[a] += len(cs); continue
    ds = {(d[0], tuple(d[1]), d[2]) for d in (defs[x] for x in ends.get(f, []))}
    if not ds: unknown[a] += len(cs); continue
    for who, conv, args, ret in cs:
        n += 1
        if not any(tuple(args) == d[1] and (ret in (d[2], 'void') or {ret, d[2]} <= {'w', 'void'}) for d in ds):
            bad[(a, f)].append((who, conv, args, ret, sorted(ds)))
# a routine without `this` that its callers give one (its ecx is not read), or the opposite: an adapter at its address
# (rust/src/abi_x64.rs). Arguments past the routine's last are harmless. What is left is a type to correct by hand.
adapt = {}
for key, cs in list(bad.items()):
    d = cs[0][4][0]; new = set()
    for _, conv, args, ret, ds in cs:
        w, r = list(d[1]), list(args)
        same = ret in (d[2], 'void') or {ret, d[2]} <= {'w', 'void'}
        if not same or len(ds) != 1: new.add('?')
        elif conv == 'this' and d[0] != 'this' and r[1:len(w) + 1] == w: new.add('drop')
        elif conv != 'this' and d[0] == 'this' and w[1:] == r: new.add('add')
        elif (conv == 'this') == (d[0] == 'this') and r[:len(w)] == w: new.add('ok')
        else: new.add('?')
    good = sum(1 for c in calls[key[0]]) - len(cs)
    if new == {'ok'}: del bad[key]
    elif len(new) == 1 and '?' not in new and not good: adapt[key[0]] = (new.pop(), len(d[1]), key[1]); del bad[key]
# the news writers: called through a table, always with their manager as `this`
for a in re.findall(r'\b(?:Global|Object)\(0x[0-9a-f]+, (0x[0-9a-f]{6})\)', open(os.path.join(R, 'rust', 'src', 'motor', 'news.rs'), encoding='utf-8').read()):
    a = int(a, 16); d = [defs[x] for x in ends.get(at.get(a), [])]
    if d and d[0][0] != 'this': adapt[a] = ('drop', len(d[0][1]), at[a])
if '--write' in sys.argv:
    rows = ''.join(f'    ({a:#x}, {str(k == "drop").lower()}, {c}), // {f}\n' for a, (k, c, f) in sorted(adapt.items()))
    p = os.path.join(R, 'rust', 'src', 'abi_x64.rs'); s = open(p, encoding='utf-8').read()
    i, j = s.index('&[\n') + 3, s.index('];'); open(p, 'w', encoding='utf-8', newline='\n').write(s[:i] + rows + s[j:])
print(len(adapt), 'adapters')
print(f'{n} calls to {len(calls)} addresses, {len(defs)} functions; {sum(map(len, bad.values()))} calls to {len(bad)} routines disagree; {len(unknown)} addresses without a Rust routine here')
for (a, f), cs in bad.items():
    print(f'{a:#x} {f}: routine {cs[0][4]}')
    for (args, ret, conv), k in collections.Counter((tuple(c[2]), c[3], c[1]) for c in cs).items():
        print(f'    {k} x {conv} {" ".join(args)} -> {ret}   e.g. {next(c[0] for c in cs if tuple(c[2]) == args and c[1] == conv)[-70:]}')
if '--unknown' in sys.argv: print([hex(u) for u in unknown])

# the calls with an argument list (`...`), through any pointer: a double or a 64-bit word must go as its two dwords (`low_word`, `high_word`)
wide, fn = [], ''
for l in open(ll, encoding='utf-8', errors='replace'):
    if l.startswith('define'): fn = l.split('(', 1)[0].rsplit('@', 1)[-1]
    elif ', ...)' in l and ' call ' in l and re.search(r'(?<![%.\w])(double|float|i64) ', l.split(', ...)', 1)[1]): wide.append(fn)
print(len(wide), 'calls with an argument list give it a value wider than 4 bytes')
for f, k in collections.Counter(wide).items(): print('   ', k, 'x', f)
