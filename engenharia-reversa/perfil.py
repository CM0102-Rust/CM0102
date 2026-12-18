r"""The sampling profile of the standalone exe (branch desempenho): the `perfil <count> <eip>` lines that the exe writes
to ddraw.log with CM_PERFIL=1 (rust/src/perf.rs), turned into functions with the linker's map
(exe/target/i686-pc-windows-msvc/release/deps/cm0102.map) and, inside the original image's range, with the community's
function map. Prints the functions by samples, the most sampled first, with their share.

Usage: python perfil.py LOG [--mapa MAP] [--top 60]
"""
import argparse
import bisect
import collections
import os
import re

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MAPA = os.path.join(R, 'exe', 'target', 'i686-pc-windows-msvc', 'release', 'deps', 'cm0102.map')
FUNCOES = os.path.normpath(os.path.join(R, '..', 'CM0102', 'referencias', 'cm0102-function-map', 'map', 'functions.tsv'))


def simbolos(mapa):
    s = []
    for l in open(mapa, encoding='latin1'):
        m = re.match(r'\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{8})\s', l)
        if m:
            s.append((int(m.group(2), 16), m.group(1)))
    if os.path.exists(FUNCOES):
        for l in open(FUNCOES, encoding='utf-8'):
            p = l.rstrip('\n').split('\t')
            try:
                s.append((int(p[0], 16), 'original:' + p[3]))
            except (ValueError, IndexError):
                pass
    s.sort()
    return s


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('log')
    ap.add_argument('--mapa', default=MAPA)
    ap.add_argument('--top', type=int, default=60)
    a = ap.parse_args()
    s = simbolos(a.mapa)
    ks = [x[0] for x in s]
    soma = collections.Counter()
    total = 0
    for l in open(a.log, encoding='utf-8', errors='replace'):
        m = re.match(r'perfil (\d+) (0x[0-9a-f]+)$', l.strip())
        if not m:
            continue
        n, eip = int(m.group(1)), int(m.group(2), 16)
        total += n
        i = bisect.bisect_right(ks, eip) - 1
        nome = s[i][1] if i >= 0 else '?'
        soma[nome] += n
    for nome, n in soma.most_common(a.top):
        print('%6.2f%% %7d  %s' % (100.0 * n / max(total, 1), n, nome))
    print('total samples', total)


if __name__ == '__main__':
    main()
