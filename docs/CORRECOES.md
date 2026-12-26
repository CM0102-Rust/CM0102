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
| 8 ligas até 2003-01-31 | final2 (com as respostas do Lucas) | igual: 2.536.036.562 sorteios, impressão `4e1def0d34a866da`, 99.420 partidas, banco `15856d8e5e65de0f` (1.688 s a DLL, 1.514 s o exe); 22 correções aparecem no log, entre elas a liga australiana (0x411d82), as seleções (0x544859, 0x69bafb), os regens (0x5d4d52) e a forma (0x62c976) |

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

## 4. As perguntas ao Lucas e o que foi feito (18/12/2026)

O Lucas respondeu: seguir as sugestões, menos o 5 (adiado para o trabalho sobre velocidade de gravação e de simulação e a lógica da simulação, pensando no campo 2D) e o 11 (corrigir: é problema real).

| # | Item | Decisão | Situação |
|---|---|---|---|
| 1 | Deriva dos atributos nos regens (0x5d4d52, 0x7abb1f) | corrigir para os regens novos | **corrigido**: o regen sorteia Posicionamento, Antecipação e Decisões de novo (1 a 20; o Posicionamento do defensor, o melhor de dois sorteios). O reparo da carreira já feita fica para uma ferramenta à parte |
| 2 | Manejo e Reflexos dos goleiros (0x538e7d) | deixar | sem mudança |
| 3 | Forma no fim da temporada (0x62c976, 0x669bd0) | corrigir o clube com jogo | **corrigido**: com jogo nas próximas 3 semanas, o clube fica em temporada para a forma; a parte das nações não selecionadas fica |
| 4 | Líbero da IA (0x6e0230) | deixar | sem mudança |
| 5 | Jogos de fundo e velocidade da máquina (0x6b5ce0) | adiado (Lucas) | adiado |
| 6 | Seleções sem técnico (0x544859, 0x69bafb) | corrigir | **corrigido**: a seleção principal sempre pode ter técnico e abre a vaga |
| 7 | Elenco olímpico (0x76ce1c) | a principal tem prioridade | **corrigido**: com o elenco principal convocado, o olímpico não tira jogador dele |
| 8 | Opções de férias na previsão (0x84b025) | ligar | **corrigido** nos lances planejados; os empréstimos seguem o original |
| 9 | Sorteio da Liga dos Campeões (0x585650) | mudar só no caso que trava | **corrigido**: só quando a metade lota, o clube vai para a outra metade |
| 10 | Notas das eliminatórias (0x911bcb, 0x92028b) | África como a Oceania; investigar a Ásia | **África corrigida**. Ásia investigada: a nota vem da 0x920260 (a mesma da Oceania) e conta só o código 1; nos grupos finais asiáticos os dois primeiros recebem o código 4 (`wc_asia_progress`), então quem se classifica pode ser julgado como fracasso. Falta confirmar o que o código 0x13 guarda antes de mexer |
| 11 | Cash de 32 bits nas telas (0x43f460) | corrigir (Lucas) | **corrigido**: o valor que não cabe fica ao lado do Cash (`cash_set_wide`); teste unitário `wide_cash_tests` |
| 12 | Obra do estádio do promovido (0x599e9d) | converter sem aumentar a capacidade | **corrigido** |
| 13 | Idade de aposentadoria sem cargo (0x7a79c0) | o limite comum | **corrigido**: 61 + sorteio(5) com clube, senão 55 + sorteio(10) |
| 14 | Liga australiana (0x411ce0) | zerar a competição; a divisão 24/10 fica | **corrigido**: a fase volta a −1 a cada temporada |
| 15 | Terceiro lugar depois da final | marcar antes da final | **corrigido de outro jeito** (19/12/2026): a carreira longa com todas as ligas mostrou o efeito real: com a semifinal adiada para depois de 26/5, o terceiro lugar nunca era criado e as copas asiáticas paravam para sempre em 2005. A correção cria o terceiro lugar atrasado antes da final (0x51a150, ver `DEFEITOS_DO_ORIGINAL`), sem mexer na ordem das rodadas nem nas datas |
| 16 | Eliminatórias em bancos editados (0x91df0e) | só se você usa esses bancos | **adiado para a versão nova** (Lucas, 19/12/2026): ele usa bancos que começam antes de 2000; a correção entra junto com a incorporação do NickPatcher, que já trata o caso (`fixworldcuppre2000`), para não corrigir o mesmo defeito de dois jeitos |
| 17 | Histórico polonês (0x442e80), liga estadual (0x444190) | corrigir o polonês; investigar o brasileiro | **pendente**: lida a rotina, o caso polonês (só a fase 1, com 14 jogos somados) parece tratamento deliberado do formato da liga polonesa, não defeito; o brasileiro não foi investigado |
| 18 | Filtro das classificações do ano (0x414b40) | deixar | sem mudança |
| 19 | Comp_Stats no save (0x4ab890, 0x4ac4e0) | sim, se o save continuar carregando nos dois sentidos | **corrigido**: a carga libera as tabelas antigas e o save grava só as sequências vivas (capacidade = contagem; o original lê igual). A ordem das tabelas ficou fora do save: mudaria o formato |
| 20 | Arquivos `.his` (0x5f2840, 0x5f1e50, 0x443cd0) | corrigir | **corrigido**: fecha o arquivo nos erros, guarda a primeira letra, limita os nomes e confere as nações; o 0x443cd0 já avisa por caixa |
| 21 | Rede, memória, destrutor, `-media` | só os que derrubam | **corrigidos** 0x7fc7e0 e 0x4ae770; os outros sem mudança |
| 22 | Olheiro com idade (0x4cba5e) | deixar | sem mudança |
| 23 | CPU a 100% parado | uma espera curta | **corrigido**: a volta sem clique cede 1 ms (fora da simulação dos testes). na tela de configurações, sem clique, a CPU do exe caiu de 4,1% da máquina (um núcleo inteiro) para 0,1% (`normal_exe.py --teste config`, 47 amostras de 5 s cada). Falta o teste tela a tela com o Lucas |
| 24 | Convocado preso na seleção (GoHome) | investigar | **pendente**: não investigado nesta rodada |
| 25 | Pessoa sem nome na carga | investigar | **sem defeito visível**: no banco de 2001 nenhuma pessoa tem id de nome negativo |
| 26 | Linhas LOAN do `player_setup.cfg` (0x7a50f0) | corrigir | **corrigido**: a pessoa com ficha de jogador vem primeiro; o empréstimo recusa quem não é jogador ou já é do destino |
| 27 | Suspenso emprestado a um clube de outro país da mesma liga (0x7e833c) | corrigir (Lucas, 22/12/2026) | **corrigido**: o órgão de um país também cobre os clubes que jogam nas divisões dele. Com três bases editadas (clubes ingleses postos na Escócia e na Irlanda, clubes escoceses na Inglaterra), a carreira parava na caixa em 08/03/2002, 19/03/2002 e 19/04/2003; com a correção, chega a 15/07/2004 nas três. No banco original a carreira da Inglaterra é a mesma, sorteio a sorteio |
| 28 | Estatísticas Árbitros num país com mais de 100 árbitros (0x79d1f0) | corrigir (Lucas, 23/12/2026) | **corrigido**: a tela tem lugar para 100 e o original copia todos os do país quando a competição não tem os seus, e o jogo fecha. Agora copia os 100 primeiros. Só aparece num país com mais de 15 divisões (0x79bf60), com mais competições que as do original. Só a tela muda: nenhuma carreira usa essa cópia |
| 29 | Treinador fora das cinco vagas do próprio clube (0x527240) | corrigir (achado numa base editada, 23/12/2026) | **corrigido**: ao criar o jogo, o original abre a caixa "Database..cpp 1583" sem dizer quem é e segue. Agora não há caixa: o `ddraw.log` diz a pessoa e o clube, e a carreira segue igual. No banco original não há nenhum caso |
| 30 | Jogador emprestado a um clube extinto pelo `player_setup.cfg` (0x7a3a10, 0x8d1130) | corrigir (achado numa base editada, 23/12/2026) | **corrigido**: o jogo descarta o clube sem país, e o jogador ficava com o contrato de empréstimo e sem clube; a cada proposta por ele abria a caixa "Database..cpp 17353". Agora o empréstimo não é feito, ele fica no clube dele, e uma carreira já gravada assim não abre mais a caixa. O banco original não tem nenhum caso |
| 31 | Empréstimo que acaba quando o jogador já não tem contrato com o dono (0x4d07e0) | corrigir (achado numa base editada, 23/12/2026) | **corrigido**: o original abre a caixa "contract_manager..cpp 5941" e deixa o empréstimo como está. Agora ele sai do clube que o tem emprestado e fica livre |

## 5. Os defeitos achados ao corrigir (corrigidos, 18/12/2026)

- `Finance::get_transfer_budget` (0x598800): o salário de uma pessoa repetida nas transferências futuras sai uma vez só; no saldo negativo, a razão de reputação escala o V em vez de substituí-lo.
- `MANAGER_MANAGER::decide_ultimatum_response` (0x6aca50): uma verba já concedida recusa a segunda.
- `os_get_cpu_speed_class` (0x7a1750): sem `cpuspeed` na biblioteca, a velocidade fica desconhecida (o original caía).
- `SweSecond::create_section_stage` (0x892670): o clube além da contagem mantém a divisão.
- `match_pl.cpp`: os dez bytes +0x10e..+0x117 param em 127 (antes só marcação e posicionamento).
- `cash_format_money` (0x441c10): um valor de um dígito sai com o dígito (o original escrevia "0").

## 6. Partida, regras e telas (23/12/2026)

Dezessete defeitos do original, corrigidos na v2.0.5. O defeito e o efeito de cada um estão na seção "Partida, regras e telas" do [DEFEITOS_DO_ORIGINAL.md](DEFEITOS_DO_ORIGINAL.md).

| Grupo | Itens | Muda uma carreira em que nada dá errado? |
|---|---|---|
| A partida | ninguém para bater a bola parada (0x6ceb90); as casas do campo: o 12º na mesma casa (0x6f484d, 0x6f3a60, 0x6cdd00), quem não está na casa que diz (0x6f472d, 0x6cdd50), o lugar vazio (0x6cd35c e mais cinco) e a casa fora do campo (0x6f46b0); a pessoa repetida na troca do computador (0x6e1090); a ordem de ação (0x6bd840) | não: só agem onde o original fecha ou escreve fora do lugar |
| Quedas raras | o clube fora das estatísticas (0x850880 e as outras `set_club_progress`); o clube sem país nas reservas (0x7e6c07); a suspensão de quem está sem clube (0x669bd0) | não |
| Regra | o segundo time no play-off do rebaixamento (0x68527e) | **sim**: muda quem cai. Das ligas do jogo, só a Segunda Divisão sueca tem segundos times que não podem subir e o play-off do rebaixamento |
| Telas e textos | a notícia "No league fate yet" (0x48c6d0); 127 clubes nas Estatísticas de Equipe (0x495976); o menu mais alto que a tela em colunas (0x40344c) | não |
| Bases editadas | as linhas 29, 30 e 31 da seção 4 | não |
| Sem efeito no jogo puro | a Escolha Equipe com uma liga só (0x822696, num exe do NickPatcher com "Manage any team"); o salão da fama num país sem tabela (0x5ef330); o destaque depois da 32ª liga (0x5ed461, 0x81ea7e) | não |

**As provas:**

- **Testes unitários** com memória sintética: as casas do campo (`grid_tests`), quem bate a bola parada e a ordem de ação (`set_piece_tests`), a troca (`substitution_tests`), o progresso sem o clube (`progress_tests`), o menu em colunas (`popup_tests`) e o destaque (`menu_button_tests`).
- **As faltas forçadas:** uma DLL de teste, no ponto de extensão `botao.dll` ([EXTENSAO.md](EXTENSAO.md)), põe as partidas de uma carreira da Inglaterra, com o motor de partida ligado, em cada estado, até 01/09/2001. Antes é a v2.0.4:

| Falta forçada | Antes | Agora |
|---|---|---|
| um lugar vazio na lista da casa | o jogo fecha | chega à data |
| a contagem da casa acima dos jogadores | o jogo fecha | chega à data |
| o jogador que diz estar noutro lugar | chega à data | chega à data |
| o jogador mandado para fora do campo | o jogo fecha | chega à data |
| o 12º em campo e os doze na mesma casa | o jogo fecha | chega à data |
| o reserva que é a mesma pessoa de quem joga | o jogo fecha | chega à data |
| só o goleiro em campo | o jogo fecha | chega à data |
| ninguém do lado em campo | o jogo fecha | chega à data: a simulação rápida decide o resto |
| a temporada de quem está sem clube | o jogo fecha | chega à data |
| o jogo de reservas de um clube sem país | o jogo fecha | chega à data |
| o fim de temporada em cada país | a caixa hall_of_fame.cpp 315 | chega à data, com os 213 países perguntados |
| a notícia de quem passa ou é eliminado | "ERROR: No league fate yet for ..." | a frase do jogo ("... qualificou-se na ...", "... falhou a qualificação ..."), e nada quando não há o que dizer |

- **A carreira não muda** quando nada dá errado. A Inglaterra até 01/07/2002 é a da v2.0.4: 465.303.994 sorteios, `768dbc45e24a1ace`, 19.519 partidas e o mesmo banco. Com o motor de partida ligado, até 20/06/2002, também: 2.333.078.796 sorteios, `a91557abb3425161`, e nenhum dos consertos agiu. As oito ligas (ENG SCO IRL ITA ESP FRA GER POR) até 01/07/2002, também: 1.499.741.256 sorteios, `3ef798df043d6f7c`. Na Suécia até 01/01/2004 a regra do play-off não chegou a agir.
- **O exe independente** é igual à DLL na Inglaterra e nas oito ligas. O jogo normal, em 800 × 600 e em 1920 × 1080: as configurações, um jogo novo e a carga de um save, sem queda.
- **Contra o código de máquina do original:** `conferir_assinaturas.py` (2.477 funções) e `convencoes.py` (6.589 rotinas), sem erro.
- **No jogo:** as Estatísticas de Equipe da Taça da Inglaterra com 127 clubes, até o último da lista. O menu em colunas foi provado só no teste unitário: num jogo novo de seis temporadas, com o banco original, nenhum menu precisou dele.

## 7. O que se achou lendo o porte (26/12/2026)

Corrigido na v2.0.6. Os erros nossos estão em [ERROS_DO_PORTE.md](ERROS_DO_PORTE.md), e os do original na seção "Achados ao ler o porte e nas carreiras longas" do [DEFEITOS_DO_ORIGINAL.md](DEFEITOS_DO_ORIGINAL.md).

| Grupo | Itens | Muda uma carreira em que nada dá errado? |
|---|---|---|
| Erros do porte | olheiros, som, pedido de cargo, lances velhos da narração, convocado perdido, seleção da temporada e outros menores | só a de quem usa: nenhuma carreira sem técnico mudou |
| Regra | a troca por jogadores com um clube espanhol ou português (0x859a27, 0x7d42ec) | **sim**, quando há uma troca dessas |
| Quedas e caixas | a lista dos olheiros, o apelido comprido, o contrato que falta, o save com a lista de classificados vazia, a ficha física de um jogo novo e as outras da tabela | não |
| Bases editadas | a Escolha Equipe em páginas, a Conference de 24, o `euro.cfg`, "Netherlands" e "Timor-Leste", os nomes de outra base, a competição de um clube só | não |
| Textos | a imprensa, as seleções, as línguas, o sinal do euro | não |

**As provas:**

- **Testes unitários:** os da biblioteca, todos certos, com os novos do salário comprido, do gráfico, do euro, do menu embaixo do botão, da barra lateral e do texto nulo.
- **A carreira não muda** quando nada dá errado: a Inglaterra até 01/07/2002 sai igual no exe da v2.0.5 e no da v2.0.6, na mesma pasta (462.226.544 sorteios, `d1be5b85f776d0b4`, 19.369 partidas e o mesmo banco), e as oito ligas (ENG SCO IRL ITA ESP FRA GER POR) dão os números da v2.0.5: 1.499.741.256 sorteios, `3ef798df043d6f7c`.
- **O exe independente** é igual à DLL nas duas. O jogo normal, em 800 × 600 e em 1920 × 1080: as configurações, um jogo novo e a carga de um save, sem queda.
- **Contra o código de máquina do original:** `convencoes.py` (6.589 rotinas) sem erro.
- **No jogo:** o olheiro que traz nomes, o som carregado e o sinal do euro, vistos na tela; a Escolha Equipe em páginas, com páginas de 40 clubes para o teste; dois jogos de 20 minutos com cliques ao acaso (6.856) sem queda; e o jogo novo em 1920 × 1080 foi sozinho até junho de 2010.
- **Só lido no código, não visto no jogo:** a troca com clubes da Espanha e de Portugal, o pedido de adiar uma transferência, a tela de rede, a aba Contrato de um emprestado sem contrato, a reação da torcida, o relatório da multa, os registros de queda, a Taça do Leinster e os códigos da Suécia.
