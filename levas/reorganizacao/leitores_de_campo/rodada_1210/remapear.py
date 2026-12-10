"""Remaps the verdicts' line numbers from the frozen copy (rodada_1210/X.rs) to the current rust/src/motor/X.rs.
Lines that changed or vanished are dropped (reported). Writes r_X.json next to v_X.json.
Usage: python remapear.py"""
import difflib, json, os
H = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(H, '..', '..', '..', '..', 'rust', 'src', 'motor')
CAMINHO = {'wc_europe_league': 'comp/worldcup/wc_europe_league', 'euro_champ_qual': 'comp/intercomp/euro_champ_qual', 'cup': 'comp/cup'}
for f in [f[2:-5] for f in sorted(os.listdir(H)) if f.startswith('v_') and f.endswith('.json')]:
    a = open(os.path.join(H, f + '.rs'), encoding='utf-8').read().split('\n')
    b = open(os.path.join(SRC, CAMINHO.get(f, f) + '.rs'), encoding='utf-8').read().split('\n')
    m = {}
    for i, j, n in difflib.SequenceMatcher(None, a, b, autojunk=False).get_matching_blocks():
        for k in range(n):
            m[i + k + 1] = j + k + 1
    v = json.load(open(os.path.join(H, 'v_%s.json' % f), encoding='utf-8'))
    out, perdidos = [], 0
    for e in v:
        if e['line'] in m:
            out.append(dict(e, line=m[e['line']]))
        else:
            perdidos += 1
    json.dump(out, open(os.path.join(H, 'r_%s.json' % f), 'w', encoding='utf-8'), indent=1)
    print(f, len(v), 'remapeados', len(out), 'perdidos', perdidos)
