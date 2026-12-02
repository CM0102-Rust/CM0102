# As escapadas da 360a leva (carreira com ENG KOR ARG ITA FRA ESP AUS ate 2002-08-01; confirmacao comparando ate
# 2001-08-20 e a carga do save de ferias em portugues).

_PT = ' A carreira ate 2002-08-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-08-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'
_VIRADA_PT = (' Esse estado so e lido pela cadeia de acesso e rebaixamento e pela virada da temporada argentina, que nao rodam '
              'antes de 2002-08-01 (a propria cadeia registra "cx08_6 argentine chain" e as viradas como ramos que nao '
              'rodaram na base).')
_VIRADA_EN = (' That state is only read by the Argentine promotion and relegation chain and the season turnover, which do not '
              'run before 2002-08-01 (the chain itself logs "cx08_6 argentine chain" and the turnovers as branches the base '
              'did not run).')

ESCAPADAS = {
    'cx08_4_rebaixado_status_4': (
        'LACUNA MEDIDA. Os dois rebaixados pela media da primeira argentina marcados com o status 4 em vez do 3.'
        + _VIRADA_PT + _PT,
        'MEASURED GAP. The two clubs relegated by average from the Argentine Premier marked with status 4 instead of 3.'
        + _VIRADA_EN + _EN),
    'sbD_8_status_da_zona': (
        'LACUNA MEDIDA. A linha do clube na zona de acesso da segunda argentina marcada com o status 1 em vez do 0.'
        + _VIRADA_PT + _PT,
        'MEASURED GAP. The club\'s row in the Argentine Second Division promotion zone marked with status 1 instead of 0.'
        + _VIRADA_EN + _EN),
    'sbD_8_rebaixado_da_primeira': (
        'LACUNA MEDIDA. O clube da primeira rebaixado na repescagem da segunda argentina marcado com o status 2 em vez '
        'do 3.' + _VIRADA_PT + _PT,
        'MEASURED GAP. The Premier club relegated in the Argentine Second Division play-off marked with status 2 instead '
        'of 3.' + _VIRADA_EN + _EN),
    'cx08_5_river_87_pontos': (
        'LACUNA MEDIDA. Os pontos de 1999/2000 do River Plate na media semeada da primeira argentina (86 para 87). A media '
        'so decide os dois ultimos, e a do River fica no alto da tabela com ou sem o ponto.' + _PT,
        'MEASURED GAP. River Plate\'s 1999/2000 points in the Argentine Premier seeded averages (86 to 87). The average '
        'only decides the bottom two, and River\'s stays near the top with or without the point.' + _EN),
    'cx08_3_bits_da_liga': (
        'LACUNA MEDIDA. O bit 2 a mais nas marcas da primeira argentina (0x41 para 0x43). O unico leitor do bit 2 e '
        'League::has_automatic_promotion (0x684790), que exige numero de promovidos diferente de 0, e a primeira argentina '
        'nao promove ninguem.' + _PT,
        'MEASURED GAP. Bit 2 added to the Argentine Premier flags (0x41 to 0x43). The only reader of bit 2 is '
        'League::has_automatic_promotion (0x684790), which needs a non-zero promoted count, and the Argentine Premier '
        'promotes nobody.' + _EN),
    'cx08_8_modo_do_premio': (
        'LACUNA MEDIDA. O modo do premio da segunda argentina 1 em vez de 2. Com o modo 1 a liga divide o fundo do premio, '
        'mas o fundo e 0: cada clube recebe 0 e nenhuma noticia passa de 1000.' + _PT,
        'MEASURED GAP. The Argentine Second Division prize mode 1 instead of 2. With mode 1 the league splits the prize '
        'fund, but the fund is 0: each club gets 0 and no news item goes above 1000.' + _EN),
    'rx13_3_segunda_pela_primeira': (
        'LACUNA MEDIDA. A selecao da semana da segunda argentina montada com a competicao da primeira. A competicao do '
        'premio so e lida na escolha da selecao da semana argentina ("rx13_4 argentine team of the week"), que nao roda na '
        'base.' + _PT,
        'MEASURED GAP. The Argentine Second Division team of the week award built with the Premier\'s competition. The '
        'award\'s competition is only read when picking the Argentine team of the week ("rx13_4 argentine team of the '
        'week"), which the base does not run.' + _EN),
    'rx07_1_mesmo_ano_nao_dispara': (
        'LACUNA MEDIDA. A clausula de nao acesso so vence em ano posterior ao do prazo (nunca no mesmo ano). A regra passa '
        '512 vezes na carreira, mas nenhum contrato com a clausula pendente tem o prazo (inicio mais 45 dias) no mesmo ano '
        'do fim da temporada.' + _PT,
        'MEASURED GAP. The non-promotion clause only falls due in a year after the due date\'s (never in the same year). The '
        'rule runs 512 times in the career, but no contract with the clause pending has its due date (start plus 45 days) '
        'in the same year as the season end.' + _EN),
    'sbF_5_grupo_b_sem_tirar': (
        'LACUNA MEDIDA. Os cinco clubes do grupo B da Copa da Liga coreana ficam na lista de sorteio em vez de sair dela. '
        'Os lugares impares so sao lidos por esse grupo (o grupo A tira os pares, 0 a 8), e os restos na lista nao mudaram '
        'nada na carreira.' + _PT,
        'MEASURED GAP. The five Korean League Cup group B clubs stay in the draw list instead of leaving it. The odd places '
        'are only read by that group (group A takes the even ones, 0 to 8), and what is left in the list changed nothing in '
        'the career.' + _EN),
    'sx18_23_terceiro_asiatico': (
        'LACUNA MEDIDA. A suspensao asiatica a cada terceiro cartao em vez de a cada segundo. A regra passa 16 vezes na '
        'carreira sem um jogador chegar ao segundo cartao numa competicao asiatica.' + _PT,
        'MEASURED GAP. The Asian ban on every third booking instead of every second. The rule runs 16 times in the career '
        'without a player reaching a second booking in an Asian competition.' + _EN),
}
