// ---------- fz_a_7: the default extra save and load and the empty one-argument body ----------

/// Rule: a competition without its own save has nothing extra to write.
///
/// `shared_noop_ret4_48cea0(file)`: does nothing and drops its argument. Slot 0x24 of 147 competition vtables (the
/// extra save data), slot `comp_vtable::SAVE_TO_TEMP_FILE` of Comp itself and slot 0x10 of the Korean awards.
/// Original: `shared_noop_ret4_48cea0` (0x48cea0, comp.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_shared_noop_ret4(_this: usize, _file: usize) {}

/// Rule: a competition without its own load has nothing extra to read and reports 0.
///
/// `shared_return_zero_ret4(file)`: returns 0 and drops its argument. Slot 0x20 of 147 competition vtables (the extra
/// load data) and slot 0x18 of Comp itself.
/// Original: `shared_return_zero_ret4` (0x48ceb0, comp.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_shared_return_zero_ret4(_this: usize, _file: usize) -> u32 {
    0
}

/// Rule: an empty body that drops one argument.
///
/// `shared_noop_ret4(a)`: does nothing. Slot `comp_vtable::PAY_STAGE_PRIZE_MONEY` of the competitions, slots
/// `transfer_rules_vtable::DAILY_UPDATE`, `RECORD_TRANSFER` and `RECORD_LOAN` of the nations without their own transfer
/// rules (25 vtables), and slots of the awards and ruling bodies.
/// Original: `shared_noop_ret4` (0x583470, european_awards.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn shared_noop_ret4(_this: usize, _a: u32) {}

/// Comparer for `comp_shared_noop_ret4`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_comp_shared_noop_ret4(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_COMP_SHARED_NOOP_RET4)(this, file);
    comp_shared_noop_ret4(this, file);
}

// Comparer for `comp_shared_return_zero_ret4`: the original and the copy side by side (the value).
compare_value!(compare_comp_shared_return_zero_ret4, comp_shared_return_zero_ret4, IDX_COMP_SHARED_RETURN_ZERO_RET4, (file: usize) -> u32);

/// Comparer for `shared_noop_ret4`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_shared_noop_ret4(this: usize, a: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_SHARED_NOOP_RET4)(this, a);
    shared_noop_ret4(this, a);
}

// ---------- fz_a_3: the friendly's defaults: importance, schedule and announcement ----------

/// Rule: a match of a competition without its own rule has importance 20.
///
/// `Comp::get_match_importance(fixture, side, out)`: returns 20 in `al` (only the low byte is written) and leaves `out`
/// alone. Slot `comp_vtable::GET_MATCH_IMPORTANCE` of Comp, Friendly, the two France sub-competitions and the two
/// CD-check placeholders; League and Cup override it. The only reader is `get_fixture_match_importance` (0x48e190),
/// called by `record_match_result`, which returns early for friendlies.
/// Original: `Comp::get_match_importance` (0x48c5f0, comp.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn comp_get_match_importance(_this: usize, _fixture: usize, _side: u32, _out: usize) -> u8 {
    20
}

/// Rule: a competition without its own schedule has none.
///
/// `Comp::create_schedule(stage, &rounds, &extra, &league)`: returns null and writes none of the three outputs. Slot
/// `comp_vtable::CREATE_SCHEDULE` of Comp, Friendly, the two France sub-competitions and the two CD-check placeholders;
/// League and Cup override it.
/// Original: `Comp::create_schedule` (0x48c6a0, comp.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn comp_create_schedule(_this: usize, _stage: u32, _rounds: usize, _extra: usize, _league: usize) -> usize {
    0
}

/// Rule: a competition without its own announcements announces nothing.
///
/// `Comp::announce_team_status(a, b, c, d, e)`: returns 0 and touches nothing. Slot
/// `comp_vtable::ANNOUNCE_TEAM_STATUS` of Comp, Friendly, the two France sub-competitions and the two CD-check
/// placeholders; League and Cup override it (and call their own).
/// Original: `Comp::announce_team_status` (0x48c6b0, comp.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn comp_announce_team_status(_this: usize, _a: u32, _b: u32, _c: u32, _d: u32, _e: u32) -> u32 {
    0
}

// Comparer for `comp_get_match_importance`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_match_importance, comp_get_match_importance, IDX_COMP_GET_MATCH_IMPORTANCE, (fixture: usize, side: u32, out: usize) -> u8);

// Comparer for `comp_create_schedule`: the original and the copy side by side (the value).
compare_value!(compare_comp_create_schedule, comp_create_schedule, IDX_COMP_CREATE_SCHEDULE, (stage: u32, rounds: usize, extra: usize, league: usize) -> usize);

// Comparer for `comp_announce_team_status`: the original and the copy side by side (the value).
compare_value!(compare_comp_announce_team_status, comp_announce_team_status, IDX_COMP_ANNOUNCE_TEAM_STATUS, (a: u32, b: u32, c: u32, d: u32, e: u32) -> u32);

// ---------- r7_02_2: freeing the database and loading it from the Data folder (Database.cpp) ----------

/// What `database_free_all_tables` lets go of: a malloc block, a GlobalAlloc block, the English names object
/// (`eng_lng_free_tables` and `delete`) and the *.lng files of the temporary folder.
#[derive(Clone, Copy)]
pub(crate) enum DatabaseRelease {
    Free(usize),
    GlobalFree(usize),
    EnglishNames(usize),
    LanguageFiles,
}

/// The import of GlobalFree (replaced by the DLL's allocator, see allocator.rs).
const FREE_DB_IAT_GLOBAL_FREE: usize = 0x9670f4;
/// "*.lng".
const FREE_DB_LNG_PATTERN: usize = 0x9b5b38;

/// The order and the rules of `database_free_all_tables`, with what is let go of handed to `release` (the comparer
/// runs it without letting go of anything). A table freed by the mode (GlobalFree in the linked mode, free otherwise)
/// or always by free; each freed table is zeroed with its count. In the linked mode the tables inside the shared
/// blocks are only zeroed with their counts.
pub(crate) unsafe fn database_free_all_tables_with(release: &mut dyn FnMut(DatabaseRelease)) {
    let linked = || read_u32(G_DATABASE_SHARED_ALLOC_MODE) != 0;
    let by_mode = |release: &mut dyn FnMut(DatabaseRelease), table: usize, counts: &[usize]| {
        let p = read_usize(table);
        if p != 0 {
            release(if linked() { DatabaseRelease::GlobalFree(p) } else { DatabaseRelease::Free(p) });
            write_usize(table, 0);
            counts.iter().for_each(|&c| write_i32(c, 0));
        }
    };
    by_mode(&mut *release, G_CONTINENT_TABLE, &[G_CONTINENT_COUNT]);
    by_mode(&mut *release, G_STAFF_HISTORY_TABLE, &[G_STAFF_HISTORY_COUNT]);
    by_mode(&mut *release, G_STAFF_COMP_HISTORY_TABLE, &[G_STAFF_COMP_HISTORY_COUNT]);
    let by_free = |release: &mut dyn FnMut(DatabaseRelease), table: usize, zeroed: &[usize]| {
        let p = read_usize(table);
        if p != 0 {
            release(DatabaseRelease::Free(p));
            write_usize(table, 0);
            zeroed.iter().for_each(|&c| write_i32(c, 0));
        }
    };
    by_free(&mut *release, G_CLUB_COMP_HISTORY_TABLE, &[G_CLUB_COMP_HISTORY_COUNT]);
    by_free(&mut *release, G_PREFERENCES_TABLE, &[0xae2370]); // the preferences count
    by_free(&mut *release, 0xae2404, &[0xae2400]); // the version 1 people and their count
    by_free(&mut *release, G_STAFF_TABLE, &[G_STAFF_COUNT]);
    by_free(&mut *release, G_PLAYER_DATA_TABLE, &[G_PLAYER_DATA_COUNT]);
    by_free(&mut *release, G_NON_PLAYER_TABLE, &[G_NON_PLAYER_COUNT]);
    by_free(&mut *release, G_OFFICIAL_TABLE, &[G_OFFICIAL_COUNT]);
    by_free(&mut *release, G_CLUB_TABLE, &[G_CLUB_COUNT, G_NAT_CLUB_TABLE, 0xae2360]); // with the national teams and their count
    if linked() {
        covered!("r7_02_2 linked tables zeroed");
        for t in [G_FIRST_NAME_TABLE, G_SECOND_NAME_TABLE, G_COMMON_NAME_TABLE, G_CITY_TABLE, G_STAFF_COMP_TABLE,
            G_CLUB_COMP_TABLE, 0xae23d8, G_NATION_COMP_HISTORY_TABLE, G_COLOUR_TABLE, G_NATION_TABLE, G_STADIUM_TABLE,
            G_NON_PLAYER_TABLE, G_PLAYER_DATA_TABLE] {
            write_usize(t, 0);
        }
        for c in [0xae2398, 0xae239c, G_COMMON_NAME_COUNT, G_CITY_COUNT, 0xae2388, G_CLUB_COMP_COUNT, 0xae2380,
            G_NATION_COMP_HISTORY_COUNT, 0xae2394, G_NATION_COUNT, G_STADIUM_COUNT, G_NON_PLAYER_COUNT, G_PLAYER_DATA_COUNT] {
            write_i32(c, 0);
        }
    } else {
        covered!("r7_02_2 separate tables freed");
        by_free(&mut *release, G_FIRST_NAME_TABLE, &[0xae2398]); // the first names: always free
        by_mode(&mut *release, G_SECOND_NAME_TABLE, &[0xae239c]);
        by_mode(&mut *release, G_COMMON_NAME_TABLE, &[G_COMMON_NAME_COUNT]);
        by_mode(&mut *release, G_CITY_TABLE, &[G_CITY_COUNT]);
        by_mode(&mut *release, G_STAFF_COMP_TABLE, &[0xae2388]);
        by_mode(&mut *release, G_CLUB_COMP_TABLE, &[G_CLUB_COMP_COUNT]);
        by_mode(&mut *release, 0xae23d8, &[0xae2380]); // the nation competitions
        by_mode(&mut *release, G_NATION_COMP_HISTORY_TABLE, &[G_NATION_COMP_HISTORY_COUNT]);
        by_mode(&mut *release, G_COLOUR_TABLE, &[0xae2394]);
        by_mode(&mut *release, G_NATION_TABLE, &[G_NATION_COUNT]);
        by_mode(&mut *release, G_STADIUM_TABLE, &[G_STADIUM_COUNT]);
        by_mode(&mut *release, G_NON_PLAYER_TABLE, &[G_NON_PLAYER_COUNT]);
        by_mode(&mut *release, G_PLAYER_DATA_TABLE, &[G_PLAYER_DATA_COUNT]);
    }
    let index = read_usize(G_CLUB_ENGLISH_NAME_INDEX_TABLE);
    if index != 0 {
        release(DatabaseRelease::Free(index));
        write_usize(G_CLUB_ENGLISH_NAME_INDEX_TABLE, 0);
    }
    let names = read_usize(G_ENGLISH_NAME_TABLES);
    if names != 0 {
        release(DatabaseRelease::EnglishNames(names));
        write_usize(G_ENGLISH_NAME_TABLES, 0);
    }
    write_i32(G_DATABASE_NAMES_LANGUAGE, -1);
    release(DatabaseRelease::LanguageFiles);
}

/// Frees every database table (malloc or GlobalAlloc by the layout, see `database_free_all_tables_with`) and zeroes
/// the counts, then the clubs' English name index, the English names object, the names language (−1) and the *.lng
/// files copied into CM3_TEMP. Called by `load_database` before loading and by `load_game_data` and `free_game_data`.
/// Original: `database_free_all_tables` (0x528080, Database.cpp, cdecl).
pub(crate) unsafe extern "C" fn database_free_all_tables() {
    covered!("r7_02_2 free all tables");
    database_free_all_tables_with(&mut |r| match r {
        DatabaseRelease::Free(p) => exe::crt_free(p),
        DatabaseRelease::GlobalFree(p) => {
            let f: unsafe extern "system" fn(usize) -> usize = core::mem::transmute(read_usize(FREE_DB_IAT_GLOBAL_FREE));
            f(p);
        }
        DatabaseRelease::EnglishNames(t) => {
            eng_lng_free_tables(t);
            exe::crt_operator_delete(t);
        }
        DatabaseRelease::LanguageFiles => exe::utils_clear_temp_folder(FREE_DB_LNG_PATTERN),
    });
}

/// Loads the database from the Data folder: `load_database`(folder, shared, 0).
/// Original: `load_database_from_files` (0x524d50, Database.cpp, cdecl).
pub(crate) unsafe extern "C" fn load_database_from_files(folder: usize, shared: u32) -> u32 {
    covered!("r7_02_2 load database from files");
    exe::load_database(folder, shared, 0)
}

/// Comparer: the original frees; the copy runs on the globals as they were without letting go of anything (each block
/// is freed once); the table and count globals, the names language must match. The original's state stays.
pub(crate) unsafe extern "C" fn compare_database_free_all_tables() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_FREE_ALL_TABLES);
    let regions = [(G_DATABASE_SHARED_ALLOC_MODE, 0xcc), (G_DATABASE_NAMES_LANGUAGE, 4)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(), || database_free_all_tables_with(&mut |_| {}));
    SCOREBOARD.record(equal, || format!("database_free_all_tables: {:x?}", first_memory_difference(&mo, &mr)));
}

/// Comparer: a pass-through; the load has its own comparer.
pub(crate) unsafe extern "C" fn compare_load_database_from_files(folder: usize, shared: u32) -> u32 {
    original_fn::<unsafe extern "C" fn(usize, u32) -> u32>(IDX_LOAD_DATABASE_FROM_FILES)(folder, shared)
}

// ---------- fz_a_1: the base competition's defaults that no live competition uses ----------

/// Rule: the base competition takes a result without recording anything and reports it accepted.
///
/// `Comp::add_result(fixture, flag)`: returns 1 and touches nothing. Only the vtable of Comp itself (0x9689e8, slot
/// `comp_vtable::ADD_RESULT`) holds it; every live competition (League, Cup and their subclasses) overrides the slot,
/// so it could only run on an object between the Comp constructor and its subclass's, and no virtual call happens there.
/// Original: `Comp::add_result` (0x48c690, comp.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn comp_add_result(_this: usize, _fixture: usize, _flag: u32) -> u32 {
    1
}

/// Rule: the base competition is never complete.
///
/// `Comp::check_complete(a, b)`: returns 0 in `al` (`xor al, al`: only the low byte is written). Only the vtable of
/// Comp itself (0x9689e8, slot `comp_vtable::CHECK_COMPLETE`) holds it; League, Cup and the other live competitions
/// override it.
/// Original: `Comp::check_complete` (0x48ce60, comp.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn comp_check_complete(_this: usize, _a: u32, _b: u32) -> u8 {
    0
}

/// Rule: the base competition has nothing to do on a day and reports success.
///
/// `Comp::update_for_date(date)` (the date passed as two dwords): returns 1 in `al` (only the low byte is written).
/// Only the vtable of Comp itself (0x9689e8, slot `comp_vtable::UPDATE_FOR_DATE`) holds it; League, Cup and the other
/// live competitions override it.
/// Original: `Comp::update_for_date` (0x48ce80, comp.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn comp_update_for_date(_this: usize, _day: u32, _year: u32) -> u8 {
    1
}

// Comparer for `comp_add_result`: the original and the copy side by side (the value).
compare_value!(compare_comp_add_result, comp_add_result, IDX_COMP_ADD_RESULT, (fixture: usize, flag: u32) -> u32);

// Comparer for `comp_check_complete`: the original and the copy side by side (the value).
compare_value!(compare_comp_check_complete, comp_check_complete, IDX_COMP_CHECK_COMPLETE, (a: u32, b: u32) -> u8);

// Comparer for `comp_update_for_date`: the original and the copy side by side (the value).
compare_value!(compare_comp_update_for_date, comp_update_for_date, IDX_COMP_UPDATE_FOR_DATE, (day: u32, year: u32) -> u8);

// ---------- fz_a_2: the defaults of the award and ruling body bases and the shared return-one ----------

/// Rule: the base award writes no news; each award class writes its own.
///
/// `AWARD::write_news(a, b, c)`: does nothing and drops its three arguments. Only the AWARD base vtable (0x967864,
/// slot 0xc) holds it; every award class overrides the slot.
/// Original: `AWARD::write_news` (0x412ec0, award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn award_write_news(_this: usize, _a: u32, _b: u32, _c: u32) {}

/// Rule: the base ruling body never says a player is one booking away from a ban.
///
/// `RulingBody::is_one_booking_from_ban(a, b, c, d)`: returns 0. Only the RulingBody base vtable (0x96f104, slot 0x14)
/// holds it; the 43 discipline rule classes (vtables 0x96e9f4..) override the slot, and their constructors replace the
/// base vtable right after `RulingBody::RulingBody` (0x7e7760).
/// Original: `RulingBody::is_one_booking_from_ban` (0x7e7850, ruling_body.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ruling_body_is_one_booking_from_ban(_this: usize, _a: u32, _b: u32, _c: u32, _d: u32) -> u32 {
    0
}

/// Rule: a shared body that returns 1.
///
/// `shared_return_one()`: returns 1 in `eax` and pops nothing (so it serves thiscall slots with no arguments and cdecl
/// calls alike). Slot `comp_vtable::SET_UP_RULES` of Comp, Friendly and the two France sub-competitions, and called
/// cdecl with the two colours of a kit by the kit choice (`kit`, 0x6d47e0) only after `shared_return_zero` (0x48ce70)
/// returned non-zero, which it never does.
/// Original: `shared_return_one` (0x48ce90, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn comp_shared_return_one(_this: usize) -> u32 {
    1
}

/// Comparer for `award_write_news`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_award_write_news(this: usize, a: u32, b: u32, c: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(IDX_AWARD_WRITE_NEWS)(this, a, b, c);
    award_write_news(this, a, b, c);
}

// Comparer for `ruling_body_is_one_booking_from_ban`: the original and the copy side by side (the value).
compare_value!(compare_ruling_body_is_one_booking_from_ban, ruling_body_is_one_booking_from_ban, IDX_RULING_BODY_IS_ONE_BOOKING_FROM_BAN, (a: u32, b: u32, c: u32, d: u32) -> u32);

// Comparer for `comp_shared_return_one`: the original and the copy side by side (the value).
compare_value!(compare_comp_shared_return_one, comp_shared_return_one, IDX_COMP_SHARED_RETURN_ONE, () -> u32);

// ---------- fz_a_4: a club's or national team's status in a competition without its own rule ----------

/// Rule: a competition without its own rule records nothing in the staff records for a club's status.
///
/// `Comp::update_staff_records_for_status(a, b, c, d, e, f)`: returns 0 and touches nothing. Slot
/// `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS` of Comp, Friendly, the Irish super cup, the two France
/// sub-competitions and the two CD-check placeholders; League and Cup override it.
/// Original: `Comp::update_staff_records_for_status` (0x48c6c0, comp.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn comp_update_staff_records_for_status(_this: usize, _a: u32, _b: u32, _c: u32, _d: u32, _e: u32, _f: u32) -> u32 {
    0
}

/// Rule: a competition without its own rule gives a national team no expectation code.
///
/// `Comp::get_qualification_status(club)`: returns 0 in `ax` (`xor ax, ax`: only the low word is written; the callers
/// read the word). Slot `comp_vtable::GET_QUALIFICATION_STATUS` of almost every competition (176 vtables); the World
/// Cup, its qualifying sections and the European Championship override it. Read by `set_season_expectations` for a
/// senior national team, from the competition it is playing (`exe::nationalteams_get_current_competition`), as the
/// board's expectation flags.
/// Original: `Comp::get_qualification_status` (0x4011c0, african_nations.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_get_qualification_status(_this: usize, _club: usize) -> u16 {
    0
}

/// Rule: a competition without its own rule grades a national team's manager 0 (no change).
///
/// `Comp::get_qualification_status_change(club)`: returns 0 in `al` (only the low byte is written). Slot
/// `comp_vtable::GET_QUALIFICATION_STATUS_CHANGE` of almost every competition (176 vtables); the World Cup, its
/// qualifying sections and the European Championship override it. Read by `review_national_team_performance` (the
/// grade 0: confidence -250) and by screens.
/// Original: `Comp::get_qualification_status_change` (0x4011d0, african_nations.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn comp_get_qualification_status_change(_this: usize, _club: usize) -> u8 {
    0
}

// Comparer for `comp_update_staff_records_for_status`: the original and the copy side by side (the value).
compare_value!(compare_comp_update_staff_records_for_status, comp_update_staff_records_for_status, IDX_COMP_UPDATE_STAFF_RECORDS_FOR_STATUS, (a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> u32);

// Comparer for `comp_get_qualification_status`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_qualification_status, comp_get_qualification_status, IDX_COMP_GET_QUALIFICATION_STATUS, (club: usize) -> u16);

// Comparer for `comp_get_qualification_status_change`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_qualification_status_change, comp_get_qualification_status_change, IDX_COMP_GET_QUALIFICATION_STATUS_CHANGE, (club: usize) -> u8);

// ---------- fz_a_5: the fixed draw slot of the leagues and the shared return-true ----------

/// Rule: in a league without its own rule no club has a fixed slot in the fixture draw.
///
/// `League::get_fixed_draw_slot(club)`: `or al, 0xff`, returns -1 in `al` (only the low byte is written). Slot 0xa8 of
/// 117 league vtables. Only read by the fixture draw (0x686a70) of a league with `league_flags::FIXED_TABLE_SLOTS`; the
/// leagues that set that flag override the slot.
/// Original: `League::get_fixed_draw_slot` (0x4011e0, african_nations.cpp, thiscall, ret 0x4).
pub(crate) unsafe extern "thiscall" fn league_get_fixed_draw_slot(_this: usize, _club: usize) -> u8 {
    0xff
}

/// Rule: an empty body that drops two arguments.
///
/// `shared_noop_ret8(a, b)`: does nothing. Slot 0xac of 117 league vtables (the write of a club's fixed slot, only
/// called by the fixture draw of a league with `league_flags::FIXED_TABLE_SLOTS`, whose leagues override it) and slot
/// 0x8 of the RulingBody base vtable (replaced by every discipline rule class).
/// Original: `shared_noop_ret8` (0x4011f0, african_nations.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn shared_noop_ret8(_this: usize, _a: u32, _b: u32) {}

/// Rule: a shared body that returns 1.
///
/// `shared_return_true()`: returns 1 in `eax`. Slot `comp_vtable::HAS_HOST_COUNTRY` of the European Championship, the
/// Olympics and the World Cup (read by the season honours), `league_vtable::HAS_AUTOMATIC_PROMOTION` of the Argentine
/// second division, the German regional leagues, the Spanish Segunda B, the Swedish second division and the Turkish
/// second B, and `league_vtable::HAS_RELEGATION` of the Argentine first and second divisions, the Spanish Segunda B, the
/// Swedish second division and the Turkish second B.
/// Original: `shared_return_true` (0x404480, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn shared_return_true(_this: usize) -> u32 {
    1
}

// Comparer for `league_get_fixed_draw_slot`: the original and the copy side by side (the value).
compare_value!(compare_league_get_fixed_draw_slot, league_get_fixed_draw_slot, IDX_LEAGUE_GET_FIXED_DRAW_SLOT, (club: usize) -> u8);

/// Comparer for `shared_noop_ret8`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_shared_noop_ret8(this: usize, a: u32, b: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32)>(IDX_SHARED_NOOP_RET8)(this, a, b);
    shared_noop_ret8(this, a, b);
}

// Comparer for `shared_return_true`: the original and the copy side by side (the value).
compare_value!(compare_shared_return_true, shared_return_true, IDX_SHARED_RETURN_TRUE, () -> u32);

// ---------- fz_a_6: the table layout of the competition history ----------

/// Rule: the default table layout of a competition is 2.
///
/// `Comp::get_table_layout_type()`: returns 2 in `al` (only the low byte is written). Slot 0x50 of 182 competition
/// vtables; the competition history screens read it to add the Winners tab and choose its columns.
/// Original: `Comp::get_table_layout_type` (0x48e180, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn comp_get_table_layout_type(_this: usize) -> u8 {
    2
}

/// Rule: the Australian NSL, the Olympics and the World Cup use table layout 3.
///
/// `AusNsl::get_table_layout_type()`: returns 3 in `al` (only the low byte is written), so the history screens use a
/// column set unlike the Comp default of 2. Slot 0x50 of the vtables of the Australian NSL, the Olympics and the World
/// Cup.
/// Original: `AusNsl::get_table_layout_type` (0x4110b0, aus_nsl.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn aus_nsl_get_table_layout_type(_this: usize) -> u8 {
    3
}

// Comparer for `comp_get_table_layout_type`: the original and the copy side by side (the value).
compare_value!(compare_comp_get_table_layout_type, comp_get_table_layout_type, IDX_COMP_GET_TABLE_LAYOUT_TYPE, () -> u8);

// Comparer for `aus_nsl_get_table_layout_type`: the original and the copy side by side (the value).
compare_value!(compare_aus_nsl_get_table_layout_type, aus_nsl_get_table_layout_type, IDX_AUS_NSL_GET_TABLE_LAYOUT_TYPE, () -> u8);

// ---------- fz_a_8: the shared return-zero: the season reset test and the kit test ----------

/// Rule: a shared body that returns 0.
///
/// `shared_return_zero()`: returns 0 in `eax` and pops nothing (so it serves thiscall slots with no arguments and cdecl
/// calls alike). Slot 0x2c of 183 competition vtables: the season reset test that `game_season_update_pass` (0x5d5ae0)
/// asks of every competition before its season update (non-zero: the competition is skipped), also read by
/// `update_transfer_window_news` (0x8c6bc0); and called cdecl with the two colours of each kit by the kit choice
/// (`kit`, 0x6d47e0), where non-zero would call `shared_return_one` on them (which changes nothing).
/// Original: `shared_return_zero` (0x48ce70, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn comp_shared_return_zero(_this: usize) -> u32 {
    covered!("fz_a_8 shared zero");
    0 // fz_a_8: the shared zero
}

// Comparer for `comp_shared_return_zero`: the original and the copy side by side (the value).
compare_value!(compare_comp_shared_return_zero, comp_shared_return_zero, IDX_COMP_SHARED_RETURN_ZERO, () -> u32);

// ---------- fz_b_1: the Date word getters and the shared empty body (club_records.cpp, Fine.cpp) ----------

/// Returns the day of the year of a date (0 = January 1st): the word at +0 of the 8-byte `Date`.
///
/// `Date::get_day()`: `mov ax, [ecx]; ret`. Only ax is written; the high word of eax is whatever the caller left in it
/// (the copy returns it as 0). Its only callers, the record news writers of club_records.cpp and comp_screens.cpp,
/// pass it on as a `short` (Match_Stats::fixture_entry_matches), so the high word is never read.
/// Original: `Date::get_day` (0x450a70, club_records.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn date_get_day(this: *const GameDate) -> u32 {
    covered!("fz_b_1 day of the year");
    (*this).day as u16 as u32 // fz_b_1: the day word
}

/// Returns the year of a date: the word at +2 of the 8-byte `Date`.
///
/// `Date::get_year()`: `mov ax, [ecx+2]; ret`. Only ax is written; the high word of eax is the caller's (0 in the
/// copy), never read by the callers (the same two record news writers, which pass it on as a `short`).
/// Original: `Date::get_year` (0x450a80, club_records.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn date_get_year(this: *const GameDate) -> u32 {
    covered!("fz_b_1 year");
    (*this).year as u32 // fz_b_1: the year word
}

/// Does nothing: the shared empty body (`ret` with no stack cleanup) the compiler folded every empty method into.
///
/// Many virtual slots, empty destructors and direct calls land here, all with no stack arguments for the callee to
/// pop (callers that push arguments are cdecl and pop them themselves). Registers are left as they came: eax keeps
/// the caller's value, which the callers never read as a result.
/// Original: `shared_noop_ret0_5a8f60` (0x5a8f60, Fine.cpp, cdecl/thiscall with no stack arguments, ret 0).
pub(crate) unsafe extern "C" fn shared_noop_ret0_5a8f60() {
    covered!("fz_b_1 empty body");
}

/// Comparer for `date_get_day`: the low word, side by side (the high word of the original's eax is the caller's).
pub(crate) unsafe extern "thiscall" fn compare_date_get_day(this: *const GameDate) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(*const GameDate) -> u32>(IDX_DATE_GET_DAY)(this);
    let n = date_get_day(this);
    SCOREBOARD.record(r as u16 == n as u16, || format!("date_get_day({:?}) original {:#x} rust {:#x}", *this, r as u16, n as u16));
    r
}

/// Comparer for `date_get_year`: the low word, side by side.
pub(crate) unsafe extern "thiscall" fn compare_date_get_year(this: *const GameDate) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(*const GameDate) -> u32>(IDX_DATE_GET_YEAR)(this);
    let n = date_get_year(this);
    SCOREBOARD.record(r as u16 == n as u16, || format!("date_get_year({:?}) original {:#x} rust {:#x}", *this, r as u16, n as u16));
    r
}

/// Comparer for `shared_noop_ret0_5a8f60`: the original only (nothing to compare).
pub(crate) unsafe extern "C" fn compare_shared_noop_ret0_5a8f60() {
    original_fn::<unsafe extern "C" fn()>(IDX_SHARED_NOOP_RET0_5A8F60)()
}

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
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SCO_FIRST_ADVANCE_STAGE)(this);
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
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SCO_FIRST_CREATE_PLAYOFF_GROUP)(this);
    if plan.is_some() {
        let s = read_usize(League(this).stages());
        SCOREBOARD.record(s != 0 && League(s).club_count() == 3, || format!("sco_first_create_playoff_group({:#x}): clubs {:x?}, stage {:#x}", this, plan, s));
    }
}

// ---------- fz_d_3: three out-of-line contract accessors of game.cpp (read by the staff profile's Transfer tab) ----------

/// The contract's playing-time mood (`contract::HAPPINESS`, a signed byte, returned in AL).
///
/// An out-of-line accessor of game.cpp (`mov al, [ecx+0x3d]; ret`), called by the staff profile's Transfer tab
/// (0x87dd80, in the original) and by the daily person pass (0x5ce2d0, already in Rust, which reads the field itself).
/// Original: `contract_get_playing_time_mood` (0x5d5a30, game.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn contract_get_playing_time_mood(this: usize) -> u8 {
    Contract(this).happiness() as u8
}

/// The contract's rotation complaints byte (`contract::UNHAPPY_FLAG`, signed, returned in AL).
///
/// An out-of-line accessor of game.cpp (`mov al, [ecx+0x3e]; ret`), with the same callers as
/// `contract_get_playing_time_mood`.
/// Original: `contract_get_rotation_complaints` (0x5d5a40, game.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn contract_get_rotation_complaints(this: usize) -> u8 {
    Contract(this).unhappy_flag() as u8
}

/// The contract's grievance and transfer status bits (`contract::GRIEVANCES`, the whole dword).
///
/// An out-of-line accessor of game.cpp (`mov eax, [ecx+0x45]; ret`), called by the staff profile's Transfer tab
/// (0x87dd80, in the original; 40 sites) and by the daily person pass (0x5ce2d0, already in Rust).
/// Original: `contract_get_status_flags` (0x5d5a50, game.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn contract_get_status_flags(this: usize) -> u32 {
    Contract(this).grievances()
}

compare_value!(compare_contract_get_playing_time_mood, contract_get_playing_time_mood, IDX_CONTRACT_GET_PLAYING_TIME_MOOD, () -> u8);
compare_value!(compare_contract_get_rotation_complaints, contract_get_rotation_complaints, IDX_CONTRACT_GET_ROTATION_COMPLAINTS, () -> u8);
compare_value!(compare_contract_get_status_flags, contract_get_status_flags, IDX_CONTRACT_GET_STATUS_FLAGS, () -> u32);
