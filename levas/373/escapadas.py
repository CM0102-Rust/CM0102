# As escapadas da 373a leva (copas da Italia, da America do Sul e da Asia; carreira ENG ESP ITA FRA BRA JPN AUS USA ate
# 2002-06-01, parada em 2002-151; o jogo real comparando de 8 ligas fica para a auditoria). Os ramos citados sao os
# da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-06-01 (parada em 2002-151), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.'
_EN = ' The career to 2002-06-01 (stopped at 2002-151), the comparison to 2001-08-20 and the Portuguese load saw no difference.'

# Os textos de destino: so rodam quando o jogo monta a noticia do destino de um clube daquela copa.
_TEXTO_PT = (
    ' O texto do destino de um clube so e montado quando o jogo pede a noticia dele; nenhum clube dessas copas tem '
    'tecnico humano, e o ramo nao roda na base (0 vezes). Sem chamada, nem a carreira, nem o comparador do texto, nem '
    'a carga veem a mutacao.')
_TEXTO_EN = (
    ' A club\'s fate text is only built when the game asks for its news; no club of these cups has a human manager, and '
    'the branch does not run in the base (0 times). With no call, neither the career, the text comparer nor the load '
    'sees the mutation.')

# Os codigos de progresso: so a comp_stats da copa, que o banco nao hasheia.
_CODIGO_PT = (
    ' Esses bytes (atual, melhor, pior) da comp_stats da copa sao lidos por telas e decisoes de liga; o leitor da '
    'simulacao e Comp::is_club_still_in_contention (0x48f150, melhor == pior != 0), e o banco da carreira nao hasheia '
    'a comp_stats [inferencia, pelo game_blocks do simulation.rs]. O comparador (compare_club_progress, lado a lado '
    'sobre esses bytes) nao acusou ate 2001-08-20: o caso mutado nao foi gravado antes disso.')
_CODIGO_EN = (
    ' These cup comp_stats bytes (current, best, worst) are read by screens and league decisions; the simulation\'s '
    'reader is Comp::is_club_still_in_contention (0x48f150, best == worst != 0), and the career bank does not hash '
    'comp_stats [inference, from game_blocks in simulation.rs]. The comparer (compare_club_progress, side by side over '
    'these bytes) did not catch it before 2001-08-20: the mutated case was not written before then.')

ESCAPADAS = {
    'cx02_12_serie_c_mata_mata_14': (
        'LACUNA MEDIDA. ItaCCup::build_fate_news_text (0x63d4c0) trata a fase 14 (o ultimo grupo da Coppa Italia Serie '
        'C) como mata-mata. O ramo de grupo ("cx02_10 group cup through to the next round") e o de mata-mata nao rodam '
        'na base [o de mata-mata nao tem contador].' + _TEXTO_PT + _PT,
        'MEASURED GAP. ItaCCup::build_fate_news_text (0x63d4c0) treats stage 14 (the last Coppa Italia Serie C group) as '
        'the knockout. The group branch ("cx02_10 group cup through to the next round") and the knockout one do not run '
        'in the base [the knockout one has no counter].' + _TEXTO_EN + _EN),
    'cx03_14_merconorte_texto_da_libertadores': (
        'LACUNA MEDIDA. O texto "through to semi finals" da Merconorte vira o "through to second round" (0x9a7e24) '
        '("cx03_14 merconorte through to semi finals").' + _TEXTO_PT + _PT,
        'MEASURED GAP. The Merconorte "through to semi finals" text becomes "through to second round" (0x9a7e24) '
        '("cx03_14 merconorte through to semi finals").' + _TEXTO_EN + _EN),
    'cx03_14_mercosul_texto_das_semifinais': (
        'LACUNA MEDIDA. O texto "through to quarter finals" da Mercosul vira o de 0x9a7dac ("cx03_14 mercosur through to '
        'quarter finals").' + _TEXTO_PT + _PT,
        'MEASURED GAP. The Mercosur "through to quarter finals" text becomes the one at 0x9a7dac ("cx03_14 mercosur '
        'through to quarter finals").' + _TEXTO_EN + _EN),
    'cx03_14_libertadores_mata_mata_na_fase_6': (
        'LACUNA MEDIDA. O texto do destino na Libertadores trata a fase 6 como mata-mata (em vez da 7) ("cx03_14 '
        'libertadores through to second round").' + _TEXTO_PT + _PT,
        'MEASURED GAP. The Libertadores fate text treats stage 6 as the knockout (instead of 7) ("cx03_14 libertadores '
        'through to second round").' + _TEXTO_EN + _EN),
    'cx03_16_noticia_da_recopa_trocada': (
        'LACUNA MEDIDA. A noticia da fase de zona da Recopa asiatica passa a5 no lugar de a8 a '
        'comp_util_write_cup_tie_result_news ("cx03_16 asian cup winners zone news").' + _TEXTO_PT + _PT,
        'MEASURED GAP. The Asian Cup Winners\' Cup zone news passes a5 instead of a8 to comp_util_write_cup_tie_result_news '
        '("cx03_16 asian cup winners zone news").' + _TEXTO_EN + _EN),
    'cx02_12_serie_c_pior_4': (
        'LACUNA MEDIDA. SERIE_C_CUP_PROGRESS grava 75 em vez de 71 no pior codigo do 4o lugar de grupo da Coppa Italia '
        'Serie C, que passa a igualar o melhor (75); a rotina nao tem contador de ramo (os grupos rodam: "cqr_8 time do '
        'grupo da copa da serie c" 64).' + _CODIGO_PT + ' Na carreira, a resposta do leitor para um 4o lugar ja '
        'eliminado nao muda nada ate a parada [inferencia].' + _PT,
        'MEASURED GAP. SERIE_C_CUP_PROGRESS writes 75 instead of 71 into the worst code of a Coppa Italia Serie C group\'s '
        '4th place, which now equals the best (75); the routine has no branch counter (the groups run: "cqr_8 time do '
        'grupo da copa da serie c" 64).' + _CODIGO_EN + ' In the career, the reader\'s answer for an already eliminated 4th '
        'place changes nothing before the stop [inference].' + _EN),
    'cx03_15_merconorte_segundo_vale_seis': (
        'LACUNA MEDIDA. O 2o lugar de grupo da Merconorte recebe 6 em vez de 5 so no codigo atual ("cx03_15 merconorte '
        'group progress" 256); o melhor e o pior, os unicos que o leitor da simulacao olha, nao mudam.' + _CODIGO_PT + _PT,
        'MEASURED GAP. A Merconorte group\'s 2nd place gets 6 instead of 5 in the current code only ("cx03_15 merconorte '
        'group progress" 256); the best and worst codes, the only ones the simulation\'s reader looks at, do not '
        'change.' + _CODIGO_EN + _EN),
    'cx03_16_recopa_segundo_vale_oito': (
        'LACUNA MEDIDA. AsiaCupWinner::set_club_progress (0x40e6b0, "cx03_16 asian cup winners zone progress" 32) grava 8 '
        'em vez de 9 no melhor codigo do 2o lugar das rodadas de zona.' + _CODIGO_PT + ' Para um 2o lugar o pior e 9, '
        'entao o leitor muda de resposta, mas sem efeito na carreira ate a parada [inferencia].' + _PT,
        'MEASURED GAP. AsiaCupWinner::set_club_progress (0x40e6b0, "cx03_16 asian cup winners zone progress" 32) writes 8 '
        'instead of 9 into the best code of a zone round\'s 2nd place.' + _CODIGO_EN + ' For a 2nd place the worst is 9, so '
        'the reader\'s answer changes, but with no effect on the career before the stop [inference].' + _EN),
    'cx03_16_liga_asiatica_sem_regra_do_quarto': (
        'LACUNA MEDIDA. AsiaClubChamp::set_club_progress (0x40ca20, "cx03_16 asian club championship group progress" 64) '
        'deixa de fazer o melhor codigo 7 quando o pior vem como 4. Para um 4o lugar o melhor ja vira 7 pela tabela '
        '[1, 1, 5, 7]; so um pior 4 com outro melhor mudaria o byte [inferencia].' + _CODIGO_PT + _PT,
        'MEASURED GAP. AsiaClubChamp::set_club_progress (0x40ca20, "cx03_16 asian club championship group progress" 64) no '
        'longer sets the best code to 7 when the worst comes as 4. For a 4th place the best already becomes 7 through the '
        'table [1, 1, 5, 7]; only a worst of 4 with another best would change the byte [inference].' + _CODIGO_EN + _EN),
}
