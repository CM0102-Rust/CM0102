# As escapadas da 363a leva (carreira com ENG POL TUR GRE HRV RUS ate 2002-08-01, parada em 2002-212). A primeira
# cadeia (cadeia_parada.txt) parou a confirmacao comparando de cada mutacao na divergencia falsa do comparador de
# pol_first_create_second_group_stage (corrigido: as linhas da fase em qualquer ordem); a cadeia refeita (cadeia.txt)
# confirmou de novo: sx19_9_russia_ciclo_de_tres e sx19_10_segundo_amarelo passaram a ser acusadas, estas 6 seguem
# escapando tambem na comparacao e na carga em portugues. Os ramos citados sao os da linha "ramos na base".

_PT = ' A carreira ate 2002-08-01, a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-08-01, the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'

ESCAPADAS = {
    'rx12_13_croacia_sem_primeira': (
        'LACUNA MEDIDA. CroatiaAwards::update_team_of_the_week (0x5184d0) deixa de montar a equipe da semana da Primeira '
        'Divisao croata (premio 0). Essa virtual +0x10 nao e chamada nos testes: a base nao registra o corpo comum '
        '("sx05b_5 team of the week") nem "sx03_2 england team of the week" nem "sx04c_24 team of the week built" '
        '[inferencia: so as telas pedem a equipe da semana]; o comparador so roda o original.' + _PT,
        'MEASURED GAP. CroatiaAwards::update_team_of_the_week (0x5184d0) no longer builds the Croatian First Division '
        'team of the week (award 0). That virtual +0x10 is not called in the tests: the base logs neither the shared body '
        '("sx05b_5 team of the week") nor "sx03_2 england team of the week" nor "sx04c_24 team of the week built" '
        '[inference: only the screens ask for the team of the week]; the comparer runs only the original.' + _EN),
    'rx12_13_grecia_so_primeira': (
        'LACUNA MEDIDA. GreeceAwards::update_team_of_the_week (0x5ece90) deixa de montar a equipe da semana da Segunda '
        'Divisao grega (premio 6). Como na croata: a virtual +0x10 nao e chamada nos testes (nem "sx05b_5 team of the '
        'week" nem os ramos irmaos na base) [inferencia: so as telas a pedem]; o comparador so roda o original.' + _PT,
        'MEASURED GAP. GreeceAwards::update_team_of_the_week (0x5ece90) no longer builds the Greek Second Division team of '
        'the week (award 6). As with the Croatian one: the virtual +0x10 is not called in the tests (neither "sx05b_5 team '
        'of the week" nor its sibling branches in the base) [inference: only the screens ask for it]; the comparer runs '
        'only the original.' + _EN),
    'cx03_6_premio_copa_da_polonia': (
        'LACUNA MEDIDA. PolCup::set_up_rounds (0x7c8a50, a mesma virtual +0x8c da Copa da Turquia) poe o fundo de premios '
        'em 700.000 em vez de 600.000. Ela so roda na virada da copa (start_new_cup_season; "cx03_6 cup rounds with a '
        '600,000 prize fund" 2 vezes = as viradas polonesa e turca de 2002); na criacao do jogo o construtor grava os '
        '600.000 direto (construct_east_nation_cup). O fundo so e lido por round_prizes (Cup::pay_round_prize_money '
        '0x522240) quando o premio da rodada e -1: a Copa da Polonia tem premios fixos (0 e 500.000 na final) e nunca o '
        'le; a da Turquia usa -1, mas a 1a rodada de 2002/03 e em 25/10/2002, depois do fim da carreira. O comparador '
        '(lado a lado, confere o fundo) so rodaria na virada, depois de 2001-08-20.' + _PT,
        'MEASURED GAP. PolCup::set_up_rounds (0x7c8a50, the same virtual +0x8c as the Turkish Cup\'s) sets the prize fund '
        'to 700,000 instead of 600,000. It only runs at the cup turnover (start_new_cup_season; "cx03_6 cup rounds with a '
        '600,000 prize fund" twice = the Polish and Turkish 2002 turnovers); at game creation the constructor writes the '
        '600,000 directly (construct_east_nation_cup). The fund is only read by round_prizes (Cup::pay_round_prize_money '
        '0x522240) when a round prize is -1: the Polish Cup has fixed prizes (0, and 500,000 in the final) and never reads '
        'it; the Turkish one uses -1, but its 2002/03 first round is on 25/10/2002, after the career ends. The comparer '
        '(side by side, checks the fund) would only run at the turnover, after 2001-08-20.' + _EN),
    'cx13_7_sem_esperar_a_primeira': (
        'LACUNA MEDIDA. PolSecond::advance_stage (0x7cc1c0) deixa de esperar a Primeira Divisao polonesa ficar completa. '
        'Na carreira ela passa uma vez ("cx13_7 polish second next stage" 1), quando a Segunda acaba (ultima rodada em '
        '27/5/2002, POL_SECOND_ROUNDS_2001), e a Primeira ja acabou (ultima rodada da fase final em 18/5/2002, '
        'POL_FIRST_FINAL_ROUNDS): a condicao era verdadeira de qualquer jeito, e a mutacao e equivalente nesta carreira. '
        'O comparador so roda o original.' + _PT,
        'MEASURED GAP. PolSecond::advance_stage (0x7cc1c0) no longer waits for the Polish First Division to be complete. '
        'In the career it goes through once ("cx13_7 polish second next stage" 1), when the Second ends (last round on '
        '27/5/2002, POL_SECOND_ROUNDS_2001), and the First had already ended (last final stage round on 18/5/2002, '
        'POL_FIRST_FINAL_ROUNDS): the condition was true anyway, so the mutation is equivalent in this career. The '
        'comparer runs only the original.' + _EN),
    'cx14_5_tabela_invertida': (
        'LACUNA MEDIDA. Mutacao equivalente: TurSecondB::create_table (0x9002c0) grava os dez clubes do 1o grupo da '
        'Categoria B em ordem inversa (linha 9 - k). Os dois chamadores (TurSecondB::TurSecondB 0x8ff4c0 e '
        'start_new_season 0x900500; "cx14_5 category b table" 2) chamam League::sort_table(0) (0x6827d0) logo depois, '
        'antes de League::create_fixtures; o qsort com league_compare_table_rows (0x683210) ordena tabela sem jogos pelo '
        'id do clube, uma ordem total, entao a ordem de entrada se perde. O comparador so roda o original.' + _PT,
        'MEASURED GAP. Equivalent mutation: TurSecondB::create_table (0x9002c0) writes the ten clubs of Category B group 1 '
        'in reverse order (row 9 - k). Both callers (TurSecondB::TurSecondB 0x8ff4c0 and start_new_season 0x900500; '
        '"cx14_5 category b table" 2) call League::sort_table(0) (0x6827d0) right after, before League::create_fixtures; '
        'the qsort with league_compare_table_rows (0x683210) orders a table without matches by club id, a total order, so '
        'the input order is lost. The comparer runs only the original.' + _EN),
    'cx14_10_final_semifinal': (
        'LACUNA MEDIDA (A CONFIRMAR). A final do play-off da Categoria B turca (30/5/2002, categoria 5, '
        'CATEGORY_B_PLAY_OFF) leva o codigo de rodada 0x82 (semifinal) em vez de 0x96. O play-off e montado e jogado na '
        'carreira ("cx14_7 category b play-off" 1, "cx14_10 category b play-off calendar" 1). Os leitores de 0x96: '
        'MANAGER_MANAGER::update_board_confidence_after_match (0x695240: pisos so com reputacao da competicao > 5; o teto '
        'de confianca do perdedor da final de play-off com expectativa de acesso), Club_Records::update_records_for_match '
        '(0x444930: reputacao x1,5, que so pesa a partir de 5 em favoured_by_points) e Stadium::calculate_match_attendance '
        '(0x85cba0: piso do fator de publico 2,75/3,5 na final de categoria 5, 0,1 fora dela). A carreira igual indica '
        'que nada disso chegou ao estado medido [inferencia: reputacao baixa da Categoria B, publico limitado pela '
        'capacidade e confianca da diretoria fora do banco; nao provado]. O play-off e depois de 2001-08-20.' + _PT,
        'MEASURED GAP (TO BE CONFIRMED). The Turkish Category B play-off final (30/5/2002, category 5, '
        'CATEGORY_B_PLAY_OFF) gets the round code 0x82 (semi-final) instead of 0x96. The play-off is built and played in '
        'the career ("cx14_7 category b play-off" 1, "cx14_10 category b play-off calendar" 1). The readers of 0x96: '
        'MANAGER_MANAGER::update_board_confidence_after_match (0x695240: floors only with competition reputation > 5; the '
        'confidence cap of the losing play-off finalist expected to go up), Club_Records::update_records_for_match '
        '(0x444930: reputation x1.5, which only counts from 5 in favoured_by_points) and '
        'Stadium::calculate_match_attendance (0x85cba0: crowd factor floor 2.75/3.5 in a category 5 final, 0.1 '
        'otherwise). The identical career says none of it reached the measured state [inference: low Category B '
        'reputation, crowd capped by capacity and board confidence outside the bank hash; not proven]. The play-off is '
        'after 2001-08-20.' + _EN),
}
