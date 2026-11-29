# As escapadas da 341a leva (a rodada das eliminatorias da Copa de 2006 e o que roda de 2003 a 2005, ENG ate
# 2005-12-31). A confirmacao comparando da cadeia vai ate 2001-08-20, antes dessas campanhas; a comparacao que as
# alcanca e o jogo real ate 2005-12-31 (levas/341/jogo_real_longo.txt), sem mutacao. Ficam para uma comparacao longa com
# mutacao ate 2005, ou para a auditoria.

_PT = (' A mutacao roda so nas campanhas de 2003 a 2005: a carreira ate 2005-12-31 terminou igual e a confirmacao '
       'comparando (ate 2001-08-20) nao chega la.')
_EN = (' The mutation only runs in the 2003 to 2005 campaigns: the career to 2005-12-31 ended equal and the comparing '
       'confirmation (to 2001-08-20) does not reach them.')

ESCAPADAS = {
    'cx16_11_repescagem_so_na_propria_fase': (
        'EM CONFIRMACAO. A eliminatoria europeia so monta a repescagem quando chega a fase dela, e nao tambem quando '
        'chega a fase dos segundos colocados: so pesa quando as duas fases sao diferentes.' + _PT,
        'BEING CONFIRMED. The European qualifying only builds the play-off when its own stage comes, and no longer also '
        'when the runners-up stage comes: it only matters when the two stages differ.' + _EN),
    'cx16_7_europa_segundo_19': (
        'EM CONFIRMACAO. O codigo de progresso dos grupos europeus usa a faixa 0x13 em vez de 0x10 para a posicao atual e '
        'a pior: so muda a posicao gravada nas estatisticas da selecao.' + _PT,
        'BEING CONFIRMED. The European groups\' progress code uses band 0x13 instead of 0x10 for the current and worst '
        'positions: it only changes the position stored in the national team\'s statistics.' + _EN),
    'rx09_19_vencedor_de_grupo_8': (
        'EM CONFIRMACAO. O codigo de progresso da primeira fase asiatica grava 8 em vez de 9 para o vencedor de grupo: so '
        'muda a posicao gravada nas estatisticas da selecao.' + _PT,
        'BEING CONFIRMED. The Asian first round progress code writes 8 instead of 9 for a group winner: it only changes '
        'the position stored in the national team\'s statistics.' + _EN),
    'rx11_2_africana_eliminada_segue': (
        'EM CONFIRMACAO. A selecao eliminada num grupo africano continua marcada na campanha: so pesa quando algo le '
        'essa marca depois da eliminacao.' + _PT,
        'BEING CONFIRMED. The nation knocked out of an African group stays marked in the campaign: it only matters when '
        'something reads that mark after the elimination.' + _EN),
    'cx16_7_concacaf_terceiro_10': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. As faixas de progresso dos grupos da Concacaf empurradas para baixo (a atual com piso 10). A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The CONCACAF group progress bands pushed down (the current one floored at 10). The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'cx16_8_europa_aberta_ate_13': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. A vaga europeia das eliminatorias aberta abaixo de 13 em vez de 12. A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The European qualifying place open below 13 instead of 12. The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'cx16_9_grupos_com_duas_isentas': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. Com duas isentas, dois grupos de seis em vez de tres. A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. With two exempt, two groups of six instead of three. The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'rx08_5_um_turno': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. O numero de jogos com um turno so em vez de ida e volta. A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The number of matches with a single round instead of home and away. The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'rx11_4_segundo_7': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. O codigo do segundo colocado dos cinco grupos de cinco trocado para 7. A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The runner-up code of the five groups of five changed to 7. The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'rx12_17_texto_trocado': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. O texto de classificacao para a repescagem trocado pelo da Copa do Mundo. A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The play-off qualification text swapped for the World Cup one. The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'cx17_2_eliminada_segue_convocada': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. A selecao eliminada continua na campanha (a competicao atual nao e limpa). A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The eliminated nation stays in the campaign (the current competition is not cleared). The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces.'),
    'cx17_5_terceiro_25': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. O terceiro de um grupo com o codigo do quarto. A carreira so com a Inglaterra ate 2005-12-31, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca: essa competicao nao muda o que a carreira so da Inglaterra produz.',
        "RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. A group's third place with the fourth's code. The England-only career to 2005-12-31, the comparison to 2001-08-20 and the Portuguese load saw no difference: that competition does not change what the England-only career produces."),
}  # nome: (explicacao pt, explicacao en)
