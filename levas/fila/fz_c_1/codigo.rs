// ---------- fz_c_1: the Scottish First Division promotion play-off group of the 1999 season (sco_first.cpp) ----------

/// Rule: the First Division moves to its play-off stage only once the Premier Division is complete: the Premier's
/// positions and statuses are settled, the stage counter goes up and, on reaching stage 0, the three-club play-off group
/// is built; past the last stage it is an error (the box).
///
/// `ScoFirst::advance_stage()`: with `league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1 (signed) the sco_first.cpp box
/// of line 0x2b0 and nothing else. Otherwise the Premier Division (`comp_object_of_key`
/// ([`KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION`])) is asked whether it is complete (virtual `comp_vtable::CHECK_COMPLETE`
/// with (0, 1), the byte in al); when it is, its positions and statuses are updated (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`), the current stage goes up by one and, when it becomes 0,
/// `ScoFirst::create_playoff_group` runs (called by its address, ecx = this league). Not complete: nothing changes.
/// The stage count is 1 only in the 1999 season (`british_division_stage_count`): with the game starting in 2001 the
/// routine never runs.
/// Original: `ScoFirst::advance_stage` (0x7ef270, sco_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn sco_first_advance_stage(this: usize) {
    let league = League(this);
    if league.current_stage() as i32 >= (league.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0xa7ade4, 0x2b0);
    }
    let premier = comp_object_of_key(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION);
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(premier) + comp_vtable::CHECK_COMPLETE));
    if complete(premier, 0, 1) == 0 {
        return;
    }
    covered!("fz_c_1 scottish first next stage");
    bra_nat_first_call_virtual_no_args(comp_object_of_key(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION), league_vtable::UPDATE_POSITIONS_AND_STATUS);
    let stage = (league.current_stage() as i32).wrapping_add(1);
    league.set_current_stage(stage as usize);
    if stage == 0 {
        let create: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x7ef340usize); // ScoFirst::create_playoff_group
        create(this);
    }
}

/// Comparer for `sco_first_advance_stage`: only the original (it settles the Premier and may build the play-off stage);
/// afterwards the current stage is the same or one more.
pub(crate) unsafe extern "thiscall" fn compare_sco_first_advance_stage(this: usize) {
    let before = League(this).current_stage() as i32;
    original_fn::<unsafe extern "thiscall" fn(usize)>(%%I0%%)(this);
    let after = League(this).current_stage() as i32;
    SCOREBOARD.record(after == before || after == before.wrapping_add(1), || format!("sco_first_advance_stage({:#x}) before={} after={}", this, before, after));
}

/// The two First Division clubs in the play-off places (`league_table_row::STATUS` 1, table order) and the Premier
/// Division club with status 2 (`exe::league_get_table_row`, first in table order), as the original finds them; None
/// when there are not exactly two (or no rows) or no Premier club with status 2.
unsafe fn scottish_playoff_clubs(league: League) -> Option<[usize; 3]> {
    let mut found = [0usize; 3];
    let mut n = 0usize;
    for k in 0..league.club_count().max(0) as usize {
        let row = LeagueTableRow(league.table() + k * league_table_row::SIZE);
        if row.status() == 1 {
            if n < 2 {
                found[n] = row.club() as u32 as usize;
            }
            n += 1;
        }
    }
    if n != 2 {
        return None;
    }
    let premier = League(comp_object_of_key(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION));
    let k = (0..premier.club_count().max(0) as i32).find(|&k| LeagueTableRow(exe::league_get_table_row(premier, k)).status() == 2)?;
    found[2] = LeagueTableRow(exe::league_get_table_row(premier, k)).club() as u32 as usize;
    Some(found)
}

/// Rule: the 1999 Scottish promotion play-off is a group of three: the two First Division clubs in the play-off places
/// and the Premier Division club with status 2 [inference: the Premier's play-off place], one leg each, 3 points for a
/// win and 1 for a draw.
///
/// `ScoFirst::create_playoff_group()`: the list (`exe::crt_malloc`(0xc); none: the sco_first.cpp box of line 0x2de and
/// nothing else) takes, in table order, the club of every First Division row with `league_table_row::STATUS` 1 (every
/// one, past the third too); without rows or with a count other than 2: the box of line 0x2ed and the list left
/// allocated. Then the first Premier Division row (`exe::league_get_table_row` on the `comp_object_of_key`
/// ([`KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION`]) league) with status 2 gives the third club (none: nothing more, the
/// list left allocated). The round table of stage 0 (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &label, 0));
/// a League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall,
/// ret 0x58: this league, 3 clubs, the list, 1 leg, the competition, the round table and its count, win 3, draw 1,
/// category 5, the tie-breaks (1, 2, 4, 0), the places (2, 0, 0, 0), the year, stage 0, the label, importance 0x14, 1,
/// 0, rule bits 0x22, −1, prize fund 0 and prize mode 2) into stage slot 0 (0 without memory); the list and the round
/// table freed; no stage: the box of line 0x30e.
///
/// Defects of the original: on the two failures after the list is allocated (count not 2, no Premier club with status
/// 2) the 12-byte list is never freed; more than three First Division rows with status 1 are written past its end (the
/// copy writes them too). The original pushes the round count, the label and the year as dwords whose high bytes are
/// stack residue; League_Stage::League_Stage reads the words (the copy pushes them zero-extended).
/// Original: `ScoFirst::create_playoff_group` (0x7ef340, sco_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn sco_first_create_playoff_group(this: usize) {
    let league = League(this);
    let list = exe::crt_malloc(0xc);
    if list == 0 {
        return show_error_at(0xa7ade4, 0x2de);
    }
    let mut n = 0usize;
    for k in 0..league.club_count().max(0) as usize {
        let row = LeagueTableRow(league.table() + k * league_table_row::SIZE);
        if row.status() == 1 {
            write_usize(list + 4 * n, row.club() as u32 as usize);
            n += 1;
        }
    }
    if n != 2 {
        return show_error_at(0xa7ade4, 0x2ed); // fz_c_1: exactly two First Division clubs
    }
    let premier = League(comp_object_of_key(KEY_CLUB_COMP_SCOTTISH_PREMIER_DIVISION));
    let mut k = 0i32;
    while k < premier.club_count() as i32 && LeagueTableRow(exe::league_get_table_row(premier, k)).status() != 2 {
        k += 1;
    }
    if k >= premier.club_count() as i32 {
        return;
    }
    covered!("fz_c_1 scottish play-off group");
    write_usize(list + 8, LeagueTableRow(exe::league_get_table_row(premier, k)).club() as u32 as usize);
    let (mut rounds, mut label) = (0i16, 0i16);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let table = schedule(this, 0, &mut rounds, &mut label, 0);
    let tiebreaks: [u8; 4] = [1, 2, 4, 0];
    let places: [u8; 4] = [2, 0, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this, 3, list, 1, league.competition().addr(), table, rounds as u16 as u32, 3, 1, 5, tiebreaks.as_ptr() as usize, places.as_ptr() as usize,
            league.year() as u16 as u32, 0, label as u16 as u32, 0x14, 1, 0, 0x22, -1, 0, 2) // fz_c_1: three clubs, one leg
    } else {
        0
    };
    write_usize(league.stages(), s);
    exe::crt_free(list);
    exe::crt_free(table);
    if read_usize(league.stages()) == 0 {
        show_error_at(0xa7ade4, 0x30e);
    }
}

/// Comparer for `sco_first_create_playoff_group`: only the original (it builds the stage and registers its fixtures);
/// when the plan finds the three clubs, stage slot 0 must then hold a stage of 3 clubs.
pub(crate) unsafe extern "thiscall" fn compare_sco_first_create_playoff_group(this: usize) {
    let plan = scottish_playoff_clubs(League(this));
    original_fn::<unsafe extern "thiscall" fn(usize)>(%%I1%%)(this);
    if plan.is_some() {
        let s = read_usize(League(this).stages());
        SCOREBOARD.record(s != 0 && League(s).club_count() == 3, || format!("sco_first_create_playoff_group({:#x}): clubs {:x?}, stage {:#x}", this, plan, s));
    }
}
