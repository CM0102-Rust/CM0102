# O exe independente

Destino decidido pelo Lucas (23/11/2026, reafirmado em 15/12/2026): um `cm0102.exe` compilado do Rust, que **não carrega nem lê o exe original em tempo de execução**. A DLL (`rust/`, carregada pelo exe original) continua sendo a prova rotina a rotina até o fim do porte; o exe independente se prova por carreiras contra a carreira Rust da DLL (§6).

Divisão do trabalho (15/12/2026): a sessão principal termina as rotinas que faltam (a fila); esta frente faz a parte do exe que não depende delas. Os números abaixo são do commit 155750d46 e se refazem com `python engenharia-reversa/inventario_exe.py --lista`.

## 1. O que o exe precisa além das rotinas já portadas

| Item | Tamanho | Quem faz |
|---|---|---|
| Rotinas desviadas para Rust | 6.498 (6.481 na tabela `routines!`, 17 em `date.rs`, `rng.rs`, `simulation.rs` e nas portas do motor) | feito |
| Rotinas que faltam (a fila) | 81 | sessão principal |
| Fora do desvio (`levas/fila/fora_do_desvio.txt`) | 83 | este exe (§1.1) |
| A biblioteca C do compilador (CRT do Visual C++ 6) | 0x944c10–0x967000, ~137 KB, fora do mapa de funções | este exe (§1.2) |
| Funções do jogo chamadas pelo Rust e ainda sem Rust | 12 | feitas ou na fila (§1.3) |
| Desvios de volta à original (`original_fn` fora dos comparadores) | 296 rotinas | feito (§1.4) |
| Importações do Windows | 9 DLLs, 145 funções | feito no exe (§3) |
| Recursos do PE | 3 cursores, 5 ícones e os 2 grupos de cada (`.rsrc`, 4,6 KB) | feito: os do original, no endereço dele (§5) |
| `.rdata` | 127 KB (95 KB fora dos zeros) | feito: dados em Rust (§4) |
| Valores iniciais da `.data` | 1,39 MB (1,38 MB fora dos zeros) | feito: dados em Rust (§4) |
| `.bss` (o resto da `.data`) | 3,2 MB | memória zerada |

### 1.1 Fora do desvio (83)

- **Construtores estáticos e destrutores do `atexit`** (~55): a tabela dos construtores C++ (`__xc_a..__xc_z`, 0x987000..0x98709c) tem 39 entradas; 21 já são Rust (desviadas), 18 não: `coach_init_static_global`, 15 `contract_manager_static_date_*_init`, `fix_man_init_fixture_legs_list`, `screen_manager_static_init`, `crt_init_register_atexit_84c7d0`, `staff_contracts_init_static_date`. São de 16 a 48 bytes: o construtor de uma data ou lista global e o `atexit` do destrutor.
- **Desfazer de exceção** (6): os destrutores que o tratamento de exceção chama; no exe em Rust não há exceção C++, mas o destrutor pode ser chamado por outra via (conferir cada um).
- **O `WinMain`** (0x68d370), **o laço principal** (0x5cc6b0, 0x5cccd0) e **a bomba de mensagens** (0x68d520, `pump_messages`, chamada pelo Rust em 4 lugares).
- **`utils_get_time_ms`** (0x90c510, trampolim: desviá-lo mudava o relógio da simulação na DLL; no exe é só a função).
- Trampolins do vinculador (4) e fragmentos que não são rotina (7): no exe não existem.

### 1.2 A CRT do compilador

O exe original traz a biblioteca C do Visual C++ 6 ligada dentro dele. O mapa da comunidade a trata como um bloco só (0x944c10, 140 KB), e o placar a deixa fora da conta; mas o exe independente precisa dela:

- **A entrada** (`WinMainCRTStartup`, 0x947a13), na ordem: `GetVersion` nas variáveis da CRT; `_heap_init` (0x948aeb); os dados de thread (0x94c5ec); `GetCommandLineA` e `GetEnvironmentStringsA`; `_setargv` e `_setenvp`; `_cinit` (0x945907: o ponteiro `[0xad6c14]` do ponto flutuante, os 5 inicializadores C de 0x9870a0 e os 39 construtores C++); `GetStartupInfoA`; `_wincmdln`; `WinMain`; `exit`.
- **Os 44 pontos da CRT que o Rust chama** (os nomes são do `exe_fns.rs`): memória (`malloc`, `free`, `calloc`, `realloc`, `operator new`/`delete`, os iteradores de vetor), arquivos (`fopen`, `fread`, `fwrite`, `fseek`, `ftell`, `fclose`, `remove`, `rename`, e uma dezena sem nome no mapa, provavelmente `fgets`/`fprintf`/`_mkdir`...), textos (`sprintf`, `strtok`, `strstr`, `strncmp`, `stricmp`, `makepath`, `splitpath`, `bsearch`...), `atexit`, `exit`, `srand`. Outros 4 da CRT já são Rust na DLL (`time`, `clock`, `rand` e o espaço em disco, em `simulation.rs`).
- **A heap precisa ser a mesma.** O jogo desempata algumas ordenações pela ordem dos ponteiros (ver `allocator.rs`), então o exe só dá a mesma carreira que a DLL se cada `malloc` devolver o mesmo endereço. A heap ativa da CRT (`[0xde4404]`) é escolhida na partida por 0x9489a3: no Windows 2000 e depois (versão NT ≥ 5) dá **1, a heap do sistema**, e o `malloc` é um `HeapAlloc` da heap da CRT arredondado a 16 bytes (as heaps de blocos pequenos V5/V6 só valem em sistemas mais antigos; a versão Rust para com uma mensagem nelas). O `malloc` em Rust reproduz isso (e as alocações da própria partida da CRT: a tabela do `atexit` de 0x80 bytes, o vetor do stdio, as cópias do ambiente e da linha de comando), sobre o mesmo `HeapAlloc`/`VirtualAlloc` que a DLL já troca pelo alocador reproduzível. O ponto de partida é o `rust/src/allocator.rs` (o alocador da simulação, ligado pelo `cm0102-base/src/ganchos.rs`): a SBH em Rust se apoia nele, sem outro mecanismo de reprodução.
- **`sprintf` e companhia** têm de escrever o mesmo texto que a CRT do VC6 (vírgula flutuante com `%f`/`%g`, `%s` nulo...): o texto vai para notícias, telas e o save.

### 1.3 Funções do jogo chamadas pelo Rust e ainda sem Rust

Feitas nesta frente e desviadas só no exe (`standalone.rs`, `install_exe_only`), porque na DLL ficam com a original (portas de passagem da fita das comparações):
- `game_run` e `game_main_day_loop`, a partir do item fz_d_1 da fila. O laço chama cada rotina pelo endereço, como o original: o desvio roda a rotina na pilha particular da simulação, e o motor da partida guarda o endereço de uma variável local dela.
- `LLIST::add_tail` e o construtor do nó;
- `Match_Events::add_event`;
- `STAFF_CONTRACT::apply_event_flags`;
- `player_stats_get_apps_for_club`;
- `Friendly::add_result`.

As que faltavam eram da fila da principal. `load_database_from_files` e `database_free_all_tables` (r7_02_2), `shared_noop_ret4` (fz_a_7) e `Comp::get_match_importance` (fz_a_3) entraram com a leva 385. `WorldClubChamp::WorldClubChamp` (rx10_11) e, só nas 8 ligas, três da Itália (rx12_14, rx12_15) entraram com a 386; o commit provisório que as trazia antes saiu. A lista sai do modo de exploração (§6).

### 1.4 Os desvios de volta à original (296 → 0)

Eram as rotinas em Rust que entregavam um ramo raro à original. Quase sempre era o caminho de erro: argumento nulo leva à caixa de erro do jogo e ao retorno. Em 15/12/2026 os ramos passaram a Rust, lidos da desmontagem. Cada um segue a ordem dos testes do original, com a caixa (`show_error_at`, ou `fatal_error_at` quando o jogo sai) com o arquivo e a linha do original e o mesmo retorno. Quando o original cai (leitura de ponteiro nulo, divisão por zero), a cópia cai no mesmo ponto (`read_volatile`, `x86_idiv` em `cup.rs`).

Os ramos em que o original lê pilha nunca escrita ou estoura o próprio quadro foram corrigidos por decisão do Lucas e estão anotados no `DEFEITOS_DO_ORIGINAL`:
- os 9 textos de data com dia do ano negativo;
- `fill_team_stats_rows`;
- `auto_respond`;
- `build_board_player_performance_text`;
- `text_draw_wrapped` com mais de 50 linhas.

As duas telas do setup que o exe 1080 reescreve leem as colunas do exe (§5). `inventario_exe.py` conta 0 desvios fora dos comparadores.

## 2. O desenho da memória (decisão)

O código Rust usa endereços fixos do exe original em três formas: os globais (`G_*`, `KEY_*`, ~6.400 constantes com nome, leituras `read_u32(0x…)`), as funções (2.105 `FN_*`, chamadas por `transmute`) e os ponteiros que estão **dentro dos dados**: as tabelas de métodos virtuais na `.rdata` apontam para a `.text`, a `.data` guarda ponteiros para textos, tabelas e funções, e os registros do jogo guardam ponteiros entre si.

**A. Os mesmos endereços (recomendado agora).** O exe reconstrói o espaço de endereços do original antes de o jogo começar: a faixa 0x400000..0xde7000 é dele, a `.rdata` e a `.data` são copiadas para ela (geradas como Rust, §4), enche a `.text` de `int3` e escreve, no endereço original de cada rotina portada, o mesmo `jmp` que a DLL escreve. Todo `FN_*`, todo método virtual e todo ponteiro de função guardado nos dados continuam caindo na cópia Rust; o que não foi portado para com o endereço. A importação é preenchida como o carregador do Windows faria. O código Rust não muda (3 pontos pequenos no `rust/`: `detours.rs`, `iat_hooks.rs`, `lib.rs`, mais o módulo `standalone.rs`).
- Custo: feito nesta sessão (~250 linhas no `exe/`, ~80 no `rust/`, ~90 no `montar_exe.py`). Restrição: o exe é de 32 bits e a **própria imagem dele** cobre a faixa. Provado na primeira execução: num processo comum o Windows já pôs, antes de qualquer código nosso, arquivos mapeados, pilhas de threads e heaps em 0x400000..0xe30000 (no jogo original quem ocupa a faixa é o exe); reservar na partida não dá. Solução: o exe se vincula em 0x400000 com `/ALIGN:0x1000000` (a primeira seção do vinculador vai para 0x1400000) e o `montar_exe.py` acrescenta, sem mover nada, a seção `.orig` (sem bytes no arquivo; leitura, escrita e execução) de 0x401000 até a primeira seção; como o Windows exige seções contíguas, o alinhamento volta à página e cada seção é estendida até a seguinte. O carregador entrega a faixa zerada e gravável (cópia na escrita).

**B. Trocar os endereços por símbolos.** Cada global vira um `static` Rust, cada `FN_*` vira a função, e os dados passam a ser estruturas com ponteiros resolvidos pelo vinculador.
- Custo: as ~6.400 constantes e 2.105 funções são mecânicas, mas os ponteiros dentro dos dados não: o exe original **não tem tabela de relocação** (`.reloc`), então cada ponteiro da `.rdata` e da `.data` precisa ser achado por análise, e um que escape vira corrupção silenciosa. Somam-se os deslocamentos crus que ainda restam no código. É a campanha de legibilidade levada até o fim: meses, e não destrava nada que A não destrave.

**Recomendação: A agora, B aos poucos depois do exe 1:1.** Com A o exe roda assim que as rotinas acabarem; B passa a ser a limpeza (e o caminho para 64 bits, `PROJETO.md` §6 item 10), feita por região, com o exe já provado como referência.

## 3. O crate do exe (`exe/`)

`exe/` é um binário que depende do `rust/` como biblioteca (o `rust/Cargo.toml` passou a gerar `cdylib` e `rlib`; a DLL não muda). A partida (`exe/src/main.rs`):

1. confere que a faixa da imagem original (a seção `.orig` da própria imagem) está ali e gravável;
2. copia os dados gerados (`exe/src/data/`); o cabeçalho PE em 0x400000 é o do próprio exe, então o diretório de importação do original vem como constante (`data::IMPORT_DIRECTORY`);
3. enche a `.text` de `int3`; um tratador de exceção vetorizado transforma o `int3` em "a rotina 0x… ainda não foi portada" (caixa de mensagem, ou só o log com `CM_OCULTO`, e código de saída 3);
4. preenche a tabela de importação do original (`DDRAW!DirectDrawCreate` é o vídeo do próprio núcleo; a `ddraw.dll` da pasta nunca é carregada);
5. chama `ddraw::standalone::install`: os mesmos desvios do modo Rust da DLL, sem a conferência dos bytes originais (não há), e os trampolins das originais trocados por uma parada com o endereço;
6. refaz a entrada da CRT original na ordem dela, chamando cada passo pelo endereço original.

Compilar: `python engenharia-reversa/dados_exe.py` (só depois de mudar nomes no `rust/`; os dados gerados estão no git), depois `python engenharia-reversa/montar_exe.py` (o `cargo build --release` no `exe/` e a seção `.orig`; sai em `exe/target/i686-pc-windows-msvc/release/cm0102-rust.exe`; o `cm0102.exe` do vinculador sozinho não roda). O log é o `ddraw.log` ao lado do exe, como na DLL.

## 4. Os dados como Rust (`engenharia-reversa/dados_exe.py`)

Lê o `cm0102.exe` 3.9.68 (confere o MD5) e escreve `exe/src/data/{rdata,data,rsrc}.rs`: cada trecho fora dos zeros como `(endereço, b"bytes")`, cortado em cada endereço que o `rust/src` já nomeia, com o nome ao lado (690 nomes na `.rdata`, 1.635 na `.data`). Depois de escrever, reconstrói a imagem a partir dos arquivos gerados e a compara byte a byte com o exe (`--conferir` faz só isso): as três partes saem iguais.

Os arquivos gerados somam 2,8 MB de código, quase tudo bytes ainda sem nome (a `.data` tem 1,38 MB fora dos zeros). Vão para o git, pela decisão de 23/11 (os dados da `.rdata`/`.data` escritos como Rust); o nome dos trechos cresce junto com o `rust/src`, regerando com a ferramenta.

## 5. Onde o exe para hoje

**Estado em 15/12/2026 (noite):** a CRT em Rust (`rust/src/vc6crt.rs`, `vc6print.rs`, `vc6stdio.rs`, `vc6spawn.rs`) faz a partida inteira do original, na ordem dele: versão do Windows, heap, `_ioinit`, ambiente, `argv`/`environ`, `_fpmath`, os 5 inicializadores C. Os 39 construtores C++ rodam; os 18 que estavam fora do desvio estão em `exe/src/fora.rs`.

A biblioteca cobre:
- a heap, `atexit`/`exit`, cadeias de texto, `bsearch`, `qsort`, `rand`;
- `_splitpath`/`_makepath`, `getenv`, `clock`, `_findfirst`/`_findnext`, `localtime`/`gmtime`;
- `_stat`/`_access`/`_getcwd`, o `sprintf` inteiro, o `sscanf` dos inteiros;
- o stdio de arquivos, `setjmp`/`longjmp` (com o desfazer de SEH), `system`/`_spawnlp`.

Cada parte tem autoteste contra a CRT original na DLL (`crt_selftest.txt`).

O `WinMain` e a bomba de mensagens estão em Rust (`exe/src/main_loop.rs`), na variante do exe portátil: a pasta do jogo é a do exe e o CD nunca é pedido (Lucas, 15/12/2026). Os recursos (ícones, cursores) são os do original, no endereço dele: o `montar_exe.py` aponta para 0xde5000 o diretório de recursos do cabeçalho, e a partida confere que o ícone e o cursor são achados.

**Em janela por padrão (18/12/2026, Lucas).** O exe independente abre em janela nos dois modos, como se a linha de comando sempre tivesse `-windowed`: o `win_main` acrescenta ` -windowed` quando a linha não tem nem `-windowed` nem `-fullscreen`. `-fullscreen` pede a tela cheia do original.

**Portátil por padrão (18/12/2026, Lucas).** O exe independente faz sozinho, sem patch, o que o `patch_portatil.py` faz nas cópias `*-portatil.exe`: as checagens do CD seguem o caminho da cópia portátil (a primeira unidade conta como CD e o arquivo conta como achado; decisão de 15/12, no motor); o `win_main` faz `chdir` para a pasta do próprio exe e nunca lê a chave `HKLM\...\Championship Manager 01-02\Location` (nada no Rust usa as entradas da IAT `RegOpenKeyExA` 0x967000 e `RegQueryValueExA` 0x967004); a pasta do usuário gravada no game.cfg é lida e ignorada (`config_read_game_cfg`, decisão de 15/12), e os saves ficam na pasta do jogo. **Várias instâncias:** o mutex de instância única ("Championship Manager 2001/02 Process") recebe o hash do caminho do exe (`iat_hooks::create_mutex_a`, o mesmo da DLL). O mesmo exe na mesma pasta continua bloqueado ("Already Running"); outra pasta ou outro exe abre ao lado. O "outro rodando" que o Lucas viu em 18/12 era verdadeiro: o `cm0102-rust-1080.exe` antigo, da tela preta, estava aberto desde 11:43 na mesma pasta `CM0102_Rust`, numa janela de 800×600.

Prova (`normal_exe.py`, carga sob o cdb, 300 s):
- duas instâncias ao mesmo tempo, 800 em `exe_normal` e 1080 em `exe_normal_2`, cada uma na sua área de trabalho (`--mesa`), com mutex diferente; a do Lucas seguia aberta ao lado: OK;
- registro (`--cdb`): 388 e 390 chaves abertas, nenhuma do jogo (a chave existe nesta máquina e aponta para a pasta do CLZ);
- game.cfg (`--pasta-cfg`) com a pasta de usuário `exe_normal_outra` (que existe): a pasta de saves que o jogo guarda na memória (Config +0xf) é a do próprio teste. A mutação que aceita a pasta gravada (como o original) faz o teste reprovar. A carga sozinha não discriminava: o `-load` não usa essa pasta, só os diálogos de gravar e carregar.

**Os dois modos.** O exe escolhe pelo próprio nome, como o par original: com "1080" no nome (por exemplo `cm0102-rust-1080.exe`) roda em 1920×1080, senão em 800×600. **Provisório (Lucas, 16/12/2026):** o 1080 vai virar uma opção na tela de configurações (o lugar ainda será decidido); até lá vale a escolha pelo nome.
- O 1080 aplica os bytes que o `cm0102-1080.exe` tem diferentes e o motor lê: `TEXT_READS_1080`, gerado pelo `dados_exe.py`, e as trocas da `.data` (`DATA_1080`).
- A largura escalada do texto (0x602174) está em Rust.
- As telas de nacionalidade e de time leem do exe as colunas.
- `comparar_exe.py --1080` roda esse modo contra a DLL no `cm0102-1080.exe`.

**Estado em 16/12/2026:** o exe roda a carreira inteira sem a exploração e sem ler o `cm0102.exe`, nos dois modos (§6). As rotinas da fila que faltavam vieram com as levas 385 e 386 (antes, num commit provisório desviado só no exe, já retirado), e a matemática x87 da CRT (`_CIpow` e a sua cadeia, `_ftol`) foi transcrita em `rust/src/vc6math.rs` pelo `asm_crt.py`.

Para achar quem chamou uma rotina não portada, a parada registra o endereço de retorno (`exe: called from`) e o nome da função Rust pelo mapa do vinculador (`exe/target/i686-pc-windows-msvc/release/deps/cm0102.map`).

**Autoteste da CRT na DLL** (`crt_selftest.txt` na pasta do jogo, bancada 9): cada rotina em Rust e a original lado a lado, em casos sorteados, deram 0 diferenças:

- `sprintf`: 2.000.000 de formatos;
- `qsort`: 20.000 vetores;
- cadeias: 50.000 casos;
- `sscanf`: 300.000 casos;
- `localtime`/`gmtime`: 200.000 casos;
- arquivos: 3.000 roteiros;
- `_stat`/`_findfirst`: 19 casos.

**Prova na DLL (`engenharia-reversa/prova_crt.py`, bancada 9):** a mesma carreira Rust com a partida e a heap da CRT originais e com as em Rust (`crt_rust.txt` na pasta do jogo) sai igual até 2001-231: 48.264.322 sorteios, impressão `966350d6dbbecb35`, partidas e banco iguais; nos globais da CRT logo depois da partida só difere `_acmdln` (o ponteiro que o Windows devolve, por processo), agora fora da comparação.

Primeira execução (15/12/2026, `CM_OCULTO=1`, fora da pasta do jogo):

```
exe: original image mapped at 0x400000..0xde7000; 145 imports from 9 DLLs
standalone: 6490 routines hooked to Rust at their original addresses
exe: detours installed; original start-up
exe: STOP The game reached the routine at 0x948aeb, which is not ported to Rust yet.
```

Código de saída 3. As 145 importações resolvem; 6.490 desvios instalados (os outros 8 só existem na simulação em lote ou no modo comparando). A primeira rotina não portada no caminho é a `_heap_init` da CRT (§1.2 e §7, item 1).

## 6. As provas do exe (`comparar_exe.py`, `prova_save_exe.py`)

**A carreira.** Com a mesma semente, a carreira do exe tem de dar a mesma impressão, os mesmos sorteios, as mesmas partidas e o mesmo banco que a carreira Rust da DLL. O `comparar_exe.py` roda as duas na mesma pasta de jogo, que é própria (a bancada 9, nunca `jogo\` nem o `jogo_testes` da principal), com a máquina do `simular.py`:
- primeiro a DLL no `cm0102-portatil.exe` (com `--1080`, no `cm0102-1080.exe`);
- depois o exe, com um nome do mesmo tamanho (`cm0102-rust-800.exe`, `cmrust-1080.exe`). A linha de comando vai para o heap na partida, e um nome mais comprido desloca o heap e muda a carreira (o jogo desempata ordenações pelo endereço).

```
python engenharia-reversa/comparar_exe.py --jogo D:\Sistemas\CM0102\copias\bancada9\jogo_testes --ate 2002-01-01 [--1080] [--ligas "ENG ESP ITA FRA BRA JPN AUS USA"]
```

**O modo de exploração** (`--explorar`, `CM_EXPLORAR`; só diagnóstico, nunca no exe entregue). O exe toma o `.text` do exe da carreira da DLL antes dos desvios e põe `int3` no começo de cada rotina que ficou com o original. Na primeira vez em que o jogo chega a uma delas, o byte volta, a rotina vai para o log ("exe: explore") e o jogo segue. Assim uma carreira lista tudo o que falta e já se compara com a da DLL.

Resultados em 16/12/2026 (bancada 9), **sem `CM_EXPLORAR`**: o exe não lê nem copia nada do `cm0102.exe`.

| Carreira | Resultado (exe = DLL) |
|---|---|
| ENG até 2002-01-01, 800×600 | igual: 245.349.756 sorteios, impressão `2e5838c65cb77a0a`, partidas 10.254, banco `71851cd7641c4ccc` |
| ENG até 2002-01-01, 1080 | igual: 244.590.253 sorteios, impressão `ebbd082ec2f56552`, partidas 10.223, banco `dcceafab26ad6640` |
| 8 ligas até 2002-06-01, 800×600 | igual: 1.598.596.014 sorteios, impressão `bf93a2e862f43bbf`, partidas 63.187, banco `c61ddf1dfb3802fd` |
| 8 ligas até 2002-06-01, 1080 | igual: 1.603.464.959 sorteios, impressão `f9b308c4be1b42dc`, partidas 63.282, banco `6ffda2609ea067ab` |
| 8 ligas até 2003-01-31, 800×600 (17/12) | igual: 2.526.262.325 sorteios, impressão `e8e739d4c4888e89`, partidas 99.388, banco `7ac6afc0fa5c5f7f` |
| 8 ligas até 2003-01-31, 1080 (17/12) | igual: 2.528.354.886 sorteios, impressão `54f442a48004bb82`, partidas 99.460, banco `6c5ab95b49aa9ce7` |

**O save.** O `prova_save_exe.py` grava o `qstart\PROVA.qst` do início rápido pela DLL (Rust) e pelo exe e compara item a item, com a máscara de relógio do `prova_save.py`. Resultado, sem `CM_EXPLORAR`: iguais no 800×600 (16.823.046 bytes, 106 itens) e no 1080 (16.826.963 bytes).

**A carga de um save** (`prova_save_exe.py --sav SAVE --ate DATA`): uma cópia do save é carregada (`-load`) pela DLL e pelo exe, com o técnico de férias da prova do save (`CM_FERIAS`), e as duas carreiras andam até a data; os logs ficam em `ddraw_dll.log` e `ddraw_exe.log`. Resultados em 17/12/2026, sem `CM_EXPLORAR`, todos iguais à DLL:

| Save | 800×600 | 1080 |
|---|---|---|
| FeriasTesteSave (137 MB, julho de 2001), até 2001-08-28 | igual: 720.813.640 sorteios, impressão `74e424a32848e57f` | igual |
| Inter.sav (247 MB, janeiro de 2002), até 2002-01-31 | igual: 1.895.424.722 sorteios, impressão `f0003f8e07636db6` | igual: 1.906.853.811 sorteios, impressão `720dbdca85befee4` |

Para a carga, o exe precisou de:
- o `_flush` da CRT, chamado pelo endereço pelo contêiner do save (`cm0102-base`);
- os terminadores do `exit` (`__endstdio`, a volta do filtro de exceção) e o resto do fechamento do stdio;
- o `CM_FERIAS` instalado depois dos desvios do motor (no exe ele envolve a rotina Rust).

E apareceram dois defeitos reais, de código do original lido como dado:
- as tabelas da `.text` lidas com índice variável (a tabela de saltos do `is_undisputed_action_code`, três tabelas de casos), que a busca de literais do `dados_exe.py` não via (`TABELAS_TEXT`). Sem elas, a primeira partida depois da carga chamava `exit(-1)`;
- no 1080, os 12 pesos de colunas da visão de posições da aba de elenco, em 0x601eeb, dentro do código do patch, carregados por `mov edx, 0x601eeb` (0x459a22). O 1080 só tem dois imediatos que apontam para dados dentro do código dele (0x459a23 e 0x82259f), os dois agora em `LEITURAS_1080_EXTRA`.

**Diagnósticos:**
- `CM_EXE_SEM=0x…,0x…` deixa endereços do `install_exe_only` com o código da exploração.
- `CM_EXPLORAR_FAIXA=lo-hi` (com `CM_EXPLORAR`): o código original só nessa faixa da `.text`. Quando a exploração bate com a DLL e o exe não, bissectar a faixa acha o byte de código que o motor lê como dado (foi assim que se achou o 0x601eeb).
- `dump_engine.txt` na pasta do jogo grava o hash de cada motor de partida em `engines.txt` e a memória da partida de número N em `engine.bin`.
- `foto.txt` na pasta do jogo, com `CM_RASTRO`: só a foto da memória do dia (`dados.bin`, `heap.bin`), sem a lista de sorteios.
- O log diário traz a palavra de controle da FPU (`fcw=`); o `exit` registra os endereços de código da pilha.

**O jogo normal** (`normal_exe.py`, 18/12/2026). As provas acima rodam em modo de simulação, que desvia rotinas por conta própria (o relógio fixo, o `time()`, o disco e a memória). Uma rotina que só a simulação desvia nunca chega à armadilha nessas provas. Foi o que aconteceu com o `time()` da CRT (0x946ebb): o Lucas abriu o `cm0102-rust-1080.exe` numa pasta limpa e o exe parou logo depois do hall da fama. O `time()` agora é Rust (`vc6crt::time`, com GetLocalTime, GetSystemTime e o fuso, como o original). O `inventario_exe.py` passou a não contar os desvios da simulação e da sonda de pilha, que só existem sob as suas variáveis; com o porte, nada mais falta.

O `normal_exe.py` abre o exe como um jogador abre, sem nenhuma variável `CM_*` e sem simulação, numa cópia da pasta limpa (`clz_testes\exe_normal`). A janela é de verdade, numa área de trabalho própria, fora da tela do Lucas. Faz três testes e falha com `exe: STOP`, `exe: FATAL`, uma caixa do jogo ou o exe saindo antes da hora:
- `config`: sem `game.cfg`, o jogo para na tela Game Settings. No 800×600 o teste clica Sound Off e Ok por `PostMessage` e confere que o jogo grava o `game.cfg` e chega ao menu Setup Game;
- `novo`: com o `game.cfg` de teste, jogo novo pelo `auto_setup.cfg` (técnico de férias);
- `carga`: com o `game.cfg` de teste, `-load` de uma cópia do FeriasTesteSave.

O jogo novo achou um segundo defeito, do porte e não só do exe: a notícia de oferta (`write_offer_made_news_text`, 0x8d3520) lia o gênero do clube vendedor antes de saber se havia vendedor. Com um jogador sem clube (vendedor −1), a leitura caía 0x245 bytes antes da tabela de clubes. No exe essa tabela começa uma região do heap e o endereço não está mapeado, então o jogo caía ao montar a tela de notícias. O original só lê o vendedor no ramo em que ele existe, e o porte agora faz o mesmo.

`--dll` roda a referência (o exe original com a `ddraw.dll`) nas mesmas condições; `--dll --puro --gdi` roda o `cm0102_GDI` puro, sem nada nosso, que desenha por GDI e por isso sai na foto (o original DirectDraw puro não abre no Windows 11 e na área de trabalho própria sai preto). Por elas se viu que:
- ~~a tela preta com elipses do 1080 numa janela de 800×600 é a apresentação~~ (errado, corrigido abaixo: era um defeito do porte, igual na DLL);
- o menu Setup Game translúcido por cima da tela Game Settings, depois do Ok, é o comportamento do próprio jogo: o GDI puro mostra a mesma imagem.

**O 1080 no jogo normal (18/12/2026).** O Lucas abriu o `cm0102-rust-1080.exe` e viu uma tela preta numa janela de 800×600. A abertura do vídeo do `game_config.cpp` (`config_open_display`) passava 800×600 fixos, onde o 1080 empurra 1920×1080. A DLL sobre o `cm0102-1080.exe` desvia essa mesma rotina (as assinaturas do 1080 estão no `signatures.rs`) e tinha o mesmo defeito; as provas de carreira não o viam porque a simulação não olha a tela. Agora as três chamadas leem a largura e a altura dos imediatos do exe que roda (`exe_immediate`). As outras rotinas que o 1080 muda já liam o 1080: conferido rotina a rotina pela diferença entre o `cm0102-portatil.exe` e o `cm0102-1080.exe`.

A referência do 1080 é a DLL em modo original (`normal_exe.py --dll --original --1080`, `CM_ORIGINAL=1`): o código do próprio 1080 com a nossa camada de vídeo, fotografável. O `normal_exe.py` agora reprova um quadro de tamanho errado (1920×1080 no 1080, 800×600 no outro) e clica também no 1080, levando o layout de 800×600 pela mesma escala dos stubs do patch.

**A janela 10 pixels menor.** A área cliente do exe saía 790×590 (1910×1061 no 1080), contra 800×600 do original. O original é um programa do subsistema 4.0, e o exe ligado saía 6.0: daí em diante o Windows informa a borda da janela sem o acolchoamento, e o jogo, que dimensiona a janela pelo `GetSystemMetrics`, ficava menor. O linker não aceita menos de 5.01 no x86; o `montar_exe.py` grava 4.0 no cabeçalho depois do link.

`--cdb` roda sob o cdb (Windows Kits, x86): numa queda ficam `cdb.txt` (registradores e pilha) e `queda.dmp`; os endereços da pilha se resolvem pelo mapa do linker (`comparar_exe.chamador`). O teste guarda a foto da janela (`foto_*.png`) e o log (`ddraw_*.txt`) de cada teste. Resultado em 18/12/2026, exe com as duas correções, 15 minutos por teste sob o cdb: configurações, jogo novo e carga sem STOP e sem queda, nas duas resoluções.

## 7. Próximos passos desta frente

1. ~~A CRT inteira; os construtores, o `WinMain`, a bomba de mensagens e o laço do jogo; os recursos; os desvios de volta à original; o modo 1080, incluindo as 15 rotinas que o 1080 reescreve; as provas da carreira e do save~~ (feito, §1 a §6).
2. ~~As rotinas da fila que faltavam; o teste final sem `CM_EXPLORAR` nos dois modos~~ (feito, §6). As levas 385/386 trouxeram as rotinas; o commit provisório saiu.
3. O teste das telas com o Lucas (§8).

## 8. Roteiro para o Lucas

1. Copie `exe\target\i686-pc-windows-msvc\release\cm0102-rust.exe` (gerado pelo `montar_exe.py`) para a pasta do jogo. Para jogar em 1920×1080, dê a ele um nome com "1080", por exemplo `cm0102-rust-1080.exe`. A pasta precisa dos `Data\` do jogo e, para o 1080, dos fundos que o `resolucao.py` gera.
2. Abra com dois cliques: ele abre em janela sem precisar do `-windowed` (`-fullscreen` para a tela cheia). Ele não lê o `cm0102.exe` e não precisa da `ddraw.dll`; o vídeo é o do próprio núcleo. Uma rotina que ainda falte mostra a caixa "routine at 0x… not ported" e fica no `ddraw.log`.
3. Crie um jogo, passe alguns dias, abra telas, grave e carregue o save.
4. Se algo parar ou ficar diferente do jogo de sempre, o `ddraw.log` da pasta diz onde.
