# Mapa do bloco do save

Levantamento para as levas do save (ordem combinada: match_screens/match_day, **save**, Database, competições). Só leitura: desmontagem do `cm0102.exe` 3.9.68, o mapa da comunidade (`referencias/cm0102-function-map`), `docs/mapa_funcoes.csv` e o projeto irmão `D:\Sistemas\CM3SaveEditor`. O formato do contêiner e a correção acima de 2 GB estão em [SAVE_2GB.md](SAVE_2GB.md).

Tamanhos em bytes, medidos do início ao último byte antes do enchimento (o "size" do mapa da comunidade não é em bytes).

## 1. As funções

### si/code/zipdir.cpp (o contêiner)

Nenhuma tem SEH. Todas usam a CRT de arquivo do jogo (`fopen` 0x945b00, `fread` 0x945bfe, `fwrite` 0x945ce6, `fseek` 0x946a22, `fclose` 0x945a09). A estrutura aberta (`ZFILE`, 0xa3191 bytes, `new` 0x944cf1) guarda o arquivo em +0, modo +4, posição lógica +8, item +0xc, estado do RLE +0x10/+0x14/+0x18, cabeçalho e índice em +0x19/+0x25, buffer de leitura +0x41705 e de escrita +0x72445 (0x30d40 bytes cada).

| Endereço | Nome | Bytes | O que faz | Quem chama | Rust | Aloca / arquivo / UI |
|---|---|---|---|---|---|---|
| 0x9326e0 | `zopen` | 1051 | abre um item para ler, ou acrescenta um para gravar (cria o contêiner com o cabeçalho) | 114 chamadas em ~70 rotinas: `load`/`save` dos subsistemas, `load_database`, `save_database`, `zextract`, `zadd` | **sim** (158ª, `conteiner.rs`) | aloca 0xa3191; arquivo |
| 0x932b00 | `zclose` | 294 | gravando: esvazia o buffer, fecha a repetição pendente do RLE e regrava cabeçalho + índice inteiros (0x416ec bytes) no começo; fecha e libera | as mesmas, 288 chamadas | não | libera; arquivo; efeito único |
| 0x932c30 | `zread` | 468 | `fread` dentro do item; no tipo 4 decodifica o RLE | 521 chamadas: subsistemas, `db_files_read_*`, `load_game_data`, `zextract`, `zseek` | não | arquivo |
| 0x932e10 | `zwrite` | 611 | `fwrite` no item; soma ao tamanho no índice; no tipo 4 codifica o RLE | 327 chamadas: subsistemas, `db_files_write_*`, `save_game_data`, `zadd` | não | arquivo |
| 0x933080 | `zseek` | 239 | `fseek` dentro do item; no tipo 4 volta ao começo e relê | `load_database` | **sim** | arquivo |
| 0x933170 | `ztell` | 76 | `ftell` dentro do item | `save_database` | **sim** | arquivo |
| 0x9331c0 | `zget_archive_id` | 342 | lê o cabeçalho e devolve o dword +4 (0x16 `.sav`, 0x17 `.qst`; 0x14 se falhar) | `check_saved_game_file`, `check_quick_start_file` | não | aloca 0x416ec; arquivo; caixa de erro |
| 0x933320 | `zextract_matching_files` (desempacotar) | 746 | para cada item cujo nome casa com o padrão: `zopen` + `zread` em blocos de 0x30d40 + `fwrite` num arquivo da pasta | `load_game_data` (`*.tmp`), `load_database` (`*.lng`) | não | aloca 0x3f7a0 (0x944e46) + 0x416ec; cria arquivos; caixa de erro |
| 0x933610 | `zadd_matching_files` (empacotar) | 582 | `file_find_first/next` (0x4c0aa0/0x4c0b50) na pasta; cada arquivo vira item: `zopen` gravando + `fread`/`zwrite` em blocos de 0x30d40 + `zclose` | `save_game_data` (`*.tmp`, tipo 3 ou 4), `save_database` (`*.lng`) | não | arquivo; caixa de erro |
| 0x933860 | `zget_matching_size` | 405 | soma os tamanhos dos itens que casam com o padrão (`int` com sinal: passa de 2 GB negativo) | `load_game_data` (espaço em disco antes de desempacotar) | não | aloca 0x416ec; arquivo; caixa de erro |
| 0x933a00 | `zipdir_match_filename_pattern` | 79 | casa nome com padrão com `*`, sem diferenciar maiúsculas | `zextract`, `zget_matching_size` | não | pura |

O RLE do tipo 4 não tem rotina própria: está dentro de `zread`, `zwrite` e `zclose` (e `zseek`, já em Rust, relê pela `zread`).

### cm3/code/Setup.cpp e auxiliares (gravar e carregar)

| Endereço | Nome | Bytes | O que faz | Quem chama | SEH | Carreira automática |
|---|---|---|---|---|---|---|
| 0x82e430 | `save_game_data(caminho, a4)` | 6927 | grava o save inteiro (fluxo na §2) | menu (`menubar_handle_command`), `create_game_from_setup_file` (`.qst`) | sim | só pelo `quick_start.cfg` (`save_grande.py`), tipo 3 |
| 0x82a9c0 | `load_game_data(caminho)` | 14950 | carrega o save inteiro (§2) | tratador da tela Setup Game (0x81bd70, sem nome no mapa: Restore e `-load`), rede | sim (40 desenrolamentos) | não; sem cliques só com `-load <save>` |
| 0x82ff40 | `free_game_data(flag)` | 1500 | apaga os objetos de todos os subsistemas, os `*.tmp` e zera o estado do jogo | `setup_run_front_end`, `create_game_from_setup_file`, `game_main_day_loop`, `game_fatal_cleanup`, rede | não | **sim** (abertura) |
| 0x827110 | `create_game_from_setup_file(cfg, qst)` | 3129 | lê `auto_setup.cfg`/`quick_start.cfg`, cria o jogo e grava o `.qst` ou acrescenta o técnico | `setup_run_front_end` | não | **sim** |
| 0x838e10 | `check_saved_game_file` | 152 | filtro da caixa de arquivos: aceita id 0x16 | caixa de arquivos (ponteiro) | não | não (cliques) |
| 0x839290 | `check_quick_start_file` | 165 | filtro: aceita id 0x17 e versão igual | caixa de arquivos (ponteiro) | não | não |
| 0x838eb0 | `valid_saved_game_version` | 977 | abre `general.dat`, lê versão e resumo, compara com a do exe | `check_quick_start_file` | sim | não |
| 0x8395b0 | `save_fifa_transfer_rules(zip)` | 421 | grava `fifa_transfer_rules.zip` (2 bytes) no save | `save_game_data` | não | não |
| 0x839760 | `load_fifa_transfer_rules(zip)` | 436 | lê o mesmo item; regra em vigor = estado 5 | `load_game_data` | não | não |
| 0x591f80 | `build_save_game_summary` (file_screens.cpp) | 712 | monta o resumo do `general.dat` (nações, técnicos, data, versão, tempo de jogo) | `save_game_data` | não | não |
| 0x524d30 | `save_database_for_game` (Database.cpp) | 26 | chama `save_database` 0x52dad0 | `save_game_data` | não | não |
| 0x524d10 | `load_database_from_stream` (Database.cpp) | 21 | chama `load_database` 0x528540 | `load_game_data` | não | não |
| 0x90cd50 | `utils_clear_temp_folder` (utils.cpp) | 453 | apaga os arquivos de `CM3_TEMP` em grupos de 100 | `create_game`, `load_game_data`, `free_game_data`, `database_free_all_tables` | não | **sim** |

Nenhuma destas está em Rust. As rotinas `load`/`save` de cada subsistema (~30 pares, listados na §2) ficam com o arquivo de cada um; só `Match_Stats::load/save` (0x72aa80/0x72adf0) já estão em Rust.

**Carreira automática e zipdir:** a base das cadeias não registra os ramos `conteiner lido/gravado/criado` da 158ª: a carreira de férias não abre nenhum item. O contêiner só roda ao gravar (menu, `.qst`) e ao carregar.

## 2. Os fluxos

### Gravar (`save_game_data`)

1. Data local, `[0xdd7110] = 0xfffc1fb9`. Menos de 25 MB livres liga `[0xdd7134]` (caixa Disk Full); memória livre < 1 liga `[0xdd7138]`.
2. Em rede (bit 0x20000000 de `[0xae3138]+4`) grava em `temp_save_file` e renomeia no fim; senão apaga o save antigo (`remove`).
3. Tipo do contêiner: bit 0x8000 de `[0xae3138]+4` (o dword +4 do `game.cfg`) ligado = **3** (sem compressão), desligado = **4** (RLE). O `a4` do cabeçalho é o 2º argumento: 0x16 `.sav`, 0x17 `.qst`.
4. Passo 1: `save_database_for_game` → `save_database` grava as tabelas do banco (um item por tabela, `index.dat`) e empacota os `*.lng` (`zadd`).
5. Passo 2: `general.dat` (16 `zwrite`: versão, resumo de `build_save_game_summary`, id único, tamanho do banco, data e hora, última data e hora, ligas, nação padrão, dados de execução de pessoas e clubes...). Depois, cada subsistema, nesta ordem (entre um e outro: espaço em disco, memória e mensagem de rede 0x802f80):

| Ordem | Rotina | Vai para |
|---|---|---|
| 1 | `HUMAN_MANAGER::save` 0x5ff9e0 | `human_manager.dat` |
| 2 | `SCOUT_MANAGER::save` 0x7f8020 | `scout_manager.dat` |
| 3 | `News::save_to_zip` 0x787c30 | `news.dat` |
| 4 | método +0x1c de `[0xae2c74]` (Friendly, 0x5c9650) | `Friendly.tmp` |
| 5 | `UefaSeeding` 0x905510, `ConmebolSeeding` 0x4c6b70 | `uefa_seeding.tmp`, `conmebol_seeding.tmp` |
| 6 | `Staff_Records` 0x86ffd0, `Match_Stats` 0x72adf0, `PlayerStats` 0x7c55a0, `Club_History` 0x443f50, `Club_Records` 0x451ff0, `Tactics` 0x8995d0 | `staff records.dat`, `match_stats.dat`, `player stats.dat`, `club history.dat`, `club records.dat`, `tactics.dat` |
| 7 | `HostCountry` 0x5fb320 | `HostCountry.tmp` |
| 8 | `Discipline` 0x555dd0, `AWARD_MANAGER` 0x4141a0, `Fine` 0x5a53d0, `AWOL` 0x418980, `DISPUTE` 0x569ae0, `Notes` 0x794f00, `Injury` 0x62b2d0, `NationalTeams` 0x776a20 | `discipline.dat`, `awards.dat`, `fine.dat`, `awol.dat`, `dispute.dat`, `notes.dat`, `injury.dat`, `national_teams.dat` |
| 9 | `Stadium` 0x85bea0, `FIXTURE_MANAGER::save_fixtures` 0x5ac060, `key_nation_save_all_comps` 0x6692f0 | `Stadium.tmp`, `fixtures_<ano>.tmp`, `club_dates.tmp`, `check_fixture_legs.tmp`, os `.tmp` das competições |
| 10 | `CONTRACT_MANAGER` 0x4dc3a0, `FinanceTable` 0x59b3b0, `TRANSFER_MANAGER` 0x8bd4b0, `PLAYER_REGEN` 0x7ad7c0, `Media` 0x72b5f0, `FOG_OF_WAR` 0x5afad0, `MANAGER_MANAGER` 0x68e920, `OfficialsManager` 0x79bb80, `SimulatedStats` 0x84c680, `TRAINING_MANAGER` 0x8b1450, `SQUAD_MANAGER` 0x859cc0 | `contract.dat`, `finance.dat`, `transfer.dat`, `retire.dat`, `media.dat`, `fog.dat`, `man_conf.dat`, `off.dat`, `simulated_stats.dat`, `training.dat`, `squad_manager.dat` |

6. `zadd_matching_files(save, CM3_TEMP, "*.tmp", a4, tipo)`: todos os `.tmp` da pasta temporária (os do passo 5 e os que o jogo foi escrevendo: `history.tmp`, `transfers_<ano>.tmp`, `ban_history.tmp`, `injury_history.tmp`, `events*.tmp`...), na ordem do `FindFirstFile` (nome, no NTFS).
7. `HallOfFame::save` 0x5f00c0 (fora do save), `save_fifa_transfer_rules` (o último item), renomeação em rede, data do último save em 0xdd70a0.

Ordem real conferida num save de 248 itens (CM3SaveEditor, `docs/FORMATOS.md` §4): 20 tabelas do banco, `index.dat`, 10 `.lng`, `general.dat`, os 29 `.dat` dos subsistemas, 186 `.tmp`, `fifa_transfer_rules.zip`.

### Carregar (`load_game_data`)

1. Pasta `CM3_TEMP`, CD (`Insert CD`), espaço e memória.
2. `database_free_all_tables` 0x528080 e `load_database_from_stream` → `load_database`: cada tabela pelo `zopen`/`zread`/`zseek` e `zextract("*.lng")`.
3. `utils_clear_temp_folder`, `zget_matching_size(save, "*.tmp")` contra o disco livre ("unable to unpack the temporary files"), `zextract_matching_files(save, CM3_TEMP, "*.tmp")`.
4. `general.dat` com `zread`, na ordem da gravação, com uma mensagem de erro por campo.
5. Tabela das nações-chave (0x667150), e os construtores dos subsistemas, que leem o próprio `.dat` do save (recebem o `ZipDir`) ou o `.tmp` da pasta: `Tactics`, `HUMAN_MANAGER`, `SCOUT_MANAGER`, `News`, `Friendly`, `UefaSeeding`, `ConmebolSeeding`, `Staff_Records`, `Match_Stats`, `Club_Records`, `PlayerStats`, `Club_History`, `HostCountry`, `Discipline`, `AWARD_MANAGER`, `Fine`, `AWOL`, `DISPUTE`, `Notes`, `Injury`, `NationalTeams`, `VIRTUAL_STAFF`, `Stadium`, `FIXTURE_MANAGER`; `key_nation_create_all_comps` 0x669180 (competições, dos `.tmp`) e `build_comp_object_table` 0x8386f0; depois `FinanceTable`, `CONTRACT_MANAGER`, `TRANSFER_MANAGER`, `PLAYER_REGEN`, `MANAGER_MANAGER`, `Media`, `FOG_OF_WAR`, `OfficialsManager`, `SimulatedStats`, `Weather`, `TRAINING_MANAGER`, `PunditList`.
6. `load_fifa_transfer_rules`; sem `auto_setup.cfg`, a caixa "CD Not Required".

### O RLE (tipo 4)

| Byte gravado | Significado |
|---|---|
| `b ≤ 0x80` | o próprio byte (literal) |
| `b > 0x80` | `b − 0x80` cópias do byte seguinte (1 a 0x7f) |

- **Codificar (`zwrite`):** guarda o byte da repetição em +0x18 e a contagem em +0x14, através das chamadas. Byte diferente: repetição de 1 com byte ≤ 0x80 sai literal; senão sai o par (`0x80 + n`, byte). Ao chegar a 0x7f, sai o par e recomeça. `zclose` fecha a repetição pendente do mesmo jeito.
- **Decodificar (`zread`):** uma repetição pode atravessar chamadas (+0x10 já entregues de +0x14).
- O índice guarda a posição no arquivo e o tamanho **descomprimido**; a posição lógica (+8) conta bytes descomprimidos.
- Buffers de 0x30d40 bytes: cheio, grava e recomeça no byte 0.
- O cabeçalho e o índice ficam crus (sem RLE) no começo do arquivo.

## 3. O que o CM3SaveEditor oferece (só leitura, regra de dono)

| O quê | Onde | Serve para |
|---|---|---|
| Leitura do contêiner (cabeçalho, 1000 entradas de 268 bytes, nome) | `rust/cm3sav/src/lib.rs`: `Sav::new`, `n_arquivos`, `entradas` | conferir a saída do `zadd`/`zclose` nos testes (formato idêntico ao do jogo) |
| Ida e volta byte a byte (extrair os 248 itens e remontar só pelo manifesto: SHA-256 igual) | `testes/teste_container.py --viagem`, `engenharia-reversa/sav_lista.py` (valida o modelo), `sav_extrai.py`, `sav_info.py` | prova de que a tabela tem 1000 vagas, dados contíguos, sem cauda: oráculo do empacotar tipo 3 |
| Ordem real dos itens e tamanhos | `docs/FORMATOS.md` §2–§4 | conferir a ordem da §2 |
| RLE: só recusa o tipo 4 (`teste_recusa_comprimido.py`) | — | nada; o decodificador está no CMScout: `D:\Sistemas\CMScout\rust\olheiro\src\rle.rs` (`descomprimir`, provado em `tests/comprimido.rs` contra o save não comprimido do mesmo jogo). Não há codificador em nenhum irmão: a referência do `zwrite` é só o jogo |
| Estruturas dos registros do banco e dos `.dat` | `pessoa.rs`, `clube.rs`, `contrato.rs`, `nacao.rs`, `competicao.rs`, `arbitro.rs`, `preferencias.rs`, `scout.rs`, `aposentadoria.rs`; `docs/CAMPOS.md`, `docs/REGISTROS.md`; `extrair_finance/contract/injury/retiring` em `lib.rs` | bloco Database e os `.dat` dos subsistemas, não este |
| Não serve | `achar` (51 caracteres em maiúsculas), `extrair_como_editor` (blocos de 0xFFFA), `gravar_como_editor` (erro E2), arredondamento do VB | são do editor, não do jogo (`zopen` compara o nome inteiro com `strcmp`) |

O dword +4 que o editor chama de desconhecido é o `a4` do `zopen`: 0x16 `.sav`, 0x17 `.qst` (`zget_archive_id`, `check_saved_game_file`).

## 4. Levas propostas

Tipo novo de item (**save**), ao lado de telas e simulação. 21 rotinas em 7 itens e 4 levas.

| Leva | Item | Rotinas | Comparador previsto |
|---|---|---|---|
| S1 | C1 contêiner: consultas | 0x933a00 padrão, 0x9331c0 id, 0x933860 tamanho | padrão: `side_by_side` puro (+ autoteste com nomes, `*`, maiúsculas); id e tamanho: as duas no mesmo arquivo (só leem), compara a resposta |
| S1 | C2 empacotar/desempacotar | 0x933320 `zextract`, 0x933610 `zadd`, 0x90cd50 limpar `CM3_TEMP` | **arquivo** (novo): original e Rust sobre cópias (pastas A e B em `jogo_testes`), compara resposta, lista e bytes dos arquivos gerados |
| S1 | R1 RLE | 0x932c30 `zread`, 0x932e10 `zwrite`, 0x932b00 `zclose` | **arquivo**: dois `ZFILE` sobre cópias do mesmo contêiner; compara buffer, resposta, a estrutura sem o `FILE*` (+0) e, no `zclose`, o arquivo inteiro. Autoteste com tipos 3 e 4, repetições de 1 a 300, bytes > 0x80, viradas do buffer de 0x30d40, repetição entre chamadas; leitura de um save comprimido real (cópia de `TesteTelasComprimido.sav`) comparando cada item |
| S2 | S1 verificações | 0x838e10, 0x839290, 0x838eb0 | `side_by_side` sobre um `.sav`/`.qst` fixo (só leitura); autoteste, porque só a caixa de arquivos chama |
| S2 | S2 itens avulsos | 0x8395b0, 0x839760 regras FIFA; 0x591f80 resumo | regras: **arquivo**; resumo: `side_by_side` do bloco (com a máscara do tempo de jogo, se for relógio) |
| S2 | S3 ligações e limpeza | 0x524d30, 0x524d10, 0x82ff40 `free_game_data` | ligações: repasse (validadas pelo save e pela carga); `free_game_data`: orquestrador, carreira |
| S3 | S4 gravar | 0x82e430 `save_game_data`, 0x827110 `create_game_from_setup_file` | orquestrador sem comparador: `.qst` gravado pela original e pela Rust no mesmo estado, comparado byte a byte (tipos 3 e 4); `create_game_from_setup_file` também pela carreira |
| S4 | S5 carregar | 0x82a9c0 `load_game_data` | orquestrador: `-load <qst>` + carreira de férias, impressão Rust = original; mutações pela cadeia |

**Banco de provas do bloco:** `engenharia-reversa/prova_save.py` (`docs/COMO_CONTINUAR.md`, "Prova do save"): `quick_start.cfg` com a compressão ligada (bit 0x8000 do `game.cfg` desligado, cópia e restauração) grava um `.qst` tipo 4 nos dois modos e compara item a item. A carga não pode ser do `.qst` (sem técnico, o `-load` para no "Enter Name"): usa um `.sav` com técnico de férias, feito uma vez pelo Lucas. A carreira atual não passa por nenhuma rotina de zipdir.

## 5. Riscos

| Risco | Onde | Cuidado |
|---|---|---|
| Efeito único | `zclose` (fecha e libera), `zextract`/`zadd`/limpar temporários (criam e apagam arquivos), `save_game_data` (apaga o save antigo), `load_game_data` e `free_game_data` (constroem e destroem tudo) | comparar sobre cópias; orquestradores só pela carreira |
| Caixas de erro (0x5e8290) | `zget_archive_id`, `zextract`, `zadd`, `zget_matching_size`, Setup | o autoteste não pode cair nos caminhos de erro, ou trava esperando clique |
| Lixo de heap no arquivo | `zopen` criando grava 0x416ec bytes de cabeçalho + índice de uma alocação não zerada (as entradas além da contagem); `zclose` regrava | hoje sai zero (bloco grande da heap); o comparador confere o cabeçalho inteiro |
| Ordem do `FindFirstFile` | `zadd`, limpar temporários | a Rust usa as mesmas 0x4c0aa0/0x4c0b50 |
| `int` com sinal | `zget_matching_size` acima de 2 GB dá negativo e a conferência de espaço passa sempre | manter igual; correção é outra decisão (como o 2 GB) |
| Lixo de pilha | `save_game_data` (quadro de 0x175c), `load_game_data`, `valid_saved_game_version` (SEH) | a comparação rotina a rotina pelo resultado (sem zeragem desde 31/10/2026: o lixo de pilha não se compara) |
| Não determinismo | resumo (tempo de jogo), data e hora no `general.dat`, espaço em disco, CD | conferir na 1ª prova; máscara se for relógio |
| DLL do save | `save/` usa as três rotinas de `conteiner.rs` e a assinatura de 0x9326e0–0x933860 | as novas rotinas não entram em `save/`; o repositório público só muda nas releases |
| Alocação grande | cada `zopen` aloca ~650 KB, `zextract` mais ~530 KB | muda a heap e a impressão: comparar só no passo do save |

Fronteira com o bloco Database: `save_database` 0x52dad0, `load_database` 0x528540, `database_free_all_tables` 0x528080 e as `db_files_read_*`/`db_files_write_*` (Db_files.cpp, 0x54d5e0–0x550950), todas sobre `zread`/`zwrite`.

## Pista: ids fora da tabela no elenco gravado (23/10/2026, do estudo do validador do Save Editor)

Fonte: CM3SaveEditor\docs\VALIDADOR_ESTUDO.md (commit bd7959e), repassado pela sessão orquestradora; marcado como inferência lá. O próprio jogo grava no elenco do club.dat ids ≥ N (fora da tabela de pessoas): 51 vagas no TesteTelas.sav (clube 1109, ids 159578..159597; clube 3397, 158727..158734) e 22 no Valencia.sav. Entre o TesteTelas e o TesteTelasComprimido o club.dat muda só nessas vagas (viram −1) e o staff.dat fica igual: um recarregamento entre os dois, com o `resolve_database_indexes` esvaziando as vagas. Hipótese: jovens criados nas linhas de reserva (as 23.000 de tipo 6 ou as 1.325 não contadas) que o `save_database` (0x52dad0) não leva ao staff.dat, mas cujo id fica no elenco. É um candidato à causa da corrupção de ids que o Save Game Editor conserta (PROJETO.md, item 8). Conferir quando o save_database e a carga estiverem em Rust: a cópia mostra exatamente que pessoas entram no staff.dat e quais ids ficam nos elencos.

## 6. O `.tmp` de uma competição: copas e ligas (30/10/2026)

Cada competição grava o seu estado num `.tmp` da pasta `CM3_TEMP`, e esses arquivos entram no save como itens. A ordem abaixo é a de `Cup::save_cup_to_disk` (0x5210F0), lida na desmontagem. A carga, `Cup::load_from_disk` (0x51FC00), lê na mesma ordem. Deslocamentos com `+` são do objeto da copa (0xB2 bytes) e "u16"/"u32" são inteiros com sinal, little-endian.

**Prova** [observado]: `engenharia-reversa/tmp_competicao.py <save>` segue esta ordem e confere que cada arquivo acaba exatamente onde a leitura acaba.
- Fecham **os 164 `.tmp` de competição** do `Testes Claude 2.sav`, do `Roteiro` e do `TesteTelas` (58 no `FeriasTesteSave`, um save pequeno). Ficam de fora só as 20 tabelas globais e os `fixtures_<ano>.tmp`.
- Entre as copas (59 por save) estão as supertaças (1781 bytes), as copas nacionais de 1 a 9 rodadas (até a Taça de França, com 222 inscritos) e as copas com estágios. Entre estas, a Liga dos Campeões tem 8 estágios de liga, a Taça da Suécia 8 estágios de copa e a Taça dos Campeões Asiáticos tem os dois tipos.
- Os ids dos inscritos são clubes do `club.dat`: a Supertaça de Inglaterra dá Arsenal × Liverpool, a Intercontinental Bayern × Boca, a Supertaça de Portugal Sporting × Leixões.
- Mutações no leitor derrubam a contagem:
  - na copa: tirar o +0x562 das estatísticas, confronto de 0x34 em vez de 0x35, tirar o +0xab: de 164 para 140, 82 e 105;
  - nos estágios e na tabela de liga: rodada de liga de 0x40, confronto direto de n registros, tirar o +0xDB, tirar o +0x20 do estágio de copa: para 57, 130, 57 e 137.
- As outras 105 são ligas: as divisões nacionais, as "taças" que são Liga (abaixo), os torneios de seleções e as eliminatórias.
- Mutações na parte da liga (tirar o +0xE6, +0xD1 com 4 bytes, gravar a tabela mesmo sem times, tirar o +0x140 da EuroChamp) derrubam de 164 para 59, 146, 152 e 163.

| Ordem | Campo | Tamanho |
|---|---|---|
| 1 | nome do arquivo (+0x53) | 0x50 |
| 2 | há bloco de estatísticas (+0x08 ≠ 0) | u32 |
| 3 | o bloco, se houver: `Comp_Stats::save` (0x4AC4E0), ver abaixo | variável |
| 4 | dados próprios da classe derivada: slot 10 da vtable (+0x24); na base é vazio (0x48CEA0 = `ret 4`); tabela abaixo | variável |
| 5 | fundo de prêmios +0x28 | u32 |
| 6 | +0x52, +0x51, +0x4B | 3 × u8 |
| 7 | +0x4C, +0x24 (o estádio da competição, usado na regra de mando, §2.1 da referência) | 2 × u32 |
| 8 | banco +0x49, substituições +0x4A | 2 × u8 |
| 9 | +0x45 (o sorteio só roda com ele ≠ 0, 0x51C431) | u32 |
| 10 | +0xB1 | u8 |
| 11 | rodadas +0x3C, inscritos +0x3E, ano +0x40 | 3 × u16 |
| 12 | +0xAB, +0xAC, tipo +0x42 | 3 × u8 |
| 13 | código do estágio principal +0x3A | u16 |
| 14 | liga de cima +0x1C, de baixo +0x20 | 2 × u32 |
| 15 | **o ponteiro** da tabela de média de pontos +0x18 (o valor de memória, gravado como está) | u32 |
| 16 | linhas da média +0x34 e, se o ponteiro não é nulo, 0x13 bytes por linha | u16 + variável |
| 17 | id da competição (registro +0, o mesmo do nome do arquivo) | u32 |
| 18 | rodadas: 0x68 bytes cada (leiaute na referência, §2.4) | 0x68 × +0x3C |
| 19 | inscritos (+0xA7): 6 bytes cada; o ponteiro do clube vira o **id** na gravação e volta a ser ponteiro depois | 6 × +0x3E |
| 20 | confrontos de cada rodada (+0xAD): 0x35 bytes por jogo, quantos diz o +0x1A da rodada | variável |
| 21 | estágios +0x2C, estágio atual +0x30, +0x44 | u32 + u32 + u8 |
| 22 | para cada estágio de 0 até o atual: tipo (+0x43 do estágio); se 1, estágio de copa: +0x3E, +0x3C, o +0x1A de cada rodada (u16) e `Cup_Stage::save_to_file` (0x523EB0); se 2, estágio de liga: +0x3E, +0xA9 e `League_Stage::save_to_file` (0x68CA40) | variável |
| 23 | livro de inscritos: capacidade +0x38, usados +0x36 (u16 cada) e, se existe, 6 bytes por vaga da capacidade, com os clubes em id | variável |

**Bloco de estatísticas** (`Comp_Stats::save`, objeto de 0x5CE bytes), na ordem: +0x10 (u32); +0x14 (u32, n) e n × 0x76 de +0x0C; +0x1D (u32); +0x21 (u32, n) e n × 0x2D de +0x19; 0x64 de +0x56A; 0x269 de +0x26 e 0x269 de +0x28F (os dois conjuntos de recordes); +0x4F8, +0x4FC (u32); +0x500 (u16); 0x5C de +0x506; +0x562 (u32); +0x04 (u32, n); +0x08 (u32); n × 0x1C de +0x00. Sem tabelas, são 0x5B8 bytes.

**O que isso diz** [inferência, a conferir]:
- O `.tmp` não é cópia do objeto: é uma lista de campos escolhidos, e os ponteiros para clubes viram ids. A exceção é o +0x18, gravado como endereço de memória; é ele o "ponteiro" que a outra sessão achou em alguns `.tmp`.
- As tabelas só são gravadas se o ponteiro existir, e o arquivo não guarda essa marca: o leitor supõe tabela vazia quando a contagem é 0, o que fechou em todos os casos acima.
- Para o editor: numa copa simples, inscritos e confrontos estão em posições calculáveis, e trocar um clube é trocar um id. Mudar a quantidade de rodadas ou de inscritos muda os tamanhos e exige regravar o arquivo inteiro.
- Faltam: o sentido de vários campos marcados só pelo deslocamento. O confronto e a rodada de liga estão em §6.1 e §6.2.

**Estágios** [observado em 0x523EB0 e 0x68CA40; provado pelo leitor].
- O passo 22 grava, para cada estágio, o tipo e um pequeno cabeçalho, e chama a gravação do estágio.
- **Estágio de copa** (`Cup_Stage::save_to_file`):
  - +0x28 (u32); +0x51, +0x49, +0x4A, +0xB1 (u8); +0x3C, +0x3E, +0x40 (u16); +0xAB, +0xAC, +0x44, +0x42 (u8); +0x3A (u16); +0x1C, +0x20 e o id da competição (u32);
  - depois as rodadas (0x68), os inscritos (6, clube em id) e os confrontos (0x35 por jogo), como na copa.
- **Estágio de liga** (`League_Stage::save_to_file`):
  - +0xE1 (u8); +0x28, +0xDD (u32); +0xA7 jogos por time (u16); +0x51, +0x49, +0x4A (u8); +0x3C turnos, +0x3E times, +0x40 ano (u16); +0x43, +0x42 (u8); +0x3A (u16); o id da competição (u32); +0xA9 rodadas (u16);
  - os pontos por vitória e por empate +0xC2, +0xC3 e o +0xC4 (u8); os quatro desempates +0xC5 e as quatro vagas +0xBE (4 bytes cada); os bits +0xD9, o +0xDB e o +0xAB (u16); +0x1C, +0x20 (u32); +0x44 (u8);
  - as rodadas de liga (0x41 × +0xA9);
  - a média de pontos, como na copa;
  - a tabela (0x3B por time, clube em id);
  - um u32 que diz se há o confronto direto (+5 de cada linha) e, se houver, n − 1 registros de 0x0E por time, com os adversários em id;
  - um u32 que diz se há o histórico de posições por rodada (+9 de cada linha) e, se houver, +0xA7 bytes por time. Se +0xA7 for −1, o tamanho é (n − 1) × +0x3C.
- **A mesma gravação serve às ligas**: os campos da tabela, das rodadas e dos pontos são os do §2.1 da referência das competições. É a base da próxima fase, o `.tmp` das ligas (`League::save_to_temp_file`, 0x6891C0).

**Dados próprios da classe** (slot 10 da vtable, gravado logo depois das estatísticas) [observado; a classe de cada arquivo é a variante que fecha]:

| Classe | Rotina | O que grava |
|---|---|---|
| `Cup` e a maioria das derivadas | 0x48CEA0 | nada |
| `UefaCup`, `EngCcCup`, `ScoLgeCup` | 0x903340 | +0xB2 (u8) |
| `IntertotoCup` | 0x633F50 | +0xB2 (u32) |
| `EngFaCup` | 0x5708A0 | +0xB3, +0xB4, +0xB2 (u8, nessa ordem) |
| `MiniCup` (torneio de pré-temporada de 4 clubes) | 0x7664C0 | data de início (8 bytes de +0xB2) e +0xBA (u16) |
| `WcAfricanCup` | 0x911110 | +0xBA (u8), quantos +0xB6 (u32) e essa quantidade de clubes (u32, em id) |
| `WcConcacafCup` | 0x917CD0 | +0xBA, +0xBB, +0xBC (u8), quantos +0xB6 (u32) e os clubes (u32, em id) |

Várias ligas derivadas também têm slot 10 próprio (`RusPrm`, `GreCup`, `EuroChamp`, `WorldCup`, `SpaFirst`, `HolFirst`...), para a fase das ligas.

**Nem toda "taça" é Copa**: Taça de Itália (`ItaCCup`), Taça Holandesa (`HolCup`), Taça da Grécia (`GreCup`), as taças da liga da Irlanda, Irlanda do Norte, Gales e Coreia, a Libertadores, a Mercosur, a Merconorte e os torneios de seleções são objetos de Liga, gravados por `League::save_to_temp_file`. Por isso não fecham pela ordem da copa, e sim pela da liga.

**Ligas** (`League::save_to_temp_file`, 0x6891C0) [observado; provado pelo leitor].
- **Ordem**: nome (0x50), marca e bloco de estatísticas, dados da classe (slot 10), como na copa. Depois o cabeçalho:
  - +0xE2 capacidade mínima, +0xE4 lugares mínimos (u16); +0xE1 (u8); +0x28 prêmio, +0xDD (u32); +0xD1 (8 bytes); +0xA7 jogos por time (u16);
  - +0x52, +0x51, +0x4B (u8); +0x4C, +0x24 (u32); +0x49 banco, +0x4A substituições (u8); +0xB6, +0xB8 (u16); +0x45 (u32); +0xB5 (u8);
  - +0x3C turnos, +0x3E times, +0x40 ano (u16); +0x43, +0x42 (u8); +0x3A (u16); o id da competição (u32); +0xA9 rodadas (u16);
  - +0xC2, +0xC3, +0xC4 (u8); +0xC5 desempates, +0xBE vagas (4 bytes cada); +0xD9, +0xDB, +0xAB (u16); +0x1C, +0x20, +0xE6 (u32).
- Em seguida, a mesma parte de tabela do estágio de liga: rodadas (0x41), média, tabela, confronto direto e histórico de posições. Depois os mesmos estágios e o mesmo livro de inscritos da copa.
- **Sem times** (+0x3E ≤ 0, torneio ainda não montado), a gravação pula a tabela e as duas marcas (`jle` em 0x68964F e 0x68CCE9). É o caso dos torneios de seleções de 1852 bytes.

**Dados próprios das ligas derivadas** (slot 10):

| Classe | Rotina | O que grava |
|---|---|---|
| `League`, `SpaFirst` (a dela chama outro objeto e não grava nada) | 0x48CEA0, 0x850950 | nada |
| `RusPrm`, `CroA1`, `CroA2a/b`, `ItaSerA/B`, `WcSouthAmericanLeague` | 0x7EC1F0 | +0xEE (u8) |
| `HolFirst` | 0x5F75B0 | +0xEE..+0xF1 (4 × u8) |
| `MiniLeague` | 0x766D90 | 8 bytes de +0xEE |
| `BelSecond` | 0x420E90 | +0xF6..+0xF8 (u8) e 8 bytes |
| `FinFirst` | 0x594FD0 | 16 bytes de +0xEE |
| `BelThird` | 0x424280 | +0xFE, +0x100, +0x102 (u16) e 16 bytes |
| `SweSecond` | 0x893700 | 48 bytes de +0xEE |
| `IrePrm` | 0x63ACB0 | 50 bytes de +0xEE |
| `GreCup`, `HolCup` (0x5F5070), `IreLgeCup`, `ItaCCup`, `KorLeagueCup`, `NirLgeCup`, `WelLgeCup`, `WelPrmCup` | 0x5E9FB0 | a lista auxiliar: quantos (+0xF2, u32) e os clubes (+0xEE, u32 em id) |
| `EuroChamp` | 0x57C5D0 | 80 bytes de +0xEE, +0x13E, +0x140 (u16) |
| `WorldCup` | 0x92F150 | 160 bytes de +0xEE, +0x18E, +0x190 (u16) |
| `WcAsiaLeague`, `WcOceaniaLeague` | 0x914410 | +0xEE (u8), quantos (+0xF3, u32) e os clubes (u32 em id) |
| `EuroChampQual` | 0x580410 | quantos (u32, regravado no fim por `fsetpos`) e esses registros de 0x4F; +0xF6 (u8); +0xFB (u32) |
| `WcEuropeLeague` | 0x91AE80 | +0xF6 (u8); quantos e registros de 0x4F, como acima; +0xFB (u32); a lista auxiliar (+0xF2 quantos, +0xEE clubes) |

**A classe não está no arquivo.** O jogo a conhece porque monta cada competição pelo id; o leitor a deduz pela variante que fecha. Dois arquivos fecham por duas classes:
- a 1ª Divisão Holandesa, por `HolFirst` e por `GreCup` (os 4 bytes servem de lista vazia);
- a Taça da Liga da Irlanda do Norte, por `GreCup` e por `EuroChamp`.

A ordem das variantes resolve os dois a favor da classe real. Uma mutação que encurta um campo às vezes é absorvida por outra variante: a de +0xD1 com 4 bytes ainda deixa fechar 146 de 164. Por isso a prova mede a queda da contagem, e não só o zero.

### 6.1 O confronto de copa (0x35 bytes)

[observado em `Cup::map_fixture_tree` 0x518790 (o reset de cada confronto), `Cup::set_home_teams_for_round` 0x51E870 (a troca de mando, que troca os campos aos pares) e `Cup::decide_tie_winner` 0x51F2F0; os sentidos conferidos em confrontos reais do save: Supertaça Europeia Liverpool × Bayern 0×0, 0×0 na prorrogação e 5×6 nos pênaltis; Taça UEFA e Liga dos Campeões em ida e volta]. "A" é o mandante do 1º jogo e "B" o visitante.

| Desl. | Tamanho | Campo |
|---|---|---|
| +0x00 / +0x02 | u16 / u16 | inscrito do lado A / do lado B (índice no livro de inscritos da rodada, −1 = ainda não sabido) |
| +0x04 / +0x05 | u8 / u8 | a marca de resultado do lado A / do lado B no último jogo do confronto: `process_fixture` copia para cá o +0x3D/+0x3E da partida, posto em ordem A/B (0x51A4EE..0x51A524) [observado]. A partida recebe essas marcas de `Cup::decide_fixture_winner` (0x51C020) e `decide_tie_winner` (0x51F2F0), conforme as regras do +0x38 da partida: 0x10, empate vale 1 e a vitória 2; 0x2, o vencedor na prorrogação; 0x2000, menos 3; 0x800/0x1000, W.O. = 8 [observado; o sentido de cada valor, a conferir]. O reset não zera o campo: antes do primeiro jogo, ele guarda o que estava na memória. O 6 visto nas copas europeias é uma dessas marcas, não a classe de entrada |
| +0x06 | u16 | confronto da rodada seguinte que recebe o vencedor (−1 = não há: final, ou a vaga vai para um estágio) |
| +0x08 | u16 | lado do vencedor nesse confronto (0 = A, 1 = B) |
| +0x0A / +0x0C | u16 / u16 | confronto da rodada anterior de onde vem o lado A / o lado B (−1 = entra direto) |
| +0x0E / +0x10 | u16 / u16 | rodada de onde vem o lado A / o lado B |
| +0x12 | u16 | rodada seguinte (−1 = não há) |
| +0x14..+0x1D | 10 × u8 | **1º jogo**, em pares (A, B): tempo normal, intervalo, prorrogação, pênaltis, agregado; 0xFF = não houve |
| +0x1E..+0x27 | 10 × u8 | **2º jogo** (volta ou replay), em pares do ponto de vista do mandante dele (B, A): os mesmos cinco pares; o agregado só existe aqui |
| +0x28..+0x31 | 10 × u8 | **3º jogo** (o desempate de +0x11 da rodada), mesmo formato |
| +0x32 | u8 | replays já disputados: `process_fixture` soma +0x32 e +0x33 para escolher o bloco que recebe o resultado (0 = 1º jogo, 1 = 2º, 2 = 3º; 0x51A3CE) |
| +0x33 | u8 | qual jogo vem a seguir (0 = o 1º; 1 = o 2º, gravado em 0x51A57F depois do 1º) |
| +0x34 | u8 | estado: 0 = jogos ainda não criados (o sorteio só roda se o 1º confronto da rodada está em 0); 3 = decidido |

Exemplo (Taça UEFA, 1ª rodada): o 1º jogo vale `02 00 01 00 ff…` (2×0, intervalo 1×0) e o 2º `00 01 00 01 ff ff ff ff 00 03` (B 0×1 A, intervalo 0×1, agregado B 0×3 A).

### 6.2 A rodada de liga (0x41 bytes)

[observado em `league_round_set_date` 0x68A160 e `league_round_set_match_slot` 0x68A1C0; conferido nas 46 rodadas da 1ª Divisão Inglesa do save: sábados de agosto a maio, uma segunda-feira de feriado à noite, faixas de TV no domingo e na segunda]

| Desl. | Tamanho | Campo |
|---|---|---|
| +0x00 | u16 | dia do ano (0 = 1º de janeiro), já levado ao dia da semana pedido |
| +0x02 | u16 | ano relativo ao da temporada (+0x40 do objeto): 0 ou 1 |
| +0x04 | u8 | turno: 0 manhã, 1 tarde, 2 noite |
| +0x05 + 7·i | 8 × 7 bytes | faixas de TV (i = 0..7): valor (u32), dia da semana (u8, 0 = segunda; 0xFF fecha a lista), turno (u8), opção (u8, 0..4) |
| +0x3D | u32 | local (a tabela de `docs/CAMPOS.md`: 0 casa do mandante, 4 estádio nacional, 8 neutro...) |

## 7. Os `.tmp` globais (30/10/2026)

Os `.tmp` que não são de uma competição: 22 no save de teste (25 no `TesteTelas`, que tem mais um ano de fixtures e mais dois arquivos). Achados pelas referências do exe a cada nome; o leiaute de cada um vem da rotina que o grava.

**Prova** [observado]: `engenharia-reversa/tmp_globais.py <save>` lê cada arquivo nessa ordem e confere que a leitura acaba no último byte.
- Fecham todos: 22 no `Testes Claude 2`, no `Roteiro` e no `FeriasTesteSave`, e 25 no `TesteTelas`. Junto com os 164 de competição (§6), **todos os `.tmp` do save têm leiaute conhecido**.
- Mutações (registro do `staff history` com 0x34, tabela final da UEFA com 49 registros, registro fixo dos amistosos com 0x68, tirar o u32 final dos estádios, registro de partida com 0x4E, 9999 vagas no `match_stats_matches`): cada uma derruba exatamente o arquivo afetado (dois anos de fixtures, no caso do registro de partida).

**Históricos em lista ligada** (`FILE_LLIST`, 0x58E280):
- O arquivo é uma sequência de nós; cada nó é o registro seguido do deslocamento do próximo nó (i32, −1 no último).
- `FILE_LLIST::add_node` (0x58E340) anexa no fim e emenda o nó anterior.
- Vários donos (cada clube, cada pessoa) têm a sua lista no mesmo arquivo. O primeiro e o último deslocamento de cada lista ficam no dono, fora do arquivo.
- O tamanho do registro é o 2º argumento do construtor:

| Arquivo | Registro | Dono |
|---|---|---|
| `past_year_awards.tmp` | 0x4A | `AWARD_MANAGER` 0x413180 |
| `past_team_awards.tmp` | 0x205 | `AWARD_MANAGER` 0x413180 |
| `club league history.tmp` | 0x15 | `Club_History` 0x442AB0 |
| `club cup history.tmp` | 0x0B | `Club_History` 0x442AB0 |
| `club records history.tmp` | 0x38D | `Club_Records` 0x444520 |
| `comp records history.tmp` | 0x26B | `Comp_Stats` 0x49EE70 |
| `ban_history.tmp` | 0x14 | `Discipline` 0x5554A0 |
| `injury_history.tmp` | 0x2C | `Injury` 0x62A680 |
| `player stats history.tmp` | 0x2B | `PlayerStats` 0x7BFD50 (na carga de saves antigos há uma conversão de registros de 0x1B, `new_history.tmp`) |
| `staff history.tmp` | 0x35 | `Staff_Records` 0x868390 |
| `club history.tmp` | 0x31 | `Staff_Records` 0x868390 |

**Tabelas gravadas de uma vez**:

| Arquivo | Rotina | Leiaute |
|---|---|---|
| `fixtures_<ano>.tmp` | `FIXTURE_MANAGER::save_fixtures` 0x5AC060 | quantos (u32, regravado no fim) e um registro de partida de 0x4F por jogo do ano. É o `MATCH_DATA` da NickDLL (referência das competições, §2.8): ids e ponteiros dos clubes, datas, estágio, número do jogo, placares e substituições |
| `club_dates.tmp` | `fix_man_save_club_dates` 0x5AF040 | um u16 por clube, de [0xAE2A5C]; quantos = [0xAE235C] |
| `check_fixture_legs.tmp` | `fix_man_save_fixture_leg_checks` 0x5AF4A0 | quantos (u16) e 0x0F bytes por item |
| `HostCountry.tmp` | `HostCountry::save_temp_file` 0x5FB320 | quantos (u16) e 0x22 bytes por anfitrião |
| `conmebol_seeding.tmp` | `ConmebolSeeding::save_to_temp_file` 0x4C6B70 | quantos (+0x6E, u8), 0x0A por país, +0x6F (u16), 4 bytes |
| `uefa_seeding.tmp` | `UefaSeeding::save_to_temp_file` 0x905510 | quantos (+0x438, u8) e 0x12 por país (`UEFA_SEEDINGS`, §2.9 da referência), +0x439 (u16), quantos (+0x43F, u8) e essa quantidade de u32 de [+0x43B], e 50 registros fixos de 0x0C de +0x440 |
| `Stadium.tmp` | `Stadium::save_to_temp_file` 0x85BEA0 | +0x08 (u32); quantos (u32) e 0x0C bytes cada de [+0x00]; +0x14 (u32); quantos (u32); +0x18 (u8); 0x10 bytes cada de [+0x0C], clubes em id; o u32 global [0xA835A4] |
| `Friendly.tmp` | `Friendly::save_to_temp_file` 0x5C9650 | +0xA7 (8 bytes), +0xAF (u16), +0x34DC (u32), quantos (u32), +0x34E4 (u32) e 0x14 bytes cada de [+0x34D8]; 127 registros fixos de 0x69 de +0xB1 (clubes em id); quatro listas com a contagem (u32) regravada no fim: [+0x34C8] de 0x19, [+0x34D0] de 1 byte (+0x64 do item), uma de 8 + 4 e [+0x34CC] de 0x107; +0x34F4 (u16); e uma lista por nação ([0xAE2350] nações), cada uma com quantos (u16) e u32 |
| `computer events1/2.tmp`, `human events1/2.tmp` | `Match_Events::save_event_log` 0x6D98B0 | arquivo rotativo: cabeçalho de 3 u32 (o 3º, em +8, regravado a cada partida) e os eventos de 0x0E bytes de cada partida, anexados no fim. Onde começa cada partida (deslocamento, quantos eventos, qual dos dois arquivos) fica na memória, não no arquivo |
| `match_stats_matches.tmp` | `Match_Stats` 0x729000 | 10000 vagas fixas de 0xD7A bytes (34.500.000 bytes), lidas e gravadas por índice (0x729600 / 0x729820); o índice fica no `match_stats.dat` |

O `transfers_<ano>.tmp`: `TRANSFER_MANAGER::clear_old_past_transfers` (0x8C3EB0) abre o arquivo do ano em "ab" e anexa as transferências antigas que saem da memória, 0x25 bytes cada; `get_past_transfers` (0x8CC030) as lê de volta. Registro: +0x00..+0x17 seis u32 (pessoa e clubes, a nomear), +0x18 valor (u32), +0x1C tipo (u8), +0x1D data (o `Date` de 8 bytes: dia do ano u16, ano u16, marca de bissexto). Provado nos 32 arquivos do save `All Leagues` (§7.1): todos na grade, e a data de cada registro cai no ano do nome do arquivo (2032 com a marca de bissexto).

O registro de transferência (0x25 bytes) [observado em `transfer_screens_build_transfers_screen` 0x8F5080, que monta a tela de transferências, e na rotina que o grava, 0x8C2789; contado nos 27.836 registros de 2010 do save `All Leagues`]:

| Desl. | Tamanho | Campo |
|---|---|---|
| +0x00 | u32 | a pessoa |
| +0x04 / +0x08 / +0x0C | 3 × u32 | ids do primeiro nome, do sobrenome e do nome comum (`database_format_name_from_ids`); 0 = sem nome comum |
| +0x10 / +0x14 | 2 × u32 | clube de origem / de destino (−1 = sem clube) |
| +0x18 | u32 | valor |
| +0x1C | u8 | tipo (a tela mostra o valor em dinheiro para um tipo e um rótulo para os outros) |
| +0x1D | 8 bytes | data (`Date`) |

Os tipos nos dados: **0** é o único com valor (5.222 de 11.086 com valor > 0; 5.864 com destino −1, saída sem clube); **2**, valor 0, é o que a negociação grava para o jogador de troca (0x8C27B4); **3** tem a origem sempre −1 (contratação de quem estava sem clube); **4**, valor 0 com os dois clubes [empréstimo, inferência]; **5** vem de `MANAGER_MANAGER::daily_update` (0x69043F), os técnicos (destino −1 na demissão).

**Sobras de pilha no registro de partida** (01/11/2026) [observado no código]: quem cria o jogo monta o registro num local de 0x4F e não grava tudo, e a sobra vai para o `fixtures_<ano>.tmp`. Duas gravações da mesma carreira podem diferir nesses bits sem efeito no jogo. A prova do save (`prova_save.py`) os ignora:
- **Amistoso** (0x5C5F40): +0x24..+0x27 e os bits 0xF8 do +0x4E (`sobra_do_amistoso`).
- **Jogo de copa** (0x51A150, 0x51CB90): os bits 0xF0 do +0x4E (`sobra_da_copa`). Ninguém lê os bits 14-15 da palavra +0x4D; os bits 12-13 só valem durante a partida, gravados em 0x6B8089 e lidos em 0x6B6062.

**A categoria do jogo** (+0x3A do registro de partida), contada nos fixtures de 2010, 2011 e 2014 do save `All Leagues`:

| Valor | Partidas | Onde aparece |
|---|---|---|
| 1 | 23.973 | amistosos de clubes |
| 2 | 80.808 | jogos de liga |
| 4 | 9.285 | rodadas de copa nacional |
| 5 | 768 | play-offs e decisões de liga (3ª divisão brasileira, MLS, 2ª sueca, 3ª belga, Série C1) |
| 6 | 1.017 | fases finais de copa nacional e de copa da liga |
| 7 | 1.626 | continentais secundárias (Copa UEFA, Intertoto, Libertadores, Mercosul, Merconorte) |
| 8 | 1.404 | Liga dos Campeões e fases decisivas (Copa UEFA, Libertadores, finais regionais) |
| 9 | 1.520 | amistosos ligados às competições de seleções (ids 433, 434) |
| 10 | 563 | competições de seleções (eliminatórias, Copa do Mundo, continentais) |
| 23 | 67 | Copa dos Campeões brasileira e Mundial de Clubes |

No registro de partida (0x4F), +0x36, +0x38 e +0x3A recebem as regras da rodada: na liga +0xDB, +0xAB e +0xC4; na copa +0x0B, +0x0D e +0x17. O +0x3A é a categoria do jogo (referência das competições, §2.1).

### 7.1 O save da CLZ (NickPatcher e NickDLL)

[observado em `clz_teste\Maior2GBPatcher.sav`, só leitura, lendo o índice e os trechos dos `.tmp` sem carregar os 2,3 GB]: carreira de 2025–2026 com 57 competições. Os leitores fecham as 57 e os 18 globais (fica de fora só o `0000_enchimento.tmp` do teste de 2 GB). Duas diferenças do exe original:
- o `match_stats_matches.tmp` tem 20000 vagas de 0xD7A (o original, 10000); o leitor tira a quantidade do tamanho;
- a Intercontinental da NickDLL declara capacidade no livro de inscritos (+0x38) sem alocá-lo, e a gravação do original só grava o livro se o ponteiro existe (0x5216A1). Como o arquivo não guarda essa marca, o leitor aceita livro ausente quando o arquivo acaba ali.

O `TesteMais2GB.sav` é a carreira de 2001–2002 dos outros saves de teste mais o enchimento: fecha igual (164 + 22).

**O save `All Leagues - 3.9.68 - Compress.sav`** (externo, recebido em 25/10/2026, na raiz do projeto e fora do git; 1,43 GB comprimido, exe 3.9.68 original, todas as ligas): carreira de 2001 a 2064, com 64 anos de fixtures e 32 de transferências arquivadas. Os leitores fecham as **383 competições e os 119 globais**, sem ajuste nenhum, inclusive classes que os outros saves não tinham (MiniCup e MiniLeague, os torneios de pré-temporada, 22 de cada; SweSecond).

## 8. O `transfer.dat` (13/12/2026)

Decodificado pela carga portada (`TRANSFER_MANAGER::load_from_disk` 0x8bc020, `TRANSFER_OFFER::load` 0x8e5790, `Shortlist_Manager::load` 0x83a9d0; `rust/src/motor/transfer_manager.rs`, `transfer_offer.rs`, `shortlist_manager.rs`). Leitor: `engenharia-reversa/transfer_dat.py`. **Prova:** fecha exatamente no último byte nos saves Valencia, TesteTelas (normal e comprimido), Testes Claude 2, Besiktas e Pau (versão de dados ≥ 0x3e017, a do 3.9.68). `C` = `g_club_count` = clubes **e seleções** (`club.dat` + `nat_club.dat`); `N` = pessoas.

| Ordem | Seção | Formato |
|---|---|---|
| 1 | ofertas | i32 capacidade do vetor, i32 contagem; por oferta: o `TRANSFER_OFFER` (0x41 bytes), u16 + 4 × n (vagas das ofertas rivais), u16 + 7 × n (jogadores na troca) |
| 2 | negociações | o mesmo formato; cada uma vai para a vaga de negociação da oferta principal (`offers[vaga].+0x28`) |
| 3 | agenda | 150 listas (50 dias × 3 fatias): u16 + 4 × n |
| 4 | dia | 1 byte cursor, 8 bytes data, 1 byte fatia |
| 5 | listas de observação | i32 pares + 8 × n; 16 × i32 contagens por posição; i32 capacidade; 2 grupos × 16 listas de 12 × contagem; `C` entradas de 9 bytes (+0 ponteiro gravado, ≠ 0 = tem lista; +5 reputação); para cada entrada com lista, 40 vagas de 0x25 |
| 6 | serial | i32 próximo serial |
| 7 | transferências passadas | i32 + 0x25 × n |
| 8 | transferências futuras | i32 + 12 × n |
| 9 | por pessoa | 8 × `N` |
| 10 | parcelas mensais | u16 + 13 × n |
| 11 | percentual da próxima venda, bônus por jogos, bônus por seleção | cada um i32 + 13 × n |
| 12 | empréstimos da temporada por clube | 16 × `C` |
| 13 | transferências livres | u16 + 9 × n (5 bytes abaixo da versão 0x3e003) |
| 14 | permissões de trabalho | i32 + 14 × n |
| 15 | empréstimos negociados | u16 + 0x50 × n |

**A oferta (0x41 bytes):** +4 lista de trocas (ponteiro, refeito na carga), +8 clube comprador, +0xc pessoa alvo, +0x12 data de processamento, +0x1b valor, +0x1f tipo (1 = empréstimo), **+0x20 vaga no vetor**, +0x24 serial, **+0x28 vaga na negociação** (−1 = nenhuma), +0x2c situação, +0x35..+0x3f cláusulas (jogos, seleção, percentual), +0x40 parcelas. Nomes em `rust/src/motor/fields.rs`, módulo `offer`.

**O que a carga não confere** (regras do corretor de saves, N19 do validador do Megazord): a vaga +0x20 é usada como índice do vetor alocado com a capacidade, sem limite (vaga fora = escrita fora da memória); a negociação vai para `offers[vaga].+0x28` sem limite; a vaga de rival abaixo da própria é lida do vetor sem limite; pessoa e clube são usados como índice das tabelas. Nos saves sãos, nada disso acontece (e o +0x28 da própria negociação pode vir fora do vetor: a carga não o usa).
