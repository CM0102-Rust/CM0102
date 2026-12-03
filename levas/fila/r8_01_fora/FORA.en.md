*[Versão em português](FORA.md).*

# r8_01: what was left out of the queue (02/12/2026)

Survey of 02/12/2026: the map functions (without the compiler library) that have no `Prologue` in the motor, are in no queue item and had no reason written in another `FORA.md`. Each checked in the `cm0102.exe` disassembly (capstone, first instructions). None becomes an item. What remains portable outside the queue is the 8 languages of the grammar modifier (see `r7_01_1/FORA.md`), in progress.

## ret (30)

Empty atexit destructor: a lone `ret` (1 byte). A 5-byte detour does not fit and there is nothing to port.

| Address | Map name | Instructions |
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

Empty or constant base body (a vtable slot): `xor`/`mov` and `ret N`, 3 to 6 bytes. Same decision as sx19_14 and rx15_3.

| Address | Map name | Instructions |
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

CRT static initializer (`mov ecx, global; call constructor; push destructor; call 0x94627a` atexit). Runs once at the exe CRT start, before the DLL; it cannot run twice to compare. Same decision as cx04 and r7_09.

| Address | Map name | Instructions |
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

Static atexit destructor: `mov ecx, global; jmp destructor` (the destructor is already Rust or CRT). Only runs at program exit.

| Address | Map name | Instructions |
|---|---|---|
| 0x7fc370 | `screen_manager_static_destroy` | `mov ecx, 0xb74450; jmp 0x7fc530` |
| 0x84c500 | `simulated_stats_atexit_static_match_reco` | `mov ecx, 0xdd7168; jmp 0x453bc0` |

## getter (3)

Field reader of 4 to 7 bytes (`mov al/eax, [ecx+N]; ret`): too short for a 5-byte detour over a whole prologue; the Rust callers read the field by name.

| Address | Map name | Instructions |
|---|---|---|
| 0x5d5a30 | `contract_get_playing_time_mood` | `mov al, byte ptr [ecx + 0x3d]; ret` |
| 0x5d5a40 | `contract_get_rotation_complaints` | `mov al, byte ptr [ecx + 0x3e]; ret` |
| 0x5d5a50 | `contract_get_status_flags` | `mov eax, dword ptr [ecx + 0x45]; ret` |

## falsa (1)

False map entry: it falls in the middle of an instruction (`sbb eax, ...` read from inside another).

| Address | Map name | Instructions |
|---|---|---|
| 0x4a2070 | `comp_rating_record_assign_false_entry` | `sbb eax, 0x661d4689; mov ecx, dword ptr [edi + 0x21]; mov word ptr [esi + 0x21], cx; mov e` |

## pad (1)

Padding (`nop`) between routines, not a function.

| Address | Map name | Instructions |
|---|---|---|
| 0x646e6f | `ita_ser_b_nop_pad_646e6f` | `nop` |

## pump (1)

The Windows message pump (PeekMessage/TranslateMessage/DispatchMessage, counter 0xb67a3c), called in long waits (`exe::pump_messages`). It has no effect on the simulation: no mutation would be caught by the career or the comparison, and messages cannot be consumed twice to compare. It goes into the independent exe, with the `cm0102-base` window layer (`apresentacao.rs`).

| Address | Map name | Instructions |
|---|---|---|
| 0x68d520 | `pump_messages` | `mov eax, dword ptr [0xb67a3c]; sub esp, 0x21c; test eax, eax; je 0x68d541; dec eax; mov dw` |
