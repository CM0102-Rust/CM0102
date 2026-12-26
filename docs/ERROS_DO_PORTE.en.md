# Errors of the port found in the reading of 26 December 2026

*Versão em português: [ERROS_DO_PORTE.md](ERROS_DO_PORTE.md)*

These are our own errors, not the original's (those are in [DEFEITOS_DO_ORIGINAL.en.md](DEFEITOS_DO_ORIGINAL.en.md)). All of them had been in the port since the routine was written, every version up to 2.0.5 has them, and they were fixed in 2.0.6.

## Why no test saw them

The careers that prove the port play by themselves, with nobody clicking. The comparer of many routines runs only the original, because they cannot run twice. `emular_rotinas.py`, which puts our routine beside the machine code, takes any two addresses of the stack for the same: it did not look inside a local record handed to another routine. What a manager does by hand was left out of all three.

## What was done

1. `registros_na_pilha.py` lists, in the original exe, every store into a record on the stack made while arguments of a call are already pushed, with the true offset. That is how the first error of the list below came about: 1,110 routines are written that way.
2. `emular_rotinas.py --records` really runs whoever gets a record on the stack, and compares the memory the game allocates too.
3. The routines that no comparison judged, and the branches that no test ran, were read against the machine code: 2,098 routines in all, 232 in a first batch and the rest by subject (scouts, market, contracts, jobs, press, screens, tactics, files, sound, match engine, rules, leagues and cups). Each difference went to a second reader, who tried to knock it down, and many were proved by running the original's bytes in an emulator.

## What changed the game

| Routine | What was wrong | What the player saw |
|---|---|---|
| `player_search_build_scout_targets` (0x7b0050) and `player_search_report_on_player` (0x7b62a0) | the default date was written after `fill_staff_name_ref`, over the date of birth, and `purge_invalid_results` took out of the list whoever did not match | a scout with an assignment (youngsters, a nation, a region, a club) never found anybody |
| `sound_player_load_wav` (0x84cd10) | the block align was always 1; it is the file's (+0x20 of the header) | no sound ever played: Windows refuses a 16-bit sound like that |
| `apply_for_job` (0x69ca00) | the applicant went to +0xa (who left the job) and not to +6 (the one chosen) | applying for a club's job never led to an offer |
| `read_events_cfg` (0x6d9e50) | only 7 of the 8 options of each event were read; the eighth is "No Rollback" | in a watched match, old lines kept coming out after the whistle, a substitution or an injury |
| `call_up_replacement` (0x775f90) | the test "is it a human's national team?" was the wrong way round | the manager of the senior side lost a man he had called up to the under-21 or the B side; in the computer's sides the right player was passed over |
| `award_screen_draw_team_award` (0x415f60) | the year was the first of the season, and the span was taken off it again | the team of the season was shown one year early |
| `transfer_offer_restructure_fee_into_clauses` (0x8e8330) | the reputation was divided by 1000; it is by 500 | it only changes the bids of clubs with a reputation of 0 to 23 |
| `display_animate_widgets` (0x569610) | the flashing text was compared with the text already turned | with flashing text on, an empty notice was redrawn every second |
| `handle_club_screen_action` (0x482d10) | the kit colours were swapped in the friendly's box | the box came out with its text and background colours exchanged |

## What did not show

Three local records smaller than what is written into them: the name reference of the award's news (0x414420, 16 bytes for 24), the entry of the Hall of Fame (0x825d10, 0x70 for 0x78) and the names of the exchange in the confirmation of a transfer (0x8f2ec0, 400 for 1000). Two arguments swapped in the sentence with the date of a draw (0x491380), which no translation uses. The weak-point paragraph of a club's report (0x7be670), on a path that does not happen. The news of a contract offered (0x8d3520) chose the sentence about the window by the wrong field; the routine that posts it fills the right one after the news is sent, and the sentence comes out the same. The search for files left open with a `quick_start.cfg` of folders (0x81bd70). The European qualifiers that the game brings ready-made (0x91b760), in a database without one of their 50 nations: the missing one is left out of its group, and here a stray address went in its place. And two cases that only come with the memory used up: the error box of the save's container, which got one argument of four (0x9326e0), and the reading of the save's files, which answered that it went well without having read (0x933320).

## The proofs

- Scouts: in the career of a Peterborough manager, on 25 July 2001, the scout sent to find youngsters had eight names in his list on 31 July 2001.
- Sound: turning the sound on in the Settings loads the file ("wav loaded" in `ddraw.log`), which had never happened. `CM_SILENT=1` plays with no volume, for the tests.
- Applying for a job: proved in a working version with the same repairs: the manager without a club applied for a vacant job, got the offer and took it.
- The reference careers (England and the eight leagues, to 1 July 2002) keep the numbers of 2.0.5: none of this runs in a career without a manager.
