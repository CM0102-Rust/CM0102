# As escapadas da 369a leva (carreira ENG BEL HOL GER DEN ate 2002-08-01, parada em 2002-212). Os ramos citados sao
# os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-08-01 (parada em 2002-212), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-08-01 (stopped at 2002-212), the comparison to 2001-08-20 and the Portuguese load saw no difference.'

ESCAPADAS = {
    'cx02_8_dinamarca_5_reservas': (
        'LACUNA MEDIDA. DenCup::set_up_rounds (0x5516b0, "cx02_8 danish cup rounds" 1) passa os reservas relacionados da '
        'Copa da Dinamarca de 4 para 5. A unica chamada e a da virada, no verao de 2002 [inferencia: a criacao do jogo nao '
        'passa por set_up_rounds, como nas copas britanicas da 367]; o numero so e lido na escalacao das partidas da copa '
        '2002/03, depois da parada. A comparacao (compare_set_up_prize_rounds confere SUBSTITUTES_NAMED) so rodaria na '
        'virada, depois de 2001-08-20; a carga do save nao chama set_up_rounds.' + _PT,
        'MEASURED GAP. DenCup::set_up_rounds (0x5516b0, "cx02_8 danish cup rounds" 1) raises the Danish Cup\'s named '
        'substitutes from 4 to 5. The only call is the turnover\'s, in the summer of 2002 [inference: game creation does not '
        'go through set_up_rounds, as in the British cups of batch 367]; the number is only read when picking the squads of '
        'the 2002/03 cup matches, after the stop. The comparison (compare_set_up_prize_rounds checks SUBSTITUTES_NAMED) '
        'would only run at the turnover, after 2001-08-20; the save load does not call set_up_rounds.' + _EN),
    'cx08_14_copa_sorteio': (
        'LACUNA MEDIDA. BEL_SECOND_PLAYOFF_CUP_ROUNDS antecipa o sorteio da 1a rodada da copa de repescagem da 2a divisao '
        'belga (fase 4) de 8 para 1 de abril. bel_second_create_schedule roda 2 vezes na base ("cx08_14 belgian second '
        'schedule" 2): a temporada e a fase seguinte ("mwc_24 belgian second division next stage" 1), a de grupos (3) '
        '[inferencia: uma so passagem de fase]; a fase 4, a unica que le essa tabela, nao e montada ate a parada. Sem '
        'leitura, nem a carreira, nem a comparacao (compare_staged_schedule), nem a carga veem a mutacao.' + _PT,
        'MEASURED GAP. BEL_SECOND_PLAYOFF_CUP_ROUNDS moves the draw of the first round of the Belgian Second Division '
        'play-off cup (stage 4) from 8 to 1 April. bel_second_create_schedule runs twice in the base ("cx08_14 belgian '
        'second schedule" 2): the season and the next stage ("mwc_24 belgian second division next stage" 1), the group one '
        '(3) [inference: a single stage advance]; stage 4, the only one that reads this table, is not built before the '
        'stop. With no read, neither the career, the comparison (compare_staged_schedule) nor the load sees the mutation.'
        + _EN),
    'sbE_3_linha_do_sul': (
        'LACUNA MEDIDA. ger_first_split_regional_north_south (0x5dbbd0, "sbE_3 german regional split" 1) sobe a linha '
        'do sul 1 grau por passada em vez de 0,278. A divisao roda uma vez, na virada [inferencia]; o resultado sao as '
        'secoes norte/sul (club::RESERVE_DIVISION) dos 36 clubes, e o banco da carreira, que hasheia os registros dos '
        'clubes [inferencia, pelo game_blocks do simulation.rs], saiu igual: a divisao deu as mesmas secoes [inferencia: as '
        'passadas que devolvem as secoes antigas desfazem a diferenca]. A comparacao (lado a lado sobre RESERVE_DIVISION) '
        'so veria a virada, depois de 2001-08-20; a carga do save nao chama a divisao.' + _PT,
        'MEASURED GAP. ger_first_split_regional_north_south (0x5dbbd0, "sbE_3 german regional split" 1) moves the south '
        'line up 1 degree a pass instead of 0.278. The split runs once, at the turnover [inference]; its result is the '
        'north/south sections (club::RESERVE_DIVISION) of the 36 clubs, and the career bank, which hashes the club records '
        '[inference, from game_blocks in simulation.rs], came out equal: the split gave the same sections [inference: the '
        'passes that give back the old sections undo the difference]. The comparison (side by side over RESERVE_DIVISION) '
        'would only see the turnover, after 2001-08-20; the save load does not call the split.' + _EN),
}
