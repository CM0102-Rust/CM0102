# As escapadas da 358a leva (carreira com ENG ESP ITA FRA BRA JPN AUS USA ate 2002-06-01; confirmacao comparando ate
# 2001-08-20 e a carga do save de ferias em portugues ate 2001-07-27, refeita com o comparador do new_fifa_rankings
# corrigido em reconfirmacao_pt.txt).

_PT = ' A carreira ate 2002-06-01, a comparacao ate 2001-08-20 e a carga em portugues ate 2001-07-27 nao viram diferenca.'
_EN = ' The career to 2002-06-01, the comparison to 2001-08-20 and the Portuguese load to 2001-07-27 saw no difference.'
_SORTEIO_PT = (' A fase dos segundos colocados so e montada no dia do sorteio das eliminatorias da Euro 2004 '
               '(euro_champ_qual_update_for_date 0x57fd60; "cx06_4 qualifiers draw day" 1 vez na base, depois de '
               '2001-08-20), quando nenhum jogo foi disputado: todas as linhas copiadas estao zeradas. Ela so e refeita nos '
               'dias de jogo das eliminatorias ("cx06_4 qualifiers match day" nao aparece entre os ramos da base) e so e lida '
               'no play-off do fim dos grupos.')
_SORTEIO_EN = (' The runners-up stage is only built on the Euro 2004 qualifiers draw day (euro_champ_qual_update_for_date '
               '0x57fd60; "cx06_4 qualifiers draw day" once in the base, after 2001-08-20), when no game has been played: '
               'every copied row is zero. It is only rebuilt on qualifier match days ("cx06_4 qualifiers match day" is not '
               'among the base branches) and only read by the play-off at the end of the groups.')

ESCAPADAS = {
    'sx19_4_segundo_amarelo': (
        'LACUNA MEDIDA. A suspensao da Oceania a cada segundo cartao em vez de a cada terceiro. A regra '
        '(oceania_card_verdict, 0x7e1420) passa uma unica vez na carreira ("sx19_4 oceanian cards" 1), entao nenhum '
        'jogador passa de um cartao sob a regra 0x23, e 1 nao e multiplo nem de 2 nem de 3.' + _PT,
        'MEASURED GAP. The Oceanian ban on every second booking instead of every third. The rule (oceania_card_verdict, '
        '0x7e1420) runs once in the whole career ("sx19_4 oceanian cards" 1), so no player gets past one booking under '
        'rule set 0x23, and 1 is a multiple of neither 2 nor 3.' + _EN),
    'sx21_14_espanha_amistoso_base': (
        'LACUNA MEDIDA. Amistoso e partida de reservas na Espanha pela resposta de base em vez de 0. A base '
        '(transfer_rules_get_ineligibility_code 0x8e8a60) ja pula o contrato do tipo 5 e o codigo 10 em amistoso e '
        'reservas; so difere de 0 com o emprestado (byte +0x1d do emprestimo 0) num amistoso ou jogo de reservas contra o '
        'clube dono (codigo 0xb, que tambem grava G_CONTRACT_LOOKUP_RESULT) ou numa partida sem competicao com contrato '
        'do tipo 5. A regra passa mais de 8192 vezes na carreira sem nenhum desses casos mudar uma escalacao.' + _PT,
        'MEASURED GAP. Spanish friendlies and reserve matches answered by the base rules instead of 0. The base '
        '(transfer_rules_get_ineligibility_code 0x8e8a60) already skips the type 5 contract and code 10 in friendlies and '
        'reserve matches; it only differs from 0 for a loaned player (loan byte +0x1d 0) in a friendly or reserve match '
        'against the owning club (code 0xb, which also writes G_CONTRACT_LOOKUP_RESULT) or in a match without a competition '
        'with a type 5 contract. The rule runs over 8192 times in the career without any of these cases changing a '
        'selection.' + _EN),
    'sx21_14_italia_3': (
        'LACUNA MEDIDA. Tres em vez de quatro no byte +8 dos limites de elenco da Serie A e B. Os dois leitores da tabela, '
        'get_player_status_code (0x484ade) e get_selection_limit (0x8cf7fe), chamam TRANSFER_MANAGER::fill_squad_restrictions '
        '(0x8cf6b0) com so_main 1, que so guarda +5/+3, +2/+0 ou +0x16/+0x17 e devolve o resto a 0xff: o +8 da Italia '
        'nunca e lido. So o comparador lado a lado da propria rotina (0x6619e0) o veria, numa partida da Serie A ou B, '
        'e nenhuma e conferida antes de 2001-08-20.' + _PT,
        'MEASURED GAP. Three instead of four in byte +8 of the Serie A and B squad limits. The table\'s two readers, '
        'get_player_status_code (0x484ade) and get_selection_limit (0x8cf7fe), call TRANSFER_MANAGER::fill_squad_restrictions '
        '(0x8cf6b0) with so_main 1, which keeps only +5/+3, +2/+0 or +0x16/+0x17 and resets the rest to 0xff: Italy\'s +8 '
        'is never read. Only the routine\'s own side-by-side comparer (0x6619e0) would see it, on a Serie A or B match, '
        'and none is checked before 2001-08-20.' + _EN),
    'sx21_27_comprador_motivo': (
        'LACUNA MEDIDA. O motivo 0x14 em vez de 0x11 quando o comprador japones passaria de cinco estrangeiros. Quem le o '
        'motivo (check_offer_restrictions 0x8cfc90, try_complete_offer 0x8c34e0, as transferencias futuras) so o compara '
        'com 9 (e post_offer_collapsed_news 0x8de790 com 0xb); fora isso ele vai so para o slot 7 da noticia 0xfb0 aos '
        'clubes humanos e para a tela de transferencia. A decisao e a mesma; o ramo passa 8 vezes na carreira, que nao le '
        'a noticia, e o comparador do can_make_offer (0x666e20), que confere o motivo, nao o encontra antes de '
        '2001-08-20.' + _PT,
        'MEASURED GAP. Reason 0x14 instead of 0x11 when the Japanese buyer would pass five foreigners. The reason\'s '
        'readers (check_offer_restrictions 0x8cfc90, try_complete_offer 0x8c34e0, the future transfers) only compare it '
        'with 9 (and post_offer_collapsed_news 0x8de790 with 0xb); otherwise it only goes to slot 7 of news 0xfb0 for the '
        'human clubs and to the transfer screen. The decision is the same; the branch runs 8 times in the career, which '
        'does not read the news, and the can_make_offer comparer (0x666e20), which checks the reason, does not meet it '
        'before 2001-08-20.' + _EN),
    'cx03_17_eliminacao_sempre_nome_curto': (
        'LACUNA MEDIDA. A noticia da eliminacao nos grupos da Liga dos Campeoes da Asia sempre com o nome curto. O ramo '
        '(asia_club_champ_build_fate_news_text 0x40b460, resultado 0xfe nas fases 1 e 2, "cx03_17 asian club championship '
        'knocked out in the groups") nao rodou na base: a fase de grupos nao elimina ninguem antes de 2002-06-01. A '
        'mutacao nao tinha o nome do ramo, por isso nao foi pulada como lacuna.' + _PT,
        'MEASURED GAP. The Asian Club Championship group elimination news always with the short name. The branch '
        '(asia_club_champ_build_fate_news_text 0x40b460, outcome 0xfe in stages 1 and 2, "cx03_17 asian club championship '
        'knocked out in the groups") did not run in the base: the group stage eliminates nobody before 2002-06-01. The '
        'mutation had no branch name, so it was not skipped as a gap.' + _EN),
    'cx06_5_segundo_errado': (
        'LACUNA MEDIDA. A linha do primeiro de cada grupo copiada para a tabela dos segundos colocados em vez da do '
        'segundo.' + _SORTEIO_PT + ' A previsao de posicoes logo depois (0x5806d0) vai pela reputacao, nao pela tabela.' + _PT,
        'MEASURED GAP. Each group winner\'s row copied into the runners-up table instead of the runner-up\'s.'
        + _SORTEIO_EN + ' The predicted positions right after (0x5806d0) go by reputation, not by the table.' + _EN),
    'cx06_5_desempates_trocados': (
        'LACUNA MEDIDA. Os desempates 1 e 2 trocados na fase dos segundos colocados (gols pro antes do saldo).'
        + _SORTEIO_PT + ' Com tudo zerado, saldo e gols pro empatam em qualquer ordem.' + _PT,
        'MEASURED GAP. Tie-breaks 1 and 2 swapped in the runners-up stage (goals for before goal difference).'
        + _SORTEIO_EN + ' With everything zero, goal difference and goals for tie in any order.' + _EN),
}
