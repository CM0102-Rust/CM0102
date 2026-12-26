r"""The standalone exe's reference test (docs/EXE_INDEPENDENTE.md, step 4): with the same seed, the career of the
standalone exe must give the same fingerprint, matches and bank as the Rust career of the DLL (`simular.py --modo rust`).

Runs the same automatic holiday career twice in one game folder, with simular.py's machinery (laboratory lock, memory
watch, game.cfg copy and restore, fixed environment, hidden window): first the original exe with our ddraw.dll in Rust
mode, then the standalone exe; then compares fingerprint, draws, matches and bank. A standalone exe that stops at a
routine not ported yet (exit code 3) is reported with the routine's address (the `exe: STOP` line of its log).

The two binaries must come from the same source (build both in the same checkout: `cd rust && cargo build --release`,
`python engenharia-reversa/montar_exe.py`). The DLL career runs on `cm0102-portatil.exe` (800x600, no CD, the exe's own
folder): the standalone exe reproduces that copy (its data are the original's, engenharia-reversa/dados_exe.py, with the
portable corrections in the Rust code), not the 1080 one. `--so-exe` runs only the standalone exe (to move from stop to
stop); a stop names the Rust function that called the missing routine (the linker's map).

Usage: python comparar_exe.py --jogo PASTA --ate 2001-08-20 [--semente 12345] [--ligas ENG] [--limite 900]
                              [--dll rust/target/.../ddraw.dll] [--exe-rust exe/target/.../cm0102-rust.exe]
PASTA is a game folder of its own (a copy of jogo_testes; never jogo\ nor the main checkout's jogo_testes).
"""
import argparse
import os
import re
import shutil
import sys

import simular

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ALVO = os.path.join('target', 'i686-pc-windows-msvc', 'release')
# the same length as the DLL career's exe name: the command line goes to the heap at the start-up, and a longer one
# moves the heap (the game breaks ties by pointer order); 19 = cm0102-portatil.exe, 15 = cm0102-1080.exe
NOME_EXE = 'cm0102-rust-800.exe'
PRINCIPAL = R if os.path.isdir(os.path.join(R, 'jogo')) else os.path.normpath(os.path.join(R, '..', '..', '..'))
MAPA = os.path.join(PRINCIPAL, 'referencias', 'cm0102-function-map', 'map', 'functions.tsv')


def chamador(endereco):
    """The Rust function at an address of the standalone exe, from the linker's map (exe/target/.../deps/cm0102.map)."""
    mapa = os.path.join(R, 'exe', ALVO, 'deps', 'cm0102.map')
    if not os.path.exists(mapa):
        return None
    melhor = None
    for l in open(mapa, encoding='latin1'):
        m = re.match(r'\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{8})\s', l)
        if m and int(m.group(2), 16) <= endereco and (melhor is None or int(m.group(2), 16) > melhor[0]):
            melhor = (int(m.group(2), 16), m.group(1))
    return melhor and melhor[1]


def parada(jogo):
    log = os.path.join(jogo, 'ddraw.log')
    if not os.path.exists(log):
        return None
    texto = open(log, encoding='utf-8', errors='replace').read()
    m = re.search(r'^exe: (?:STOP|FATAL) (.*)$', texto, re.M)
    c = re.search(r'^exe: called from (0x[0-9a-f]+)', texto, re.M)
    if m and c:
        return '%s (called from %s, %s)' % (m.group(1), c.group(1), chamador(int(c.group(1), 16)))
    return m and m.group(1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--jogo', required=True, help='game folder of its own for this test')
    ap.add_argument('--ate', required=True)
    ap.add_argument('--semente', type=int, default=12345)
    ap.add_argument('--ligas', default='ENG')
    ap.add_argument('--fundo', default='')
    ap.add_argument('--motor', choices=['sim', 'nao'], default='nao')
    ap.add_argument('--limite', type=int, default=900)
    ap.add_argument('--dll', default=os.path.join(R, 'rust', ALVO, 'ddraw.dll'))
    ap.add_argument('--explorar', action='store_true', help='exploration mode (diagnosis): the exe copies each unported routine from the original exe in the game folder and goes on, logging it (exe: explore)')
    ap.add_argument('--1080', dest='mil_e_oitenta', action='store_true', help='the 1920x1080 mode: cm0102-rust-1080.exe against the DLL on cm0102-1080.exe')
    ap.add_argument('--exe-rust', default=os.path.join(R, 'exe', ALVO, 'cm0102-rust.exe'))
    ap.add_argument('--sem-trava', action='store_true')
    ap.add_argument('--so-exe', action='store_true', help='only the standalone exe, no DLL career')
    args = ap.parse_args()
    jogo = os.path.abspath(args.jogo)
    for proibida in (os.path.join(R, 'jogo'), r'D:\Sistemas\CM0102\jogo', r'D:\Sistemas\CM0102\jogo_testes'):
        if os.path.normcase(jogo) == os.path.normcase(os.path.abspath(proibida)):
            simular.falha('use a game folder of its own, not %s' % jogo)
    for p in (os.path.join(jogo, 'cm0102-portatil.exe'), args.dll, args.exe_rust):
        if not os.path.exists(p):
            simular.falha('missing: ' + p)
    simular.JOGO = jogo
    shutil.copy2(args.dll, os.path.join(jogo, 'ddraw.dll'))
    global NOME_EXE
    if args.mil_e_oitenta:
        NOME_EXE = 'cmrust-1080.exe'  # the exe takes the 1080 mode from its name
    shutil.copy2(args.exe_rust, os.path.join(jogo, NOME_EXE))
    # simular.rodar reads these fields of `args`
    args.modo, args.visivel, args.som, args.referencia, args.parar_na_divergencia, args.textos, args.cobertura = (
        'rust', False, False, None, False, False, False)
    resultados = {}
    try:
        with simular.bancada('CM0102 comparar_exe.py', {'auto_setup.cfg': simular.linhas_carreira(args.ligas, args.fundo, args.motor)}, args.sem_trava):
            for rotulo, exe in ((('exe', NOME_EXE),) if args.so_exe else (('dll', 'cm0102-1080.exe' if args.mil_e_oitenta else 'cm0102-portatil.exe'), ('exe', NOME_EXE))):
                ok, motivo = simular.laboratorio.pode_rodar()
                if not ok:
                    simular.falha('not started: ' + motivo)
                args.exe = exe
                if args.explorar and rotulo == 'exe':
                    os.environ['CM_EXPLORAR'] = MAPA  # the exe copies each unported routine from the original and goes on
                try:
                    info, seg, erro = simular.rodar(args, args.semente)
                finally:
                    os.environ.pop('CM_EXPLORAR', None)
                if erro and rotulo == 'exe' and parada(jogo):
                    erro = 'standalone exe stopped: ' + parada(jogo)
                resultados[rotulo] = info
                log = os.path.join(jogo, 'ddraw.log')
                if os.path.exists(log):
                    shutil.copy2(log, os.path.join(jogo, 'ddraw_%s.log' % rotulo))  # each side's log, to find a divergence
                if erro:
                    print('%s: %s (%.0f s)' % (rotulo, erro, seg))
                else:
                    print('%s: stopped at %s, %d draws, fingerprint %s, matches %s, bank %s, %.0f s' % (
                        rotulo, info['data'], info['sorteios'], info['impressao'], info['partidas'], info['banco'], seg))
                    for aviso in info['avisos'][:20]:
                        print('   ', aviso[:300])
    finally:
        os.remove(os.path.join(jogo, NOME_EXE))
    if args.so_exe:
        return 0 if resultados.get('exe') else 1
    a, b = resultados.get('dll'), resultados.get('exe')
    if not (a and b):
        print('comparison: INCOMPLETE')
        return 1
    campos = ('data', 'sorteios', 'impressao', 'partidas', 'banco')
    iguais = all(a[c] == b[c] for c in campos)
    for c in campos:
        if a[c] != b[c]:
            print('  %s: dll %s, exe %s' % (c, a[c], b[c]))
    print('comparison: %s' % ('EQUAL (exe = DLL Rust career)' if iguais else 'DIFFERENT'))
    return 0 if iguais else 1


if __name__ == '__main__':
    sys.exit(main())
