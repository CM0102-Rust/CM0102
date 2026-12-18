r"""Inventory of what the standalone exe still needs from cm0102.exe (docs/EXE_INDEPENDENTE.md).

The DLL runs inside the original exe; the standalone exe has no original code. This lists, from rust/src and the exe:
- the exe functions the Rust code calls (FN_*, exe::*, hex transmutes) that are NOT hooked to Rust: in the standalone exe
  each one is a trap ("routine not ported") until it is ported;
- the `original_fn(IDX_*)` calls outside the comparers: Rust routines that fall back to the original on a rare branch
  (in the standalone exe the original does not exist);
- the hooks that are not in the `routines!` table (date, rng, simulation, gates);
- the sections, the imports (by DLL) and the resources of the PE.

Usage: python inventario_exe.py [--exe PATH] [--lista]   (--lista prints every address)
"""
import collections
import csv
import glob
import os
import re
import sys

import pefile

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(R, 'rust', 'src')
# a worktree has no jogo/ nor referencias/: read them from the main checkout (read only)
PRINCIPAL = R if os.path.isdir(os.path.join(R, 'jogo')) else os.path.normpath(os.path.join(R, '..', '..', '..'))
EXE = os.path.join(PRINCIPAL, 'jogo', 'cm0102.exe')
MAPA = os.path.join(PRINCIPAL, 'referencias', 'cm0102-function-map', 'map', 'functions.tsv')
FORA = os.path.join(R, 'levas', 'fila', 'fora_do_desvio.txt')
TEXT = (0x401000, 0x967000)

PROLOGO = re.compile(r'Prologue \{ address: (0x[0-9a-f]+)')
# the standalone exe's own hooks: vc6crt.rs `lib(0x..)`, vc6stdio.rs `(0x.., f as *const () as usize)`, exe/src/fora.rs
# `put(0x..` and its date constructors
EXE_SO = re.compile(r'(?:\blib|\bput|\bhook)\((0x[0-9a-f]+)|^\s*\((0x[0-9a-f]{6}), \w+(?: as \*const \(\) as usize|\(\))\)', re.M)
# exe/src/fora.rs: `for a in [0x.., ...] { put(a, ...) }`
FORA_LISTA = re.compile(r'for (?:a|\(a, t\)) in \[([^\]]*)\]')


def fora_enderecos(lista):
    """The addresses of a fora.rs list: bare ones and the first of each (address, target) pair."""
    pares = re.findall(r'\((0x[0-9a-f]+),\s*0x[0-9a-f]+\)', lista)
    return pares + re.findall(r'0x[0-9a-f]+', re.sub(r'\([^)]*\)', '', lista))
def exe_so(texto):
    return [m.group(1) or m.group(2) for m in EXE_SO.finditer(texto)]


DATA_CTOR = re.compile(r': 0x[0-9a-f]{6}, (0x[0-9a-f]{6});')
FN_DEF = re.compile(r'const (FN_\w+): usize = (0x[0-9a-f]+);')
WRAPPER = re.compile(r'pub\(crate\) unsafe fn (\w+)\([^{]*\{[^}]*?transmute\((FN_\w+)\)', re.S)
FN_USO = re.compile(r'\bFN_[0-9A-Z_]+\b')
EXE_USO = re.compile(r'\bexe::(\w+)\s*\(')
HEX_CALL = re.compile(r'transmute(?:::<[^>]*>)?\((0x[0-9a-f]{6})(?:usize)?\)')
ORIG = re.compile(r"original_fn(?:::<.*?>)?\((IDX_\w+)\)")
FN_INICIO = re.compile(r'^(?:pub(?:\([^)]*\))? )?(?:unsafe )?(?:extern "[\w-]+" )?fn (\w+)', re.M)


def fontes():
    for p in glob.glob(os.path.join(SRC, '**', '*.rs'), recursive=True):
        yield p, open(p, encoding='utf-8').read()


def de_teste(nome, caminho):
    """A comparer, self-test or diagnosis: runs only in the DLL's test modes, not in the standalone exe."""
    return (nome.startswith(('compare_', 'autoteste', 'self_test', 'selftest', 'test_', 'diag_', 'gate_'))
            or os.sep + 'compare' + os.sep in caminho or nome.endswith('_hook'))


def por_funcao(texto):
    """[(function name, body)] split at each top-level `fn` (good enough for counting)."""
    marcas = [(m.start(), m.group(1)) for m in FN_INICIO.finditer(texto)]
    for k, (i, nome) in enumerate(marcas):
        yield nome, texto[i:marcas[k + 1][0] if k + 1 < len(marcas) else len(texto)]


def mapa():
    if not os.path.exists(MAPA):
        return {}
    return {int(r['address'], 16): r for r in csv.DictReader(open(MAPA, encoding='utf-8'), delimiter='\t')}


def main():
    lista = '--lista' in sys.argv
    exe = sys.argv[sys.argv.index('--exe') + 1] if '--exe' in sys.argv else EXE
    todos = dict(fontes())
    # the simulation's and the stack probe's hooks are installed only under their variables (CM_PARAR_EM, CM_SONDA_*):
    # in the normal game they do not exist (0x946ebb, time(), was hooked only by the simulation)
    so_sob_variavel = {os.path.join(SRC, f) for f in ('simulation.rs', 'stack_probe.rs')}
    desviadas = {int(a, 16) for p, t in todos.items() if p not in so_sob_variavel for a in PROLOGO.findall(t) + exe_so(t)}
    for p in glob.glob(os.path.join(R, 'exe', 'src', '*.rs')):
        t = open(p, encoding='utf-8').read()
        desviadas |= {int(a, 16) for a in exe_so(t)}
        desviadas |= {int(a, 16) for m in FORA_LISTA.finditer(t) for a in fora_enderecos(m.group(1))}
        desviadas |= {int(a, 16) + d for a in DATA_CTOR.findall(t) for d in (0, -0x20)}
    dados = os.path.join(R, 'exe', 'src', 'data', 'mod.rs')
    if os.path.exists(dados):  # the import thunks the exe writes
        desviadas |= {int(a, 16) for a in re.findall(r'\((0x[0-9a-f]+), 0x[0-9a-f]+\)', open(dados, encoding='utf-8').read())}
    tabela = {int(a, 16) for a in PROLOGO.findall(todos[os.path.join(SRC, 'motor.rs')])}
    fn = {n: int(a, 16) for t in todos.values() for n, a in FN_DEF.findall(t)}
    involucro = {n: f for t in todos.values() for n, f in WRAPPER.findall(t)}
    m = mapa()
    fora = {int(l.split('\t')[0], 16): l.split('\t')[3] for l in open(FORA, encoding='utf-8') if l.startswith('0x')}

    chamadas = collections.defaultdict(set)  # address -> {caller}
    originais = collections.defaultdict(set)  # IDX -> {caller}
    for caminho, texto in todos.items():
        base = os.path.relpath(caminho, SRC)
        if base.endswith(('exe_fns.rs', 'exe_calls.rs')):
            continue
        for nome, corpo in por_funcao(texto):
            if de_teste(nome, caminho):
                continue
            for u in FN_USO.findall(corpo):
                if u in fn:
                    chamadas[fn[u]].add(nome)
            for u in EXE_USO.findall(corpo):
                if u in involucro and involucro[u] in fn:
                    chamadas[fn[involucro[u]]].add(nome)
            for a in HEX_CALL.findall(corpo):
                chamadas[int(a, 16)].add(nome)
            for i in ORIG.findall(corpo):
                originais[i].add(nome)

    no_text = {a: c for a, c in chamadas.items() if TEXT[0] <= a < TEXT[1]}
    faltam = {a: c for a, c in no_text.items() if a not in desviadas}
    tipo = collections.Counter('fora_do_desvio' if a in fora else ('biblioteca' if a in m and not m[a]['doc'] else 'jogo')
                               for a in faltam)
    print(f'hooked routines: {len(desviadas)} ({len(tabela)} in the routines! table, {len(desviadas - tabela)} elsewhere)')
    print(f'exe functions called by the Rust code (outside tests): {len(no_text)}; not hooked: {len(faltam)} {dict(tipo)}')
    print(f'original_fn fallbacks outside the comparers: {sum(len(v) for v in originais.values())} calls to {len(originais)} originals')
    print(f'fora_do_desvio.txt: {len(fora)}')
    if lista:
        for a in sorted(faltam):
            nome = m[a]['name'] if a in m else fora.get(a, '?')
            print(f'  {a:#x} {nome:<50} <- {", ".join(sorted(faltam[a])[:4])}')
        for i in sorted(originais):
            print(f'  orig {i:<50} <- {", ".join(sorted(originais[i])[:4])}')

    pe = pefile.PE(exe, fast_load=False)
    print(f'\n{os.path.basename(exe)}: image base {pe.OPTIONAL_HEADER.ImageBase:#x}, entry {pe.OPTIONAL_HEADER.AddressOfEntryPoint + 0x400000:#x}')
    for s in pe.sections:
        n = s.Name.rstrip(b'\0').decode()
        print(f'  {n:<8} {s.VirtualAddress + 0x400000:#x} virtual {s.Misc_VirtualSize:#x} raw {s.SizeOfRawData:#x}')
    for d in pe.DIRECTORY_ENTRY_IMPORT:
        print(f'  import {d.dll.decode():<14} {len(d.imports)} functions, IAT at {d.struct.FirstThunk + 0x400000:#x}')
    if hasattr(pe, 'DIRECTORY_ENTRY_RESOURCE'):
        for t in pe.DIRECTORY_ENTRY_RESOURCE.entries:
            nome = pefile.RESOURCE_TYPE.get(t.id, str(t.name))
            print(f'  resource {nome}: {len(t.directory.entries)}')


if __name__ == '__main__':
    main()
