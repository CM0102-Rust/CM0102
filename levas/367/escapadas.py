# As escapadas da 367a leva (copas e ligas da Escocia e do Pais de Gales; carreira ENG SCO WAL ate 2002-08-01,
# parada em 2002-212). Os ramos citados sao os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-08-01 (parada em 2002-212), a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-08-01 (stopped at 2002-212), the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'

# O motivo comum das duas de premio: set_up_rounds so roda na virada de 2002 e o fundo novo so seria pago em 2002/03.
_FUNDO_PT = (
    'set_up_prize_rounds grava o fundo (cup::PRIZE_FUND) e monta a tabela de rodadas; so e chamada na virada '
    '(start_new_cup_season, "mwb_4 ... turnover" 1 vez), no verao de 2002; na criacao do jogo o construtor '
    '(construct_british_cup) grava o fundo direto. O fundo e lido por round_prizes (Cup::pay_round_prize_money '
    '0x522240), pois as rodadas tem premio do vencedor -1, mas a 1a rodada da edicao 2002/03 e jogada depois da parada '
    '(2002-212). A comparacao (compare_set_up_prize_rounds, lado a lado, confere o fundo) so rodaria na virada, depois '
    'de 2001-08-20; a carga do save nao chama set_up_rounds.')
_FUNDO_EN = (
    'set_up_prize_rounds writes the fund (cup::PRIZE_FUND) and builds the round table; it is only called at the turnover '
    '(start_new_cup_season, "mwb_4 ... turnover" once), in the summer of 2002; at game creation the constructor '
    '(construct_british_cup) writes the fund directly. The fund is read by round_prizes (Cup::pay_round_prize_money '
    '0x522240), since the rounds have a -1 winner prize, but the first round of the 2002/03 edition is played after the '
    'stop (2002-212). The comparison (compare_set_up_prize_rounds, side by side, checks the fund) would only run at the '
    'turnover, after 2001-08-20; the save load does not call set_up_rounds.')

# O motivo comum das duas de codigo de progresso nos grupos das copas galesas.
_CODIGO_PT = (
    'store_club_progress so grava os tres bytes de posicao (atual, melhor, pior) da entrada do clube na estatistica da '
    'copa (comp_stats). Os leitores desses bytes sao as telas e decisoes de liga (comp_util, manager_manager, '
    'stadium); o unico que olha a copa, Comp::is_club_still_in_contention (0x48f150, melhor == pior != 0), nao muda: '
    'os codigos mutados nunca igualam o outro extremo [inferencia]. O banco da carreira hasheia os blocos do banco de '
    'dados e os ponteiros 0xae2300.., nao a comp_stats da copa [inferencia, pelo game_blocks do simulation.rs]. O '
    'comparador (compare_club_progress, lado a lado) acusaria, mas os grupos galeses comecam depois de 2001-08-20 '
    '[inferencia], e a carga em ferias e antes de qualquer jogo.')
_CODIGO_EN = (
    'store_club_progress only writes the three position bytes (current, best, worst) of the club\'s entry in the cup '
    'statistics (comp_stats). The readers of these bytes are screens and league decisions (comp_util, manager_manager, '
    'stadium); the only one that looks at the cup, Comp::is_club_still_in_contention (0x48f150, best == worst != 0), does '
    'not change: the mutated codes never equal the other end [inference]. The career bank hashes the database blocks and '
    'the 0xae2300.. pointers, not the cup\'s comp_stats [inference, from game_blocks in simulation.rs]. The comparer '
    '(compare_club_progress, side by side) would catch it, but the Welsh groups start after 2001-08-20 [inference], and '
    'the holiday load is before any match.')

ESCAPADAS = {
    'cx03_8_premio_challenge_cup': (
        'LACUNA MEDIDA. ScoChalCup::set_up_rounds (0x7ed2e0, "cx03_8 cup rounds with a 200,000 prize fund" 1) passa o '
        'fundo da Challenge Cup de 200.000 para 300.000. ' + _FUNDO_PT + ' A Challenge Cup 2002/03 abre em 10/08 '
        '(CHALLENGE_CUP_ROUNDS, rodada 1).' + _PT,
        'MEASURED GAP. ScoChalCup::set_up_rounds (0x7ed2e0, "cx03_8 cup rounds with a 200,000 prize fund" 1) raises the '
        'Challenge Cup fund from 200,000 to 300,000. ' + _FUNDO_EN + ' The 2002/03 Challenge Cup opens on 10 August '
        '(CHALLENGE_CUP_ROUNDS, round 1).' + _EN),
    'cx03_8_copa_de_gales_sem_premio': (
        'LACUNA MEDIDA. WelCup::set_up_rounds (0x924e00, "cx03_8 welsh cup rounds" 1) zera o fundo da Copa de Gales '
        '(50.000). ' + _FUNDO_PT + ' A Copa de Gales 2002/03 abre em outubro (WELSH_CUP_ROUNDS, rodada 1).' + _PT,
        'MEASURED GAP. WelCup::set_up_rounds (0x924e00, "cx03_8 welsh cup rounds" 1) zeroes the Welsh Cup fund '
        '(50,000). ' + _FUNDO_EN + ' The 2002/03 Welsh Cup opens in October (WELSH_CUP_ROUNDS, round 1).' + _EN),
    'cx03_9_terceiro_lugar_vale_cinco': (
        'LACUNA MEDIDA. WelLgeCup::set_club_progress (0x927760, "cx03_9 welsh league cup group progress" 128) grava 5 '
        'em vez de 9 no codigo atual e no melhor do 3o lugar do grupo. ' + _CODIGO_PT + ' Aqui o pior do 3o lugar e '
        'sempre 0xd, longe do 5.' + _PT,
        'MEASURED GAP. WelLgeCup::set_club_progress (0x927760, "cx03_9 welsh league cup group progress" 128) writes 5 '
        'instead of 9 in the current and best codes of the group\'s 3rd place. ' + _CODIGO_EN + ' Here the worst code '
        'of a 3rd place is always 0xd, far from 5.' + _EN),
    'cx03_10_premier_galesa_terceiro_vale_treze': (
        'LACUNA MEDIDA. WelPrmCup::set_club_progress (0x9290b0, "cx03_10 welsh premier cup group progress" 64) grava '
        '0xd em vez de 9 no pior codigo do 3o lugar do grupo. ' + _CODIGO_PT + ' Aqui o melhor vira 1 ou 9; so um '
        'melhor 0 (fora de 1..3) igualaria o 9 original.' + _PT,
        'MEASURED GAP. WelPrmCup::set_club_progress (0x9290b0, "cx03_10 welsh premier cup group progress" 64) writes '
        '0xd instead of 9 in the worst code of the group\'s 3rd place. ' + _CODIGO_EN + ' Here the best code becomes 1 '
        'or 9; only a best of 0 (outside 1..3) would equal the original 9.' + _EN),
    'sx19_12_virada_esquece': (
        'LACUNA MEDIDA. scotland_entry_new_season (rb_scotland_league, "sx19_12 scottish new season" 1) deixa de passar as '
        'suspensoes por pontos desta temporada para a anterior na virada. O byte (SCOTLAND_PAST_BANS) so e lido por '
        'scotland_points_bans ("sx19_11 scottish points ban" 32), que soma as duas temporadas passadas ao tamanho de cada '
        'nova suspensao; a virada escocesa e uma so, no verao de 2002, e a 1a suspensao por pontos de 2002/03 so viria '
        'depois da parada (2002-212) [inferencia: a temporada escocesa 2002/03 comeca em agosto]. A comparacao so veria a '
        'virada depois de 2001-08-20; a carga do save em ferias nao chama a virada.' + _PT,
        'MEASURED GAP. scotland_entry_new_season (rb_scotland_league, "sx19_12 scottish new season" 1) no longer moves this '
        'season\'s points bans back to last season at the turnover. The byte (SCOTLAND_PAST_BANS) is only read by '
        'scotland_points_bans ("sx19_11 scottish points ban" 32), which adds the two past seasons to each new ban\'s '
        'length; there is a single Scottish turnover, in the summer of 2002, and the first points ban of 2002/03 would only '
        'come after the stop (2002-212) [inference: the 2002/03 Scottish season starts in August]. The comparison would only '
        'see the turnover after 2001-08-20; the holiday save load does not call the turnover.' + _EN),
    'cx03_9_liga_galesa_mata_mata_na_fase_4': (
        'LACUNA MEDIDA. WelLgeCup::build_fate_news_text (0x9265e0) passa a tratar a fase 4 como mata-mata (em vez da 5). O '
        'ramo dos grupos com "{clube} through to quarter finals" ("cx03_9 welsh league cup through to quarter finals") e '
        'o do mata-mata nao rodam na base (0 vezes): a Copa da Liga Galesa 2001/02 tem os grupos ("mwb_19 welsh league cup '
        'group" 8) mas o jogo nunca pede o texto do destino de um clube dela ate a parada. Sem chamada, nem a carreira, nem '
        'a comparacao (compare_group_cup_fate_news), nem a carga veem a mutacao.' + _PT,
        'MEASURED GAP. WelLgeCup::build_fate_news_text (0x9265e0) treats stage 4 as the knockout (instead of 5). The group '
        'branch with "{club} through to quarter finals" ("cx03_9 welsh league cup through to quarter finals") and the '
        'knockout branch do not run in the base (0 times): the 2001/02 Welsh League Cup has its groups ("mwb_19 welsh league '
        'cup group" 8) but the game never asks for one of its clubs\' fate text before the stop. With no call, neither the '
        'career, the comparison (compare_group_cup_fate_news) nor the load sees the mutation.' + _EN),
    'cx03_9_premier_galesa_texto_das_semifinais': (
        'LACUNA MEDIDA. WelPrmCup::build_fate_news_text troca o texto "{clube} through to quarter finals" (0x9a7e9c) pelo '
        'de 0x9a7dac. O ramo ("cx03_9 welsh premier cup through to quarter finals") nao roda na base (0 vezes): o jogo nunca '
        'pede o texto do destino de um clube da Copa da Premier Galesa ate a parada. Sem chamada, nem a carreira, nem a '
        'comparacao, nem a carga veem a mutacao.' + _PT,
        'MEASURED GAP. WelPrmCup::build_fate_news_text swaps the "{club} through to quarter finals" text (0x9a7e9c) for the '
        'one at 0x9a7dac. The branch ("cx03_9 welsh premier cup through to quarter finals") does not run in the base (0 '
        'times): the game never asks for a Welsh Premier Cup club\'s fate text before the stop. With no call, neither the '
        'career, the comparison nor the load sees the mutation.' + _EN),
}
