# Desempenho do jogo (ramo `desempenho`)

O pedido do Lucas (18/12/2026): multithread com medição do ganho de tempo (criação do jogo, processamento), 64 bits se possível, e otimizar a lógica do processamento, aproveitando o paralelismo (hoje as partidas são simuladas uma de cada vez). O trabalho fica no ramo `desempenho` do CM0102-Fixes.

## 1. As ferramentas de medição

- **A tabela de tempos** (`rust/src/perf.rs`): o `timed!("nome", expr)` soma o tempo e as chamadas de cada fase. O laço do dia, a fatia do mundo, os lances da IA, o dia de jogos (por partida: escalação, motor, estatísticas, resultado), os jogos simulados e os passos do `create_game` estão marcados. O `ddraw.log` recebe a tabela (`perf ...`) a cada 30 dias de jogo e no fim da carreira de teste. Vale no jogo normal e na simulação dos testes.
- **O perfil por amostragem** (`CM_PERFIL=1`): uma thread interrompe a thread do jogo a cada milissegundo e anota a instrução em que ela está. `engenharia-reversa/perfil.py LOG --mapa MAPA` traduz os endereços em funções pelo mapa do linker.
- **`CM_THREADS=N`**: o número de threads das regiões paralelas (`rust/src/parallel.rs`). Com 1, o mesmo trabalho roda em ordem na thread do jogo, e é a conferência de que o resultado não depende das threads. O `simular.py` repassa `CM_PERFIL` e `CM_THREADS` só quando pedidos (a CRT copia o ambiente para o heap, e uma variável a mais muda a carreira).

## 2. Onde vai o tempo

**Carreira de teste** (exe, ENG até 2002-01-01, 4 meses de jogo, modo de simulação), antes de mexer: 64 s.

| Fase | Tempo |
|---|---|
| listas de posição da IA (`sort_position_lists`, todo dia) | 16,6 s |
| jogos simulados das ligas não escolhidas (~7 mil partidas pelo motor) | 11,9 s |
| partidas do dia: escalação (`init_match`) 6,0 s, motor 2,4 s, estatísticas 0,8 s | 11,3 s |
| lances da IA (atualização das listas de cada clube 6,3 s) | 8,4 s |
| dia de cada pessoa | 5,7 s |
| criação do jogo | 4,3 s |

**Jogo normal** (exe, sem simulação, carreira de férias, 600 s pelo `normal_exe.py --teste novo`): a maior parte do tempo é espera, não cálculo.

| Fase | Tempo |
|---|---|
| `match day pick` (espera o relógio dos jogos de fundo) | 198 s |
| turno do humano (telas) | 76 s |
| dia do mundo | 62 s |
| listas da IA | 29 s |
| jogos simulados | 18 s |
| partidas do dia | 17 s |

**Perfil por amostragem** (ENG até 2002-01-01, depois das otimizações do §3):
- custo dos testes: cerca de 31% do tempo. São 20% nos desvios com pilha particular, que existem só no modo de simulação, e 11% no registro de cada sorteio (`record_draw`, `check_thread`);
- custo do jogo:
  - escalação, avaliação de cada jogador para cada posição: cerca de 12% (`lineup_slot_score` 7,8%, `perceived_ability` 4,3%);
  - força do time (`team_strength`): 5,2%;
  - escolha de técnico (`score_staff_for_job`): 4,5%;
  - desempenho na partida (`match_performance`): 2,6%;
  - listas de compras da IA (`fill_shortlist_slot`): 2,5%.

## 3. O que já foi feito (mesma carreira, conferida)

| Mudança | Ganho | Prova |
|---|---|---|
| `covered!` com um contador próprio por ponto do código. Antes: um mutex e uma busca linear entre milhares de nomes a cada passagem, inclusive dentro de comparadores do `qsort` | ENG até 2002-01-01: **64 s → 40 s** no exe, 67 s → 37 s na DLL | a carreira DLL × exe deu igual (247.662.790 sorteios, impressão `c189c29a6bec8aea`, banco `7ed3084cd4aefe5a`), os mesmos sorteios e o mesmo banco de antes |
| `sort_position_lists`: as chaves numa passada e as 32 listas ordenadas pelo mesmo `qsort` do VC6, com o comparador Rust chamado direto, em paralelo | 16,6 s → 2,1 s | idem |

A impressão das partidas mudou (`1c2b60d8…` → `5637003a…`) com o mesmo jogo, os mesmos sorteios e o mesmo banco: são bytes não iniciados dentro do motor da partida (sobras de pilha), que mudam com o código. A DLL e o exe continuam iguais entre si.

### 3.1 As férias voam (18/12/2026)

O Lucas: "jogo de férias tem que ser responsivo ao botão, mas pode voar, deve voar, deve simular muito mais rápido, na realidade e nos testes".

| Mudança | Onde |
|---|---|
| Com todos os técnicos humanos de férias, a tela de jogos do dia não abre; os jogos de fundo, que andavam um passo do motor por redesenho dessa tela, rodam direto no `play_the_day`. Um clique pendente abre a tela normalmente | `match_day.rs` `pick_day_match`, `game.rs` `all_humans_on_holiday` |
| A tela de um técnico de férias segue 100 ms depois do carimbo, e não 2 s (250 ms no primeiro passo); um clique renova o carimbo e segura a tela | `menubar.rs` `HOLIDAY_SCREEN_MS` |
| A espera de 1 ms do laço de telas (item 23) não vale no dia de jogos | `scrman.rs` |
| O clube −1 dá um registro zerado (`club_at`): o exe caía na notícia de transferência concluída de um jogador sem clube, um defeito do porte que só apareceu porque o jogo agora chega mais longe | `mem.rs` |

**Jogo normal, 600 s de férias** (`normal_exe.py --teste novo --segundos 600`): antes até 2002-090; sem a tela de jogos do dia, até 2004-330; com a tela de férias de 250 ms, até **2008-030**. São cerca de 4 dias de jogo por segundo, 9 vezes o início. O turno do humano caiu de 352 s para 87 s. Não testado: o clique durante as férias (o teste não clica). Falta o Lucas conferir na mão.

**Testável:** a impressão das partidas deixou de lado o endereço da ficha da partida guardado no motor (+0x4792 e as cópias em +0x9069 e +0x9139, um endereço de pilha). Dois executáveis diferentes, um com 256 bytes a mais na pilha, dão a mesma impressão (`d22b62dd652caf35`), os mesmos sorteios, o mesmo jogo e o mesmo banco. A comparação entre builds volta a valer, e a de DLL × exe continua igual.

### 3.2 As partidas em paralelo (18/12/2026)

Os jogos simulados das ligas não escolhidas e as partidas do dia sem técnico humano jogam juntos, em várias threads. São três fases:

1. **Em ordem, na thread do jogo:** cada partida ganha a ficha, os jogadores virtuais num bloco só dela e o motor. Ganha também o próprio gerador de sorteios (`rng::Stream`), semeado por três sorteios do gerador do jogo, e faz o `init_match`.
2. **Nas threads (`parallel::tasks`):** o motor joga a partida até o fim, sorteando do gerador dela.
3. **Em ordem de novo:** a súmula, os registros, as listas compartilhadas e a liberação.

Por isso a carreira é a mesma com 1 ou N threads.

| O que o motor mexia em comum | Como ficou |
|---|---|
| O gerador de sorteios do jogo | Um por partida, semeado em ordem; os sorteios entram na contagem do teste em ordem |
| O bloco de jogadores virtuais (o original tem 1325 linhas depois das pessoas e um bloco para todos os jogos simulados) | Mais 64 blocos de 50 linhas alocados depois das 1325; a partida *k* usa o bloco −4 − *k* |
| O heap do jogo (o CRT de uma thread só não trava o heap) | Dentro de uma tarefa, os blocos vêm de um alocador à parte (`task_alloc`); a liberação de um bloco do jogo fica para depois, em ordem |
| A lista de lesões e a lista de incidentes do dia | A entrada vai para a lista depois de todas as partidas, na ordem delas |
| Os buffers das chamadas gravadas (`request_buffers`) | Um por thread |
| O motor do `qsort` da ordem dos lances (um global) | O de cada thread |
| A pilha particular dos desvios nos testes | Outra thread passa direto |
| As listas do calendário (o cursor fica dentro da lista; trocar de ano lê e grava arquivo) | O `init_match`, que as lê ao escolher a escalação, fica em ordem; só o motor joga em paralelo |

**Prova:**
- Com `CM_THREADS=1` e `CM_THREADS=8`, a carreira ENG até 2002-01-01 deu idêntica: sorteios, pessoas, partidas e banco.
- A DLL, que joga em 1 thread porque o heap do CRT original não aguenta duas, e o exe com 24 threads também deram a mesma carreira. Só a impressão dos motores difere, porque guarda endereços dos blocos das tarefas.
- Antes dessa prova, três quedas e um travamento mostraram o que era compartilhado: a lista de lesões, o buffer das chamadas gravadas e o cursor das listas do calendário.

**Ganho, jogo normal com 600 s de férias:** até 2009-150, contra 2008-030 com as férias rápidas (cerca de 20% mais dias). Os jogos simulados caíram de 116 s para 69 s. Com a tela de férias de 100 ms, chega a **2010-090**: o turno do humano caiu de 105 s para 47 s. Do início do ramo (2002-090) até aqui são 8 anos de jogo em 10 minutos, contra 9 meses.

**A carreira mudou de propósito:** cada partida sorteia do próprio gerador. Pelo critério dos testes (31/10/2026), vale a carreira Rust ×2 igual. A comparação com o original rotina a rotina (`CM_COMPARAR`) continua com o gerador único, porque o paralelismo só liga no modo Rust.

### 3.3 Todas as ligas carregadas (19/12/2026, pedido do Lucas)

A carreira de teste com todas as nações do `nation.dat` como ligas escolhidas (`--ligas MUNDO`, base MINIMUM, férias, semente 12345), de 2001-07 até 2003-07-01, foi rodada duas vezes, cada uma sozinha na máquina:
- **Referência:** o main, antes deste ramo.
- **Nova:** o ramo `desempenho` com as partidas em paralelo, em 24 threads.

As duas versões têm o mesmo registro de competições (`competition_log.rs`). Os logs ficam fora do git, em `clz_testes\fixes_notas\mundo_*.log`, e a comparação em `mundo_comparacao.md` (`competicoes_log.py`).

| | Referência | Nova | |
|---|---|---|---|
| Início do processo até a primeira partida fechada (a criação do jogo) | 45,8 s | 43,3 s | o passo 0xd (objeto 0x7bfd50) leva 29,6 s |
| 2001, de julho a dezembro | 2.047 s | 831 s | 2,5× |
| 2002, o ano inteiro (uma temporada) | 4.088 s (68 min) | 1.422 s (24 min) | 2,9× |
| 2003, de janeiro a junho | 2.413 s | 759 s | 3,2× |
| **Tudo, até 2003-07-01** | **8.593 s (2 h 23 min)** | **3.055 s (51 min)** | **2,8×** |
| Partidas de competição | 87.445 | 87.389 | |
| Quedas (`EXCEPTION`) | 0 | 0 | |

Com mais ligas há mais partidas por dia e o paralelismo rende mais. Com ENG só, o ganho fica em torno de 10%.

**As competições:**
- As 166 competições aparecem nas duas carreiras, e 136 têm exatamente o mesmo total de partidas no período.
- As outras 30 variam com os resultados: copas com replays e desempates (Inglaterra, Escócia, Portugal, Copa do Brasil), amistosos e reservas, torneios amistosos criados na hora (ids 452 a 458), ligas que terminam no ano (Suécia, Noruega, Finlândia) e jogos adiados ainda pendentes na data de parada, além de acessos e quedas entre os grupos (Croácia A e B, CFA francesa).
- Nenhuma competição ficou sem jogos. O número de clubes por competição e ano só varia onde classificação, acesso ou queda mudam quem joga (copas asiáticas e nacionais, ligas cujo ano civil pega duas temporadas).
- Os gols por partida são os mesmos (2,26 em 2003).
- As correções do original aparecem igual nas duas (`fix ...` no log).

### 3.4 Os lances da IA e a escalação (19/12/2026)

O Lucas pediu os dois próximos passos de uma vez: os lances da IA com as listas de observação dos clubes, e a escalação.

**Onde estava o tempo.** Na carreira com todas as ligas, os lances da IA eram 57% do tempo (1.748 s de 3.055). O perfil por amostragem mostrou o motivo: para cada vaga da lista de um clube (`fill_shortlist_slot`), a IA percorre a lista inteira de jogadores daquela posição no mundo, ou de toda a comissão técnica numa vaga de técnico. Em 10 dias de jogo foram 389 milhões de candidatos visitados (201 milhões de jogadores e 188 milhões de membros de comissão técnica); só 1,25 milhão chegou a receber nota.

**Os candidatos recusados de uma vez** (`shortlist_manager.rs`: `fill_slot_verdict`, `fill_shortlist_slot_body`). Antes da busca em ordem, as threads repassam os candidatos de uma vaga com os mesmos testes do original, na mesma ordem, só lendo. Cada candidato recebe um veredito:

| Veredito | O que a busca em ordem faz |
|---|---|
| fora (recusado antes de qualquer sorteio ou escrita) | pula |
| conhecido (o clube o conhece sem sorteio) | vai direto à nota, ao preço e ao interesse |
| sorteio (estrangeiro: a reputação vista pelo técnico contra random(2000) + base) | sorteia na mesma ordem, com a reputação já calculada |
| em ordem (um teste que escreve ou pode sortear: a concessão de visto, o empréstimo, uma transferência futura marcada) | roda o candidato inteiro como antes |

A nota de um membro de comissão técnica (`score_staff_for_job`, que só lê) também sai das threads. A busca em ordem não mexe no que os testes leem, com uma exceção: o técnico sem ficha de não jogador ganha uma ficha sorteada em `value_player_for_club`. Um clube assim, um clube com técnico humano e a DLL (que roda numa thread só) seguem o caminho antigo, inteiro.

**As threads ficam vivas** (`parallel.rs`): as regiões paralelas passam a usar um conjunto fixo de threads, que gira 100 µs antes de dormir. A thread que chama também trabalha, e espera só as threads que entraram no trabalho. Criar ou acordar 24 threads custava 0,165 ms, mais do que muitas buscas levam, e são milhares de buscas por dia. O tempo da busca em paralelo caiu de 0,205 para 0,107 ms por vaga.

**A escalação** (`match_man.rs`, `pick`): a distribuição dos jogadores nas posições pede a nota do mesmo jogador na mesma posição várias vezes (nos conflitos e em até 100 voltas de trocas). A nota não sorteia e não lê nada que o `pick` escreve. Por isso ela é guardada na chamada, com um hash simples: o SipHash da biblioteca padrão custava mais do que economizava (12% do perfil).

**Prova:**
- ENG até 2002-01-01: a DLL (sem o caminho rápido) e o exe (com ele) deram a carreira de antes, com os mesmos sorteios (249.824.858), a mesma impressão (`b34a766f6f890eed`), o mesmo banco (`7f1e3b9ecf4300db`) e até as mesmas impressões das partidas. Com `CM_THREADS=1` (caminho rápido desligado) e `CM_THREADS=8` deu idêntico, e igual a ontem (248.472.379, `f923559580ee2e66`, `dffbb645…`, `dabfcc1c…`).
- Todas as ligas até 2002-11-04: o `par9` (o ramo antes de hoje) e o novo deram a mesma carreira (4.906.712.586 sorteios, `85dac5f255027988`, banco `301be50eb31acb00`), em 2.087 s e 1.184 s. Uma variante que recalcula cada nota guardada e anota quando a guardada difere não anotou nenhuma.
- A carreira de ontem (§3.3) diverge desta a partir de 2002-306. Ela foi rodada antes da tela de férias passar de 250 para 100 ms, e essa troca muda o jogo de um dia. O `par9` mostra que as mudanças de hoje não mudam nada.

**Ganho, todas as ligas até 2003-07-01** (log em `clz_testes\fixes_notas\mundo_fast6.log`, comparação em `mundo_fast6_comparacao.md`):

| | main | ontem (§3.3) | hoje |
|---|---|---|---|
| 2001, de julho a dezembro | 2.047 s | 831 s | 359 s |
| 2002, o ano inteiro | 4.088 s | 1.422 s | 832 s |
| 2003, de janeiro a junho | 2.413 s | 759 s | 491 s |
| **Tudo** | **8.593 s (2 h 23 min)** | **3.055 s (51 min)** | **1.727 s (29 min)** |
| lances da IA | | 1.748 s | 684 s |
| escalação (`init_match` do dia e dos jogos simulados) | | 240 s | 107 s |

As competições de 2001 batem com as de ontem, com as mesmas 150 competições e 27.924 partidas; as diferenças começam em novembro de 2002, pela divergência acima. Nenhuma queda.

ENG até 2002-01-01: o exe foi de 31 s para 23 s e a DLL de 39 s para 32 s.

**Jogo normal, 600 s de férias:** até **2012-000**, contra 2010-090 ontem, sem queda. Os lances da IA levaram 120 s dos 600, e o `init_match` 76 s.

### 3.5 Provas para o release, duas corridas e a criação do mundo (19/12/2026, tarde)

O Lucas: o exe novo tem de abrir os saves do 3.9.68 e a carreira tem de seguir; o comportamento pode mudar por escolha nossa, a abertura do save não.

**Os saves:**
- O save de férias gravado pelo jogo original carregou na referência (o exe original com a nossa DLL) e no exe novo, e as duas carreiras foram até 2001-10-01 iguais (1.672.902.002 sorteios, a mesma impressão e o mesmo banco; `prova_save_exe.py --sav`).
- Doze saves reais abriram no jogo normal (`normal_exe.py --teste carga`, 120 s cada), inclusive o `Inter.sav` do Lucas, o de 2,5 GB e os dois saves do Pau com arquivos faltando. O `besiktas_cinco_defeitos.sav`, estragado de propósito no corpus do corretor, cai aos 6 s; o 3.9.68 cai do mesmo jeito, e o `Inter.sav` abre nele.
- O save gravado pelo exe novo é igual, item por item, ao gravado pela referência (`prova_save_exe.py`).
- A comparação rotina a rotina com o original (ENG até 2001-09-01) só divergiu nas três correções de ontem que mudam o resultado de propósito (0x544859, 0x539750, 0x60ba80).

**Duas corridas entre threads** (o resultado mudava de uma execução para outra; o save item a item as pegou, a impressão da carreira não):
- As lesões pendentes de uma partida jogada em paralelo eram guardadas por thread com o número da tarefa, que recomeça a cada lote. Com o pool de threads de hoje, uma thread achava as lesões de outro lote. Agora a chave leva também o lote (`parallel::task_key`).
- A nota do árbitro era gravada de dentro da partida, na ordem em que as threads terminavam (duas partidas do lote podem ter o mesmo árbitro). Agora é gravada depois do lote, na ordem das tarefas, como as lesões e os incidentes.
- Prova: duas carreiras ENG até 2001-12-30 gravaram saves de 87 MB idênticos byte a byte, e duas com todas as ligas até 2001-09-29, saves de 199 MB idênticos.

**A criação do mundo:** a tabela de idiomas de todas as pessoas era reordenada por inteiro (`qsort`) a cada idioma novo. Agora, com a tabela estritamente ordenada e sem idioma 0xff, o registro entra no lugar, que é a ordem que o `qsort` daria. Com registros que o comparador acha iguais (o original cria alguns: a mesma pessoa e o mesmo idioma duas vezes), o `qsort` roda como antes, porque só ele dá a ordem desses pares. O passo 0xd da criação com todas as ligas caiu de 30 s para 6 s, com a mesma carreira.

**Carga e gravação:** passaram a ter cronômetro (`load: ...`, `save: ...`, e a tabela vai para o `ddraw.log` logo depois de cada uma). O `Inter.sav` carrega em 0,5 s, o de 2,5 GB em 0,36 s, e um save de 87 MB grava em 0,1 s: não são gargalo.

**A carreira longa** (todas as ligas, 2001-07 a 2008-07, sete temporadas, 7.592 s): nenhuma queda, de 159 a 170 competições e cerca de 41 mil partidas por ano. As que faltam num ano são as de dois ou quatro anos (Copa, Eurocopa, eliminatórias, Copa América, amistosos de pré-temporada), com uma exceção: as duas copas de clubes da Ásia paravam em 2005 e não voltavam mais. A causa é um defeito do original (`DEFEITOS_DO_ORIGINAL`, 0x51a150). As finais asiáticas marcam a semifinal para 24/5 e o terceiro lugar e a final para 26/5. Quando a semifinal é adiada para depois dessa data, a copa cria na hora a partida atrasada da final, mas não a do terceiro lugar: a copa nunca termina e nenhuma edição nova é sorteada. A correção cria o terceiro lugar atrasado como a final; só com o Japão, a Taça das Taças segue com 60 jogos por ano de 2005 a 2007. A carreira longa rodada de novo com a correção (7.330 s) não teve queda, e as duas copas asiáticas jogaram todos os anos até 2008; fora os torneios de dois ou quatro anos, nenhuma competição teve buraco.

**Tempo, todas as ligas até 2003-07-01** (com a carreira já mudada pela correção do terceiro lugar e outras sessões na máquina): 1.823 s, no mesmo patamar dos 1.727 s da manhã (main: 8.593 s). A criação do mundo levou 44 s. Jogo normal, 600 s de férias: até 2011-330, sem queda.

**A pasta para jogar e as fotos de fundo** (19/12/2026, relatado pelo Lucas): na primeira abertura, em 800x600, o menu Preparar Jogo aparecia desenhado por cima dos restos das Definições. Não era defeito do jogo: a pasta tinha sido montada da instalação de trabalho em 1920x1080, com as fotos de fundo convertidas para 1920x1080 em `Pictures` (4.147.248 bytes cada; as originais de 800x600 têm 960.048). O `Display::draw_screen` não pinta uma foto maior que a tela, e o que estava na tela antes fica por baixo. Com as fotos de 800x600 em `Pictures`, a tela sai certa (`normal_exe.py --teste config`). Uma pasta para jogar em 800x600 leva as fotos originais.

## 4. Os próximos passos

1. **O `init_match` em paralelo**: as listas do calendário guardam o cursor dentro delas (171 pontos no código leem ou escrevem esse cursor direto). Com um cursor por thread, a escolha da escalação também iria para as threads.
2. **O resto dos lances da IA** (684 s de 1.727 com todas as ligas): a busca em paralelo ainda passa por todos os candidatos de cada vaga (0,58 ms por vaga com todas as ligas). Os testes que não dependem do clube (cargo, ficha, aposentadoria) poderiam ser lembrados entre as vagas do mesmo dia, se o que os muda for rastreado.
3. **O dia dos contratos e o dia de cada pessoa** (272 s e 228 s com todas as ligas): ainda em ordem.
4. **O ritmo de tempo real fora das férias**: o que sobrou do `pick` e das telas quando o técnico joga.
5. **64 bits**: depende da troca dos endereços fixos e dos ponteiros de 32 bits dos dados por símbolos e índices (opção B do `EXE_INDEPENDENTE.md`) e de como fazer as contas do x87 em 80 bits sem ele (§5); por partes, depois do paralelismo. O Lucas pediu para não começar ainda (18/12/2026).

## 5. Marcos medidos antes (15/11/2026, com a DLL de trabalho)

Medições com a DLL de trabalho (desvios no exe original), para comparar quando houver um executável próprio.
Sempre na mesma bancada e com a máquina sem outros testes; cada número foi repetido e deu igual.

### Criar um jogo novo (do início do processo até o primeiro dia da carreira)

`simular.py --ate 2001-07-25 --motor sim --modo {rust|original} --ligas {ENG|MUNDO}`, bancada 5, 15/11/2026,
com 2.478 rotinas em Rust (leva 299 publicada).

| Ligas | Original | Rotinas em Rust (DLL) | Diferença |
|---|---|---|---|
| ENG | 9 s | 10 s | +11% |
| MUNDO (209 nações) | 238 s | 253 s | +6% |

**Leitura:** as cópias em Rust estão hoje *mais lentas* que o original, e a causa é a forma do trabalho, não as
cópias: cada rotina portada é alcançada por um desvio (um salto a mais e a pilha particular da DLL), e a criação
do mundo chama os construtores de competição milhares de vezes. Num executável só, sem DLL nem trampolim, essa
camada desaparece.

**Onde está o tempo da criação do mundo** (hipóteses a medir, não medidas ainda): leitura do banco em muitas
chamadas pequenas (o mesmo padrão que achamos no contêiner do save), alocação intensa (uma competição por vez,
no alocador da biblioteca da época) e os laços de tamanho fixo que a reescrita vem encontrando.

**Sobre 64 bits:** nada nesta medição depende do tamanho do ponteiro. O obstáculo dos 64 bits é outro: o original
faz as contas em x87 com intermediários de 80 bits, que não existem em SSE; um executável de 64 bits mudaria
resultados (reputação, moral, valor) a menos que a precisão seja emulada, o que custa justamente desempenho.
