r"""Proof of the C runtime in Rust (rust/src/vc6crt.rs, docs/EXE_INDEPENDENTE.md §1.2) in the DLL: the same Rust career
twice in one game folder, with the original CRT and with `crt_rust.txt` next to the exe (the start-up and the heap in
Rust). Faithful = same CRT globals right after the start-up (`crt: globals` in the log), same fingerprint, draws,
matches and bank. Runs with simular.py's machinery (laboratory lock, memory watch, fixed environment, hidden window).

Usage: python prova_crt.py --jogo PASTA --ate 2001-08-20 [--dll rust/target/.../ddraw.dll] [--exe cm0102-1080.exe]
PASTA is a game folder of its own (never jogo\ nor the main checkout's jogo_testes).
"""
import argparse
import os
import re
import shutil
import sys

import simular

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--jogo', required=True)
    ap.add_argument('--ate', required=True)
    ap.add_argument('--semente', type=int, default=12345)
    ap.add_argument('--ligas', default='ENG')
    ap.add_argument('--limite', type=int, default=900)
    ap.add_argument('--dll', default=os.path.join(R, 'rust', 'target', 'i686-pc-windows-msvc', 'release', 'ddraw.dll'))
    ap.add_argument('--exe', default='cm0102-1080.exe')
    ap.add_argument('--sem-trava', action='store_true')
    args = ap.parse_args()
    jogo = os.path.abspath(args.jogo)
    for proibida in (os.path.join(R, 'jogo'), r'D:\Sistemas\CM0102\jogo', r'D:\Sistemas\CM0102\jogo_testes'):
        if os.path.normcase(jogo) == os.path.normcase(os.path.abspath(proibida)):
            simular.falha('use a game folder of its own, not %s' % jogo)
    simular.JOGO = jogo
    shutil.copy2(args.dll, os.path.join(jogo, 'ddraw.dll'))
    marca = os.path.join(jogo, 'crt_rust.txt')
    if os.path.exists(marca):
        os.remove(marca)
    args.modo, args.visivel, args.som, args.referencia, args.parar_na_divergencia, args.textos, args.cobertura, args.fundo, args.motor = (
        'rust', False, False, None, False, False, False, '', 'nao')
    res = {}
    try:
        with simular.bancada('CM0102 prova_crt.py', {'auto_setup.cfg': simular.linhas_carreira(args.ligas, '', 'nao')}, args.sem_trava):
            for rotulo in ('original', 'rust'):
                if rotulo == 'rust':
                    open(marca, 'w').write('C runtime in Rust (prova_crt.py)\n')
                ok, motivo = simular.laboratorio.pode_rodar()
                if not ok:
                    simular.falha('not started: ' + motivo)
                info, seg, erro = simular.rodar(args, args.semente)
                log = open(os.path.join(jogo, 'ddraw.log'), encoding='utf-8', errors='replace').read()
                g = re.search(r'^crt: globals (\w+) \(crt (\w+)\)', log, re.M)
                n = re.search(r'^crt: (\d+) routines', log, re.M)
                print('%s: crt %s, globals %s, %s' % (rotulo, g.group(2) if g else '?', g.group(1) if g else '?',
                                                       n.group(0) if n else 'no CRT routines installed'))
                if erro:
                    print('  %s (%.0f s)' % (erro, seg))
                else:
                    print('  stopped at %s, %d draws, fingerprint %s, matches %s, bank %s, %.0f s' % (
                        info['data'], info['sorteios'], info['impressao'], info['partidas'], info['banco'], seg))
                res[rotulo] = (g.group(1) if g else None, info)
                bloco = os.path.join(jogo, 'crt_globals.bin')
                if os.path.exists(bloco):
                    os.replace(bloco, os.path.join(jogo, 'crt_globals_%s.bin' % rotulo))
    finally:
        if os.path.exists(marca):
            os.remove(marca)
    (ga, a), (gb, b) = res.get('original', (None, None)), res.get('rust', (None, None))
    blocos = [os.path.join(jogo, 'crt_globals_%s.bin' % r) for r in ('original', 'rust')]
    if all(os.path.exists(x) for x in blocos):
        x, y = (open(f, 'rb').read() for f in blocos)
        dif = [k for k in range(0, min(len(x), len(y)), 4) if x[k:k + 4] != y[k:k + 4]]
        for k in dif[:40]:
            print('  global %#x: original %s, rust %s' % (0xde2f80 + k, x[k:k + 4].hex(), y[k:k + 4].hex()))
        print('  %d dwords of the CRT globals differ' % len(dif))
    iguais = ga is not None and ga == gb and a and b and all(a[c] == b[c] for c in ('data', 'sorteios', 'impressao', 'partidas', 'banco'))
    print('proof: %s' % ('EQUAL (the C runtime in Rust is faithful)' if iguais else 'DIFFERENT'))
    return 0 if iguais else 1


if __name__ == '__main__':
    sys.exit(main())
