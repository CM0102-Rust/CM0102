# As escapadas da 386a leva (8 ligas ENG ESP ITA FRA BRA JPN AUS USA ate 2004-11-01). As mutacoes que escaparam da
# cadeia (metodo antigo) foram refeitas pelo metodo do save (carreira carregada de 2002-07-15 e confirmacao comparando
# ate a data): rxg_3_segundo_errado foi acusada assim; as tres abaixo escaparam tambem e estao explicadas.

ESCAPADAS = {
    'rx12_14_sem_espera': (
        'MUTACAO FRACA. A mutacao grava STATUS (+0x37) = 0xff em vez de 1 so na primeira linha do par empatado de '
        'create_italian_tiebreak_playoff (ItaSerA::create_tiebreak_playoffs 0x641a70, ItaSerB::create_tiebreak_playoff_stage '
        '0x646bb0; no original 0x641c1b grava 1 na linha i e 0x641c26 na linha i+1). Roda na janela ("rx12_14 italian '
        'tie-break play-off" 2, "cql_4 tiebreak result" 2, "rx12_15 serie b play-off winner" 1). Os unicos leitores entre a '
        'criacao e o resultado do desempate sao as varreduras de ItaSerA/ItaSerB::update_staff_records_for_status (0x641f6d '
        'e 0x64700a, cmp byte [..+0x37], 1), que so perguntam se ainda ha alguma linha com 1. A segunda linha do par continua '
        'com 1, entao a resposta e sempre a mesma, e o vencedor grava 0xff nas duas linhas antes da varredura. '
        'League::update_positions_and_status (0x684cd0) volta logo com complete = 1 e trata 1 e 0xff igual; '
        'find_club_progress e a disputa acham os dois clubes primeiro na Cup_Stage do desempate [inferencia]. A comparacao '
        '(compare_italian_tiebreak_playoff) so roda a original (a rotina monta uma fase) e confere a contagem de empates e '
        'a lista da fase, nao o STATUS. A carreira Rust carregada de 2002-07-15 ate 2004-11-01 e a comparacao do mesmo save '
        '(1e11 comparacoes, 0 divergencias) nao viram diferenca. Reforco barato: um plano puro da varredura (pares, STATUS 1, '
        'pior e melhor posicao possivel) usado pela copia e pelo comparador, conferido contra as escritas da original.',
        'WEAK MUTATION. The mutation writes STATUS (+0x37) = 0xff instead of 1 only on the first row of the tied pair in '
        'create_italian_tiebreak_playoff (ItaSerA::create_tiebreak_playoffs 0x641a70, ItaSerB::create_tiebreak_playoff_stage '
        '0x646bb0; in the original 0x641c1b writes 1 to row i and 0x641c26 to row i+1). It runs in the window ("rx12_14 '
        'italian tie-break play-off" 2, "cql_4 tiebreak result" 2, "rx12_15 serie b play-off winner" 1). The only readers '
        'between the play-off creation and its result are the scans of ItaSerA/ItaSerB::update_staff_records_for_status '
        '(0x641f6d and 0x64700a, cmp byte [..+0x37], 1), which only ask whether some row still holds 1. The pair\'s second '
        'row keeps 1, so the answer never changes, and the winner writes 0xff to both rows before the scan. '
        'League::update_positions_and_status (0x684cd0) returns at once with complete = 1 and treats 1 and 0xff alike; '
        'find_club_progress and the contention check find both clubs in the play-off Cup_Stage first [inference]. The '
        'comparison (compare_italian_tiebreak_playoff) runs only the original (the routine builds a stage) and checks the '
        'tie count and the stage list, not the STATUS. The Rust career loaded from 2002-07-15 to 2004-11-01 and the comparing '
        'run from the same save (1e11 comparisons, 0 divergences) saw no difference. Cheap reinforcement: a pure plan of the '
        'scan (pairs, STATUS 1, worst and best possible position) used by the copy and by the comparer, checked against the '
        'original\'s writes.'),
    'rx10_13_sem_ordenar': (
        'LACUNA MEDIDA. A mutacao tira a ordenacao por reputacao (no original, o qsort com 0x4b07d0, push em 0x92ac27) de '
        'world_club_champ_set_predicted_positions (WorldClubChamp::set_predicted_positions 0x92aba0). Roda uma vez, no '
        'sorteio do Mundial de Clubes de 5/02/2003 ("rx10_13 club world championship predicted" 1). A ordem embaralhada se '
        'apaga: comp_util_shuffle_pointer_array (0x4afb40) faz sempre 36 trocas (72 sorteios, seja qual for o conteudo), e '
        'WorldClubChamp::draw_first_group (0x929aa0) reordena a lista com o qsort 0x92b400, de ordem total (forca do '
        'continente, reputacao e id da nacao, reputacao do clube); so duas inscritas da mesma nacao com a mesma reputacao '
        'fariam diferenca [inferencia]. A posicao prevista (+0x72, Comp_Stats::set_club_final_position 0x4a2540) sai pela '
        'ordem das vagas, mas ninguem le a comp_stats do Mundial: os leitores de +0x72 olham a liga do clube (game.rs, '
        'board_week), a copa continental do clube (set_season_expectations) ou as selecoes (national_finals_stories) '
        '[inferencia]. A comparacao (compare_world_club_champ_set_predicted_positions) so roda a original (ela embaralha), '
        'entao o corpo Rust nunca executa comparando. A carreira Rust carregada de 2002-07-15 ate 2004-11-01 nao viu '
        'diferenca. O proximo sorteio (5/02/2005) passa do teto.',
        'MEASURED GAP. The mutation drops the reputation sort (in the original, the qsort with 0x4b07d0, pushed at 0x92ac27) '
        'from world_club_champ_set_predicted_positions (WorldClubChamp::set_predicted_positions 0x92aba0). It runs once, on '
        'the Club World Championship draw of 5 February 2003 ("rx10_13 club world championship predicted" 1). The shuffled '
        'order is wiped: comp_util_shuffle_pointer_array (0x4afb40) always makes 36 swaps (72 draws whatever the contents), '
        'and WorldClubChamp::draw_first_group (0x929aa0) re-sorts the list with the qsort 0x92b400, a total order '
        '(continent strength, nation reputation and id, club reputation); only two entrants of the same nation with the '
        'same reputation would matter [inference]. The predicted position (+0x72, Comp_Stats::set_club_final_position '
        '0x4a2540) follows the slot order, but nothing reads the Club World Championship comp_stats: the readers of +0x72 '
        'look at the club\'s league (game.rs, board_week), the club\'s continental cup (set_season_expectations) or '
        'national teams (national_finals_stories) [inference]. The comparison '
        '(compare_world_club_champ_set_predicted_positions) runs only the original (it shuffles), so the Rust body never runs '
        'when comparing. The Rust career loaded from 2002-07-15 to 2004-11-01 saw no difference. The next draw (5 February '
        '2005) is past the cap.'),
    'rxg_3_faixa_larga': (
        'MUTACAO FRACA NESTA BASE. A mutacao desce o corte de reputacao da busca aleatoria de WorldClubChamp::pick_entrant '
        '(0x92ae60; no original 5000 em 0x92afb1, piso -2000 em 0x92afb6, sub 1500 em 0x92b029) de 3000 em vez de 1500 por '
        'passada. A busca so roda para continente sem nacao selecionada ou anfitriao de liga nao selecionada. Nas 8 ligas, o '
        'anfitriao de 2003 e a Espanha (escolha fixa 0xfd, selecionada: entra o campeao), e Asia, Oceania, Americas e '
        'Europa tem campeao. So a Africa (vagas 0 e 1) cai na busca, e ela tem 23 clubes de reputacao >= 5000 no banco '
        'inicial: a primeira passada acha 6 ou mais e para nas duas versoes, e o valor mutado nunca e lido [inferencia: as '
        'reputacoes de 2003 nao caem abaixo de 6]. So a Oceania (0 clubes >= 5000, 6 >= 3500, 13 >= 2000) sentiria a '
        'mutacao, e so sem AUS selecionada. A comparacao (compare_world_club_champ_pick_entrant) so roda a original e confere '
        'que a resposta e um clube. A carreira Rust carregada de 2002-07-15 ate 2004-11-01 e a comparacao do mesmo save ate '
        '2004-302 (0 divergencias) nao viram diferenca. Mutacao que a Africa sente: >= threshold -> > threshold (n = 9 '
        'contra 23).',
        'WEAK MUTATION IN THIS BASE. The mutation lowers the reputation cut of WorldClubChamp::pick_entrant\'s random search '
        '(0x92ae60; in the original 5000 at 0x92afb1, floor -2000 at 0x92afb6, sub 1500 at 0x92b029) by 3000 instead of 1500 '
        'per pass. The search only runs for a continent with no selected nation or a host whose league is not selected. In '
        'the 8 leagues the 2003 host is Spain (fixed choice 0xfd, selected: its champion enters), and Asia, Oceania, the '
        'Americas and Europe have a champion. Only Africa (slots 0 and 1) goes to the search, and it has 23 clubs with '
        'reputation >= 5000 in the initial database: the first pass finds 6 or more and stops in both versions, so the '
        'mutated value is never read [inference: 2003 reputations do not fall below 6 such clubs]. Only Oceania (0 clubs '
        '>= 5000, 6 >= 3500, 13 >= 2000) would feel it, and only without AUS selected. The comparison '
        '(compare_world_club_champ_pick_entrant) runs only the original and checks that the answer is a club. The Rust career '
        'loaded from 2002-07-15 to 2004-11-01 and the comparing run from the same save to 2004-302 (0 divergences) saw no '
        'difference. A mutation Africa feels: >= threshold -> > threshold (n = 9 against 23).'),
    'rx12_15_sem_faixas': (
        'LACUNA EXPLICADA (o codigo mutado nao rodou na janela). A mutacao troca as faixas da Serie B (serie_b_zones: campeao 1, acesso 2 nas linhas 1-3, rebaixamento 3 nas linhas 16-19; no original o vetor local montado em 0x646bcc-0x646c33 e lido em 0x646c6d/0x646c71) por zeros so na copia Rust de ItaSerB::create_tiebreak_playoff_stage (0x646bb0). Essa rotina so roda por ItaSerB::advance_stage (0x646b20), e isso so acontece depois que ItaSerB::update_for_date (0x647050) achou um par empatado em pontos numa fronteira de faixa com a sua propria tabela (nao mutada). Na carreira em que a mutacao rodou (impressao 69836157b832840b, a mesma das carreiras Rust x2 da bancada 7) a Serie B nao terminou com empate de fronteira em 2002, 2003 ou 2004 (rx12_15_vencedor_embaixo foi pulada porque "rx12_15 serie b play-off winner" nao rodou), e a base pelo save tambem nao tem "rx12_14 serie b next stage". O ramo marcado na mutacao ("rx12_14 italian tie-break play-off") e comum a Serie A e B, por isso o filtro nao a pulou. Se rodasse, a mutacao seria forte (o jogo do desempate some). A comparacao (compare_ita_ser_b_create_tiebreak_playoff_stage) so roda a original, entao a linha mutada nunca executa comparando. Reforco: marcar a mutacao com "rx12_14 serie b next stage" e provar a copia numa base com empate de fronteira na Serie B',
        'EXPLAINED GAP (the mutated code did not run in the window). The mutation replaces the Serie B bands (serie_b_zones: champion 1, promotion 2 on rows 1-3, relegation 3 on rows 16-19; in the original the local array built at 0x646bcc-0x646c33 and read at 0x646c6d/0x646c71) with zeros only in the Rust copy of ItaSerB::create_tiebreak_playoff_stage (0x646bb0). That routine only runs through ItaSerB::advance_stage (0x646b20), which only happens after ItaSerB::update_for_date (0x647050) found a pair level on points across a band boundary with its own table (not mutated). In the career where the mutation ran (fingerprint 69836157b832840b, the same as the bench 7 Rust x2 careers) Serie B did not end with a boundary tie in 2002, 2003 or 2004 (rx12_15_vencedor_embaixo was skipped because "rx12_15 serie b play-off winner" did not run), and the save base has no "rx12_14 serie b next stage" either. The branch tagged on the mutation ("rx12_14 italian tie-break play-off") is shared by Serie A and B, so the filter did not skip it. Had it run, the mutation would be strong (the play-off match disappears). The comparison (compare_ita_ser_b_create_tiebreak_playoff_stage) runs only the original, so the mutated line never runs when comparing. Reinforcement: tag the mutation with "rx12_14 serie b next stage" and prove the copy on a base with a Serie B boundary tie'),
}
