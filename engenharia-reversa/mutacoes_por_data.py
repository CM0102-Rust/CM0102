r"""Mutations of a batch grouped by each item's own end date (10/12/2026, Lucas): a batch whose items run to different
dates (batch 382: 2002-12-31 to 2004-11-01, 8 leagues) does not make every mutation run the farthest career. Reads
levas/N/ATE_POR_ITEM (lines `item date`; a mutation belongs to the item its name starts with), writes one mutation list
per date (mutacoes/_levaN_DATE.py) and runs mutacoes.py for each, earliest first, with that date as --carreira and a
limit that grows with the years. Exit code 1 if any group fails. The other arguments go to every mutacoes.py run.
Usage: python mutacoes_por_data.py N [--confirmar DATE] [--ligas "..."] [--paralelo 2,3,...]"""
import os, re, runpy, subprocess, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
R = os.path.dirname(AQUI)
n = sys.argv[1]
resto = sys.argv[2:]
datas = dict(l.split() for l in open(os.path.join(R, 'levas', n, 'ATE_POR_ITEM'), encoding='utf-8') if l.strip())
muts = runpy.run_path(os.path.join(AQUI, 'mutacoes', 'leva%s.py' % n))['MUTACOES']
grupos = {}
for m in muts:
    item = next((i for i in sorted(datas, key=len, reverse=True) if m[0].startswith(i + '_') or m[0] == i), None)
    grupos.setdefault(datas.get(item, max(datas.values())), []).append(m)
falhou = False
for data in sorted(grupos):
    arq = os.path.join(AQUI, 'mutacoes', '_leva%s_%s.py' % (n, data))
    with open(arq, 'w', encoding='utf-8') as f:
        f.write('# Mutations of batch %s whose items end on %s (mutacoes_por_data.py)\nMUTACOES = [\n' % (n, data))
        f.write(''.join('    %r,\n' % (m,) for m in grupos[data]) + ']\n')
    anos = int(data[:4]) - 2001
    limite = str(4000 * (anos + 1))
    print('=== MUTACOES ate %s: %d' % (data, len(grupos[data])), flush=True)
    r = subprocess.run([sys.executable, '-u', os.path.join(AQUI, 'mutacoes.py'), arq, '--carreira', data, '--confirmar-pt',
                        '--limite', limite] + resto, cwd=AQUI)
    falhou |= r.returncode != 0
sys.exit(1 if falhou else 0)
