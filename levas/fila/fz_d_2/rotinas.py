# The program's entry and the Windows message pump (main.cpp; reader fz_d, 10/12/2026). FOR THE STANDALONE EXE: no
# routine is detoured (ROTINAS is empty; both in NAO_DESVIAR below), the code enters the motor as plain functions
# (#[allow(dead_code)]), with no comparer and no mutation (see NAO_DESVIAR.txt and SEM_MUTACAO.txt). Uses game_run
# of fz_d_1 (INTEGRAR_ANTES).
# - 0x68d370 WinMain stdcall(instance, previous, command line, show) ret 0x10 -> eax 0 / -1 (432 bytes, rets at
#   0x68d4da and 0x68d51b). sub esp, 0x310 (6 bytes). Called once by the CRT start-up (0x947adc). The whole game runs
#   inside it. In cm0102-1080.exe 0x68d3de..0x68d455 differ (the portable copy's own folder lookup, then nops).
#   IAT: CreateMutexA [0x967080] (0, 0, name); GetLastError [0x9670e8] (0xb7); RegOpenKeyExA [0x967000] (HKLM, key,
#   0, 0xf003f, &key); RegQueryValueExA [0x967004] (key, "Location", 0, &type = 1, buf 0x104, &size = 0x104); CloseHandle
#   [0x9670ec]. gui_show_message_box 0x5e8290 cdecl(title, text, 0); exit 0x945934 (-1); set_software_cursor_flag
#   0x5e8280 cdecl(1); _chdir 0x953344 cdecl(buf); sprintf 0x944c9f into 0xde1f64; game_init_from_command_line
#   0x5cc6d0 cdecl(command line); the main.cpp "Error" box at line 0xd6 (_splitpath 0x944cff, version 0x90d130,
#   sprintf "v%s %s.%s %d" into 0xae24d0, box, [0xb67a34] = 0: the shared show_error_box); game_run 0x5cc6b0;
#   pump 0x68d520; game_fatal_cleanup 0x5cc7d0.
# - 0x68d520 pump_messages cdecl() (272 bytes; ret at 0x68d5b6; the WM_QUIT path ends in exit). mov eax, [0xb67a3c];
#   sub esp, 0x21c (11 bytes). Called by 14 sites (the day loop, the run to the start date, screens, waits). IAT:
#   PeekMessageA [0x9671f0] (&msg, 0, 0, 0, 0), GetMessageA [0x9671e4], TranslateMessage [0x9671e0],
#   DispatchMessageA [0x9671dc]; on WM_QUIT the box at line 0x114, game_fatal_cleanup, exit(msg.wParam); clock 0x947299
#   into 0xb67a08. Same bytes in cm0102-1080.exe.
# The copies call the Windows functions through the game's import table, as the original does (the DLL's import hooks
# stay in the way).
# Defects of the original (kept): the registry key is never closed and the value's type is not checked.
SAVE = False
ROTINAS = []
NAO_DESVIAR = [('win_main', 0x68d370, [0x81, 0xec, 0x10, 0x03, 0x00, 0x00]),
               ('pump_messages', 0x68d520, [0xa1, 0x3c, 0x7a, 0xb6, 0x00, 0x81, 0xec, 0x1c, 0x02, 0x00, 0x00])]
_F = 'main.cpp'
DOCS = ('a entrada do programa e a bomba de mensagens do Windows (só para o exe independente)',
        "the program's entry and the Windows message pump (standalone exe only)",
        [('win_main', 'WinMain', '0x68d370', _F, 'stdcall, ret 0x10',
          'o programa: guarda a instância; cria o mutex com nome e, se ele já existia, mostra "Already Running" e sai; liga o cursor por software; entra na pasta do valor "Location" do registro (HKLM\\Software\\Sports Interactive Ltd\\Championship Manager 01-02), anotando a troca ou a falha no texto de fundo; lê a linha de comando (falha: a caixa de erro da linha 0xd6 e −1); roda o jogo, faz a limpeza, fecha o mutex e devolve 0. Não é desviada (o jogo inteiro roda dentro dela); a cópia é para o exe independente',
          'the program: keeps the instance; creates the named mutex and, when it already existed, shows "Already Running" and exits; turns the software cursor on; changes to the folder of the registry value "Location" (HKLM\\Software\\Sports Interactive Ltd\\Championship Manager 01-02), noting the change or the failure in the background text; reads the command line (failure: the error box of line 0xd6 and −1); runs the game, cleans up, closes the mutex and returns 0. Not detoured (the whole game runs inside it); the copy is for the standalone exe'),
         ('pump_messages', 'pump_messages', '0x68d520', _F, 'cdecl',
          'a bomba de mensagens das esperas do jogo: a contagem da tecla de rolagem desce 1 e, ao chegar a 0, solta o botão do mouse; entrega cada mensagem que estiver na fila (WM_QUIT: a caixa de erro da linha 0x114, a limpeza e a saída com o wParam); guarda o relógio. Não é desviada (as mensagens não se consomem duas vezes, e na simulação o relógio é contado por rotina chamadora do exe); a cópia é para o exe independente',
          "the message pump of the game's waits: the scroll key countdown drops by 1 and, on reaching 0, releases the mouse button; dispatches every message in the queue (WM_QUIT: the error box of line 0x114, the clean-up and the exit with the wParam); stores the clock. Not detoured (messages cannot be taken twice, and in the simulation the clock is counted per calling routine of the exe); the copy is for the standalone exe")])
CAMPOS = []
INTERESSA = []
