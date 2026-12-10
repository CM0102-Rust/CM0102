# Mutações da 380a leva (itens rx04_2). Uso: python mutacoes.py mutacoes\leva380.py --carreira 2002-06-01
MUTACOES = [
    ('rx042_generos_trocados', 'let (g0, g1) = (read_u8((genders as isize + 2 * k) as usize), read_u8((genders as isize + 2 * k + 1) as usize));', 'let (g1, g0) = (read_u8((genders as isize + 2 * k) as usize), read_u8((genders as isize + 2 * k + 1) as usize)); // mutation', 'rx04_2 piece through the grammar'),
    ('rx042_sem_espacos_iniciais', "    while read_u8(format + n) == b' ' {", "    while false && read_u8(format + n) == b' ' { // mutation", 'rx04_2 english'),
    ('rx042_palavra_sem_o_antes', '            let mut q = l + k - 1;', '            let mut q = l + k + 1; // mutation', 'rx04_2 mark after a word'),
]
