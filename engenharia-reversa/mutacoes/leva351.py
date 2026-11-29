# Mutações da 351a leva (itens sx04c_5, sx04c_6, sbE_6, rx11_9, rx11_10). Uso: python mutacoes.py mutacoes\leva351.py --carreira 2002-06-01
MUTACOES = [
    ('sx04c_5_jovem_sem_idade', '(2, 0x15, 0x11)] {\n                award_player_of_year(this, key, today, nation_award(this, first + k), [age, 0, stat, -1, -1, -1, -1]);', '(2, -1, 0x11)] { // mutation\n                award_player_of_year(this, key, today, nation_award(this, first + k), [age, 0, stat, -1, -1, -1, -1]);', 'sx04c_5 northern irish awards day'),
    ('sx04c_5_setembro', 'world, comp, 7, y, 3, y + 1, f, 0]);', 'world, comp, 8, y, 3, y + 1, f, 0]); // mutation', 'sx04c_5 northern irish awards built'),
    ('sx04c_5_junho', '    if awards_day_is(today, 0x14, 4) {', '    if awards_day_is(today, 0x14, 5) { // mutation'),
    ('sx04c_6_tecnico_ingles', '    award_month_manager(nation_award(this, 6), KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION);', '    award_month_manager(nation_award(this, 6), KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION); // mutation', 'sx04c_6 northern irish managers of the month'),
    ('sbE_6_codigo_da_premier', '2 => 0xc, // sbE_6: the Premier club that loses the play-off', '2 => 0xb, // mutation', 'sbE_6 irish play-off progress'),
    ('sbE_6_textos_trocados', 'return play_off_club_text(club_id, if premier { 0x987594 } else { 0x989c18 }, text); // sbE_6: avoid relegation / win promotion', 'return play_off_club_text(club_id, if premier { 0x989c18 } else { 0x987594 }, text); // mutation', 'sbE_6 irish play-off text'),
    ('sbE_6_tudo_temporada', 'play_off_update_staff_records(this, club, status, stage, &IRISH_FIRST_PLAY_OFF)\n}', 'play_off_update_staff_records(this, club, status, 0xff, &IRISH_FIRST_PLAY_OFF) // mutation\n}', 'sbE_6 irish staff records'),
    ('rx11_9_jovem_sem_idade', '(2, [0x17, 0, 0x11, -1, -1, -1, -1]), (3, [-1, 0, 2, -1, -1, -1, -1])] {', '(2, [-1, 0, 0x11, -1, -1, -1, -1]), (3, [-1, 0, 2, -1, -1, -1, -1])] { // mutation', 'rx11_9 irish awards day'),
    ('rx11_9_outubro', 'AwardSpec::Month([n, i, k(key), rep.0, rep.1, comp, 8, y, 3, y + 1, f, players]);', 'AwardSpec::Month([n, i, k(key), rep.0, rep.1, comp, 9, y, 3, y + 1, f, players]); // mutation', 'rx11_9 irish awards built'),
    ('rx11_9_junho', 'if awards_day_is(today, 1, 4) { // rx11_9: 1 May', 'if awards_day_is(today, 1, 5) { // mutation: 1 June', 'rx11_9 irish awards day'),
    ('rx11_10_tecnico_da_primeira', "award_month_manager(nation_award(this, 10), KEY_CLUB_COMP_IRISH_PREMIER_DIVISION); // rx11_10: the Premier's manager of the month", 'award_month_manager(nation_award(this, 10), KEY_CLUB_COMP_IRISH_FIRST_DIVISION); // mutation', 'rx11_10 irish month awards'),
    ('rx11_10_equipe_no_premio_errado', "nation_awards_team_of_the_week_of(this, award, &[4, 11]); // rx11_10: the two divisions' team awards", 'nation_awards_team_of_the_week_of(this, award, &[5, 11]); // mutation', 'rx11_10 irish team of the week'),
]
