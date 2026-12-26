use super::*;

/// Rule: the President's Cup is a single match between two clubs, drawn on 5/7 and played on 4/8 (moved to weekday 4)
/// [inference: home side code 0x400]; tie rule 3 [inference: penalties]; category 6; no prize.
///
/// The cup's virtual `comp_vtable::CREATE_SCHEDULE` (create_round_table(stage, &rounds, &extra, &out)): only for stage
/// −1; `out` (when given) = 0, `rounds` = 1, `extra` = 0; the table (`exe::crt_malloc` of 0x68; out of memory, the
/// error box at line 0x95 and 0) with `IRISH_PRESIDENTS_CUP_ROUNDS` (`eng_cc_cup_create_single_stage_round_table`,
/// checked instruction by instruction: the original writes the same fields in another order). Returns the table.
/// Original: `IrePresCup::create_round_table` (0x639530, ire_pres_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ire_pres_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    eng_cc_cup_create_single_stage_round_table(Cup(this), stage, rounds, extra, out, &IRISH_PRESIDENTS_CUP_ROUNDS, 0x9ea000, 0x95, "mwa_4 presidents cup rounds")
}

pub(crate) unsafe extern "thiscall" fn compare_ire_pres_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_IRE_PRES_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("ire_pres_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| ire_pres_cup_create_round_table(this, stage, r, e, s))
}

/// Rule: the President's Cup is between the two best placed clubs of last season's Premier Division based in Leinster
/// (Dublin, Bray, Longford, Dundalk, Drogheda, Athlone or Kilkenny); with fewer than two, the best placed of the others
/// complete it.
/// Original: `IrePresCup::collect_entrants` (0x639670, ire_pres_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ire_pres_cup_collect_entrants(this: u32) -> i32 {
    collect_presidents_cup_entrants(Cup(this)).0
}

pub(crate) unsafe extern "thiscall" fn compare_ire_pres_cup_collect_entrants(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_IRE_PRES_CUP_COLLECT_ENTRANTS as u32);
    compare_irish_cup_entrants("ire_pres_cup_collect_entrants", Cup(this), true, || o(this), || collect_presidents_cup_entrants(Cup(this)))
}

/// Rule: at the season turn the President's Cup is rebuilt: last edition's tables are freed, the statistics archived,
/// the year goes up by one and the two clubs, the rules and the tie tree are made again (no predicted positions).
///
/// The knockout cups' turnover without the predicted positions (`usa_mls_all_stars_cup_start_new_season` with
/// `predicted` false, checked instruction by instruction against UsaMlsAllStars's: only the entrant routine,
/// IrePresCup::collect_entrants 0x639670, the file and the error box lines 0x14d, 0x154 and 0x15b change).
/// Original: `IrePresCup::start_new_season` (0x639820, ire_pres_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ire_pres_cup_start_new_season(this: u32) -> u32 {
    usa_mls_all_stars_cup_start_new_season(Cup(this), 0x639670, 0x9ea000, [0x14d, 0x154, 0x15b], 1, false, "mwa_4 presidents cup turnover")
}

pub(crate) unsafe extern "thiscall" fn compare_ire_pres_cup_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_IRE_PRES_CUP_START_NEW_SEASON as u32);
    compare_cup_new_season("ire_pres_cup_start_new_season", Cup(this), || o(this))
}

/// Rule: the President's Cup is a cup of one nation's clubs of the game's year, with no prize fund of its own and the
/// base's bench, under the Irish discipline rules; with nothing saved, its two clubs, the round, the tie tree and the
/// statistics are made (no final ranking).
///
/// `construct_irish_cup` with `IRISH_PRESIDENTS_CUP_CONSTRUCTOR` (checked instruction by instruction against
/// FraSuper::FraSuper 0x5bf320: only the vtable, the discipline rule, the entrant routine and the file change).
/// Original: `IrePresCup::IrePresCup` (0x639280, ire_pres_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ire_pres_cup(this: u32, year: u32, record: u32) -> u32 {
    construct_irish_cup(Cup(this), year, record, &IRISH_PRESIDENTS_CUP_CONSTRUCTOR, "mwa_8 presidents cup new") // mwa8: the President's Cup
}

pub(crate) unsafe extern "thiscall" fn compare_construct_ire_pres_cup(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_IRE_PRES_CUP as u32);
    compare_irish_cup_constructor("construct_ire_pres_cup", this, year, record, &IRISH_PRESIDENTS_CUP_CONSTRUCTOR, || o(this, year, record))
}

/// The body of `ire_pres_cup_collect_entrants`; returns (the routine's return, the entries it writes).
///
/// `cup::TEAM_COUNT` = 2. The clubs whose last season's division (`club::LAST_DIVISION`) was the Premier Division
/// (`KEY_CLUB_COMP_IRISH_PREMIER_DIVISION`) go into a 12-place table by last season's position (`club::LAST_POSITION`,
/// a signed byte, 1 to 12; the last club of a position wins it; all `G_CLUB_COUNT` clubs are scanned). The entrant table (`exe::crt_calloc`(2, 6), cdecl; out of memory, the error box at line 0xd9
/// and −1). From the top, the first two clubs based in Leinster (`ire_club_is_in_leinster`) take entries 0 and 1 (each
/// leaves the table); if the second entry is still empty, the remaining clubs from the top fill the empty entry 0 (it
/// stays in the table) and then entry 1. The class and status bytes of both entries are zeroed. Returns 1.
pub(crate) unsafe fn collect_presidents_cup_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(2);
    let mut by_position = [0u32; 12];
    let mut i = 0i32;
    while i < read_i32(G_CLUB_COUNT) {
        let c = club_at(i as i32);
        let p = c.last_position() as i8;
        let last = c.last_division();
        if !last.is_null() && read_usize(last.addr()) == read_usize(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION) && (1..=12).contains(&p) {
            by_position[(p as u32 - 1) as usize] = c.addr();
        }
        i += 1;
    }
    let t = exe::crt_calloc(2, 6);
    this.set_team_table(t);
    if t == 0 {
        show_error_at(0x9ea000, 0xd9);
        return (-1, 0);
    }
    covered!("mwa_4 presidents cup clubs");
    for k in 0..12u32 { // mwa4: the two best placed Leinster clubs
        let c = by_position[k as usize];
        if c != 0 && ire_club_is_in_leinster(Club(c)) {
            if read_usize(t) != 0 {
                write_usize(t + 6, c);
                by_position[k as usize] = 0;
                break;
            }
            write_usize(t, c);
            by_position[k as usize] = 0;
        }
    }
    if read_usize(t + 6) == 0 {
        covered!("mwa_4 presidents cup without two leinster clubs");
        for &c in by_position.iter() {
            if c != 0 {
                if read_usize(t) != 0 {
                    write_usize(t + 6, c);
                    break;
                }
                write_usize(t, c);
            }
        }
    }
    write_u8(t + 4, 0);
    write_u8(t + 5, 0);
    write_u8(t + cup_team_entry::SEED_LEVEL + 6, 0);
    write_u8(t + cup_team_entry::STATUS + 6, 0);
    (1, 2)
}

/// The President's Cup: one match between two clubs, drawn on 5/7 and played on 4/8 [inference: home side code 0x400];
/// tie rule 3 [inference: penalties]; category 6; no prize.
pub(crate) const IRISH_PRESIDENTS_CUP_ROUNDS: [EngCcCupCupRound; 1] = [
    cql10r((5, 6, 0, 5), (4, 7, 0, 4, 2, 0x400), 0, (0, 3, 0), 6, (2, 1, 2, 0), (0, 1, 0), (0, 0, 0)), // mwa4: the President's Cup final
];

/// The President's Cup's constructor: the vtable 0x96bf74, the bench of the base, discipline rule
/// `discipline_rule::IRELAND`, the entrants IrePresCup::collect_entrants (0x639670; fails when negative), no prize
/// fund, no final ranking; the error box lines 0x3f, 0x4d and 0x54 of ire_pres_cup.cpp.
pub(crate) const IRISH_PRESIDENTS_CUP_CONSTRUCTOR: IrishCupConstructor = IrishCupConstructor { vtable: 0x96bf74, bench: None, discipline: discipline_rule::IRELAND,
    entrants: 0x639670, fails_when_negative: true, prize: None, rank: false, file: 0x9ea000, rows: [0x3f, 0x4d, 0x54] };

/// Destroys the Irish President Cup (`drop_national_cup`).
/// Original: `IrePresCup::~IrePresCup` (0x639460, ire_pres_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ire_pres_cup(this: u32) {
    drop_national_cup(this, 0x96bf74);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ire_pres_cup(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DROP_IRE_PRES_CUP as u32)(this)
}

/// The scalar deleting destructor of the Irish President's Cup: `IrePresCup::~IrePresCup` (0x639460),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `IrePresCup::scalar_deleting_destructor` (0x639440, ire_pres_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ire_pres_cup(this: u32, flags: u32) -> u32 {
    delete_through(this, flags, 0x639460)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ire_pres_cup(this: u32, flags: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_DELETE_IRE_PRES_CUP as u32)(this, flags)
}

/// Whether a club plays in Leinster, by its stadium's city name (+4 of the city record): a name starting with "Dubl"
/// (strncmp of 4) or equal to Bray, Longford, Dundalk, Drogheda, Athlone or Kilkenny. No club, stadium or city: 0.
/// Original: `ire_club_is_in_leinster` (0x6399c0, ire_pres_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn ire_pres_cup_club_is_in_leinster(club: u32) -> u32 {
    if club == 0 {
        return 0;
    }
    let stadium = Club(club).stadium();
    if stadium.is_null() || stadium.city() == 0 {
        return 0;
    }
    let name = stadium.city() + 4; // the city's name
    if (0..4).all(|k| read_u8(name + k) == b"Dubl"[k as usize]) {
        covered!("cx02_9 dublin club");
        return 1;
    }
    let towns: [&[u8]; 6] = [b"Bray", b"Longford", b"Dundalk", b"Drogheda", b"Athlone", b"Kilkenny"];
    towns.iter().any(|t| c_text_is(name, t)) as u32
}

/// Comparer for `ire_pres_cup_club_is_in_leinster`: the test only reads; the answers must match.
pub(crate) unsafe extern "C" fn compare_ire_pres_cup_club_is_in_leinster(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_IRE_PRES_CUP_CLUB_IS_IN_LEINSTER as u32)(club);
    let c = ire_pres_cup_club_is_in_leinster(club);
    SCOREBOARD.record(r == c, || format!("ire_pres_cup_club_is_in_leinster({:#x}) original {} copy {}", club, r, c));
    r
}

/// Whether the zero-terminated text at `at` equals `text`.
pub(crate) unsafe fn c_text_is(at: u32, text: &[u8]) -> bool {
    text.iter().enumerate().all(|(k, &c)| read_u8(at + (k as u32)) == c) && read_u8(at + (text.len() as u32)) == 0
}
