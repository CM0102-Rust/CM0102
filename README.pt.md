*[English version](README.md) (a principal). Toda a documentação de `docs/` tem versão em inglês (`.en.md`).*

# Championship Manager 01/02: reconstrução

Championship Manager: Season 01/02 (Sports Interactive / Eidos, 2001), versão 3.9.68, liberado gratuitamente pela Eidos e pela SI.
Este repositório o mantém jogável no Windows 11 e prepara a reescrita do jogo em Rust, rotina por rotina, com a interface idêntica à original.

| Onde | O que é | No git? |
|---|---|---|
| `JOGAR.bat` | Abre o jogo em 1920×1080 nativo, em janela redimensionável, sem CD e sem trocar a resolução do Windows. | sim |
| `rust/` | Núcleo em Rust, compilado como `ddraw.dll` (camada de vídeo própria; ponto de entrada dos desvios). As rotinas do jogo reescritas ficam em `rust/src/motor/`, um módulo por arquivo de origem do jogo; **como ler o código:** o cabeçalho de [`rust/src/motor.rs`](rust/src/motor.rs). A base comum das DLLs fica em `cm0102-base/`. | sim |
| `save/` | DLL só do save (saves acima de 2 GB, até 4 GB), para os exes modificados (NickPatcher, CLZ): [`docs/SAVE_2GB.md`](docs/SAVE_2GB.md). | sim |
| CM0102-Rust-Tweaks | A `ddraw.dll` de ajustes para a comunidade (save acima de 2 GB, idade e distribuição dos regens), num repositório à parte, [`CM0102-Rust/CM0102-Rust-Tweaks`](https://github.com/CM0102-Rust/CM0102-Rust-Tweaks) (público, com releases); a regra original dos regens em [`docs/DISTRIBUICAO_DOS_REGENS.md`](docs/DISTRIBUICAO_DOS_REGENS.md). | à parte |
| `jogo/` | Instalação jogável: originais `cm0102.exe` / `cm0102_GDI.exe` e as cópias corrigidas `*-portatil.exe`. | não |
| `original/` | Downloads intocados (ISO, zips, patch 3.9.68) e cópia de segurança dos dois exe 3.9.68. | não |
| `referencias/` | Projetos de terceiros consultados (ex.: `CM0102Patcher` do nckstwrt). | não |
| `engenharia-reversa/` | Ferramentas de análise (Python) e o gerador dos exe portáteis. | sim |
| `docs/` | Documentação técnica; créditos em [`CREDITOS.md`](CREDITOS.md); comece por [`DESCOMPILACAO.md`](docs/DESCOMPILACAO.md). Para continuar a reescrita: [`COMO_CONTINUAR.md`](docs/COMO_CONTINUAR.md). Nomes do código em inglês: [`GLOSSARIO.md`](docs/GLOSSARIO.md). Campos dos registros: [`CAMPOS.md`](docs/CAMPOS.md). | sim |
| `levas/` | Uma pasta por leva da reescrita: o código, a integração e o resultado dos testes. | sim |
| `CLAUDE.md` | Instruções para continuar o trabalho no Claude Code. | sim |

**Para quem lê em inglês.** O projeto começou em português; o código é em inglês (cabeçalhos em inglês; o português de cada rotina fica no `docs/ROTINAS.md`), mas
alguns nomes de pasta e de documento ficaram em português; o README principal, em inglês, traz um guia desses nomes e explica o que
é uma leva (a unidade de trabalho: algumas rotinas reescritas, desviadas no exe original e testadas juntas antes de
publicar; `levas/N/` guarda os resultados de cada uma).

**Estado:** 387 levas, 6617 rotinas em Rust, cada uma comparada com a original, direto ou pela rotina que a chama (o motor de partidas sem as telas está 100% em Rust; o save passa de 2 GB, até 4 GB com a DLL e além disso com o exe); quanto falta, módulo a módulo: [`docs/PLACAR.md`](docs/PLACAR.md); por arquivo do exe inteiro:
[`docs/PLACAR_ARQUIVOS.md`](docs/PLACAR_ARQUIVOS.md) (2.093 das 6.709 funções, 29,6% do código). A leva 284 está
integrada e 2.092 rotinas estão desviadas; desde 07/11/2026 a reescrita está parada para uma **reorganização** que deixa
o código legível para a publicação (campos e registros com nome, nomes e cabeçalhos em inglês, cada passo provado com a
mesma carreira de antes): [`levas/reorganizacao/LEIA.md`](levas/reorganizacao/LEIA.md), placar em
[`docs/LEGIBILIDADE.md`](docs/LEGIBILIDADE.md).

Os arquivos do jogo não entram no git: o jogo é gratuito para baixar, mas o código e a marca continuam da SI e da Eidos. O código e a documentação deste projeto estão sob a [licença MIT](LICENSE).

## Montar do zero

1. Instale o jogo a partir de `original/CM0102.iso` e aplique o patch 3.9.68 (`original/Championship-Manager-Season-0102_Patch_Win_EN_Patch-v3968/242.exe`). Coloque a instalação em `jogo/`.
2. Gere os exe portáteis (Python 3 com `pefile` e `capstone`):
   ```
   cd engenharia-reversa
   python patch_portatil.py ..\jogo\cm0102.exe ..\jogo\cm0102-portatil.exe
   python patch_portatil.py ..\jogo\cm0102_GDI.exe ..\jogo\cm0102_GDI-portatil.exe
   ```
   E a versão em 1920×1080 (também converte as imagens de fundo; as fotos originais ficam em `jogo\Pictures-800x600`):
   ```
   python resolucao.py ..\jogo\cm0102-portatil.exe ..\jogo\cm0102-1080.exe 1920 1080 ..\jogo
   ```
3. Compile o núcleo em Rust (alvo `i686-pc-windows-msvc`, já configurado em `rust/.cargo/config.toml`) e copie a DLL para o jogo:
   ```
   cd rust
   cargo build --release
   copy target\i686-pc-windows-msvc\release\ddraw.dll ..\jogo\
   ```
4. Dê dois cliques em `JOGAR.bat`.

## O exe independente

O jogo inteiro em Rust, sem o `cm0102.exe` na execução. Ele ainda precisa dos dados, das fotos e dos sons de um jogo 3.9.68 instalado. Pronto para usar: o [último release](https://github.com/CM0102-Rust/CM0102/releases/latest) (v2.2.1, para Windows de 32 e de 64 bits), ramo `v2` (os defeitos do original corrigidos, a simulação em vários núcleos: [`docs/CORRECOES.md`](docs/CORRECOES.md), [`docs/DESEMPENHO.md`](docs/DESEMPENHO.md)); o release [v1.0](https://github.com/CM0102-Rust/CM0102/releases/tag/v1.0) joga como o original, com os defeitos dele. Descompactar ao lado da `Data`. Abre em janela (`-fullscreen` para tela cheia) e é portátil: sem CD, sem registro, a pasta do jogo para os saves, uma instância por pasta. Para compilar você mesmo, com o Rust instalado (alvo `i686-pc-windows-msvc`) e o Python 3:
```
python engenharia-reversa\montar_exe.py
```
Com `--x64` (alvo `x86_64-pc-windows-msvc`) o mesmo código dá o exe de 64 bits, em `x64\exe\target\x86_64-pc-windows-msvc\release`: [`docs/EXE_64_BITS.md`](docs/EXE_64_BITS.md). O exe de 32 bits sai em `exe\target\i686-pc-windows-msvc\release\cm0102-rust.exe`; copie-o para a pasta do jogo, ao lado da `Data`. Com "1080" no nome (`cm0102-rust-1080.exe`) roda em 1920×1080; sem, em 800×600. Ele não carrega DLL da pasta e os patchers de exe não se aplicam a ele; bases, `.lng` e saves são os formatos do original. Detalhes: [`docs/EXE_INDEPENDENTE.md`](docs/EXE_INDEPENDENTE.md).

Diagnóstico: com `set CM_ESPIAO=1` antes de abrir o jogo, a DLL repassa tudo ao DirectDraw do Windows e registra cada chamada em `jogo\ddraw.log`.

O que os exe portáteis corrigem, e por quê: [`docs/DESCOMPILACAO.md`](docs/DESCOMPILACAO.md), seção 3.
