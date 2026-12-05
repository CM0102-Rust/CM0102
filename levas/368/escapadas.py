# As escapadas da 368a leva (copas e ligas da Irlanda e da Irlanda do Norte; carreira ENG IRL NIR ate 2002-08-01,
# parada em 2002-212). Os ramos citados sao os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-08-01 (parada em 2002-212), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-08-01 (stopped at 2002-212), the comparison to 2001-08-20 and the Portuguese load saw no difference.'

# O motivo comum das duas de premio (o mesmo das copas escocesas e galesas da 367).
_FUNDO_PT = (
    'set_up_prize_rounds grava o fundo (cup::PRIZE_FUND) e monta a tabela de rodadas; o fundo so e lido ao pagar o '
    'premio de uma rodada sem premio proprio (Cup::pay_round_prize_money 0x522240). As chamadas sao as da virada, no '
    'verao de 2002 [inferencia: mwa_1/mwa_6 "turnover" 1 vez], e a 1a rodada da edicao 2002/03 e jogada depois da '
    'parada. A comparacao (compare_set_up_prize_rounds, lado a lado, confere o fundo) so rodaria na virada, depois de '
    '2001-08-20; a carga do save nao chama set_up_rounds.')
_FUNDO_EN = (
    'set_up_prize_rounds writes the fund (cup::PRIZE_FUND) and builds the round table; the fund is only read when paying '
    'a round with no prize of its own (Cup::pay_round_prize_money 0x522240). The calls are the turnover\'s, in the summer '
    'of 2002 [inference: mwa_1/mwa_6 "turnover" once], and the first round of the 2002/03 edition is played after the '
    'stop. The comparison (compare_set_up_prize_rounds, side by side, checks the fund) would only run at the turnover, '
    'after 2001-08-20; the save load does not call set_up_rounds.')

ESCAPADAS = {
    'cx02_9_premio_copa_irlanda': (
        'LACUNA MEDIDA. IreChalCup::set_up_rounds (0x634c10, "cx02_9 irish challenge cup rounds" 2) passa o fundo de '
        '100.000 para 200.000. ' + _FUNDO_PT + _PT,
        'MEASURED GAP. IreChalCup::set_up_rounds (0x634c10, "cx02_9 irish challenge cup rounds" 2) raises the fund from '
        '100,000 to 200,000. ' + _FUNDO_EN + _EN),
    'cx02_9_premio_irlanda_do_norte': (
        'LACUNA MEDIDA. NirCup::set_up_rounds (0x78afe0, "cx02_9 northern irish cup rounds" 1) da a Copa da Irlanda do '
        'Norte um fundo de 50.000 em vez de 0. ' + _FUNDO_PT + _PT,
        'MEASURED GAP. NirCup::set_up_rounds (0x78afe0, "cx02_9 northern irish cup rounds" 1) gives the Northern Irish '
        'Cup a 50,000 fund instead of 0. ' + _FUNDO_EN + _EN),
    'cx02_10_sem_link_do_clube': (
        'LACUNA MEDIDA. group_cup_fate_news_text (ire_lge_cup) deixa de por o link do clube no texto "{clube} through to '
        'the next round". O ramo ("cx02_10 group cup through to the next round") nao roda na base (0 vezes): o jogo '
        'nunca pede o texto do destino de um clube classificado nos grupos sem objeto de noticia ate a parada. Sem '
        'chamada, nem a carreira, nem a comparacao (o comparador do texto), nem a carga veem a mutacao.' + _PT,
        'MEASURED GAP. group_cup_fate_news_text (ire_lge_cup) no longer adds the club link to the "{club} through to the '
        'next round" text. The branch ("cx02_10 group cup through to the next round") does not run in the base (0 '
        'times): the game never asks for the fate text of a club through from the groups with no news object before '
        'the stop. With no call, neither the career, the comparison (the text comparer) nor the load sees the mutation.'
        + _EN),
    'cx02_11_irlanda_segundo_10': (
        'LACUNA MEDIDA. IRISH_LEAGUE_CUP_PROGRESS grava 10 em vez de 9 no codigo atual do 2o lugar de grupo da Copa da '
        'Liga Irlandesa ("cx02_11 group cup progress in the groups" 256). Esses bytes de posicao (atual, melhor, pior) '
        'da comp_stats da copa so sao lidos por telas e decisoes de liga; o leitor da copa, '
        'Comp::is_club_still_in_contention (0x48f150, melhor == pior != 0), olha o melhor e o pior, que a mutacao nao '
        'muda. O banco da carreira nao hasheia a comp_stats da copa [inferencia, pelo game_blocks do simulation.rs], e '
        'os grupos comecam depois de 2001-08-20 [inferencia], fora da comparacao; a carga e antes de qualquer jogo.' + _PT,
        'MEASURED GAP. IRISH_LEAGUE_CUP_PROGRESS writes 10 instead of 9 in the current code of an Irish League Cup '
        'group\'s 2nd place ("cx02_11 group cup progress in the groups" 256). These position bytes (current, best, '
        'worst) of the cup\'s comp_stats are only read by screens and league decisions; the cup\'s reader, '
        'Comp::is_club_still_in_contention (0x48f150, best == worst != 0), looks at the best and worst codes, which the '
        'mutation does not change. The career bank does not hash the cup\'s comp_stats [inference, from game_blocks in '
        'simulation.rs], and the groups start after 2001-08-20 [inference], outside the comparison; the load is before '
        'any match.' + _EN),
}
