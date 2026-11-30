# As escapadas da 356a leva (carreira com a Inglaterra ate 2002-06-01; confirmacao comparando ate 2001-08-20 e a carga
# do save de ferias em portugues).

_PT = ' A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'
_TXT_PT = (' O texto e as ligacoes da noticia so sao escritos no modo comparando, e a comparacao ate 2001-08-20 nao chega a '
           'esse evento; a carreira em modo Rust nao escreve textos.')
_TXT_EN = (' The news text and links are only written in comparison mode, and the comparison to 2001-08-20 does not reach '
           'that event; the Rust-mode career writes no texts.')

ESCAPADAS = {
    'cx01_2_premio_manchete_sem_ligacao': (
        'LACUNA MEDIDA. A manchete do premio em dinheiro de uma copa sem a ligacao do clube.' + _TXT_PT + _PT,
        'MEASURED GAP. A cup prize money headline without the club link.' + _TXT_EN + _EN),
    'cx01_2_destino_sem_ligacao': (
        'LACUNA MEDIDA. O texto do destino de um clube numa copa sai vazio para todo resultado ate 5 (nao so o amistoso '
        'com resultado 5).' + _TXT_PT + _PT,
        'MEASURED GAP. A club\'s cup fate text comes out empty for every outcome up to 5 (not only the friendly with '
        'outcome 5).' + _TXT_EN + _EN),
    'cx01_2_tv_ano_seguinte': (
        'LACUNA MEDIDA. A temporada no texto da transmissao pela TV com o ano seguinte.' + _TXT_PT + _PT,
        'MEASURED GAP. The season in the TV coverage text with the following year.' + _TXT_EN + _EN),
    'cx01_3_texto_tipo2_some': (
        'LACUNA MEDIDA. O texto da noticia do tipo 2 deixa de ser escrito (so o tipo 1).' + _TXT_PT + _PT,
        'MEASURED GAP. The type 2 news text is no longer written (only type 1).' + _TXT_EN + _EN),
    'cx01_3_envio_tipo_trocado': (
        'LACUNA MEDIDA. O tipo gravado na casa 4 da noticia trocado (3 - tipo): a casa so e lida ao escrever o texto.'
        + _TXT_PT + _PT,
        'MEASURED GAP. The type stored in the news item\'s slot 4 swapped (3 - type): the slot is only read when writing '
        'the text.' + _TXT_EN + _EN),
    'cx01_4_situacao_5_disputa': (
        'LACUNA MEDIDA. A situacao 5 deixa de dar 0 no codigo da noticia de uma copa: a carreira de teste nao passa por '
        'essa situacao ate 2002-06-01.' + _PT,
        'MEASURED GAP. Status 5 no longer gives 0 in a cup news code: the test career does not go through that status by '
        '2002-06-01.' + _EN),
    'cx01_5_ingles_com_genero': (
        'LACUNA MEDIDA. O genero do texto em ingles da as linguas 0 e 1 o valor da 2: o genero so pesa nos textos em '
        'portugues e frances, e a carga em portugues nao chega a essa noticia.' + _TXT_PT + _PT,
        'MEASURED GAP. The English text gender gives languages 0 and 1 the value of 2: the gender only matters in the '
        'Portuguese and French texts, and the Portuguese load does not reach that news item.' + _TXT_EN + _EN),
    'sx01e_titulo_manchete': (
        'LACUNA MEDIDA. A manchete do premio pelo trofeu sem a ligacao da competicao.' + _TXT_PT + _PT,
        'MEASURED GAP. The trophy praise headline without the competition link.' + _TXT_EN + _EN),
    'sx01e_fa_vinculo_longo': (
        'LACUNA MEDIDA. Na queixa a federacao, o nome longo do clube ligado como pessoa (0x7d7) em vez de clube (0x7d5).'
        + _TXT_PT + _PT,
        'MEASURED GAP. In the FA complaint, the club\'s long name linked as a person (0x7d7) instead of a club (0x7d5).'
        + _TXT_EN + _EN),
    'sx21b_1_teto_0_8': (
        'LACUNA MEDIDA. A chance da clausula internacional com teto de 0,8 em vez de 0,75: nas propostas da carreira de '
        'teste a chance nunca cai entre os dois tetos.' + _PT,
        'MEASURED GAP. The international clause chance capped at 0.8 instead of 0.75: in the test career\'s bids the '
        'chance never falls between the two caps.' + _EN),
    'sx21b_11_primeiro_nd': (
        'LACUNA MEDIDA. O ordinal ingles de 1 sai "nd" em vez de "st": so aparece em texto de tela em ingles, que a '
        'carreira, a comparacao e a carga em portugues nao escrevem.' + _PT,
        'MEASURED GAP. The English ordinal for 1 comes out "nd" instead of "st": it only shows in English screen text, '
        'which the career, the comparison and the Portuguese load do not write.' + _EN),
    'sx21b_11_quebra_a_direita': (
        'LACUNA MEDIDA. A quebra de linha a direita do meio vira um retorno de carro: so muda o texto de tela, que a '
        'carreira e a comparacao nao comparam.' + _PT,
        'MEASURED GAP. The line break right of the middle becomes a carriage return: it only changes screen text, which '
        'the career and the comparison do not compare.' + _EN),
    'sx21b_12_tabela_menor': (
        'LACUNA MEDIDA. A semente sorteia o cursor numa tabela de uma entrada a menos: so muda a posicao inicial quando o '
        'sorteio cai na ultima entrada, o que nao acontece com a semente fixa dos testes.' + _PT,
        'MEASURED GAP. The seed draws the cursor over a table one entry shorter: it only changes the starting position '
        'when the draw falls on the last entry, which does not happen with the tests\' fixed seed.' + _EN),
    'sx21b_2_23_parcelas': (
        'LACUNA MEDIDA. O parcelamento em 23 parcelas em vez de 24: nas propostas da carreira de teste esse ramo do '
        'parcelamento nao e o escolhido.' + _PT,
        'MEASURED GAP. The fee spread over 23 instalments instead of 24: in the test career\'s bids that spreading branch '
        'is not the one chosen.' + _EN),
    'sx21b_2_vendedor_sem_tipo_5': (
        'LACUNA MEDIDA. O vendedor sem o contrato do tipo 5 (o defeito de porte corrigido nesta leva, pela desmontagem em '
        '0x8e644d): nenhuma proposta da carreira de teste ate 2002-06-01 e para um jogador com contrato do tipo 5.' + _PT,
        'MEASURED GAP. The seller without the type-5 contract (the port defect fixed in this batch, from the disassembly '
        'at 0x8e644d): no bid in the test career to 2002-06-01 is for a player on a type-5 contract.' + _EN),
    'sx21b_3_vaga_mantida': (
        'LACUNA MEDIDA. Ao tirar os jogadores virtuais de um clube visto, a vaga dele na lista fica ocupada: a lista dos '
        'clubes vistos so serve as telas, que a carreira nao abre.' + _PT,
        'MEASURED GAP. On removing a viewed club\'s virtual players, its slot in the list stays taken: the viewed clubs '
        'list only serves the screens, which the career does not open.' + _EN),
}  # nome: (explicacao pt, explicacao en)
