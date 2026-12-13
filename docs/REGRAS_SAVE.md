# Regras do save: o catálogo para o corretor genérico

O ponto de partida de um corretor de saves que funcione para qualquer save, sem análise caso a caso: a lista do que o próprio jogo confere quando lê um save. Gerado por `engenharia-reversa/regras_save.py` a partir do `cm0102.exe` 3.9.68 (MD5 `ed0cb3bc…`); o resultado fica em [`regras_save.csv`](regras_save.csv).

```
python engenharia-reversa/regras_save.py <cm0102.exe> [saida.csv] [raiz_hex ...]
```

## Como o jogo recusa um dado

Quando uma conferência falha, o jogo monta a mensagem (`sprintf` em 0xde1f64), passa o caminho do `.cpp` (0x944cff) e a linha (0x90d130), e abre a caixa de erro **0x5e8290**. Exemplo, `injury.cpp` linha 2206 (0x62d250):

```
salta se 0x62d2ef jl  (test bl, bl)     ; tipo < 0
salta se 0x62d2f8 jge (cmp bl, 0x52)    ; tipo >= 82
→ "Bad injury type is %d"
```

Cada caixa dessas é uma **regra**: algo que o save precisa cumprir para o jogo seguir.

## O que a ferramenta faz

1. Parte de `load_game_data` 0x82a9c0 e segue as chamadas diretas (limites de função pelo `mapa_funcoes.csv`).
2. Em cada rotina alcançada, acha as chamadas à caixa 0x5e8290 e lê o bloco: arquivo-fonte, linha e mensagem (também a empurrada antes de um salto para um bloco de erro em comum, como os do `file_llist.CPP`).
3. Acha os saltos que levam à caixa, ou o salto condicional que passa por cima dela ("abre se ... NÃO saltar"), e a instrução que decide cada um.
4. Classifica por alto, para a triagem.

| Coluna | O que é |
|---|---|
| `fonte`, `linha` | o `.cpp` e a linha que o jogo mostra na caixa |
| `tipo` | `faixa` (comparação com limite), `arquivo` (leitura, abertura, posição; inclui `cmp eax, 1` depois de ler), `memoria`, `versao` (o dado muda com a versão de quem gravou o save, `g_game_data_version`), `conferencia` (o resto) |
| `grupo` | `leitura`, `uso`, `rede`, `memoria`, `interface` (ver Triagem) |
| `itens` | os itens do save citados pelo mesmo arquivo-fonte |
| `classe`, `reparo` | o tipo de regra para o corretor e o reparo genérico (ver Classes) |
| `origem` | de onde vem o valor conferido: campo de registro (`dword +0xe de [...]`), global com o nome da comunidade, retorno de rotina (`zread(tamanho 0x2c, quantidade 1)`) ou argumento; `VS` separa os dois lados de um `cmp` |
| `mensagem` | o texto da caixa, quando há (874 caixas são asserções só com fonte e linha) |
| `rotina`, `profundidade` | a rotina da caixa e a distância em chamadas a partir da carga |
| `caixa` | o endereço da chamada à caixa |
| `saltos` | as condições que abrem a caixa |

## Números (13/12/2026)

- 1.437 rotinas alcançadas a partir da carga; **1.010 caixas** em 111 arquivos-fonte.
- Por tipo: `conferencia` 725, `arquivo` 201, `faixa` 58, `memoria` 20, `versao` 6.
- Os maiores: `network.h` 127 (rede, fora do save comum), `tactics.cpp` 67, `Database.cpp` 57, `transfer_manager.cpp` 41, `comp/Cup.cpp` 39.

## Triagem

A coluna `grupo` separa o que interessa ao corretor:

| Grupo | Caixas | O que é |
|---|---|---|
| `leitura` | 364 | a rotina lê do save (zipdir ou CRT de arquivo, ou as listas do `file_llist.CPP`): a regra confere o que acabou de ler. Corrigível no save |
| `uso` | 484 | conferência no uso, durante o jogo; pode ser dado do save (o "Bad injury type" é deste grupo) ou estado calculado. Pede a leitura da rotina |
| `rede` | 128 | `network.h`/`network.CPP`: fora do save comum |
| `memoria` | 20 | falta de memória |
| `interface` | 14 | `display.cpp`, `scrman.cpp`, `os.cpp` |

A coluna `itens` diz quais itens do save as rotinas do mesmo arquivo-fonte citam (os nomes `.dat`/`.tmp` empurrados no código). Por item, sem as linhas em que o item não se sabe (257):

| Itens do save | `leitura` | `uso` | das quais `faixa` |
|---|---|---|---|
| `tactics.dat` | 10 | 58 | 3 |
| `index.dat` | 30 | 27 | 3 |
| `%s_%d.tmp` | 22 | 16 | 0 |
| `new_history.tmp`, `player stats history.tmp`, `player stats.dat` | 17 | 17 | 1 |
| `transfer.dat` | 8 | 26 | 1 |
| `check_fixture_legs.tmp`, `club_dates.tmp`, `fixtures_%d.tmp` | 13 | 20 | 0 |
| `comp records history.tmp` | 22 | 7 | 0 |
| `news.dat` | 8 | 21 | 6 |
| `match_stats_matches.tmp`, `past_team_awards.tmp`, `past_year_awards.tmp` | 1 | 24 | 1 |
| `human_manager.dat` | 5 | 20 | 0 |
| `training.dat` | 1 | 23 | 16 |
| `*.tmp`, `general.dat` | 22 | 1 | 0 |
| `Friendly.tmp` | 8 | 13 | 3 |
| `man_conf.dat` | 0 | 17 | 0 |
| `injury.dat`, `injury_history.tmp` | 6 | 9 | 1 |
| `ban_history.tmp`, `discipline.dat` | 6 | 7 | 0 |
| `scout_manager.dat` | 5 | 7 | 4 |
| `retire.dat` | 4 | 7 | 0 |
| `club history.tmp`, `staff history.tmp`, `staff records.dat` | 1 | 10 | 0 |
| `national_teams.dat` | 1 | 9 | 1 |
| `club cup history.tmp`, `club history.dat`, `club league history.tmp` | 4 | 4 | 0 |
| `Stadium.tmp` | 3 | 4 | 0 |
| `match_stats.dat`, `match_stats_matches.tmp` | 7 | 0 | 0 |
| `contract.dat` | 1 | 5 | 0 |
| `HostCountry.tmp` | 2 | 3 | 0 |
| `finance.dat` | 1 | 3 | 0 |
| `fog.dat` | 4 | 0 | 0 |
| `off.dat` | 1 | 3 | 0 |
| `simulated_stats.dat` | 1 | 3 | 0 |
| `fifa_rankings.dat` | 1 | 2 | 0 |
| `squad_manager.dat` | 1 | 2 | 1 |
| `notes.dat` | 3 | 0 | 0 |
| `awards.dat` | 1 | 0 | 0 |
| `conmebol_seeding.tmp` | 1 | 0 | 0 |
| `uefa_seeding.tmp` | 1 | 0 | 1 |
| `media.dat` | 1 | 0 | 0 |

## Classes e reparo

Cada regra dos grupos `leitura` e `uso` ganha uma `classe`, pela origem do valor, e o reparo genérico:

| Classe | Regras | O que o save viola | Reparo genérico | Risco |
|---|---|---|---|---|
| `estrutura` | 231 | o item falta ou é curto: a leitura (`zread`, `fread`, `fseek`, listas do `file_llist`) devolveu menos que o pedido; a `origem` diz o tamanho lido | refazer o item vazio, ou trazê-lo de outro save da mesma carreira | com perda |
| `referencia` | 23 | um id lido é comparado com a contagem da tabela (`g_staff_count`, `g_club_count`, `g_player_data_count`...) | -1 (nenhum), quando o campo aceita nenhum | seguro |
| `faixa` | 46 | o valor passa de um limite fixo (o tipo de lesão 0..81, o dia 1..31, o mês 0..11...) | o limite ou o valor padrão | seguro |
| `versao` | 6 | o leitor muda conforme a versão gravada (`g_game_data_version`) | nenhum: é o leitor certo para a versão | — |
| `estado` | 202 | campo de um registro nulo ou zerado (ponteiro, contagem) | ler a rotina: cada uma pede o seu | a ver |
| `assercao` | 199 | argumento ou variável local da rotina: o defeito está em quem chamou | ler a rotina que chama | a ver |
| `fora` | 141 | rede, memória, interface | — | — |

Por item do save (as colunas na ordem da tabela acima; a última é a das regras implícitas, abaixo):

| Itens do save | `estrutura` | `referencia` | `faixa` | `versao` | `estado` | `assercao` | implícitas |
|---|---|---|---|---|---|---|---|
| (sem item) | 69 | 1 | 16 | 0 | 75 | 38 | 147 |
| `tactics.dat` | 6 | 1 | 4 | 0 | 2 | 52 | 0 |
| `transfer.dat` | 9 | 0 | 1 | 0 | 11 | 12 | 76 |
| `%s_%d.tmp` | 17 | 0 | 0 | 1 | 5 | 9 | 14 |
| `check_fixture_legs.tmp`, `club_dates.tmp`, `fixtures_%d.tmp` | 8 | 0 | 0 | 0 | 14 | 9 | 7 |
| `index.dat` | 0 | 4 | 3 | 0 | 5 | 17 | 3 |
| `new_history.tmp`, `player stats history.tmp`, `player stats.dat` | 13 | 0 | 3 | 1 | 4 | 8 | 2 |
| `news.dat` | 7 | 0 | 7 | 0 | 3 | 9 | 1 |
| `match_stats_matches.tmp`, `past_team_awards.tmp`, `past_year_awards.tmp` | 13 | 0 | 1 | 0 | 9 | 2 | 0 |
| `comp records history.tmp` | 17 | 0 | 0 | 1 | 1 | 6 | 0 |
| `human_manager.dat` | 5 | 0 | 0 | 0 | 16 | 4 | 2 |
| `training.dat` | 1 | 14 | 1 | 0 | 8 | 0 | 1 |
| `Friendly.tmp` | 8 | 0 | 3 | 0 | 1 | 4 | 1 |
| `*.tmp`, `general.dat` | 10 | 0 | 0 | 0 | 2 | 3 | 1 |
| `man_conf.dat` | 1 | 0 | 0 | 0 | 14 | 0 | 22 |
| `injury.dat`, `injury_history.tmp` | 5 | 0 | 1 | 1 | 0 | 5 | 2 |
| `scout_manager.dat` | 3 | 0 | 4 | 0 | 2 | 3 | 0 |
| `ban_history.tmp`, `discipline.dat` | 5 | 0 | 0 | 0 | 4 | 2 | 4 |
| `retire.dat` | 3 | 0 | 0 | 0 | 7 | 1 | 1 |
| `national_teams.dat` | 2 | 0 | 1 | 0 | 6 | 1 | 0 |
| `club history.tmp`, `staff history.tmp`, `staff records.dat` | 2 | 0 | 0 | 0 | 4 | 4 | 0 |
| `Stadium.tmp` | 3 | 1 | 0 | 0 | 1 | 2 | 0 |
| `club cup history.tmp`, `club history.dat`, `club league history.tmp` | 5 | 0 | 0 | 0 | 0 | 1 | 0 |
| `match_stats.dat`, `match_stats_matches.tmp` | 5 | 0 | 0 | 0 | 0 | 1 | 0 |
| `contract.dat` | 1 | 1 | 0 | 0 | 0 | 2 | 6 |
| `finance.dat` | 1 | 0 | 0 | 0 | 2 | 1 | 0 |
| `fog.dat` | 1 | 1 | 0 | 0 | 1 | 1 | 0 |
| `HostCountry.tmp` | 2 | 0 | 0 | 0 | 1 | 0 | 4 |
| `squad_manager.dat` | 1 | 0 | 1 | 0 | 0 | 1 | 2 |
| `notes.dat` | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| `off.dat` | 0 | 0 | 0 | 0 | 3 | 0 | 0 |
| `simulated_stats.dat` | 2 | 0 | 0 | 0 | 0 | 1 | 2 |
| `fifa_rankings.dat` | 1 | 0 | 0 | 0 | 1 | 0 | 0 |
| `awards.dat` | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| `conmebol_seeding.tmp` | 0 | 0 | 0 | 1 | 0 | 0 | 0 |
| `uefa_seeding.tmp` | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| `media.dat` | 0 | 0 | 0 | 1 | 0 | 0 | 0 |

Os moldes, já ligados ao campo (dos dois casos reais):

| Regra | Item, campo | Condição | Reparo |
|---|---|---|---|
| `injury.cpp` 2206, "Bad injury type is %d" | `injury.dat`, registro de 31 bytes por pessoa, byte +18 (lesão recorrente) | -1 ou 0..81 | -1 (sem lesão recorrente): seguro |
| `file_llist.CPP` 168, 236, 566 | `injury.dat` +20/+24 (cabeça e cauda da lista em `injury_history.tmp`) | a cauda é o fim da lista que começa na cabeça; nós de 0x30 com o próximo em +0x2c | refazer a cauda andando a lista; lista quebrada: zerar (com perda) |
| queda 0x62e7ac (implícita) | `injury.dat` +14 (índice da lesão) | -1 ou < M (número de lesões gravadas) | -1: seguro |

## Regras implícitas: [`regras_implicitas.csv`](regras_implicitas.csv)

A queda sem caixa: um campo lido da memória é multiplicado e somado a uma base (ou vira o índice de `[base + r*k]`) sem nenhuma comparação com limite superior no caminho; só `-1` e `0` não contam como limite. Se o save traz um valor grande ali, o jogo lê fora da tabela e cai.

- **298 pontos em 126 rotinas.** Colunas: `fonte`, `rotina`, `profundidade`, `leitura` (onde o campo é lido), `campo`, `conta` (a multiplicação), `uso` (o acesso que cai).
- **A queda do Besiktas está na lista:** 0x62e795 lê `dword [ecx + edx + 0xe]`, `lea esi, [eax + eax*2] ; shl esi, 4` (passo 0x30), e cai em 0x62e7ac. O mesmo campo +0xe tem outro uso sem limite em 0x62c7e0.
- Os maiores: `transfer.dat` (76), `shortlist_manager.cpp` (24, sem item), `man_conf.dat` (22); 101 estão em rotinas sem arquivo-fonte no mapa da comunidade.
- O reparo é o mesmo da `referencia`: o índice precisa ser menor que o tamanho da tabela de destino, e o corretor confere isso para cada campo da lista.

## Limites

- **Só chamadas diretas.** Rotinas chamadas por vtable ou ponteiro (o `Friendly` pelo método +0x1c, por exemplo) só entram se outra chamada direta as alcançar.
- **Alcançar não é rodar na carga.** A profundidade grande inclui rotinas do dia a dia que a carga também chama em algum ramo; o "Bad injury type" (profundidade 3) só abriu no Besiktas no dia do jogo.
- **A origem é local.** O rastreio anda até 30 instruções para trás na mesma rotina; "na entrada do bloco" quer dizer que o valor vem de antes (de um salto ou de quem chamou). O registro dono do campo (`[...]`) ainda não tem nome: ligar `+0xe` ao `injury.dat` é feito com o mapa do save, item por item.
- **Implícitas são candidatas.** A varredura não vê limites conferidos em outra rotina nem tabelas de tamanho fixo; cada ponto pede a leitura antes de virar regra do corretor.

## Próximos passos

1. **Nomear o registro dono de cada campo** nas classes `referencia`, `faixa` e nas implícitas, pelo leitor do item (`MAPA_SAVE.md`), começando pelos itens com mais regras: `transfer.dat`, prêmios e estatísticas, `tactics.dat`, competições.
2. **Corretor:** uma regra por linha, no formato dos moldes, com o reparo e o risco; o Megazord mostra o diagnóstico e quem usa escolhe o que aplicar.
3. **Corpus e prova:** os saves quebrados reais (Pau, Besiktas) e os quebrados de propósito; toda regra nova passa pela carreira de férias escondida antes de entrar no Megazord Toolkit.
