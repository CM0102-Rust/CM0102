"""Documentacao da 387a leva. Uso: python docs.py"""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'engenharia-reversa'))
from gen_docs import fazer, leia, cadeia, prova_save, resultado_pt_en

N = 387
R = [('shared_return_zero_ret8', 'shared_return_zero_ret8', '0x5839d0', 'european_cup.cpp', 'thiscall, ret 0x8', 'choque de datas nas copas europeias: nenhum conta (devolve 0, descarta dois argumentos)', 'fixture clash in the European cups: none counts (returns 0, drops two arguments)'), ('stub_return_zero_ret4', 'stub_return_zero_ret4', '0x5b9430', 'fra_cfa.cpp', 'thiscall, ret 0x4', 'método padrão que devolve 0 e descarta um argumento (o CFA francês e outras)', 'default method that returns 0 and drops one argument (the French CFA and others)'), ('friendly_add_result', 'Friendly::add_result', '0x5c6b60', 'friendly.cpp', 'thiscall, ret 0x8', 'resultado de um amistoso: não é guardado (devolve 0)', "a friendly's result: not kept (returns 0)")]
# the escapes are explained in escapadas.py next to this file, when there are any (18/11/2026)
_e = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'escapadas.py')
ESCAPADAS = {k: (a.rstrip('.'), b.rstrip('.')) for k, (a, b) in (__import__('runpy').run_path(_e)['ESCAPADAS'].items() if os.path.exists(_e) else [])}  # nome: (pt, en)
tot, ac, esc, ok = cadeia(N)
assert ok, 'cadeia com divergência ou carreira que não chegou à data'
RES_PT, RES_EN = resultado_pt_en(N)
assert set(esc) <= set(ESCAPADAS), ('explicar as escapadas', esc)
lac_pt = ' '.join(f'`{e}` escapou: {ESCAPADAS[e][0]}.' for e in esc) + (' (lacuna em `PENDENCIAS.md`)' if esc else '')
lac_en = ' '.join(f'`{e}` escaped: {ESCAPADAS[e][1]}.' for e in esc) + (' (gap in `PENDENCIAS.en.md`)' if esc else '')
PS = prova_save(N)  # leva do save: mutações e prova pelo .qst gravado com e sem as rotinas (cadeia.sh)
VIA_PT = 'pela prova do save' if PS else 'pela carreira até 2002-06-01, confirmando no modo comparação as que escapam'
VIA_EN = 'by the save proof' if PS else 'by the career to 2002-06-01, confirming the escaped ones in comparison mode'
PS_PT = f'Prova do save (o .qst com e sem as rotinas): {PS}. ' if PS else ''
PS_EN = f'Save proof (the .qst with and without the routines): {PS.replace("IGUAL", "EQUAL").replace("DIFERENTE", "DIFFERENT")}. ' if PS else ''
M = (f"`mutacoes/leva{N}.py` ({tot}, {VIA_PT}): {ac} acusadas. {lac_pt} {PS_PT}"
     f"{RES_PT}")
ME = (f"`mutacoes/leva{N}.py` ({tot}, {VIA_EN}): {ac} caught. {lac_en} {PS_EN}"
      f"{RES_EN}")
fazer(N, 6614, 6614 + len(R), 'os três últimos corpos mínimos: o choque de datas das copas europeias, o padrão que devolve zero e o resultado do amistoso', "the last three tiny bodies: the European cups' fixture clash, the zero default and the friendly's result",
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, d, _ in R],
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, _, d in R],
      M, ME, [(a, g) for a, g, *_ in R], "'posicao_no_conteiner': 'position_in_container',", secao=('Simulação', 'Simulation'))
leia(N, 'os três últimos corpos mínimos: o choque de datas das copas europeias, o padrão que devolve zero e o resultado do amistoso', "the last three tiny bodies: the European cups' fixture clash, the zero default and the friendly's result", [(a, e, f + ', ' + c, dp, de) for a, _, e, f, c, dp, de in R], tot, ac, lac_pt, lac_en,
     campos=[], interessa=[])
