"""Documentacao da 350a leva. Uso: python docs.py"""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'engenharia-reversa'))
from gen_docs import fazer, leia, cadeia, prova_save, resultado_pt_en

N = 350
R = [('korea_awards_construct', 'KoreaAwards::KoreaAwards', '0x66e030', 'award/korea_awards.cpp', 'thiscall, ret 4', 'monta os prêmios da Coreia do Sul: a base com a tabela virtual da classe, a Coreia do Sul, o id 0x1d e o tipo 1; com arquivo, os salvos; senão as notas do mês (sem memória, a caixa de erro e nenhum prêmio) e os sete prêmios', 'builds the South Korean awards: the base with the class vtable, South Korea, id 0x1d and type 1; with a file, the saved ones; otherwise the month ratings (out of memory, the error box and no awards) and the seven awards'), ('korea_awards_init', 'KoreaAwards::init_awards', '0x66e170', 'award/korea_awards.cpp', 'thiscall, ret 4', 'cria os sete prêmios coreanos, sem competição: a seleção do ano, o jogador do mês (de março a novembro), técnico, jogador, artilheiro, jovem e o de mais assistências do ano; artilheiro e assistências só vêm do arquivo se o save for da versão 0x3e047 em diante', 'creates the seven Korean awards, with no competition: the best 11 of the year, the player of the month (March to November), manager, player, top goalscorer, young player and most assisted player of the year; top goalscorer and assists come from the file only when the save is version 0x3e047 or later'), ('korea_awards_daily_update', 'KoreaAwards::daily_update', '0x66e4d0', 'award/korea_awards.cpp', 'thiscall, ret 4', 'em 26 de novembro, o técnico do ano da K-League, jogador, jovem, artilheiro e o de mais assistências do ano pelos três melhores das notas do ano, e a seleção do ano pela equipe da temporada; no dia do fim da temporada, o prêmio do mês passa à temporada seguinte; depois, todo dia, a atualização da base', 'on 26 November, the K-League manager of the year, player, young player, top goalscorer and most assisted player of the year from the year ratings top three, and the best 11 from the team of the season; on the season end day, the month award moves on; then, every day, the base daily update'), ('korea_awards_on_month_change', 'KoreaAwards::on_month_change', '0x66e610', 'award/korea_awards.cpp', 'thiscall', 'na virada do mês, o jogador do mês coreano pelas notas do mês, sem limite de idade', 'at the turn of the month, the Korean player of the month from the month ratings, with no age limit')]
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
fazer(N, 4343, 4343 + len(R), 'os prêmios da Coreia do Sul; o jogador do mês da Coreia do Sul', 'the South Korean awards; the South Korean player of the month',
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, d, _ in R],
      [f"| `{a}()` | {e} | {c} | {f}: {d} |" for a, _, e, f, c, _, d in R],
      M, ME, [(a, g) for a, g, *_ in R], "'posicao_no_conteiner': 'position_in_container',", secao=('Simulação', 'Simulation'))
leia(N, 'os prêmios da Coreia do Sul; o jogador do mês da Coreia do Sul', 'the South Korean awards; the South Korean player of the month', [(a, e, f + ', ' + c, dp, de) for a, _, e, f, c, dp, de in R], tot, ac, lac_pt, lac_en,
     campos=[], interessa=[])
