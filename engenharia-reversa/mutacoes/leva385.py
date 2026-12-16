# Mutações da 385a leva (itens fz_a_7, fz_a_3, r7_02_2, fz_a_1, fz_a_2, fz_a_4, fz_a_5, fz_a_6, fz_a_8, fz_b_1, fz_c_1, fz_d_3). Uso: python mutacoes.py mutacoes\leva385.py --carreira 2002-06-01
MUTACOES = [
    ('r7022_lingua_zero', '    write_i32(G_DATABASE_NAMES_LANGUAGE, -1);', '    write_i32(G_DATABASE_NAMES_LANGUAGE, 0); // mutation', 'r7_02_2 free all tables'),
    ('r7022_clubes_contados', '    by_free(&mut *release, G_CLUB_TABLE, &[G_CLUB_COUNT, G_NAT_CLUB_TABLE, 0xae2360]); // with the national teams and their count', '    by_free(&mut *release, G_CLUB_TABLE, &[G_NAT_CLUB_TABLE, 0xae2360]); // mutation', 'r7_02_2 free all tables'),
    ('r7022_competicoes_contadas', '        for c in [0xae2398, 0xae239c, G_COMMON_NAME_COUNT, G_CITY_COUNT, 0xae2388, G_CLUB_COMP_COUNT, 0xae2380,', '        for c in [0xae2398, 0xae239c, G_COMMON_NAME_COUNT, G_CITY_COUNT, 0xae2388, 0xae2380, // mutation', 'r7_02_2 linked tables zeroed'),
    ('fz_a_8_shared_zero_um', '    0 // fz_a_8: the shared zero', '    1 // mutation', 'fz_a_8 shared zero'),
]
