# Batch 380 — the game's text formatter, with the translation and the gender marks

**Routines:**
- `langlib_sprintf()` = 0x66f4e0 (Langlib.cpp, cdecl, variádica): rule: writes a message like sprintf, translated: the leading spaces pass as they are; with a language other than English and a non-empty translation, the arguments become pieces (the translation's argument format, cut at the "~") and each 0x08 of the translation gets the piece of its number, through the grammar modifier when it has a gender ("{upper}" before, "{s}" after and the two gender bytes the caller gave for each "{" and "[" of the English text); otherwise the English text without the translators' notes ("<...>"), without "{}" and "[]", formatted with the arguments after the genders, and the marks left ("word{s}", "{upper}word") applied to the word they touch; "%%" becomes "%";

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (2):** 2 caught.
- **Real game comparing to 2002-01-01:** 0 divergences (4141937e).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 cccd8d2b, original 308bb4e8 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 379's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 380`
