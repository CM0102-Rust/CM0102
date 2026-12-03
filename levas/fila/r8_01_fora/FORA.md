*[English version](FORA.en.md).*

# r8_01: o que sobrou fora da fila (02/12/2026)

Levantamento de 02/12/2026: as funções do mapa (sem a biblioteca do compilador) que não têm `Prologue` no motor nem estão num item da fila e não tinham motivo escrito noutro `FORA.md`. Cada uma conferida na desmontagem do `cm0102.exe` (capstone, primeiras instruções). Nenhuma vira item. O que resta portável fora da fila são as 8 línguas do modificador de gramática (ver `r7_01_1/FORA.md`), em andamento.

## ret (30)

Destrutor de atexit vazio: só `ret` (1 byte). Não cabe um desvio de 5 bytes e não há o que portar.

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x54c760 | `atexit_destroy_add_days_result` | `ret` |
| 0x54c8d0 | `atexit_destroy_add_weeks_result` | `ret` |
| 0x54caa0 | `atexit_destroy_sub_days_result` | `ret` |
| 0x54cc20 | `atexit_destroy_sub_weeks_result` | `ret` |
| 0x54cda0 | `atexit_destroy_difference_result` | `ret` |
| 0x54cf60 | `atexit_destroy_days_since_result` | `ret` |
| 0x4c6d60 | `contract_manager_static_date_ae1048_dtor` | `ret` |
| 0x4c6d90 | `contract_manager_static_date_ae1030_dtor` | `ret` |
| 0x4c6dc0 | `contract_manager_static_date_ae1058_dtor` | `ret` |
| 0x4c6df0 | `contract_manager_static_date_ae1010_dtor` | `ret` |
| 0x4c6e20 | `contract_manager_static_date_ae1060_dtor` | `ret` |
| 0x4c6e50 | `contract_manager_static_date_ae1040_dtor` | `ret` |
| 0x4c6e80 | `contract_manager_static_date_ae1090_dtor` | `ret` |
| 0x4c6eb0 | `contract_manager_static_date_ae1068_dtor` | `ret` |
| 0x4c6ee0 | `contract_manager_static_date_ae1008_dtor` | `ret` |
| 0x4c6f10 | `contract_manager_static_date_ae1020_dtor` | `ret` |
| 0x4c6f40 | `contract_manager_static_date_ae1070_dtor` | `ret` |
| 0x4c6f70 | `contract_manager_static_date_ae1018_dtor` | `ret` |
| 0x4c6fa0 | `contract_manager_static_date_ae1038_dtor` | `ret` |
| 0x4c6fd0 | `contract_manager_static_date_ae1028_dtor` | `ret` |
| 0x4c7000 | `contract_manager_static_date_ae1078_dtor` | `ret` |
| 0x4c7030 | `contract_manager_static_date_ae1088_dtor` | `ret` |
| 0x5cc670 | `game_date_static_dtor` | `ret` |
| 0x5cc6a0 | `last_processed_date_static_dtor` | `ret` |
| 0x5d5f10 | `season_update_static_date_dtor` | `ret` |
| 0x62ce00 | `injury_atexit_static_date_3` | `ret` |
| 0x62ce10 | `injury_atexit_static_date_2` | `ret` |
| 0x62ce20 | `injury_atexit_static_date_1` | `ret` |
| 0x84c7e0 | `crt_atexit_noop_84c7e0` | `ret` |
| 0x85e400 | `staff_contracts_destroy_static_date` | `ret` |

## stub (17)

Corpo vazio ou constante da base (vaga de vtable): `xor`/`mov` e `ret N`, 3 a 6 bytes. Mesma decisão do sx19_14 e do rx15_3.

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x4011c0 | `Comp::get_qualification_status` | `xor ax, ax; ret 4` |
| 0x4011d0 | `Comp::get_qualification_status_change` | `xor al, al; ret 4` |
| 0x4011e0 | `League::get_fixed_draw_slot` | `or al, 0xff; ret 4` |
| 0x4011f0 | `shared_noop_ret8` | `ret 8` |
| 0x48c5f0 | `Comp::get_match_importance` | `mov al, 0x14; ret 0xc` |
| 0x48c690 | `Comp::add_result` | `mov eax, 1; ret 8` |
| 0x48c6a0 | `Comp::create_schedule` | `xor eax, eax; ret 0x10` |
| 0x48c6b0 | `Comp::announce_team_status` | `xor eax, eax; ret 0x14` |
| 0x48c6c0 | `Comp::update_staff_records_for_status` | `xor eax, eax; ret 0x18` |
| 0x48ce60 | `Comp::check_complete` | `xor al, al; ret 8` |
| 0x48ce80 | `Comp::update_for_date` | `mov al, 1; ret 8` |
| 0x48ceb0 | `shared_return_zero_ret4` | `xor eax, eax; ret 4` |
| 0x48e180 | `Comp::get_table_layout_type` | `mov al, 2; ret` |
| 0x5839d0 | `shared_return_zero_ret8` | `xor eax, eax; ret 8` |
| 0x5b9420 | `stub_return_zero_ret8` | `xor al, al; ret 8` |
| 0x5b9430 | `stub_return_zero_ret4` | `xor eax, eax; ret 4` |
| 0x5c6b60 | `Friendly::add_result` | `xor eax, eax; ret 8` |

## init (16)

Inicializador estático da CRT (`mov ecx, global; call construtor; push destrutor; call 0x94627a` atexit). Roda uma vez, na partida da CRT do exe, antes da DLL; não pode rodar duas vezes para comparar. Mesma decisão do cx04 e do r7_09.

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x4c6d70 | `contract_manager_static_date_ae1030_init` | `mov ecx, 0xae1030; call 0x54a110; push 0x4c6d90; call 0x94627a; pop ecx; ret` |
| 0x4c6da0 | `contract_manager_static_date_ae1058_init` | `mov ecx, 0xae1058; call 0x54a110; push 0x4c6dc0; call 0x94627a; pop ecx; ret` |
| 0x4c6dd0 | `contract_manager_static_date_ae1010_init` | `mov ecx, 0xae1010; call 0x54a110; push 0x4c6df0; call 0x94627a; pop ecx; ret` |
| 0x4c6e00 | `contract_manager_static_date_ae1060_init` | `mov ecx, 0xae1060; call 0x54a110; push 0x4c6e20; call 0x94627a; pop ecx; ret` |
| 0x4c6e30 | `contract_manager_static_date_ae1040_init` | `mov ecx, 0xae1040; call 0x54a110; push 0x4c6e50; call 0x94627a; pop ecx; ret` |
| 0x4c6e60 | `contract_manager_static_date_ae1090_init` | `mov ecx, 0xae1090; call 0x54a110; push 0x4c6e80; call 0x94627a; pop ecx; ret` |
| 0x4c6e90 | `contract_manager_static_date_ae1068_init` | `mov ecx, 0xae1068; call 0x54a110; push 0x4c6eb0; call 0x94627a; pop ecx; ret` |
| 0x4c6ec0 | `contract_manager_static_date_ae1008_init` | `mov ecx, 0xae1008; call 0x54a110; push 0x4c6ee0; call 0x94627a; pop ecx; ret` |
| 0x4c6ef0 | `contract_manager_static_date_ae1020_init` | `mov ecx, 0xae1020; call 0x54a110; push 0x4c6f10; call 0x94627a; pop ecx; ret` |
| 0x4c6f20 | `contract_manager_static_date_ae1070_init` | `mov ecx, 0xae1070; call 0x54a110; push 0x4c6f40; call 0x94627a; pop ecx; ret` |
| 0x4c6f50 | `contract_manager_static_date_ae1018_init` | `mov ecx, 0xae1018; call 0x54a110; push 0x4c6f70; call 0x94627a; pop ecx; ret` |
| 0x4c6f80 | `contract_manager_static_date_ae1038_init` | `mov ecx, 0xae1038; call 0x54a110; push 0x4c6fa0; call 0x94627a; pop ecx; ret` |
| 0x4c6fb0 | `contract_manager_static_date_ae1028_init` | `mov ecx, 0xae1028; call 0x54a110; push 0x4c6fd0; call 0x94627a; pop ecx; ret` |
| 0x4c6fe0 | `contract_manager_static_date_ae1078_init` | `mov ecx, 0xae1078; call 0x54a110; push 0x4c7000; call 0x94627a; pop ecx; ret` |
| 0x4c7010 | `contract_manager_static_date_ae1088_init` | `mov ecx, 0xae1088; call 0x54a110; push 0x4c7030; call 0x94627a; pop ecx; ret` |
| 0x7fc350 | `screen_manager_static_init` | `mov ecx, 0xb74450; call 0x7fc380; push 0x7fc370; call 0x94627a; pop ecx; ret` |

## dtor_jmp (2)

Destrutor estático de atexit: `mov ecx, global; jmp destrutor` (o destrutor já é Rust ou da CRT). Só roda na saída do programa.

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x7fc370 | `screen_manager_static_destroy` | `mov ecx, 0xb74450; jmp 0x7fc530` |
| 0x84c500 | `simulated_stats_atexit_static_match_reco` | `mov ecx, 0xdd7168; jmp 0x453bc0` |

## getter (3)

Leitor de campo de 4 a 7 bytes (`mov al/eax, [ecx+N]; ret`): curto demais para um desvio de 5 bytes com o prólogo inteiro; os chamadores em Rust leem o campo pelo nome.

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x5d5a30 | `contract_get_playing_time_mood` | `mov al, byte ptr [ecx + 0x3d]; ret` |
| 0x5d5a40 | `contract_get_rotation_complaints` | `mov al, byte ptr [ecx + 0x3e]; ret` |
| 0x5d5a50 | `contract_get_status_flags` | `mov eax, dword ptr [ecx + 0x45]; ret` |

## falsa (1)

Entrada falsa do mapa: cai no meio de uma instrução (`sbb eax, ...` lido de dentro de outra).

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x4a2070 | `comp_rating_record_assign_false_entry` | `sbb eax, 0x661d4689; mov ecx, dword ptr [edi + 0x21]; mov word ptr [esi + 0x21], cx; mov e` |

## pad (1)

Enchimento (`nop`) entre rotinas, não uma função.

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x646e6f | `ita_ser_b_nop_pad_646e6f` | `nop` |

## pump (1)

A bomba de mensagens do Windows (PeekMessage/TranslateMessage/DispatchMessage, contador 0xb67a3c), chamada nas esperas longas (`exe::pump_messages`). Não tem efeito na simulação: nenhuma mutação seria acusada pela carreira nem pela comparação, e consumir mensagens duas vezes não se compara. Entra no exe independente, com a camada de janela do `cm0102-base` (`apresentacao.rs`).

| Endereço | Nome no mapa | Instruções |
|---|---|---|
| 0x68d520 | `pump_messages` | `mov eax, dword ptr [0xb67a3c]; sub esp, 0x21c; test eax, eax; je 0x68d541; dec eax; mov dw` |
