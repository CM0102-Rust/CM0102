# As escapadas da 376a leva (carreira ENG KOR ARG ITA FRA ESP AUS BRA JPN USA ate 2002-08-01, base NORMAL, parada em
# 2002-212). Os ramos citados sao os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-08-01 (parada em 2002-212), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-08-01 (stopped at 2002-212), the comparison to 2001-08-20 and the Portuguese load saw no difference.'

# O motivo comum das de premio (o mesmo das copas britanicas da 367 e irlandesas da 368).
_FUNDO_PT = (
    ' set_up_rounds so roda na virada, no verao de 2002, e o fundo (cup::PRIZE_FUND) so e lido ao pagar uma rodada sem '
    'premio proprio (Cup::pay_round_prize_money 0x522240) da edicao 2002/03, depois da parada. A comparacao '
    '(compare_set_up_prize_rounds, que confere o fundo) so rodaria na virada, depois de 2001-08-20; a carga do save nao '
    'chama set_up_rounds.')
_FUNDO_EN = (
    ' set_up_rounds only runs at the turnover, in the summer of 2002, and the fund (cup::PRIZE_FUND) is only read when '
    'paying a round with no prize of its own (Cup::pay_round_prize_money 0x522240) of the 2002/03 edition, after the '
    'stop. The comparison (compare_set_up_prize_rounds, which checks the fund) would only run at the turnover, after '
    '2001-08-20; the save load does not call set_up_rounds.')

ESCAPADAS = {
    'cx02_7_premio_imperador': (
        'LACUNA MEDIDA. A Copa do Imperador (Japao) passa o fundo de 7.000.000 para 1.000.000 ("cx02_7 emperor cup rounds" '
        '1).' + _FUNDO_PT + _PT,
        'MEASURED GAP. The Emperor\'s Cup (Japan) fund goes from 7,000,000 to 1,000,000 ("cx02_7 emperor cup rounds" 1).'
        + _FUNDO_EN + _EN),
    'cx02_6_premio_copa_da_liga_francesa': (
        'LACUNA MEDIDA. A Copa da Liga francesa passa o fundo de 500.000 para 600.000 ("cx02_6 french league cup rounds" '
        '1).' + _FUNDO_PT + _PT,
        'MEASURED GAP. The French League Cup fund goes from 500,000 to 600,000 ("cx02_6 french league cup rounds" 1).'
        + _FUNDO_EN + _EN),
    'cx03_13_premio_copas_asiaticas': (
        'LACUNA MEDIDA. AsiaCupWinner::set_up_rounds (0x40d800, Recopa asiatica e Campeonato Asiatico de Clubes) passa o '
        'fundo de 4.000.000 para 3.000.000. O ramo ("cx03_13 asian club cup rounds") nao roda na base (0 vezes): as copas '
        'asiaticas nao montam rodadas novas ate a parada. Sem chamada, nem a carreira, nem a comparacao, nem a carga veem '
        'a mutacao.' + _PT,
        'MEASURED GAP. AsiaCupWinner::set_up_rounds (0x40d800, the Asian Cup Winners\' Cup and Club Championship) moves the '
        'fund from 4,000,000 to 3,000,000. The branch ("cx03_13 asian club cup rounds") does not run in the base (0 '
        'times): the Asian cups build no new rounds before the stop. With no call, neither the career, the comparison nor '
        'the load sees the mutation.' + _EN),
    'cx03_13_supercopas_sem_premio': (
        'LACUNA MEDIDA. As supercopas que montam rodadas sem fundo ("cx03_13 cup rounds without a prize fund" 8) passam a '
        'gravar o fundo 0 explicitamente. O fundo dessas copas ja e 0 (o construtor zera o objeto e set_up_rounds nao o '
        'grava) [inferencia: a impressao e o banco sairam iguais], entao a gravacao nao muda nada.' + _PT,
        'MEASURED GAP. The super cups that build rounds without a fund ("cx03_13 cup rounds without a prize fund" 8) now '
        'write a 0 fund explicitly. Their fund is already 0 (the constructor zeroes the object and set_up_rounds does not '
        'write it) [inference: the fingerprint and bank came out equal], so the write changes nothing.' + _EN),
    'sx21_15_coreia_todos_jogam': (
        'LACUNA MEDIDA. KOREA_RULES::get_ineligibility_code (0x66e770, "sx21_15 korea eligibility" 32768) passa a devolver 0 '
        '(pode jogar) em vez do codigo da regra base. A carreira e a comparacao sairam iguais: nas chamadas da carreira a '
        'regra base deu 0 a todos [inferencia: nenhum jogador suspenso, lesionado ou sem registro foi escalado no Coreano '
        'ate a parada; a escalacao da IA ja filtra esses casos antes de perguntar].' + _PT,
        'MEASURED GAP. KOREA_RULES::get_ineligibility_code (0x66e770, "sx21_15 korea eligibility" 32768) now returns 0 (may '
        'play) instead of the base rule\'s code. The career and the comparison came out equal: in the career\'s calls the '
        'base rule gave 0 to everyone [inference: no suspended, injured or unregistered player was picked in Korea before '
        'the stop; the AI selection already filters those before asking].' + _EN),
    'cx02_23_modelo_segunda_fase': (
        'LACUNA MEDIDA. KorLeagueCup::build_fate_news_text (0x66c650) troca o modelo do texto de passagem de fase. O texto do '
        'destino de um clube so e montado quando o jogo pede a noticia dele, e nenhum clube da Copa da Liga coreana tem '
        'tecnico humano: o ramo de grupo ("cx02_10 group cup through to the next round") nao roda na base. Sem chamada, nem '
        'a carreira, nem o comparador do texto, nem a carga veem a mutacao.' + _PT,
        'MEASURED GAP. KorLeagueCup::build_fate_news_text (0x66c650) swaps the template of the next-stage text. A club\'s '
        'fate text is only built when the game asks for its news, and no Korean League Cup club has a human manager: the '
        'group branch ("cx02_10 group cup through to the next round") does not run in the base. With no call, neither the '
        'career, the text comparer nor the load sees the mutation.' + _EN),
}
