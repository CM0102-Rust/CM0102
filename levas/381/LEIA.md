# 381ª leva — os dados próprios da Segunda Divisão sueca no jogo salvo; a carga do banco de dados: índice, tabelas, linhas de reserva e correções das pessoas

**Rotinas:**
- `swe_second_load_extra_data()` = 0x8936e0 (swe_second.cpp, thiscall, ret 4): lê do arquivo temporário da Segunda sueca os ids dos doze clubes da divisão inferior guardados para subir;
- `swe_second_save_extra_data()` = 0x893700 (swe_second.cpp, thiscall, ret 4): grava no arquivo temporário da Segunda sueca os ids dos doze clubes da divisão inferior guardados para subir;
- `load_database()` = 0x528540 (Database.cpp, cdecl): carrega o banco do index.dat e dos arquivos das tabelas, da pasta Data (fread) ou do contêiner do save (zread). Libera tudo antes; os arquivos de língua vão para a pasta temporária (do save, extraídos; da pasta, copiados; sem o da língua configurada, a língua volta a 0). O index.dat traz as duas contagens de reserva, as 22 entradas e, com a extensão, o índice dos nomes ingleses dos clubes e a língua dos nomes (sem ela, língua 0); faltando ou curto, devolve 0. No modo separado cada tabela tem o seu malloc; no ligado, poucos blocos (GlobalAlloc para o histórico de pessoas, o bloco comum e o histórico de competições de pessoas) com as tabelas dentro numa ordem fixa, 127 competições de reserva, 23.000 pessoas livres (classificação 6) com fichas de não jogador livres (só sem a extensão), 16 menos a reserva do índice linhas de reserva de pessoas, nomes, fichas e preferências, e folga de 0x52d pessoas e fichas de jogador. Lê cada arquivo pela leitora da sua tabela (a falta ou a leitura curta devolve 0; o histórico de pessoas e o de competições de pessoas são opcionais). Converte o staff.dat de versão 1 (157 para 110 bytes, as preferências numa tabela nova). No modo ligado troca os ids por ponteiros; no separado numera as competições de nação e o histórico delas. Depois corrige cada pessoa (clube extinto, reservas, gols sem jogos, entrada no clube antes de 1998 vira 1/8/1997, cargos 7 viram 6, técnico de seleção sem ficha, nação faltando por clube, seleção ou sorteio, cargos sem ficha, nomes faltando pelo nome comum vazio, cargo de seleção sem nação) e, sem a extensão, dá a cada uma das últimas seleções (uma por nação) a metade da reputação da seleção da sua nação e tira a divisão "Reserve" dos clubes. Por fim, as chaves fixas. Devolve 1. Defeitos do original: a conversão da versão 1 não escreve o +0x6d das pessoas; a falta do arquivo opcional fecha um fluxo nulo;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Prova do save** (o `.qst` gravado em modo Rust com e sem as rotinas da leva, fora dos bytes que variam sozinhos, e o save de férias carregado até 2001-08-28 com e sem elas, mesma impressão; as mutações também foram por ela): IGUAL (21921012 bytes); carga IGUAL (parou em 2001-239, 718292479 sorteios, impressao 094a31100eb0c90f).
- **Mutações (2):** 2 acusadas.
- **Jogo real comparando até 2002-01-01:** 0 divergências (edcdf8bf).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 4055a38a, original 60c1193e (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 380ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 381`

**Campos tocados:**
- index.dat entry (67 bytes, g_index_dat_entries 0xae1a80): +0 nome do arquivo (51), +0x33 id da tabela, +0x37 quantidade, +0x3b início no arquivo, +0x3f versão; lê (load_database)

**Interessa a:** SGE, CMRTE
