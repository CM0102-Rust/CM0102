# As escapadas da 364a leva (carreira ENG ate 2002-06-01, parada em 2002-151; jogo de teste em portugues,
# LANGUAGE=POR). Os ramos citados sao os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-06-01 (parada em 2002-151), a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-06-01 (stopped at 2002-151), the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'

ESCAPADAS = {
    'rx043_chaves_ficam': (
        'LACUNA MEDIDA. langlib_read_entry (de langlib_change_language, 0x66eb40) deixa de tirar "{" e "}" da chave de '
        'cada texto. A tabela foi carregada nos testes ("rx04_3 language table" 2), mas nenhuma das 9807 chaves do '
        'Data/language.ldb do jogo de teste tem chave "{" ou "}" (contado no arquivo: as chaves aparecem so nas '
        'traducoes, ex. "{de la}"); com este arquivo a mutacao e equivalente. So um language.ldb de terceiros com '
        'chaves entre chaves a separaria (o langlib_state_digest do comparador inclui as chaves).' + _PT,
        'MEASURED GAP. langlib_read_entry (from langlib_change_language, 0x66eb40) no longer strips "{" and "}" from each '
        'text key. The table was loaded in the tests ("rx04_3 language table" 2), but none of the 9807 keys of the test '
        "game's Data/language.ldb holds a \"{\" or \"}\" (counted in the file: braces appear only in the translations, "
        'e.g. "{de la}"); with this file the mutation is equivalent. Only a third-party language.ldb with braced keys '
        "would tell it apart (the comparer's langlib_state_digest covers the keys)." + _EN),
    'rx11_12_registro_dos_amistosos': (
        'LACUNA MEDIDA. ReserveComp::ReserveComp (0x7e5fc0) aponta league::COMPETITION do objeto das reservas para o '
        'registro dos amistosos (club_comp 72) em vez do das reservas (87). Construido 1 vez ("rx11_12 reserve '
        'competition built" 1); o comparador so roda o original (o construtor pode pedir o CD). Os dois registros so '
        'diferem no nome, nome curto, cor da frente (1/10) e no id; reputacao 1, continente -2 e nacao -2 sao iguais. '
        'Quem decide "e reserva" nao le esse campo: comp_is_reserve_or_minor_comp (0x7e6f20) compara o id da partida '
        'com as chaves fixas, e o calendario das reservas (0x7e6380) carimba a partida com [KEY_CLUB_COMP_RESERVE] '
        'direto [inferencia: o campo so chega a textos e telas].' + _PT,
        'MEASURED GAP. ReserveComp::ReserveComp (0x7e5fc0) points the reserve object\'s league::COMPETITION to the '
        'friendlies record (club_comp 72) instead of the reserve one (87). Built once ("rx11_12 reserve competition '
        'built" 1); the comparer runs only the original (the constructor may ask for the CD). The two records differ only '
        'in name, short name, foreground colour (1/10) and id; reputation 1, continent -2 and nation -2 are the same. '
        'What decides "is reserve" does not read that field: comp_is_reserve_or_minor_comp (0x7e6f20) compares the '
        'match id with the fixed keys, and the reserve schedule (0x7e6380) stamps the match with [KEY_CLUB_COMP_RESERVE] '
        'directly [inference: the field only reaches texts and screens].' + _EN),
    'rx13_5_outra_lingua_com_genero': (
        'LACUNA MEDIDA. Injury::get_type_name_gender (0x6306e0) devolve 1 em vez de 0 nas linguas sem tabela de genero '
        '(nem 9, 3 nem 5). O jogo de teste e portugues (9): a rotina rodou ("rx13_5 injury name gender" 8) sempre pela '
        'tabela INJURY_NAME_GENDER_LANGUAGE_9, e a comparacao lado a lado deu 0 divergencias, o que confirma que o braco '
        'mutado nao rodou. O valor so escolhe o artigo do texto da noticia de lesao. Pela decisao de 02/12/2026, o que so '
        'roda em outra lingua se prova pelo emulador e por carreira comparando naquela lingua, nao pela cadeia.' + _PT,
        'MEASURED GAP. Injury::get_type_name_gender (0x6306e0) returns 1 instead of 0 in languages without a gender table '
        '(neither 9, 3 nor 5). The test game is Portuguese (9): the routine ran ("rx13_5 injury name gender" 8) always '
        'through INJURY_NAME_GENDER_LANGUAGE_9, and the side-by-side comparison gave 0 divergences, which confirms the '
        'mutated arm never ran. The value only picks the article of the injury news text. By the 02/12/2026 decision, '
        'what runs only in another language is proven by the emulator and a comparing career in that language, not by '
        'the chain.' + _EN),
}
