# O exe de 64 bits

(26/12/2026, desde a v2.1.0; [in English](EXE_64_BITS.en.md)) O mesmo código gera o exe independente de 32 e o de 64 bits.

**Como funciona.** Sem a alta entropia (`/HIGHENTROPYVA:NO`), o Windows enche o processo a partir dos endereços mais baixos. O que o jogo enxerga fica abaixo de 4 GB, onde os endereços de 4 bytes dele alcançam: registros, buffers e save não mudam. Memória que o Windows daria acima disso é recusada, como se tivesse acabado. No código do motor, endereço do jogo é `u32`; `usize` é só índice e tamanho do Rust.

| Peça | O que faz |
|---|---|
| `engenharia-reversa/to_u32_addresses.py` e `fix_u32_addresses.py` | a conversão de `usize` para `u32`, uma vez por ramo; o segundo põe as conversões onde o compilador acusa |
| `engenharia-reversa/x64_tree.py` | gera `x64/` (fora do git): o mesmo código com uma convenção de chamada só e os ponteiros recebidos cortados em 4 bytes |
| `engenharia-reversa/montar_exe.py --x64` | compila e monta `x64/exe/target/x86_64-pc-windows-msvc/release/cm0102-rust.exe` |
| `engenharia-reversa/conferir_abi64.py [--write]` | confere cada chamada a um endereço do jogo contra a rotina (pelo código intermediário de 32 bits) e escreve os adaptadores |
| `engenharia-reversa/unsign_addresses.py` | acha os endereços guardados num `i32`, que acima de 2 GB virariam endereço com sinal |
| `rust/src/win32_x64.rs`, `dsound_x64.rs` | as funções e estruturas do Windows, e o som |
| `rust/src/abi_x64.rs`, `variadic_x64.rs`, `vc6math_x64.rs` | rotinas portadas sem `this`; listas de argumentos; a matemática x87 (gerada por `asm_crt_x64.py`) |

**Ao mudar código do jogo:** se a chamada a uma rotina mudar, rodar `conferir_abi64.py`. Em 32 bits, chamada e rotina podem discordar e funcionar; em 64, não.

**Provas (contra a 2.0.6, na mesma pasta):**

- Inglaterra até 2002-07-01: 462.226.544 sorteios, `d1be5b85f776d0b4`, 19.369 partidas; iguais. 29 e 30 s contra 48 e 46 s.
- Oito ligas até 2002-07-01: 1.499.741.256 sorteios, `3ef798df043d6f7c`; iguais. 192 s contra 243 s (uma medida).
- Save gravado em 2001-12-01: iguais byte a byte; cada um abre no outro.
- Jogo normal em 800x600 e 1920x1080 (configurações, jogo novo, carga); 2.632 cliques ao acaso sem queda.
- Cinco anos com todas as nações e a base MAXIMUM, até 2006-07-01: 24.606.943.744 sorteios, 851.225 partidas, 2.009 dias iguais nas duas versões, sem queda; 9.273 s em 64 bits e 12.205 s em 32. Os saves de 2006-06-20 só diferem no nome da pasta do teste. A impressão das partidas (`matches`) pode diferir com muitas ligas: a memória do motor guarda em +0x67a2 o endereço de um buffer do Rust, que muda entre as versões. Na partida aberta para ver (a 90.130ª), todo o resto era igual.
- O jogo inteiro acima de 2 GB (`alto.txt`), Inglaterra até 2002-07-01: 32 e 64 bits iguais entre si.
- A versão de 32 bits do código convertido dá os números da 2.0.6 (DLL e exe, Inglaterra).

**Corrigido na 2.2.1 (28/12/2026).** Um número com casas decimais vai às rotinas de texto (`sprintf`, `langlib_sprintf`) como as suas duas palavras de 4 bytes (`low_word`, `high_word`, `mem.rs`); inteiro, ocupava um lugar só da lista de argumentos. Na 2.1.0 e na 2.2.0 de 64 bits as médias de notas saíam 0.00, e a tela de recordes do clube podia fechar o jogo. O `conferir_abi64.py` agora acusa quem não faz isso.

**Falta:** impressão (`PrintDlgA` responde que não há impressora), jogo em rede (traduzido, sem teste), e passar de 4 GB de memória, que pede registros com outro formato.
