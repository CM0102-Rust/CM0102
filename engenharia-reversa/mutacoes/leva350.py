# Mutações da 350a leva (itens sx04c_3, sx04c_4). Uso: python mutacoes.py mutacoes\leva350.py --carreira 2002-06-01
MUTACOES = [
    ('sx04c_3_jogador_jovem', '[(3, -1, 0x11), (5, 0x15, 0x11)', '[(3, 0x15, 0x11), (5, 0x15, 0x11) /* mutation */', 'sx04c_3 korean awards day'),
    ('sx04c_3_mes_abril', '1500, 750, u32::MAX, 2, year, 0xa, year, f, 1]),', '1500, 750, u32::MAX, 3, year, 0xa, year, f, 1]), // mutation', 'sx04c_3 korean awards built'),
    ('sx04c_3_dezembro', '    if awards_day_is(today, 0x1a, 0xa) {', '    if awards_day_is(today, 0x1a, 0xb) { // mutation'),
    ('sx04c_4_jovem', '    award_month_player(this, nation_award(this, 1), -1);', '    award_month_player(this, nation_award(this, 1), 0x14); // mutation', 'sx04c_4 korean player of the month'),
]
