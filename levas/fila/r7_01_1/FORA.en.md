*Portuguese version: [FORA.md](FORA.md).*

# r7_01_1: the grammar modifier (0x6701f0) by language

Reader r7_01, round 7, 28/11/2026: the entry, English (0), Portuguese (9) and the languages without rules. On 02/12/2026
the other eight languages joined the same item; nothing runs in the original any more (the `original_fn` trampoline is
left only in the comparer).

## Why it did not become several items

The routine has no helpers of its own: everything is inline code (about 540 inline `strcmp` and 100 `strcpy` and ~170 jump
tables). The only callees are the CRT (`toupper` 0x9471cd, `tolower` 0x9465fc, `sprintf` 0x944c9f, `strstr` 0x945a60,
`_chkstk` 0x945610) and the two player type forms of rx04_5 (0x6820a0, 0x682150). A detour only fits at the entry, and a
queue item does not change another item's code. So the routine is a single item, with one arm of the `match` in
`grammar_modifier_into` per language.

## The languages

By the `cmp eax, N` ladder at 0x670271 (`[0x9eb2dc]`); lines of the collapsed listing (the `colapsa.py` of the r7_01
scratch folder: each inline `strcmp` becomes one line, the jump tables resolved):

| Language | Start | Collapsed lines | In the copy |
|---|---|---|---|
| Dutch (7) | 0x6704bd | ~45 | `grammar_dutch` |
| Swedish (10) | 0x6705a8 | ~540 | `grammar_swedish` |
| Norwegian (8) | 0x670e2f | ~780 | `grammar_norwegian` (the player type table of rx04_5) |
| Danish (6) | 0x6718c2 | ~270 | `grammar_danish` |
| French (2) | 0x671de8 | ~900 | `grammar_french` and `grammar_french_contraction` ("de le " → "du ", 0x67099b, French only) |
| Italian (4) | 0x673777 | ~730 | `grammar_italian` |
| German (3) | 0x674ba9 | ~4,000 | `grammar_german` (calls 0x682150 of rx04_5) |
| Spanish (5) | 0x67c2e5 | ~2,000 | `grammar_spanish` (the verbs of the globals 0x9ed9cc..) |

All end in the common tail 0x67fd61: when the output already has text, it becomes `prefix + output + suffix`; otherwise
(0x670974), `prefix + text + suffix`. In the copy, the join in `grammar_modifier_into`.

Shared helpers: `GrammarRule`/`grammar_rule`/`grammar_form` (the tables of forms by gender of Portuguese, French, Italian
and Spanish; German uses `grammar_form` with its own `GermanRule`), `grammar_upper_first`/`grammar_lower_all` (every
language), `scandinavian_lower` and `scandinavian_possessive` (Danish, Norwegian and Swedish; each one's list of club
suffixes read from .data).

## How it is proven

A language other than the test game's (Portuguese) does not run in the chain: it is proven by the emulator (the
`check_*.py` of the r7_01 scratch folder, which run the original in unicorn against a model reading the tables of this
`codigo.rs`) and by a career comparing with `game.cfg` in that language (Lucas's decision, 02/12/2026). The mutations of
those languages escape the chain in Portuguese and do not count against the item.
