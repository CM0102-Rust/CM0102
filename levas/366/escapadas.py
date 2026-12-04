# As escapadas da 366a leva (a carga do save: o European qualifying, o League_Stage de carga e o Shortlist_Manager).
# A prova da leva e a prova do save (prova_save.py --leva 366, levas/366/SAVE e CARGA): a gravacao e o .qst do inicio
# rapido de uma carreira nova (as rotinas de CARGA nao rodam nela), comparado item a item fora da mascara
# (mascara_save.json: so general.dat, human_manager.dat, index.dat e staff history.tmp; nenhuma das 4 mexe neles);
# a carga e a do jogo\FeriasTesteSave.sav (gravado em 24/07/2001, so a Inglaterra) ate 2001-08-28, comparada pela
# impressao do gerador, pelos sorteios, pelo hash das partidas e pelo banco (os blocos do banco de dados: pessoas,
# clubes...; os objetos das competicoes e do Shortlist_Manager nao entram nele direto). As 4 mudam estado que so a
# carga produz e que nao chega a nada disso ate a data de parada.
# Medicoes feitas no FeriasTesteSave.sav (so leitura): o bloco do Shortlist_Manager no transfer.dat comeca em +236596
# (achado pela forma: contagem de pares, pares ordenados, as 16 contagens de lista abaixo da capacidade; o fim do bloco
# cai no proximo serial e as entradas de clube tem +4 em 0/1/2): 3305 pares, ordenados por pessoa e nao por clube; das
# 7029 entradas de clube, 40 tem a copia de reputacao (+5) abaixo da reputacao do clube no club.dat/nat_club.dat do save.

_PT = (' A gravacao (carreira nova) e a carga do save de ferias de 24/07/2001 ate 2001-08-28 (parou em 2001-239: '
       'sorteios, impressao, partidas e banco) nao viram diferenca.')
_EN = (' The write (new career) and the load of the 24/07/2001 holiday save to 2001-08-28 (stopped at 2001-239: draws, '
       'fingerprint, matches and bank) saw no difference.')

ESCAPADAS = {
    'rx08_7_formato_errado': (
        'LACUNA MEDIDA. Em wc_europe_league_load_extra_data (0x91a9f0) a carga com 1 ou 2 isentas poe os bytes de '
        'formato WC_EUROPE_LAST_GROUP (+0xff..+0x101: ultimo grupo, repescagem dos segundos, play-off) em 6, 7, 8 em vez '
        'de 7, 8, 9; a campanha de 2002 tem 1 isenta (a Franca). Esses bytes nao vao para o save (a gravacao so escreve '
        'a contagem de isentas, +0xf6) e so sao lidos na atualizacao da tabela dos segundos colocados num dia de '
        'resultado das eliminatorias europeias, no fim dos grupos e no play-off (wc_europe_league_groups, +0x100, '
        '+0x101). Entre 24/07 e 28/08/2001 nao ha rodada europeia (a seguinte e de setembro) [inferencia: o calendario '
        'carregado nao foi lido]; e mesmo uma atualizacao so mudaria a tabela da competicao, fora do banco. Nao e '
        'defeito: fica para uma carga que passe por um dia de eliminatoria.' + _PT,
        'MEASURED GAP. In wc_europe_league_load_extra_data (0x91a9f0) the load with 1 or 2 exempt nations sets the format '
        'bytes WC_EUROPE_LAST_GROUP (+0xff..+0x101: last group, runners-up stage, play-off) to 6, 7, 8 instead of 7, 8, '
        '9; the 2002 campaign has 1 exempt nation (France). These bytes are not saved (the save writes only the exempt '
        'count, +0xf6) and are read only by the runners-up table refresh on a European qualifying result day, at the end '
        'of the groups and in the play-off (wc_europe_league_groups, +0x100, +0x101). Between 24/07 and 28/08/2001 there '
        'is no European round (the next is in September) [inference: the loaded calendar was not read]; and even a '
        'refresh would only change the competition table, outside the bank. Not a defect: left for a load that goes '
        'through a qualifying day.' + _EN),
    'rx09_21_hoje_um_ano_adiante': (
        'LACUNA MEDIDA. Em construct_league_stage_for_load (0x68b4f0) a rodada unica de "hoje" ganha o ano + 1. A linha '
        'so roda para um estagio salvo com 0 rodadas; dos 16 estagios carregados (o ramo "rx09_21 league stage for '
        'loading" conta antes do desvio), o de 0 rodadas e provavelmente a tabela dos segundos colocados das '
        'eliminatorias europeias (create_runners_up_stage cria o estagio com 0 rodadas) [inferencia]. Com 0 rodadas '
        'ninguem le essa data: League_Stage::load_from_file le 0 x 0x41 bytes por cima dela, as rotinas de rodada '
        'iteram ate round_count, e League_Stage::save_to_file grava 0 x 0x41 bytes (a data nunca chega ao save). A '
        'data da rodada vazia e inerte: nao e defeito nem teste furado.' + _PT,
        'MEASURED GAP. In construct_league_stage_for_load (0x68b4f0) the single "today" round gets the year + 1. The line '
        'runs only for a stage saved with 0 rounds; of the 16 stages loaded (the "rx09_21 league stage for loading" '
        'branch counts before the fork), the 0-round one is probably the European qualifying runners-up table '
        '(create_runners_up_stage makes that stage with 0 rounds) [inference]. With 0 rounds nobody reads that date: '
        'League_Stage::load_from_file reads 0 x 0x41 bytes over it, the round routines loop up to round_count, and '
        'League_Stage::save_to_file writes 0 x 0x41 bytes (the date never reaches the save). The empty round\'s date is '
        'inert: neither a defect nor a broken test.' + _EN),
    'rxf_5_pares_sem_ordem': (
        'LACUNA MEDIDA. Em shortlist_read_pairs (de Shortlist_Manager::load, 0x83a9d0) o vetor por clube '
        '(PAIRS_BY_CLUB) fica na ordem por pessoa do save, sem o qsort por clube (0x844740). Medido no save: 3305 pares, '
        'ordenados por pessoa e nao por clube, entao o vetor fica de fato fora de ordem. Mas o primeiro '
        'add_shortlist_entry depois da carga (insert_sorted_pair: acrescenta e refaz o qsort do vetor inteiro) o deixa '
        'igual ao da base, porque a ordem de 0x844740 e total (clube, depois pessoa; os pares sao unicos). Ate la, so '
        'leriam errado as buscas por clube (club_shortlist_entries na negociacao e a remocao de update_staff_status); a '
        'impressao igual mostra que nenhuma rodou antes da primeira inclusao [inferencia: a ordem dentro do dia nao foi '
        'medida]. Nao e defeito do porte.' + _PT,
        'MEASURED GAP. In shortlist_read_pairs (from Shortlist_Manager::load, 0x83a9d0) the by-club array '
        '(PAIRS_BY_CLUB) keeps the save\'s by-person order, without the by-club qsort (0x844740). Measured in the save: '
        '3305 pairs, sorted by person and not by club, so the array really is out of order. But the first '
        'add_shortlist_entry after the load (insert_sorted_pair: appends and re-sorts the whole array) makes it equal to '
        'the base\'s, because the 0x844740 order is total (club, then person; pairs are unique). Until then only the '
        'by-club lookups (club_shortlist_entries in the negotiation and the removal in update_staff_status) would read '
        'it wrong; the equal fingerprint shows none ran before the first insertion [inference: the order within the day '
        'was not measured]. Not a porting defect.' + _EN),
    'rxf_5_reputacao_velha': (
        'LACUNA MEDIDA. Em shortlist_read_clubs (de Shortlist_Manager::load, 0x83a9d0) a copia de reputacao da entrada '
        'do clube (+5) deixa de subir ate a reputacao atual. Medido no save: 40 das 7029 entradas tem a copia abaixo '
        '(1 a 100 pontos, ex. clube 606: 7000 contra 7060). Os leitores absorvem quase tudo: '
        'staff_interest_in_joining_club usa max(reputacao, copia), que da a reputacao quando ela nao e cortada pelas '
        'financas; young_player_adjustment usa copia/reputacao preso entre 1 e 1,2 (abaixo de 1 vira 1, igual a base); '
        'so job_interest_club_scale (0,4 x copia + 0,6 x reputacao) e o caminho cortado pelas financas a veriam, para '
        'esses 40 clubes, e a diferenca (no maximo 40 pontos antes da divisao e do ftol) nao mudou nenhuma decisao ate '
        '28/08 [inferencia]. Nao e defeito: so uma carga mais longa, com vagas de tecnico nesses clubes, separaria.' + _PT,
        'MEASURED GAP. In shortlist_read_clubs (from Shortlist_Manager::load, 0x83a9d0) the club entry\'s reputation copy '
        '(+5) is no longer raised to the current reputation. Measured in the save: 40 of the 7029 entries have the copy '
        'below it (1 to 100 points, e.g. club 606: 7000 against 7060). The readers absorb almost all of it: '
        'staff_interest_in_joining_club takes max(reputation, copy), which is the reputation unless finances cap it; '
        'young_player_adjustment takes copy/reputation clamped to 1..1.2 (below 1 becomes 1, as in the base); only '
        'job_interest_club_scale (0.4 x copy + 0.6 x reputation) and the finance-capped path would see it, for those 40 '
        'clubs, and the difference (at most 40 points before the division and the ftol) changed no decision up to 28/08 '
        '[inference]. Not a defect: only a longer load, with manager vacancies at those clubs, would tell it apart.' + _EN),
}
