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
vistos = set()
so = set(os.environ.get('MUT_SO', '').split(',')) - {''}  # MUT_SO=name,name: only these mutations (a re-run)
# the one mutation of a long item is not one already measured as a gap (13/12/2026: batch 382 picked four of them)
lacunas = set()
p = os.path.join(R, 'levas', n, 'escapadas.py')
if os.path.exists(p):
    lacunas |= set(runpy.run_path(p).get('ESCAPADAS', {}))
# only the batch's final list: gaps measured before the comparing confirmation reached the item's date were often only
# "the comparison stopped in 2001" (cx06_9_texto_do_grupo, a "gap" there, was caught by the comparing run)
for m in muts:
    if not so and m[0] in lacunas:
        continue
    item = next((i for i in sorted(datas, key=len, reverse=True) if m[0].startswith(i + '_') or m[0] == i), None)
    data = datas.get(item, max(datas.values()))
    if so and m[0] not in so:
        continue
    if not so and data > '2002-12-31' and item in vistos:
        continue  # one mutation per item for the long ones (the first in the list)
    vistos.add(item)
    grupos.setdefault(data, []).append(m)
sem = sorted(i for i, d in datas.items() if d > '2002-12-31' and i not in vistos) if not so else []
if sem:
    print('=== ITENS SO COM LACUNAS MEDIDAS (sem mutacao): %s' % ' '.join(sem), flush=True)
SALVO = []


def salvar_base():
    """The game saved at SALVAR_EM by a Rust career of the batch's leagues (once per batch, kept in levas/N): the
    starting point of the long items' mutations. None if it could not be made (the mutations then replay from 2001)."""
    if SALVO:
        return SALVO[0]
    sav = os.path.join(R, 'levas', n, 'base_%s.sav' % SALVAR_EM)
    if not os.path.exists(sav):
        env = dict(os.environ, CM_GRAVAR_EM=SALVAR_EM, CM_GRAVAR_ARQ=sav)
        ligas = resto[resto.index('--ligas') + 1:resto.index('--ligas') + 2] if '--ligas' in resto else []
        fim = '%s-%02d-%02d' % (SALVAR_EM[:4], int(SALVAR_EM[5:7]), int(SALVAR_EM[8:]) + 1)
        print('=== SAVE DA BASE em %s' % SALVAR_EM, flush=True)
        subprocess.run([sys.executable, os.path.join(AQUI, 'simular.py'), '--ate', fim, '--motor', 'sim', '--limite', '20000']
                       + (['--ligas'] + ligas if ligas else []), cwd=AQUI, env=env)
    SALVO.append(sav if os.path.exists(sav) else None)
    print('save da base: %s' % (sav if SALVO[0] else 'NAO GRAVADO (as mutacoes longas voltam a partir de 2001)'), flush=True)
    return SALVO[0]


SALVAR_EM = '2002-07-15'  # the first turnover: everything that only runs in 2003-2004 comes after it
falhou = False
for data in sorted(grupos):
    arq = os.path.join(AQUI, 'mutacoes', '_leva%s_%s.py' % (n, data))
    with open(arq, 'w', encoding='utf-8') as f:
        f.write('# Mutations of batch %s whose items end on %s (mutacoes_por_data.py)\nMUTACOES = [\n' % (n, data))
        f.write(''.join('    %r,\n' % (m,) for m in grupos[data]) + ']\n')
    anos = int(data[:4]) - 2001
    limite = str(4000 * (anos + 1))
    print('=== MUTACOES ate %s: %d' % (data, len(grupos[data])), flush=True)
    # 12/12/2026 (Lucas): items that only run after 2002 are proven by the comparing run to their own date, stopping at
    # the first divergence (the routine compared side by side on its first call), one mutation per item; the long
    # Rust career per mutation is gone (batch 382: 63 mutations, about 40 hours, and the escapes were all things the
    # comparison would have caught had it reached 2003)
    longo = data > '2002-12-31'
    if longo:
        limite = str(30000 * (anos + 1))  # a comparing run is slower (the chain's LIM_REAL rule)
        sav = salvar_base()
    # long items start from the game saved at the first turnover (12/12/2026, Lucas): the Rust run from the save to
    # the item's date, confirmed by loading the save in comparing mode, which stops at the first divergence
    modo = (['--carreira', data, '--de-save', sav, '--confirmar', data] if longo and sav else
            ['--jogo', data] if longo else ['--carreira', data, '--confirmar-pt'])
    r = subprocess.run([sys.executable, '-u', os.path.join(AQUI, 'mutacoes.py'), arq] + modo + ['--limite', limite]
                       + [a for i, a in enumerate(resto) if not (longo and (a == '--confirmar' or (i and resto[i - 1] == '--confirmar')))],
                       cwd=AQUI)
    falhou |= r.returncode != 0
sys.exit(1 if falhou else 0)
