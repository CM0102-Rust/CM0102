# Correções dos defeitos do original (CM0102-Fixes)

Este repositório parte do main público (64099b76, 18/12/2026) e corrige, no Rust (`rust/src/motor/...`), os defeitos listados em [DEFEITOS_DO_ORIGINAL.md](DEFEITOS_DO_ORIGINAL.md). A correção vale para a DLL e para o exe independente (`exe/`, montado pelo `montar_exe.py`), que usam o mesmo código. A situação de cada item está na coluna "Situação" da lista; este documento diz como as correções foram feitas e provadas, e o que ficou para o Lucas decidir.

## 1. Como cada correção está marcada

- No código, um comentário curto `fix (DEFEITOS_DO_ORIGINAL <endereço>)` explica o que o original fazia.
- Quando a correção muda o resultado, a macro `fixed!` (em `rust/src/motor/macros.rs`) escreve no `ddraw.log` uma linha `fix <endereço> (#n): <o que fez> (the original would ...)`. Ela sai na 1ª, 2ª, 3ª, 10ª, 100ª, 1000ª... vez, com a contagem. É a prova de que o caminho defeituoso acontece numa carreira, e mostra o valor que o original teria usado (o defeito antes) e o valor corrigido (a ausência depois).
- Na lista, a situação é "**corrigido** (Fixes, 18/12/2026): ...". Os itens que a cópia Rust já resolvia desde o porte (lixo de pilha trocado por 0, proteções contra nulo) estão marcados "corrigido (desde o porte)". Dois itens são "não se aplica" e um é "sem defeito no 3.9.68".
- `engenharia-reversa/marcar_defeito.py ITENS.tsv` marca as linhas da lista em pt e en de uma vez.

## 2. O que foi corrigido

| Grupo | Itens |
|---|---|
| Nomes e textos | sobrenome dos árbitros renovados (0x79cee0); frases da diretoria sobre o elenco (0x693850); link e gênero da notícia do time reserva rebaixado (0x48ee40); texto da temporada "2009/0" |
| Contas | nota do técnico visitante (0x868830); dias cortados no recurso (0x557000); dinheiro em 64 bits: verba de transferência (0x599135), conferência da oferta (0x8cfe51), pedidos e ultimato à diretoria (0x6a8e56, 0x6acfa5), salário máximo (0x5968ee); memória livre (0x7a1737) |
| Jogadores | perda de velocidade por lesão (0x62b7b0); criatividade com CA ≥ 125 (0x6ec010); jogador-treinador em uma vaga só (0x7a65d0); atrito com o próprio contrato (0x5d6d10); elenco sem cópias repetidas (0x53bd10, 0x7a6f10, 0x53c190, o caminho do 0x4cbd20 e do empréstimo ao time B); idade em byte (0x53ab90); jogos e gols pela seleção param em 255; marcação e posicionamento acima de 127 (0x6ef644, 0x6ef6d8) |
| Lixo de pilha | N da liga na confiança da diretoria (0x697c40, aprovado em 26/10); prêmios do ano (0x931ae0); média do lado sem minutos (0x6d1cc0); bit 0x80 do registro de pessoa na criação (0x828548); vagas da Copa de 2002 (0x92bf50) |
| Competições | árbitros além de 15 ligas (0x79bf60); Supercopa irlandesa (0x63b2ae); promédios da Segunda argentina (0x409d41, 0x409e24, 0x409d7e); seção sueca com menos clubes (0x892693); desempate da Série A (0x641dc0); qualificação europeia (0x584990); livro de inscritos cheio (0x585a5a, 0x5862a4, 0x633e03); contagem de convocados (0x7772f7); ordem do histórico (0x444500); recorde de média (0x4a19f0); menu da Copa Intercontinental (0x6695ac); disputa de pênaltis (0x6be931) |
| Mercado e diretoria | marcas de lance no estado 2 (0x84aec6); rescisão cancela as ofertas (0x4e567f); "rejeitar abaixo do preço" nas férias (0x8c8233); permissão de trabalho dos emprestados (0x8c3ba6); vaga do clube visto (0x90d893) |
| Banco e save | índice de nomes por nação (0x539750, as duas linhas); resolução dos índices do banco (0x5315a0, as duas linhas); chaves de clube depois do corte (0x60ba80); reputação sorteada na criação (+0x80); suspensão internacional achada pelo id (0x556c10) |
| Proteções contra nulo (comunidade) | 0x8e7bec, 0x85a556, 0x8e8827, 0x48ce46, 0x84aebb, 0x86d606, 0x8c94c5, 0x5f74ac, 0x4b07b0, 0x8c3caa, 0x85d8a0 (aprovado), 0x4ae300, 0x88bc70; Histórico das divisões sem estatísticas (0x4901b7); convocação com repetidos (0x76c021) |

## 3. As provas

### 3.1 Carreiras longas (o exe independente contra a DLL, as duas com as correções)

O `comparar_exe.py` roda a carreira automática de férias duas vezes na mesma pasta de teste (`D:\Sistemas\clz_testes\fixes_jogo`, uma cópia limpa do `jogo_testes`): primeiro a DLL em modo Rust, depois o exe independente. As duas têm as correções; têm de chegar à data e dar iguais entre si. Os binários de cada rodada ficam em `D:\Sistemas\clz_testes\fixes_bin\<lote>` e o resultado em `D:\Sistemas\clz_testes\fixes_notas\`.

| Carreira | Binários | Resultado |
|---|---|---|
| ENG até 2002-01-01 | lote 1 (26 correções) | igual: 245.798.433 sorteios, impressão `d5ada91c4b24048d`, 10.254 partidas, banco `a54d7954d6518932` |
| 8 ligas até 2003-01-31 | lote 5 | igual: 2.519.436.398 sorteios, impressão `c71f1a7f124dab61`, 99.330 partidas, banco `e16e6462992a7ce7` (1.684 s a DLL, 1.399 s o exe) |
| ENG até 2002-01-01 | final | igual: 247.131.693 sorteios, impressão `c1c4e5217af76546`, 10.314 partidas, banco `9c7f43dbc4cbb9ef` |

A carreira sem correções (main público, `docs/EXE_INDEPENDENTE.md` §6) dava 245.349.756 sorteios e a impressão `2e5838c65cb77a0a` nas mesmas condições: as correções mudam a carreira, como esperado, e a mudança é a mesma nos dois binários.

### 3.2 As correções vistas nas carreiras

Linhas `fix` dos logs das carreiras (DLL e exe dão as mesmas). Cada uma mostra o defeito (o valor do original) e o valor corrigido. Exemplos da carreira ENG até 2002-01-01:

```
fix 0x697c40 (#1): club 0x1b20dba6: league size 20 (the original would read 0)
fix 0x697c40 (#100): club 0x1b22fe9b: league size 24 (the original would read 20)
fix 0x868830 (#1): away manager season points 1171 (the original would add the home side's 34)
fix 0x6ec010 (#1): CA 132 creativity from vision 12 (the original would keep -40)
fix 0x5d6d10 (#1): friction on the player's own contract (the original would use squad slot 10, 0x1b9afd28)
fix 0x7772f7 (#1): call-ups of the last club 0x1b2fb762 (1) recorded
fix 0x4a19f0 (#1): all-time rating record not given to a holder of 3 games
fix 0x8c3ba6 (#1): loaned player 0x1b9c4872: the match counts for his work permit
fix 0x84aec6 (#1): bid markers cleared for a club in state 2
```

Na carreira de 8 ligas até 2003-01-31 apareceram também:

```
fix 0x79cee0 (#1): referee second name from the second-name table
fix 0x62b7b0 (#1): injury lowers pace 19 (the original would lower acceleration 18)
fix 0x7a65d0 (#1): player-coach 0x1b9bda04 in one empty coach slot only
fix 0x6ef644 (#1): match player byte +0x112 251 kept at 127
fix 0x931ae0 (#1): year rating entry 0x27282bc5 found in an unfilled slot: collected
fix 0x60ba80 (#1): club row 1215 -> 669: 2 keys rewritten (the original would rewrite 1)
fix 0x539750 (#1): nation 56 name stretch of 3 rows written (the last group)
fix 0x92bf50 (#1): World Cup draw slots zeroed (the heap left something there)
fix 0x7a1737 (#1): free memory 4095 + 4095 MB (the 32-bit sum would wrap)
fix club +0x80 (#1): club 2340 without reputation: 3483 (the original would write -101)
```

As linhas `fix` da DLL e do exe são as mesmas, menos a 0x7a1737: no modo de simulação a DLL fixa a memória livre em 2047 MB, e o exe lê a da máquina (com mais de 4 GB a soma do original daria a volta).

Correções vistas nas carreiras (19 das 64 marcas `fixed!`): 0x697c40, 0x5d6d10, 0x868830, 0x6ec010, 0x7772f7, 0x84aec6, 0x8c3ba6, 0x90d893, 0x4a19f0, 0x539750, 0x60ba80, 0x62b7b0, 0x6ef644, 0x79cee0, 0x7a1737, 0x7a65d0, 0x92bf50, 0x931ae0, club +0x80.

### 3.3 O jogo normal

`normal_exe.py` (sem variável `CM_*`, sem simulação, janela numa área de trabalho própria) com o exe final, na pasta `D:\Sistemas\clz_testes\fixes_normal`: configurações, jogo novo e carga de save (FeriasTesteSave), 300 s cada, sem parada, sem caixa e na janela de 800×600 (resultado em `fixes_notas\normal_exe_final.txt`).

### 3.4 O que não foi exercitado

As correções de caminhos raros não aparecem nas carreiras de teste: o banco de 2001 sem edição não tem clube sem nação, liga sem clube, nação com 16 ligas, seção sueca incompleta (a divisão extra não é escolhida), estouro de dinheiro acima de 2 bilhões, idade acima de 127 ou mais de 255 jogos pela seleção. Nelas a prova é a leitura do código contra a desmontagem citada na lista. As outras correções (as proteções contra nulo, o dinheiro acima de 2 bilhões, a divisão sueca extra, os textos de tela) não foram exercitadas por carreira; o exe com todas elas passou no jogo normal (§3.3) e nas carreiras acima.

## 4. Perguntas ao Lucas

Itens que mudam regra de jogo de forma discutível, ou cuja correção não está clara pela lista. Nenhum foi mexido.

1. **Deriva dos atributos nas carreiras longas** (0x5d4d52 Posicionamento dos defensores; 0x7abb1f Antecipação e Decisões dos regens e o passo dos goleiros). A comunidade propõe um atributo novo para cada regen e um reparo da carreira já feita. Corrigir, e de que jeito?
2. **Manejo e Reflexos dos goleiros** (0x538e7d, 0x539406): a normalização tira a metade da soma dos dois. Defeito ou regra?
3. **Forma no fim da temporada** (0x62c976, 0x669bd0): o clube com final europeia ou playoff depois do fim da liga perde forma; nações não selecionadas usam datas fixas. Corrigir (o clube fica "em temporada" até o último jogo)?
4. **Líbero escolhido pela IA** (0x6e0230): pode ser regra. Mexer?
5. **Jogos de fundo dependem da velocidade da máquina** (0x6b5ce0): a correção deles é um segundo gerador por dia de jogo. Fazer?
6. **Seleções sem técnico** (0x544859, 0x69bafb): a vaga só abre para nação com mais de 150 (100) jogadores na criação. Abrir sempre para a seleção principal?
7. **Elenco olímpico tirando jogadores do principal** (0x76ce1c): a correção deles pula o jogador do principal "com janela aberta". Qual é a regra certa: nunca tirar, ou só quando a principal tem jogo marcado?
8. **Opções de férias na previsão de resposta** (0x84b025): o teste das opções é código morto. Ligar?
9. **Sorteio da Liga dos Campeões** (0x585650): o 5º clube da mesma nação fica sem grupo. A correção deles muda a escolha só quando nenhum sorteio termina. Fazer assim?
10. **Notas das eliminatórias** (0x911bcb África, 0x92028b Ásia): o sentido dos códigos 0x12/0x13 não está claro (a lista diz "previsto", o Rust diz "antes/agora"), e a Ásia usa os códigos 4, 5 e 7 para classificado. Confirma que a regra é a da Oceania (−1 só quando passa a 1) mais os códigos asiáticos?
11. **Cash de 32 bits nas telas** (0x43f460): alargar o Cash para 64 bits nas 9 lojas e nas notícias? É uma mudança grande de interface.
12. **Obra do estádio do promovido** (0x599e9d): os assentos contam duas vezes. Qual deve ser a conta (converter os lugares em pé sem aumentar a capacidade)?
13. **Idade de aposentadoria de quem não é jogador** (0x7a79c0): usa o byte baixo de um ponteiro. Que limite usar?
14. **Liga australiana** (0x411ce0): zerar a competição no fim da temporada e a divisão 24/10 em vez de 36/5 (números da comunidade). Aplicar?
15. **Terceiro lugar depois da final** (0x797474, 0x40aede, 0x40cfce): tirar a disputa de terceiro lugar ou marcá-la antes da final?
16. **Eliminatórias com bancos de início antecipado** (0x91df0e): só com bancos editados. Corrigir a ordem dos sorteios?
17. **Histórico polonês e de ligas com fases curtas** (0x442e80), **liga estadual brasileira no histórico** (0x444190): mudam o que entra no histórico. Mexer?
18. **Filtro das classificações do ano por nação** (0x414b40): Holanda, França, Suécia, Dinamarca e Bélgica com regras diferentes. Unificar (pessoa ou competição)?
19. **Comp_Stats no save** (0x4ab890, 0x4ac4e0): gravar a ordem das tabelas e a contagem certa das sequências muda o formato do save. Pode?
20. **Arquivos de história `.his`** (0x5f2840, 0x5f1e50, 0x443cd0): conferir as nações, fechar o arquivo nos erros e avisar quando o histórico some. Fazer?
21. **Jogo em rede** (0x7ff500, 0x77ac00, 0x568560, 0x7fc7e0, 0x7ff630), **sem memória** (0x4ae770), **destrutor do Comp_Stats** (0x49f450) e **`-media`** (0x7da190): sem efeito no jogo normal. Corrigir mesmo assim?
22. **Olheiro com idade** (0x4cba5e): a comparação com 28 não decide nada. Era para ter limite de idade?
23. **CPU a 100% parado** (inventário #5 do NickPatcher): pôr uma espera no laço da interface muda o ritmo das telas. Fazer?
24. **Convocado preso na seleção** (GoHome): a causa não é conhecida. Investigar?
25. **Pessoa sem nome na carga** (`load_database`): [inferência] os três nomes vão para a tabela de nomes comuns. Investigar antes de mexer?
26. **Linhas LOAN do `player_setup.cfg`** (0x7a50f0, 0x8bf400): só com bases que trazem essas linhas. Corrigir (só jogadores, e conferir o destino)?

## 5. Outros defeitos achados ao corrigir

Comentários do próprio porte que não estão na lista (ficam para uma próxima rodada):
- `Finance::get_transfer_budget` (0x598800): depois de uma pessoa repetida nas transferências futuras, lê o contrato da linha seguinte; no saldo negativo, a razão de reputação substitui o V em vez de escalá-lo.
- `MANAGER_MANAGER::decide_ultimatum_response`: uma verba já concedida não impede a segunda.
- `os_get_cpu_speed_class` (0x7a1750): `GetProcAddress` sem conferência.
- `SweSecond::create_section_stage`: o clube além da contagem perde a divisão.
- `match_pl.cpp`: os outros bytes +0x10e..+0x117 também podem passar de 127 (só marcação e posicionamento foram medidos).
