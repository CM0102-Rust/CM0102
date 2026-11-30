// --- sx20_7: the simulated statistics and staff records in the saved game (simulated_stats.cpp:
// SimulatedStats::load 0x84c510; staff_records.cpp: Staff_Records::load 0x86fce0 and Staff_Records::save 0x86ffd0) ---

/// The save item of the staff records.
const STAFF_RECORDS_SAVE_ITEM: usize = 0xa84a64; // "staff records.dat"
/// Saves of a game data version below this (in absolute value) have 0xce-byte manager records (without
/// `manager_record::MONTH_LEAGUE_POINTS`).
const STAFF_RECORDS_SHORT_RECORD_VERSION: i32 = 0x3e031;

/// Reads the groups from the saved game: nothing without a save (0); the "simulated_stats.dat" item (missing: the
/// error box, line 0x1dd, and 0), the group count at +0 (short: line 0x1e4 and 0), a new group table of count × 0x44
/// bytes at +4 read in one go (short: line 0x1ef and 0); closes the item and returns 1. The item stays open after an
/// error.
/// Original: `SimulatedStats::load` (0x84c510, simulated_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn simulated_stats_load(this: usize, save: usize) -> u32 {
    if save == 0 {
        return 0;
    }
    let mut z = exe::zopen(save, 0xa827c0, 0, 0x16, 4); // "simulated_stats.dat"
    if z == 0 {
        show_error_at(SIMULATED_STATS_SOURCE, 0x1dd);
        return 0;
    }
    if exe::zread(this, 4, 1, z) != 1 {
        show_error_at(SIMULATED_STATS_SOURCE, 0x1e4);
        return 0;
    }
    covered!("sx20_7 load simulated stats");
    write_usize(this + 4, exe::crt_malloc(read_u32(this).wrapping_mul(SIMULATED_GROUP_SIZE as u32)));
    if exe::zread(read_usize(this + 4), SIMULATED_GROUP_SIZE as u32, read_u32(this), z) != read_u32(this) { // sx20_7: every group read
        show_error_at(SIMULATED_STATS_SOURCE, 0x1ef);
        return 0;
    }
    exe::zclose(&mut z);
    1
}

/// Reads the staff records from the saved game: the "staff records.dat" item (missing: the error box, line 0x1103,
/// and 0); each manager record (non-player count + 16), 0xce bytes with `manager_record::MONTH_LEAGUE_POINTS` = 0 from
/// a save of game data version below 0x3e031 (in absolute value), else the whole 0xd2 bytes (short: lines 0x1110 /
/// 0x111c); the person and club history list heads (8 bytes each; lines 0x1126 and 0x112d); the stored month and year
/// (2 bytes each; lines 0x1134 and 0x113b); closes the item and returns 1. Every error returns 0 leaving the item
/// open (the constructor then rebuilds the records from scratch).
/// Original: `Staff_Records::load` (0x86fce0, staff_records.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn staff_records_load(this: usize, save: usize) -> u32 {
    use staff_records_fields as f;
    let mut z = exe::zopen(save, STAFF_RECORDS_SAVE_ITEM, 0, 0x16, 4);
    if z == 0 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x1103);
        return 0;
    }
    covered!("sx20_7 load staff records");
    let mut k = 0i32;
    while k < read_i32(G_NON_PLAYER_COUNT) + 16 {
        let r = read_usize(this + f::MANAGER_RECORDS) + k as usize * MANAGER_RECORD_SIZE;
        if read_i32(G_GAME_DATA_VERSION).wrapping_abs() < STAFF_RECORDS_SHORT_RECORD_VERSION { // sx20_7: the old record
            if exe::zread(r, manager_record::MONTH_LEAGUE_POINTS as u32, 1, z) != 1 {
                show_error_at(STAFF_RECORDS_SOURCE, 0x1110);
                return 0;
            }
            write_u32(r + manager_record::MONTH_LEAGUE_POINTS, 0);
        } else if exe::zread(r, MANAGER_RECORD_SIZE as u32, 1, z) != 1 {
            show_error_at(STAFF_RECORDS_SOURCE, 0x111c);
            return 0;
        }
        k += 1;
    }
    if exe::zread(read_usize(this + f::PERSON_HISTORY_LISTS), 8, read_u32(G_STAFF_COUNT), z) != read_u32(G_STAFF_COUNT) {
        show_error_at(STAFF_RECORDS_SOURCE, 0x1126);
        return 0;
    }
    if exe::zread(read_usize(this + f::CLUB_HISTORY_LISTS), 8, read_u32(G_CLUB_COUNT), z) != read_u32(G_CLUB_COUNT) {
        show_error_at(STAFF_RECORDS_SOURCE, 0x112d);
        return 0;
    }
    if exe::zread(this + f::CURRENT_MONTH, 2, 1, z) != 1 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x1134);
        return 0;
    }
    if exe::zread(this + f::CURRENT_YEAR, 2, 1, z) != 1 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x113b);
        return 0;
    }
    exe::zclose(&mut z);
    1
}

/// Writes the staff records into the saved game: the "staff records.dat" item (missing: the error box, line 0x1155),
/// the manager records (non-player count + 16 of 0xd2 bytes; line 0x115d), the person and club history list heads
/// (lines 0x1165 and 0x116d), the stored month and year (lines 0x1174 and 0x117b), and closes the item. After an
/// error the item stays open.
/// Original: `Staff_Records::save` (0x86ffd0, staff_records.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn staff_records_save(this: usize, save: usize) {
    use staff_records_fields as f;
    let mut z = zip_open_item(save, STAFF_RECORDS_SAVE_ITEM);
    if z == 0 {
        show_error_at(STAFF_RECORDS_SOURCE, 0x1155);
        return;
    }
    covered!("sx20_7 save staff records");
    let records = read_u32(G_NON_PLAYER_COUNT).wrapping_add(16);
    let parts: [(usize, u32, u32, u32); 5] = [
        (read_usize(this + f::MANAGER_RECORDS), MANAGER_RECORD_SIZE as u32, records, 0x115d), // sx20_7: the manager records
        (read_usize(this + f::PERSON_HISTORY_LISTS), 8, read_u32(G_STAFF_COUNT), 0x1165),
        (read_usize(this + f::CLUB_HISTORY_LISTS), 8, read_u32(G_CLUB_COUNT), 0x116d),
        (this + f::CURRENT_MONTH, 2, 1, 0x1174),
        (this + f::CURRENT_YEAR, 2, 1, 0x117b),
    ];
    for (data, size, count, line) in parts {
        if zip_write(data, size, count, z) != count {
            show_error_at(STAFF_RECORDS_SOURCE, line);
            return;
        }
    }
    zip_close(&mut z);
}

/// Comparer for `simulated_stats_load`.
pub(crate) unsafe extern "thiscall" fn compare_simulated_stats_load(this: usize, save: usize) -> u32 {
    // simplification: reads the save item and allocates (cannot run twice); the copy is proven by loading the save
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SIMULATED_STATS_LOAD)(this, save)
}

/// Comparer for `staff_records_load`.
pub(crate) unsafe extern "thiscall" fn compare_staff_records_load(this: usize, save: usize) -> u32 {
    // simplification: reads the save item (cannot run twice); the copy is proven by loading the save
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_STAFF_RECORDS_LOAD)(this, save)
}

/// Comparer for `staff_records_save`.
pub(crate) unsafe extern "thiscall" fn compare_staff_records_save(this: usize, save: usize) {
    // simplification: writes into the save container (cannot run twice); the copy is proven by the save proof
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_STAFF_RECORDS_SAVE)(this, save)
}

// --- sx20_8: writing the shortlists and freeing the shortlist manager and the staff records (shortlist_manager.cpp:
// Shortlist_Manager::save 0x83b370, Shortlist_Manager::~Shortlist_Manager 0x839d90; staff_records.cpp:
// Staff_Records::~Staff_Records 0x8687c0) ---

/// Writes the shortlists into the open save item `item` (the transfer manager's): the by-person pair count and its
/// pairs (8 bytes; lines 0x3b6 and 0x3be), the 16 position list counts (0x3c7) and their capacity (0x3cf), the 32
/// position lists of 12-byte entries, each as long as its count (0x3db), the 9-byte club entries (0x3e5) and each
/// club's 40 slots of 0x25 bytes (0x3f3). An error shows the box and stops writing. The by-club pairs are not written
/// (the load copies and sorts the by-person ones).
/// Original: `Shortlist_Manager::save` (0x83b370, shortlist_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn shortlist_manager_save(this: usize, item: usize) {
    use shortlist_manager_fields as f;
    let write = |data: usize, size: u32, count: u32, line: u32| -> bool {
        if zip_write(data, size, count, item) != count {
            show_error_at(SHORTLIST_MANAGER_SOURCE, line);
            return false;
        }
        true
    };
    if !write(this + f::PAIRS_BY_PERSON_COUNT, 4, 1, 0x3b6) || !write(read_usize(this), 8, read_u32(this + f::PAIRS_BY_PERSON_COUNT), 0x3be) {
        return;
    }
    covered!("sx20_8 save shortlists");
    for k in 0..16 {
        if !write(this + f::POSITION_LIST_COUNTS + 4 * k, 4, 1, 0x3c7) {
            return;
        }
    }
    if !write(this + f::POSITION_LIST_CAPACITY, 4, 1, 0x3cf) {
        return;
    }
    for lists in [f::POSITION_LISTS_BY_PERSON, f::POSITION_LISTS_BY_KEY] {
        for k in 0..16 {
            if !write(read_usize(this + lists + 4 * k), 0xc, read_u32(this + f::POSITION_LIST_COUNTS + 4 * k), 0x3db) { // sx20_8: the position lists
                return;
            }
        }
    }
    if !write(read_usize(this + f::CLUB_SHORTLISTS), SHORTLIST_CLUB_ENTRY_SIZE as u32, read_u32(G_CLUB_COUNT), 0x3e5) {
        return;
    }
    for i in 0..read_i32(G_CLUB_COUNT) {
        let slots = read_usize(read_usize(this + f::CLUB_SHORTLISTS) + SHORTLIST_CLUB_ENTRY_SIZE * i as usize);
        if slots != 0 && !write(slots, SHORTLIST_SLOT_SIZE as u32, SHORTLIST_SLOTS as u32, 0x3f3) {
            return;
        }
    }
}

/// Frees the shortlist manager: when there is a club entry table, each club's slots (the pointer cleared) and the
/// table (cleared); the 32 position lists, the by-person and the by-club pair arrays, each cleared.
/// Original: `Shortlist_Manager::~Shortlist_Manager` (0x839d90, shortlist_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn shortlist_manager_destructor(this: usize) {
    use shortlist_manager_fields as f;
    let free = |at: usize| {
        if read_usize(at) != 0 {
            exe::crt_free(read_usize(at));
            write_usize(at, 0);
        }
    };
    if read_usize(this + f::CLUB_SHORTLISTS) != 0 {
        for i in 0..read_i32(G_CLUB_COUNT) {
            let entry = read_usize(this + f::CLUB_SHORTLISTS) + SHORTLIST_CLUB_ENTRY_SIZE * i as usize;
            exe::crt_free(read_usize(entry));
            write_usize(entry, 0);
        }
        exe::crt_free(read_usize(this + f::CLUB_SHORTLISTS));
        write_usize(this + f::CLUB_SHORTLISTS, 0);
    }
    covered!("sx20_8 shortlist manager freed");
    for k in 0..32 {
        free(this + f::POSITION_LISTS_BY_PERSON + 4 * k);
    }
    free(this);
    free(this + f::PAIRS_BY_CLUB);
}

/// Frees the staff records: the person and club history temporary lists (`FILE_LLIST` destructor and `delete`), the
/// manager records and the two history list head tables; the pointers keep their values.
/// Original: `Staff_Records::~Staff_Records` (0x8687c0, staff_records.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn staff_records_destructor(this: usize) {
    use staff_records_fields as f;
    let destruct: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FILE_LLIST_DESTRUCT);
    for at in [f::PERSON_HISTORY_FILE, f::CLUB_HISTORY_FILE] {
        let list = read_usize(this + at);
        if list != 0 {
            destruct(list);
            exe::crt_operator_delete(list);
        }
    }
    covered!("sx20_8 staff records freed");
    for at in [f::MANAGER_RECORDS, f::PERSON_HISTORY_LISTS, f::CLUB_HISTORY_LISTS] {
        if read_usize(this + at) != 0 {
            exe::crt_free(read_usize(this + at));
        }
    }
}

/// Comparer for `shortlist_manager_save`.
pub(crate) unsafe extern "thiscall" fn compare_shortlist_manager_save(this: usize, item: usize) {
    // simplification: writes into the save item (cannot run twice); the copy is proven by the save proof
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SHORTLIST_MANAGER_SAVE)(this, item)
}

/// Comparer for `shortlist_manager_destructor`.
pub(crate) unsafe extern "thiscall" fn compare_shortlist_manager_destructor(this: usize) {
    // simplification: frees memory (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SHORTLIST_MANAGER_DESTRUCTOR)(this)
}

/// Comparer for `staff_records_destructor`.
pub(crate) unsafe extern "thiscall" fn compare_staff_records_destructor(this: usize) {
    // simplification: frees memory (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_STAFF_RECORDS_DESTRUCTOR)(this)
}

// ---------- sx19b_4: the scout manager in the saved game: the constructor, loading and saving (scout_manager.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\scout_manager.cpp" (the error box) and "scout_manager.dat" (its save archive item).
const SCOUT_MANAGER_CPP: usize = 0xa7b094;
const SCOUT_MANAGER_DAT: usize = 0xa7b0c4;
/// `PLAYER_SEARCH::PLAYER_SEARCH` (0x7ae390) and `PLAYER_SEARCH::~PLAYER_SEARCH` (0x7ae4f0), the vector iterators'
/// element constructor and destructor (thiscall).
const FN_PLAYER_SEARCH_CONSTRUCT: usize = 0x7ae390;
const FN_PLAYER_SEARCH_DESTRUCT: usize = 0x7ae4f0;
/// `PLAYER_SEARCH::load` (0x7b17e0) and `PLAYER_SEARCH::save` (0x7b2360): thiscall(search, archive item), ret 4.
const FN_PLAYER_SEARCH_LOAD: usize = 0x7b17e0;
const FN_PLAYER_SEARCH_SAVE: usize = 0x7b2360;
/// The 1080 exe's no-CD patch in this constructor: the drive type's `jne` and the found test.
const SCOUT_MANAGER_CD_DRIVE_TYPE_JUMP: usize = 0x7f67d1;
const SCOUT_MANAGER_CD_FOUND_TEST: usize = 0x7f6815;
/// Ten player searches for each of the sixteen human managers (0x2b0 bytes each).
const SCOUT_MANAGER_SEARCHES: u32 = 0xa0;

/// A new array of `count` player searches (`operator new` with the count in the dword before them, each built by
/// `PLAYER_SEARCH::PLAYER_SEARCH`); out of memory: the scout_manager.cpp "Error" box at `line`, the fatal cleanup and
/// `exit(-1)`.
unsafe fn scout_manager_new_searches(count: u32, line: u32) -> usize {
    let block = exe::crt_operator_new(count.wrapping_mul(0x2b0).wrapping_add(4));
    if block != 0 {
        write_u32(block, count);
        exe::crt_vector_constructor_iterator(block + 4, 0x2b0, count, FN_PLAYER_SEARCH_CONSTRUCT, FN_PLAYER_SEARCH_DESTRUCT);
        return block + 4;
    }
    show_error_at(SCOUT_MANAGER_CPP, line);
    exe::game_fatal_cleanup();
    exe::shared_noop_ret0_5a8f60();
    exe::crt_exit(-1);
    0
}

/// Builds the scout manager: no compare players, the game CD required, no edit sessions, then the saved state or 160
/// fresh player searches.
///
/// `SCOUT_MANAGER::SCOUT_MANAGER(save)`, from creating the game (0x828a9a, no save) and from loading it (0x82bb1a): the
/// compare players 1 and 2 of the 16 human managers (+0x68 and +0xa8, 16 dwords each) zeroed; the game CD required
/// (`require_game_cd`, honouring the 1080 no-CD patch at 0x7f67d1/0x7f6815); the 16 edit sessions
/// (`scout_manager_fields::EDIT_SESSIONS`) zeroed. With a save of data version 0x3e025 or later (`G_GAME_DATA_VERSION`,
/// absolute value) whose `SCOUT_MANAGER::load` answers, nothing more. Otherwise 160 searches (+8 = 0xa0), no scout
/// requests (`SCOUT_REQUESTS`, capacity +0x60 and `SCOUT_REQUEST_COUNT` = 0), the array at +0 (out of memory: the box
/// at line 0x65 and `exit(-1)`), and for human manager m (the person `G_STAFF_COUNT` − 16 + m) his 10 lists k: owner m
/// (`set_manager`), slot k (`set_slot_index`), type 1, 2, 3 and then 4 (short list, player search, staff search and
/// scouts; `set_list_type`) and the translated list name at +0xb (`scout_manager_write_list_name`, 100 bytes); his
/// selected list (`SELECTED_LISTS` + m) = 1. Returns this.
/// Original: `SCOUT_MANAGER::SCOUT_MANAGER` (0x7f6760, scout_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_scout_manager(this: usize, save: usize) -> usize {
    for m in 0..16 {
        write_u32(this + 0x68 + m * 4, 0); // compare player 1 of human manager m
        write_u32(this + 0xa8 + m * 4, 0); // compare player 2
    }
    require_game_cd(SCOUT_MANAGER_CD_DRIVE_TYPE_JUMP as *const u8, SCOUT_MANAGER_CD_FOUND_TEST as *const u8);
    for m in 0..16 {
        write_u32(this + scout_manager_fields::EDIT_SESSIONS + m * 4, 0);
    }
    if save != 0 && read_i32(G_GAME_DATA_VERSION).wrapping_abs() >= 0x3e025 && scout_manager_load(this, save) != 0 {
        return this;
    }
    covered!("sx19b_4 searches built");
    write_u32(this + 8, SCOUT_MANAGER_SEARCHES);
    write_u32(this + scout_manager_fields::SCOUT_REQUEST_COUNT, 0);
    write_u32(this + 0x60, 0); // the scout request capacity
    write_u32(this + scout_manager_fields::SCOUT_REQUESTS, 0);
    let searches = scout_manager_new_searches(SCOUT_MANAGER_SEARCHES, 0x65);
    write_usize(this, searches);
    for m in 0..16usize {
        let manager = staff_at((m as i32 + read_i32(G_STAFF_COUNT) - 16) as isize).addr();
        for k in 0..10u8 {
            let s = searches + (m * 10 + k as usize) * 0x2b0;
            set_manager(s, manager);
            set_slot_index(s, k as i8);
            set_list_type(s, match k { 0 => 1, 1 => 2, 2 => 3, _ => 4 }); // sx19b_4: the list types
            scout_manager_write_list_name(k as u32, s + 0xb, 100); // the list name (+0xb)
        }
        write_u8(this + scout_manager_fields::SELECTED_LISTS + m, 1);
    }
    this
}

/// Comparer for `new_scout_manager`: the CD check, the allocations and the searches' load run once, so only the
/// original runs; checked afterwards on a new game: 160 searches, no requests, each human's selected list 1.
pub(crate) unsafe extern "thiscall" fn compare_new_scout_manager(this: usize, save: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_SCOUT_MANAGER)(this, save);
    let ok = save != 0 || (r == this && read_usize(this) != 0 && read_u32(this + 8) == SCOUT_MANAGER_SEARCHES
        && read_u32(this + scout_manager_fields::SCOUT_REQUEST_COUNT) == 0
        && (0..16).all(|m| read_u8(this + scout_manager_fields::SELECTED_LISTS + m) == 1));
    SCOREBOARD.record(ok, || format!("new_scout_manager({:#x}): searches {} at {:#x}", this, read_u32(this + 8), read_usize(this)));
    r
}

/// Reads scout_manager.dat from a save archive into the search array, the scout request array and the selected lists.
///
/// `SCOUT_MANAGER::load(archive)`, from the constructor with a save: the item "scout_manager.dat" (`exe::zopen`,
/// reading); the search count (+8): none leaves +0 null, otherwise a new array (out of memory: the box at line 0x37b
/// and `exit(-1)`) and each search read (`PLAYER_SEARCH::load`; failing: the box at line 0x383, the item closed and 0);
/// the request count (`SCOUT_REQUEST_COUNT`, also the capacity +0x60) and, with any, a new array of 17-byte requests
/// (`exe::crt_malloc`) read whole; the 16 selected list bytes (`SELECTED_LISTS`). The item is closed and 1 returned.
/// No archive (line 0x361) or no item (0x369): the box and 0. A short read: the box with the field's line (0x370,
/// 0x3b3: the item closed; 0x38f, 0x39f, 0x3a7: the item left open, a defect of the original) and 0.
/// Original: `SCOUT_MANAGER::load` (0x7f7bb0, scout_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn scout_manager_load(this: usize, archive: usize) -> u32 {
    if archive == 0 {
        show_error_at(SCOUT_MANAGER_CPP, 0x361);
        return 0;
    }
    let mut item = exe::zopen(archive, SCOUT_MANAGER_DAT, 0, 0x16, 4);
    if item == 0 {
        show_error_at(SCOUT_MANAGER_CPP, 0x369);
        return 0;
    }
    let fail_and_close = |item: &mut usize, line: u32| {
        show_error_at(SCOUT_MANAGER_CPP, line);
        exe::zclose(item);
        0
    };
    if exe::zread(this + 8, 4, 1, item) != 1 {
        return fail_and_close(&mut item, 0x370);
    }
    let count = read_i32(this + 8);
    if count < 1 {
        write_usize(this, 0);
    } else {
        let searches = scout_manager_new_searches(count as u32, 0x37b);
        write_usize(this, searches);
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_PLAYER_SEARCH_LOAD);
        let mut k = 0i32;
        while k < read_i32(this + 8) {
            if load(searches + k as usize * 0x2b0, item) == 0 {
                return fail_and_close(&mut item, 0x383);
            }
            k += 1;
        }
    }
    if exe::zread(this + scout_manager_fields::SCOUT_REQUEST_COUNT, 4, 1, item) != 1 {
        show_error_at(SCOUT_MANAGER_CPP, 0x38f);
        return 0;
    }
    let requests = read_u32(this + scout_manager_fields::SCOUT_REQUEST_COUNT);
    write_u32(this + 0x60, requests); // the scout request capacity
    if requests == 0 {
        write_usize(this + scout_manager_fields::SCOUT_REQUESTS, 0);
    } else {
        covered!("sx19b_4 scout requests loaded");
        let array = exe::crt_malloc(requests.wrapping_mul(0x11));
        write_usize(this + scout_manager_fields::SCOUT_REQUESTS, array);
        if array == 0 {
            show_error_at(SCOUT_MANAGER_CPP, 0x39f);
            return 0;
        }
        if exe::zread(array, 0x11, requests, item) != read_u32(this + scout_manager_fields::SCOUT_REQUEST_COUNT) {
            show_error_at(SCOUT_MANAGER_CPP, 0x3a7);
            return 0;
        }
    }
    if exe::zread(this + scout_manager_fields::SELECTED_LISTS, 1, 0x10, item) != 0x10 {
        return fail_and_close(&mut item, 0x3b3);
    }
    exe::zclose(&mut item);
    1
}

/// Comparer for `scout_manager_load`: it reads the save, so only the original runs; checked afterwards: the capacity
/// equals the request count.
pub(crate) unsafe extern "thiscall" fn compare_scout_manager_load(this: usize, archive: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SCOUT_MANAGER_LOAD)(this, archive);
    let (n, c) = (read_u32(this + scout_manager_fields::SCOUT_REQUEST_COUNT), read_u32(this + 0x60));
    SCOREBOARD.record(r == 0 || n == c, || format!("scout_manager_load({:#x}): {} requests, capacity {}", this, n, c));
    r
}

/// Writes the search array, the scout request array and the selected lists to scout_manager.dat in a save archive.
///
/// `SCOUT_MANAGER::save(archive)`, from saving the game (0x82ea57): the item "scout_manager.dat" (`exe::zopen`,
/// writing); the search count (+8) and each search (`PLAYER_SEARCH::save`); the request count
/// (`SCOUT_REQUEST_COUNT`) and the requests (17 bytes each; neither write is checked); the 16 selected list bytes
/// (`SELECTED_LISTS`). The item is closed and 1 returned. No archive (line 0x3ce) or no item (0x3d6): the box and 0;
/// a short write of the count (0x3dd), a search that fails (0x3eb) or a short write of the lists (0x3f9): the box, the
/// item closed and 0.
/// Original: `SCOUT_MANAGER::save` (0x7f8020, scout_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn scout_manager_save(this: usize, archive: usize) -> u32 {
    if archive == 0 {
        show_error_at(SCOUT_MANAGER_CPP, 0x3ce);
        return 0;
    }
    let mut item = exe::zopen(archive, SCOUT_MANAGER_DAT, 1, 0x16, 4);
    if item == 0 {
        show_error_at(SCOUT_MANAGER_CPP, 0x3d6);
        return 0;
    }
    let fail_and_close = |item: &mut usize, line: u32| {
        show_error_at(SCOUT_MANAGER_CPP, line);
        exe::zclose(item);
        0
    };
    if exe::zwrite(this + 8, 4, 1, item) != 1 {
        return fail_and_close(&mut item, 0x3dd);
    }
    let save: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_PLAYER_SEARCH_SAVE);
    let mut k = 0i32;
    while k < read_i32(this + 8) {
        if save(read_usize(this) + k as usize * 0x2b0, item) == 0 {
            return fail_and_close(&mut item, 0x3eb);
        }
        k += 1;
    }
    exe::zwrite(this + scout_manager_fields::SCOUT_REQUEST_COUNT, 4, 1, item);
    exe::zwrite(read_usize(this + scout_manager_fields::SCOUT_REQUESTS), 0x11, read_u32(this + scout_manager_fields::SCOUT_REQUEST_COUNT), item);
    if exe::zwrite(this + scout_manager_fields::SELECTED_LISTS, 1, 0x10, item) != 0x10 { // sx19b_4: the selected lists written
        return fail_and_close(&mut item, 0x3f9);
    }
    exe::zclose(&mut item);
    1
}

/// Comparer for `scout_manager_save`: it writes the save, so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_scout_manager_save(this: usize, archive: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SCOUT_MANAGER_SAVE)(this, archive)
}

// ---------- cx04_2: the Intertoto and UEFA cups' own data in the saved game (intertoto_cup.cpp, uefa_cup.cpp) ----------

/// Reads the Intertoto Cup's own data from the saved game: whether its winners were already passed into the UEFA Cup
/// (`intertoto_cup::WINNERS_SENT_TO_UEFA`, 4 bytes; `exe::crt_fread`). A short read shows the intertoto_cup.cpp box
/// (line 0x2d5) and returns 0; otherwise 1.
/// Original: `IntertotoCup::load_extra_data` (0x633eb0, intertoto_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn intertoto_cup_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + intertoto_cup::WINNERS_SENT_TO_UEFA, 4, 1, file) != 1 {
        show_error_at(0x9e9e14, 0x2d5); // intertoto_cup.cpp
        return 0;
    }
    covered!("cx04_2 intertoto data loaded");
    1
}

/// Writes the Intertoto Cup's own data to the saved game: the winners-passed flag (`intertoto_cup::WINNERS_SENT_TO_UEFA`,
/// 4 bytes; `exe::crt_fwrite`, unchecked). Returns the write's count.
/// Original: `IntertotoCup::save_extra_data` (0x633f50, intertoto_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn intertoto_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx04_2 intertoto data saved");
    exe::crt_fwrite(this + intertoto_cup::WINNERS_SENT_TO_UEFA, 4, 1, file)
}

/// Reads the UEFA Cup's own data from the saved game: when the saved game's data version (`G_GAME_DATA_VERSION`,
/// absolute value) is above 0x3e003, the count of clubs in the preliminary round (`uefa_cup::PRELIMINARY_CLUB_COUNT`, 1
/// byte; `exe::crt_fread`, unchecked); in older saves that byte becomes 0. Returns 1.
/// Original: `UefaCup::load_extra_data` (0x903300, uefa_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn uefa_cup_load_extra_data(this: usize, file: usize) -> u32 {
    if read_i32(G_GAME_DATA_VERSION).wrapping_abs() > 0x3e003 {
        covered!("cx04_2 uefa cup data loaded");
        exe::crt_fread(this + uefa_cup::PRELIMINARY_CLUB_COUNT, 1, 1, file);
    } else {
        write_u8(this + uefa_cup::PRELIMINARY_CLUB_COUNT, 0);
    }
    1
}

pub(crate) unsafe extern "thiscall" fn compare_intertoto_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_INTERTOTO_CUP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("intertoto_cup_load_extra_data", this, file, &[(intertoto_cup::WINNERS_SENT_TO_UEFA, 4)], || o(this, file), || intertoto_cup_load_extra_data(this, file))
}

/// Comparer for `intertoto_cup_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_intertoto_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_INTERTOTO_CUP_SAVE_EXTRA_DATA)(this, file)
}

pub(crate) unsafe extern "thiscall" fn compare_uefa_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_UEFA_CUP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("uefa_cup_load_extra_data", this, file, &[(uefa_cup::PRELIMINARY_CLUB_COUNT, 1)], || o(this, file), || uefa_cup_load_extra_data(this, file))
}

// ---------- cx04_3: the UEFA Cup's own data and the FIFA ranking table in the saved game (uefa_cup.cpp, fifa_rankings.cpp) ----------

/// Writes the UEFA Cup's own data to the saved game: the count of clubs in the preliminary round
/// (`uefa_cup::PRELIMINARY_CLUB_COUNT`, 1 byte; `exe::crt_fwrite`, unchecked). Returns the write's count.
/// Original: `UefaCup::save_extra_data` (0x903340, uefa_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn uefa_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx04_3 uefa cup data saved");
    exe::crt_fwrite(this + uefa_cup::PRELIMINARY_CLUB_COUNT, 1, 1, file)
}

/// The file of the FIFA ranking table inside the saved game's archive.
const FIFA_RANKINGS_DAT: usize = 0x9c752c; // "fifa_rankings.dat"
/// fifa_rankings.cpp, for the error boxes.
const FIFA_RANKINGS_CPP: usize = 0x9c74f4;

/// zclose (`FN_ZCLOSE`, cdecl) with the value it leaves in eax, which the save passes on.
unsafe fn zclose_result(file: *mut usize) -> u32 {
    let f: unsafe extern "C" fn(*mut usize) -> u32 = core::mem::transmute(FN_ZCLOSE);
    f(file)
}

/// Writes the FIFA ranking table into fifa_rankings.dat of the saved game's archive, as `fifa_rankings_load_dat` reads
/// it: the file opened for writing (`exe::zopen`(archive, name, 1, 0x16, 4); none: the box at line 0x299); the table,
/// `G_NATION_COUNT` entries of 0x2c bytes in one write (short: line 0x2a0); for each nation the results count
/// (`fifa_ranking_entry::HISTORY_COUNT`, 2 bytes; short: line 0x2aa) and the history (`HISTORY`, count × 5 bytes, a
/// write even when the count is 0; short: line 0x2b1); the rollover month (`fifa_rankings_fields::ROLLOVER_MONTH`, 1
/// byte; line 0x2b9) and the date of the last update (`LAST_UPDATE_DATE`, 8 bytes; line 0x2c0); then the file closed
/// (`FN_ZCLOSE`), whose result it returns. Every write is `exe::zwrite`(source, size, count, file), cdecl.
///
/// Defect of the original: after an error box the file is left open (no zclose) and the routine returns what the box
/// left in eax (the copy returns 0 there).
/// Original: `FIFA_RANKINGS::save_dat` (0x58dae0, fifa_rankings.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fifa_rankings_save_dat(this: usize, archive: usize) -> u32 {
    let mut file = exe::zopen(archive, FIFA_RANKINGS_DAT, 1, 0x16, 4);
    if file == 0 {
        show_error_at(FIFA_RANKINGS_CPP, 0x299);
        return 0;
    }
    let nations = read_i32(G_NATION_COUNT);
    if exe::zwrite(read_usize(this), 0x2c, nations as u32, file) != nations as u32 {
        show_error_at(FIFA_RANKINGS_CPP, 0x2a0);
        return 0;
    }
    let mut i = 0i32;
    while i < read_i32(G_NATION_COUNT) {
        let e = read_usize(this) + i as usize * 0x2c;
        if exe::zwrite(e + fifa_ranking_entry::HISTORY_COUNT, 2, 1, file) != 1 {
            show_error_at(FIFA_RANKINGS_CPP, 0x2aa);
            return 0;
        }
        let count = read_i16(e + fifa_ranking_entry::HISTORY_COUNT) as i32;
        if exe::zwrite(read_usize(e + fifa_ranking_entry::HISTORY), 5, count as u32, file) as i32 != read_i16(read_usize(this) + i as usize * 0x2c + fifa_ranking_entry::HISTORY_COUNT) as i32 {
            show_error_at(FIFA_RANKINGS_CPP, 0x2b1);
            return 0;
        }
        i += 1;
    }
    if exe::zwrite(this + fifa_rankings_fields::ROLLOVER_MONTH, 1, 1, file) != 1 {
        show_error_at(FIFA_RANKINGS_CPP, 0x2b9);
        return 0;
    }
    if exe::zwrite(this + fifa_rankings_fields::LAST_UPDATE_DATE, 8, 1, file) != 1 {
        show_error_at(FIFA_RANKINGS_CPP, 0x2c0);
        return 0;
    }
    covered!("cx04_3 fifa rankings saved");
    zclose_result(&mut file)
}

/// Reads the FIFA ranking table from fifa_rankings.dat of the saved game's archive (the constructor's load): the file
/// opened for reading (`exe::zopen`(archive, name, 0, 0x16, 4); none: the box at line 0x23a); the table allocated
/// (`exe::crt_malloc` of `G_NATION_COUNT` × 0x2c, into +0; none: line 0x242) and read in one go (short: line 0x249);
/// for each nation the saved results count into `fifa_ranking_entry::HISTORY_CAPACITY` (2 bytes; short: line 0x253),
/// copied to `HISTORY_COUNT`; with no results the history pointer is cleared, otherwise the history is allocated
/// (count × 5 bytes, into `HISTORY`; none: line 0x261) and read (short: line 0x268); then the rollover month (1 byte;
/// line 0x276) and the date of the last update (8 bytes; line 0x27d). Every read is `exe::zread`(dest, size, count,
/// file), cdecl. Closes the file (`exe::zclose`) and returns 1; after an error box, 0.
///
/// Defect of the original: after an error box the file is left open (no zclose).
/// Original: `FIFA_RANKINGS::load_dat` (0x58d7a0, fifa_rankings.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fifa_rankings_load_dat(this: usize, archive: usize) -> u32 {
    let mut file = exe::zopen(archive, FIFA_RANKINGS_DAT, 0, 0x16, 4);
    if file == 0 {
        show_error_at(FIFA_RANKINGS_CPP, 0x23a);
        return 0;
    }
    let table = exe::crt_malloc((read_i32(G_NATION_COUNT) * 0x2c) as u32);
    write_usize(this, table);
    if table == 0 {
        show_error_at(FIFA_RANKINGS_CPP, 0x242);
        return 0;
    }
    let nations = read_i32(G_NATION_COUNT);
    if exe::zread(table, 0x2c, nations as u32, file) != read_i32(G_NATION_COUNT) as u32 {
        show_error_at(FIFA_RANKINGS_CPP, 0x249);
        return 0;
    }
    let mut i = 0i32;
    while i < read_i32(G_NATION_COUNT) {
        let e = read_usize(this) + i as usize * 0x2c;
        if exe::zread(e + fifa_ranking_entry::HISTORY_CAPACITY, 2, 1, file) != 1 {
            show_error_at(FIFA_RANKINGS_CPP, 0x253);
            return 0;
        }
        write_i16(e + fifa_ranking_entry::HISTORY_COUNT, read_i16(e + fifa_ranking_entry::HISTORY_CAPACITY));
        let count = read_i16(e + fifa_ranking_entry::HISTORY_CAPACITY);
        if count == 0 {
            write_usize(e + fifa_ranking_entry::HISTORY, 0);
        } else {
            let history = exe::crt_malloc((count as i32 * 5) as u32);
            write_usize(e + fifa_ranking_entry::HISTORY, history);
            if history == 0 {
                show_error_at(FIFA_RANKINGS_CPP, 0x261);
                return 0;
            }
            if exe::zread(history, 5, count as i32 as u32, file) as i32 != read_i16(e + fifa_ranking_entry::HISTORY_CAPACITY) as i32 {
                show_error_at(FIFA_RANKINGS_CPP, 0x268);
                return 0;
            }
        }
        i += 1;
    }
    if exe::zread(this + fifa_rankings_fields::ROLLOVER_MONTH, 1, 1, file) != 1 {
        show_error_at(FIFA_RANKINGS_CPP, 0x276);
        return 0;
    }
    if exe::zread(this + fifa_rankings_fields::LAST_UPDATE_DATE, 8, 1, file) != 1 {
        show_error_at(FIFA_RANKINGS_CPP, 0x27d);
        return 0;
    }
    covered!("cx04_3 fifa rankings loaded");
    exe::zclose(&mut file);
    1
}

/// Comparer for `uefa_cup_save_extra_data`: it writes the saved game; only the original runs (the save proof).
pub(crate) unsafe extern "thiscall" fn compare_uefa_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_UEFA_CUP_SAVE_EXTRA_DATA)(this, file)
}

/// Comparer for `fifa_rankings_save_dat`: it writes the saved game; only the original runs (the save proof).
pub(crate) unsafe extern "thiscall" fn compare_fifa_rankings_save_dat(this: usize, archive: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_FIFA_RANKINGS_SAVE_DAT)(this, archive)
}

/// Comparer for `fifa_rankings_load_dat`: it opens and reads the archive (it cannot run twice); only the original, with
/// the plan when it returns 1: a table, and in each nation the results count equal to the capacity, with a history
/// exactly when the count is not 0.
pub(crate) unsafe extern "thiscall" fn compare_fifa_rankings_load_dat(this: usize, archive: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_FIFA_RANKINGS_LOAD_DAT)(this, archive);
    if r != 1 {
        return r;
    }
    let table = read_usize(this);
    let bad = (0..read_i32(G_NATION_COUNT)).find(|&i| {
        let e = table + i as usize * 0x2c;
        let count = read_i16(e + fifa_ranking_entry::HISTORY_COUNT);
        count != read_i16(e + fifa_ranking_entry::HISTORY_CAPACITY) || (count == 0) != (read_usize(e + fifa_ranking_entry::HISTORY) == 0)
    });
    SCOREBOARD.record(table != 0 && bad.is_none(), || format!("fifa_rankings_load_dat({:#x}): table {:#x}, nation {:?} with count and capacity apart", this, table, bad));
    r
}

// ---------- cx05_14: the European Championship, mini cup and mini league data written to the saved game ----------

/// The European Championship's seeded list (16 entries of 5 bytes) and its seeding date (`EURO_CHAMP_SEEDING_DAY`,
/// `EURO_CHAMP_SEEDING_YEAR_OFFSET`).
const EURO_CHAMP_SEEDED_LIST: usize = 0xee;

/// Writes the European Championship's own data into its temporary file: the seeded list (`exe::crt_fwrite` of 16
/// entries of 5 bytes), then the seeding day and the seeding year offset (2 bytes each), in the order the load reads
/// them. Returns the last fwrite's result (the original leaves it in eax).
/// Original: `EuroChamp::save_extra_data` (0x57c5d0, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 euro saved");
    exe::crt_fwrite(this + EURO_CHAMP_SEEDED_LIST, 5, 0x10, file);
    exe::crt_fwrite(this + EURO_CHAMP_SEEDING_DAY, 2, 1, file); // cx05_14: the seeding day
    exe::crt_fwrite(this + EURO_CHAMP_SEEDING_YEAR_OFFSET, 2, 1, file)
}

/// Writes the mini cup's own data into its temporary file: the start date (8 bytes) and the tie rules word (2 bytes).
/// Returns the last fwrite's result.
/// Original: `MiniCup::save_extra_data` (0x7664c0, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 mini cup saved");
    exe::crt_fwrite(this + 0xb2, 8, 1, file); // cx05_14: the mini cup's start date
    exe::crt_fwrite(this + 0xba, 2, 1, file) // the tie rules word
}

/// Writes the mini league's own data into its temporary file: the start date (8 bytes). Returns the fwrite's result.
/// Original: `MiniLeague::save_extra_data` (0x766d90, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_league_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 mini league saved");
    exe::crt_fwrite(this + 0xee, 8, 1, file) // cx05_14: the mini league's start date
}

/// Comparers of the writers: they write the saved game (they cannot run twice), so only the original runs; the copy
/// is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_SAVE_EXTRA_DATA)(this, file)
}

pub(crate) unsafe extern "thiscall" fn compare_mini_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_SAVE_EXTRA_DATA)(this, file)
}

pub(crate) unsafe extern "thiscall" fn compare_mini_league_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_LEAGUE_SAVE_EXTRA_DATA)(this, file)
}

// ---------- cx05_15: the European Championship, mini cup and mini league data read from the saved game ----------

/// Reads the European Championship's own data from its temporary file: the seeded list (`exe::crt_fread` of 16
/// entries of 5 bytes at +0xee; short: the box at line 0x404 and 0), the seeding day (2 bytes; short: line 0x40c and
/// 0) and the seeding year offset (2 bytes; short: line 0x413 and 0). Returns 1.
/// Original: `EuroChamp::load_extra_data` (0x57c480, euro_champ.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + 0xee, 5, 0x10, file) != 0x10 { // cx05_15: the 16 seeded nations
        show_error_at(0x9c4638, 0x404);
        return 0;
    }
    if exe::crt_fread(this + EURO_CHAMP_SEEDING_DAY, 2, 1, file) != 1 {
        show_error_at(0x9c4638, 0x40c);
        return 0;
    }
    if exe::crt_fread(this + EURO_CHAMP_SEEDING_YEAR_OFFSET, 2, 1, file) != 1 {
        show_error_at(0x9c4638, 0x413);
        return 0;
    }
    covered!("cx05_15 euro loaded");
    1
}

/// Reads the mini cup's own data from its temporary file: the start date (8 bytes at +0xb2) and the tie rules word (2
/// bytes at +0xba); a short read shows the box (lines 0x13b and 0x143) and ends the game (`fatal_error_at`). Returns 1.
/// Original: `MiniCup::load_extra_data` (0x766380, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + 0xb2, 8, 1, file) != 1 { // cx05_15: the mini cup's start date
        fatal_error_at(0xa5ab00, 0x13b);
    }
    if exe::crt_fread(this + 0xba, 2, 1, file) != 1 {
        fatal_error_at(0xa5ab00, 0x143);
    }
    covered!("cx05_15 mini cup loaded");
    1
}

/// Reads the mini league's own data from its temporary file: the start date (8 bytes at +0xee); short: the box at line
/// 0x116 and 0. Returns 1.
/// Original: `MiniLeague::load_extra_data` (0x766cf0, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_league_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + 0xee, 8, 1, file) != 1 { // cx05_15: the mini league's start date
        show_error_at(0xa5ab3c, 0x116);
        return 0;
    }
    covered!("cx05_15 mini league loaded");
    1
}

/// Comparers of the readers: side by side with the file put back at its position (the same bytes read twice), the
/// fields, the result and the final position (`compare_cup_extra_data_load` of cx02_13).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("euro_champ_load_extra_data", this, file, &[(0xee, 0x54)], || o(this, file), || euro_champ_load_extra_data(this, file))
}

pub(crate) unsafe extern "thiscall" fn compare_mini_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("mini_cup_load_extra_data", this, file, &[(0xb2, 0xa)], || o(this, file), || mini_cup_load_extra_data(this, file))
}

pub(crate) unsafe extern "thiscall" fn compare_mini_league_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_LEAGUE_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("mini_league_load_extra_data", this, file, &[(0xee, 8)], || o(this, file), || mini_league_load_extra_data(this, file))
}

// ---------- cx05_16: the friendly mini cup and mini league rebuilt from the saved game (mini_cup.cpp, mini_league.cpp) ----------

/// Builds a mini cup from the saved game: Cup::Cup (`exe::new_cup`), the start date (+0xb2) constructed
/// (`exe::date_date_54a110`), the mini cup's vtable 0x96d8ac, the competition record and the cup's state read from its
/// temporary file (`exe::cup_load_from_disk`(this, 1); the result is not read). Returns this.
/// Original: `MiniCup::MiniCup` (0x765e30, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_mini_cup(this: usize, record: usize) -> usize {
    exe::new_cup(this);
    exe::date_date_54a110(this + 0xb2); // the start date
    write_usize(this, 0x96d8ac); // the mini cup's vtable
    write_usize(this + league::COMPETITION, record); // cx05_16: the mini cup's competition record
    covered!("cx05_16 mini cup loaded");
    exe::cup_load_from_disk(this, 1);
    this
}

/// Builds a mini league from the saved game: League::League (`exe::new_league`), the start date (+0xee) constructed,
/// the mini league's vtable 0x96d94c, 4 clubs, 3 rounds, the competition record and the league's state read from its
/// temporary file (`exe::league_load_from_temp_file`(this, 1); 0: the box at line 0x85). Returns this.
/// Original: `MiniLeague::MiniLeague` (0x766800, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_mini_league(this: usize, record: usize) -> usize {
    exe::new_league(this);
    exe::date_date_54a110(this + 0xee); // the start date
    write_usize(this, 0x96d94c); // cx05_16: the mini league's vtable
    write_u16(this + league::CLUB_COUNT, 4);
    write_u16(this + league::ROUND_COUNT, 3);
    write_usize(this + league::COMPETITION, record);
    if exe::league_load_from_temp_file(this, 1) == 0 {
        show_error_at(0xa5ab3c, 0x85);
    }
    covered!("cx05_16 mini league loaded");
    this
}

/// Comparers of the two loaders: they read the temporary file and allocate (they cannot run twice); only the original
/// runs, then the plan: this, the vtable and the record.
pub(crate) unsafe extern "thiscall" fn compare_load_mini_cup(this: usize, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_LOAD_MINI_CUP)(this, record);
    let ok = r == this && read_usize(this) == 0x96d8ac && read_usize(this + league::COMPETITION) == record;
    SCOREBOARD.record(ok, || format!("load_mini_cup({:#x}): vtable {:#x}", this, read_usize(this)));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_load_mini_league(this: usize, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_LOAD_MINI_LEAGUE)(this, record);
    let ok = r == this && read_usize(this) == 0x96d94c && read_usize(this + league::COMPETITION) == record;
    SCOREBOARD.record(ok, || format!("load_mini_league({:#x}): vtable {:#x}", this, read_usize(this)));
    r
}

// ---------- cx06_2: the European Championship qualifiers' own data in the saved game (euro_champ_qual.cpp) ----------

/// `fgetpos` of the CRT (cdecl: the stream and the position to fill, 8 bytes); 0 on success.
const FN_CRT_FGETPOS: usize = 0x946c1e;
/// `fsetpos` of the CRT (cdecl: the stream and the position to go back to, 8 bytes); 0 on success.
const FN_CRT_FSETPOS: usize = 0x946c06;

/// Reads the European Championship qualifiers' own data from the saved game: the count of stored group results, each
/// result (a fixture record, `fixture::SIZE` bytes) with its pointers rebuilt from the ids (the home and away clubs
/// `club_at`, the competition record `club_comp_record`, the stadium `G_STADIUM_TABLE` + `stadium::SIZE` × id or null for
/// −1) and added to the results list (+0x10, `exe::llist_add_tail`), then the hosts count (+0xf6, 1 byte) and the
/// qualified flag (+0xfb, 4 bytes). A short read, or a result with no home club, away club or competition (id −1), shows
/// the euro_champ_qual.cpp box (lines 0x64a, 0x652, 0x65a, 0x661, 0x669, 0x683, 0x68a) and returns 0; otherwise 1.
/// Original: `EuroChampQual::load_extra_data` (0x580130, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_load_extra_data(this: usize, file: usize) -> u32 {
    let mut count = 0i32;
    if exe::crt_fread(&mut count as *mut i32 as usize, 4, 1, file) != 1 {
        show_error_at(0x9c4674, 0x64a); // euro_champ_qual.cpp
        return 0;
    }
    let mut result = [0u8; fixture::SIZE];
    let f = result.as_mut_ptr() as usize;
    for _ in 0..count.max(0) {
        if exe::crt_fread(f, fixture::SIZE as u32, 1, file) != 1 {
            show_error_at(0x9c4674, 0x652);
            return 0;
        }
        let home = read_i32(f + fixture::HOME_CLUB_ID);
        if home == -1 {
            show_error_at(0x9c4674, 0x65a);
            return 0;
        }
        write_usize(f + fixture::HOME_CLUB, club_at(home as isize).addr());
        let away = read_i32(f + fixture::AWAY_CLUB_ID);
        if away == -1 {
            show_error_at(0x9c4674, 0x661);
            return 0;
        }
        write_usize(f + fixture::AWAY_CLUB, club_at(away as isize).addr());
        let comp = read_i32(f + fixture::COMP_ID);
        if comp == -1 {
            show_error_at(0x9c4674, 0x669);
            return 0;
        }
        write_usize(f + fixture::COMPETITION, club_comp_record(comp as usize));
        let stadium = read_i32(f + fixture::STADIUM_ID);
        write_usize(f + fixture::STADIUM, if stadium == -1 { 0 } else { read_usize(G_STADIUM_TABLE).wrapping_add((stadium as usize).wrapping_mul(stadium::SIZE)) });
        covered!("cx06_2 qualifiers result loaded");
        exe::llist_add_tail(read_usize(this + 0x10), f, fixture::SIZE as u32); // the stored group results
    }
    covered!("cx06_2 qualifiers data loaded");
    if exe::crt_fread(this + euro_champ_qual::GROUP_FORMAT, 1, 1, file) != 1 {
        show_error_at(0x9c4674, 0x683);
        return 0;
    }
    if exe::crt_fread(this + 0xfb, 4, 1, file) != 1 { // the qualified flag
        show_error_at(0x9c4674, 0x68a);
        return 0;
    }
    1
}

/// Writes the European Championship qualifiers' own data to the saved game: a count placeholder (0), each stored group
/// result (the results list +0x10 from its head, `list_rewind` and `exe::llist_get_next`; `fixture::SIZE` bytes each,
/// unchecked), then the real count over the placeholder (the stream position saved and restored with fgetpos/fsetpos),
/// the hosts count (+0xf6, 1 byte) and the qualified flag (+0xfb, 4 bytes). A failed position or write shows the
/// euro_champ_qual.cpp box (lines 0x6a2, 0x6ac, 0x6bb, 0x6c2, 0x6c7, 0x6ce, 0x6d5, 0x6dc) and returns 0 (the original
/// leaves the box's eax); otherwise 1 (the last write's count).
/// Original: `EuroChampQual::save_extra_data` (0x580410, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_save_extra_data(this: usize, file: usize) -> u32 {
    let getpos: unsafe extern "C" fn(usize, *mut i64) -> i32 = core::mem::transmute(FN_CRT_FGETPOS);
    let setpos: unsafe extern "C" fn(usize, *const i64) -> i32 = core::mem::transmute(FN_CRT_FSETPOS);
    let mut count = 0i32;
    let (mut count_at, mut end) = (0i64, 0i64);
    let fail = |row: u32| {
        show_error_at(0x9c4674, row); // euro_champ_qual.cpp
        0
    };
    if getpos(file, &mut count_at) != 0 {
        return fail(0x6a2);
    }
    if exe::crt_fwrite(&count as *const i32 as usize, 4, 1, file) != 1 {
        return fail(0x6ac);
    }
    let results = read_usize(this + 0x10); // the stored group results
    list_rewind(results);
    loop {
        let item = exe::llist_get_next(results);
        if item == 0 {
            break;
        }
        covered!("cx06_2 qualifiers result saved");
        exe::crt_fwrite(item, fixture::SIZE as u32, 1, file);
        count += 1;
    }
    if getpos(file, &mut end) != 0 {
        return fail(0x6bb);
    }
    if setpos(file, &count_at) != 0 {
        return fail(0x6c2);
    }
    if exe::crt_fwrite(&count as *const i32 as usize, 4, 1, file) != 1 {
        return fail(0x6c7);
    }
    if setpos(file, &end) != 0 {
        return fail(0x6ce);
    }
    covered!("cx06_2 qualifiers data saved");
    if exe::crt_fwrite(this + euro_champ_qual::GROUP_FORMAT, 1, 1, file) != 1 {
        return fail(0x6d5);
    }
    if exe::crt_fwrite(this + 0xfb, 4, 1, file) != 1 { // the qualified flag
        return fail(0x6dc);
    }
    1
}

/// Comparer for `euro_champ_qual_load_extra_data`: the reading adds to the results list (it cannot run twice), so only
/// the original runs; the plan: on success the stream moved by the count, the results (`fixture::SIZE` each) and the 5
/// trailing bytes, and the list grew by the count read.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_QUAL_LOAD_EXTRA_DATA);
    let results = read_usize(this + 0x10);
    let at = exe::crt_ftell(file);
    let before = if results != 0 { read_u16(results + llist::COUNT) } else { 0 };
    let r = o(this, file);
    if r != 1 || results == 0 {
        return r;
    }
    let end = exe::crt_ftell(file);
    let mut count = 0i32;
    exe::crt_fseek(file, at, 0);
    exe::crt_fread(&mut count as *mut i32 as usize, 4, 1, file);
    exe::crt_fseek(file, end, 0);
    let added = read_u16(results + llist::COUNT).wrapping_sub(before) as i32;
    let moved = end.wrapping_sub(at) as i32;
    SCOREBOARD.record(added == count && moved == 4 + count * fixture::SIZE as i32 + 5, || format!("euro_champ_qual_load_extra_data({:#x}): {} results read, {} added, file moved {}", this, count, added, moved));
    r
}

/// Comparer for `euro_champ_qual_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_QUAL_SAVE_EXTRA_DATA)(this, file)
}

// ---------- cx07_10: a league's temporary file (League::save_to_temp_file, league.cpp) ----------

/// Turns the club pointers at `first`, `first + stride`, ... (`count` of them) into their ids (−1 for none), in place.
unsafe fn club_pointers_to_ids(first: usize, stride: usize, count: i32) {
    for i in 0..count.max(0) as usize {
        let e = first + i * stride;
        let club = read_usize(e);
        write_u32(e, if club != 0 { read_u32(club) } else { u32::MAX });
    }
}

/// Turns the club ids at `first`, `first + stride`, ... (`count` of them) back into club pointers (null for −1), in
/// place.
unsafe fn club_ids_to_pointers(first: usize, stride: usize, count: i32) {
    for i in 0..count.max(0) as usize {
        let e = first + i * stride;
        let id = read_i32(e);
        write_usize(e, if id != -1 { club_at(id as isize).addr() } else { 0 });
    }
}

/// The table of a league in its temporary file: nothing without clubs. Otherwise each row's club and, when row 0 has
/// head-to-head entries, each row's `club_count − 1` entries' opponents (14 bytes each) become ids; the rows
/// (`league_table_row::SIZE` each) are written; then the head-to-head flag (4 bytes: whether row 0 has entries) and, with
/// it, each row's entries; then the position-history flag (whether row 0 has a history) and, with it,
/// `league::GAMES_PER_CLUB` bytes of each row's history (the count made `(club_count − 1) × legs` first when it is −1).
/// The ids become pointers again (only rows and, when row 0 has entries, the entries).
unsafe fn league_save_table(this: League, f: usize) {
    let n = this.club_count() as i32;
    if n <= 0 {
        return;
    }
    let t = this.table();
    let row = |i: i32| this.table() + i as usize * league_table_row::SIZE;
    let has_h2h = read_usize(t + league_table_row::H2H_ENTRIES) != 0; // the original checks row 0 for every row
    for i in 0..n {
        club_pointers_to_ids(row(i) + league_table_row::CLUB, 0, 1);
        if has_h2h {
            club_pointers_to_ids(read_usize(row(i) + league_table_row::H2H_ENTRIES), 0xe, n - 1);
        }
    }
    temp_write(f, this.table(), league_table_row::SIZE as u32, n as u32);
    let h2h_flag = has_h2h as u32;
    temp_write(f, &h2h_flag as *const u32 as usize, 4, 1);
    if h2h_flag != 0 {
        for i in 0..n {
            temp_write(f, read_usize(row(i) + league_table_row::H2H_ENTRIES), 0xe, (n - 1) as u32);
        }
    }
    let history_flag = (read_usize(this.table() + league_table_row::POSITION_HISTORY) != 0) as u32;
    temp_write(f, &history_flag as *const u32 as usize, 4, 1);
    if history_flag != 0 {
        covered!("cx07_10 league position history saved");
        if read_i16(this.addr() + league::GAMES_PER_CLUB) == -1 {
            write_i16(this.addr() + league::GAMES_PER_CLUB, ((n - 1) as i16).wrapping_mul(this.legs()));
        }
        for i in 0..n {
            temp_write(f, read_usize(row(i) + league_table_row::POSITION_HISTORY), 1, read_i16(this.addr() + league::GAMES_PER_CLUB) as i32 as u32);
        }
    }
    for i in 0..n {
        club_ids_to_pointers(row(i) + league_table_row::CLUB, 0, 1);
        if read_usize(this.table() + league_table_row::H2H_ENTRIES) != 0 {
            club_ids_to_pointers(read_usize(row(i) + league_table_row::H2H_ENTRIES), 0xe, n - 1);
        }
    }
}

/// Rule: a league's state goes to its CM3_TEMP file in the order `League::load_from_temp_file` reads it back
/// (docs/MAPA_SAVE.en.md §6): the name, the statistics, the class's own data, the header fields, the round dates, the
/// points-average table, the table with its head-to-head records and position history, the stages and the entrant book.
///
/// `League::save_to_temp_file(by_id)`. The file name at +0x53 (`cup_temp_file_name` of cx01_7: the competition's name
/// with '/' and '.' made '_', "%s_%d.tmp"): with `by_id` (its low byte) the record's id; otherwise, when the league is not
/// `league::ACTIVE`, nothing is written, and when it is, the year `.year()`. Opened in CM3_TEMP ("wb",
/// `open_temp_file_for_write`; failing: the box at line 0x13e7). Then, with fwrite (`temp_write`, cdecl): the 0x50-byte
/// name; whether there are statistics (4 bytes) and, with them, `Comp_Stats::save` (0x4ac4e0, thiscall, ret 4); the class's
/// own data (virtual +0x24, thiscall, ret 4); `league::REQUIRED_CAPACITY`, `league::REQUIRED_SEATS`, `league::PRIZE_MODE`,
/// `league::PRIZE_FUND`, `league::COMPLETE`, `league::LAST_UPDATE_DATE` (8 bytes), `league::GAMES_PER_CLUB`,
/// `league::SQUAD_FLAGS`, `league::IMPORTANCE`, `league::ENTRANTS_ARE_QUALIFIERS`, `league::SEASON_CLOSED`,
/// `league::FIXED_STADIUM_ID`, `league::SUBSTITUTES_NAMED`, `league::SUBSTITUTIONS_ALLOWED`, `league::NEXT_DRAW_DAY`,
/// `league::NEXT_DRAW_YEAR_OFFSET`, `league::ACTIVE`, `league::STOPPED`, `league::LEGS`, `league::CLUB_COUNT`,
/// `league::YEAR`, `league::COMP_TYPE`, `league::CLUB_SIDES`, `league::STAGE_ID`; the competition id (+0 of the record;
/// without a record the box at line 0x141e and −1); `league::ROUND_COUNT`, `league::WIN_POINTS`, `league::DRAW_POINTS`,
/// `league::MATCH_CATEGORY`, `league::TIEBREAKS` (4 bytes), the four band counts from `league::PROMOTED_COUNT` (4 bytes),
/// `league::LEAGUE_FLAGS`, `league::ROUND_DRAW_RULES`, `league::MATCH_RULES`, `league::UPPER_DIVISION_ID`,
/// `league::LOWER_DIVISION_ID`, `league::TIEBREAK_MATCHES`; the round dates (0x41 bytes each, `league::ROUND_COUNT` of
/// them); the points-average table pointer +0x18 (as it is) and its row count +0x34 and, with the pointer, its rows
/// (0x13 bytes each); the table (`league_save_table`); `league::STAGE_COUNT`, `league::CURRENT_STAGE`,
/// `league::STAGE_INDEX` and the stages (`cup_save_stages` of cx01_7: each stage's type and counts and its own
/// save_to_file); `league::ENTRANT_CAPACITY`, `league::ENTRANT_COUNT` and the entrant book with its clubs as ids
/// (`club_entries_to_ids` of cx01_7, the capacity's entries written, the ids made pointers again). The file closed.
/// Original: `League::save_to_temp_file` (0x6891c0, league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn league_save_to_temp_file(this: usize, by_id: u32) {
    let this = League(this);
    let has_stats = (this.comp_stats() != 0) as u32;
    let no_competition = u32::MAX;
    if by_id as u8 != 0 {
        cup_temp_file_name(this, read_i32(this.competition().addr()));
    } else {
        if this.active() == 0 {
            return;
        }
        cup_temp_file_name(this, this.year() as i32);
    }
    let name = this.addr() + 0x53;
    let f = open_temp_file_for_write(name);
    if f == 0 {
        return show_error_at(LEAGUE_SOURCE, 0x13e7);
    }
    covered!("cx07_10 league saved");
    temp_write(f, name, 0x50, 1);
    temp_write(f, &has_stats as *const u32 as usize, 4, 1);
    if has_stats != 0 {
        let save: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_COMP_STATS_SAVE);
        save(this.comp_stats(), f);
    }
    let class_data: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(read_usize(read_usize(this.addr()) + 0x24));
    class_data(this.addr(), f);
    let a = this.addr();
    for (field, size) in [(league::REQUIRED_CAPACITY, 2), (league::REQUIRED_SEATS, 2), (league::PRIZE_MODE, 1), (league::PRIZE_FUND, 4),
        (league::COMPLETE, 4), (league::LAST_UPDATE_DATE, 8), (league::GAMES_PER_CLUB, 2), (league::SQUAD_FLAGS, 1), (league::IMPORTANCE, 1),
        (league::ENTRANTS_ARE_QUALIFIERS, 1), (league::SEASON_CLOSED, 4), (league::FIXED_STADIUM_ID, 4), (league::SUBSTITUTES_NAMED, 1),
        (league::SUBSTITUTIONS_ALLOWED, 1), (league::NEXT_DRAW_DAY, 2), (league::NEXT_DRAW_YEAR_OFFSET, 2), (league::ACTIVE, 4), (league::STOPPED, 1),
        (league::LEGS, 2), (league::CLUB_COUNT, 2), (league::YEAR, 2), (league::COMP_TYPE, 1), (league::CLUB_SIDES, 1), (league::STAGE_ID, 2)] {
        temp_write(f, a + field, size, 1);
    }
    if !this.competition().is_null() {
        temp_write(f, this.competition().addr(), 4, 1);
    } else {
        show_error_at(LEAGUE_SOURCE, 0x141e);
        temp_write(f, &no_competition as *const u32 as usize, 4, 1);
    }
    for (field, size) in [(league::ROUND_COUNT, 2), (league::WIN_POINTS, 1), (league::DRAW_POINTS, 1), (league::MATCH_CATEGORY, 1), (league::TIEBREAKS, 4),
        (league::PROMOTED_COUNT, 4), (league::LEAGUE_FLAGS, 2), (league::ROUND_DRAW_RULES, 2), (league::MATCH_RULES, 2), (league::UPPER_DIVISION_ID, 4),
        (league::LOWER_DIVISION_ID, 4), (league::TIEBREAK_MATCHES, 4)] {
        temp_write(f, a + field, size, 1);
    }
    temp_write(f, this.round_dates(), 0x41, this.round_count() as i32 as u32);
    // the points-average table: its pointer +0x18 as it is, its row count +0x34 and its 0x13-byte rows
    temp_write(f, a + 0x18, 4, 1);
    temp_write(f, a + 0x34, 2, 1);
    let averages = read_usize(a + 0x18);
    if averages != 0 {
        temp_write(f, averages, 0x13, read_i16(a + 0x34) as i32 as u32);
    }
    league_save_table(this, f);
    temp_write(f, a + league::STAGE_COUNT, 4, 1);
    temp_write(f, a + league::CURRENT_STAGE, 4, 1);
    temp_write(f, a + league::STAGE_INDEX, 1, 1);
    cup_save_stages(this, f);
    temp_write(f, a + league::ENTRANT_CAPACITY, 2, 1);
    temp_write(f, a + league::ENTRANT_COUNT, 2, 1);
    let book = this.entrant_book();
    club_entries_to_ids(book, this.entrant_count());
    if book != 0 {
        temp_write(f, book, 6, this.entrant_capacity() as i32 as u32);
    }
    club_entries_from_ids(book, this.entrant_count());
    exe::crt_fclose(f);
}

/// Comparer for `league_save_to_temp_file`: the original writes the file, which is read back (`cup_temp_file_bytes` of
/// cx01_7); the copy writes it again and the two contents (and the name at +0x53) must match. The file is left as the
/// copy wrote it, the same bytes.
pub(crate) unsafe extern "thiscall" fn compare_league_save_to_temp_file(this: usize, by_id: u32) {
    let name = |p: usize| { let s = core::slice::from_raw_parts(p as *const u8, 0x50); s[..s.iter().position(|&c| c == 0).unwrap_or(0x50)].to_vec() };
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_LEAGUE_SAVE_TO_TEMP_FILE)(this, by_id);
    let name_o = name(this + 0x53);
    let o = cup_temp_file_bytes(this);
    league_save_to_temp_file(this, by_id);
    let name_r = name(this + 0x53);
    let r = cup_temp_file_bytes(this);
    SCOREBOARD.record(name_o == name_r && o == r, || format!("league_save_to_temp_file({:#x}, {}): file {:?} {} bytes, copy {:?} {} bytes, first difference at {:?}", this, by_id as u8,
        String::from_utf8_lossy(&name_o), o.len(), String::from_utf8_lossy(&name_r), r.len(), o.iter().zip(r.iter()).position(|(a, b)| a != b)));
}

// ---------- cx08_19: the Belgian Second Division's own data in the saved game (bel_second.cpp) ----------

/// The Belgian Second Division's own data in the temporary file, in the file's order: the three period winner flags
/// (`BEL_SECOND_PERIOD_WON` + 0, 1, 2; a byte each) and the two dwords at +0xee [inference: club ids kept for the
/// play-off].
pub(crate) const BEL_SECOND_EXTRA_DATA: [(usize, u32, u32); 4] = [(BEL_SECOND_PERIOD_WON, 1, 1), (BEL_SECOND_PERIOD_WON + 1, 1, 1), (BEL_SECOND_PERIOD_WON + 2, 1, 1), (0xee, 4, 2)];

/// Rule: the Belgian Second Division reads its three period winner flags and two dwords back from the saved game.
///
/// `BelSecond::load_extra_data(file)`: `exe::crt_fread` of each part of `BEL_SECOND_EXTRA_DATA` (no read is checked).
/// Returns 1.
/// Original: `BelSecond::load_extra_data` (0x420e30, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_second_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx08_19 belgian second division data loaded");
    for (offset, size, count) in BEL_SECOND_EXTRA_DATA {
        exe::crt_fread(this + offset, size, count, file);
    }
    1
}

/// Rule: the Belgian Second Division writes its three period winner flags and two dwords to the saved game.
///
/// `BelSecond::save_extra_data(file)`: `exe::crt_fwrite` of each part of `BEL_SECOND_EXTRA_DATA` (none checked).
/// Returns the last write's count (what the original leaves in eax).
/// Original: `BelSecond::save_extra_data` (0x420e90, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_second_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx08_19 belgian second division data saved");
    let mut r = 0;
    for (offset, size, count) in BEL_SECOND_EXTRA_DATA {
        r = exe::crt_fwrite(this + offset, size, count, file);
    }
    r
}

/// Comparer for `bel_second_load_extra_data`: the original reads, the file goes back and the copy reads again; the
/// fields, the returns and the file positions must match (`compare_cup_extra_data_load`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_SECOND_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("bel_second_load_extra_data", this, file, &[(0xee, 8), (BEL_SECOND_PERIOD_WON, 3)], || o(this, file), || bel_second_load_extra_data(this, file))
}

/// Comparer for `bel_second_save_extra_data`: it writes the saved game (it cannot run twice), so only the original runs;
/// the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_SECOND_SAVE_EXTRA_DATA)(this, file)
}

// ---------- cx09_6: the own data of the Belgian Third Division and the Croatian First Division in the saved game (bel_third.cpp, cro_a1.cpp) ----------

/// The Belgian Third Division's three period flag pairs (2 bytes each, read and written one byte at a time) and its
/// four stored club ids (the Fourth Division clubs kept for promotion, 4 bytes each).
const BEL_THIRD_PERIOD_FLAGS: [usize; 3] = [0xfe, 0x100, 0x102];
const BEL_THIRD_STORED_CLUBS: usize = 0xee;
/// The Croatian First Division's play-off pair count (1 byte).
const CRO_A1_PLAYOFF_PAIRS: usize = 0xee;

/// Reads the Belgian Third Division's own data from the saved game (`exe::crt_fread`, unchecked): the three period
/// flag pairs (two 1-byte items each) and the four stored club ids (four 4-byte items). Returns 1.
/// Original: `BelThird::load_extra_data` (0x424220, bel_third.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_third_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_6 belgian third division data loaded");
    for flags in BEL_THIRD_PERIOD_FLAGS {
        exe::crt_fread(this + flags, 1, 2, file);
    }
    exe::crt_fread(this + BEL_THIRD_STORED_CLUBS, 4, 4, file);
    1
}

/// Writes the Belgian Third Division's own data to the saved game (`exe::crt_fwrite`, unchecked), in the order the
/// load reads it: the three period flag pairs and the four stored club ids. Returns the last write's count.
/// Original: `BelThird::save_extra_data` (0x424280, bel_third.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_third_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_6 belgian third division data saved");
    for flags in BEL_THIRD_PERIOD_FLAGS {
        exe::crt_fwrite(this + flags, 1, 2, file);
    }
    exe::crt_fwrite(this + BEL_THIRD_STORED_CLUBS, 4, 4, file)
}

/// Reads the Croatian First Division's own data from the saved game: the play-off pair count (one byte,
/// `exe::crt_fread`, unchecked). Returns 1.
/// Original: `CroA1::load_extra_data` (0x5152f0, cro_a1.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn cro_a1_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_6 croatian first division data loaded");
    exe::crt_fread(this + CRO_A1_PLAYOFF_PAIRS, 1, 1, file);
    1
}

pub(crate) unsafe extern "thiscall" fn compare_bel_third_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_THIRD_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("bel_third_load_extra_data", this, file, &[(BEL_THIRD_STORED_CLUBS, 0x16)], || o(this, file), || bel_third_load_extra_data(this, file))
}

/// Comparer for `bel_third_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_bel_third_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_THIRD_SAVE_EXTRA_DATA)(this, file)
}

pub(crate) unsafe extern "thiscall" fn compare_cro_a1_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_CRO_A1_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("cro_a1_load_extra_data", this, file, &[(CRO_A1_PLAYOFF_PAIRS, 1)], || o(this, file), || cro_a1_load_extra_data(this, file))
}

// ---------- cx09_7: the Finnish First Division's own data in the saved game (fin_first.cpp) ----------

/// The Finnish First Division's four stored Second Division club ids (4 bytes each), picked for promotion by
/// FinFirst::create_play_off_stages.
const FIN_FIRST_STORED_CLUBS: usize = 0xee;

/// Reads the Finnish First Division's own data from the saved game: the four stored Second Division club ids (four
/// 4-byte items, `exe::crt_fread`, unchecked). Returns 1.
/// Original: `FinFirst::load_extra_data` (0x594fb0, fin_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fin_first_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_7 finnish first division data loaded");
    exe::crt_fread(this + FIN_FIRST_STORED_CLUBS, 4, 4, file);
    1
}

/// Writes the Finnish First Division's own data to the saved game: the four stored Second Division club ids
/// (`exe::crt_fwrite`, unchecked). Returns the write's count.
/// Original: `FinFirst::save_extra_data` (0x594fd0, fin_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fin_first_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx09_7 finnish first division data saved");
    exe::crt_fwrite(this + FIN_FIRST_STORED_CLUBS, 4, 4, file)
}

pub(crate) unsafe extern "thiscall" fn compare_fin_first_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_FIN_FIRST_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("fin_first_load_extra_data", this, file, &[(FIN_FIRST_STORED_CLUBS, 0x10)], || o(this, file), || fin_first_load_extra_data(this, file))
}

/// Comparer for `fin_first_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_FIN_FIRST_SAVE_EXTRA_DATA)(this, file)
}

// ---------- cx10_13: the Irish Premier Division's and the Dutch First Division's own data in the saved game ----------

/// Reads the Irish Premier Division's fixed draw slot table from the saved game: 10 records of 5 bytes at +0xee
/// (`exe::crt_fread`); true (1) when all ten arrive.
/// Original: `IrePrm::load_extra_data` (0x63ac80, ire_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ire_prm_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx10_13 irish draw slots loaded");
    (exe::crt_fread(this + 0xee, 5, 10, file) == 10) as u32 // the fixed draw slot table
}

/// Writes the Irish Premier Division's fixed draw slot table to the saved game (10 records of 5 bytes at +0xee,
/// `exe::crt_fwrite`) and returns what fwrite returns.
/// Original: `IrePrm::save_extra_data` (0x63acb0, ire_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ire_prm_save_extra_data(this: usize, file: usize) -> u32 {
    exe::crt_fwrite(this + 0xee, 5, 10, file) as u32 // the fixed draw slot table
}

/// Reads the Dutch First Division's four period winner flags (+0xee to +0xf1) from the saved game, one byte each
/// (`exe::crt_fread`, unchecked); returns 1.
/// Original: `HolFirst::load_extra_data` (0x5f7550, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_first_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx10_13 dutch period winners loaded");
    for k in 0..4 {
        exe::crt_fread(this + 0xee + k, 1, 1, file); // the period winner flag of period k
    }
    1
}

pub(crate) unsafe extern "thiscall" fn compare_ire_prm_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_IRE_PRM_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("ire_prm_load_extra_data", this, file, &[(0xee, 50)], || o(this, file), || ire_prm_load_extra_data(this, file))
}

/// Comparer for `ire_prm_save_extra_data`: it writes the saved game (it cannot run twice), so only the original runs;
/// the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_ire_prm_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_IRE_PRM_SAVE_EXTRA_DATA)(this, file)
}

pub(crate) unsafe extern "thiscall" fn compare_hol_first_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_HOL_FIRST_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("hol_first_load_extra_data", this, file, &[(0xee, 4)], || o(this, file), || hol_first_load_extra_data(this, file))
}

// ---------- cx10_14: the Dutch First Division's own data written to the saved game ----------

/// Writes the Dutch First Division's four period winner flags (+0xee to +0xf1) to the saved game, one byte each
/// (`exe::crt_fwrite`, unchecked), in the order the load reads them; returns what the last fwrite returns.
/// Original: `HolFirst::save_extra_data` (0x5f75b0, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_first_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx10_14 dutch period winners saved");
    let mut r = 0;
    for k in 0..4 {
        r = exe::crt_fwrite(this + 0xee + k, 1, 1, file) as u32; // the period winner flag of period k
    }
    r
}

/// Comparer for `hol_first_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_HOL_FIRST_SAVE_EXTRA_DATA)(this, file)
}

// ---------- cx13_10: the Spanish First Division's and the Russian Premier League's own data in the saved game ----------

/// After a saved game is loaded, the Spanish First Division rebuilds its Spanish lower division (`lower_division`):
/// when the nation of its competition does not have the lower divisions loaded (`league_selected` without
/// `league_selected::LOWER_DIVISIONS_LOADED`), a new one (operator new `exe::crt_operator_new` of 0xee and
/// SpaLower::SpaLower `exe::new_spalower` with the year; null when out of memory), otherwise none (0). Nothing is
/// read from the file; returns 1. The original pushes the year as a dword whose high half is not set; SpaLower::SpaLower
/// only reads the word.
/// Original: `SpaFirst::load_extra_data` (0x8508c0, spa_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spa_first_load_extra_data(this: usize, _file: usize) -> u32 {
    let l = League(this);
    let f = SpaFirstFields(this);
    if l.competition().nation().league_selected() & league_selected::LOWER_DIVISIONS_LOADED != 0 {
        f.set_lower_division(0);
        return 1;
    }
    covered!("cx13_10 spanish lower division rebuilt");
    let p = exe::crt_operator_new(0xee);
    let lower = if p != 0 { exe::new_spalower(p, l.year() as u16 as u32) } else { 0 }; // cx13_10: the lower division
    f.set_lower_division(lower);
    1
}

/// Comparer for `spa_first_load_extra_data`: only the original (it builds the lower division); afterwards the lower
/// division exists exactly when the nation lacks the lower divisions, and the result is 1.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_load_extra_data(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SPA_FIRST_LOAD_EXTRA_DATA)(this, file);
    let want = League(this).competition().nation().league_selected() & league_selected::LOWER_DIVISIONS_LOADED == 0;
    let lower = SpaFirstFields(this).lower_division();
    SCOREBOARD.record(r == 1 && (lower != 0) == want, || format!("spa_first_load_extra_data({:#x}) returned {} lower {:#x} expected {}", this, r, lower, want));
    r
}

/// Saves the Spanish First Division's own data: when it has a Spanish lower division (`lower_division`), that one's
/// virtual `comp_vtable::SAVE_TO_TEMP_FILE` with 1 (the file argument is not passed on). Returns what that returns;
/// without a lower division the original returns whatever eax held on entry, and the copy 0.
/// Original: `SpaFirst::save_extra_data` (0x850950, spa_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spa_first_save_extra_data(this: usize, _file: usize) -> u32 {
    let lower = SpaFirstFields(this).lower_division();
    if lower == 0 {
        return 0;
    }
    covered!("cx13_10 spanish lower division saved");
    let save: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(lower) + comp_vtable::SAVE_TO_TEMP_FILE));
    save(lower, 1) // cx13_10: the lower division's temporary file
}

/// Comparer for `spa_first_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SPA_FIRST_SAVE_EXTRA_DATA)(this, file)
}

/// Writes the Russian Premier League's play-off pair count (the byte +0xee, set by the title play-off) to the saved
/// game (`exe::crt_fwrite` of 1 record of 1 byte) and returns what fwrite returns.
/// Original: `RusPrm::save_extra_data` (0x7ec1f0, rus_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rus_prm_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx13_10 russian play-off count saved");
    exe::crt_fwrite(this + 0xee, 1, 1, file) // cx13_10: the play-off pair count
}

/// Comparer for `rus_prm_save_extra_data`: only the original (it writes the saved game).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_RUS_PRM_SAVE_EXTRA_DATA)(this, file)
}

// ---------- cx15_12: the African World Cup qualifiers' own data in the saved game (wc_african_cup.cpp) ----------

/// Where a World Cup qualifying section keeps its national team list: the exempt count (a byte), the entry count (a
/// dword), the list (national team pointers in memory, club ids in the file, −1 for none) and the source file of its
/// error boxes. Shared by the African (`AFRICAN_QUALIFIER_LIST`) and Asian (cx15_13) sections.
pub(crate) struct QualifierList {
    pub(crate) exempt: usize,
    pub(crate) count: usize,
    pub(crate) list: usize,
    pub(crate) file: usize,
}

/// The African section: the exempt count `wc_cup_turnover_consts::AFRICAN_FORMAT`, the places +0xb6, the entrant list
/// `wc_cup_turnover_consts::CUP_ENTRANT_LIST`.
pub(crate) const AFRICAN_QUALIFIER_LIST: QualifierList = QualifierList {
    exempt: wc_cup_turnover_consts::AFRICAN_FORMAT,
    count: 0xb6,
    list: wc_cup_turnover_consts::CUP_ENTRANT_LIST,
    file: wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP,
};

/// The national team list read from the file turned back into club records: an id other than −1 is the club of that
/// index in the club table (`club_at`), −1 gives null; `count` entries (re-read on each pass, signed).
pub(crate) unsafe fn qualifier_list_from_ids(this: usize, q: &QualifierList) {
    let mut k = 0i32;
    while k < read_i32(this + q.count) {
        let at = read_usize(this + q.list) + 4 * k as usize;
        let id = read_i32(at);
        write_usize(at, if id != -1 { club_at(id as isize).addr() } else { 0 });
        k += 1;
    }
}

/// Writes a qualifying section's own data to the saved game stream `file` (`exe::crt_fwrite`, cdecl, results not
/// checked): the exempt count (1 byte), the entry count (4 bytes) and the list as club ids (each record's id, −1 for
/// none, written in place over the pointers and turned back with `qualifier_list_from_ids` afterwards). Returns the
/// entry count, as the original's eax.
pub(crate) unsafe fn save_qualifier_list(this: usize, q: &QualifierList, file: usize) -> u32 {
    exe::crt_fwrite(this + q.exempt, 1, 1, file);
    exe::crt_fwrite(this + q.count, 4, 1, file);
    let mut k = 0i32;
    while k < read_i32(this + q.count) {
        let at = read_usize(this + q.list) + 4 * k as usize;
        let team = read_usize(at);
        write_u32(at, if team != 0 { read_u32(team) } else { u32::MAX });
        k += 1;
    }
    exe::crt_fwrite(read_usize(this + q.list), 4, read_u32(this + q.count), file);
    qualifier_list_from_ids(this, q);
    read_u32(this + q.count)
}

/// Reads the African section's own data from the saved game stream `file` (`exe::crt_fread`, cdecl): the exempt count
/// (1 byte; short: the error box of line 0x4e3 and 0), the places (4 bytes; the box of line 0x4eb), a new 52-entry list
/// (`exe::crt_malloc(0xd0)`, the old one not freed; out of memory, the box of line 0x4f3), the places' worth of ids
/// (short: the box of line 0x4fb) turned into club records (`qualifier_list_from_ids`). Returns 1.
/// Original: `WcAfricanCup::load_extra_data` (0x910f00, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let q = &AFRICAN_QUALIFIER_LIST;
    if exe::crt_fread(this + q.exempt, 1, 1, file) != 1 {
        show_error_at(q.file, 0x4e3);
        return 0;
    }
    if exe::crt_fread(this + q.count, 4, 1, file) != 1 {
        show_error_at(q.file, 0x4eb);
        return 0;
    }
    let list = exe::crt_malloc(0xd0);
    write_usize(this + q.list, list);
    if list == 0 {
        show_error_at(q.file, 0x4f3);
        return 0;
    }
    if exe::crt_fread(list, 4, read_u32(this + q.count), file) != read_u32(this + q.count) {
        show_error_at(q.file, 0x4fb);
        return 0;
    }
    covered!("cx15_12 african qualifiers loaded");
    qualifier_list_from_ids(this, q);
    1
}

/// Writes the African section's own data (`save_qualifier_list` with `AFRICAN_QUALIFIER_LIST`).
/// Original: `WcAfricanCup::save_extra_data` (0x911110, wc_african_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx15_12 african qualifiers saved");
    save_qualifier_list(this, &AFRICAN_QUALIFIER_LIST, file)
}

/// The plan of a loaded qualifier list: every entry null or a club record of the club table.
pub(crate) unsafe fn qualifier_list_is_clubs(this: usize, q: &QualifierList) -> bool {
    let (table, n) = (read_usize(G_CLUB_TABLE), read_i32(G_CLUB_COUNT).max(0) as usize);
    let list = read_usize(this + q.list);
    (0..read_i32(this + q.count).max(0) as usize).all(|k| {
        let c = read_usize(list + 4 * k);
        c == 0 || (c >= table && c < table + n * club::SIZE && (c - table) % club::SIZE == 0)
    })
}

/// Comparer for `wc_african_cup_load_extra_data`: it reads the saved game (it cannot run twice), so only the original
/// runs; then the plan: 1 and a list of club records.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_AFRICAN_CUP_LOAD_EXTRA_DATA)(this, file);
    let ok = r == 1 && qualifier_list_is_clubs(this, &AFRICAN_QUALIFIER_LIST);
    SCOREBOARD.record(ok, || format!("wc_african_cup_load_extra_data({:#x}) returned {} with {} entries", this, r, read_i32(this + AFRICAN_QUALIFIER_LIST.count)));
    r
}

/// Comparer for `wc_african_cup_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; then the plan: the list is back as it was (the ids turned into records again).
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_save_extra_data(this: usize, file: usize) -> u32 {
    let q = &AFRICAN_QUALIFIER_LIST;
    let list = read_usize(this + q.list);
    let n = read_i32(this + q.count).clamp(0, 0x34) as usize;
    let before: Vec<usize> = (0..if list == 0 { 0 } else { n }).map(|k| read_usize(list + 4 * k)).collect();
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_AFRICAN_CUP_SAVE_EXTRA_DATA)(this, file);
    let after: Vec<usize> = (0..before.len()).map(|k| read_usize(list + 4 * k)).collect();
    SCOREBOARD.record(before == after, || format!("wc_african_cup_save_extra_data({:#x}): the list changed", this));
    r
}

// ---------- cx15_13: the Asian World Cup qualifiers' own data in the saved game (wc_asia_league.cpp) ----------

/// The Asian section: the exempt count +0xee, the entrant count +0xf3, the national team list
/// `wc_turnover_consts::ENTRANT_LIST`.
pub(crate) const ASIAN_QUALIFIER_LIST: QualifierList = QualifierList {
    exempt: 0xee,
    count: 0xf3,
    list: wc_turnover_consts::ENTRANT_LIST,
    file: wc_turnover_consts::WC_ASIA_LEAGUE_CPP,
};

/// Reads the Asian section's own data from the saved game stream `file` (`exe::crt_fread`, cdecl): the exempt count (1
/// byte; short: the error box of line 0x646 and 0) and the entrant count (4 bytes; the box of line 0x64e); with
/// entrants, a new list of 4 × count bytes (`exe::crt_malloc`, the old one not freed; out of memory, the box of line
/// 0x659), the ids (short: the box of line 0x661) turned into club records (`qualifier_list_from_ids`); without
/// entrants the list stays as it was. Returns 1.
/// Original: `WcAsiaLeague::load_extra_data` (0x914200, wc_asia_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_asia_league_load_extra_data(this: usize, file: usize) -> u32 {
    let q = &ASIAN_QUALIFIER_LIST;
    if exe::crt_fread(this + q.exempt, 1, 1, file) != 1 {
        show_error_at(q.file, 0x646);
        return 0;
    }
    if exe::crt_fread(this + q.count, 4, 1, file) != 1 {
        show_error_at(q.file, 0x64e);
        return 0;
    }
    let n = read_u32(this + q.count);
    if n == 0 {
        return 1;
    }
    let list = exe::crt_malloc(n.wrapping_mul(4));
    write_usize(this + q.list, list);
    if list == 0 {
        show_error_at(q.file, 0x659);
        return 0;
    }
    if exe::crt_fread(list, 4, read_u32(this + q.count), file) != read_u32(this + q.count) {
        show_error_at(q.file, 0x661);
        return 0;
    }
    covered!("cx15_13 asian qualifiers loaded");
    qualifier_list_from_ids(this, q);
    1
}

/// Writes the Asian section's own data (`save_qualifier_list` with `ASIAN_QUALIFIER_LIST`).
/// Original: `WcAsiaLeague::save_extra_data` (0x914410, wc_asia_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_asia_league_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx15_13 asian qualifiers saved");
    save_qualifier_list(this, &ASIAN_QUALIFIER_LIST, file)
}

/// Comparer for `wc_asia_league_load_extra_data`: only the original (it reads the saved game); then the plan: 1 and a
/// list of club records.
pub(crate) unsafe extern "thiscall" fn compare_wc_asia_league_load_extra_data(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_ASIA_LEAGUE_LOAD_EXTRA_DATA)(this, file);
    let q = &ASIAN_QUALIFIER_LIST;
    let ok = r == 1 && (read_i32(this + q.count) == 0 || qualifier_list_is_clubs(this, q));
    SCOREBOARD.record(ok, || format!("wc_asia_league_load_extra_data({:#x}) returned {} with {} entries", this, r, read_i32(this + q.count)));
    r
}

/// Comparer for `wc_asia_league_save_extra_data`: only the original (it writes the saved game); then the plan: the list
/// is back as it was.
pub(crate) unsafe extern "thiscall" fn compare_wc_asia_league_save_extra_data(this: usize, file: usize) -> u32 {
    let q = &ASIAN_QUALIFIER_LIST;
    let list = read_usize(this + q.list);
    let n = read_i32(this + q.count).clamp(0, 0x2c) as usize;
    let before: Vec<usize> = (0..if list == 0 { 0 } else { n }).map(|k| read_usize(list + 4 * k)).collect();
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_ASIA_LEAGUE_SAVE_EXTRA_DATA)(this, file);
    let after: Vec<usize> = (0..before.len()).map(|k| read_usize(list + 4 * k)).collect();
    SCOREBOARD.record(before == after, || format!("wc_asia_league_save_extra_data({:#x}): the list changed", this));
    r
}

// ---------- cx15_14: the squad manager's word from the saved game and the stadium bookings to Stadium.tmp ----------

/// `SQUAD_MANAGER::load(save)`: reads the squad manager's stored value from the `squad_manager.dat` item of the save
/// container (`exe::zopen`(save, name, 0, 0x16, 4), cdecl): 4 bytes (`exe::zread`) of which the low word goes to +0
/// (the registration year, written by `process_euro_registration`); then the item is closed (`exe::zclose`) and 1.
/// Error on opening or reading: the "Error" box (squad_manager.cpp 0x43, 0x4a) and 0, the item left open after a short
/// read (as `squad_manager_save`).
/// Original: `SQUAD_MANAGER::load` (0x859bc0, squad_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn squad_manager_load(this: usize, save: usize) -> u32 {
    let mut z = exe::zopen(save, 0xa82bc0, 0, 0x16, 4); // "squad_manager.dat"
    if z == 0 {
        show_error_at(0xa82b88, 0x43);
        return 0;
    }
    let mut v = 0u32;
    if exe::zread(&mut v as *mut u32 as usize, 4, 1, z) != 1 {
        show_error_at(0xa82b88, 0x4a);
        return 0;
    }
    covered!("cx15_14 squad manager loaded");
    write_u16(this, v as u16);
    exe::zclose(&mut z);
    1
}

/// `Stadium::save_to_temp_file()`: writes `CM3_TEMP\Stadium.tmp` (`open_temp_file_for_write`, "wb"; failing: the error
/// box of stadium.cpp line 0x179) with `exe::crt_fwrite` (cdecl): the booking capacity (`stadium_obj::BOOKING_CAPACITY`,
/// 4 bytes; short: the box at line 0x181) and count (`stadium_obj::BOOKING_COUNT`; 0x187) and, with a count, that many
/// 12-byte bookings (0x192); the venue capacity (`stadium_obj::VENUE_CAPACITY`; 0x19b), count
/// (`stadium_obj::VENUE_COUNT`; 0x1a1) and order (`stadium_obj::VENUE_SORT`, 1 byte; 0x1a7); with venues, each venue's
/// stadium (`stadium_venue::STADIUM`) written over by its id (null: −1), the 16-byte venues (0x1be) and the ids turned
/// back (`stadium_by_id`; −1: null); the stashed venue id ([`G_STADIUM_STASHED_VENUE_ID`], 4 bytes; 0x1d1); the file
/// closed. After a box the file stays open, and a short venue write leaves the venues with ids in place of the
/// stadiums (a defect of the original). The reverse of `stadium_load_from_temp_file`.
/// Original: `Stadium::save_to_temp_file` (0x85bea0, stadium.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn stadium_save_to_temp_file(this: usize) {
    const STADIUM_CPP: usize = 0xa835b0; // "...\comp\stadium.cpp"
    let f = open_temp_file_for_write(0xa835e0); // "Stadium.tmp"
    if f == 0 {
        show_error_at(STADIUM_CPP, 0x179);
        return;
    }
    let one = |at: usize, size: u32, row: u32| -> bool {
        if exe::crt_fwrite(at, size, 1, f) != 1 {
            show_error_at(STADIUM_CPP, row);
            return false;
        }
        true
    };
    if !one(this + stadium_obj::BOOKING_CAPACITY, 4, 0x181) || !one(this + stadium_obj::BOOKING_COUNT, 4, 0x187) {
        return;
    }
    let bookings = read_u32(this + stadium_obj::BOOKING_COUNT);
    if bookings != 0 && exe::crt_fwrite(read_usize(this + stadium_obj::BOOKINGS), 0xc, bookings, f) != read_u32(this + stadium_obj::BOOKING_COUNT) {
        show_error_at(STADIUM_CPP, 0x192);
        return;
    }
    if !one(this + stadium_obj::VENUE_CAPACITY, 4, 0x19b) || !one(this + stadium_obj::VENUE_COUNT, 4, 0x1a1) || !one(this + stadium_obj::VENUE_SORT, 1, 0x1a7) {
        return;
    }
    if read_u32(this + stadium_obj::VENUE_COUNT) != 0 {
        covered!("cx15_14 stadium venues saved");
        let venue = |k: i32| read_usize(this + stadium_obj::VENUES) + 0x10 * k as usize + stadium_venue::STADIUM;
        let mut k = 0i32;
        while k < read_i32(this + stadium_obj::VENUE_COUNT) {
            let s = read_usize(venue(k));
            write_u32(venue(k), if s != 0 { read_u32(s) } else { u32::MAX });
            k += 1;
        }
        if exe::crt_fwrite(read_usize(this + stadium_obj::VENUES), 0x10, read_u32(this + stadium_obj::VENUE_COUNT), f) != read_u32(this + stadium_obj::VENUE_COUNT) {
            show_error_at(STADIUM_CPP, 0x1be);
            return;
        }
        let mut k = 0i32;
        while k < read_i32(this + stadium_obj::VENUE_COUNT) {
            let id = read_i32(venue(k));
            write_usize(venue(k), if id != -1 { stadium_by_id(id as usize) } else { 0 });
            k += 1;
        }
    }
    if !one(G_STADIUM_STASHED_VENUE_ID, 4, 0x1d1) {
        return;
    }
    exe::crt_fclose(f);
}

/// Comparer for `squad_manager_load`: it reads the save container (it cannot run twice), so only the original runs;
/// then the plan: 1.
pub(crate) unsafe extern "thiscall" fn compare_squad_manager_load(this: usize, save: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SQUAD_MANAGER_LOAD)(this, save);
    SCOREBOARD.record(r == 1, || format!("squad_manager_load({:#x}) returned {}", this, r));
    r
}

/// Comparer for `stadium_save_to_temp_file`: it writes the temporary file (it cannot run twice), so only the original
/// runs; then the plan: the venues' stadiums are back as they were.
pub(crate) unsafe extern "thiscall" fn compare_stadium_save_to_temp_file(this: usize) {
    let venues = read_usize(this + stadium_obj::VENUES);
    let n = if venues == 0 { 0 } else { read_i32(this + stadium_obj::VENUE_COUNT).max(0) as usize };
    let before: Vec<usize> = (0..n).map(|k| read_usize(venues + 0x10 * k + stadium_venue::STADIUM)).collect();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_STADIUM_SAVE_TO_TEMP_FILE)(this);
    let after: Vec<usize> = (0..n).map(|k| read_usize(venues + 0x10 * k + stadium_venue::STADIUM)).collect();
    SCOREBOARD.record(before == after, || format!("stadium_save_to_temp_file({:#x}): the venues changed", this));
}

// ---------- cx16_6: the CONCACAF and Oceania World Cup qualifying entrant lists in the saved game (wc_concacaf_cup.cpp, wc_oceania_league.cpp) ----------

/// Turns a saved list of `n` club indices (−1 for none) back into club pointers (`club_at`; −1 becomes null).
pub(crate) unsafe fn club_indices_to_pointers(list: usize, n: i32) {
    for k in 0..n.max(0) as usize {
        let v = read_i32(list + k * 4);
        write_usize(list + k * 4, if v != -1 { club_at(v as isize).addr() } else { 0 }); // cx16_6: the saved index back to the club
    }
}

/// Turns a list of `n` club pointers into their indices (the club's id, `club::ID`, +0; null becomes −1), as the saved
/// game stores them.
pub(crate) unsafe fn club_pointers_to_indices(list: usize, n: i32) {
    for k in 0..n.max(0) as usize {
        let c = read_usize(list + k * 4);
        write_u32(list + k * 4, if c != 0 { read_u32(c) } else { u32::MAX });
    }
}

/// Reads the CONCACAF qualifying's own data from the saved game (`exe::crt_fread`, cdecl): the three exempt counts
/// (+0xba, +0xbb, +0xbc, a byte each; short of 3, the error box of line 0x75a and 0); the entrant count (+0xb6, a dword;
/// short, the box of line 0x762 and 0); a new list of 35 slots (`exe::crt_calloc`(35, 4); null, the box of line 0x76a
/// and 0) in +0xb2; count indices into it (short, the box of line 0x772 and 0), turned back into clubs
/// (`club_indices_to_pointers`). Returns 1. The list has 35 slots whatever the count read (always 35 in a saved game).
/// Original: `WcConcacafCup::load_extra_data` (0x917aa0, wc_concacaf_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_concacaf_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let cpp = wc_cup_turnover_consts::WC_CONCACAF_CUP_CPP;
    let read = exe::crt_fread(this + 0xba, 1, 1, file) + exe::crt_fread(this + 0xbb, 1, 1, file) + exe::crt_fread(this + 0xbc, 1, 1, file);
    if read != 3 {
        show_error_at(cpp, 0x75a);
        return 0;
    }
    if exe::crt_fread(this + 0xb6, 4, 1, file) != 1 {
        show_error_at(cpp, 0x762);
        return 0;
    }
    let list = exe::crt_calloc(0x23, 4);
    write_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST, list);
    if list == 0 {
        show_error_at(cpp, 0x76a);
        return 0;
    }
    let n = read_u32(this + 0xb6);
    if exe::crt_fread(list, 4, n, file) != n {
        show_error_at(cpp, 0x772);
        return 0;
    }
    covered!("cx16_6 concacaf qualifying loaded");
    club_indices_to_pointers(list, n as i32);
    1
}

/// Writes the CONCACAF qualifying's own data to the saved game (`exe::crt_fwrite`, cdecl, unchecked), in the order the
/// load reads it: the three exempt counts, the entrant count, and the list as club indices (`club_pointers_to_indices`,
/// then back, `club_indices_to_pointers`). Returns the count.
/// Original: `WcConcacafCup::save_extra_data` (0x917cd0, wc_concacaf_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_concacaf_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx16_6 concacaf qualifying saved");
    for k in [0xba, 0xbb, 0xbc] {
        exe::crt_fwrite(this + k, 1, 1, file); // cx16_6: the three exempt counts
    }
    exe::crt_fwrite(this + 0xb6, 4, 1, file);
    let list = read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    let n = read_u32(this + 0xb6);
    club_pointers_to_indices(list, n as i32);
    exe::crt_fwrite(list, 4, n, file);
    club_indices_to_pointers(list, n as i32);
    n
}

/// Reads the Oceania qualifying's own data from the saved game (`exe::crt_fread`, cdecl): the exempt count
/// (`wc_oceania_league_fields::EXEMPT_COUNT`, a byte; short, the error box of line 0x4b8 and 0), the pool count (+0xf3,
/// a dword; short, the box of line 0x4c0 and 0), a new pool of that many slots (`exe::crt_malloc`; null, the box of line
/// 0x4c8 and 0) in `wc_turnover_consts::ENTRANT_LIST`, the indices (short, the box of line 0x4d0 and 0) turned back
/// into clubs (`club_indices_to_pointers`). Returns 1.
/// Original: `WcOceaniaLeague::load_extra_data` (0x91fd20, wc_oceania_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_oceania_league_load_extra_data(this: usize, file: usize) -> u32 {
    let cpp = wc_turnover_consts::WC_OCEANIA_LEAGUE_CPP;
    if exe::crt_fread(this + wc_oceania_league_fields::EXEMPT_COUNT, 1, 1, file) != 1 {
        show_error_at(cpp, 0x4b8);
        return 0;
    }
    if exe::crt_fread(this + 0xf3, 4, 1, file) != 1 {
        show_error_at(cpp, 0x4c0);
        return 0;
    }
    let n = read_u32(this + 0xf3);
    let pool = exe::crt_malloc(n << 2);
    write_usize(this + wc_turnover_consts::ENTRANT_LIST, pool);
    if pool == 0 {
        show_error_at(cpp, 0x4c8);
        return 0;
    }
    if exe::crt_fread(pool, 4, n, file) != n {
        show_error_at(cpp, 0x4d0);
        return 0;
    }
    covered!("cx16_6 oceania qualifying loaded");
    club_indices_to_pointers(pool, n as i32);
    1
}

/// Comparer of the qualifying sections' list readers: the original reads first; the file goes back to where it was
/// and the copy reads the same bytes again into a list of its own; the returns, the `fields` bytes, the list's entries
/// (`count` of them, a dword at `count_at`) and the file positions must match. The copy's list is freed and the
/// original's state put back.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_qualifying_list_load(name: &str, this: usize, file: usize, fields: &[(usize, usize)], list_at: usize, count_at: usize, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    let snapshot = |r: u32| {
        let bytes: Vec<u8> = fields.iter().flat_map(|&(o, n)| core::slice::from_raw_parts((this + o) as *const u8, n).to_vec()).collect();
        let (list, n) = (read_usize(this + list_at), read_u32(this + count_at) as i32);
        let entries: Vec<usize> = if list != 0 && r == 1 { (0..n.clamp(0, 256) as usize).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
        (r, bytes, entries)
    };
    let at = exe::crt_ftell(file);
    let r = original();
    let end_o = exe::crt_ftell(file);
    let a = snapshot(r);
    let list = read_usize(this + list_at);
    exe::crt_fseek(file, at, 0);
    let c = copy();
    let end_c = exe::crt_ftell(file);
    let b = snapshot(c);
    let list2 = read_usize(this + list_at);
    if list2 != 0 && list2 != list {
        exe::crt_free(list2);
    }
    write_usize(this + list_at, list);
    let mut k = 0;
    for &(o, n) in fields {
        core::ptr::copy_nonoverlapping(a.1.as_ptr().add(k), (this + o) as *mut u8, n);
        k += n;
    }
    exe::crt_fseek(file, end_o, 0);
    SCOREBOARD.record(a == b && end_o == end_c, || format!("{}({:#x}): original {:x?} at {}, copy {:x?} at {} (from {})", name, this, a, end_o, b, end_c, at));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_wc_concacaf_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_CONCACAF_CUP_LOAD_EXTRA_DATA);
    compare_qualifying_list_load("wc_concacaf_cup_load_extra_data", this, file, &[(0xb6, 4), (0xba, 3)], 0xb2, 0xb6, || o(this, file), || wc_concacaf_cup_load_extra_data(this, file))
}

/// Comparer for `wc_concacaf_cup_save_extra_data`: it writes the saved game (it cannot run twice), so only the
/// original runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_wc_concacaf_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_CONCACAF_CUP_SAVE_EXTRA_DATA)(this, file)
}

pub(crate) unsafe extern "thiscall" fn compare_wc_oceania_league_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_OCEANIA_LEAGUE_LOAD_EXTRA_DATA);
    compare_qualifying_list_load("wc_oceania_league_load_extra_data", this, file, &[(wc_oceania_league_fields::EXEMPT_COUNT, 1), (0xf3, 4)], wc_turnover_consts::ENTRANT_LIST, 0xf3,
        || o(this, file), || wc_oceania_league_load_extra_data(this, file))
}

// ---------- cx17_4: the South American qualifying's and the World Cup's own data in the saved game (wc_south_american_league.cpp, world_cup.cpp) ----------

/// Reads the South American qualifying's own data from the saved game (`exe::crt_fread`, cdecl): the exempt count
/// (`wc_south_american_league_fields::EXEMPT_COUNT`, a byte); short, the error box of line 0x2ff and 0. Returns 1.
/// Original: `WcSouthAmericanLeague::load_extra_data` (0x921590, wc_south_american_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_south_american_league_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + wc_south_american_league_fields::EXEMPT_COUNT, 1, 1, file) != 1 {
        show_error_at(wc_turnover_consts::WC_SOUTH_AMERICAN_LEAGUE_CPP, 0x2ff);
        return 0;
    }
    covered!("cx17_4 south american qualifying loaded");
    1
}

/// The World Cup's saved fields, in the order the game writes and reads them: the 32 draw slots of 5 bytes
/// (`world_cup_fields::DRAW_SLOT_CLUB`, club and pot), the seeding day and its year offset (a word each).
const WORLD_CUP_SAVED_FIELDS: [(usize, u32, u32); 3] = [(world_cup_fields::DRAW_SLOT_CLUB, 5, 0x20), (world_cup_fields::SEEDING_DAY, 2, 1), (world_cup_fields::SEEDING_YEAR_OFFSET, 2, 1)];

/// Reads the World Cup's own data from the saved game (`exe::crt_fread`, cdecl), the fields of `WORLD_CUP_SAVED_FIELDS`
/// in order; a short read shows the world_cup.cpp box (lines 0x53e, 0x546 and 0x54d) and returns 0. Returns 1.
/// Original: `WorldCup::load_extra_data` (0x92f000, world_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn world_cup_load_extra_data(this: usize, file: usize) -> u32 {
    for ((at, size, count), line) in WORLD_CUP_SAVED_FIELDS.into_iter().zip([0x53e, 0x546, 0x54d]) {
        if exe::crt_fread(this + at, size, count, file) != count {
            show_error_at(world_cup_knockout_consts::WORLD_CUP_CPP, line);
            return 0;
        }
    }
    covered!("cx17_4 world cup loaded");
    1
}

/// Writes the World Cup's own data to the saved game (`exe::crt_fwrite`, cdecl, unchecked), the fields of
/// `WORLD_CUP_SAVED_FIELDS` in order. Returns what the last write returned.
/// Original: `WorldCup::save_extra_data` (0x92f150, world_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn world_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx17_4 world cup saved");
    let mut r = 0;
    for (at, size, count) in WORLD_CUP_SAVED_FIELDS {
        r = exe::crt_fwrite(this + at, size, count, file); // cx17_4: the World Cup's fields
    }
    r
}

/// Comparer of a reader of fixed fields: the original reads first; the file goes back to where it was, the fields to
/// what they held, and the copy reads the same bytes again; the returns, the `fields` bytes and the file positions must
/// match. Then the original's fields and position are put back.
pub(crate) unsafe fn compare_fixed_fields_load(name: &str, this: usize, file: usize, fields: &[(usize, usize)], original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    let snapshot = || -> Vec<u8> { fields.iter().flat_map(|&(o, n)| core::slice::from_raw_parts((this + o) as *const u8, n).to_vec()).collect() };
    let restore = |bytes: &[u8]| {
        let mut k = 0;
        for &(o, n) in fields {
            core::ptr::copy_nonoverlapping(bytes.as_ptr().add(k), (this + o) as *mut u8, n);
            k += n;
        }
    };
    let before = snapshot();
    let at = exe::crt_ftell(file);
    let r = original();
    let (end_o, a) = (exe::crt_ftell(file), snapshot());
    restore(&before);
    exe::crt_fseek(file, at, 0);
    let c = copy();
    let (end_c, b) = (exe::crt_ftell(file), snapshot());
    restore(&a);
    exe::crt_fseek(file, end_o, 0);
    SCOREBOARD.record(r == c && a == b && end_o == end_c, || format!("{}({:#x}): original {} {:x?} at {}, copy {} {:x?} at {} (from {})", name, this, r, a, end_o, c, b, end_c, at));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_wc_south_american_league_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_SOUTH_AMERICAN_LEAGUE_LOAD_EXTRA_DATA);
    compare_fixed_fields_load("wc_south_american_league_load_extra_data", this, file, &[(wc_south_american_league_fields::EXEMPT_COUNT, 1)],
        || o(this, file), || wc_south_american_league_load_extra_data(this, file))
}

pub(crate) unsafe extern "thiscall" fn compare_world_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WORLD_CUP_LOAD_EXTRA_DATA);
    compare_fixed_fields_load("world_cup_load_extra_data", this, file, &[(world_cup_fields::DRAW_SLOT_CLUB, 0xa0), (world_cup_fields::SEEDING_DAY, 4)],
        || o(this, file), || world_cup_load_extra_data(this, file))
}

/// Comparer for `world_cup_save_extra_data`: it writes the saved game (it cannot run twice), so only the original runs;
/// the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_world_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WORLD_CUP_SAVE_EXTRA_DATA)(this, file)
}

// ---------- sbI_4: the squad manager object ----------

pub(crate) const FN_SQUAD_MANAGER_LOAD_SBI: usize = 0x859bc0; // SQUAD_MANAGER::load thiscall(this, save) ret 4 -> 1/0

/// Builds the squad manager: the CD check (`find_game_cd`, the no-CD patch read at 0x859ade and 0x859b21), the
/// registration year (+0, short) 0 and, with a saved game (`save`), the year read from it (`SQUAD_MANAGER::load`, its
/// result not looked at). A new game sets the year later (`FN_SQUAD_MANAGER_INIT_NEW_GAME`). Returns this.
/// Original: `SQUAD_MANAGER::SQUAD_MANAGER` (0x859aa0, squad_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_squad_manager(this: usize, save: usize) -> usize {
    find_game_cd(0x859ade, 0x859b21);
    write_u16(this, 0); // +0: the registration year
    if save != 0 {
        covered!("sbI_4 squad manager from the saved game");
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_SQUAD_MANAGER_LOAD_SBI);
        load(this, save); // sbI_4: the year from the saved game
    }
    this
}

/// Comparer for `new_squad_manager`: only the original runs (it waits for the CD and reads the saved game); without a
/// saved game the year must be 0.
pub(crate) unsafe extern "thiscall" fn compare_new_squad_manager(this: usize, save: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_SQUAD_MANAGER)(this, save);
    SCOREBOARD.record(r == this && (save != 0 || read_u16(this) == 0),
        || format!("new_squad_manager(save {:#x}): returned {:#x}, year {}", save, r, read_u16(this)));
    r
}

// ---------- rx07_4: the contract manager written to the saved game and destroyed (contract_manager.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\contract_manager.cpp" (the error boxes).
pub(crate) const CONTRACT_MANAGER_CPP: usize = 0x9a8190;

/// "contract.dat", the contract manager's file in the saved game.
pub(crate) const CONTRACT_DAT: usize = 0x9af818;

/// The size of a contract talks record (`contract_manager_fields::TALKS_RECORDS`).
pub(crate) const TALKS_RECORD_SIZE: u32 = 0x15;

/// The size of a contract offer in the two offer lists.
pub(crate) const CONTRACT_OFFER_SIZE: u32 = 0x6f;

/// The version byte the contract manager writes at the end of contract.dat.
pub(crate) const CONTRACT_DAT_VERSION: u8 = 1;

/// The "Save Game Error" box of contract_manager.cpp: the line and its text (title 0x9af90c, body 0x9af828).
pub(crate) unsafe fn contract_save_error_box(line: u32, text: usize) {
    award_load_error_box(CONTRACT_MANAGER_CPP, line, text, (0x9af90c, 0x9af828));
}

/// Writes `n` records of `size` bytes from `data` to the open file `z`; true when all went.
pub(crate) unsafe fn contract_write(data: usize, size: u32, n: u32, z: usize) -> bool {
    exe::zwrite(data, size, n, z) == n
}

/// Writes an offer list to contract.dat: its count (the list's word; 0 without a list) in 2 bytes, then each offer
/// (`CONTRACT_OFFER_SIZE` bytes) walked from the head. The failed count gives `count_line`, a failed offer `offer_line`.
pub(crate) unsafe fn contract_write_offer_list(list: usize, z: usize, count_line: u32, offer_line: u32) -> Option<(u32, usize)> {
    let mut count = 0u32; // the original's dword holds the word with garbage above it; only 2 bytes go
    if list != 0 {
        count = read_u16(list + llist::COUNT) as u32;
    }
    if !contract_write(&mut count as *mut u32 as usize, 2, 1, z) {
        return Some((count_line, 0x9af98c)); // "cannot write offers count"
    }
    if list == 0 {
        return None;
    }
    write_usize(list + llist::CURSOR, read_usize(list + llist::HEAD));
    let mut e = exe::llist_get_next(list);
    while e != 0 {
        if !contract_write(e, CONTRACT_OFFER_SIZE, 1, z) {
            return Some((offer_line, 0x9af954)); // "cannot write offer"
        }
        e = exe::llist_get_next(list);
    }
    None
}

/// The contents of contract.dat in the order `CONTRACT_MANAGER::load_from_disk` reads them; the first failed write
/// gives its line and text.
pub(crate) unsafe fn contract_write_file(this: usize, z: usize) -> Option<(u32, usize)> {
    let blocks: [(usize, usize, u32, (u32, usize), (u32, usize)); 3] = [
        (contract_manager_fields::TALKS_COUNT, contract_manager_fields::TALKS_RECORDS, TALKS_RECORD_SIZE, (0x3216, 0x9afb7c), (0x3221, 0x9afb34)),
        (contract_manager_fields::CONTRACT_COUNT, 0, 0x50, (0x3229, 0x9afae4), (0x3234, 0x9afaa0)),
        (contract_manager_fields::DECISION_COUNT, contract_manager_fields::DECISION_DATES, 0xe, (0x323c, 0x9afa54), (0x3247, 0x9afa14)),
    ];
    for (count, array, size, count_error, array_error) in blocks {
        if !contract_write(this + count, 4, 1, z) {
            return Some(count_error);
        }
        let n = read_u32(this + count);
        if n != 0 && !contract_write(read_usize(this + array), size, n, z) {
            return Some(array_error);
        }
    }
    if !contract_write(this + contract_manager_fields::DECISION_NEXT_INDEX, 4, 1, z) {
        return Some((0x324f, 0x9af9cc)); // "cannot write current decision index"
    }
    for (list, count_line, offer_line) in [(contract_manager_fields::CONTRACT_OFFERS, 0x325e, 0x326c), (contract_manager_fields::HELD_OFFERS, 0x327d, 0x328b)] {
        if let Some(error) = contract_write_offer_list(read_usize(this + list), z, count_line, offer_line) {
            return Some(error);
        }
    }
    let version = CONTRACT_DAT_VERSION;
    if !contract_write(&version as *const u8 as usize, 1, 1, z) {
        return Some((0x3294, 0x9af91c)); // "cannot write version"
    }
    None
}

/// Rule: the contract manager written to the saved game. Decision dates added since the last sort
/// (`contract_manager_fields::DECISIONS_ADDED` set) are sorted from the next one to process to the end
/// (`exe::crt_qsort` with `contract_day_globals::COMPARE_DECISIONS`) and the mark cleared. contract.dat
/// (`exe::zopen`(save, "contract.dat", 1, 0x16, 4)) gets the talks (count and 21-byte records), the contracts (count
/// and 80-byte records), the decision dates (count and 14-byte records), the next decision index, the two offer lists
/// (count in 2 bytes and 111-byte offers) and the version byte 1, then is closed. Each failure shows the "Save Game
/// Error" box with its line (0x320f the file, 0x3216 to 0x3294 the blocks) and stops.
///
/// Defect of the original: after a failed write the file is left open (no `zclose`); the copy does the same.
/// Original: `CONTRACT_MANAGER::save_to_disk` (0x4dc3a0, contract_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn contract_manager_save_to_disk(this: usize, save: usize) {
    if read_u32(this + contract_manager_fields::DECISIONS_ADDED) != 0 {
        covered!("rx07_4 decision dates sorted");
        let next = read_u32(this + contract_manager_fields::DECISION_NEXT_INDEX);
        let first = read_usize(this + contract_manager_fields::DECISION_DATES).wrapping_add((next as usize).wrapping_mul(0xe));
        exe::crt_qsort(first, read_u32(this + contract_manager_fields::DECISION_COUNT).wrapping_sub(next), 0xe, contract_day_globals::COMPARE_DECISIONS);
        write_u32(this + contract_manager_fields::DECISIONS_ADDED, 0);
    }
    let mut z = exe::zopen(save, CONTRACT_DAT, 1, 0x16, 4);
    if z == 0 {
        return contract_save_error_box(0x320f, 0x9afbd0); // "unable to open save game"
    }
    if let Some((line, text)) = contract_write_file(this, z) {
        return contract_save_error_box(line, text);
    }
    covered!("rx07_4 contract.dat saved");
    exe::zclose(&mut z);
}

/// Comparer for `contract_manager_save_to_disk`: it writes the file once; only the original runs (the save proof
/// compares the written game).
pub(crate) unsafe extern "thiscall" fn compare_contract_manager_save_to_disk(this: usize, save: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CONTRACT_MANAGER_SAVE_TO_DISK)(this, save)
}

/// Rule: the contract manager destroyed with the game. The contract, decision date and talks arrays are freed
/// (`exe::crt_free`, when set) and each of the two offer lists destroyed (`exe::drop_llist`) and deleted
/// (`exe::crt_operator_delete`). The fields keep their values (the caller deletes the object).
/// Original: `CONTRACT_MANAGER::~CONTRACT_MANAGER` (0x4c74f0, contract_manager.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn contract_manager_destructor(this: usize) {
    for field in [0, contract_manager_fields::DECISION_DATES, contract_manager_fields::TALKS_RECORDS] {
        let p = read_usize(this + field);
        if p != 0 {
            exe::crt_free(p);
        }
    }
    for field in [contract_manager_fields::CONTRACT_OFFERS, contract_manager_fields::HELD_OFFERS] {
        let list = read_usize(this + field);
        if list != 0 {
            covered!("rx07_4 offer list destroyed");
            exe::drop_llist(list);
            exe::crt_operator_delete(list);
        }
    }
}

/// Comparer for `contract_manager_destructor`: it frees; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_contract_manager_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_CONTRACT_MANAGER_DESTRUCTOR)(this)
}

// ---------- rx07_5: the contract manager read from the saved game (contract_manager.cpp) ----------

/// How a block of contract.dat failed: a short read ("Load Game Error") or an allocation ("Memory Allocation Error"),
/// with the line and the text of the box.
#[derive(Clone, Copy)]
pub(crate) enum ContractLoadError {
    Read(u32, usize),
    Memory(u32, usize),
}

/// Shows the box of a failed load: "Load Game Error" (body 0x9af334, "The save game is corrupted...") or "Memory
/// Allocation Error" (body 0x9a7ff8), with the line and text of contract_manager.cpp.
pub(crate) unsafe fn contract_load_error_box(error: ContractLoadError) {
    match error {
        ContractLoadError::Read(line, text) => award_load_error_box(CONTRACT_MANAGER_CPP, line, text, (0x9af3e0, 0x9af334)),
        ContractLoadError::Memory(line, text) => award_load_error_box(CONTRACT_MANAGER_CPP, line, text, (0x9a8108, 0x9a7ff8)),
    }
}

/// Reads `n` records of `size` bytes from the open file `z` into `data`, else the error.
pub(crate) unsafe fn contract_read(data: usize, size: u32, n: u32, z: usize, error: ContractLoadError) -> Result<(), ContractLoadError> {
    if exe::zread(data, size, n, z) == n { Ok(()) } else { Err(error) }
}

/// A counted block of contract.dat: the count read into `capacity` (4 bytes) and copied to `used`; when not zero, an
/// array of `size`-byte records allocated (`exe::crt_malloc`) at `array` and, unless `read_records` is false, read in
/// one go. Returns the count.
pub(crate) unsafe fn contract_read_counted(this: usize, z: usize, (capacity, used, array, size): (usize, usize, usize, u32), read_records: bool,
                                           errors: [ContractLoadError; 3]) -> Result<u32, ContractLoadError> {
    contract_read(this + capacity, 4, 1, z, errors[0])?;
    let n = read_u32(this + capacity);
    write_u32(this + used, n);
    if n == 0 {
        return Ok(0);
    }
    let p = exe::crt_malloc(n.wrapping_mul(size));
    write_usize(this + array, p);
    if p == 0 {
        return Err(errors[1]);
    }
    if read_records {
        contract_read(p, size, n, z, errors[2])?;
    }
    Ok(n)
}

/// The contracts of a save up to 0x3e032 (76-byte records) moved to the 80-byte layout: the first 0x40 bytes as they
/// are (the dates through `exe::date_operator_3d`, +0x39 left alone), the flags (+0x40) and grievances (+0x45)
/// zeroed, and the last bytes of the old record (+0x40 to +0x4b) moved to the new places.
///
/// Defect of the original: the old records are read into the new array, and the conversion reads the old buffer,
/// which was never filled (`old` is fresh from `malloc`); the copy does the same.
pub(crate) unsafe fn convert_old_contracts(this: usize, old: usize) {
    let mut k = 0i32;
    while k < read_i32(this + contract_manager_fields::CONTRACT_CAPACITY) {
        let (n, o) = (read_usize(this).wrapping_add(k as usize * 0x50), old.wrapping_add(k as usize * 0x4c));
        for off in (0..0x1c).step_by(4) {
            write_u32(n + off, read_u32(o + off));
        }
        for off in 0x1c..0x21 {
            write_u8(n + off, read_u8(o + off));
        }
        write_u32(n + contract::RELEASE_FEE, read_u32(o + contract::RELEASE_FEE));
        let mut scratch = [0u32; 2];
        exe::date_operator_3d(n + contract::DATE_STARTED, scratch.as_mut_ptr() as usize, o + contract::DATE_STARTED);
        exe::date_operator_3d(n + contract::CONTRACT_EXPIRES, scratch.as_mut_ptr() as usize, o + contract::CONTRACT_EXPIRES);
        // the original merges the type byte in three bit-field steps (bits 0..5, 6, 7), all from the old byte
        write_u8(n + contract::CONTRACT_TYPE, read_u8(o + contract::CONTRACT_TYPE));
        write_u32(n + contract::PREVIOUS_WAGE, read_u32(o + contract::PREVIOUS_WAGE));
        write_u8(n + contract::SQUAD_NUMBER, read_u8(o + contract::SQUAD_NUMBER));
        write_u16(n + contract::CLUB_APPEARANCES, read_u16(o + contract::CLUB_APPEARANCES));
        write_u8(n + contract::HAPPINESS, read_u8(o + contract::HAPPINESS));
        write_u8(n + contract::UNHAPPY_FLAG, read_u8(o + contract::UNHAPPY_FLAG));
        write_u8(n + contract::MATCHES_LEFT_OUT, read_u8(o + contract::MATCHES_LEFT_OUT));
        write_u32(n + contract::FLAGS, 0);
        write_u8(n + contract::MORALE, read_u8(o + 0x40)); // the old morale
        write_u32(n + contract::GRIEVANCES, 0);
        write_u8(n + contract::LEAVING_ON_BOSMAN, read_u8(o + 0x45)); // the old Bosman flag
        write_u32(n + contract::TRANSFER_ARRANGED_FOR, read_u32(o + 0x46)); // the old transfer arranged for
        write_u8(n + contract::TRANSFER_STATUS, read_u8(o + 0x4a)); // the old transfer status
        // two nibble merges that end with the whole old byte
        write_u8(n + contract::SQUAD_STATUS, read_u8(o + 0x4b)); // the old squad status
        k += 1;
    }
}

/// The main contract (staff state record +0) of person `s`, as the original reads it inline: 0 for a null person, an
/// id past the count or no contract.
pub(crate) unsafe fn loaded_main_contract(this: usize, s: usize) -> usize {
    if s == 0 || read_i32(s) >= read_i32(G_STAFF_COUNT) {
        return 0;
    }
    let i = read_i32(contract_manager_staff_state_record(read_usize(s)));
    if i < 0 { 0 } else { (i as usize).wrapping_mul(80).wrapping_add(read_usize(this)) }
}

/// Each main contract names the person of the table slot that holds it (the slot index, written only when it differs).
pub(crate) unsafe fn relink_main_contracts(this: usize) {
    for k in 0..read_i32(G_STAFF_COUNT).max(0) as usize {
        let s = read_usize(G_STAFF_TABLE).wrapping_add(k * staff::SIZE);
        let c = loaded_main_contract(this, s);
        if c != 0 && read_usize(c) != k {
            covered!("rx07_5 contract relinked");
            write_usize(c, k);
        }
    }
}

/// An offer list of contract.dat: the count (2 bytes, signed); when not zero, a new list (`exe::crt_operator_new` of
/// 0xe and `exe::new_llist`) at `field` and the 111-byte offers appended (`exe::llist_add_tail`). Without memory, the
/// held list stops with `no_list` (the first list goes on with none).
pub(crate) unsafe fn contract_read_offer_list(this: usize, z: usize, field: usize, count_line: u32, offer_line: u32, no_list: Option<ContractLoadError>) -> Result<(), ContractLoadError> {
    let mut count = 0i16;
    contract_read(&mut count as *mut i16 as usize, 2, 1, z, ContractLoadError::Read(count_line, 0x9af480))?; // "cannot read offers count"
    if count == 0 {
        return Ok(());
    }
    let p = exe::crt_operator_new(0xe);
    let list = if p != 0 { exe::new_llist(p) } else { 0 };
    write_usize(this + field, list);
    if list == 0 {
        if let Some(error) = no_list {
            return Err(error);
        }
    }
    let mut offer = [0u8; CONTRACT_OFFER_SIZE as usize];
    let mut k = 0i16;
    while k < count {
        contract_read(offer.as_mut_ptr() as usize, CONTRACT_OFFER_SIZE, 1, z, ContractLoadError::Read(offer_line, 0x9af448))?; // "cannot read offer"
        exe::llist_add_tail(read_usize(this + field), offer.as_ptr() as usize, CONTRACT_OFFER_SIZE);
        k += 1;
    }
    Ok(())
}

/// Whether the C string at `s` is "Shevchenko" (0x9af3f0).
pub(crate) unsafe fn is_shevchenko(s: usize) -> bool {
    let mut k = 0;
    loop {
        let (a, b) = (read_u8(s + k), read_u8(0x9af3f0 + k));
        if a != b {
            return false;
        }
        if a == 0 {
            return true;
        }
        k += 1;
    }
}

/// Saves without the version byte: each current offer of a person whose second name is "Shevchenko" ends on 1 June
/// 2004; any other offer ending before 2000 ends on 1 June 2002.
pub(crate) unsafe fn fix_offer_ends_of_old_save(this: usize) {
    let list = read_usize(this + contract_manager_fields::CONTRACT_OFFERS);
    if list == 0 {
        return;
    }
    write_usize(list + llist::CURSOR, read_usize(list + llist::HEAD));
    let mut e = exe::llist_get_next(list);
    while e != 0 {
        let name = read_usize(read_usize(G_STAFF_TABLE).wrapping_add(read_usize(e).wrapping_mul(staff::SIZE)) + staff::SECOND_NAME);
        let year = if is_shevchenko(name) { Some(0x7d4) } else if read_u16(e + 0x2f) < 2000 { Some(0x7d2) } else { None }; // the offer's end year
        if let Some(year) = year {
            covered!("rx07_5 old offer end fixed");
            let (mut date, mut scratch) = ([0u16; 4], [0u32; 2]);
            let d = exe::date_date_549f70(&mut date, 1, 5, year, u32::MAX);
            exe::date_operator_3d(e + 0x2d, scratch.as_mut_ptr() as usize, d); // the offer's contract end
        }
        e = exe::llist_get_next(list);
    }
}

/// After the load, for each person in the table: a loan contract (staff state record +4) next to a main one ends no
/// later than the main one (its end copied from the main contract when the main one ends first, years unsigned, days
/// signed); a loan contract without a main one is dropped: the person leaves every club squad (`club::SQUAD`, the clubs
/// before the national teams), the contract slot is freed (person -1) and the record's loan index cleared (-1).
pub(crate) unsafe fn check_loan_contracts(this: usize) {
    for k in 0..read_i32(G_STAFF_COUNT).max(0) as usize {
        let s = read_usize(G_STAFF_TABLE).wrapping_add(k * staff::SIZE);
        if s == 0 {
            continue;
        }
        let id = read_i32(s);
        if id >= read_i32(G_STAFF_COUNT) {
            continue;
        }
        let state = contract_manager_staff_state_record(id as usize);
        let loan_index = read_i32(state + 4);
        if loan_index < 0 {
            continue;
        }
        let loan = (loan_index as usize).wrapping_mul(80).wrapping_add(read_usize(this));
        if loan == 0 {
            continue;
        }
        let main_index = read_i32(state);
        let main = if main_index < 0 { 0 } else { (main_index as usize).wrapping_mul(80).wrapping_add(read_usize(this)) };
        if main != 0 {
            let (my, ly) = (read_u16(main + contract::CONTRACT_EXPIRES_YEAR), read_u16(loan + contract::CONTRACT_EXPIRES_YEAR));
            if my < ly || (my == ly && read_i16(main + contract::CONTRACT_EXPIRES) < read_i16(loan + contract::CONTRACT_EXPIRES)) {
                covered!("rx07_5 loan end cut to the main contract");
                let mut scratch = [0u32; 2];
                exe::date_operator_3d(loan + contract::CONTRACT_EXPIRES, scratch.as_mut_ptr() as usize, main + contract::CONTRACT_EXPIRES);
            }
            continue;
        }
        covered!("rx07_5 loan without a main contract dropped");
        let clubs = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
        for c in 0..clubs.max(0) as usize {
            for slot in 0..50 {
                let a = read_usize(G_CLUB_TABLE).wrapping_add(c * club::SIZE) + club::SQUAD + slot * 4;
                if read_usize(a) == s {
                    write_usize(a, 0);
                }
            }
        }
        let i = read_i32(state + 4);
        if i != -1 {
            write_i32((i as usize).wrapping_mul(80).wrapping_add(read_usize(this)) as usize, -1);
            write_i32(state + 4, -1);
        }
    }
}

/// The body of the load once contract.dat is open, in the file's order.
pub(crate) unsafe fn contract_load_file(this: usize, z: usize) -> Result<(), ContractLoadError> {
    use ContractLoadError::{Memory, Read};
    let version = read_i32(G_GAME_DATA_VERSION).wrapping_abs();
    if version > 0x3e000 {
        contract_read_counted(this, z, (0x30, contract_manager_fields::TALKS_COUNT, contract_manager_fields::TALKS_RECORDS, TALKS_RECORD_SIZE), true,
            [Read(0x30bf, 0x9af78c), Memory(0x30ca, 0x9af740), Read(0x30d2, 0x9af6f8)])?; // +0x30: the talks capacity
    }
    let new_layout = version > 0x3e032;
    let n = contract_read_counted(this, z, (contract_manager_fields::CONTRACT_CAPACITY, contract_manager_fields::CONTRACT_COUNT, 0, 0x50), new_layout,
        [Read(0x30db, 0x9af6b0), Memory(0x30e8, 0x9af668), Read(0x30f2, 0x9af624)])?;
    if n != 0 {
        if !new_layout {
            covered!("rx07_5 old contracts");
            let old = exe::crt_malloc(n.wrapping_mul(0x4c));
            if old == 0 {
                return Err(Memory(0x30fe, 0x9af5d8));
            }
            contract_read(read_usize(this), 0x4c, n, z, Read(0x3105, 0x9af624))?;
            convert_old_contracts(this, old);
            exe::crt_free(old);
        }
        relink_main_contracts(this);
    }
    contract_read_counted(this, z, (contract_manager_fields::DECISION_CAPACITY, contract_manager_fields::DECISION_COUNT, contract_manager_fields::DECISION_DATES, 0xe), true,
        [Read(0x3141, 0x9af58c), Memory(0x314e, 0x9af548), Read(0x3156, 0x9af508)])?;
    contract_read(this + contract_manager_fields::DECISION_NEXT_INDEX, 4, 1, z, Read(0x315e, 0x9af4c0))?;
    contract_read_offer_list(this, z, contract_manager_fields::CONTRACT_OFFERS, 0x3165, 0x3177, None)?;
    contract_read_offer_list(this, z, contract_manager_fields::HELD_OFFERS, 0x3183, 0x319a, Some(Memory(0x3190, 0x9af3fc)))?;
    let mut version_byte = 0u8;
    if exe::zread(&mut version_byte as *mut u8 as usize, 1, 1, z) == 0 {
        fix_offer_ends_of_old_save(this);
    }
    Ok(())
}

/// Rule: the contract manager read from the saved game's contract.dat (`exe::zopen`(save, "contract.dat", 0, 0x16,
/// 4)), in the order `contract_manager_save_to_disk` writes it: the talks (saves above 0x3e000, `G_GAME_DATA_VERSION`
/// by its absolute value), the contracts (saves up to 0x3e032 in the old 76-byte layout, `convert_old_contracts`;
/// then each main contract relinked to its person), the decision dates and the next index, the two offer lists and the
/// version byte (missing in old saves: `fix_offer_ends_of_old_save`). The file is closed, the loan contracts checked
/// against the main ones (`check_loan_contracts`) and 1 returned. Any failure shows its box ("Load Game Error" or
/// "Memory Allocation Error", lines 0x30b5 to 0x319a) and returns 0.
///
/// The original builds a STAFF_CONTRACT and a Date on its stack for each offer list (0x85e410, 0x54a110) that nothing
/// reads; the copy leaves them out. Defects of the original: after a failure the file is left open (no `zclose`); the
/// old contracts are converted from a buffer never read (`convert_old_contracts`); the copy does the same.
/// Original: `CONTRACT_MANAGER::load_from_disk` (0x4db5c0, contract_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn contract_manager_load_from_disk(this: usize, save: usize) -> u32 {
    let mut z = exe::zopen(save, CONTRACT_DAT, 0, 0x16, 4);
    if z == 0 {
        contract_load_error_box(ContractLoadError::Read(0x30b5, 0x9af7d8)); // "unable to open save game"
        return 0;
    }
    if let Err(error) = contract_load_file(this, z) {
        contract_load_error_box(error);
        return 0;
    }
    exe::zclose(&mut z);
    check_loan_contracts(this);
    covered!("rx07_5 contract.dat loaded");
    1
}

/// Comparer for `contract_manager_load_from_disk`: the save is read once; only the original runs; then the counts must
/// fit their capacities and every main contract must name its person.
pub(crate) unsafe extern "thiscall" fn compare_contract_manager_load_from_disk(this: usize, save: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_CONTRACT_MANAGER_LOAD_FROM_DISK)(this, save);
    if r == 1 {
        let mut wrong = Vec::new();
        for k in 0..read_i32(G_STAFF_COUNT).max(0) as usize {
            let c = loaded_main_contract(this, read_usize(G_STAFF_TABLE).wrapping_add(k * staff::SIZE));
            if c != 0 && read_usize(c) != k {
                wrong.push(k);
            }
        }
        let fits = read_u32(this + contract_manager_fields::CONTRACT_COUNT) <= read_u32(this + contract_manager_fields::CONTRACT_CAPACITY)
            && read_u32(this + contract_manager_fields::DECISION_NEXT_INDEX) <= read_u32(this + contract_manager_fields::DECISION_COUNT);
        SCOREBOARD.record(fits && wrong.is_empty(), || format!("contract_manager_load_from_disk: counts fit {}, main contracts naming another person {:?}", fits, &wrong[..wrong.len().min(20)]));
    }
    r
}

// ---------- rx08_1: the club records object: building, destroying and loading from the save (club_records.cpp) ----------

/// The club records object's own constants: the source file of its error boxes, the history temp file and the save
/// item, the sizes of its arrays and the two bytes a no-CD exe patches in the constructor's CD search.
pub(crate) mod club_records_consts {
    /// "E:\dev\CM3\cm3 00-01\cm3\code\club_records.cpp" (the error boxes).
    pub(crate) const CLUB_RECORDS_CPP: usize = 0x98b6a0;
    /// "club records history.tmp" (in CM3_TEMP) and its record size.
    pub(crate) const HISTORY_TMP: usize = 0x98b6d0;
    pub(crate) const HISTORY_RECORD_SIZE: u32 = 0x38d;
    /// "club records.dat", the item of the saved game.
    pub(crate) const SAVE_ITEM: usize = 0x98de70;
    /// The history file list (FILE_LLIST) at +0 and the number of per-club entries at +0x20 (the club count).
    pub(crate) const HISTORY_LIST: usize = 0;
    pub(crate) const CLUB_ENTRY_COUNT: usize = 0x20;
    /// Size of one all-time or season record set, of one per-club entry and of one queued record news item.
    pub(crate) const RECORD_SIZE: u32 = 0x38b;
    pub(crate) const ENTRY_SIZE: u32 = 0x6a;
    pub(crate) const NEWS_SIZE: u32 = 6;
    /// The constructor's CD search, as patched by a no-CD exe (cm0102-1080): the drive type's `jne` and the found test.
    pub(crate) const CD_DRIVE_TYPE_JUMP: usize = 0x444577;
    pub(crate) const CD_FOUND_TEST: usize = 0x4445b9;
}

/// Empties one per-club entry: the all-time and season indices and the two other indices −1; the season games, the
/// byte +0x11, the word +0x12, the dwords +0x14, +0x18, +0x2c, +0x40 and +0x54 and the seasons recorded zero. The
/// other bytes are left as they are.
pub(crate) unsafe fn reset_club_record_entry(e: usize) {
    for k in [0usize, club_record_entry::SEASON_INDEX, 8, 0xc] {
        write_u32(e + k, u32::MAX);
    }
    write_u8(e + club_record_entry::SEASON_GAMES, 0);
    write_u8(e + 0x11, 0); // a second season counter [inference]
    write_u16(e + 0x12, 0);
    for k in [0x14usize, 0x18, 0x2c, 0x40, 0x54] {
        write_u32(e + k, 0);
    }
    write_u16(e + club_record_entry::SEASONS, 0);
}

/// Builds the club records object (`G_CLUB_RECORDS`): waits for the game CD, opens the history temp file and, with a
/// save, loads the records; without one (or when the load answers 0) starts empty: one entry per club and, for every
/// national team, the most capped of its players as the "international caps" record.
///
/// `Club_Records::Club_Records(save)`: the CD search (`find_game_cd` with this routine's two patchable bytes). The
/// history file list (`club_history_new_file_list`: operator new(8) and FILE_LLIST::FILE_LLIST of
/// "CM3_TEMP\club records history.tmp" with records of 0x38d bytes) at +0; none stops the game (line 0x50). With a
/// save, `club_records_load`; when it answers, that is all. Otherwise the two record pools with their capacities and
/// counts (`club_records_fields::ALL_TIME_*`, `SEASON_*`) zero, the entry count the club count (`G_CLUB_COUNT`), the
/// entries (`malloc` of count × 0x6a; none stops the game, line 0x77), the news queue with its capacity and count
/// zero, every entry emptied (`reset_club_record_entry`). Then each person (`G_STAFF_COUNT`, signed) with
/// international appearances and a nation: the nation's national team (`exe::database_get_national_team`), its
/// all-time records (`exe::club_records_get_all_time_record`, creating them), and when they have no caps holder (−1)
/// or fewer caps (signed word) than the person, the person becomes the holder (`club_record::INTERNATIONAL_CAPS` and
/// the name reference just after it, `exe::fill_staff_name_ref`). Returns the object.
/// Original: `Club_Records::Club_Records` (0x444520, club_records.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_club_records(this: usize, save: usize) -> usize {
    use club_records_consts as c;
    use club_records_fields as f;
    find_game_cd(c::CD_DRIVE_TYPE_JUMP, c::CD_FOUND_TEST);
    let list = club_history_new_file_list(c::HISTORY_TMP, c::HISTORY_RECORD_SIZE);
    write_usize(this + c::HISTORY_LIST, list);
    if list == 0 {
        fatal_error_at(c::CLUB_RECORDS_CPP, 0x50);
    }
    if save != 0 && club_records_load(this, save) != 0 {
        covered!("rx08_1 club records from the save");
        return this;
    }
    covered!("rx08_1 new club records");
    for k in [f::ALL_TIME_CAPACITY, f::ALL_TIME_COUNT, f::ALL_TIME_RECORDS, f::SEASON_COUNT, f::SEASON_RECORDS, f::SEASON_CAPACITY] {
        write_u32(this + k, 0);
    }
    let count = read_u32(G_CLUB_COUNT);
    write_u32(this + c::CLUB_ENTRY_COUNT, count);
    let entries = exe::crt_malloc(count.wrapping_mul(c::ENTRY_SIZE));
    write_usize(this + f::CLUB_ENTRIES, entries);
    if entries == 0 {
        fatal_error_at(c::CLUB_RECORDS_CPP, 0x77);
    }
    for k in [f::NEWS_QUEUE_CAPACITY, f::NEWS_QUEUE_COUNT, f::NEWS_QUEUE] {
        write_u32(this + k, 0);
    }
    for k in 0..read_i32(this + c::CLUB_ENTRY_COUNT).max(0) as usize {
        reset_club_record_entry(entries + k * c::ENTRY_SIZE as usize);
    }
    for id in 0..read_i32(G_STAFF_COUNT).max(0) as isize {
        let person = staff_at(id);
        let caps = person.int_apps();
        if caps == 0 || person.nation().is_null() {
            continue;
        }
        let team = exe::database_get_national_team(person.nation());
        let record = ClubRecord(exe::club_records_get_all_time_record(this, team, 1));
        let held = record.international_caps() as i16;
        if held == -1 || (caps as i16) > held { // rx08_1: the most capped player holds the record
            record.set_international_caps(caps as u16);
            exe::fill_staff_name_ref(person, record.addr() + club_record::INTERNATIONAL_CAPS + 2);
        }
    }
    this
}

/// Comparer for `new_club_records`: it searches the CD, opens the temp file and allocates (or loads): it cannot run
/// twice. Only the original runs; the copy is proven by the new career (Rust mode) and by loading the holiday save
/// (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_new_club_records(this: usize, save: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_CLUB_RECORDS)(this, save)
}

/// Destroys the club records object: the history file list, the two record pools, the per-club entries and the news
/// queue.
///
/// `Club_Records::~Club_Records()`: the history list present is destroyed (FILE_LLIST::~FILE_LLIST, then `operator
/// delete`) and zeroed; each array present is freed (`free`) and its pointer zeroed with its capacity and count (the
/// entries with their count).
/// Original: `Club_Records::~Club_Records` (0x4448a0, club_records.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn drop_club_records(this: usize) {
    use club_records_consts as c;
    use club_records_fields as f;
    let list = read_usize(this + c::HISTORY_LIST);
    if list != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(club_history_consts::FILE_LLIST_DESTRUCTOR);
        destroy(list);
        exe::crt_operator_delete(list);
        write_usize(this + c::HISTORY_LIST, 0);
    }
    let arrays: [(usize, &[usize]); 4] = [(f::ALL_TIME_RECORDS, &[f::ALL_TIME_CAPACITY, f::ALL_TIME_COUNT]),
        (f::SEASON_RECORDS, &[f::SEASON_CAPACITY, f::SEASON_COUNT]), (f::CLUB_ENTRIES, &[c::CLUB_ENTRY_COUNT]),
        (f::NEWS_QUEUE, &[f::NEWS_QUEUE_CAPACITY, f::NEWS_QUEUE_COUNT])];
    for (pointer, sizes) in arrays {
        let p = read_usize(this + pointer);
        if p != 0 {
            exe::crt_free(p);
            write_usize(this + pointer, 0);
            for &k in sizes {
                write_u32(this + k, 0);
            }
        }
    }
}

/// Comparer for `drop_club_records`: it frees, so it cannot run twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_club_records(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_CLUB_RECORDS)(this)
}

/// Reads `n` items of `size` bytes from an open save item; a short read shows the error box of `file` (the source
/// file's path) at `row` and stops the game.
pub(crate) unsafe fn zread_or_stop(file: usize, row: u32, z: usize, data: usize, size: u32, n: u32) {
    if exe::zread(data, size, n, z) != n {
        fatal_error_at(file, row);
    }
}

/// `zread_or_stop` with club_records.cpp's boxes.
unsafe fn club_records_read_or_stop(z: usize, data: usize, size: u32, n: u32, row: u32) {
    zread_or_stop(club_records_consts::CLUB_RECORDS_CPP, row, z, data, size, n);
}

/// Reads one array of the save item: its capacity and its count (dwords), then, with a positive capacity, the array
/// (`malloc` of capacity × `size`, kept in `pointer` before the check) and its `count` items when there are any;
/// without a capacity the pointer is zero. The four rows are the boxes of the two reads, the allocation and the items.
unsafe fn club_records_read_array(this: usize, z: usize, (pointer, capacity, count): (usize, usize, usize), size: u32, rows: [u32; 4]) {
    club_records_read_or_stop(z, this + capacity, 4, 1, rows[0]);
    club_records_read_or_stop(z, this + count, 4, 1, rows[1]);
    let cap = read_i32(this + capacity);
    if cap <= 0 {
        write_usize(this + pointer, 0);
        return;
    }
    let p = exe::crt_malloc((cap as u32).wrapping_mul(size));
    write_usize(this + pointer, p);
    if p == 0 {
        fatal_error_at(club_records_consts::CLUB_RECORDS_CPP, rows[2]);
    }
    let n = read_i32(this + count);
    if n > 0 {
        club_records_read_or_stop(z, p, size, n as u32, rows[3]);
    }
}

/// Whether a loaded per-club entry is usable: the season index below the season capacity and the all-time index below
/// the all-time capacity (the capacities, not the counts), and the four indices not below −1 (signed).
unsafe fn club_record_entry_is_valid(this: usize, e: usize) -> bool {
    use club_records_fields as f;
    let (all_time, season) = (read_i32(e), read_i32(e + club_record_entry::SEASON_INDEX));
    season < read_i32(this + f::SEASON_CAPACITY) && season >= -1 && all_time < read_i32(this + f::ALL_TIME_CAPACITY)
        && all_time >= -1 && read_i32(e + 8) >= -1 && read_i32(e + 0xc) >= -1
}

/// Reads the club records from the saved game's "club records.dat" item.
///
/// `Club_Records::load(save)`: no save: the club_records.cpp 0x1515 box and 0; the item missing (`zopen` with 0, 0x16,
/// 4): the 0x151d box and 0. Then, each short read or failed allocation stopping the game: the all-time pool
/// (`club_records_read_array`: capacity, count, 0x38b-byte records; rows 0x1524, 0x152c, 0x1538, 0x1543), the season
/// pool (0x1552, 0x155a, 0x1566, 0x1571); the entry count (0x1580), the entries (`malloc` of count × 0x6a, 0x1589;
/// count entries read, 0x1591); each entry checked (`club_record_entry_is_valid`): a bad one shows the 0x15a2 box the
/// first time (the game goes on) and is emptied (`reset_club_record_entry`); the news queue (capacity, count, 6-byte
/// items; 0x15b9, 0x15c1, 0x15cd, 0x15d8). The item closed; 1.
/// Original: `Club_Records::load` (0x4515a0, club_records.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn club_records_load(this: usize, save: usize) -> u32 {
    use club_records_consts as c;
    use club_records_fields as f;
    if save == 0 {
        show_error_at(c::CLUB_RECORDS_CPP, 0x1515);
        return 0;
    }
    let mut z = exe::zopen(save, c::SAVE_ITEM, 0, 0x16, 4);
    if z == 0 {
        show_error_at(c::CLUB_RECORDS_CPP, 0x151d);
        return 0;
    }
    covered!("rx08_1 load club records");
    club_records_read_array(this, z, (f::ALL_TIME_RECORDS, f::ALL_TIME_CAPACITY, f::ALL_TIME_COUNT), c::RECORD_SIZE, [0x1524, 0x152c, 0x1538, 0x1543]);
    club_records_read_array(this, z, (f::SEASON_RECORDS, f::SEASON_CAPACITY, f::SEASON_COUNT), c::RECORD_SIZE, [0x1552, 0x155a, 0x1566, 0x1571]);
    club_records_read_or_stop(z, this + c::CLUB_ENTRY_COUNT, 4, 1, 0x1580);
    let count = read_i32(this + c::CLUB_ENTRY_COUNT);
    let entries = exe::crt_malloc((count as u32).wrapping_mul(c::ENTRY_SIZE));
    write_usize(this + f::CLUB_ENTRIES, entries);
    if entries == 0 {
        fatal_error_at(c::CLUB_RECORDS_CPP, 0x1589);
    }
    club_records_read_or_stop(z, entries, c::ENTRY_SIZE, count as u32, 0x1591);
    let mut warned = false;
    for k in 0..count.max(0) as usize {
        let e = entries + k * c::ENTRY_SIZE as usize;
        if club_record_entry_is_valid(this, e) {
            continue;
        }
        covered!("rx08_1 bad club records entry");
        if !warned {
            warned = true;
            show_error_at(c::CLUB_RECORDS_CPP, 0x15a2);
        }
        reset_club_record_entry(e); // rx08_1: a bad entry starts over
    }
    club_records_read_array(this, z, (f::NEWS_QUEUE, f::NEWS_QUEUE_CAPACITY, f::NEWS_QUEUE_COUNT), c::NEWS_SIZE, [0x15b9, 0x15c1, 0x15cd, 0x15d8]);
    exe::zclose(&mut z);
    1
}

/// Comparer for `club_records_load`: it allocates and reads the save item, so it cannot run twice; only the original
/// runs. The copy is proven by loading the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_club_records_load(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_CLUB_RECORDS_LOAD)(this, save)
}

// ---------- rx08_2: the club records written to the saved game (club_records.cpp) ----------

/// Writes `n` items of `size` bytes to an open save item; a short write shows the error box of `file` (the source
/// file's path) at `row` and stops the game.
pub(crate) unsafe fn zwrite_or_stop(file: usize, row: u32, z: usize, data: usize, size: u32, n: u32) {
    if exe::zwrite(data, size, n, z) != n {
        fatal_error_at(file, row);
    }
}

/// `zwrite_or_stop` with club_records.cpp's boxes.
unsafe fn club_records_write_or_stop(z: usize, data: usize, size: u32, n: u32, row: u32) {
    zwrite_or_stop(club_records_consts::CLUB_RECORDS_CPP, row, z, data, size, n);
}

/// Writes one pool of the club records object: its capacity and its count (dwords), then, when the count is positive,
/// the count's records of `size` bytes (the three rows are the boxes of the three writes).
unsafe fn club_records_write_pool(this: usize, z: usize, (pointer, capacity, count): (usize, usize, usize), size: u32, rows: [u32; 3]) {
    club_records_write_or_stop(z, this + capacity, 4, 1, rows[0]);
    club_records_write_or_stop(z, this + count, 4, 1, rows[1]);
    let n = read_i32(this + count);
    if n > 0 {
        club_records_write_or_stop(z, read_usize(this + pointer), size, n as u32, rows[2]);
    }
}

/// Writes the club records into the saved game's "club records.dat" item.
///
/// `Club_Records::save(save)`: no save: the club_records.cpp 0x15fa box and 0. The item opened for writing (`zopen`
/// with 1, 0x16, 4; failing stops the game, line 0x1602). Then, each short write stopping the game: the all-time pool
/// (`club_records_write_pool`: capacity, count and, with a positive count, the 0x38b-byte records; rows 0x1609,
/// 0x1611, 0x161c), the season pool (0x1625, 0x162d, 0x1638), the entry count (0x1641) and the 0x6a-byte entries,
/// written whatever the count (0x1649), the news queue (capacity, count and the 6-byte items; 0x1651, 0x1659, 0x1664).
/// The item closed; 1. The layout is the one `club_records_load` reads.
/// Original: `Club_Records::save` (0x451ff0, club_records.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn club_records_save(this: usize, save: usize) -> u32 {
    use club_records_consts as c;
    use club_records_fields as f;
    if save == 0 {
        show_error_at(c::CLUB_RECORDS_CPP, 0x15fa);
        return 0;
    }
    let mut z = zip_open_item(save, c::SAVE_ITEM);
    if z == 0 {
        fatal_error_at(c::CLUB_RECORDS_CPP, 0x1602);
    }
    covered!("rx08_2 save club records");
    club_records_write_pool(this, z, (f::ALL_TIME_RECORDS, f::ALL_TIME_CAPACITY, f::ALL_TIME_COUNT), c::RECORD_SIZE, [0x1609, 0x1611, 0x161c]);
    club_records_write_pool(this, z, (f::SEASON_RECORDS, f::SEASON_CAPACITY, f::SEASON_COUNT), c::RECORD_SIZE, [0x1625, 0x162d, 0x1638]);
    club_records_write_or_stop(z, this + c::CLUB_ENTRY_COUNT, 4, 1, 0x1641);
    let entries = read_u32(this + c::CLUB_ENTRY_COUNT); // rx08_2: every club entry
    club_records_write_or_stop(z, read_usize(this + f::CLUB_ENTRIES), c::ENTRY_SIZE, entries, 0x1649);
    club_records_write_pool(this, z, (f::NEWS_QUEUE, f::NEWS_QUEUE_CAPACITY, f::NEWS_QUEUE_COUNT), c::NEWS_SIZE, [0x1651, 0x1659, 0x1664]);
    zip_close(&mut z);
    1
}

/// Comparer for `club_records_save`: it writes to the save container and cannot run twice; only the original runs. The
/// copy is proven by the save proof (the .qst written by the original and by the copy, item by item).
pub(crate) unsafe extern "thiscall" fn compare_club_records_save(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_CLUB_RECORDS_SAVE)(this, save)
}

// ---------- rx08_2: the player statistics written to the saved game (player_stats.cpp) ----------

/// The player statistics' source file and save item ("E:\dev\CM3\cm3 00-01\cm3\code\player_stats.cpp" and "player
/// stats.dat"), the entry count after `player_stats_fields::PLAYER_ENTRIES` and the sizes of the three arrays.
pub(crate) mod player_stats_save_consts {
    pub(crate) const PLAYER_STATS_CPP: usize = 0xa78310;
    pub(crate) const SAVE_ITEM: usize = 0xa784e8;
    pub(crate) const ENTRY_COUNT: usize = 0x34;
    pub(crate) const CATEGORY_SIZE: u32 = 0x20;
    pub(crate) const ENTRY_SIZE: u32 = 0x27;
    pub(crate) const LANGUAGE_SIZE: u32 = 6;
}

/// Writes the player statistics into the saved game's "player stats.dat" item.
///
/// `PlayerStats::save_stats(save)`: no save: the player_stats.cpp 0xe09 box and 0. The item opened for writing
/// (`zip_open_item`; failing stops the game, line 0xe11). Then, each short write stopping the game: the category
/// capacity and count (0xe18, 0xe20) and the count's 0x20-byte category records (0xe28), the entry count (0xe30) and
/// its 0x27-byte per-player entries (0xe38), the four rating doubles (`RATING_SUM`, `RATED_COUNT`,
/// `FLAGGED_RATING_SUM`, `FLAGGED_RATED_COUNT`; 0xe40, 0xe48, 0xe50, 0xe58) and the free category count (0xe60). The
/// languages last, where a short write only shows the box (0xe68, 0xe6e, 0xe74), closes the item and answers 0: the
/// capacity, the count and as many 6-byte records as the capacity (not the count; `player_stats_load` reads the
/// same). The item closed; 1.
/// Original: `PlayerStats::save_stats` (0x7c55a0, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_stats_save(this: usize, save: usize) -> u32 {
    use player_stats_fields as f;
    use player_stats_save_consts as c;
    if save == 0 {
        show_error_at(c::PLAYER_STATS_CPP, 0xe09);
        return 0;
    }
    let mut z = zip_open_item(save, c::SAVE_ITEM);
    if z == 0 {
        fatal_error_at(c::PLAYER_STATS_CPP, 0xe11);
    }
    covered!("rx08_2 save player stats");
    let write = |data: usize, size: u32, n: u32, row: u32| zwrite_or_stop(c::PLAYER_STATS_CPP, row, z, data, size, n);
    write(this + f::CATEGORY_CAPACITY, 4, 1, 0xe18);
    write(this + f::CATEGORY_COUNT, 4, 1, 0xe20);
    write(read_usize(this + f::CATEGORY_RECORDS), c::CATEGORY_SIZE, read_u32(this + f::CATEGORY_COUNT), 0xe28);
    write(this + c::ENTRY_COUNT, 4, 1, 0xe30);
    let entries = read_u32(this + c::ENTRY_COUNT); // rx08_2: every player's entry
    write(read_usize(this + f::PLAYER_ENTRIES), c::ENTRY_SIZE, entries, 0xe38);
    for (field, row) in [(f::RATING_SUM, 0xe40), (f::RATED_COUNT, 0xe48), (f::FLAGGED_RATING_SUM, 0xe50), (f::FLAGGED_RATED_COUNT, 0xe58)] {
        write(this + field, 8, 1, row);
    }
    write(this + f::FREE_CATEGORY_COUNT, 4, 1, 0xe60);
    let languages = [(this + f::LANGUAGE_CAPACITY, 4, 1, 0xe68), (this + f::LANGUAGE_COUNT, 4, 1, 0xe6e),
        (read_usize(this + f::LANGUAGES), c::LANGUAGE_SIZE, read_u32(this + f::LANGUAGE_CAPACITY), 0xe74)];
    for (data, size, n, row) in languages {
        if exe::zwrite(data, size, n, z) != n {
            show_error_at(c::PLAYER_STATS_CPP, row);
            zip_close(&mut z);
            return 0;
        }
    }
    zip_close(&mut z);
    1
}

/// Comparer for `player_stats_save`: it writes to the save container and cannot run twice; only the original runs. The
/// copy is proven by the save proof (the .qst written by the original and by the copy, item by item).
pub(crate) unsafe extern "thiscall" fn compare_player_stats_save(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_STATS_SAVE)(this, save)
}
