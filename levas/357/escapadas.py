# As escapadas da 357a leva (carreira so com ENG ate 2002-06-01; confirmacao comparando ate 2001-08-20 e a carga do
# save de ferias em portugues ate 2001-07-27, refeita em 02/12 com o comparador do ranking da FIFA corrigido:
# reconfirmacao_pt.txt).

_PT = ' A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'
_REGEN_PT = (' Os unicos que chamam 0x58f110 sao os recomecos de historico (Staff_Records::rewind_staff_history 0x86fb80, '
             'Discipline::clear_ban_history 0x55e1d0, Injury::reset_player_history 0x631f90, PlayerStats::reset_player '
             '0x7c6650), chamados pela regeneracao de um aposentado (PLAYER_REGEN::regenerate_as_youth_player 0x7abac0) e '
             'por undo_holiday_managers; nao rodaram ate 2001-08-20 (o comparador de 0x58f110 confere o -1 e o eax e daria '
             'divergencia). Na carreira rodaram ("cpk_7 restart history 128"), mas o jogo real comparando ate 2002-01-01, '
             'que passa por eles (foi la que a 357 achou o eax), nao roda por mutacao.')
_REGEN_EN = (' The only callers of 0x58f110 are the history resets (Staff_Records::rewind_staff_history 0x86fb80, '
             'Discipline::clear_ban_history 0x55e1d0, Injury::reset_player_history 0x631f90, PlayerStats::reset_player '
             '0x7c6650), called by a retired person\'s regeneration (PLAYER_REGEN::regenerate_as_youth_player 0x7abac0) '
             'and by undo_holiday_managers; they did not run before 2001-08-20 (the 0x58f110 comparer checks the -1 and eax '
             'and would diverge). They ran in the career ("cpk_7 restart history 128"), but the real game comparing to '
             '2002-01-01, which goes through them (where batch 357 found the eax), does not run per mutation.')

ESCAPADAS = {
    'sx22_1_so_o_mandante': (
        'LACUNA MEDIDA. A noticia de partida adiada vai so ao tecnico do mandante. News::send_to_club_manager (0x7861e0) '
        'so entrega a tecnico humano (um dos 16 ultimos da tabela de pessoas); nos 4 adiamentos da carreira ("sx22_1 '
        'postponed news 4") o visitante nao era o clube do humano, e o comparador de post_postponed_news (0x923cc0) roda '
        'so o original.' + _PT,
        'MEASURED GAP. The postponed match news goes only to the home club\'s manager. News::send_to_club_manager '
        '(0x7861e0) only delivers to a human manager (one of the last 16 people); in the career\'s 4 postponements '
        '("sx22_1 postponed news 4") the away club was not the human\'s, and the post_postponed_news (0x923cc0) comparer '
        'runs only the original.' + _EN),
    'sx22_1_manchete_trocada': (
        'LACUNA MEDIDA. A manchete da partida adiada usa o modelo da abandonada. O escritor do texto '
        '(write_postponed_news_text 0x923dd0, pela tabela 0xde2f74 das noticias) so roda quando o texto da noticia e '
        'escrito: ao abrir a noticia na tela ou com CM_TEXTO_NOTICIAS=1, que o simular.py deixa em 0 na cadeia.' + _PT,
        'MEASURED GAP. The postponed match headline uses the abandoned template. The text writer '
        '(write_postponed_news_text 0x923dd0, through the news table 0xde2f74) only runs when the news text is written: '
        'opening the news on screen or with CM_TEXTO_NOTICIAS=1, which simular.py leaves at 0 in the chain.' + _EN),
    'sbA_2_obra_de_graca': (
        'LACUNA MEDIDA. A obra do estadio pedida pela liga sai de graca (o custo nao sai do saldo). '
        'Finance::upgrade_stadium_for_league (0x599e00) so e chamada por League::move_club_to_division (0x6830b0, '
        'acesso e rebaixamento na virada) e pela troca com a Conference (mwf_18 em eng_prm); nenhuma das duas rodou '
        'antes de 2002-06-01 ("cpm_3 change division" e "mwf_18 conference exchange" ausentes dos ramos da base).' + _PT,
        'MEASURED GAP. The ground works the league requires are free (the cost does not leave the balance). '
        'Finance::upgrade_stadium_for_league (0x599e00) is only called by League::move_club_to_division (0x6830b0, '
        'promotion and relegation at the turnover) and by the Conference exchange (mwf_18 in eng_prm); neither ran '
        'before 2002-06-01 ("cpm_3 change division" and "mwf_18 conference exchange" absent from the base branches).'
        + _EN),
    'sbA_6_ultimo_fica': (
        'LACUNA MEDIDA. FILE_LLIST::reset_last_offset (0x58f110) nao poe -1 no ultimo deslocamento. Na carreira o '
        'regen fica com o ultimo deslocamento do historico do aposentado, que so e usado ao acrescentar um no '
        '(FILE_LLIST::add_node 0x58e340: o registro vai depois do no antigo em vez de sobre o primeiro, no arquivo de '
        'historico em disco, fora da impressao) ou ao ler o historico desse regen (get_nodes 0x58f120: telas e '
        'build_career_history 0x7c3e40).' + _REGEN_PT + _PT,
        'MEASURED GAP. FILE_LLIST::reset_last_offset (0x58f110) does not put -1 in the last offset. In the career the '
        'regen keeps the retired person\'s last history offset, which is only used when a node is appended '
        '(FILE_LLIST::add_node 0x58e340: the record goes after the old node instead of over the first, in the history '
        'file on disk, outside the fingerprint) or when that regen\'s history is read (get_nodes 0x58f120: screens and '
        'build_career_history 0x7c3e40).' + _REGEN_EN + _EN),
    'sbA_8_sem_filtro_de_rodada': (
        'LACUNA MEDIDA. A varredura do calendario (scan_fixtures 0x5acee0) deixa de filtrar a rodada exata (rodada '
        'minima sem maxima). Ninguem pede rodada: as 13 chamadas de 0x5acee0 no exe passam -1 (a de 0x88caa9, '
        'SubLeague::add_results_between_members, repassa as rodadas do construtor 0x88c6d0, -1 nas 3 chamadas '
        '0x46f51a, 0x57fbf1 e 0x91a396), e as chamadas do Rust tambem.' + _PT,
        'MEASURED GAP. The fixture calendar scan (scan_fixtures 0x5acee0) stops filtering the exact round (minimum '
        'round without a maximum). No caller asks for a round: the 13 calls of 0x5acee0 in the exe pass -1 (the one at '
        '0x88caa9, SubLeague::add_results_between_members, forwards the rounds of the constructor 0x88c6d0, -1 in its 3 '
        'calls 0x46f51a, 0x57fbf1 and 0x91a396), and so do the Rust callers.' + _EN),
    'sbA_8_volta_um_ano_a_mais': (
        'LACUNA MEDIDA. A varredura do calendario (scan_fixtures 0x5acee0) so desiste depois de 6 anos (2 sem maximo) '
        'em vez de 5 (1). O limite so vale para a busca que acha menos que o pedido: as que rodam acham o que pedem (o '
        'proximo jogo de um clube, os 3 jogos da noticia da tabela, cqc_6), e a da mini liga dos confrontos diretos '
        '(eliminatorias da Euro e da Copa, 0x57fa10 e 0x91a240) so copia jogos ja disputados, que nao estao nos anos a '
        'mais, e le a data em variaveis locais que ninguem le depois. O comparador confere a posicao de parada e nao viu '
        'diferenca ate 2001-08-20.' + _PT,
        'MEASURED GAP. The fixture calendar scan (scan_fixtures 0x5acee0) only gives up after 6 years (2 without a '
        'maximum) instead of 5 (1). The limit only matters for a search finding less than asked: those that run find '
        'what they ask (a club\'s next match, the 3 matches of the fixture list news, cqc_6), and the head-to-head mini '
        'league one (Euro and World Cup qualifiers, 0x57fa10 and 0x91a240) only copies played matches, which are not in '
        'the extra years, and reads the date in locals nobody reads afterwards. The comparer checks the stop position '
        'and saw no difference to 2001-08-20.' + _EN),
    'cx02_4_charity_sem_premio': (
        'LACUNA MEDIDA. O FA Trophy e a Charity Shield ficam sem premio (fundo 0). EngFaTrophy::set_up_rounds '
        '(0x571650, a virtual das duas) nao rodou na carreira ate 2002-06-01: o ramo "cx02_4 cup rounds with a 300,000 '
        'prize fund" falta nos ramos da base (so o de 1,000,000, da copa francesa, rodou); ela so monta as rodadas de '
        'uma temporada nova.' + _PT,
        'MEASURED GAP. The FA Trophy and the Charity Shield get no prize (fund 0). EngFaTrophy::set_up_rounds '
        '(0x571650, the virtual of both) did not run in the career to 2002-06-01: the branch "cx02_4 cup rounds with a '
        '300,000 prize fund" is missing from the base branches (only the 1,000,000 one, the French cup\'s, ran); it only '
        'sets up the rounds of a new season.' + _EN),
    'cx02_4_progresso_2n': (
        'LACUNA MEDIDA. Nas secoes da Auto Windscreens Shield o progresso atual vira 2n em vez de 2n - 1 '
        '(EngAutoCup::set_club_progress 0x56c240). O comparador confere os 3 bytes e nao viu nada ate 2001-08-20: as '
        'secoes ainda nao tinham jogado. Na carreira rodou ("cx02_4 auto windscreens section progress 64"), mas o byte '
        'comp_stats_club::CURRENT_POSITION (+0x73) de uma copa so e lido pelas telas de estatistica; no motor os '
        'leitores sao da liga (comp_util_get_league_clash_type 0x4b02e0) e do terceiro da copa galesa (cup.rs), e o '
        'Comp_Stats (operator new) fica fora do banco da impressao.' + _PT,
        'MEASURED GAP. In the Auto Windscreens Shield sections the current progress becomes 2n instead of 2n - 1 '
        '(EngAutoCup::set_club_progress 0x56c240). The comparer checks the 3 bytes and saw nothing to 2001-08-20: the '
        'sections had not played yet. It ran in the career ("cx02_4 auto windscreens section progress 64"), but a '
        'cup\'s comp_stats_club::CURRENT_POSITION byte (+0x73) is only read by the statistics screens; in the engine the '
        'readers are the league\'s (comp_util_get_league_clash_type 0x4b02e0) and the Welsh cup third place (cup.rs), '
        'and Comp_Stats (operator new) is outside the fingerprint\'s bank.' + _EN),
    'cx02_5_sem_link_da_competicao': (
        'LACUNA MEDIDA. A manchete do campeao de secao da Auto Windscreens Shield perde o vinculo da competicao '
        '(EngAutoCup::build_fate_news_text 0x56b2b0). O ramo "cx02_5 auto windscreens section winner" nao rodou na base: '
        'e um escritor de texto de noticia, chamado so ao escrever o texto (tela ou CM_TEXTO_NOTICIAS=1, 0 na cadeia).' + _PT,
        'MEASURED GAP. The Auto Windscreens Shield section winner headline loses the competition link '
        '(EngAutoCup::build_fate_news_text 0x56b2b0). The branch "cx02_5 auto windscreens section winner" did not run in '
        'the base: it is a news text writer, called only when the text is written (screen or CM_TEXTO_NOTICIAS=1, 0 in '
        'the chain).' + _EN),
    'sbA_6_retorno_zero': (
        'LACUNA MEDIDA. FILE_LLIST::reset_last_offset (0x58f110) devolve 0 em vez do endereco do ultimo deslocamento. '
        'Na carreira ninguem le esse eax: regenerate_as_youth_player chama os recomecos por call_thiscall_1 e descarta o '
        'retorno, assim como undo_holiday_managers e a tela de manager_screens.' + _REGEN_PT + _PT,
        'MEASURED GAP. FILE_LLIST::reset_last_offset (0x58f110) returns 0 instead of the last offset\'s address. In the '
        'career nobody reads that eax: regenerate_as_youth_player calls the resets through call_thiscall_1 and drops the '
        'return, as do undo_holiday_managers and the manager_screens screen.' + _REGEN_EN + _EN),
}
