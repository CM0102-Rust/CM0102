# Mutações da 381a leva (itens rx09_12, r7_02_1). Uso: python mutacoes.py mutacoes\leva381.py --prova-save 381
MUTACOES = [
    ('rx09_12_grava_onze', 'exe::crt_fwrite(this + swe_second::PROMOTED_CLUB_IDS, 4, 0xc, file) // rx09_12: the twelve promoted club ids written', 'exe::crt_fwrite(this + swe_second::PROMOTED_CLUB_IDS, 4, 0xb, file) // mutation: eleven', 'rx09_12 swedish second data saved'),
    ('rx09_12_le_onze', 'exe::crt_fread(this + swe_second::PROMOTED_CLUB_IDS, 4, 0xc, file); // rx09_12: the twelve promoted club ids', 'exe::crt_fread(this + swe_second::PROMOTED_CLUB_IDS, 4, 0xb, file); // mutation: eleven', 'rx09_12 swedish second data loaded'),
    ('r702_selecoes_um_terco', '        write_i16(c + club::REPUTATION, (team.reputation() as i32 / 2) as i16);', '        write_i16(c + club::REPUTATION, (team.reputation() as i32 / 3) as i16); // mutation', 'r7_02_1 load database'),
    ('r702_reserva_mantida', '        if division != 0 && load_db_same_text(division + competition::NAME, LOAD_DB_RESERVE_TEXT) {', '        if division != 0 && load_db_same_text(division + competition::NAME, LOAD_DB_RESERVE_TEXT) && false { // mutation', 'r7_02_1 reserve division cleared'),
    ('r702_reserva_reputacao_1', '        write_u16(c + competition::REPUTATION, 0); // r7_02_1: reserve competition reputation', '        write_u16(c + competition::REPUTATION, 1); // mutation', 'r7_02_1 linked layout'),
    ('r702_livres_1972', '    p.set_year_of_birth(0x7b3); // r7_02_1: born 1971', '    p.set_year_of_birth(0x7b4); // mutation', 'r7_02_1 free people rows'),
]
