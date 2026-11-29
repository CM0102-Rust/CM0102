"""Documentacao da 352a leva. Uso: python docs.py"""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'engenharia-reversa'))
from gen_docs import fazer, leia, cadeia, prova_save, resultado_pt_en

N = 352
R = [('norway_awards_construct', 'NorwayAwards::NorwayAwards', '0x793940', 'award/norway_awards.cpp', 'thiscall, ret 4', 'monta os prêmios da Noruega: a base com a tabela virtual da classe, a Noruega, o id 0xf e o tipo 1; com arquivo, os salvos; senão as notas do mês e os onze prêmios', 'builds the Norwegian awards: the base with the class vtable, Norway, id 0xf and type 1; with a file, the saved ones; otherwise the month ratings and the eleven awards'), ('norway_awards_init', 'NorwayAwards::init_awards', '0x793a80', 'award/norway_awards.cpp', 'thiscall, ret 4', 'cria os onze prêmios: jogador, goleiro, defensor, meio-campista e atacante do ano, e em cada divisão a equipe da semana e os técnico e jogador do mês (de abril a outubro); os prêmios do mês só vêm do arquivo se o save for da versão 0x3e007 em diante, e um save anterior a 0x3e009 traz dois prêmios de enchimento antes de cada par, lidos e descartados', 'creates the eleven awards: player, goalkeeper, defender, midfielder and attacker of the year, and in each division the team of the week and the manager and player of the month (April to October); the month awards come from the file only when the save is version 0x3e007 or later, and a save before 0x3e009 holds two placeholder awards before each pair, read and discarded'), ('norway_awards_daily_update', 'NorwayAwards::daily_update', '0x7942c0', 'award/norway_awards.cpp', 'thiscall, ret 4', 'em 20 de novembro, jogador, goleiro, defensor, meio-campista e atacante do ano pelos três melhores das notas do ano por posição; no dia do fim da temporada, os quatro prêmios do mês passam ao ano seguinte; depois, todo dia, a atualização da base', 'on 20 November, player, goalkeeper, defender, midfielder and attacker of the year from the year ratings top three by position; on the season end day, the four month awards move on to the next year; then, every day, the base daily update')]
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
fazer(N, 4359, 4359 + len(R), 'os prêmios da Noruega', 'the Norwegian awards',
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, d, _ in R],
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, _, d in R],
      M, ME, [(a, g) for a, g, *_ in R], "'posicao_no_conteiner': 'position_in_container',", secao=('Simulação', 'Simulation'))
leia(N, 'os prêmios da Noruega', 'the Norwegian awards', [(a, e, f + ', ' + c, dp, de) for a, _, e, f, c, dp, de in R], tot, ac, lac_pt, lac_en,
     campos=[], interessa=[])
