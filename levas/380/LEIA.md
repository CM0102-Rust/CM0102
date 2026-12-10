# 380ª leva — o formatador de textos do jogo, com a tradução e as marcas de gênero

**Rotinas:**
- `langlib_sprintf()` = 0x66f4e0 (Langlib.cpp, cdecl, variádica): regra: escreve uma mensagem como o sprintf, traduzida: os espaços do começo passam iguais; com uma língua que não o inglês e uma tradução não vazia, os argumentos viram pedaços (o formato de argumentos da tradução, cortado nos "~") e cada 0x08 da tradução recebe o pedaço do seu número, passando pelo modificador de gramática quando há gênero ("{upper}" antes, "{s}" depois e os dois bytes de gênero que o chamador deu para cada "{" e "[" do texto inglês); senão, o texto inglês sem as notas dos tradutores ("<...>"), sem "{}" e "[]", formatado com os argumentos depois dos gêneros, e as marcas que sobraram ("palavra{s}", "{upper}palavra") aplicadas à palavra que tocam; "%%" vira "%";

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (2):** 2 acusadas.
- **Jogo real comparando até 2002-01-01:** 0 divergências (4141937e).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 cccd8d2b, original 308bb4e8 (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 379ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 380`
