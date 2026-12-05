# As escapadas da 370a leva (carreira ENG ate 2002-06-01, parada em 2002-151). Os ramos citados sao os da linha
# "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-06-01 (parada em 2002-151), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-06-01 (stopped at 2002-151), the comparison to 2001-08-20 and the Portuguese load saw no difference.'

# O motivo comum: a noticia do jogo dos reservas so vai para o tecnico humano e so muda o texto.
_NOTICIA_PT = (
    'A noticia do resultado dos reservas (RESERVE_RESULT_NEWS) so e mandada ao tecnico humano do clube ou do time '
    'ligado ("rx11b_2 reserve result news" 8 na carreira) e o que a mutacao muda so aparece no texto (a manchete e o '
    'corpo, reserve_result_news_text); nem a impressao, nem as partidas, nem o banco da carreira hasheiam a caixa de '
    'noticias [inferencia, pelo simulation.rs]. Os comparadores (compare_reserve_comp_add_result confere o tipo e os '
    'slots de cada noticia; compare_reserve_result_news_text, o texto) acusariam, mas o primeiro jogo dos reservas do '
    'clube humano e depois de 2001-08-20 [inferencia: a temporada dos reservas comeca no fim de agosto], fora da '
    'comparacao, e a carga em ferias e antes de qualquer jogo.')
_NOTICIA_EN = (
    'The reserve result news (RESERVE_RESULT_NEWS) only goes to the human manager of the club or of its linked team '
    '("rx11b_2 reserve result news" 8 in the career), and what the mutation changes only shows in the text (the headline '
    'and body, reserve_result_news_text); neither the career\'s fingerprint, matches nor bank hash the news inbox '
    '[inference, from simulation.rs]. The comparers (compare_reserve_comp_add_result checks each item\'s type and slots; '
    'compare_reserve_result_news_text, the text) would catch it, but the human club\'s first reserve match is after '
    '2001-08-20 [inference: the reserve season starts at the end of August], outside the comparison, and the holiday '
    'load is before any match.')

ESCAPADAS = {
    'rx11b_2_marca_do_outro_lado': (
        'LACUNA MEDIDA. reserve_result_news (record_utils) grava o slot da marca do outro lado invertido (marca == 0 em '
        'vez de != 0): o texto chamaria o adversario pelo nome do time principal, ou deixaria de chamar. ' + _NOTICIA_PT + _PT,
        'MEASURED GAP. reserve_result_news (record_utils) writes the other side\'s mark slot inverted: the text would call '
        'the opponent by its first team\'s name, or stop doing so. ' + _NOTICIA_EN + _EN),
    'rx11b_2_manchete_trocada': (
        'LACUNA MEDIDA. reserve_result_news_text (0x7e7280, "rx11b_2 reserve result headline" 64) troca as manchetes de '
        'empate e derrota ("<clube> draw" e "<clube> lose"). ' + _NOTICIA_PT + _PT,
        'MEASURED GAP. reserve_result_news_text (0x7e7280, "rx11b_2 reserve result headline" 64) swaps the draw and defeat '
        'headlines ("<club> draw" and "<club> lose"). ' + _NOTICIA_EN + _EN),
}
