# As escapadas da 372a leva (carreira ENG BEL HOL GER DEN ate 2002-06-01, parada em 2002-151).

ESCAPADAS = {
    'cx10_10_regional_sem_impar': (
        'LACUNA MEDIDA. GerRegional::set_club_progress (0x5de2a0) grava os tres codigos de progresso como 2c em vez de '
        '2c - 1 na entrada do clube na estatistica da Regionalliga (store_club_progress). Esses bytes (atual, melhor, '
        'pior) da comp_stats sao lidos por telas e decisoes de liga; o leitor da simulacao, '
        'Comp::is_club_still_in_contention (0x48f150, melhor == pior != 0), da a mesma resposta, porque 2b == 2w se e '
        'so se 2b - 1 == 2w - 1 e os codigos (1..36) nunca dao 0. O banco da carreira nao hasheia a comp_stats '
        '[inferencia, pelo game_blocks do simulation.rs]. A rotina nao tem contador de ramo; o comparador '
        '(compare_club_progress, lado a lado) acusaria, e nao acusou ate 2001-08-20 [inferencia: a Regionalliga nao '
        'grava progresso antes disso]. A carreira ate 2002-06-01 (parada em 2002-151), a comparacao ate 2001-08-20 e '
        'a carga em portugues nao viram diferenca.',
        'MEASURED GAP. GerRegional::set_club_progress (0x5de2a0) writes the three progress codes as 2c instead of 2c - 1 '
        'into the club\'s Regionalliga statistics entry (store_club_progress). These comp_stats bytes (current, best, '
        'worst) are read by screens and league decisions; the simulation\'s reader, Comp::is_club_still_in_contention '
        '(0x48f150, best == worst != 0), gives the same answer, because 2b == 2w exactly when 2b - 1 == 2w - 1 and the '
        'codes (1..36) never give 0. The career bank does not hash comp_stats [inference, from game_blocks in '
        'simulation.rs]. The routine has no branch counter; the comparer (compare_club_progress, side by side) would '
        'catch it, and did not before 2001-08-20 [inference: the Regionalliga writes no progress before then]. The '
        'career to 2002-06-01 (stopped at 2002-151), the comparison to 2001-08-20 and the Portuguese load saw no '
        'difference.'),
}
