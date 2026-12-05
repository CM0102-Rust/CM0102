# Mutações da 368a leva (itens sx18_16, sx18_17, cx02_9, cx02_10, cx02_11, cx12_9, cx12_10). Uso: python mutacoes.py mutacoes\leva368.py --carreira 2002-06-01
MUTACOES = [
    ('sx18_16_quarto_irlandes', '5 | 8 => 1, // sx18_16', '4 | 8 => 1, // mutation', 'sx18_16 irish booking ban'),
    ('sx18_17_seis_pontos', 'wrapping_add(4)); // sx18_17: 4 points a booking', 'wrapping_add(6)); // mutation', 'sx18_17 northern irish red card'),
    ('cx02_9_dundalk_fora', '    let towns: [&[u8]; 6] = [b"Bray", b"Longford", b"Dundalk", b"Drogheda", b"Athlone", b"Kilkenny"];', '    let towns: [&[u8]; 6] = [b"Bray", b"Longford", b"Dundalk_", b"Drogheda", b"Athlone", b"Kilkenny"]; // mutation'),
    ('cx02_9_premio_copa_irlanda', '    set_up_prize_rounds(Cup(this), 100_000)', '    set_up_prize_rounds(Cup(this), 200_000) // mutation'),
    ('cx02_9_premio_irlanda_do_norte', '    set_up_prize_rounds(Cup(this), 0)', '    set_up_prize_rounds(Cup(this), 50_000) // mutation'),
    ('cx02_10_sem_link_do_clube', '            exe::text_add_link(text, (club.addr() + 0x38) as *const u8, 0x7d5, club);\n        } else if outcome_byte == 0xfe {', '            // mutation: no club link\n        } else if outcome_byte == 0xfe {'),
    ('cx02_11_irlanda_segundo_10', 'GroupCupProgress { knockout: 7, current: &[1, 9, 17, 25],', 'GroupCupProgress { knockout: 7, current: &[1, 10, 17, 25], // mutation\n   '),
    ('cx02_11_irlanda_do_norte_fase_3', 'GroupCupProgress { knockout: 3, current: &[1, 5, 9, 13, 17],', 'GroupCupProgress { knockout: 4, current: &[1, 5, 9, 13, 17], // mutation\n   '),
    ('cx12_9_perdedor_da_premier_fica', 'plan(FirstDivisionRecord::Relegation(record), row, Some(3), premier_id) // cx12_9: the Premier club goes down', 'plan(FirstDivisionRecord::Relegation(record), row, Some(0xfe), premier_id) // mutation: it stays', 'cx12_9 relegation record'),
    ('cx12_9_promovido_rebaixado', '(1, 0, false) => Some(PLAY_OFF_WIN_PROMOTION_TEXT), // cx12_9: the First Division club goes up', '(1, 0, false) => Some(PLAY_OFF_RELEGATED_TEXT), // mutation: the relegated text', 'cx12_9 play-off fate text'),
    ('cx12_9_codigos_sem_dobrar', '(c, b, w) = (c << 1, b << 1, w << 1); // cx12_9: the First Division club doubles its codes', '(c, b, w) = (c, b, w); // mutation: not doubled', 'cx12_9 first division club play-off progress'),
    ('cx12_10_faixa_da_repescagem', 'premier_play_off_progress(this, club, current, best, worst, 9, 8, 0xa) // cx12_10: the play-off place', 'premier_play_off_progress(this, club, current, best, worst, 9, 7, 0xb) // mutation: another band', 'cx12_10 northern irish premier progress'),
]
