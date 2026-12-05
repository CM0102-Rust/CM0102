# As escapadas da 371a leva (carreira ENG ate 2002-08-01, parada em 2002-212). Os ramos citados sao os da linha
# "ramos na base" do cadeia.txt.

ESCAPADAS = {
    'cx05_18_sede_da_proxima': (
        'LACUNA MEDIDA. HostCountry::pick_european_final_hosts (0x5fad20, "cx05_18 european finals hosts" 1) da as sedes '
        'padrao das tres finais europeias (Liga dos Campeoes, Copa da UEFA, Recopa) na ordem 3, 2, 1 dos tres candidatos '
        'sorteados em vez de 1, 2, 3: as mesmas tres nacoes, trocadas entre a primeira e a terceira final. O comparador '
        '(compare_pick_european_final_hosts) so roda a original, porque a rotina sorteia, e confere o plano (tres nacoes '
        'europeias distintas), que a troca mantem. A sede padrao (host_entry::HOST) so e lida quando a final daquela '
        'edicao e marcada, e as finais de 2001/02 ja tem sede pelos dados [inferencia]; a carreira ate 2002-08-01 '
        '(parada em 2002-212), a comparacao ate 2001-08-20 e a carga em portugues nao viram diferenca.',
        'MEASURED GAP. HostCountry::pick_european_final_hosts (0x5fad20, "cx05_18 european finals hosts" 1) gives the '
        'default hosts of the three European finals (Champions League, UEFA Cup, Cup Winners\' Cup) in the order 3, 2, 1 of '
        'the three drawn candidates instead of 1, 2, 3: the same three nations, the first and third finals swapped. The '
        'comparer (compare_pick_european_final_hosts) only runs the original, since the routine draws, and checks the plan '
        '(three distinct European nations), which the swap keeps. The default host (host_entry::HOST) is only read when '
        'that edition\'s final is set, and the 2001/02 finals already have hosts from the data [inference]; the career to '
        '2002-08-01 (stopped at 2002-212), the comparison to 2001-08-20 and the Portuguese load saw no difference.'),
}
