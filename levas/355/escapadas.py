# As escapadas da 355a leva (a gravacao e a carga do save das competicoes). A prova da leva e a prova do save
# (prova_save.py --leva 355): o save de ferias gravado e carregado, comparado item a item com a base feita com as
# rotinas desligadas, e a carga do save de ferias jogada adiante. Esse save de teste e de agosto de 2001 e so tem a
# Inglaterra: as competicoes das outras nacoes nao estao nele, e as copas internacionais ainda nao tem os dados que
# estas mutacoes mexem (ou a gravacao seguinte os reescreve iguais).

_SEM_NACAO_PT = (' A competicao dessa nacao nao esta no save de teste (so a Inglaterra): a rotina nao roda na prova. Fica para a '
                 'prova com um save que carregue a nacao.')
_SEM_NACAO_EN = (' That nation\'s competition is not in the test save (England only): the routine does not run in the proof. '
                 'Left for the proof with a save that loads the nation.')
_VAZIO_PT = (' O save de teste e de agosto de 2001: a prova do save so ve o que ele guarda, e esse dado ainda esta vazio ou a '
             'gravacao seguinte o reescreve igual. Fica para a prova com um save mais adiantado.')
_VAZIO_EN = (' The test save is from August 2001: the save proof only sees what it keeps, and that data is still empty or the '
             'next save rewrites it unchanged. Left for the proof with a later save.')

ESCAPADAS = {
    'cx09_6_belgica_grava_tres_clubes': (
        'LACUNA MEDIDA. A Terceira Divisao belga grava 3 dos 4 clubes guardados.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Belgian Third Division saves 3 of its 4 stored clubs.' + _SEM_NACAO_EN),
    'cx09_6_croacia_nao_le': (
        'LACUNA MEDIDA. A A1 croata nao le a contagem dos pares da repescagem.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Croatian A1 does not read the play-off pair count.' + _SEM_NACAO_EN),
    'cx09_7_finlandia_grava_tres': (
        'LACUNA MEDIDA. A primeira divisao finlandesa grava 3 dos 4 clubes guardados.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Finnish first division saves 3 of its 4 stored clubs.' + _SEM_NACAO_EN),
    'cx09_7_finlandia_le_tres': (
        'LACUNA MEDIDA. A primeira divisao finlandesa le 3 dos 4 clubes guardados.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Finnish first division reads 3 of its 4 stored clubs.' + _SEM_NACAO_EN),
    'cx10_13_holanda_le_por_cima': (
        'LACUNA MEDIDA. A liga holandesa le a marca do vencedor de cada periodo no lugar errado (k / 2).' + _SEM_NACAO_PT,
        'MEASURED GAP. The Dutch league reads each period winner flag into the wrong place (k / 2).' + _SEM_NACAO_EN),
    'cx10_13_irlanda_grava_nove': (
        'LACUNA MEDIDA. A liga irlandesa grava 9 das 10 vagas da tabela fixa do sorteio.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Irish league saves 9 of the 10 fixed draw slots.' + _SEM_NACAO_EN),
    'cx10_14_holanda_grava_a_primeira': (
        'LACUNA MEDIDA. A liga holandesa grava sempre a marca do primeiro periodo.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Dutch league always saves the first period\'s flag.' + _SEM_NACAO_EN),
    'cx13_10_espanha_sem_gravar_a_inferior': (
        'LACUNA MEDIDA. A liga espanhola nao grava o arquivo temporario da divisao inferior.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Spanish league does not save the lower division\'s temporary file.' + _SEM_NACAO_EN),
    'cx13_10_russia_grava_o_seguinte': (
        'LACUNA MEDIDA. A liga russa grava o byte seguinte no lugar da contagem dos pares da repescagem.' + _SEM_NACAO_PT,
        'MEASURED GAP. The Russian league saves the next byte instead of the play-off pair count.' + _SEM_NACAO_EN),
    'cx04_2_uefa_preliminar_trocado': (
        'EM CONFIRMACAO. A Copa da UEFA muda a contagem dos clubes da preliminar depois de le-la.' + _VAZIO_PT,
        'BEING CONFIRMED. The UEFA Cup changes the preliminary club count after reading it.' + _VAZIO_EN),
    'cx05_14_minicopa_data_deslocada': (
        'EM CONFIRMACAO. A minicopa grava a data de inicio dois bytes adiante.' + _VAZIO_PT,
        'BEING CONFIRMED. The mini cup saves its start date two bytes further on.' + _VAZIO_EN),
    'cx05_15_minicopa_data_adiante': (
        'EM CONFIRMACAO. A minicopa le a data de inicio dois bytes adiante.' + _VAZIO_PT,
        'BEING CONFIRMED. The mini cup reads its start date two bytes further on.' + _VAZIO_EN),
    'cx05_15_eurocopa_semeadas_adiante': (
        'EM CONFIRMACAO. A Eurocopa le as 16 selecoes cabecas de chave quatro bytes adiante.' + _VAZIO_PT,
        'BEING CONFIRMED. The European Championship reads the 16 seeded nations four bytes further on.' + _VAZIO_EN),
    'cx05_16_registro_seguinte': (
        'EM CONFIRMACAO. A minicopa guarda o registro de competicao seguinte ao seu.' + _VAZIO_PT,
        'BEING CONFIRMED. The mini cup keeps the competition record after its own.' + _VAZIO_EN),
    'cx06_2_carga_sedes_trocada': (
        'EM CONFIRMACAO. As eliminatorias da Eurocopa trocam o formato dos grupos ao carregar.' + _VAZIO_PT,
        'BEING CONFIRMED. The European Championship qualifiers flip the group format on loading.' + _VAZIO_EN),
    'cx15_12_carga_sem_converter': (
        'EM CONFIRMACAO. As eliminatorias africanas nao convertem os ids gravados de volta em selecoes.' + _VAZIO_PT,
        'BEING CONFIRMED. The African qualifiers do not turn the saved ids back into nations.' + _VAZIO_EN),
    'cx15_13_carga_sem_converter': (
        'EM CONFIRMACAO. As eliminatorias asiaticas nao convertem os ids gravados de volta em selecoes.' + _VAZIO_PT,
        'BEING CONFIRMED. The Asian qualifiers do not turn the saved ids back into nations.' + _VAZIO_EN),
    'cx15_14_carga_sem_palavra': (
        'EM CONFIRMACAO. O gerente dos elencos nao guarda a palavra lida.' + _VAZIO_PT,
        'BEING CONFIRMED. The squad manager does not keep the word it reads.' + _VAZIO_EN),
    'cx16_6_clube_seguinte': (
        'EM CONFIRMACAO. A lista carregada aponta para o clube seguinte ao gravado.' + _VAZIO_PT,
        'BEING CONFIRMED. The loaded list points to the club after the saved one.' + _VAZIO_EN),
    'cx17_4_isentas_no_byte_seguinte': (
        'EM CONFIRMACAO. As eliminatorias sul-americanas leem a contagem das isentas no byte seguinte.' + _VAZIO_PT,
        'BEING CONFIRMED. The South American qualifiers read the exempt count into the next byte.' + _VAZIO_EN),
    'sbI_4_sem_ler_o_ano': (
        'EM CONFIRMACAO. A carga nao le o ano do jogo salvo.' + _VAZIO_PT,
        'BEING CONFIRMED. The load does not read the saved game\'s year.' + _VAZIO_EN),
}  # nome: (explicacao pt, explicacao en)
