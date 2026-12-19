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

## 4. Os próximos passos

1. **O `init_match` em paralelo**: as listas do calendário guardam o cursor dentro delas (171 pontos no código leem ou escrevem esse cursor direto). Com um cursor por thread, a escolha da escalação também iria para as threads.
2. **Os lances da IA e as listas dos clubes** (`computer bids`, `club shortlist update`): 120 s e 100 s de 600; as listas também têm o cursor dentro, como as do calendário.
3. **A escalação** (`match_man_init`, `lineup_slot_score`): o mesmo jogador é avaliado para as mesmas posições várias vezes; guardar as notas.
4. **Os lances da IA**: um clube por thread na avaliação, aplicando os lances em ordem.
5. **O ritmo de tempo real fora das férias**: o que sobrou do `pick` e das telas quando o técnico joga.
6. **64 bits**: depende da troca dos endereços fixos e dos ponteiros de 32 bits dos dados por símbolos e índices (opção B do `EXE_INDEPENDENTE.md`) e de como fazer as contas do x87 em 80 bits sem ele (§5); por partes, depois do paralelismo. O Lucas pediu para não começar ainda (18/12/2026).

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
