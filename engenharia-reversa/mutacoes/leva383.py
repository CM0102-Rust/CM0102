# Mutações da 383a leva (itens rxg_4, r7_06_1, r7_06_2, sbC_5). Uso: python mutacoes.py mutacoes\leva383.py --carreira 2002-06-01
MUTACOES = [
    ('r7_06_1_fatia_trocada', 'r.set_time_slice(if weekend { 1 } else { 2 }); // r7_06_1: weekend slice', 'r.set_time_slice(if weekend { 2 } else { 1 }); // mutation: slices swapped', 'r7_06_1 south american fixed fixture'),
    ('r7_06_1_colombia_brasil', '(28, 2, 2000, KEY_NATION_COLOMBIA, 0, KEY_NATION_BRAZIL, 0), // r7_06_1: Colombia-Brazil', '(28, 2, 2000, KEY_NATION_COLOMBIA, 1, KEY_NATION_BRAZIL, 0), // mutation: Colombia-Brazil 1-0', 'r7_06_1 south american 2002 campaign'),
    ('r7_06_1_tabela_da_secao', 'exe::league_sort_table(if stage == -1 { this } else { stage_object(stage) }, 0usize); // r7_06_1: the group table sorted', 'exe::league_sort_table(this, 0usize); // mutation: always the section table', 'r7_06_1 european fixed match'),
    ('r7_06_2_grupo_menor', "league.set_club_count(size as i16); // r7_06_2: the own group's size", 'league.set_club_count(size as i16 - 1); // mutation: one nation less', 'r7_06_2 european 2002 campaign'),
    ('r7_06_2_suica_russia', '(-1, 2, 8, 2000, KEY_NATION_SWITZERLAND, 0, KEY_NATION_RUSSIA, 1), // r7_06_2: Switzerland-Russia', '(-1, 2, 8, 2000, KEY_NATION_SWITZERLAND, 1, KEY_NATION_RUSSIA, 1), // mutation: Switzerland-Russia 1-1', 'r7_06_2 european 2002 campaign'),
    ('r7_06_2_ultimo_jogo_fase_6', '(7, 6, 9, 2001, KEY_NATION_ENGLAND, -1, KEY_NATION_GREECE, -1), // r7_06_2: the last match', '(6, 6, 9, 2001, KEY_NATION_ENGLAND, -1, KEY_NATION_GREECE, -1), // mutation: the last match in stage 6', 'r7_06_2 european 2002 campaign'),
]
