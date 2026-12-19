r"""Compares the competitions of two test careers (branch desempenho, 18/12/2026): the `competition` lines the Rust
writes in the log (`rust/src/competition_log.rs`): by year and competition, the matches, the distinct clubs and the
goals, and the seconds each year took.

  python competicoes_log.py BASE.log NEW.log [--saida report.md]

A competition missing in one career, or with a different number of matches or clubs, is listed (the goals change with
the draws and are only summed). The report goes to the screen and, with --saida, to a markdown file.
"""
import argparse
import re


def read(path):
    comps, years, start = {}, {}, None
    for line in open(path, encoding='latin-1'):
        m = re.match(r'competition (\d+) (-?\d+) \| (.*) \| matches (\d+) clubs (\d+) goals (\d+)', line)
        if m:
            y, i, name, n, c, g = m.groups()
            comps[(int(y), int(i))] = (name.strip(), int(n), int(c), int(g))
            continue
        m = re.match(r'competitions (\d+) \((.*?)\): (\d+) competitions, (\d+) matches, the year took ([\d.]+) s \(at ([\d.]+) s', line)
        if m:
            years[int(m.group(1))] = (m.group(2), int(m.group(3)), int(m.group(4)), float(m.group(5)), float(m.group(6)))
            continue
        m = re.match(r'competitions: the first match closed at ([\d.]+) s', line)
        if m:
            start = float(m.group(1))
    return comps, years, start


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('base')
    ap.add_argument('new')
    ap.add_argument('--saida')
    a = ap.parse_args()
    (cb, yb, sb), (cn, yn, sn) = read(a.base), read(a.new)
    out = []
    out.append('| | base | new |')
    out.append('|---|---|---|')
    out.append('| start-up (first match closed, s) | %s | %s |' % (sb, sn))
    for y in sorted(set(yb) | set(yn)):
        b, n = yb.get(y), yn.get(y)
        fmt = lambda x: '—' if x is None else '%.1f s, %d competitions, %d matches (%s)' % (x[3], x[1], x[2], x[0])
        out.append('| year %d | %s | %s |' % (y, fmt(b), fmt(n)))
    out.append('')
    diffs = []
    for k in sorted(set(cb) | set(cn)):
        b, n = cb.get(k), cn.get(k)
        if b is None or n is None:
            diffs.append('| %d | %d | %s | %s | %s |' % (k[0], k[1], (b or n)[0], 'missing' if b is None else '%d matches, %d clubs' % b[1:3],
                                                     'missing' if n is None else '%d matches, %d clubs' % n[1:3]))
        elif b[1:3] != n[1:3]:
            diffs.append('| %d | %d | %s | %d matches, %d clubs | %d matches, %d clubs |' % (k[0], k[1], b[0], b[1], b[2], n[1], n[2]))
    years = sorted({k[0] for k in cb} | {k[0] for k in cn})
    out.append('%d competitions by year in the base, %d in the new; %d differ in matches or clubs (the last year stops at the stop date).'
               % (len(cb), len(cn), len(diffs)))
    if diffs:
        out.append('')
        out.append('| year | id | competition | base | new |')
        out.append('|---|---|---|---|---|')
        out.extend(diffs)
    for y in years:
        gb = sum(v[3] for k, v in cb.items() if k[0] == y)
        gn = sum(v[3] for k, v in cn.items() if k[0] == y)
        mb = sum(v[1] for k, v in cb.items() if k[0] == y)
        mn = sum(v[1] for k, v in cn.items() if k[0] == y)
        out.append('- %d: goals per match %.2f (base) and %.2f (new)' % (y, gb / mb if mb else 0, gn / mn if mn else 0))
    # the whole run by competition: a league's matches over complete seasons are fixed by its structure
    def total(c):
        t = {}
        for (y, i), (name, m, k, g) in c.items():
            e = t.setdefault(i, [name, 0])
            e[1] += m
        return t
    tb, tn = total(cb), total(cn)
    ids = sorted(set(tb) | set(tn))
    same = [i for i in ids if i in tb and i in tn and tb[i][1] == tn[i][1]]
    out.append('')
    out.append('The whole run by competition: %d competitions, %d with the same number of matches; the others:' % (len(ids), len(same)))
    out.append('')
    out.append('| id | competition | base | new |')
    out.append('|---|---|---|---|')
    for i in ids:
        if i in same:
            continue
        out.append('| %d | %s | %s | %s |' % (i, (tb.get(i) or tn.get(i))[0], tb[i][1] if i in tb else 'missing', tn[i][1] if i in tn else 'missing'))
    text = '\n'.join(out)
    print(text)
    if a.saida:
        open(a.saida, 'w', encoding='utf-8').write(text + '\n')


if __name__ == '__main__':
    main()
