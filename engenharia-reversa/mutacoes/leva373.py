# Mutações da 373a leva (itens cx02_12, cx03_14, cx03_15, cx03_16). Uso: python mutacoes.py mutacoes\leva373.py --carreira 2002-06-01
MUTACOES = [
    ('cx02_12_coppa_segundo_24', 'GroupCupProgress { knockout: 7, current: &[1, 25, 33, 41],', 'GroupCupProgress { knockout: 7, current: &[1, 24, 33, 41], // mutation\n   '),
    ('cx02_12_serie_c_pior_4', 'best: &[1, 33, 59, 75], worst: &[17, 33, 59, 71] };', 'best: &[1, 33, 59, 75], worst: &[17, 33, 59, 75] }; // mutation'),
    ('cx02_12_serie_c_mata_mata_14', '    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 15, 0x9a7e24)', '    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 14, 0x9a7e24) // mutation'),
    ('cx03_14_merconorte_texto_da_libertadores', 'news, text, 3, 0x9a7dac, "cx03_14 merconorte through to semi finals")', 'news, text, 3, 0x9a7e24, "cx03_14 merconorte through to semi finals") // mutation'),
    ('cx03_14_libertadores_mata_mata_na_fase_6', 'news, text, 7, 0x9a7e24, "cx03_14 libertadores through to second round")', 'news, text, 6, 0x9a7e24, "cx03_14 libertadores through to second round") // mutation'),
    ('cx03_14_mercosul_texto_das_semifinais', 'news, text, 4, 0x9a7e9c, "cx03_14 mercosur through to quarter finals")', 'news, text, 4, 0x9a7dac, "cx03_14 mercosur through to quarter finals") // mutation'),
    ('cx03_15_merconorte_segundo_vale_seis', '3, ([1, 5, 9, 0xd], [1, 5, 9, 0xd], [3, 5, 9, 0xd]), "cx03_15 merconorte group progress")', '3, ([1, 6, 9, 0xd], [1, 5, 9, 0xd], [3, 5, 9, 0xd]), "cx03_15 merconorte group progress") // mutation'),
    ('cx03_15_libertadores_quarto_vale_24', '[9, 9, 0x11, 0x19]), "cx03_15 libertadores group progress")', '[9, 9, 0x11, 0x18]), "cx03_15 libertadores group progress") // mutation'),
    ('cx03_15_mercosul_mata_mata_na_fase_3', 'best, worst, 4, ([5, 0xb, 0xb, 0x10]', 'best, worst, 3 /* mutation */, ([5, 0xb, 0xb, 0x10]'),
    ('cx03_16_liga_asiatica_sem_regra_do_quarto', '        if worst == 4 {\n            best = 7;\n        } else {', '        if worst == 4 {\n            // mutation\n        } else {'),
    ('cx03_16_recopa_segundo_vale_oito', '        best = remap_group_code(best, [1, 9, 0x11, 0x11]);', '        best = remap_group_code(best, [1, 8, 0x11, 0x11]); // mutation'),
    ('cx03_16_noticia_da_recopa_trocada', '        covered!("cx03_16 asian cup winners zone news");\n        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);', '        covered!("cx03_16 asian cup winners zone news");\n        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a5, outcome, a6, text); // mutation'),
]
