# Mutações da 349a leva (itens sx04c_1, sx04c_16, rx11_7, rx11_8, rx12_5, rx12_6). Uso: python mutacoes.py mutacoes\leva349.py --carreira 2002-06-01
MUTACOES = [
    ('sx04c_1_jovem_sem_idade', '(4, [0x17, 0, 0x11, -1, -1, -1, -1])', '(4, [-1, 0, 0x11, -1, -1, -1, -1]) /* mutation */', 'sx04c_1 italian awards day'),
    ('sx04c_1_reputacao_menor', '        year(3, KEY_STAFF_COMP_ITALIAN_SERIE_A_PLAYER_OF_THE_YEAR, 8500, 5000, a, 1),', '        year(3, KEY_STAFF_COMP_ITALIAN_SERIE_A_PLAYER_OF_THE_YEAR, 500, 5000, a, 1), // mutation', 'sx04c_1 italian awards built'),
    ('sx04c_1_agosto', '    if awards_day_is(today, 6, 5) {\n        covered!("sx04c_1 italian awards day");', '    if awards_day_is(today, 6, 7) { // mutation\n        covered!("sx04c_1 italian awards day");'),
    ('sx04c_16_goleiro_defensor', '(d1, 4, 1, 0x12)', '(d1, 4, 6, 0x12) /* mutation */', 'sx04c_16 spanish awards day'),
    ('sx04c_16_reputacao_menor', '        year(1, KEY_STAFF_COMP_SPANISH_PLAYER_OF_THE_YEAR, 8000, 4500, u32::MAX, 0, 1),', '        year(1, KEY_STAFF_COMP_SPANISH_PLAYER_OF_THE_YEAR, 800, 4500, u32::MAX, 0, 1), // mutation', 'sx04c_16 spanish awards built'),
    ('sx04c_16_agosto', '    if awards_day_is(today, 0x10, 5) {\n        covered!("sx04c_16 spanish awards day");', '    if awards_day_is(today, 0x10, 7) { // mutation\n        covered!("sx04c_16 spanish awards day");'),
    ('rx11_7_sub23_sem_idade', 'let under_23 = [0x17, 0, 0x11, -1, -1, -1, -1]; // rx11_7: the under 23 player from the First Division', 'let under_23 = [-1, 0, 0x11, -1, -1, -1, -1]; // mutation: no age limit', 'rx11_7 french june awards'),
    ('rx11_7_dezembro_em_novembro', 'if awards_day_is(today, 0x14, 0xb) { // rx11_7: 20 December', 'if awards_day_is(today, 0x14, 0xa) { // mutation: November', 'rx11_7 french december awards'),
    ('rx11_7_equipe_com_reputacao', 'specs.push(AwardSpec::Team([n, i + 1, k(keys[1]), 0, 0, comp, 1, 0, f, 1]));', 'specs.push(AwardSpec::Team([n, i + 1, k(keys[1]), 6000, 3000, comp, 1, 0, f, 1])); // mutation', 'rx11_7 french awards built'),
    ('rx11_8_equipe_do_ano', "nation_awards_team_of_the_week_of(this, award, &[6, 11, 16]); // rx11_8: the three divisions' team awards", 'nation_awards_team_of_the_week_of(this, award, &[7, 11, 16]); // mutation', 'rx11_8 french team of the week'),
    ('rx12_5_reputacao_menor', '        year(4, KEY_STAFF_COMP_AUSTRALIAN_PLAYER_OF_THE_YEAR, 2000, 1000, 0, 1), // rx12_5: the player of the year', '        year(4, KEY_STAFF_COMP_AUSTRALIAN_PLAYER_OF_THE_YEAR, 200, 1000, 0, 1), // mutation', 'rx12_5 australian awards built'),
    ('rx12_5_sub21_sem_idade', '[0x15, 0, 0x11, -1, -1, -1, -1]); // rx12_5: the under 21 player', '[-1, 0, 0x11, -1, -1, -1, -1]); // mutation', 'rx12_5 australian awards day'),
    ('rx12_5_goleiro_defensor', '[-1, 1, 0x11, -1, -1, -1, -1]); // rx12_5: the goalkeeper', '[-1, 6, 0x11, -1, -1, -1, -1]); // mutation', 'rx12_5 australian awards day'),
    ('rx12_6_tecnico_ingles', '    award_month_manager(nation_award(this, 1), KEY_CLUB_COMP_AUSTRALIAN_NATIONAL_SOCCER_LEAGUE); // rx12_6: the manager of the month', '    award_month_manager(nation_award(this, 1), KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION); // mutation', 'rx12_6 australian month awards'),
    ('rx12_6_jovem_sem_idade', '    award_month_player(this, nation_award(this, 3), 0x15); // rx12_6: the young player, up to 21', '    award_month_player(this, nation_award(this, 3), -1); // mutation', 'rx12_6 australian month awards'),
    ('cx01_13_grupo_pelo_indice', 'exe::comp_util_write_group_qualify_news(club as u32, name, comp, 6, body, text);', 'exe::comp_util_write_group_qualify_news(club as u32, stage, comp, 6, body, text); // mutation', 'cx01_13 fate: group qualified'),
]
