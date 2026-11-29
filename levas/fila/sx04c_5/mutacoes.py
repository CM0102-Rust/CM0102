# Mutacoes (sx04c_5), pela carreira com 'ENG IRL NIR' ate 2002-06-01 (os premios de 20 de maio de 2002 e os tecnicos
# do mes de agosto a abril).
# - o jovem do ano sem o limite de idade;
# - os tecnicos do mes so a partir de setembro;
# - os premios em 20 de junho (fora da janela).
MUTACOES = [
    ('sx04c_5_jovem_sem_idade',
     '(2, 0x15, 0x11)] {\n                award_player_of_year(this, key, today, nation_award(this, first + k), [age, 0, stat, -1, -1, -1, -1]);',
     '(2, -1, 0x11)] { // mutation\n                award_player_of_year(this, key, today, nation_award(this, first + k), [age, 0, stat, -1, -1, -1, -1]);',
     'sx04c_5 northern irish awards day'),
    ('sx04c_5_setembro',
     'world, comp, 7, y, 3, y + 1, f, 0]);',
     'world, comp, 8, y, 3, y + 1, f, 0]); // mutation',
     'sx04c_5 northern irish awards built'),
    ('sx04c_5_junho',
     '    if awards_day_is(today, 0x14, 4) {',
     '    if awards_day_is(today, 0x14, 5) { // mutation'),
]
