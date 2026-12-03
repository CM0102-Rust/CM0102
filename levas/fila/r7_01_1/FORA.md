*Versão em inglês: [FORA.en.md](FORA.en.md).*

# r7_01_1: o modificador de gramática (0x6701f0) por língua

Leitor r7_01, rodada 7, 28/11/2026: a entrada, o inglês (0), o português (9) e as línguas sem regra. Em 02/12/2026 as
outras oito línguas entraram no mesmo item; nada mais vai pela original (o trampolim `original_fn` ficou só no
comparador).

## Por que não virou vários itens

A rotina não tem auxiliares próprios: tudo é código em linha (cerca de 540 `strcmp` e 100 `strcpy` em linha e ~170 tabelas
de saltos). Os únicos chamados são o CRT (`toupper` 0x9471cd, `tolower` 0x9465fc, `sprintf` 0x944c9f, `strstr`
0x945a60, `_chkstk` 0x945610) e as duas formas do tipo de jogador do rx04_5 (0x6820a0, 0x682150). Um desvio só cabe na
entrada, e um item da fila não muda o código de outro. Então a rotina é um item só, com um braço do `match` de
`grammar_modifier_into` por língua.

## As línguas

Pela escada de `cmp eax, N` em 0x670271 (`[0x9eb2dc]`); linhas da listagem colapsada (o `colapsa.py` do rascunho r7_01:
os `strcmp` em linha viram uma linha, as tabelas de saltos resolvidas):

| Língua | Início | Linhas colapsadas | Na cópia |
|---|---|---|---|
| holandês (7) | 0x6704bd | ~45 | `grammar_dutch` |
| sueco (10) | 0x6705a8 | ~540 | `grammar_swedish` |
| norueguês (8) | 0x670e2f | ~780 | `grammar_norwegian` (a tabela do tipo de jogador do rx04_5) |
| dinamarquês (6) | 0x6718c2 | ~270 | `grammar_danish` |
| francês (2) | 0x671de8 | ~900 | `grammar_french` e `grammar_french_contraction` ("de le " → "du ", 0x67099b, só em francês) |
| italiano (4) | 0x673777 | ~730 | `grammar_italian` |
| alemão (3) | 0x674ba9 | ~4.000 | `grammar_german` (chama a 0x682150 do rx04_5) |
| espanhol (5) | 0x67c2e5 | ~2.000 | `grammar_spanish` (os verbos das globais 0x9ed9cc..) |

Todos terminam na cauda comum 0x67fd61: se a saída já tem texto, ela vira `prefixo + saída + sufixo`; senão (0x670974),
`prefixo + texto + sufixo`. Na cópia, a junção de `grammar_modifier_into`.

Auxiliares comuns: `GrammarRule`/`grammar_rule`/`grammar_form` (as tabelas de formas por gênero do português, francês,
italiano e espanhol; o alemão usa `grammar_form` com a sua `GermanRule`), `grammar_upper_first`/`grammar_lower_all`
(todas as línguas), `scandinavian_lower` e `scandinavian_possessive` (dinamarquês, norueguês e sueco; a lista de sufixos
de clube de cada um lida da .data).

## Como se prova

Uma língua que não é a do jogo de teste (português) não roda na cadeia: prova-se pelo emulador (os `check_*.py` do
rascunho r7_01, que rodam a original no unicorn contra um modelo que lê as tabelas deste `codigo.rs`) e por uma carreira
comparando com o `game.cfg` naquela língua (decisão do Lucas, 02/12/2026). As mutações dessas línguas escapam da cadeia
em português e não contam contra o item.
