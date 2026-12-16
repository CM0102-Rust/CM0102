# 385ª leva — a gravação e a carga extras padrão e o corpo vazio de um argumento; os métodos padrão do amistoso: importância, calendário e anúncio; liberar o banco de dados e carregá-lo da pasta Data; os métodos padrão da competição base que nenhuma competição viva usa; os métodos padrão das bases do prêmio e da entidade disciplinar e o devolve-1 compartilhado; a situação de um clube ou seleção numa competição sem regra própria; a casa fixa no sorteio das ligas e o devolve-verdadeiro compartilhado; o leiaute das tabelas do histórico das competições; o devolve-zero compartilhado: o teste de reinício de temporada e o do uniforme; as palavras da data e o corpo vazio compartilhado; o grupo do play-off de acesso da Primeira Divisão escocesa (temporada de 1999); três acessos ao contrato fora de linha (game.cpp)

**Rotinas:**
- `comp_shared_noop_ret4()` = 0x48cea0 (comp.cpp, thiscall, ret 0x4): gravação extra de uma competição sem a sua: nada (descarta o argumento); também um método dos prêmios da Coreia;
- `comp_shared_return_zero_ret4()` = 0x48ceb0 (comp.cpp, thiscall, ret 0x4): carga extra de uma competição sem a sua: nada, devolve 0 (descarta o argumento);
- `shared_noop_ret4()` = 0x583470 (european_awards.cpp, thiscall, ret 0x4): corpo vazio que descarta um argumento: o prêmio por fase das competições, a atualização diária e o registro de transferências e empréstimos das nações sem regra própria, e métodos dos prêmios e das entidades disciplinares;
- `comp_get_match_importance()` = 0x48c5f0 (comp.cpp, thiscall, ret 0xc): importância de uma partida numa competição sem regra própria: 20 (no byte baixo); usada pelo amistoso e por competições sem a sua, mas o único leitor (o registro do jogo para o técnico) pula os amistosos;
- `comp_create_schedule()` = 0x48c6a0 (comp.cpp, thiscall, ret 0x10): calendário de uma competição sem o seu: nenhum (devolve nulo, sem escrever as saídas); usado pelo amistoso e por competições sem o seu;
- `comp_announce_team_status()` = 0x48c6b0 (comp.cpp, thiscall, ret 0x14): anúncio da situação de um time numa competição sem o seu: nada (devolve 0);
- `database_free_all_tables()` = 0x528080 (Database.cpp, cdecl): libera cada tabela do banco (GlobalFree no modo ligado e free no separado, ou sempre free conforme a tabela) e zera o ponteiro e a contagem; no modo ligado as tabelas de dentro dos blocos comuns só são zeradas. Depois o índice dos nomes ingleses dos clubes, o objeto dos nomes ingleses, a língua dos nomes (−1) e os .lng copiados para a CM3_TEMP;
- `load_database_from_files()` = 0x524d50 (Database.cpp, cdecl): carrega o banco da pasta Data: load_database(pasta, ligado, 0);
- `comp_add_result()` = 0x48c690 (comp.cpp, thiscall, ret 0x8): resultado padrão da competição base: aceita o resultado (devolve 1) sem registrar nada; só a tabela virtual da própria Comp o tem, e toda competição viva (liga, copa e subclasses) o substitui;
- `comp_check_complete()` = 0x48ce60 (comp.cpp, thiscall, ret 0x8): teste de conclusão da competição base: nunca concluída (devolve 0 no byte baixo); só a tabela virtual da própria Comp o tem;
- `comp_update_for_date()` = 0x48ce80 (comp.cpp, thiscall, ret 0x8): atualização diária da competição base: nada a fazer, devolve 1 (sucesso) no byte baixo; só a tabela virtual da própria Comp a tem;
- `award_write_news()` = 0x412ec0 (award_manager.cpp, thiscall, ret 0xc): notícia do prêmio base: não faz nada (cada classe de prêmio escreve a sua); só a tabela virtual da base AWARD a tem;
- `ruling_body_is_one_booking_from_ban()` = 0x7e7850 (ruling_body.cpp, thiscall, ret 0x10): a entidade disciplinar base nunca diz que um jogador está a um cartão da suspensão (devolve 0); só a tabela virtual da base RulingBody a tem, e as 43 regras disciplinares a substituem;
- `comp_shared_return_one()` = 0x48ce90 (comp.cpp, thiscall, ret 0): corpo compartilhado que devolve 1: as regras padrão (Comp, amistoso e as duas subcompetições da França) e a escolha do uniforme, que só o chama depois de um shared_return_zero diferente de 0, o que nunca acontece;
- `comp_update_staff_records_for_status()` = 0x48c6c0 (comp.cpp, thiscall, ret 0x18): atualização dos registros do técnico pela situação do clube numa competição sem regra própria: nada (devolve 0);
- `comp_get_qualification_status()` = 0x4011c0 (african_nations.cpp, thiscall, ret 0x4): código de expectativa de uma seleção numa competição sem regra própria: 0 (só a palavra baixa); lido nas expectativas da temporada da seleção principal;
- `comp_get_qualification_status_change()` = 0x4011d0 (african_nations.cpp, thiscall, ret 0x4): nota do técnico de uma seleção numa competição sem regra própria: 0, sem mudança (no byte baixo); lida na avaliação da seleção (confiança −250) e nas telas;
- `league_get_fixed_draw_slot()` = 0x4011e0 (african_nations.cpp, thiscall, ret 0x4): casa fixa de um clube no sorteio da tabela numa liga sem regra própria: nenhuma (−1 no byte baixo); só lida no sorteio de uma liga com a marca das casas fixas, e essas ligas a substituem;
- `shared_noop_ret8()` = 0x4011f0 (african_nations.cpp, thiscall, ret 0x8): corpo vazio que descarta dois argumentos: a gravação da casa fixa no sorteio das ligas sem regra própria e um método da entidade disciplinar base;
- `shared_return_true()` = 0x404480 (arg_prm.cpp, thiscall, ret 0): corpo compartilhado que devolve 1: o país-sede (Eurocopa, Olimpíadas, Copa do Mundo) e o acesso automático e o rebaixamento de ligas da Argentina, Alemanha, Espanha, Suécia e Turquia;
- `comp_get_table_layout_type()` = 0x48e180 (comp.cpp, thiscall, ret 0): leiaute padrão da tabela de uma competição: 2 (no byte baixo); lido pelas telas do histórico da competição (a aba dos campeões e as colunas);
- `aus_nsl_get_table_layout_type()` = 0x4110b0 (aus_nsl.cpp, thiscall, ret 0): leiaute da tabela da NSL australiana, das Olimpíadas e da Copa do Mundo: 3 (no byte baixo), outras colunas nas telas do histórico;
- `comp_shared_return_zero()` = 0x48ce70 (comp.cpp, thiscall, ret 0): corpo compartilhado que devolve 0: o teste de reinício de temporada que a passagem de temporada do jogo pede a toda competição (diferente de 0: a competição é pulada) e o teste de cada uniforme na escolha do uniforme;
- `date_get_day()` = 0x450a70 (club_records.cpp, thiscall, ret 0): devolve o dia do ano da data (0 = 1º de janeiro), a palavra em +0 da Date de 8 bytes; só ax (quem chama usa como short);
- `date_get_year()` = 0x450a80 (club_records.cpp, thiscall, ret 0): devolve o ano da data, a palavra em +2 da Date de 8 bytes; só ax;
- `shared_noop_ret0_5a8f60()` = 0x5a8f60 (Fine.cpp, cdecl/thiscall sem argumentos na pilha, ret 0): não faz nada: o corpo vazio compartilhado de muitos métodos virtuais, destrutores vazios e chamadas diretas;
- `sco_first_advance_stage()` = 0x7ef270 (comp/leagues/sco_first.cpp, thiscall, ret 0): a Primeira Divisão passa para a fase do play-off só quando a Premier Division terminou: as posições e situações da Premier são fechadas, a fase atual sobe uma e, ao chegar à fase 0, monta o grupo do play-off de três; passada a última fase, a caixa de erro. Só há fase extra na temporada de 1999: com o jogo começando em 2001, não roda;
- `sco_first_create_playoff_group()` = 0x7ef340 (comp/leagues/sco_first.cpp, thiscall, ret 0): o play-off de acesso de 1999 é um grupo de três: os dois clubes da Primeira Divisão nas vagas do play-off (situação 1) e o clube da Premier com situação 2, turno único, 3 pontos por vitória e 1 por empate, desempate por saldo, gols marcados e confronto direto; sem exatamente dois clubes da Primeira, a caixa de erro (a lista fica alocada);
- `contract_get_playing_time_mood()` = 0x5d5a30 (game.cpp, thiscall): O humor do contrato pelo tempo de jogo (+0x3d, byte com sinal).;
- `contract_get_rotation_complaints()` = 0x5d5a40 (game.cpp, thiscall): O byte das queixas de rodízio do contrato (+0x3e).;
- `contract_get_status_flags()` = 0x5d5a50 (game.cpp, thiscall): Os bits de queixa e de transferência do contrato (+0x45, a palavra dupla inteira).;

**Como foi comparada:** comparação de verdade em cada rotina (o original e o Rust a partir do mesmo estado, com as regiões que a rotina toca).

**Resultado** (`cadeia.txt`):
- **Mutações (3):** 3 acusadas.
- **Jogo real comparando até 2002-01-01:** 0 divergências (4f2c4c8a).
- **Carreiras Rust ×2 e original até 2002-06-01:** Rust ×2 cccd8d2b, original 8f8bcc0e (registrada; não barra a leva desde 31/10/2026). Detector de lixo: igual.

**Refazer**, sobre o commit da 384ª:
1. `python integrar.py`
2. `cargo build --release` e copiar a DLL para `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 385`
