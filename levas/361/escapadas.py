# As escapadas da 361a leva, parte A (carreira so com ENG ate 2002-06-01; confirmacao comparando ate 2001-08-20; a carga
# do save de ferias em portugues comparando ate 2001-07-27, refeita em reconfirmacao_pt.txt depois do alarme falso do
# comparador new_fifa_rankings, com 0 divergencias). Os ramos citados sao os da linha "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'

_TORNEIO_PT = (' Nenhum torneio amistoso existe nos testes: o plano de pre-temporada (Friendly::plan_preseason_tournaments_and_tours, '
               '0x5c3040) pula os torneios enquanto o ano e 2001, o plano de 3 de janeiro de 2002 nao achou anfitriao na base '
               '(o ramo "gra_21 tournament host" nao aparece, "gra_21 tour planned" sim) e o de 24 de junho fica depois de '
               '2002-06-01; o tecnico de ferias nao monta torneio pela tela (Friendly::set_tournament_invite, 0x5c6990). Os '
               'ramos "cx05_12 mini cup built", "cx05_13 mini league built" e "cx05_21 tournament invitation sent" nao '
               'rodaram na base.')
_TORNEIO_EN = (' No friendly tournament exists in the tests: the pre-season plan (Friendly::plan_preseason_tournaments_and_tours, '
               '0x5c3040) skips the tournaments while the year is 2001, the 3 January 2002 plan found no host in the base '
               '(the branch "gra_21 tournament host" is missing, "gra_21 tour planned" is there) and the 24 June one falls '
               'after 2002-06-01; the holiday manager sets up no tournament on the screen (Friendly::set_tournament_invite, '
               '0x5c6990). The branches "cx05_12 mini cup built", "cx05_13 mini league built" and "cx05_21 tournament '
               'invitation sent" did not run in the base.')
_HUMANO_PT = (' A noticia so entra numa caixa quando o tecnico do clube e humano (News::send_to_club_manager 0x7861e0: id do '
              'tecnico >= G_STAFF_COUNT - 16; nos outros clubes o item local e descartado), nenhum dado do jogo a le, e na '
              'comparacao so o original posta (o comparador desta rotina nao roda a copia).')
_HUMANO_EN = (' The news only enters an inbox when the club\'s manager is human (News::send_to_club_manager 0x7861e0: manager '
              'id >= G_STAFF_COUNT - 16; for other clubs the local item is dropped), no game data reads it, and in the '
              'comparison only the original posts (this routine\'s comparer does not run the copy).')

_A = {
    'cx04_10_premio_trocado': (
        'LACUNA MEDIDA. A historia do jogador que credita o tecnico pelo premio (noticia 0xbe3, 0x58a070) com o id do '
        'jogador no lugar do id do premio no slot 10. Rodou 8 vezes na base ("cx04_10 award credit story"), mas o slot 10 '
        'so e lido pelo texto da noticia (news_credits_manager_for_award_text, 0x58a210), que a carreira automatica nao '
        'escreve (so na tela, ou na comparacao com CM_TEXTO_NOTICIAS). Na comparacao a copia so ensaia a historia e '
        'compare_story_post a confronta com a que entra na caixa de um humano; ate 2001-08-20 nenhuma entrou.' + _PT,
        'MEASURED GAP. The story of the player who credits his manager for an award (news 0xbe3, 0x58a070) with the '
        'player\'s id instead of the award\'s id in slot 10. It ran 8 times in the base ("cx04_10 award credit story"), '
        'but slot 10 is only read by the news text (news_credits_manager_for_award_text, 0x58a210), which the automatic '
        'career never writes (only on screen, or in the comparison with CM_TEXTO_NOTICIAS). In the comparison the copy '
        'only rehearses the story and compare_story_post checks it against the one that enters a human\'s inbox; up to '
        '2001-08-20 none did.' + _EN),
    'cx05_12_banco_5': (
        'LACUNA MEDIDA. O mini torneio amistoso (MiniCup::MiniCup, 0x765bf0) com 5 reservas relacionados em vez de 9. O '
        'construtor so roda quando todos os convidados de um torneio amistoso aceitam.' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The friendly mini cup (MiniCup::MiniCup, 0x765bf0) with 5 substitutes named instead of 9. The '
        'constructor only runs when every guest of a friendly tournament accepts.' + _TORNEIO_EN + _EN),
    'cx05_12_final_dois_dias_depois': (
        'LACUNA MEDIDA. A final do mini torneio dois dias depois das semifinais em vez de no dia seguinte '
        '(MiniCup::create_round_table, 0x765f70; o ramo "cx05_12 mini cup rounds" nao rodou na base).' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The mini cup final two days after the semi-finals instead of the next day '
        '(MiniCup::create_round_table, 0x765f70; the branch "cx05_12 mini cup rounds" did not run in the base).'
        + _TORNEIO_EN + _EN),
    'cx05_12_estadio_do_segundo': (
        'LACUNA MEDIDA. O mini torneio no estadio do segundo clube da lista em vez do anfitriao (MiniCup::MiniCup, '
        '0x765bf0).' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The mini cup at the ground of the second club of the list instead of the host\'s (MiniCup::MiniCup, '
        '0x765bf0).' + _TORNEIO_EN + _EN),
    'cx05_13_banco_5': (
        'LACUNA MEDIDA. A mini liga amistosa com 5 reservas relacionados em vez de 9 (mini_league_rules, usada por '
        'MiniLeague::MiniLeague 0x766500 e MiniLeague::set_up_rules 0x766db0; nem "cx05_13 mini league built" nem '
        '"cx05_17 mini league rules" rodaram na base).' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The friendly mini league with 5 substitutes named instead of 9 (mini_league_rules, used by '
        'MiniLeague::MiniLeague 0x766500 and MiniLeague::set_up_rules 0x766db0; neither "cx05_13 mini league built" nor '
        '"cx05_17 mini league rules" ran in the base).' + _TORNEIO_EN + _EN),
    'cx05_13_rodada_a_cada_dois_dias': (
        'LACUNA MEDIDA. A mini liga com uma rodada a cada dois dias em vez de uma por dia (MiniLeague::create_schedule, '
        '0x766970; o ramo "cx05_13 mini league schedule" nao rodou na base).' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The mini league with one round every two days instead of one a day (MiniLeague::create_schedule, '
        '0x766970; the branch "cx05_13 mini league schedule" did not run in the base).' + _TORNEIO_EN + _EN),
    'cx05_13_clubes_trocados': (
        'LACUNA MEDIDA. As linhas da tabela da mini liga com os clubes trocados aos pares (MiniLeague::alloc_table, '
        '0x766bf0, chamada so na construcao da mini liga).' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The mini league table rows with the clubs swapped in pairs (MiniLeague::alloc_table, 0x766bf0, '
        'called only when the mini league is built).' + _TORNEIO_EN + _EN),
    'cx05_21_sem_pendente': (
        'LACUNA MEDIDA. O torneio amistoso nao volta para a lista de pendentes ao mandar os convites '
        '(Friendly::send_tournament_invitations, 0x5c5310). A rotina so e chamada pela criacao de um torneio da maquina '
        '(0x5c3be0), pela resposta de um convidado que recusa e pela tela de convites; nenhuma roda nos testes.'
        + _TORNEIO_PT + _PT,
        'MEASURED GAP. The friendly tournament is not put back on the pending list when the invitations go out '
        '(Friendly::send_tournament_invitations, 0x5c5310). The routine is only called by the creation of a computer '
        'tournament (0x5c3be0), by the reply of a guest who refuses and by the invitations screen; none runs in the '
        'tests.' + _TORNEIO_EN + _EN),
    'cx05_21_guarda_a_pontuacao': (
        'LACUNA MEDIDA. O substituto de um convidado que recusou guarda a pontuacao sorteada em vez da faixa do clube '
        '(Friendly::pick_replacement_invitee, 0x5c6350). So roda quando um convidado recusa um torneio de anfitriao da '
        'maquina (o ramo "cx05_21 replacement invitee" nao rodou na base).' + _TORNEIO_PT + _PT,
        'MEASURED GAP. The replacement for a guest who refused keeps the drawn score instead of the club\'s band '
        '(Friendly::pick_replacement_invitee, 0x5c6350). It only runs when a guest refuses a tournament with a computer '
        'host (the branch "cx05_21 replacement invitee" did not run in the base).' + _TORNEIO_EN + _EN),
    'cx10_5_interditado_nao_enviado': (
        'LACUNA MEDIDA. A noticia de que o fiscal interditou parte do estadio (0x177a, finance_post_stand_closed_news '
        '0x59f900) montada e nao enviada. Mesmo enviada, ela so chegaria ao clube do tecnico humano, e nenhuma '
        'interdicao caiu nele.' + _HUMANO_PT + _PT,
        'MEASURED GAP. The news that the safety inspector closed part of the ground (0x177a, '
        'finance_post_stand_closed_news 0x59f900) built and not sent. Even when sent it only reaches the human '
        'manager\'s club, and no closure fell on it.' + _HUMANO_EN + _EN),
    'cx10_6_credores_clube_seguinte': (
        'LACUNA MEDIDA. A noticia de que os credores estao satisfeitos (0x1783, finance_post_receivers_appeased_news '
        '0x5a02f0) mandada ao tecnico do clube seguinte na tabela. Rodou uma vez na base ("cx10_6 receivers appeased '
        'news"), com um clube que, como o seguinte, nao era do tecnico humano: as duas entregas nao fazem nada.'
        + _HUMANO_PT + _PT,
        'MEASURED GAP. The news that the receivers are satisfied (0x1783, finance_post_receivers_appeased_news '
        '0x5a02f0) sent to the manager of the next club in the table. It ran once in the base ("cx10_6 receivers '
        'appeased news"), with a club that, like the next one, was not the human manager\'s: both deliveries do nothing.'
        + _HUMANO_EN + _EN),
    'cx10_7_obras_motivo_trocado': (
        'LACUNA MEDIDA. O corpo da noticia de obras do estadio canceladas com os motivos trocados (falta de verba x '
        'licenca negada; FinanceTable::write_works_cancelled_news_text, 0x59fb90). A noticia (0x1788) so e postada no fim '
        'de temporada de um clube (FinanceTable::season_end_club_update, por 0x59fae0), depois de 2001-08-20 e de '
        '2001-07-27, e a carreira automatica nao escreve textos de noticia (so a comparacao, com CM_TEXTO_NOTICIAS); o '
        'ramo "cx10_7 stadium works cancelled body" nao rodou na base.' + _PT,
        'MEASURED GAP. The body of the stadium works cancelled news with the reasons swapped (lack of funds vs planning '
        'refused; FinanceTable::write_works_cancelled_news_text, 0x59fb90). The news (0x1788) is only posted at a club\'s '
        'season end (FinanceTable::season_end_club_update, through 0x59fae0), after 2001-08-20 and 2001-07-27, and the '
        'automatic career writes no news texts (only the comparison does, with CM_TEXTO_NOTICIAS); the branch "cx10_7 '
        'stadium works cancelled body" did not run in the base.' + _EN),
}

# As escapadas da 361a leva, parte B (carreira com ENG ate 2002-06-01, parada em 2002-151; confirmacao comparando ate
# 2001-08-20 e a carga do save de ferias em portugues comparando ate 2001-07-27).

_PT = ' A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'
_TEXTO_PT = (' Os escritores de texto so rodam na comparacao (CM_TEXTO_NOTICIAS, ligado pelo CM_TEXTOS=1 do cadeia.sh), quando '
             'a noticia e postada; a carreira Rust nao escreve textos.')
_TEXTO_EN = (' The text writers only run in the comparison (CM_TEXTO_NOTICIAS, switched on by cadeia.sh\'s CM_TEXTOS=1), when '
             'the news item is posted; the Rust career writes no texts.')
_FIM_PT = (' A noticia so e postada por season_end_club_update (0x59cfa0), no fim de temporada de uma nacao '
           '(fin_prm_end_season_for_nation, 0x59cdd0), que nao chega ate 2001-08-20 (dia 231): nas carreiras da cadeia '
           'seguinte, com mais nacoes ativas, o primeiro fim de temporada com dividendo e 2001-238 e as primeiras obras de '
           'cadeiras 2002-008.')
_FIM_EN = (' The news is only posted by season_end_club_update (0x59cfa0), at a nation\'s season end '
           '(fin_prm_end_season_for_nation, 0x59cdd0), which does not come by 2001-08-20 (day 231): in the next chain\'s '
           'careers, with more nations active, the first season end with a dividend is 2001-238 and the first seating '
           'works 2002-008.')
_BOOST_PT = (' A noticia 0x1779 sai de try_finance_boost_event (0x59e050) na passada semanal das financas; com uma noticia desse '
             'tipo postada, a comparacao, que escreve e compara texto e ligacoes, divergiria: nenhuma saiu ate 2001-08-20 nem '
             'nos 3 dias da carga.')
_BOOST_EN = (' News 0x1779 comes from try_finance_boost_event (0x59e050) in the weekly finance pass; with one of that kind '
             'posted, the comparison, which writes and compares the text and the links, would diverge: none came by '
             '2001-08-20 nor in the 3 days of the load.')

_B = {
    'cx10_7_leste_sem_lugares': (
        'LACUNA MEDIDA. O corpo da noticia de arquibancada interditada (write_stand_closed_news_text, 0x59f9c0) no caso da '
        'geral leste mostra a capacidade sem descontar os lugares fechados. A noticia 0x177a so sai de '
        'process_club_finance_events (0x59ed70) com o aperto acima de 50, e o ramo da geral leste (tipo 0: as cadeiras nao '
        'cobrem os lugares fechados) nao foi alcancado; com ele, os lugares (pelo menos 270) mudariam o texto.'
        + _TEXTO_PT + _PT,
        'MEASURED GAP. The body of the stand closed news (write_stand_closed_news_text, 0x59f9c0) in the east terrace case '
        'shows the capacity without taking off the closed places. News 0x177a only comes from process_club_finance_events '
        '(0x59ed70) with the squeeze above 50, and the east terrace branch (kind 0: the seating does not cover the closed '
        'places) was not reached; with it, the places (at least 270) would change the text.'
        + _TEXTO_EN + _EN),
    'cx10_8_dividendo_formato_6': (
        'LACUNA MEDIDA. O valor do dividendo (write_dividend_news_text, 0x59feb0) formatado com as flags 6 (o valor inteiro, '
        'flag 2 de cash_format_money) em vez de 4 (abreviado).' + _FIM_PT + _TEXTO_PT + _PT,
        'MEASURED GAP. The dividend amount (write_dividend_news_text, 0x59feb0) formatted with flags 6 (the whole amount, '
        'cash_format_money flag 2) instead of 4 (abbreviated).' + _FIM_EN + _TEXTO_EN + _EN),
    'cx10_8_obras_cadeiras_como_geral': (
        'LACUNA MEDIDA. O corpo da noticia de obras do estadio (write_stadium_works_news_text, 0x5a0050) do tipo 3 (cadeiras '
        'instaladas) com a linha do tipo 2 (area de pe). O tipo 3 so e postado pelas cadeiras do fim de temporada (ramo '
        '"cqc_1 seats", 8 vezes na carreira Rust, sem texto).' + _FIM_PT + _TEXTO_PT + _PT,
        'MEASURED GAP. The body of the stadium works news (write_stadium_works_news_text, 0x5a0050) of kind 3 (seats '
        'installed) with the kind 2 line (standing area). Kind 3 is only posted by the season end seating (branch "cqc_1 '
        'seats", 8 times in the Rust career, without text).' + _FIM_EN + _TEXTO_EN + _EN),
    'cx10_9_credores_nome_curto': (
        'LACUNA MEDIDA. O corpo da noticia de credores satisfeitos (write_receivers_appeased_news_text, 0x5a0380) com o nome '
        'curto do clube em vez do longo. A noticia 0x1783 so sai de leave_crisis, quando um clube em crise (estado 1) volta '
        'a faixa 0 ou acima: o ramo "cx10_6 receivers appeased news" roda uma vez na carreira Rust (sem texto), e a crise '
        'mais cedo comeca em 2001-212 (cx10_5_crise_sem_sorteio divergiu ali); a saida dela nao veio ate 2001-08-20 (a '
        'comparacao veria o nome trocado, salvo um clube de nome longo igual ao curto; o dia exato nao foi medido).'
        + _TEXTO_PT + _PT,
        'MEASURED GAP. The body of the receivers appeased news (write_receivers_appeased_news_text, 0x5a0380) with the '
        'club\'s short name instead of the long one. News 0x1783 only comes from leave_crisis, when a club in crisis '
        '(state 1) is back to band 0 or above: branch "cx10_6 receivers appeased news" runs once in the Rust career '
        '(without text), and the earliest crisis starts on 2001-212 (cx10_5_crise_sem_sorteio diverged there); its end did '
        'not come by 2001-08-20 (the comparison would see the swapped name, unless the club\'s long and short names are '
        'equal; the exact day was not measured).' + _TEXTO_EN + _EN),
    'cx10_9_planos_tipos_trocados': (
        'LACUNA MEDIDA. O corpo da noticia de planos para o estadio (write_ground_upgrade_plans_news_text, 0x5a04c0) do tipo '
        '0 (reformar) com a linha do tipo 1 (ampliar). A noticia 0x1780 so sai de upgrade_stadium_for_league (0x599e00), '
        'chamada por move_club_to_division (0x6830b0, na virada de divisao) e pelo clube da Conference poupado '
        '(eng_prm): o ramo "cpm_3 change division" nao rodou na carreira ate 2002-05-31.' + _TEXTO_PT + _PT,
        'MEASURED GAP. The body of the ground upgrade plans news (write_ground_upgrade_plans_news_text, 0x5a04c0) of kind 0 '
        '(redevelop) with the kind 1 line (enlarge). News 0x1780 only comes from upgrade_stadium_for_league (0x599e00), '
        'called by move_club_to_division (0x6830b0, at the division change) and for the reprieved Conference club '
        '(eng_prm): branch "cpm_3 change division" did not run in the career to 2002-05-31.' + _TEXTO_EN + _EN),
    'cx15_4_continente_menor_primeiro': (
        'LACUNA MEDIDA. A ordem das sedes neutras de um continente (stadium_compare_venues_by_continent, 0x85e320) com a '
        'menor capacidade primeiro. O unico leitor e find_available_venue (0x85c800), chamada por set_fixture_venue '
        '(0x85c260) quando a competicao nao tem pais-sede nem nacao; isso so acontece a partir de 2002-060 (nas carreiras '
        'da cadeia seguinte), depois da comparacao (o comparador da ordem acusaria o sinal invertido). Na carreira Rust a '
        'ordem rodou (131072 comparacoes) e a impressao, os sorteios, as partidas e o banco ficaram iguais: a sede '
        'escolhida para esses jogos neutros nao chega a nada medido (qual sede saiu nao foi medido).' + _PT,
        'MEASURED GAP. The order of one continent\'s neutral venues (stadium_compare_venues_by_continent, 0x85e320) with '
        'the smallest capacity first. Its only reader is find_available_venue (0x85c800), called by set_fixture_venue '
        '(0x85c260) when the competition has no host country nor nation; that only happens from 2002-060 on (in the next '
        'chain\'s careers), after the comparison (the order\'s comparer would catch the reversed sign). In the Rust career '
        'the order ran (131072 comparisons) and the fingerprint, the draws, the matches and the database stayed equal: '
        'the venue chosen for those neutral matches reaches nothing measured (which venue came out was not measured).'
        + _EN),
    'cx15_7_sem_ligacao_da_competicao': (
        'LACUNA MEDIDA. O texto da noticia de inscricao europeia (write_euro_registration_news_text) sem a ligacao da '
        'competicao. A noticia 0x19 so e mandada por send_euro_registration_news (0x85b020) a um clube de tecnico humano '
        'numa competicao europeia: o ramo "cx15_6 euro registration news" nao rodou na carreira ate 2002-05-31 (a cadeia o '
        'registra como ramo que nao rodou na base), e a carga para em 2001-07-27, antes do prazo de 1 de agosto.'
        + _TEXTO_PT + _PT,
        'MEASURED GAP. The text of the European registration news (write_euro_registration_news_text) without the '
        'competition\'s link. News 0x19 is only sent by send_euro_registration_news (0x85b020) to a human-managed club in a '
        'European competition: branch "cx15_6 euro registration news" did not run in the career to 2002-05-31 (the chain '
        'logs it as a branch the base did not run), and the load stops on 2001-07-27, before the 1 August deadline.'
        + _TEXTO_EN + _EN),
    'sbA_3_limite_trocado': (
        'LACUNA MEDIDA. No corpo da noticia de dinheiro da diretoria (write_finance_boost_news_text, 0x59f3e0) do tipo 1 '
        '(verba para transferencias), o teste do segundo valor contra reputacao ao quadrado x 0.025 invertido.'
        + _BOOST_PT + _TEXTO_PT + _PT,
        'MEASURED GAP. In the body of the board finance news (write_finance_boost_news_text, 0x59f3e0) of kind 1 (transfer '
        'funds), the test of the second amount against reputation squared x 0.025 reversed.' + _BOOST_EN + _TEXTO_EN + _EN),
    'sbA_3_plc_sem_ligacao': (
        'LACUNA MEDIDA. No corpo da noticia do tipo 7 (o clube vira sociedade anonima, write_finance_boost_news_text, '
        '0x59f3e0), sem a ligacao do clube.' + _BOOST_PT + _TEXTO_PT + _PT,
        'MEASURED GAP. In the body of the kind 7 news (the club becomes a PLC, write_finance_boost_news_text, 0x59f3e0), '
        'without the club\'s link.' + _BOOST_EN + _TEXTO_EN + _EN),
    'sbA_3_patrocinio_com_acoes': (
        'LACUNA MEDIDA. No corpo da noticia do tipo 6 (novo patrocinio, write_finance_boost_news_text, 0x59f3e0), a linha do '
        'tipo 5 (emissao de acoes).' + _BOOST_PT + _TEXTO_PT + _PT,
        'MEASURED GAP. In the body of the kind 6 news (new sponsorship, write_finance_boost_news_text, 0x59f3e0), the kind 5 '
        'line (share issue).' + _BOOST_EN + _TEXTO_EN + _EN),
    'sbI_2_amistosos_dia_b': (
        'LACUNA MEDIDA. O segundo dia de planejamento da pre-temporada dos amistosos (friendly::PRESEASON_PLAN_DAY_B, '
        'gravado por new_friendly, 0x5c1f80) em 10 de janeiro em vez de 3. Na comparacao e na carga so o construtor '
        'original roda (compare_new_friendly), entao a mutacao so roda na carreira Rust; la o planejamento de janeiro '
        '(friendly_update_for_date, 0x5c2460; plan_ai_preseason_friendlies, 0x5c27a0) passa de 2002-002 para 2002-009 sem '
        'mudar sorteios nem impressao: em janeiro ele nao planeja nada nem sorteia (as janelas de set_friendly_windows '
        'saem do inicio da liga ativa, ja passado).' + _PT,
        'MEASURED GAP. The second pre-season planning day of the friendlies (friendly::PRESEASON_PLAN_DAY_B, written by '
        'new_friendly, 0x5c1f80) on 10 January instead of 3. In the comparison and the load only the original '
        'constructor runs (compare_new_friendly), so the mutation only runs in the Rust career; there the January planning '
        '(friendly_update_for_date, 0x5c2460; plan_ai_preseason_friendlies, 0x5c27a0) moves from 2002-002 to 2002-009 '
        'without changing the draws or the fingerprint: in January it plans nothing and draws nothing (the windows of '
        'set_friendly_windows come from the active league\'s start, already past).' + _EN),
    'sbI_2_sedes_56': (
        'LACUNA MEDIDA. A tabela de sedes (new_host_country, 0x5f97c0) com 56 entradas em vez de 57: a ultima escrita por '
        'init_default_table (0x5f9970) e a Copa das Confederacoes de ano 0 com sede fixa na Coreia do Sul, que fica de fora '
        'das buscas. Na comparacao so o construtor original roda e a carga le o HostCountry.tmp; so a carreira Rust a '
        'alcanca. Repetida sozinha (02/12, carreira curta ate 2001-01-10): mesmos sorteios e mesma impressao '
        'da base; o sorteio a menos e o da montagem da tabela, que a contagem e a semente da carreira nao veem.' + _PT,
        'MEASURED GAP. The host table (new_host_country, 0x5f97c0) with 56 entries instead of 57: the last one written by '
        'init_default_table (0x5f9970) is the year-0 Confederations Cup with South Korea as the fixed host, left out of the '
        'searches. In the comparison only the original constructor runs and the load reads HostCountry.tmp; only the Rust '
        'career reaches it. Re-run alone (02/12, short career to 2001-01-10): same draws and same fingerprint as the base; '
        'the missing draw is the table set-up one, which the career count and seed do not see.' + _EN),
}

ESCAPADAS = {**_A, **_B}
