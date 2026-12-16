r"""The standalone exe's save proof (docs/EXE_INDEPENDENTE.md): the quick-start save (qstart\PROVA.qst) written by the
DLL's Rust career on the original exe and by the standalone exe, with the same seed, must be equal item by item
(prova_save.py's comparison, with its mask of clock fields).

Usage: python prova_save_exe.py --jogo <game folder of its own> [--1080] [--explorar] [--tipo 4|3]
       python prova_save_exe.py --jogo <...> --sav <save> --ate AAAA-MM-DD [--1080]

--sav: instead of writing, loads a copy of the save (-load, with prova_save.py's holiday manager, CM_FERIAS) in the
DLL career and in the exe, runs both to --ate and compares their fingerprints, draws, matches and bank.

The game folder is the one of comparar_exe.py (never jogo\ nor the main session's jogo_testes). The DLL career runs on
cm0102-portatil.exe (or cm0102-1080.exe with --1080); the exe is copied in as cm0102-rust-800.exe (cmrust-1080.exe),
the same name length as the DLL's exe (the command line goes to the heap). --explorar: the exploration mode
(CM_EXPLORAR, diagnosis only) while routines are still missing.
"""
import argparse
import os
import shutil
import sys

import comparar_exe
import prova_save
import simular

R = comparar_exe.R


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--jogo', required=True)
    ap.add_argument('--1080', dest='mil_e_oitenta', action='store_true')
    ap.add_argument('--explorar', action='store_true')
    ap.add_argument('--tipo', type=int, default=4)
    ap.add_argument('--semente', type=int, default=12345)
    ap.add_argument('--limite', type=int, default=1800)
    ap.add_argument('--sav', help='load a copy of this save in both and compare the career up to --ate')
    ap.add_argument('--ate', default='2001-08-28')
    ap.add_argument('--dll', default=os.path.join(R, 'rust', comparar_exe.ALVO, 'ddraw.dll'))
    ap.add_argument('--exe-rust', default=os.path.join(R, 'exe', comparar_exe.ALVO, 'cm0102-rust.exe'))
    a = ap.parse_args()
    jogo = os.path.normpath(a.jogo)
    if os.path.normcase(jogo) in (os.path.normcase(os.path.join(comparar_exe.PRINCIPAL, 'jogo')),
                                   os.path.normcase(os.path.join(comparar_exe.PRINCIPAL, 'jogo_testes'))):
        simular.falha('use a game folder of its own, not %s' % jogo)
    simular.JOGO = prova_save.JOGO = jogo
    a.pasta = os.path.join(jogo, 'prova_save_exe')
    os.makedirs(a.pasta, exist_ok=True)
    nome_exe = 'cmrust-1080.exe' if a.mil_e_oitenta else 'cm0102-rust-800.exe'
    shutil.copy2(a.dll, os.path.join(jogo, 'ddraw.dll'))
    shutil.copy2(a.exe_rust, os.path.join(jogo, nome_exe))
    try:
        a.exe = 'cm0102-1080.exe' if a.mil_e_oitenta else 'cm0102-portatil.exe'
        def fazer(modo, nome):
            if not a.sav:
                return prova_save.gravar(a, modo, nome)
            a.pasta = os.path.join(jogo, 'prova_save_exe', nome)  # carregar() names its copy by the mode
            os.makedirs(a.pasta, exist_ok=True)
            try:
                return prova_save.carregar(a, modo)
            finally:
                shutil.rmtree(a.pasta, ignore_errors=True)  # the copy of the save (up to 2.5 GB)
                log = os.path.join(jogo, 'ddraw.log')
                if os.path.exists(log):
                    shutil.copy2(log, os.path.join(jogo, 'ddraw_%s.log' % nome))  # the first different day, if any
        dll = fazer('rust', 'dll')
        a.exe = nome_exe
        if a.explorar:
            os.environ['CM_EXPLORAR'] = comparar_exe.MAPA
        try:
            exe = fazer('rust', 'exe')
        finally:
            os.environ.pop('CM_EXPLORAR', None)
    finally:
        os.remove(os.path.join(jogo, nome_exe))
    if not (dll and exe):
        print('save: INCOMPLETE')
        return 1
    if a.sav:
        igual = dll == exe
        print('load: %s' % ('EQUAL (exe = DLL Rust career after the load)' if igual else 'DIFFERENT'))
        return 0 if igual else 1
    igual, linhas = prova_save.comparar(dll, exe)
    for l in linhas:
        print(l)
    print('save: %s' % ('EQUAL (exe = DLL Rust save)' if igual else 'DIFFERENT'))
    return 0 if igual else 1


if __name__ == '__main__':
    sys.exit(main())
