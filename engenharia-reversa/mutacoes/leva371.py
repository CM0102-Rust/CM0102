# Mutações da 371a leva (itens sbF_11, cx05_18, cx09_15, rx13_1, rx13_2). Uso: python mutacoes.py mutacoes\leva371.py --carreira 2002-06-01
MUTACOES = [
    ('sbF_11_dia_da_semana_4', 'while exe::date_get_weekday(pd) as i16 != 5 { // sbF11: back to the weekday 5', 'while exe::date_get_weekday(pd) as i16 != 4 { // mutation', 'sbF_11 ai tournament'),
    ('cx05_18_estadio_60000', 'read_i32(stadium + stadium::CAPACITY) > 40000 // cx05_18: a big enough stadium', 'read_i32(stadium + stadium::CAPACITY) > 50000 // mutation'),
    ('cx05_18_sede_da_proxima', "            write_u32(e + host_entry::HOST, read_u32(candidates[next])); // cx05_18: the nation's id as the host", '            write_u32(e + host_entry::HOST, read_u32(candidates[2 - next])); // mutation'),
    ('cx05_18_dia_antes_do_ano', '        return ya as i32 - yb as i32; // cx05_18: the year first', '        return yb as i32 - ya as i32; // mutation'),
    ('cx09_15_sem_first_second', '    for pair in ladder.windows(2) {\n        exe::league_promote_and_relegate(this, comp_by_global(pair[0]), comp_by_global(pair[1]), 1, arg, -1, -1);', '    for pair in ladder.windows(2).filter(|p| p[0] != KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) { // mutation\n        exe::league_promote_and_relegate(this, comp_by_global(pair[0]), comp_by_global(pair[1]), 1, arg, -1, -1);'),
    ('cx09_15_second_sem_virada', '    for key in [KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, KEY_CLUB_COMP_ENGLISH_CONFERENCE] {', '    for key in [KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, KEY_CLUB_COMP_ENGLISH_CONFERENCE] { // mutation'),
    ('rx13_1_europeus_sem_reputacao', 'read_u32(key), 8000, 7000, u32::MAX, 1, 0, 0, file as u32, 1])) // rx13_1: 8000 and 7000', 'read_u32(key), 0, 0, u32::MAX, 1, 0, 0, file as u32, 1])) // mutation', 'rx13_1 european awards built'),
    ('rx13_1_goleiro_entre_defensores', '(KEY_STAFF_COMP_EUROPEAN_GOALKEEPER_OF_THE_YEAR, 1),', '(KEY_STAFF_COMP_EUROPEAN_GOALKEEPER_OF_THE_YEAR, 6), // mutation', 'rx13_1 european awards given'),
    ('rx13_2_mundo_sem_reputacao', '(KEY_STAFF_COMP_WORLD_FOOTBALLER_OF_THE_YEAR, 9000, 8000),', '(KEY_STAFF_COMP_WORLD_FOOTBALLER_OF_THE_YEAR, 0, 0), // mutation', 'rx13_2 international awards built'),
]
