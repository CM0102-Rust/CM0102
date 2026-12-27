r"""prova_save_4gb.py: a save above 4 GB and a history file above 2 GB give the same career as the small save.

A holiday career is saved (the small save). The same save is written again with its four big
history files padded to 2.2 GB each, so the items after them lie beyond 4 GB and every node added to a history goes
beyond 2 GB. Both are loaded and go on over a season's end, saving again on the way (a second save above 4 GB, by the
game itself); then those two saves are loaded too. The fingerprints must be equal, and the nodes the game added to the
padded histories must be the small one's, with the offsets moved by the padding.

Usage: python prova_save_4gb.py --jogo FOLDER --exe EXE [--exe2 OTHER_EXE] [--dll ANY_DDRAW.dll]
FOLDER is a game folder of its own. About 25 GB free are needed. --exe2 loads the saves the first one wrote (32 and 64 bits)."""
import argparse, os, shutil, struct, sys
import simular
PAD_TO = (22 << 30) // 10
# the histories and the size of their records
HISTORIES = {'club records history.tmp': 0x38d, 'staff history.tmp': 0x35, 'injury_history.tmp': 0x2c, 'player stats history.tmp': 0x2b}
ENTRY, HEAD = 0x10c, 12 + 1000 * 0x10c


def index(path):
    """[(name, position, size)] of a save, of either format."""
    with open(path, 'rb') as f: h = f.read(HEAD)
    kind, ident, n = struct.unpack_from('<3I', h)
    out = []
    for k in range(n):
        e = h[12 + ENTRY * k:12 + ENTRY * (k + 1)]
        p, s = struct.unpack_from('<2I', e); name = e[8:e.index(b'\0', 8)].decode('latin1')
        if ident == 0x18 and struct.unpack_from('<I', e, 0x108)[0]:
            assert p == s == 0xffffffff, name
            p, s, high = struct.unpack_from('<3I', e, 0x100); p |= high << 32
        out.append((name, p, s))
    return kind, ident, out


def copy(src, dst, n):
    while n:
        b = src.read(min(n, 1 << 26))
        if not b: raise EOFError
        dst.write(b); n -= len(b)


def zeros(dst, n):
    b = bytes(1 << 26)
    while n: dst.write(b[:min(n, len(b))]); n -= min(n, len(b))


def enlarge(small, big):
    kind, ident, items = index(small)
    assert kind == 3, 'the save must be uncompressed'
    with open(small, 'rb') as f, open(big, 'wb') as o:
        o.write(bytes(HEAD)); head = bytearray(HEAD); at = HEAD
        for k, (name, p, s) in enumerate(items):
            size = PAD_TO if name in HISTORIES else s
            f.seek(p); copy(f, o, s); zeros(o, size - s)
            e = 12 + ENTRY * k; head[e + 8:e + 8 + len(name)] = name.encode('latin1')
            if at >> 32: struct.pack_into('<2I', head, e, 0xffffffff, 0xffffffff); struct.pack_into('<3I', head, e + 0x100, at & 0xffffffff, size, at >> 32)
            else: struct.pack_into('<2I', head, e, at, size)
            at += size
        struct.pack_into('<3I', head, 0, 3, 0x18 if at >> 32 else 0x16, len(items))
        o.seek(0); o.write(head)
    return os.path.getsize(big)


def item(path, name):
    n, p, s = next(i for i in index(path)[2] if i[0] == name)
    f = open(path, 'rb'); f.seek(p); return f, p, s


def added(path, name, start, moved, record):
    """The nodes of a history from `start` on, their offsets brought back by `moved`."""
    f, p, s = item(path, name); f.seek(p + start); b = f.read(s - start); f.close()
    assert len(b) % (record + 4) == 0, (len(b), record)
    out = []
    for k in range(0, len(b), record + 4):
        nxt = struct.unpack_from('<I', b, k + record)[0]
        out.append((b[k:k + record], nxt if nxt == 0xffffffff or nxt < start else nxt - moved))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--jogo', required=True); ap.add_argument('--exe', required=True); ap.add_argument('--exe2'); ap.add_argument('--comprimido', action='store_true', help='the game writes its saves compressed (type 4) after the first')
    ap.add_argument('--limite', type=int, default=1200)
    a = ap.parse_args(); game = simular.JOGO = os.path.abspath(a.jogo)
    work = os.path.join(game, 'prova4gb'); os.makedirs(work, exist_ok=True); w = lambda n: os.path.join(work, n)
    name = 'cm0102-rust-800.exe'; ok = True

    def run(exe, until, save_on, save_to, load=None):
        shutil.copy2(exe, os.path.join(game, name))
        os.environ['CM_GRAVAR_EM'], os.environ['CM_GRAVAR_ARQ'] = save_on, save_to
        os.environ['CM_FERIAS'] = '1' if load else '0'
        args = argparse.Namespace(ate=until, visivel=False, som=False, modo='rust', cobertura=False, exe=name, limite=a.limite, referencia=None, parar_na_divergencia=False)
        files = {} if load else {'auto_setup.cfg': simular.linhas_carreira('ENG', '', 'nao')}
        with simular.bancada('prova_save_4gb', files):
            info, seconds, error = simular.rodar(args, 12345, ['-load', load] if load else [])
        if error: print('   ', error); return None
        r = (info['data'], info['sorteios'], info['impressao'], info['banco'])
        print('    %s, %d draws, %s, bank %s, %.0f s' % (*r, seconds), info['avisos'][:3] or '')
        return r if not info['avisos'] else None

    def same(what, x, y):
        nonlocal ok
        good = x is not None and x == y; ok &= good; print('  %s: %s' % (what, 'EQUAL' if good else 'DIFFERENT'), flush=True)

    cfg = os.path.join(game, 'game.cfg'); kept = open(cfg, 'rb').read()
    print('the small save'); run(a.exe, '2001-12-10', '2001-12-01', w('a.sav'))
    print('  enlarged to %d bytes' % enlarge(w('a.sav'), w('b.sav')))
    if a.comprimido:  # bit 0x8000 of the dword at +4: on, uncompressed
        b = bytearray(kept); b[5] &= 0x7f; open(cfg, 'wb').write(b)
    results = []
    for s, d in (('a.sav', 'c.sav'), ('b.sav', 'd.sav')):
        print('  loaded: %s (%d bytes)' % (s, os.path.getsize(w(s)))); results.append(run(a.exe, '2002-08-10', '2002-08-01', w(d), w(s)))
    same('over the season\'s end', *results)
    kind, ident, items = index(w('d.sav')); beyond = [i for i in items if i[1] >> 32]
    print('  the game\'s save: %d bytes, id %#x, %d items beyond 4 GB of %d' % (os.path.getsize(w('d.sav')), ident, len(beyond), len(items)))
    if a.comprimido: ok &= kind == 4
    else:
        ok &= bool(beyond) and ident == 0x18 and index(w('c.sav'))[1] == 0x16
        for history, record in HISTORIES.items():
            first = next(i[2] for i in index(w('a.sav'))[2] if i[0] == history)
            x, y = added(w('c.sav'), history, first, 0, record), added(w('d.sav'), history, PAD_TO, PAD_TO - first, record)
            same('%s, %d records added beyond 2 GB' % (history, len(y)), x, y); ok &= len(y) > 0
    results = []
    for s, d in (('c.sav', 'e.sav'), ('d.sav', 'f.sav')):
        print('  loaded: %s, by %s' % (s, os.path.basename(a.exe2 or a.exe))); results.append(run(a.exe2 or a.exe, '2002-09-10', '2002-09-01', w(d), w(s)))
    same('after the second load', *results)
    open(cfg, 'wb').write(kept)
    os.remove(os.path.join(game, name)); print('PROOF', 'OK' if ok else 'FAILED'); return 0 if ok else 1


if __name__ == '__main__': sys.exit(main())
