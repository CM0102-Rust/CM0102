# As escapadas da 349a leva (carreira com as 8 ligas ate 2002-08-01; confirmacao comparando ate 2001-08-20 e a carga do
# save de ferias em portugues).

ESCAPADAS = {
    'sx04c_1_reputacao_menor': (
        'LACUNA MEDIDA. O jogador do ano da Serie A com a reputacao minima de 500 em vez de 8500: o escolhido da carreira de '
        'teste ja passa de 8500, entao o piso nao muda o premio. A carreira ate 2002-08-01, a comparacao ate 2001-08-20 e a '
        'carga em portugues nao viram diferenca.',
        'MEASURED GAP. The Serie A player of the year with a minimum reputation of 500 instead of 8500: the test career\'s '
        'winner is already above 8500, so the floor does not change the award. The career to 2002-08-01, the comparison to '
        '2001-08-20 and the Portuguese load saw no difference.'),
    'rx11_8_equipe_do_ano': (
        'LACUNA MEDIDA. A equipe da semana francesa nao roda na carreira ate 2002-08-01 (ramo "rx11_8 french team of the '
        'week" zerado na base): a mutacao foi pulada.',
        'MEASURED GAP. The French team of the week does not run in the career to 2002-08-01 (branch "rx11_8 french team of '
        'the week" at zero in the base): the mutation was skipped.'),
    'cx01_13_grupo_pelo_indice': (
        'LACUNA MEDIDA, PROVADA PELO INVERSO. O texto "classificou-se no grupo" da Copa dos Campeoes so e escrito no modo '
        'comparando (CM_TEXTOS), nunca na carreira em modo Rust: a mutacao foi pulada. E o defeito que ela devolve (o '
        'indice do estagio no lugar do estagio do grupo, 0x426032) foi achado justamente pelo jogo real comparando da '
        'primeira cadeia desta leva (10 divergencias), e o jogo real da cadeia refeita, com a correcao, compara o mesmo texto.',
        'MEASURED GAP, PROVEN THE OTHER WAY ROUND. The Champions Cup "qualified in the group" text is only written in '
        'comparison mode (CM_TEXTOS), never in the Rust-mode career: the mutation was skipped. The defect it brings back '
        '(the stage index instead of the group stage, 0x426032) was found by this batch\'s first chain\'s real game in '
        'comparison mode (10 divergences), and the redone chain\'s real game, with the fix, compares the same text.'),
}  # nome: (explicacao pt, explicacao en)
