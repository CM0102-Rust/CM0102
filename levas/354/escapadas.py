# As escapadas da 354a leva (carreira com ENG BEL HOL GER DEN ate 2002-08-01; confirmacao comparando ate 2001-08-20 e a
# carga do save de ferias em portugues).

_PT = ' A carreira ate 2002-08-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-08-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'

ESCAPADAS = {
    'sx18_13_pendente_hoje': (
        'LACUNA MEDIDA. A suspensao pelo vermelho na Copa da Belgica comeca hoje em vez do dia 15 (deste mes ou do '
        'seguinte): na carreira de teste o expulso nao tem jogo entre as duas datas, entao cumpre a mesma suspensao.' + _PT,
        'MEASURED GAP. The ban for a red card in the Belgian Cup starts today instead of on the 15th (of this month or the '
        'next): in the test career the player sent off has no match between the two dates, so he serves the same ban.' + _EN),
    'cx08_16_periodo_ida_e_volta': (
        'LACUNA MEDIDA. O estagio de periodo da liga belga montado com o argumento 2 em vez de 1: o argumento so muda um '
        'campo que a montagem dos jogos desse estagio nao le na carreira de teste.' + _PT,
        'MEASURED GAP. The Belgian league period stage built with argument 2 instead of 1: the argument only changes a '
        'field that the fixture building of that stage does not read in the test career.' + _EN),
    'sbD_7_status_do_rebaixado': (
        'LACUNA MEDIDA. O registro do rebaixamento na Segunda Divisao belga a partir da 2a linha em vez da 3a: o registro '
        'so vai para o historico dos tecnicos, que a carreira nao le de volta.' + _PT,
        'MEASURED GAP. The relegation record in the Belgian Second Division from row 2 instead of row 3: the record only '
        'goes to the managers\' history, which the career does not read back.' + _EN),
    'cx09_10_vencedor_nao_sobe': (
        'LACUNA MEDIDA. O registro do vencedor da Terceira Divisao belga com o estagio 0xfe em vez de 0: o registro so vai '
        'para o historico dos tecnicos, que a carreira nao le de volta.' + _PT,
        'MEASURED GAP. The Belgian Third Division winner\'s record with stage 0xfe instead of 0: the record only goes to '
        'the managers\' history, which the career does not read back.' + _EN),
    'cx09_12_tabela_invertida': (
        'LACUNA MEDIDA. Os clubes da Terceira Divisao belga postos na tabela em ordem invertida (linha 15 - k): antes do '
        'primeiro uso a tabela e reordenada pela classificacao, e a ordem das linhas na montagem nao chega ao resultado.' + _PT,
        'MEASURED GAP. The Belgian Third Division clubs put in the table in reverse order (row 15 - k): before its first use '
        'the table is sorted by the standings, and the row order at build time does not reach the result.' + _EN),
    'rx12_10_belgica_sem_terceira': (
        'LACUNA MEDIDA. A equipe da semana belga sem a terceira divisao: o premio so vai para o registro dos premios, que a '
        'carreira nao le de volta.' + _PT,
        'MEASURED GAP. The Belgian team of the week without the third division: the award only goes to the awards record, '
        'which the career does not read back.' + _EN),
    'rx12_10_dinamarca_sem_primeira': (
        'LACUNA MEDIDA. A equipe da semana dinamarquesa sem a primeira divisao: o premio so vai para o registro dos '
        'premios, que a carreira nao le de volta.' + _PT,
        'MEASURED GAP. The Danish team of the week without the first division: the award only goes to the awards record, '
        'which the career does not read back.' + _EN),
    'rx12_10_holanda_sem_segunda': (
        'LACUNA MEDIDA. A equipe da semana holandesa sem a segunda divisao: o premio so vai para o registro dos premios, '
        'que a carreira nao le de volta.' + _PT,
        'MEASURED GAP. The Dutch team of the week without the second division: the award only goes to the awards record, '
        'which the career does not read back.' + _EN),
}  # nome: (explicacao pt, explicacao en)
