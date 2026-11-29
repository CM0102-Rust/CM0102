# As escapadas da 348a leva. A confirmacao da cadeia no modo comparando vai ate 2001-08-20 (e a carga do save de
# ferias em portugues).

ESCAPADAS = {
    'sx12b_registros_humanos_sem_repor': (
        'EM CONFIRMACAO. Na criacao do jogo, os 16 registros dos tecnicos humanos ficam zerados em vez de passar pelo reset '
        '(HUMAN_MANAGER::reset_human_record): o tecnico humano da carreira de teste ganha o seu registro de novo quando '
        'assume o clube, e os outros 15 so seriam lidos com mais tecnicos humanos. A carreira ate 2002-06-01, a '
        'confirmacao comparando ate 2001-08-20 e a carga em portugues nao viram diferenca.',
        'BEING CONFIRMED. On game creation, the 16 human manager records stay zeroed instead of going through the reset '
        '(HUMAN_MANAGER::reset_human_record): the test career\'s human manager gets his record again when he takes the '
        'club, and the other 15 would only be read with more human managers. The career to 2002-06-01, the comparing '
        'confirmation to 2001-08-20 and the Portuguese load saw no difference.'),
    'sx09c_contagem_de_multas_50': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. As contagens de multas por clube comecando em 50 em vez de 0. A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The per-club fine counts starting at 50 instead of 0. The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'),
    'sx18_1_quarto_amarelo': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. A suspensao pelo quarto cartao amarelo em vez do quinto. A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The ban for the fourth booking instead of the fifth. The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'),
    'sx18_28_jogo_no_natal': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. Jogo de reservas em 26 de dezembro. A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. A reserve match on 26 December. The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load saw no difference.'),
    'sx14b_1_limite_zero': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. O limite de pedidos a federacao zero. O ramo nao rodou na base da reprova: a mutacao foi pulada.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The limit of requests to the FA at zero. The branch did not run in the re-proof base: the mutation was skipped.'),
    'sx16_12_manchete_fixa': (
        'REPROVA (29/11/2026; a rodada da cadeia tinha dado esta mutacao como acusada no dia 1, falso acusado das bancadas). LACUNA MEDIDA. A manchete da promocao do juvenil sempre para os reservas. O ramo nao rodou na base da reprova: a mutacao foi pulada.',
        'RE-PROOF (2026-11-29; the chain run had given this mutation as caught on day 1, a false catch of the benches). MEASURED GAP. The youth promotion headline always to the reserve squad. The branch did not run in the re-proof base: the mutation was skipped.'),
}  # nome: (explicacao pt, explicacao en)
