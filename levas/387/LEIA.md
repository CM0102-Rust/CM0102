# 387ª leva — os três últimos corpos mínimos: o choque de datas das copas europeias, o padrão que devolve zero e o resultado do amistoso

**Rotinas:**
- `shared_return_zero_ret8()` = 0x5839d0 (european_cup.cpp, thiscall, ret 0x8): choque de datas nas copas europeias: nenhum conta (devolve 0, descarta dois argumentos);
- `stub_return_zero_ret4()` = 0x5b9430 (fra_cfa.cpp, thiscall, ret 0x4): método padrão que devolve 0 e descarta um argumento (o CFA francês e outras);
- `friendly_add_result()` = 0x5c6b60 (friendly.cpp, thiscall, ret 0x8): resultado de um amistoso: não é guardado (devolve 0);

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (0):** 0 acusadas.
- **Jogo real comparando até 2002-01-01:** 0 divergências (5c96de60).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 fd6fada3, original 5d7e4d00 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 386ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 387`
