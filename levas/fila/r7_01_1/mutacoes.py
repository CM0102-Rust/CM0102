# Mutacoes (r7_01_1). O texto nao volta a simulacao: acusadas pelo comparador lado a lado do modificador de gramatica
# (o guia conta como acusada); na cadeia, roda-las com a comparacao ligada. O jogo de teste esta em portugues, e o
# language.ldb usa em portugues "do" 2.281 vezes, "o" 1.327, "O" 545, "no" 492, "ao" 140, "lower" 82.
# - o genero feminino de "do" lido como masculino ("do" no lugar de "da");
# - "lower" sem efeito (o texto fica na caixa original; o auxiliar e o de todas as linguas);
# - "ao" com as formas de "no" ("no " no lugar de "ao ").
# As das outras linguas (frances, alemao, italiano, espanhol, dinamarques, holandes, sueco e noruegues) so rodam com o
# jogo naquela lingua: provam-se pelo emulador (os check_*.py do rascunho r7_01 acusam cada uma) e por uma carreira
# comparando com o game.cfg naquela lingua, nao pela cadeia em portugues (decisao do Lucas, 02/12/2026). Na cadeia em
# portugues elas escapam: nao contam contra o item.
MUTACOES = [
    ('r701_feminino_como_masculino',
     '    GrammarRule { marks: &PORTUGUESE_OF, forms: &[0x9eecd0, 0x9f0e58, 0x9eecc8, 0x9f07b0, 0x9f14c0] },',
     '    GrammarRule { marks: &PORTUGUESE_OF, forms: &[0x9eecd0, 0x9eecd0, 0x9eecc8, 0x9f07b0, 0x9f14c0] }, // mutation',
     'r7_01_1 portuguese article'),
    ('r701_lower_sem_efeito',
     '    text.iter_mut().for_each(|c| *c = exe::at_9465fc(*c as i8 as i32) as u8);',
     '    text.iter_mut().for_each(|c| { let _ = exe::at_9465fc(*c as i8 as i32); }); // mutation',
     'r7_01_1 portuguese lower'),
    ('r701_ao_como_no',
     '    GrammarRule { marks: &[0x9eed80], forms: &[0x9eed7c, 0x9f1360, 0x9eed74, 0x9eed70, 0x9f15d4] },',
     '    GrammarRule { marks: &[0x9eed80], forms: &[0x9eee08, 0x9eee04, 0x9eedfc, 0x9eedf4, 0x9eee0c] }, // mutation',
     'r7_01_1 portuguese article'),
    # frances: " sont" vira " est" no plural ("X sont" -> "X est")
    ('r701_fr_verbo_plural',
     '    GrammarRule { marks: &[0x9f1210], forms: &french_verb(0x9f1208, 0x9f1200) },',
     '    GrammarRule { marks: &[0x9f1210], forms: &french_verb(0x9f1208, 0x9f1208) }, // mutation',
     'r7_01_1 french verb'),
    # frances: "de le " sem contracao ("de le Havre" fica em vez de "du Havre"; "de Le " ainda contrai)
    ('r701_fr_de_le_sem_contracao',
     'const FRENCH_DE_LE: [usize; 2] = [0x9f157c, 0x9f1574]; // "de le ", "de Le "',
     'const FRENCH_DE_LE: [usize; 2] = [0x9f1574, 0x9f1574]; // mutation',
     'r7_01_1 french contraction'),
    # alemao: "der" feminino da "die " em vez de "der "
    ('r701_de_der_feminino',
     '    GermanRule::gender(0x9f07c0, [STR_EMPTY, 0x9f07b8, 0x9f07a8, 0x9f07b0, 0x9f07a8]),',
     '    GermanRule::gender(0x9f07c0, [STR_EMPTY, 0x9f07a8, 0x9f07a8, 0x9f07b0, 0x9f07a8]), // mutation',
     'r7_01_1 german article'),
    # alemao: "hat" no plural fica " hat" em vez de " haben"
    ('r701_de_hat_plural',
     '    GermanRule::number(0x9efa38, 0x9efa28, 0x9efa30),',
     '    GermanRule::number(0x9efa38, 0x9efa28, 0x9efa28), // mutation',
     'r7_01_1 german verb'),
    # italiano: "la" feminino vira "il " ("la Juventus" -> "il Juventus")
    ('r701_it_la_feminino_como_masculino',
     '    GrammarRule { marks: &[0x9f14bc], forms: &[STR_EMPTY, 0x9f0e98, 0x9f0e94, 0x9f130c, 0x9f14d8, 0x9f0e90, 0x9f0e88, 0x9f14d4, 0x9f14d8] },',
     '    GrammarRule { marks: &[0x9f14bc], forms: &[STR_EMPTY, 0x9f0e98, 0x9f0e94, 0x9f0e98, 0x9f14d8, 0x9f0e90, 0x9f0e88, 0x9f14d4, 0x9f14d8] }, // mutation',
     'r7_01_1 italian article'),
    # italiano: "promossa" no plural masculino vira " promosso"
    ('r701_it_promossi_como_promosso',
     '    GrammarRule { marks: &[0x9f096c], forms: &[0x9f0960, 0x9f0960, 0x9f0960, 0x9f0954, 0x9f0954, 0x9f0948, 0x9f0948, 0x9f093c, 0x9f0960] },',
     '    GrammarRule { marks: &[0x9f096c], forms: &[0x9f0960, 0x9f0960, 0x9f0960, 0x9f0954, 0x9f0954, 0x9f0960, 0x9f0960, 0x9f093c, 0x9f0960] }, // mutation',
     'r7_01_1 italian participle'),
    # espanhol: "es" no plural fica " es" em vez de " son"
    ('r701_es_son_como_es',
     '    SpanishVerb { mark: 0x9efd1c, singular: 0x9ee8c4, plural: 0x9ee8bc },',
     '    SpanishVerb { mark: 0x9efd1c, singular: 0x9ee8c4, plural: 0x9ee8c4 }, // mutation',
     'r7_01_1 spanish verb'),
    # espanhol: "al" feminino vira "al " no lugar de "a la "
    ('r701_es_al_feminino_como_masculino',
     '    GrammarRule { marks: &[0x9eea00], forms: &[0x9f15d4, 0x9f0cec, 0x9ee9f8, 0x9ee9f0, 0x9ee9e8, 0x9f15d4] },',
     '    GrammarRule { marks: &[0x9eea00], forms: &[0x9f15d4, 0x9f0cec, 0x9f0cec, 0x9ee9f0, 0x9ee9e8, 0x9f15d4] }, // mutation',
     'r7_01_1 spanish article'),
    # dinamarques: o possessivo com a lista sueca ("Viborg U21 Tropp" + "s" -> "Viborg U21 Tropps" em vez de "Viborgs U21 Tropp")
    ('r701_dk_possessivo_lista_sueca',
     'const DANISH_CLUB_SUFFIXES: usize = 0x9eb310;',
     'const DANISH_CLUB_SUFFIXES: usize = 0x9eb2e0; // mutation',
     'r7_01_1 scandinavian possessive before a suffix'),
    # dinamarques: o possessivo depois de "c" no fim ("Kbh C" + "s" -> "Kbh Cs")
    ('r701_dk_s_depois_de_c',
     'const DANISH_POSSESSIVE_FINAL_KEPT: &[u8] = b"CSXZcsxz";',
     'const DANISH_POSSESSIVE_FINAL_KEPT: &[u8] = b"SXZsxz"; // mutation',
     'r7_01_1 scandinavian possessive'),
    # holandes: o possessivo acrescenta "s" tambem depois de um s final ("Ajax" ok, "Twentes" -> "Twentess")
    ('r701_nl_s_sempre',
     "    *suffix = if last == b'S' || last == b's' { Vec::new() } else { grammar_string(GRAMMAR_MARK_S) };",
     '    *suffix = grammar_string(GRAMMAR_MARK_S); // mutation',
     'r7_01_1 dutch possessive'),
    # sueco: "a" depois ignorado ("Allsvensk" + "a" fica "Allsvensk")
    ('r701_sv_sufixo_a_ignorado',
     'const SWEDISH_SUFFIX_MARKS: [usize; 2] = [0x9f1558, 0x99c35c];',
     'const SWEDISH_SUFFIX_MARKS: [usize; 1] = [0x9f1558]; // mutation',
     'r7_01_1 swedish suffix'),
    # sueco: o possessivo com a lista norueguesa ("Malmö B" + "s" -> "Malmö Bs" em vez de "Malmös B")
    ('r701_sv_possessivo_lista_norueguesa',
     'const SWEDISH_CLUB_SUFFIXES: usize = 0x9eb2e0;',
     'const SWEDISH_CLUB_SUFFIXES: usize = 0x9eb2f8; // mutation',
     'r7_01_1 scandinavian possessive before a suffix'),
    # noruegues: "en" sem o neutro ("en " para qualquer genero, em vez de "et ")
    ('r701_no_artigo_sem_neutro',
     '    NorwegianArticle { mark: 0x9f1558, forms: [0x9f1548, 0x9f1544], lower: false },',
     '    NorwegianArticle { mark: 0x9f1558, forms: [0x9f1548, 0x9f1548], lower: false }, // mutation',
     'r7_01_1 norwegian article'),
    # noruegues: "ens" so depois de " Cup" ("NM cup" + "ens" fica em vez de "NM cupens")
    ('r701_no_genitivo_da_copa',
     'const NORWEGIAN_CUP_ENDINGS: [usize; 2] = [0x9f150c, 0x9f1504];',
     'const NORWEGIAN_CUP_ENDINGS: [usize; 1] = [0x9f150c]; // mutation',
     'r7_01_1 norwegian cup genitive'),
]
