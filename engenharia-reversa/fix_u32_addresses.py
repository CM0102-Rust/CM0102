"""fix_u32_addresses.py [--x64] [--exe] [--tests] [ROUNDS]: after to_u32_addresses.py, writes the conversions between the game's addresses
(`u32`) and Rust's own indices and lengths (`usize`), at the places where the compiler says the types differ. Rounds of
`cargo check` until a round fixes nothing; what is left is printed for a person. `--x64` checks the 64-bit tree (x64/)
and writes the fixes in the source it was made from (the calling conventions are the only difference: line and text)."""
import collections, json, os, re, subprocess, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
X64 = '--x64' in sys.argv; EXE = '--exe' in sys.argv
rounds = next((int(a) for a in sys.argv[1:] if a.isdigit()), 12)
CRATE = (ROOT / 'x64' if X64 else ROOT) / ('exe' if EXE else 'rust')
PAIR = re.compile(r'expected `(&?(?:mut )?\w+)`, found `(&?(?:mut )?\w+)`')
INTS = {'usize', 'u32', 'i32', 'isize'}
BINARY = re.compile(r'\s(?:[-+*/%&|^]|<<|>>|&&|\|\||[=!<>]=|<|>)\s|\.\.|^(?:if|match|unsafe|loop)\b|^\{|^\|')


def top(s):
    """`s` without what is inside its brackets and strings."""
    out, d, i = [], 0, 0
    while i < len(s):
        c = s[i]
        if c == '"':
            i += 1
            while i < len(s) and s[i] != '"': i += 2 if s[i] == '\\' else 1
        elif c in '([{':
            if d == 0: out.append(c)
            d += 1
        elif c in ')]}': d -= 1
        elif d == 0: out.append(c)
        i += 1
    return ''.join(out)


def cast(expr, to, before, after):
    m = re.fullmatch(r'(0x[0-9a-fA-F_]+?|\d[\d_]*?)(?:u32|usize|i32)?', expr)
    if m: return m.group(1) + to
    e = f'({expr})' if BINARY.search(top(expr)) else expr
    e = f'{e} as {to}'
    free = before[-1:] in '([,{;' + '' or before.endswith(('=', '=>', 'return')) and not before.endswith(('==', '<=', '>=', '!=', '+=', '-='))
    return e if free and after[:1] in ')],;}' and after[:1] else f'({e})'


def index(expr, before, after):
    parts, d, k = None, 0, 0
    while k < len(expr) - 1:
        c = expr[k]
        if c in '([{': d += 1
        elif c in ')]}': d -= 1
        elif d == 0 and expr[k:k + 2] == '..':
            parts = (expr[:k], '..=' if expr[k:k + 3] == '..=' else '..', expr[k + (3 if expr[k:k + 3] == '..=' else 2):]); break
        k += 1
    if parts is None: return cast(expr, 'usize', before, after)
    side = lambda x: x if not x.strip() else (f'({x.strip()}) as usize' if BINARY.search(top(x.strip())) else (cast(x.strip(), 'usize', '(', ')')))
    return side(parts[0]) + parts[1] + side(parts[2])


def check():
    r = subprocess.run(['cargo', 'check', *(['--tests'] if '--tests' in sys.argv else ['--release']), '--message-format=json'], cwd=CRATE, capture_output=True)
    out = []
    for l in r.stdout.splitlines():
        try: m = json.loads(l)
        except ValueError: continue
        if m.get('reason') == 'compiler-message' and m['message']['level'] == 'error': out.append(dict(m['message'], target=m['target']['name']))
    if not out and r.returncode: print(r.stderr.decode('utf-8', 'replace')[-1500:])
    return out


for n in range(rounds):
    if X64: subprocess.run([sys.executable, str(ROOT / 'engenharia-reversa' / 'x64_tree.py')], check=True, capture_output=True)
    errors = check(); edits = collections.defaultdict(dict); left = []
    for m in errors:
        code = (m['code'] or {}).get('code'); done = False
        for s in m['spans']:
            if not s['is_primary'] and code != 'E0308' or s['expansion'] and not s['expansion']['macro_decl_name'].startswith('desugaring'): continue
            kind = None
            if code == 'E0308' and (p := PAIR.search(s['label'] or '')):
                a, b = p.groups()
                if a in INTS and b in INTS: kind = a
            elif code == 'E0277' and s['is_primary'] and 'cannot be indexed by' in m['message'] and '32' in m['message'].rsplit('by', 1)[1]: kind = 'index'
            if kind:
                f = (CRATE / s['file_name']).resolve()
                if not f.exists() or 'cm0102_base' in m.get('target', ''): f = (CRATE.parent / 'cm0102-base' / s['file_name']).resolve()
                if X64: f = ROOT / f.relative_to(ROOT / 'x64')
                key = (s['line_start'], s['column_start'], s['line_end'], s['column_end'])
                edits[f][key] = kind; done = True
        if not done: left.append(m)
    total = 0
    for f, es in edits.items():
        t = f.read_bytes().decode('utf-8'); ls = t.split('\n'); at = [0]
        for l in ls: at.append(at[-1] + len(l) + 1)
        orig = ls if not X64 else (ROOT / 'x64' / f.relative_to(ROOT)).read_bytes().decode('utf-8').split('\n')
        last = len(t) + 1
        col = lambda l, c: at[l - 1] + c - 1 + (len(ls[l - 1]) - len(orig[l - 1]) if ls[l - 1] != orig[l - 1] else 0)
        for (l0, c0, l1, c1), kind in sorted(es.items(), key=lambda e: (-e[0][2], -e[0][3], e[0][0], e[0][1])):
            a, b = col(l0, c0), col(l1, c1)
            if b > last: continue
            before, after = t[max(0, a - 12):a].rstrip(), t[b:b + 4].lstrip()
            new = index(t[a:b], before, after) if kind == 'index' else cast(t[a:b], kind, before, after)
            t = t[:a] + new + t[b:]; last = a; total += 1
        f.write_bytes(t.encode('utf-8'))
    print(f'round {n + 1}: {len(errors)} errors, {total} fixed, {len(left)} not understood', flush=True)
    if not total: break
c = collections.Counter(); 
with open(os.environ.get('TEMP', '.') + r'\x64_left.txt', 'w', encoding='utf-8') as o:
    for m in left:
        c[((m['code'] or {}).get('code'), m['message'][:90])] += 1; o.write(m['rendered'] + '\n')
for k, v in c.most_common(30): print(v, k)
