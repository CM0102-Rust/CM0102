# The game's entry and its day loop (game.cpp; reader fz_d, 10/12/2026). FOR THE STANDALONE EXE: no routine is
# detoured (ROTINAS is empty; the two are in NAO_DESVIAR below, with the first bytes for the record), the code enters
# the motor as plain functions (#[allow(dead_code)]), with no comparer and no mutation (see NAO_DESVIAR.txt and
# SEM_MUTACAO.txt).
# - 0x5cc6b0 game_run cdecl() -> eax 0 (32 bytes; 0x5cc6c1 ret). push 0; call 0x90d0a0 (utils_seed_random, cdecl,
#   add esp 4); call 0x5cccd0; xor eax, eax; ret. Called only by WinMain (0x68d4dd and 0x68d4eb). The prologue
#   holds a relative call in its first 7 bytes: a 5-byte detour cannot move it. Same bytes in cm0102-1080.exe.
# - 0x5cccd0 game_main_day_loop cdecl() (4368 bytes, 0x5cccd0..0x5cdde0; the only ret at 0x5cd0e2, when the front end
#   0x81b890 answers 0; otherwise it never returns). push ebp; mov ebp, esp; and esp, -8; push -1; push 0x95a443;
#   mov eax, fs:[0] (SEH frame for the local LLIST). Called only by game_run (0x5cc6ba). Same bytes in cm0102-1080.exe.
#   Calls checked at the sites (all thiscall with ecx = the global object unless said): Date::Date 0x54a110 (local);
#   pump 0x68d520; utils_build_file_path 0x90bde0 cdecl(SI_DATA|CM3_SOUNDS, name); gui_load_rgn_picture 0x5e40d0
#   cdecl(path, 0); utils_random 0x90cfc0 cdecl(n); SoundPlayer play_file 0x84cbc0 (2, path, 0) -> al,
#   is_slot_playing 0x84cc80 (slot dword: high bytes stack residue), stop_all 0x84cb10; gui_restore_screen_image
#   0x5e3fd0 cdecl(x, y, img); graphics_fade_rect 0x5e30e0 cdecl(x, y, right, bottom, 70 | -50); gui_free_image
#   0x5e42b0 cdecl; utils_get_time_ms 0x90c510 (jmp clock); setup_run_front_end 0x81b890 cdecl; free_game_data
#   0x82ff40 cdecl(1); Date::operator= 0x417c10 (this, &scratch, src); LLIST 0x68d020 / get_next 0x68d1b0 /
#   add_tail 0x68d0d0 (comp record ptr, 4) / ~LLIST 0x68d040; League::send_fixture_list_news 0x683ee0 (comp, 0);
#   FIXTURE_MANAGER::set_year 0x5aa2d0 (ax); setup_open_manager_status_screen 0x81fea0 cdecl; ScreenManager::monitor
#   0x7fc7e0 (0xb74450); operator new 0x944cf1 (0x38); MATCH_DAY set_up_the_day 0x6b3c10 (date, slice byte),
#   pick_day_match 0x6b42a0 (twice), play_the_day 0x6b4360, end_day 0x6b4190; comp vtable +0x14 (date, 0);
#   staff records 0x86dda0 (date); database_get_staff_age 0x53ab90 cdecl(staff, date) -> al (movsx into +0x18);
#   TRANSFER_MANAGER daily 0x8c5880 (date, slice); CONTRACT_MANAGER daily 0x4c7ac0 (date, slice, 1); Notes 0x795360;
#   Date::get_weekday 0x54a3f0 (ax == 1); database_is_national_team 0x53b900 cdecl; Comp_Stats::find_club_entry
#   0x4a4850 (club); _ftol 0x945640; pow 0x945ff0 (st1 ^ st0, 1.5); comp vtable +0x98 (HAS_AUTOMATIC_PROMOTION, no
#   args); CONTRACT_MANAGER::get_contract 0x4cf5a0 (person) (the second lookup stored in 0xae1080);
#   STAFF_CONTRACT::get_flags 0x8676f0; Date::days_since 0x54cdb0 (lo, hi); staff_is_favoured_by 0x547810 cdecl(p,
#   manager); apply_event_flags 0x867700 (0x10000000, 0); clear_grievances 0x8674e0 (0x10000000);
#   MANAGER_MANAGER::adjust_board_confidence 0x5cdde0 (club, -5); the third slice's 33 daily calls in the order of
#   game_day_world_slice (all already Rust; called directly); Date::operator> 0x456740, Date::sub_days 0x54c8e0 (25),
#   Date::operator== 0x4a7f20, news 0x58a890 cdecl(1|0); Club_Records 0x448e30; Scout 0x7f8750; game_run_human_turn
#   0x5cde40 cdecl(&local date) -> al; Date::add_days 0x54c5b0 (1); Shortlist_Manager count_slots_with_bids 0x844540
#   (club, -1) -> al, update_club_shortlist 0x83a730 (club), make_club_bids 0x84a020 (club); Media 0x754a30, 0x757c70;
#   Date::get_long_date_string 0x54ba20 (0xde1f64, 2000, slice); ScreenManager::send_network_status_message 0x802f80
#   (0xde1f64, -1, 0, -1).
# - The routines already in Rust are called directly (they are the copies); the exe's helpers through exe::.
# Defects of the original (kept): a picture that fails to load leaks the ones already loaded; gui_free_image(0) on the
# abort paths; the club unrest pass carries the winning and losing runs of the previous qualifying club (see the header
# of game_weekly_club_unrest); the slot of is_slot_playing pushed with stack residue in its high bytes (the copy passes
# the byte).
SAVE = False
ROTINAS = []
NAO_DESVIAR = [('game_run', 0x5cc6b0, [0x6a, 0x00, 0xe8, 0xe9, 0x09, 0x34, 0x00]),
               ('game_main_day_loop', 0x5cccd0, [0x55, 0x8b, 0xec, 0x83, 0xe4, 0xf8])]
_F = 'game.cpp'
DOCS = ('a entrada do jogo e o laço dos dias (só para o exe independente)',
        "the game's entry and its day loop (standalone exe only)",
        [('game_run', 'game_run', '0x5cc6b0', _F, 'cdecl',
          'o jogo inteiro: semeia o gerador de números aleatórios com 0, roda o laço dos dias e devolve 0. Não é desviada (o começo tem uma chamada relativa e ela fica na pilha o jogo todo); a cópia é para o exe independente',
          'the whole game: seeds the random generator with 0, runs the day loop and returns 0. Not detoured (its start holds a relative call and it stays on the stack for the whole game); the copy is for the standalone exe'),
         ('game_main_day_loop', 'game_main_day_loop', '0x5cccd0', _F, 'cdecl',
          'a abertura (logo, eidos ou savechip em 1 de 20 vezes, kio; intro1.wav até o fim e intro2.wav durante o logo; um clique pula), o menu inicial (sem jogo, libera os dados e volta) e depois o jogo, fatia após fatia do dia, para sempre: o ano das partidas, as telas pendentes dos técnicos humanos, o dia de jogos da fatia (montado, escolhido, jogado, as competições, os registros, encerrado), e, se a data e a fatia ainda não foram processadas, as idades, as transferências e os contratos, na terceira fatia o dia do mundo (lembretes; às segundas a reputação dos clubes pela posição na liga, com f = 400 − jogos × 300 / (2n − 2), no mínimo 100, e reputação × (1 + (posição final − atual) / (n × f)); a cada 7 dias o humor da diretoria pela posição e os jogadores insatisfeitos, o pedido para sair e a confiança da diretoria −5; o clima, lesões, disciplina, UEFA, prêmios, competições, o dia de cada pessoa e mais 25 atualizações; a cada 30 dias as listas de observação; as regras da FIFA), os recordes e os olheiros; o turno dos humanos; a fatia seguinte (depois da terceira, o dia seguinte); na primeira fatia as propostas dos clubes do computador (cada clube na ordem da reputação refaz a lista e propõe se tiver reputação acima de 6250, ou não for da divisão de baixo da liga escolhida, ou em 1 dia de cada 7); a data por extenso e as mensagens do Windows. Não é desviada (roda do começo ao fim do jogo); a cópia é para o exe independente',
          'the intro (logo, eidos or savechip one time in 20, kio; intro1.wav to the end and intro2.wav during the logo; a click skips), the front end (no game: frees the data and returns) and then the game, day slice after day slice, for ever: the fixtures year, the human managers pending screens, the slice match day (built, picked, played, the competitions, the records, ended), and, when the date and slice were not processed yet, the ages, transfers and contracts, on the third slice the world day (reminders; on Mondays the clubs reputation by league position, with f = 400 − played × 300 / (2n − 2), at least 100, and reputation × (1 + (final − current position) / (n × f)); every 7 days the board mood by position and the unsettled players, the wish to leave and the board confidence −5; weather, injuries, discipline, UEFA, awards, competitions, every person day and 25 more updates; every 30 days the shortlists position lists; the FIFA rules), the records and the scouts; the humans turn; the next slice (after the third, the next day); on the first slice the computer clubs bids (each club in reputation order redoes its shortlist and bids with a reputation above 6250, or outside the selected league lower division, or one day in 7); the long date text and the Windows messages. Not detoured (it runs from the start of the game to its end); the copy is for the standalone exe')])
CAMPOS = [('objeto HUMAN_MANAGER +8: acima de 0, o laço dos dias abre as telas de situação dos técnicos antes do dia [inferência]',
           'HUMAN_MANAGER object +8: above 0, the day loop opens the managers status screens before the day [inference]'),
          ('0xca71c9: 1 quando a abertura termina, antes do menu inicial; ninguém lê no exe [inferência]',
           '0xca71c9: 1 when the intro is over, before the front end; read nowhere in the exe [inference]')]
INTERESSA = []
