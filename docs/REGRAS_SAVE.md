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
| `tipo` | `faixa` (comparação com limite), `arquivo` (leitura, abertura, posição; inclui `cmp eax, 1` depois de ler), `memoria`, `texto` (id de texto do `language.ldb`, não é limite), `conferencia` (o resto: ponteiro nulo, igualdade, asserção) |
| `mensagem` | o texto da caixa, quando há (874 caixas são asserções só com fonte e linha) |
| `rotina`, `profundidade` | a rotina da caixa e a distância em chamadas a partir da carga |
| `caixa` | o endereço da chamada à caixa |
| `saltos` | as condições que abrem a caixa |

## Números (13/12/2026)

- 1.437 rotinas alcançadas a partir da carga; **1.010 caixas** em 111 arquivos-fonte.
- Por tipo: `conferencia` 725, `arquivo` 201, `faixa` 58, `memoria` 20, `texto` 6.
- Os maiores: `network.h` 127 (rede, fora do save comum), `tactics.cpp` 67, `Database.cpp` 57, `transfer_manager.cpp` 41, `comp/Cup.cpp` 39.

## Limites desta primeira versão

- **Só chamadas diretas.** Rotinas chamadas por vtable ou ponteiro (o `Friendly` pelo método +0x1c, por exemplo) só entram se outra chamada direta as alcançar.
- **Alcançar não é rodar na carga.** A profundidade grande inclui rotinas do dia a dia que a carga também chama em algum ramo; o "Bad injury type" (profundidade 3) só abriu no Besiktas no dia do jogo.
- **Quedas sem caixa ficam de fora.** A queda do Besiktas (0x62e7ac: índice lido do save usado sem conferência) não tem caixa. Esse é o segundo tipo de regra, o implícito: **campo do save usado como índice ou ponteiro**. Ele pede uma varredura própria (leituras do `.dat` seguidas de acesso indexado).
- **A condição é a instrução, não o campo.** Ligar `cmp bl, 0x52` ao byte +18 do registro de 31 bytes do `injury.dat` é a próxima etapa, rotina por rotina.

## Próximos passos

1. **Triagem:** separar o que depende de dado do save (faixa, contagem, lista encadeada, referência) do que é memória, rede ou interface.
2. **Ligar ao campo:** para cada regra de dado, o arquivo do save, o deslocamento e a condição em termos de campo. Os dois casos reais servem de molde: o tipo de lesão (0..81) e a cabeça e cauda das listas do `injury_history.tmp` (`file_llist.CPP` 168, 236 e 566).
3. **Regras implícitas:** a varredura dos índices lidos do save sem conferência.
4. **Reparo por regra,** com o risco: seguro (o valor que o jogo calcularia), com perda (zerar um histórico) ou destrutivo (precisa da confirmação de quem usa).
5. **Corpus e prova:** os saves quebrados reais (Pau, Besiktas) e os quebrados de propósito; toda regra nova passa pela carreira de férias escondida antes de entrar no Megazord Toolkit.
