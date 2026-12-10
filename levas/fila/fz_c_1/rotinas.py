# The Scottish First Division promotion play-off group of the 1999 season (sco_first.cpp; reader fz_c, 10/12/2026).
# Both are dead code in the game as it is: the First Division has an extra stage only in the 1999 season
# (british_division_stage_count: playoff_in_1999 and year 0x7cf), so with the game starting in 2001 League::update_for_date
# never calls the virtual ADVANCE_STAGE of ScoFirst (0 calls in docs/cobertura_mundo.txt). No LIGAS: no career reaches
# them; see SEM_MUTACAO.txt.
# Conventions checked in the disassembly:
# - 0x7ef270 ScoFirst::advance_stage thiscall(this) ret 0 (vtable slot 0x28, plain ret; 0x200 bytes of locals only for
#   the error box): +0x30 >= +0x2c - 1 (signed): box of sco_first.cpp (0xa7ade4) line 0x2b0; else the Premier
#   ([[0xadadfc] + 4 * [0x9cf5dc]]) virtual +0x10 (push 1; push 0 -> (0, 1); test al) and, when complete, its virtual
#   +0x94, then +0x30 + 1 (re-read) and, at 0, call 0x7ef340 with ecx = this. Prologue sub esp, 0x200 (6 bytes).
# - 0x7ef340 ScoFirst::create_playoff_group thiscall(this) ret 0 (only called by 0x7ef32b): malloc 0x944e46(0xc) cdecl
#   (box line 0x2de); the rows of +0xb1 (0x3b bytes) with +0x37 == 1 into the list (box line 0x2ed when +0x3e <= 0 or
#   the count != 2, the list leaked); the first Premier row (League::get_table_row 0x6826d0, thiscall(i) ret 4) with
#   +0x37 == 2 into list[2] (none: return, the list leaked); virtual +0x3c (0, &rounds, &label, 0); operator new
#   0x944cf1(0xee); League_Stage::League_Stage 0x68b100 (this, 3, list, 1, [+4], table, rounds, 3, 1, 5, &{1,2,4,0},
#   &{2,0,0,0}, year +0x40, 0, label, 0x14, 1, 0, 0x22, -1, 0, 2; ret 0x58); [[+0xc]] = stage; free 0x9452ca of the
#   list and the table; [[+0xc]] == 0: box line 0x30e. Prologue push -1; push 0x960b9e (7 bytes, SEH frame).
# Same bytes in cm0102-1080.exe (0x7ef270..0x7ef5d0 whole, MD5 equal).
# Uses comp_object_of_key and bra_nat_first_call_virtual_no_args (bra_nat_first.rs), LeagueStageCtorFn
# (bra_nat_third.rs), show_error_at: all published.
# Comparers: only the original; advance_stage checks the current stage same or one more; the play-off group checks a
# 3-club stage in slot 0 when the plan finds the three clubs.
SAVE = False
ROTINAS = [('sco_first_advance_stage', 0x7ef270, [0x81, 0xec, 0x00, 0x02, 0x00, 0x00]),
           ('sco_first_create_playoff_group', 0x7ef340, [0x6a, 0xff, 0x68, 0x9e, 0x0b, 0x96, 0x00])]
_F = 'comp/leagues/sco_first.cpp'
DOCS = ('o grupo do play-off de acesso da Primeira Divisão escocesa (temporada de 1999)',
        'the Scottish First Division promotion play-off group (1999 season)',
        [('sco_first_advance_stage', 'ScoFirst::advance_stage', '0x7ef270', _F, 'thiscall, ret 0',
          'a Primeira Divisão passa para a fase do play-off só quando a Premier Division terminou: as posições e situações da Premier são fechadas, a fase atual sobe uma e, ao chegar à fase 0, monta o grupo do play-off de três; passada a última fase, a caixa de erro. Só há fase extra na temporada de 1999: com o jogo começando em 2001, não roda',
          'the First Division moves to the play-off stage only once the Premier Division is complete: the Premier positions and statuses are settled, the current stage goes up by one and, on reaching stage 0, the three-club play-off group is built; past the last stage, the error box. There is an extra stage only in the 1999 season: with the game starting in 2001 it never runs'),
         ('sco_first_create_playoff_group', 'ScoFirst::create_playoff_group', '0x7ef340', _F, 'thiscall, ret 0',
          'o play-off de acesso de 1999 é um grupo de três: os dois clubes da Primeira Divisão nas vagas do play-off (situação 1) e o clube da Premier com situação 2, turno único, 3 pontos por vitória e 1 por empate, desempate por saldo, gols marcados e confronto direto; sem exatamente dois clubes da Primeira, a caixa de erro (a lista fica alocada)',
          'the 1999 promotion play-off is a group of three: the two First Division clubs in the play-off places (status 1) and the Premier club with status 2, one leg, 3 points for a win and 1 for a draw, tie-breaks goal difference, goals scored and head-to-head; without exactly two First Division clubs, the error box (the list stays allocated)')])
CAMPOS = []
INTERESSA = []
