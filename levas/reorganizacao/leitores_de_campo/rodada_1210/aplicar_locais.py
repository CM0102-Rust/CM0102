"""Applies locais.json (the Portuguese locals, per function) to a source tree: in each named function, the name becomes
the suggested one, only in code (not comments or string literals). Skips when the suggestion already occurs as a word
in that function. Usage: python aplicar_locais.py RUST_DIR"""
import json, os, re, sys
H = os.path.dirname(os.path.abspath(__file__))
RUST = sys.argv[1]
d = json.load(open(os.path.join(H, 'locais.json'), encoding='utf-8'))
ent = d['collisions'] + d['false_positive_collisions'] + d['not_seen_by_tool']
TOK = re.compile(r'//[^\n]*|"(?:\\.|[^"\\])*"|\b[A-Za-z_]\w*\b|.', re.S)


def corpo(t, fn):
    m = re.search(r'^[ \t]*(?:pub(?:\([^)]*\))? )?(?:const )?(?:unsafe )?(?:extern "\w+" )?fn %s\b' % re.escape(fn), t, re.M)
    if not m:
        return None
    i = t.index('{', m.end()); n = 0
    for k in range(i, len(t)):
        n += {'{': 1, '}': -1}.get(t[k], 0)
        if n == 0:
            return m.start(), k + 1
    return None


feitos = pulados = 0
por_arq = {}
for e in ent:
    por_arq.setdefault(e['file'].replace('rust/', '', 1), []).append(e)
for f, es in por_arq.items():
    p = os.path.join(RUST, f); t = open(p, encoding='utf-8', newline='').read()
    vistos = set()
    for e in es:
        k = (e['function'], e['name'])
        if k in vistos or not e.get('suggested'):
            continue
        vistos.add(k)
        r = corpo(t, e['function'])
        if not r:
            pulados += 1; continue
        a, b = r; s = t[a:b]
        if re.search(r'\b%s\b' % re.escape(e['suggested']), s):
            pulados += 1; continue
        novo = ''.join(e['suggested'] if x == e['name'] else x for x in TOK.findall(s))
        if novo != s:
            t = t[:a] + novo + t[b:]; feitos += 1
    open(p, 'w', encoding='utf-8', newline='').write(t)
print('trocados', feitos, 'pulados', pulados)
