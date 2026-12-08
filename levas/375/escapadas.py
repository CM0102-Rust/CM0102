# As escapadas da 375a leva (carreira ENG SWE FIN NOR POR SCO WAL IRL NIR ESP ate 2002-09-01, base NORMAL, parada em
# 2002-243). Os ramos citados sao os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-09-01 (parada em 2002-243), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-09-01 (stopped at 2002-243), the comparison to 2001-08-20 and the Portuguese load saw no difference.'

ESCAPADAS = {
    'cx10_12_vaga_nao_toma_de_outra_divisao': (
        'LACUNA MEDIDA. No sorteio irlandes, uma vaga ja ocupada ("cx10_12 irish draw slot taken" 8) deixa de ser liberada '
        'quando o clube que a ocupa e de outra divisao. Nas 8 vezes da carreira a vaga e de um clube desta divisao '
        '[inferencia: a impressao, as partidas e o banco sairam iguais]. Na cadeia, a comparacao dessa mutacao parou "fora do '
        'item" numa divergencia de write_loan_offer_news_text que nao se repetiu: refeita sozinha (levas/375/'
        'reconfirmacao_vaga.txt, ate 2001-08-20) deu 0 divergencias.' + _PT,
        'MEASURED GAP. In the Irish draw, a slot already taken ("cx10_12 irish draw slot taken" 8) is no longer freed when '
        'the club holding it is from another division. In the career\'s 8 times the slot is a club of this division '
        '[inference: the fingerprint, matches and bank came out equal]. In the chain this mutation\'s comparison stopped '
        '"outside the item" on a write_loan_offer_news_text divergence that did not repeat: rerun alone (levas/375/'
        'reconfirmacao_vaga.txt, to 2001-08-20) it gave 0 divergences.' + _EN),
    'sbG_3_sul_ate_56': (
        'LACUNA MEDIDA. swe_prm_region_fit_score (0x891370, "sbG_3 swedish region score" 128) da 100 ao Sul de Gotaland '
        'abaixo da latitude 56 em vez de 54. A nota so ordena a escolha das secoes da 2a divisao sueca ("sbG_3 swedish '
        'sections dealt" 1), e os clubes do extremo sul (Escania, 55-56) ficam no Sul com 100 ou com 70/80 '
        '[inferencia: as secoes sairam as mesmas, pela impressao e pelo banco iguais].' + _PT,
        'MEASURED GAP. swe_prm_region_fit_score (0x891370, "sbG_3 swedish region score" 128) gives South Gotaland 100 below '
        'latitude 56 instead of 54. The score only orders the choice of the Swedish Second Division sections ("sbG_3 swedish '
        'sections dealt" 1), and the far south clubs (Scania, 55-56) go to the South with 100 or with 70/80 [inference: the '
        'sections came out the same, by the equal fingerprint and bank].' + _EN),
    'sx21_28_comprador_motivo': (
        'LACUNA MEDIDA. portugal_rules_can_make_offer devolve o motivo 0x14 em vez de 0x15 quando o comprador passaria do '
        'limite de nao comunitarios ("sx21_28 portugal buyer over the non-EU limit" 64). A recusa (0) e a mesma; o codigo '
        'do motivo so vai para a mensagem da recusa ao tecnico humano e a carreira de ferias nao tem tecnico humano '
        'fazendo ofertas [inferencia].' + _PT,
        'MEASURED GAP. portugal_rules_can_make_offer returns reason 0x14 instead of 0x15 when the buyer would go over the '
        'non-EU limit ("sx21_28 portugal buyer over the non-EU limit" 64). The refusal (0) is the same; the reason code only '
        'goes into the refusal message to a human manager, and the holiday career has no human manager making offers '
        '[inference].' + _EN),
}
