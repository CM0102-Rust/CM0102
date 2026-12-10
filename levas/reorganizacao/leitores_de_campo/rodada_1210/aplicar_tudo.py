"""Applies every field-reader verdict of rodada_1210 (the three small rounds and the full round) to rust/src:
reconciliation (conflicts, module merges), line remap from the frozen copies to the current files, then
nomear_por_linha.py per file. Usage: python aplicar_tudo.py [--gravar]"""
import difflib, glob, json, os, subprocess, sys
H = os.path.dirname(os.path.abspath(__file__))
R = os.path.abspath(os.path.join(H, '..', '..', '..', '..'))
MOTOR = os.path.join(R, 'rust', 'src', 'motor')
OUT = os.path.join(H, 'aplicar'); os.makedirs(OUT, exist_ok=True)
rec = json.load(open(os.path.join(H, 'completa', 'reconciliacao.json'), encoding='utf-8'))
num = lambda x: int(str(x), 16) if str(x).lower().startswith('0x') else int(x)
escolha = {}
for c in rec['conflicts']:
    for r in c['rejected']:
        escolha[(c['module'], num(c['offset']), r)] = c['chosen']
funde = {m['drop']: m['keep'] for m in rec['module_merges']}
CAMINHO = {'wc_europe_league': 'comp/worldcup/wc_europe_league', 'euro_champ_qual': 'comp/intercomp/euro_champ_qual', 'cup': 'comp/cup'}


def origem(vf):
    """(frozen copy, current file relative to rust/src) of a verdict file."""
    d, b = os.path.split(vf); k = b[2:-5]
    if d.endswith('rodada_1210b'):
        return os.path.join(d, k + '.rs'), 'motor.rs' if k == 'motor' else k.replace('__', '/') + '.rs'
    if k.startswith('motor_') and d.endswith('completa'):
        return os.path.join(d, 'motor.rs'), 'motor.rs'
    rel = k.replace('__', '/') if d.endswith('completa') else CAMINHO.get(k, k)
    return os.path.join(d, k + '.rs'), 'motor/' + rel + '.rs'


mapas, por_arq, perdidos = {}, {}, 0
for vf in sorted(glob.glob(os.path.join(H, 'v_*.json')) + glob.glob(os.path.join(H, 'completa', 'v_*.json')) + glob.glob(os.path.join(H, '..', 'rodada_1210b', 'v_*.json'))):
    fr, cur = origem(vf)
    if (fr, cur) not in mapas:
        a = open(fr, encoding='utf-8').read().split('\n')
        b = open(os.path.join(R, 'rust', 'src', cur), encoding='utf-8').read().split('\n')
        m = {}
        for i, j, n in difflib.SequenceMatcher(None, a, b, autojunk=False).get_matching_blocks():
            for k in range(n):
                m[i + k + 1] = j + k + 1
        mapas[(fr, cur)] = m
    m = mapas[(fr, cur)]
    for e in json.load(open(vf, encoding='utf-8')):
        e = dict(e)
        if e.get('module') in funde:
            e['module'] = funde[e['module']]
        if e.get('field') and e['field'].split('::')[0] in funde:
            e['field'] = funde[e['field'].split('::')[0]] + '::' + e['field'].split('::', 1)[1]
        if e.get('name') and e.get('module'):
            off = num(e.get('field_offset') or e.get('offset') or 0) if (e.get('field_offset') or e.get('offset')) else None
            base = e['name'].split(' + ')[0]
            if off is not None and (e['module'], off, base) in escolha:
                novo = escolha[(e['module'], off, base)]
                if novo:
                    e['name'] = e['name'].replace(base, novo, 1)
                else:
                    e['verdict'] = 'unknown'  # the reconciliation chose no name
        if e.get('line') not in m:
            perdidos += 1; continue
        e['line'] = m[e['line']]
        por_arq.setdefault(cur, []).append(e)
print('perdidos no remapeamento:', perdidos)
for cur, es in sorted(por_arq.items()):
    j = os.path.join(OUT, cur.replace('/', '__') + '.json')
    json.dump(es, open(j, 'w', encoding='utf-8'), indent=0)
    args = [sys.executable, os.path.join(R, 'engenharia-reversa', 'nomear_por_linha.py'), cur, j] + (['--gravar'] if '--gravar' in sys.argv else [])
    r = subprocess.run(args, cwd=os.path.join(R, 'rust', 'src'), capture_output=True, text=True, encoding='utf-8', errors='replace')
    print('==', cur, (r.stdout.strip().split('\n') or [''])[-1], r.stderr.strip()[-200:])
