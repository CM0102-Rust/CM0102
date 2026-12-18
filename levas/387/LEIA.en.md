# Batch 387 — the last three tiny bodies: the European cups' fixture clash, the zero default and the friendly's result

**Routines:**
- `shared_return_zero_ret8()` = 0x5839d0 (european_cup.cpp, thiscall, ret 0x8): fixture clash in the European cups: none counts (returns 0, drops two arguments);
- `stub_return_zero_ret4()` = 0x5b9430 (fra_cfa.cpp, thiscall, ret 0x4): default method that returns 0 and drops one argument (the French CFA and others);
- `friendly_add_result()` = 0x5c6b60 (friendly.cpp, thiscall, ret 0x8): a friendly's result: not kept (returns 0);

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Mutations (0):** 0 caught.
- **Real game comparing to 2002-01-01:** 0 divergences (5c96de60).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 fd6fada3, original 5d7e4d00 (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 386's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 387`
