# As escapadas da 362a leva (carreira com ENG SWE FIN NOR POR ate 2002-08-01, parada em 2002-212; confirmacao comparando
# ate 2001-08-20; a carga do save de ferias em portugues comparando ate 2001-07-27). Os ramos citados sao os da linha
# "ramos na base" do cadeia.txt.

_PT = ' A carreira ate 2002-08-01, a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-08-01, the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'

ESCAPADAS = {
    'cx03_21_final_sem_premio': (
        'LACUNA MEDIDA. Mutacao equivalente: o premio do vencedor da final da chave principal da Copa da Suecia vai de -1 '
        '(parte do fundo) para 0. Essa tabela so existe no Cup_Stage da fase 7, que swe_cup_new_stage constroi com o fundo '
        'de premios 0 (Cup_Stage::Cup_Stage 0x522e00 recebe a14 = 0 e faz set_prize_fund(0)); com o fundo 0, round_prizes '
        '(Cup::pay_round_prize_money 0x522240) da 0 / rodadas / confrontos = 0 ao vencedor, e com 0 nada e pago nem '
        'noticiado. O fundo de 800.000 e so da copa-mae, cujas rodadas usam as tabelas das secoes.' + _PT,
        'MEASURED GAP. Equivalent mutation: the Swedish Cup main draw final winner prize goes from -1 (a share of the fund) '
        'to 0. That table only lives in the stage 7 Cup_Stage, which swe_cup_new_stage builds with a prize fund of 0 '
        '(Cup_Stage::Cup_Stage 0x522e00 gets a14 = 0 and calls set_prize_fund(0)); with a fund of 0, round_prizes '
        '(Cup::pay_round_prize_money 0x522240) gives the winner 0 / rounds / ties = 0, and with 0 nothing is paid or '
        'posted. The 800,000 fund belongs to the parent cup only, whose rounds use the section tables.' + _EN),
    'cx03_22_preliminar_com_importancia_fixa': (
        'LACUNA MEDIDA. Mutacao equivalente: as sete secoes preliminares da Copa da Suecia recebem a importancia fixa 0x14 '
        'em vez de cup.importance_bias(). O SweCup::SweCup (0x88cbb0) nunca muda esse byte (+0x51), que fica com o 0x14 do '
        'Comp::Comp (0x48c580, set_importance(0x14)); no save ele volta gravado com o mesmo valor. Os dois lados passam 0x14.'
        + _PT,
        'MEASURED GAP. Equivalent mutation: the seven Swedish Cup preliminary sections get the fixed importance 0x14 '
        'instead of cup.importance_bias(). SweCup::SweCup (0x88cbb0) never changes that byte (+0x51), which keeps the 0x14 '
        'of Comp::Comp (0x48c580, set_importance(0x14)); from the save it comes back with the same value. Both sides pass '
        '0x14.' + _EN),
    'cx03_22_chave_principal_sem_importancia': (
        'LACUNA MEDIDA. A chave principal da Copa da Suecia (fase 7) criada com a importancia 0 em vez de 0x14. O byte so e '
        'lido por cup_match_importance (0x5221f0): rodada - 6 + 0 fica abaixo de 1 e vira 1, em vez de 14 a 19; quem o usa '
        'no motor e a nota do tecnico (Staff_Records, match_rating_for_manager), importancia x reputacao do adversario/500 '
        'x 8 (reputacao da copa) x pontos x 50 / 100000, somada aos pontos de mes, ano e temporada dos tecnicos. Na '
        'carreira so a 1a rodada da chave (25/9/2001) se joga antes do fim; os pontos menores desses tecnicos nao mudaram o '
        'tecnico do ano sueco de 1/12/2001 (os tres com mais pontos de temporada da Allsvenskan) nem outra decisao '
        '[inferencia pela carreira igual]. A comparacao para em 2001-08-20, antes do sorteio da chave (29/8), e o '
        'comparador de swe_cup_create_main_draw_stage so roda o original.' + _PT,
        'MEASURED GAP. The Swedish Cup main draw (stage 7) built with importance 0 instead of 0x14. The byte is only read by '
        'cup_match_importance (0x5221f0): round - 6 + 0 falls below 1 and becomes 1, instead of 14 to 19; its user in the '
        'engine is the manager rating (Staff_Records, match_rating_for_manager), importance x opponent reputation/500 x 8 '
        '(the cup reputation) x points x 50 / 100000, added to the managers\' month, year and season points. In the career '
        'only the main draw first round (25/9/2001) is played before the end; those managers\' smaller points did not '
        'change the Swedish manager of the year of 1/12/2001 (the three Allsvenskan managers with the most season points) '
        'or any other decision [inference from the identical career]. The comparison stops at 2001-08-20, before the main '
        'draw (29/8), and the swe_cup_create_main_draw_stage comparer runs only the original.' + _EN),
    'cx03_24_texto_com_nome_inteiro': (
        'LACUNA MEDIDA. O texto "{clube} through to {copa} Third Round." (0xa8b4d4, SweCup::build_fate_news_text 0x88d910) '
        'com o nome inteiro da copa em vez do curto. A carreira Rust nao escreve textos de noticia (o ramo "cx03_24 swedish '
        'cup through to the third round" nao aparece na base); na comparacao o texto so sai para um vencedor de secao '
        '(desfecho 1), que so existe depois da 2a rodada das secoes em 27/8/2001, depois de 2001-08-20; a carga em '
        'portugues para em 2001-07-27, o dia da 1a rodada.' + _PT,
        'MEASURED GAP. The text "{club} through to {competition} Third Round." (0xa8b4d4, SweCup::build_fate_news_text '
        '0x88d910) with the cup\'s full name instead of the short one. The Rust career writes no news texts (the branch '
        '"cx03_24 swedish cup through to the third round" is not in the base); in the comparison the text is only written '
        'for a section winner (outcome 1), which only exists after the sections\' second round on 27/8/2001, after '
        '2001-08-20; the Portuguese load stops on 2001-07-27, the first round day.' + _EN),
    'cx03_24_vencedor_da_secao_peso_0x50': (
        'LACUNA MEDIDA. O vencedor de secao preliminar da Copa da Suecia registrado com o peso 0x50 em vez de 0x5a. O peso '
        'so entra nos pontos do tecnico (Staff_Records::add_qualified_for_round_record 0x86bdd0: reputacao da copa ao '
        'quadrado x peso = 64 x 80 em vez de 64 x 90, 640 a menos nos pontos de ano, mes e temporada), igual para todos os '
        'oito vencedores de cada secao (os 64 da chave principal, 27/8/2001). A diferenca uniforme nao mudou a ordem do '
        'tecnico do ano sueco de 1/12/2001 nem outra decisao [inferencia pela carreira igual]. A comparacao para em '
        '2001-08-20 e a carga em portugues em 2001-07-27, antes de haver vencedor de secao.' + _PT,
        'MEASURED GAP. The Swedish Cup preliminary section winner recorded with weight 0x50 instead of 0x5a. The weight '
        'only goes into the manager points (Staff_Records::add_qualified_for_round_record 0x86bdd0: the cup reputation '
        'squared x weight = 64 x 80 instead of 64 x 90, 640 less in the year, month and season points), the same for all '
        'eight winners of every section (the 64 of the main draw, 27/8/2001). The uniform difference did not change the '
        'order of the Swedish manager of the year of 1/12/2001 or any other decision [inference from the identical '
        'career]. The comparison stops at 2001-08-20 and the Portuguese load at 2001-07-27, before any section winner.'
        + _EN),
    'rx12_2_so_premier': (
        'LACUNA MEDIDA. FinlandAwards::update_team_of_the_week (0x5a9930) deixa de montar a equipe da semana da Ykkonen '
        '(premio 13). Essa virtual +0x10 nao e chamada nos testes: a base nao registra o corpo comum ("sx05b_5 team of the '
        'week") nem o da Inglaterra ("sx03_2 england team of the week") nem "sx04c_24 team of the week built" '
        '[inferencia: so as telas pedem a equipe da semana]; e o comparador dela so roda o original.' + _PT,
        'MEASURED GAP. FinlandAwards::update_team_of_the_week (0x5a9930) no longer builds the Ykkonen team of the week '
        '(award 13). That virtual +0x10 is not called in the tests: the base logs neither the shared body ("sx05b_5 team of '
        'the week") nor England\'s ("sx03_2 england team of the week") nor "sx04c_24 team of the week built" [inference: '
        'only the screens ask for the team of the week]; and its comparer runs only the original.' + _EN),
    'sbE_1_cadeia_sem_sul': (
        'LACUNA MEDIDA. FinPrm::process_promotion_relegation_chain (0x596110) deixa de chamar League::promote_and_relegate '
        '(0x689c80) entre a Veikkausliiga e o grupo Sul da Ykkonen (fase 0) e devolve 0. A cadeia roda uma vez na carreira '
        '("sbE_1 finnish promotion and relegation 1"). Em pares, a segunda chamada so troca um rebaixado (status 3) da '
        'Veikkausliiga que a primeira (contra a tabela da Ykkonen) nao trocou; a carreira igual mostra que nao sobrou '
        'nenhum. O resto dela sao as clausulas de nao acesso dos clubes do Sul (CONTRACT_MANAGER::'
        'trigger_non_promotion_clauses 0x4cced0, so com clausula pendente ha 45 dias), que nenhum contrato desses clubes '
        'tinha [inferencia: a regra roda na base, "rx07_1 non-promotion clause", mas a carreira nao mudou]. O retorno e '
        'descartado (promotion_relegation_chain); o comparador so roda o original, e nem a comparacao nem a carga chegam a '
        'virada finlandesa.' + _PT,
        'MEASURED GAP. FinPrm::process_promotion_relegation_chain (0x596110) no longer calls League::promote_and_relegate '
        '(0x689c80) between the Veikkausliiga and the Ykkonen South group (stage 0) and returns 0. The chain runs once in '
        'the career ("sbE_1 finnish promotion and relegation 1"). In pairs, the second call only swaps a Veikkausliiga '
        'relegated club (status 3) the first one (against the Ykkonen table) did not swap; the identical career shows none '
        'was left. The rest of it is the South clubs\' non-promotion clauses (CONTRACT_MANAGER::'
        'trigger_non_promotion_clauses 0x4cced0, only with a clause pending for 45 days), which no contract at those clubs '
        'had [inference: the rule runs in the base, "rx07_1 non-promotion clause", but the career did not change]. The '
        'return value is discarded (promotion_relegation_chain); the comparer runs only the original, and neither the '
        'comparison nor the load reaches the Finnish turnover.' + _EN),
    'sx04c_11_reputacao_menor': (
        'LACUNA MEDIDA. O tecnico do ano da liga portuguesa construido com a reputacao nacional 600 em vez de 6000. O valor '
        'so e lido no dia dos premios (6/6/2002, "sx04c_11 portuguese awards day" roda) por YEAR_AWARD::record_winners e '
        'AWARD::raise_winner_reputation, que para um tecnico so levanta pisos: reputacao atual e nacional pelo menos 6000, '
        '4500 e 3000 para o 1o, 2o e 3o (600, 450 e 300 com a mutacao). Os tres tecnicos premiados ja estavam acima desses '
        'pisos, entao nada mudou [inferencia pela carreira igual]. O comparador de portugal_awards_init so roda o original, '
        'e a carga do save le os premios gravados em vez de construi-los.' + _PT,
        'MEASURED GAP. The Portuguese league manager of the year built with national reputation 600 instead of 6000. The '
        'value is only read on the awards day (6/6/2002, "sx04c_11 portuguese awards day" runs) by YEAR_AWARD::'
        'record_winners and AWARD::raise_winner_reputation, which for a manager only raises floors: current and home '
        'reputation at least 6000, 4500 and 3000 for the 1st, 2nd and 3rd (600, 450 and 300 with the mutation). The three '
        'awarded managers were already above those floors, so nothing changed [inference from the identical career]. The '
        'portugal_awards_init comparer runs only the original, and the save load reads the saved awards instead of '
        'building them.' + _EN),
}
