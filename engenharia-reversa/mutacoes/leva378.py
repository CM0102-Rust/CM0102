# Mutações da 378a leva (itens sx04c_13, sx04c_15, sx21_10, sx21_11, cx02_19, cx02_20). Uso: python mutacoes.py mutacoes\leva378.py --carreira 2002-06-01
MUTACOES = [
    ('sx04c_15_jovem_sem_idade', '        award_month_best_player(this, nation_award(this, scotland_block(d) + 3), *key, 0x15);', '        award_month_best_player(this, nation_award(this, scotland_block(d) + 3), *key, -1); // mutation', 'sx04c_15 scottish month awards'),
    ('sx04c_15_tecnico_ingles', '        award_month_manager(nation_award(this, scotland_block(d) + 1), *key);', '        award_month_manager(nation_award(this, scotland_block(d) + 1), KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION); let _ = key; // mutation', 'sx04c_15 scottish month awards'),
    ('sx21_10_grecia_6', 'fill_squad_restrictions_with(out, &[(5, if top { 5 } else { 4 })]); // sx21_10: five in the top flight, else four', 'fill_squad_restrictions_with(out, &[(5, if top { 6 } else { 4 })]); // mutation: six', 'sx21_10 greece squad limits'),
    ('sx21_10_croacia_3', 'fill_squad_restrictions_with(out, &[(0, 4)]); // sx21_10: four foreign players in Croatia', 'fill_squad_restrictions_with(out, &[(0, 3)]); // mutation: three', 'sx21_10 croatia squad limits'),
    ('sx21_10_polonia_4', 'fill_squad_restrictions_with(out, &[(2, 5)]); // sx21_10: five foreign players in Poland', 'fill_squad_restrictions_with(out, &[(2, 4)]); // mutation: four', 'sx21_10 poland squad limits'),
    ('sx21_11_russia_4', 'write_u8(out + 2, 3); // sx21_11: three foreign players in the Russian top flight', 'write_u8(out + 2, 4); // mutation: four', 'sx21_11 russia squad limits'),
    ('sx21_11_turquia_5', 'write_u8(out + 2, 6); // sx21_11: six foreign players in the Turkish top flight', 'write_u8(out + 2, 5); // mutation: five', 'sx21_11 turkey squad limits'),
    ('sx21_11_grecia_sem_emprestimo', '1 // sx21_11: Greek loans are allowed', '0 // mutation: no loans', 'sx21_11 greece loan check'),
    ('cx02_19_banco_4_substituicoes', '    let bench = if fixture.round_name() == 0xa { 0x77 } else { 0x37 };', '    let bench = if fixture.round_name() == 0xa { 0x77 } else { 0x47 }; // mutation'),
    ('cx02_19_terceiro_22', 'GroupCupProgress { knockout: 10, current: &[17, 17, 21, 30],', 'GroupCupProgress { knockout: 10, current: &[17, 17, 22, 30], // mutation\n   '),
    ('cx02_20_modelo_quartas', '    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 10, 0x9a7e24)', '    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 10, 0x9a7e9c) // mutation'),
]
