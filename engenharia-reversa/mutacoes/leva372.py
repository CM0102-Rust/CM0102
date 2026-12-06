# Mutações da 372a leva (itens sx21_19, sx21_29, cx10_10, cx10_15). Uso: python mutacoes.py mutacoes\leva372.py --carreira 2002-06-01
MUTACOES = [
    ('sx21_19_belgica_3', 'fill_squad_restrictions_with(out, &[(6, 0x15), (8, 2)]); // sx21_19: two in Belgium', 'fill_squad_restrictions_with(out, &[(6, 0x15), (8, 3)]); // mutation: three', 'sx21_19 belgium squad limits'),
    ('sx21_19_alemanha_4', 'fill_squad_restrictions_with(out, &[(5, if cup { 3 } else { 5 })]); // sx21_19: three in the German Cup', 'fill_squad_restrictions_with(out, &[(5, if cup { 4 } else { 5 })]); // mutation: four', 'sx21_19 germany squad limits'),
    ('sx21_19_alemanha_segunda_janela', 'return refuse(); // sx21_19: only the top two divisions buy in the second window', '// mutation: lower divisions buy in the second window', 'sx21_19 germany lower division in the second window'),
    ('sx21_29_segunda_janela_livre', 'return refuse(); // sx21_29: only from a more reputed division', 'return base(); // mutation: from any division', 'sx21_29 belgium second window from below'),
    ('sx21_29_comprador_sem_vendedor', 'return sign(this, buyer, target, seller, date, reason); // sx21_29: the buyer signs the target', 'return sign(this, buyer, target, 0, date, reason); // mutation: as a free agent', 'sx21_29 belgium buyer check'),
    ('cx10_10_holanda_pior_igual_melhor', '    if (0x10..=0x11).contains(&worst) {\n        worst = 0x12;\n    }', '    if (0x10..=0x11).contains(&worst) {\n        worst = 0xf; // mutation\n    }'),
    ('cx10_10_holanda_atual_no_melhor', '    store_club_progress(this, club, current as u8, best, worst);', '    store_club_progress(this, club, best, best, worst); // mutation'),
    ('cx10_10_regional_sem_impar', '    let odd = |c: u32| (c as u8).wrapping_mul(2).wrapping_sub(1);', '    let odd = |c: u32| (c as u8).wrapping_mul(2); // mutation'),
    ('cx10_15_vencedor_de_periodo_grava', '            if status == 1 {\n                covered!("cx10_15 dutch period winner skipped");\n                return;\n            }', '            if status == 0xfe { // mutation\n                covered!("cx10_15 dutch period winner skipped");\n                return;\n            }'),
    ('cx10_15_melhor_sem_troca', '            if (2..=7).contains(&best) {\n                best = 2;\n            }', '            if (2..=7).contains(&best) {\n                best = best; // mutation\n            }'),
]
