# As escapadas da 379a leva (carreira ENG SWE FIN NOR POR ate 2002-08-01, base NORMAL, parada em 2002-212).

ESCAPADAS = {
    'sbE_13_zonas_trocadas': (
        'LACUNA MEDIDA. PORTUGUESE_B_TEAM_LIMITS passa as zonas da Segunda Divisao B portuguesa na ordem Centro, Norte, '
        'Sul em vez de Norte, Centro, Sul. A tabela so e lida por por_prm_apply_b_team_promotion_limits (0x7d0320, '
        '"sbE_13 portuguese b team limits" 1: a virada portuguesa, no verao de 2002). A ordem das zonas so decide qual '
        'zona tem o choque de times B resolvido primeiro; sem choque, as tres sao percorridas sem mudar nada [inferencia: '
        'a impressao, as partidas e o banco sairam iguais]. A comparacao (compare_b_team_clashes) so veria a virada, '
        'depois de 2001-08-20; a carga do save nao passa por ela. A carreira ate 2002-08-01 (parada em 2002-212), a '
        'comparacao e a carga em portugues nao viram diferenca.',
        'MEASURED GAP. PORTUGUESE_B_TEAM_LIMITS lists the Portuguese Second Division B zones as Central, North, South '
        'instead of North, Central, South. The table is only read by por_prm_apply_b_team_promotion_limits (0x7d0320, '
        '"sbE_13 portuguese b team limits" 1: the Portuguese turnover, in the summer of 2002). The zone order only decides '
        'which zone gets its B team clash resolved first; with no clash, the three are walked without changing anything '
        '[inference: the fingerprint, matches and bank came out equal]. The comparison (compare_b_team_clashes) would only '
        'see the turnover, after 2001-08-20; the save load does not go through it. The career to 2002-08-01 (stopped at '
        '2002-212), the comparison and the Portuguese load saw no difference.'),
}
