# 384ª leva — a T2K: a guarda do setjmp das entradas e os construtores e a liberação do fluxo de entrada; a T2K: o construtor e a liberação do objeto da fonte TrueType e a entrada do interpretador; a T2K: o construtor, a liberação e a limpeza de memória do escalador; a T2K: a transformação do escalador e a entrada do desenho de um glifo

**Rotinas:**
- `input_stream_new()` = 0x941630 (library_without_asserts, cdecl): regra: um fluxo sobre um trecho dos dados de outro fluxo (do deslocamento, com o tamanho dado), o registro de 29 bytes tirado do espaço de rascunho 2 ou alocado; com o ponteiro do status, a guarda do setjmp no contexto (erro: o código no status, todos os blocos do contexto liberados e nulo);
- `input_stream_new_from_buffer()` = 0x9416c0 (library_without_asserts, cdecl): regra: um fluxo sobre um buffer que fica com quem chama (o arquivo da fonte lido para a memória), da posição 0 ao tamanho; com o ponteiro do status, a guarda do setjmp no contexto;
- `input_stream_free()` = 0x941760 (library_without_asserts, cdecl): regra: libera o fluxo: com os dados quando é dono deles; o fluxo do espaço de rascunho 2 só devolve o espaço; nada para nulo; com o ponteiro do status, a guarda do setjmp no contexto do fluxo;
- `tt_font_new()` = 0x942ff0 (library_without_asserts, cdecl): regra: o objeto da fonte sobre o fluxo do arquivo: as tabelas zeradas, o estilo de quem chama copiado (as duas funções e os quatro parâmetros), as tabelas lidas quando o tipo é 2 (TrueType) e a contagem de glifos guardada; com o ponteiro do status, a guarda do setjmp no contexto (defeito: com outro tipo a contagem lê o maxp nulo);
- `tt_font_free()` = 0x943f30 (library_without_asserts, cdecl): regra: libera o objeto da fonte com todas as tabelas que leu, cada uma com o próprio contexto (coleção, diretório e entradas, head, hhea, vhea, hmtx, vmtx, maxp, loca, cmap, kern com as subtabelas), o contexto de ajuste e o registro; com o ponteiro do status, a guarda do setjmp;
- `tt_interpreter_run()` = 0x937090 (library_without_asserts, cdecl): regra: roda um programa TrueType sobre a zona do glifo com um estado local novo (vetores (1, 0), as funções de mover, projetar e ler os valores de controle); fora do programa da fonte, nada roda com até 1 pixel por em nem quando o pixel esticado não passa de 1; o erro 0x1102 quando a tabela dos opcodes não é a esperada; o laço com ou sem o gancho de rastro; devolve 0 ou o código do erro do setjmp;
- `t2k_scaler_new()` = 0x93dd90 (library_without_asserts, cdecl): regra: um escalador para a fonte: as duas palavras mágicas, tudo vazio, os tamanhos ajustados −1 e a tabela de 0x95 dwords em −1; a plataforma e a codificação do cmap da fonte em 0xffff; sem contexto, o erro 0x2710 sem guarda; com contexto, a guarda do setjmp;
- `t2k_delete_t2k()` = 0x93fa90 (library_without_asserts, cdecl): regra: libera o escalador e tudo o que ele tem (a limpeza no nível 2, o bloco dos parâmetros do ajustador da fonte, os dois blocos de trabalho, o cache de bits, os espaços de rascunho do contexto); palavras mágicas erradas dão o erro 0x2717; sob a guarda do setjmp;
- `t2k_purge_memory()` = 0x93e780 (library_without_asserts, cdecl): regra: a memória do glifo do escalador liberada até o nível pedido (t2k_purge_memory_internal), sob a guarda do setjmp;
- `t2k_new_transformation()` = 0x93de70 (library_without_asserts, cdecl): regra: o tamanho do escalador: as escalas x e y = comprimento de cada coluna da matriz × resolução em 16.16 / 72, os tamanhos em pixels arredondados, a matriz sem a escala (zerada se um tamanho não passa de 0) e a marca de identidade, os registros de escala, o cache de bits do tamanho e as métricas de linha da fonte em pixels giradas pela matriz; sem matriz o erro 0x2711, resolução até 0 o erro 0x2712; sob a guarda do setjmp (defeito: o cache de bits guarda o tamanho x nos dois campos);
- `t2k_render_glyph()` = 0x93e8c0 (library_without_asserts, cdecl): regra: desenha um glifo pelo escalador (t2k_render_glyph_internal na profundidade 0) e, com o bit 0x100 do comando, aplica o filtro de cinco pontos; contexto já em erro dá o erro 0x2723; sob a guarda do setjmp;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (0):** 0 acusadas.
- **Jogo real comparando até 2002-01-01:** 0 divergências (72770dab).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 cccd8d2b, original a8542a4e (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 383ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 384`
