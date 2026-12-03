# Nota (03/12/2026): cx11_2_c2a_com_o_calendario_da_c2b aparece ACUSADA no cadeia.txt, mas so pelo hash das partidas:
# a base da principal desta rodada deu partidas 66237/8538663686448bf0 e a mutacao, as carreiras x2 e o detector deram
# 66237/e4180819c82973f8 (mesmos sorteios, impressao e banco; a base da primeira rodada, cadeia_parada.txt, tambem deu
# e418...). O hash das partidas da base variou; pela mesma razao das irmas (a lista da C2/A cai no banco), ela tambem
# escapou. A causa da variacao do hash das partidas fica a investigar.
# As escapadas da 365a leva (Serie C2 italiana; carreira ENG ITA ate 2002-09-30, parada em 2002-272, CM_BASE=NORMAL).
# Os ramos citados sao os da linha "ramos na base" do cadeia.txt. A contagem dos clubes foi feita no
# jogo_testes/Data/club.dat (registros de 581 bytes: ShortName em +0x38, Division em +0x57) contra os nomes da .rdata
# citados nas tabelas SERIE_C2A/C2B/C2C_FIXTURES.

_PT = ' A carreira ate 2002-09-30 (parada em 2002-272), a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-09-30 (stopped at 2002-272), the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'

# O motivo comum: o calendario fixo de 2001/02 de cada grupo da C2 e descartado no proprio jogo.
_LISTA_PT = (
    'set_up_fixed_fixtures_body (de construct_italian_division) procura cada nome so na tabela da propria liga '
    '(fixed_fixture_set_by_club_names, 0x68aff0) e, se um clube nao for achado (-1), destroi a lista e a liga sorteia '
    'o calendario (League::create_fixtures, 0x6835c0). No club.dat do jogo os grupos nao batem com os reais de 2001/02: '
    'dos 18 nomes de cada tabela, 8 da C2/A (Division 28), 11 da C2/B (29) e 8 da C2/C (30) estao em outra divisao '
    '(ex. Poggibonsi na 29, Trento na 28, Rondinella e Nardo na 313). As tres listas sao sempre descartadas, '
    'na base e com a mutacao; o comparador da rotina so roda o original e confere "lista vazia ou completa", e a carga '
    'do save nao reconstroi a liga (league_load_from_temp_file).')
_LISTA_EN = (
    'set_up_fixed_fixtures_body (from construct_italian_division) looks each name up only in the league\'s own table '
    '(fixed_fixture_set_by_club_names, 0x68aff0) and, if a club is not found (-1), destroys the list and the league '
    'draws its calendar (League::create_fixtures, 0x6835c0). In the game\'s club.dat the groups do not match the real '
    '2001/02 ones: of the 18 names in each table, 8 of C2/A (Division 28), 11 of C2/B (29) and 8 of C2/C (30) sit in '
    'another division (e.g. Poggibonsi in 29, Trento in 28, Rondinella and Nardo in 313). All three lists are always '
    'dropped, in the base and with the mutation; the routine\'s comparer runs only the original and checks "empty or '
    'complete list", and the save load does not rebuild the league (league_load_from_temp_file).')

ESCAPADAS = {
    'cx11_11_mando_trocado': (
        'LACUNA MEDIDA. Troca o mando do 1o jogo da C2/A (Cremonese x Poggibonsi) em ita_ser_c2a_set_up_fixed_fixtures '
        '(0x6545c0, "cx11_11 serie c2 fixed calendar" 1). ' + _LISTA_PT + ' Aqui o proprio Poggibonsi nao esta na C2/A; '
        'a mutacao so mexe em dados que vao para o lixo. Nao e defeito do porte: e a base do jogo que nao casa com o '
        'calendario real; so um banco com os grupos de 2001/02 separaria.' + _PT,
        'MEASURED GAP. Swaps home and away in the 1st C2/A match (Cremonese v Poggibonsi) in '
        'ita_ser_c2a_set_up_fixed_fixtures (0x6545c0, "cx11_11 serie c2 fixed calendar" 1). ' + _LISTA_EN + ' Here '
        'Poggibonsi itself is not in C2/A; the mutation only touches data that is thrown away. Not a porting defect: the '
        'game database does not match the real calendar; only a database with the 2001/02 groups would tell it apart.' + _EN),
    'cx11_12_mando_trocado': (
        'LACUNA MEDIDA. Troca o mando do 1o jogo da C2/B (Gubbio x Trento) em ita_ser_c2b_set_up_fixed_fixtures '
        '(0x658750, "cx11_12 serie c2 fixed calendar" 1). ' + _LISTA_PT + ' Aqui o proprio Trento esta na C2/A '
        '(Division 28), nao na C2/B; a lista cai de qualquer jeito.' + _PT,
        'MEASURED GAP. Swaps home and away in the 1st C2/B match (Gubbio v Trento) in ita_ser_c2b_set_up_fixed_fixtures '
        '(0x658750, "cx11_12 serie c2 fixed calendar" 1). ' + _LISTA_EN + ' Here Trento itself is in C2/A (Division 28), '
        'not C2/B; the list is dropped either way.' + _EN),
    'cx11_2_c2b_com_o_calendario_da_c2a': (
        'LACUNA MEDIDA. SERIE_C2B_DIVISION.fixed passa a chamar o calendario da C2/A (0x6545c0) na C2/B '
        '("cx11_2 serie c2 built" 1). ' + _LISTA_PT + ' Com os nomes da C2/A procurados na tabela da C2/B, so 4 sao '
        'achados (Sangiovannese, Montevarchi, Castelnuovo, Poggibonsi): a lista cai, como cai a da C2/B na base, e o '
        'sorteio e o mesmo. Obs.: a mutacao irma cx11_2_c2a_com_o_calendario_da_c2b saiu ACUSADA so pelo hash das '
        'partidas (8538... na base sem mutacao contra e418...), mas as carreiras x2 e o detector depois da restauracao '
        'deram e418... tambem [inferencia: a acusacao dela e oscilacao da base, nao deteccao].' + _PT,
        'MEASURED GAP. SERIE_C2B_DIVISION.fixed calls the C2/A calendar (0x6545c0) in C2/B ("cx11_2 serie c2 built" 1). '
        + _LISTA_EN + ' With the C2/A names looked up in the C2/B table only 4 are found (Sangiovannese, Montevarchi, '
        'Castelnuovo, Poggibonsi): the list is dropped, as C2/B\'s is in the base, and the draw is the same. Note: the '
        'sibling mutation cx11_2_c2a_com_o_calendario_da_c2b was ACCUSED only by the match hash (8538... in the '
        'unmutated base against e418...), but the x2 careers and the detector after the restore also gave e418... '
        '[inference: its accusation is base noise, not detection].' + _EN),
    'cx12_6_mando_trocado': (
        'LACUNA MEDIDA. Troca o mando do 1o jogo da C2/C (Acireale x Fidelis Andria) em ita_ser_c2c_set_up_fixed_fixtures '
        '(0x65c8e0, "cx12_6 serie c2 c fixed calendar" 1). ' + _LISTA_PT + ' Os dois clubes do jogo trocado estao na '
        'C2/C, mas outros 8 da tabela nao (Tricase, Fasano, Campobasso...), e a lista inteira cai.' + _PT,
        'MEASURED GAP. Swaps home and away in the 1st C2/C match (Acireale v Fidelis Andria) in '
        'ita_ser_c2c_set_up_fixed_fixtures (0x65c8e0, "cx12_6 serie c2 c fixed calendar" 1). ' + _LISTA_EN + ' Both '
        'clubs of the swapped match are in C2/C, but 8 others of the table are not (Tricase, Fasano, Campobasso...), and '
        'the whole list is dropped.' + _EN),
}
