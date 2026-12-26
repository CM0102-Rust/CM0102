# Erros do porte achados na leitura de 26/12/2026

*English version: [ERROS_DO_PORTE.en.md](ERROS_DO_PORTE.en.md)*

Aqui ficam os erros nossos, não os do original (esses estão em [DEFEITOS_DO_ORIGINAL.md](DEFEITOS_DO_ORIGINAL.md)). Todos estavam no porte desde que a rotina foi escrita, valem para todas as versões até a 2.0.5 e foram consertados na 2.0.6.

## Por que nenhum teste os viu

As carreiras que provam o porte jogam sozinhas, sem ninguém clicar. O comparador de muitas rotinas roda só a original, porque elas não podem rodar duas vezes. O `emular_rotinas.py`, que põe a nossa rotina ao lado do código de máquina, trata como iguais dois endereços da pilha: não olhava o que há dentro de um registro local entregue a outra rotina. O que o técnico faz com a mão ficava fora dos três.

## O que se fez

1. `registros_na_pilha.py` lista, no exe original, cada guarda num registro da pilha feita com argumentos de uma chamada já empilhados, com o deslocamento verdadeiro. Foi assim que nasceu o primeiro erro da lista abaixo: 1.110 rotinas têm esse desenho.
2. `emular_rotinas.py --records` roda de verdade quem recebe um registro da pilha, e compara também a memória que o jogo aloca.
3. As rotinas que nenhuma comparação julgou, e os ramos que nenhum teste percorreu, foram lidos contra o código de máquina: 2.098 rotinas ao todo, 232 numa primeira leva e o resto por assunto (olheiros, mercado, contratos, cargos, imprensa, telas, táticas, arquivos, som, motor da partida, regras, ligas e copas). Cada diferença passou por um segundo leitor, que tentou derrubá-la, e muitas foram provadas rodando os bytes do original num emulador.

## O que mudava o jogo

| Rotina | O que estava errado | O que o jogador via |
|---|---|---|
| `player_search_build_scout_targets` (0x7b0050) e `player_search_report_on_player` (0x7b62a0) | a data padrão era gravada depois da `fill_staff_name_ref`, por cima da data de nascimento, e a `purge_invalid_results` tirava da lista quem não batia | o olheiro com tarefa (jovens, país, região, clube) nunca trazia ninguém |
| `sound_player_load_wav` (0x84cd10) | o alinhamento do bloco ia sempre 1; é o do arquivo (+0x20 do cabeçalho) | nenhum som tocava: o Windows recusa um som de 16 bits assim |
| `apply_for_job` (0x69ca00) | o candidato ia para +0xa (quem deixou o cargo) e não para +6 (o escolhido) | pedir o cargo de um clube nunca virava convite |
| `read_events_cfg` (0x6d9e50) | só 7 das 8 opções de cada evento eram lidas; a oitava é a "No Rollback" | na partida assistida, lances velhos continuavam saindo depois do apito, da troca ou da lesão |
| `call_up_replacement` (0x775f90) | o teste "a seleção é de um humano?" estava ao contrário | o técnico da seleção principal perdia um convocado para a sub-21 ou a B; nas do computador o jogador certo era pulado |
| `award_screen_draw_team_award` (0x415f60) | o ano era o do começo da temporada, e o intervalo saía dele de novo | a seleção da temporada aparecia com um ano a menos |
| `transfer_offer_restructure_fee_into_clauses` (0x8e8330) | a reputação era dividida por 1000; é por 500 | só muda a oferta de clubes de reputação 0 a 23 |
| `display_animate_widgets` (0x569610) | o texto que pisca era comparado com o texto já girado | com o texto piscando ligado, um aviso vazio era redesenhado a cada segundo |
| `handle_club_screen_action` (0x482d10) | as cores do uniforme iam trocadas na caixa do amistoso | a caixa saía com o texto e o fundo trocados |

## O que não chegava a aparecer

Três registros locais menores do que o que se escreve neles: a referência de nome da notícia do prêmio (0x414420, 16 bytes para 24), a entrada do Hall da Fama (0x825d10, 0x70 para 0x78) e os nomes da troca na confirmação de uma transferência (0x8f2ec0, 400 para 1000). Dois argumentos trocados na frase da data do sorteio (0x491380), que nenhuma tradução usa. O parágrafo do ponto fraco no relatório de um clube (0x7be670), num caminho que não acontece. A notícia de um contrato oferecido (0x8d3520) escolhia a frase da janela pelo campo errado; a rotina que a posta preenche o campo certo depois de mandar a notícia, e a frase sai igual. A busca de arquivos deixada aberta com um `quick_start.cfg` de pastas (0x81bd70). As eliminatórias europeias que o jogo traz prontas (0x91b760), numa base sem uma das 50 nações delas: a que falta fica de fora do grupo, e aqui entrava um endereço qualquer no lugar. E dois casos que só acontecem com a memória esgotada: a caixa de erro do contêiner do save, que recebia um argumento de quatro (0x9326e0), e a leitura dos arquivos do save, que respondia que deu certo sem ter lido (0x933320).

## As provas

- Olheiros: na carreira de um técnico do Peterborough, em 25/07/2001, o olheiro mandado procurar jovens tinha oito nomes na lista em 31/07/2001.
- Som: ligar o som nas Configurações carrega o arquivo ("wav loaded" no `ddraw.log`), o que nunca tinha acontecido. `CM_SILENT=1` toca sem volume, para os testes.
- Pedir o cargo: provado numa versão de trabalho com os mesmos consertos: o técnico sem clube pediu um cargo vago, recebeu o convite e assumiu.
- As carreiras de referência (a Inglaterra e as oito ligas, até 01/07/2002) seguem com os números da 2.0.5: nada disso roda numa carreira sem técnico.
