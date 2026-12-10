"""Documentacao da 380a leva. Uso: python docs.py"""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'engenharia-reversa'))
from gen_docs import fazer, leia, cadeia, prova_save, resultado_pt_en

N = 380
R = [('langlib_sprintf', 'langlib_sprintf', '0x66f4e0', 'Langlib.cpp', 'cdecl, variádica', 'regra: escreve uma mensagem como o sprintf, traduzida: os espaços do começo passam iguais; com uma língua que não o inglês e uma tradução não vazia, os argumentos viram pedaços (o formato de argumentos da tradução, cortado nos "~") e cada 0x08 da tradução recebe o pedaço do seu número, passando pelo modificador de gramática quando há gênero ("{upper}" antes, "{s}" depois e os dois bytes de gênero que o chamador deu para cada "{" e "[" do texto inglês); senão, o texto inglês sem as notas dos tradutores ("<...>"), sem "{}" e "[]", formatado com os argumentos depois dos gêneros, e as marcas que sobraram ("palavra{s}", "{upper}palavra") aplicadas à palavra que tocam; "%%" vira "%"', 'rule: writes a message like sprintf, translated: the leading spaces pass as they are; with a language other than English and a non-empty translation, the arguments become pieces (the translation\'s argument format, cut at the "~") and each 0x08 of the translation gets the piece of its number, through the grammar modifier when it has a gender ("{upper}" before, "{s}" after and the two gender bytes the caller gave for each "{" and "[" of the English text); otherwise the English text without the translators\' notes ("<...>"), without "{}" and "[]", formatted with the arguments after the genders, and the marks left ("word{s}", "{upper}word") applied to the word they touch; "%%" becomes "%"')]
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
fazer(N, 6475, 6475 + len(R), 'o formatador de textos do jogo, com a tradução e as marcas de gênero', "the game's text formatter, with the translation and the gender marks",
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, d, _ in R],
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, _, d in R],
      M, ME, [(a, g) for a, g, *_ in R], "'posicao_no_conteiner': 'position_in_container',", secao=('Simulação', 'Simulation'))
leia(N, 'o formatador de textos do jogo, com a tradução e as marcas de gênero', "the game's text formatter, with the translation and the gender marks", [(a, e, f + ', ' + c, dp, de) for a, _, e, f, c, dp, de in R], tot, ac, lac_pt, lac_en,
     campos=[], interessa=[])
