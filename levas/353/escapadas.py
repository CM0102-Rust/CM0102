# As escapadas da 353a leva (carreira com a Inglaterra ate 2002-06-01; confirmacao comparando ate 2001-08-20 e a carga
# do save de ferias em portugues). Em todas, o ramo rodou na base, mas o efeito nao chegou ao que a carreira de teste
# mede (sorteios, pessoas, memoria do dia, partidas e banco).

_PT = ' A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'

ESCAPADAS = {
    'sxA_1_friendly_refused': (
        'LACUNA MEDIDA. A resposta automatica ao amistoso grava "recusado" (4) em vez de "aceito" (1): na carreira de '
        'teste o pedido respondido assim nao chega a virar jogo marcado antes de ser apagado.' + _PT,
        'MEASURED GAP. The automatic friendly reply stores "refused" (4) instead of "accepted" (1): in the test career '
        'the request answered this way does not become a scheduled match before it is cleared.' + _EN),
    'sx09c_7_reason_kept': (
        'LACUNA MEDIDA. O motivo da multa fica 1 em vez de 5 (ausencia sem permissao): o motivo so vai para o registro da '
        'multa e para o texto da noticia, que a carreira nao le de volta.' + _PT,
        'MEASURED GAP. The fine reason stays 1 instead of 5 (absent without leave): the reason only goes to the fine '
        'record and to the news text, which the career does not read back.' + _EN),
    'sx21_34_venda_dobrada': (
        'LACUNA MEDIDA. A porcentagem de revenda dobrada no total da proposta: o total so entra na avaliacao da proposta, '
        'e nas propostas da carreira de teste a decisao nao muda.' + _PT,
        'MEASURED GAP. The sell-on share doubled in the bid total: the total only goes into the bid assessment, and in '
        'the test career\'s bids the decision does not change.' + _EN),
    'sx20_5_valores_humanos': (
        'LACUNA MEDIDA. A lista de alvos de um clube do computador refeita como se fosse de um clube humano: a marca so '
        'muda o filtro de quem entra na lista, e os alvos que saem sao os mesmos na carreira de teste.' + _PT,
        'MEASURED GAP. A computer club\'s shortlist rebuilt as if it were a human club\'s: the mark only changes the '
        'filter of who goes in, and the targets that come out are the same in the test career.' + _EN),
    'sx09c_8_awol_unfair': (
        'LACUNA MEDIDA. A ausencia sem permissao faz a multa ser injusta: o veredito so pesa quando o jogador recorre, e '
        'nenhum recurso desse tipo acontece na carreira de teste.' + _PT,
        'MEASURED GAP. Absence without leave makes the fine unfair: the verdict only matters when the player appeals, '
        'and no such appeal happens in the test career.' + _EN),
    'sx21_33_clausulas_negativas': (
        'LACUNA MEDIDA. Uma clausula negativa conta no total das clausulas: nas propostas da carreira de teste as '
        'clausulas nunca sao negativas.' + _PT,
        'MEASURED GAP. A negative clause counts in the clause total: in the test career\'s bids the clauses are never '
        'negative.' + _EN),
    'sx20_6_so_cargo_12': (
        'LACUNA MEDIDA. Os registros dos tecnicos montados sem o cargo 5: na base da carreira de teste os tecnicos tem o '
        'cargo 12, e o 5 nao aparece.' + _PT,
        'MEASURED GAP. The manager records built without job 5: in the test career\'s database the managers have job 12, '
        'and job 5 does not show up.' + _EN),
    'sx09c_7_staff_confidence': (
        'LACUNA MEDIDA. A confianca da comissao tecnica sobe 250 em vez de cair 250 com a multa: essa confianca nao e '
        'lida por nada que a carreira de teste alcance ate 2002-06-01.' + _PT,
        'MEASURED GAP. The staff confidence rises by 250 instead of falling by 250 with the fine: that confidence is not '
        'read by anything the test career reaches by 2002-06-01.' + _EN),
    'sx21_35_famoso_5000': (
        'LACUNA MEDIDA. O jogador fica sabendo da proposta com reputacao acima de 5000 em vez de 7000 (e um sorteio de '
        '1 em 20): na carreira de teste o sorteio nao cai em nenhum jogador entre as duas faixas.' + _PT,
        'MEASURED GAP. The player hears of the bid with a reputation above 5000 instead of 7000 (and a 1 in 20 draw): in '
        'the test career the draw never falls on a player between the two thresholds.' + _EN),
}  # nome: (explicacao pt, explicacao en)
