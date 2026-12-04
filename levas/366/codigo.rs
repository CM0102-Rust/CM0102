// ---------- sbH_4: saving the friendlies (friendly.cpp) ----------

/// friendly.cpp, for the error boxes.
const FRIENDLY_SOURCE: usize = 0x9cd0a0;
/// "Friendly.tmp", the friendlies' file in CM3_TEMP.
const FRIENDLY_TEMP_FILE: usize = 0x9cd0f4;
/// The nation of a node of the scheduled slot list (`friendly::SCHEDULED_SLOT_LIST`), a pointer at +4.
const SCHEDULED_SLOTS_NATION: usize = 0x4;
/// The size of a node of the scheduled slot list (`friendly::SCHEDULED_SLOT_LIST`): the club +0, a nation +4, the slot
/// count +8 and ten slots of 0x19 bytes from +9.
const SCHEDULED_NODE_SIZE: u32 = 0x107;

/// A club pointer as the club id for the file (−1 for none), in place.
unsafe fn club_to_id(at: usize) {
    let club = read_usize(at);
    write_u32(at, if club != 0 { read_u32(club) } else { u32::MAX });
}

/// Back from the file: id −1 → none, otherwise the club of the id (`club_at`), in place.
unsafe fn id_to_club(at: usize) {
    let id = read_i32(at);
    write_usize(at, if id == -1 { 0 } else { club_at(id as isize).addr() });
}

/// The error box of line `line` and the file closed (`exe::crt_fclose`); false.
unsafe fn friendly_save_failed(f: usize, line: u32) -> bool {
    show_error_at(FRIENDLY_SOURCE, line);
    exe::crt_fclose(f);
    false
}

/// The items of an LLIST in order, its cursor rewound (`exe::llist_get_next`, one at a time as the original).
unsafe fn for_each_list_item(list: usize, mut each: impl FnMut(usize)) {
    Llist(list).set_cursor(Llist(list).head());
    loop {
        let item = exe::llist_get_next(list);
        if item == 0 {
            return;
        }
        each(item);
    }
}

/// One of the friendlies' lists with its count first: the count's place (`exe::crt_ftell`) and a 0 written there
/// (short: the box of line `lines.0`); with the list, its items (`write_item`, counted) and the count written over it
/// (`exe::crt_fseek`(place, 0); short: the box of line `lines.1`); then on to the end (`exe::crt_fseek`(0, 2)). False
/// after a box (the file closed).
unsafe fn save_counted_list(f: usize, list: usize, lines: (u32, u32), mut write_item: impl FnMut(usize)) -> bool {
    let place = exe::crt_ftell(f);
    let mut count = 0u32;
    if exe::crt_fwrite(&mut count as *mut u32 as usize, 4, 1, f) != 1 {
        return friendly_save_failed(f, lines.0);
    }
    if list != 0 {
        for_each_list_item(list, |item| {
            count += 1;
            write_item(item);
        });
        exe::crt_fseek(f, place, 0);
        if exe::crt_fwrite(&mut count as *mut u32 as usize, 4, 1, f) != 1 {
            return friendly_save_failed(f, lines.1);
        }
    }
    exe::crt_fseek(f, 0, 2);
    true
}

/// The 127 tournament slots (`friendly::TOURNAMENT_SLOTS`) written at once with their clubs as ids: a slot in use
/// (`tournament_slot::HOST`) gets its host and its four invited clubs (`tournament_slot::INVITED_CLUBS`) as ids, a free
/// one host −1 (its invited clubs as they are); after the write the clubs back and each slot's competition
/// (`tournament_slot::COMPETITION`) saved by its virtual `comp_vtable::SAVE_TO_TEMP_FILE`(1).
unsafe fn save_tournament_slots(this: Friendly, f: usize) {
    let slots = || (0..0x7f).map(|i| this.addr() + friendly::TOURNAMENT_SLOTS + i * 0x69);
    for slot in slots() {
        let in_use = read_usize(slot + tournament_slot::HOST) != 0;
        club_to_id(slot + tournament_slot::HOST);
        if in_use {
            for j in 0..4 {
                club_to_id(slot + tournament_slot::INVITED_CLUBS + 4 * j);
            }
        }
    }
    exe::crt_fwrite(this.addr() + friendly::TOURNAMENT_SLOTS, 0x69, 0x7f, f);
    for slot in slots() {
        id_to_club(slot + tournament_slot::HOST);
        if read_usize(slot + tournament_slot::HOST) == 0 {
            continue;
        }
        for j in 0..4 {
            id_to_club(slot + tournament_slot::INVITED_CLUBS + 4 * j);
        }
        let comp = read_usize(slot + tournament_slot::COMPETITION);
        if comp != 0 {
            let save: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(comp) + comp_vtable::SAVE_TO_TEMP_FILE));
            save(comp, 1);
        }
    }
}

/// The three clubs of a friendly match record (`friendly_match::REQUESTING_CLUB`, `HOME_CLUB`, `AWAY_CLUB`) as ids, or
/// back.
unsafe fn friendly_match_clubs(m: usize, convert: unsafe fn(usize)) {
    for field in [friendly_match::REQUESTING_CLUB, friendly_match::HOME_CLUB, friendly_match::AWAY_CLUB] {
        convert(m + field);
    }
}

/// A node of the scheduled slot list as ids (`to_ids`) or back: the club +0, the nation +4 (its id at +0; back,
/// [`G_NATION_TABLE`] + `nation::SIZE` × id; −1 none) and the three clubs of each slot (the count a signed byte at +8).
unsafe fn scheduled_node_ids(node: usize, to_ids: bool) {
    let nation = node + SCHEDULED_SLOTS_NATION;
    if to_ids {
        club_to_id(node);
        let p = read_usize(nation);
        write_u32(nation, if p != 0 { read_u32(p) } else { u32::MAX });
    } else {
        id_to_club(node);
        let id = read_i32(nation);
        write_usize(nation, if id == -1 { 0 } else { read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE)) });
    }
    let mut c: i8 = 0;
    while c < read_i8(node + SCHEDULED_SLOT_COUNT) {
        let slot = node + SCHEDULED_SLOTS + (c as isize as usize).wrapping_mul(SCHEDULED_SLOT_SIZE);
        friendly_match_clubs(slot, if to_ids { club_to_id } else { id_to_club });
        c += 1;
    }
}

/// Rule: saving a game writes the friendlies: the pre-season base date and the first tournament id, the AI friendly
/// plan, the 127 tournament slots (and each tournament's competition), the arranged friendlies, the pending
/// tournaments, the requests awaiting a reply, the scheduled slots, the last day of the international friendlies and,
/// per nation, its list of international friendlies; the clubs and nations go as their ids.
///
/// `Friendly::save_to_temp_file(unused)`: CM3_TEMP\Friendly.tmp (`open_temp_file_for_write`; none: the friendly.cpp box
/// of line 0x135b and nothing else). With fwrite (`exe::crt_fwrite`, cdecl): `friendly::PRESEASON_BASE_DATE` (8),
/// `friendly::FIRST_TOURNAMENT_COMP_ID` (2), `friendly::PLANNED_NEXT_INDEX`, `PLANNED_COUNT` and `PLANNED_CAPACITY` (4
/// each) and, with a count and the array, the plan (`friendly::PLANNED_FRIENDLIES`, 0x14 bytes each);
/// `save_tournament_slots`; the lists by `save_counted_list`: the friendlies (`friendly::FRIENDLY_MATCH_LIST`, 0x19
/// bytes each with its three clubs as ids; boxes 0x13b6 and 0x13ee), the pending tournaments (the slot's
/// `tournament_slot::SLOT_INDEX` byte; 0x1401 and 0x141c), the requests awaiting a reply (the record's date, 8 bytes,
/// then its requesting club as an id; 0x142f and 0x1457) and the scheduled slots (`SCHEDULED_NODE_SIZE` bytes as
/// `scheduled_node_ids`; 0x146a and 0x14c6), each record's ids turned back after it is written; then
/// `friendly::INTL_LAST_DAY_DONE` (2; box 0x14d2) and, for each of the `G_NATION_COUNT` nation lists
/// (`friendly::NATION_LISTS`), its count word (box 0x14de) and its items, 4 bytes each (box 0x14ea). The file closed
/// (`exe::crt_fclose`). A box closes the file and stops (the ids of the records already turned back stay right).
/// Original: `Friendly::save_to_temp_file` (0x5c9650, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn friendly_save_to_temp_file(this: usize, _unused: u32) {
    let this = Friendly(this);
    let a = this.addr();
    let f = open_temp_file_for_write(FRIENDLY_TEMP_FILE);
    if f == 0 {
        return show_error_at(FRIENDLY_SOURCE, 0x135b);
    }
    exe::crt_fwrite(a + friendly::PRESEASON_BASE_DATE, 8, 1, f);
    exe::crt_fwrite(a + friendly::FIRST_TOURNAMENT_COMP_ID, 2, 1, f);
    for field in [friendly::PLANNED_NEXT_INDEX, friendly::PLANNED_COUNT, friendly::PLANNED_CAPACITY] {
        exe::crt_fwrite(a + field, 4, 1, f);
    }
    if this.planned_count() != 0 && this.planned_friendlies() != 0 {
        exe::crt_fwrite(this.planned_friendlies(), 0x14, this.planned_count() as u32, f);
    }
    save_tournament_slots(this, f);
    let friendlies = save_counted_list(f, this.friendly_match_list().addr(), (0x13b6, 0x13ee), |m| {
        friendly_match_clubs(m, club_to_id);
        exe::crt_fwrite(m, 0x19, 1, f);
        friendly_match_clubs(m, id_to_club);
    });
    if !friendlies
        || !save_counted_list(f, this.pending_tournament_list().addr(), (0x1401, 0x141c), |item| {
            exe::crt_fwrite(read_usize(item) + tournament_slot::SLOT_INDEX, 1, 1, f);
        })
        || !save_counted_list(f, this.request_reply_list(), (0x142f, 0x1457), |item| {
            let m = read_usize(item);
            club_to_id(m + friendly_match::REQUESTING_CLUB);
            exe::crt_fwrite(m + friendly_match::DATE, 8, 1, f);
            exe::crt_fwrite(m + friendly_match::REQUESTING_CLUB, 4, 1, f);
            id_to_club(m + friendly_match::REQUESTING_CLUB);
        })
        || !save_counted_list(f, this.scheduled_slot_list(), (0x146a, 0x14c6), |node| {
            scheduled_node_ids(node, true);
            exe::crt_fwrite(node, SCHEDULED_NODE_SIZE, 1, f);
            scheduled_node_ids(node, false);
        })
    {
        return;
    }
    if exe::crt_fwrite(a + friendly::INTL_LAST_DAY_DONE, 2, 1, f) != 1 {
        friendly_save_failed(f, 0x14d2);
        return;
    }
    for i in 0..read_i32(G_NATION_COUNT).max(0) as usize {
        let list = read_usize(this.nation_lists() + 4 * i);
        let mut count = read_u16(list + llist::COUNT);
        if exe::crt_fwrite(&mut count as *mut u16 as usize, 2, 1, f) != 1 {
            friendly_save_failed(f, 0x14de);
            return;
        }
        let mut failed = false;
        Llist(list).set_cursor(Llist(list).head());
        loop {
            let item = exe::llist_get_next(list);
            if item == 0 {
                break;
            }
            if exe::crt_fwrite(item, 4, 1, f) != 1 {
                failed = true;
                break;
            }
        }
        if failed {
            friendly_save_failed(f, 0x14ea);
            return;
        }
    }
    covered!("sbH_4 friendlies saved");
    exe::crt_fclose(f);
}

/// Comparer for `friendly_save_to_temp_file`: only the original (it writes CM3_TEMP\Friendly.tmp, which cannot be
/// written twice); the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_friendly_save_to_temp_file(this: usize, unused: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_FRIENDLY_SAVE_TO_TEMP_FILE)(this, unused)
}

/// The constructors that rebuild a friendly tournament's competition from its competition record on loading: a
/// MiniLeague (operator new 0xf6) and a MiniCup (0xbc), thiscall(record), ret 4 [inference: the load constructors, one
/// argument, next to the ones of Friendly::process_tournament_replies].
const FN_MINI_LEAGUE_FROM_RECORD: usize = 0x766800;
const FN_MINI_CUP_FROM_RECORD: usize = 0x765e30;

/// Reads `count` items of `size` bytes into `at` (`exe::crt_fread`, cdecl); true when all `count` came.
unsafe fn read_items(at: usize, size: u32, count: u32, f: usize) -> bool {
    exe::crt_fread(at, size, count, f) == count
}

/// Frees one of the friendlies' lists (LLIST::~LLIST `exe::drop_llist` and `exe::crt_operator_delete`) and clears its
/// place.
unsafe fn free_friendly_list(at: usize) {
    let list = read_usize(at);
    if list != 0 {
        exe::drop_llist(list);
        exe::crt_operator_delete(list);
        write_usize(at, 0);
    }
}

/// The tournament slots back from the file: each host and, for a slot in use, its four invited clubs from their ids;
/// a slot whose saved competition pointer is not null gets its competition rebuilt from the competition record of its
/// id ([`G_CLUB_COMP_TABLE`] + 0x6b × (`friendly::FIRST_TOURNAMENT_COMP_ID` + slot)): kind 2 a MiniLeague, kind 1 a
/// MiniCup (`exe::crt_operator_new`; none: 0); any other kind keeps the stale pointer (a defect of the original).
unsafe fn load_tournament_slots(this: Friendly) {
    for i in 0..0x7f {
        let slot = this.addr() + friendly::TOURNAMENT_SLOTS + i * 0x69;
        id_to_club(slot + tournament_slot::HOST);
        if read_usize(slot + tournament_slot::HOST) == 0 {
            continue;
        }
        for j in 0..4 {
            id_to_club(slot + tournament_slot::INVITED_CLUBS + 4 * j);
        }
        if read_usize(slot + tournament_slot::COMPETITION) == 0 {
            continue;
        }
        let (size, build) = match read_u8(slot + tournament_slot::KIND) {
            2 => (0xf6, FN_MINI_LEAGUE_FROM_RECORD),
            1 => (0xbc, FN_MINI_CUP_FROM_RECORD),
            _ => continue,
        };
        let id = (this.first_tournament_comp_id() as i32).wrapping_add(i as i32);
        let record = read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b));
        let p = exe::crt_operator_new(size);
        let comp = if p != 0 {
            let construct: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(build);
            construct(p, record)
        } else {
            0
        };
        write_usize(slot + tournament_slot::COMPETITION, comp);
    }
}

/// One of the friendlies' lists from the file: its count (4 bytes; short: the box of line `line` and false), the old
/// list freed (`free_friendly_list`) and, with a count, a new one (`alloc_list`) given `read_item` that many times.
unsafe fn load_counted_list(f: usize, at: usize, line: u32, mut read_item: impl FnMut(usize)) -> bool {
    let mut count = 0i32;
    if !read_items(&mut count as *mut i32 as usize, 4, 1, f) {
        show_error_at(FRIENDLY_SOURCE, line);
        return false;
    }
    free_friendly_list(at);
    if count != 0 {
        write_usize(at, alloc_list());
        for _ in 0..count.max(0) {
            read_item(read_usize(at));
        }
    }
    true
}

/// Rule: loading a saved game reads the friendlies back in the order they were saved, rebuilds each tournament's
/// competition and the lists, turning the ids back into clubs and nations.
///
/// `Friendly::load_from_temp_file(unused)` -> 1, or 0: CM3_TEMP\Friendly.tmp (`temp_file_open_for_read`; none: 0, no
/// box). With fread (`exe::crt_fread`, cdecl): `friendly::PRESEASON_BASE_DATE` (8), `FIRST_TOURNAMENT_COMP_ID` (2),
/// `PLANNED_NEXT_INDEX`, `PLANNED_COUNT`, `PLANNED_CAPACITY` (4 each, unchecked); with a capacity above 0, the plan
/// array (`exe::crt_malloc`(capacity × 0x14); none: the friendly.cpp box of line 0x121a and 0) and `PLANNED_COUNT`
/// entries of 0x14 bytes into it; the slots (0x7f of 0x69 bytes, `load_tournament_slots`); the lists by
/// `load_counted_list`: the friendlies (0x19 bytes each, the three clubs from their ids, LLIST::add_tail
/// `exe::llist_add_tail`; box 0x1257), the pending tournaments (a slot index byte: the slot if in use, else none, as a
/// 4-byte item; box 0x1287), the requests awaiting a reply (a date and a club id: the friendly match found by
/// Friendly::find_friendly_match `exe::friendly_find_friendly_match`(date, club), as a 4-byte item; box 0x12ad) and the
/// scheduled slots (`SCHEDULED_NODE_SIZE` bytes, `scheduled_node_ids` back; box 0x12db); `friendly::INTL_LAST_DAY_DONE`
/// (2; box 0x131b); for each of the `G_NATION_COUNT` nations a new list into `friendly::NATION_LISTS` (the old ones are
/// not freed), its count word (box 0x1329) and its 4-byte items (box 0x1334). The file closed (`exe::crt_fclose`) and 1.
/// Defects of the original: after the boxes of lines 0x121a, 0x1257, 0x1287, 0x12ad and 0x12db the file stays open (the
/// handle leaks; the last three boxes close it); the record reads inside the lists are not checked.
/// The original builds the 10 slots of its local scheduled node with a constructor (0x645800) and an empty destructor
/// (0x5a53c0); every byte of the node is read from the file before use, so the copy uses a plain buffer.
/// Original: `Friendly::load_from_temp_file` (0x5c8a00, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn friendly_load_from_temp_file(this: usize, _unused: u32) -> u32 {
    let this = Friendly(this);
    let a = this.addr();
    let f = temp_file_open_for_read(FRIENDLY_TEMP_FILE);
    if f == 0 {
        covered!("sbH_4 friendlies without the file");
        return 0;
    }
    read_items(a + friendly::PRESEASON_BASE_DATE, 8, 1, f);
    read_items(a + friendly::FIRST_TOURNAMENT_COMP_ID, 2, 1, f);
    for field in [friendly::PLANNED_NEXT_INDEX, friendly::PLANNED_COUNT, friendly::PLANNED_CAPACITY] {
        read_items(a + field, 4, 1, f);
    }
    let capacity = this.planned_capacity() as i32;
    if capacity > 0 {
        let plan = exe::crt_malloc((capacity as u32).wrapping_mul(0x14));
        this.set_planned_friendlies(plan);
        if plan == 0 {
            show_error_at(FRIENDLY_SOURCE, 0x121a);
            return 0;
        }
        read_items(plan, 0x14, this.planned_count() as u32, f);
    }
    read_items(a + friendly::TOURNAMENT_SLOTS, 0x69, 0x7f, f);
    load_tournament_slots(this);
    let mut m = [0u8; 0x19];
    let mut node = [0u8; SCHEDULED_NODE_SIZE as usize];
    let ok = load_counted_list(f, a + friendly::FRIENDLY_MATCH_LIST, 0x1257, |list| {
        read_items(m.as_mut_ptr() as usize, 0x19, 1, f);
        friendly_match_clubs(m.as_mut_ptr() as usize, id_to_club);
        exe::llist_add_tail(list, m.as_mut_ptr() as usize, 0x19);
    }) && load_counted_list(f, a + friendly::PENDING_TOURNAMENT_LIST, 0x1287, |list| {
        let mut index = 0i8;
        read_items(&mut index as *mut i8 as usize, 1, 1, f);
        let slot = a + friendly::TOURNAMENT_SLOTS + (index as isize as usize).wrapping_mul(0x69);
        let mut item = if read_usize(slot + tournament_slot::HOST) != 0 { slot } else { 0 };
        exe::llist_add_tail(list, &mut item as *mut usize as usize, 4);
    }) && load_counted_list(f, a + friendly::REQUEST_REPLY_LIST, 0x12ad, |list| {
        let (mut date, mut club) = ([0u8; 8], 0usize);
        read_items(date.as_mut_ptr() as usize, 8, 1, f);
        read_items(&mut club as *mut usize as usize, 4, 1, f);
        id_to_club(&mut club as *mut usize as usize);
        let mut item = exe::friendly_find_friendly_match(a, date.as_mut_ptr() as usize, club);
        exe::llist_add_tail(list, &mut item as *mut usize as usize, 4);
    }) && load_counted_list(f, a + friendly::SCHEDULED_SLOT_LIST, 0x12db, |list| {
        read_items(node.as_mut_ptr() as usize, SCHEDULED_NODE_SIZE, 1, f);
        scheduled_node_ids(node.as_mut_ptr() as usize, false);
        exe::llist_add_tail(list, node.as_mut_ptr() as usize, SCHEDULED_NODE_SIZE);
    });
    if !ok {
        return 0;
    }
    let failed = |line: u32| -> u32 {
        show_error_at(FRIENDLY_SOURCE, line);
        exe::crt_fclose(f);
        0
    };
    if !read_items(a + friendly::INTL_LAST_DAY_DONE, 2, 1, f) {
        return failed(0x131b);
    }
    for i in 0..read_i32(G_NATION_COUNT).max(0) as usize {
        write_usize(this.nation_lists() + 4 * i, alloc_list());
        let mut count = 0i16;
        if !read_items(&mut count as *mut i16 as usize, 2, 1, f) {
            return failed(0x1329);
        }
        for _ in 0..count.max(0) {
            let mut item = 0u32;
            if !read_items(&mut item as *mut u32 as usize, 4, 1, f) {
                return failed(0x1334);
            }
            exe::llist_add_tail(read_usize(this.nation_lists() + 4 * i), &mut item as *mut u32 as usize, 4);
        }
    }
    covered!("sbH_4 friendlies loaded");
    exe::crt_fclose(f);
    1
}

/// Comparer for `friendly_load_from_temp_file`: only the original (it frees and builds the lists and the tournaments'
/// competitions); the copy is proven by the load proof of the save.
pub(crate) unsafe extern "thiscall" fn compare_friendly_load_from_temp_file(this: usize, unused: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_FRIENDLY_LOAD_FROM_TEMP_FILE)(this, unused)
}

// ---------- rx08_3: the player statistics object destroyed and loaded from the saved game (player_stats.cpp) ----------

/// The player statistics' history temp file ("player stats history.tmp" in "CM3_TEMP"), the scratch file of the old
/// history conversion ("new_history.tmp", in the current folder) and the last data version with the old layout
/// (0x10-byte category records and 0x1b-byte history nodes).
pub(crate) mod player_stats_load_consts {
    pub(crate) const TEMP_FOLDER: usize = 0x987da0;
    pub(crate) const HISTORY_TMP: usize = 0xa78340;
    pub(crate) const NEW_HISTORY_TMP: usize = 0xa784d8;
    pub(crate) const NEW_LAYOUT_VERSION: i32 = 0x3e015;
    pub(crate) const OLD_CATEGORY_SIZE: u32 = 0x10;
    pub(crate) const OLD_NODE_SIZE: u32 = 0x1b;
    pub(crate) const NODE_SIZE: u32 = 0x2b;
}

/// Utils: copies a file (src, dst), cdecl.
const FN_UTILS_COPY_FILE: usize = 0x90cc50;

/// Destroys the player statistics object: the history file list, the category records, the per-player entries and the
/// language records.
///
/// `PlayerStats::~PlayerStats()`: the history list present is destroyed (FILE_LLIST::~FILE_LLIST, then `operator
/// delete`) and zeroed; the category records present freed with their pointer, capacity and count zeroed; the entries
/// present freed with their pointer and count zeroed; the languages present freed with their pointer and capacity
/// zeroed (their count `player_stats_fields::LANGUAGE_COUNT` is left as it was).
/// Original: `PlayerStats::~PlayerStats` (0x7c0d00, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn drop_player_stats(this: usize) {
    use player_stats_fields as f;
    let list = read_usize(this + f::HISTORY_FILE);
    if list != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(club_history_consts::FILE_LLIST_DESTRUCTOR);
        destroy(list);
        exe::crt_operator_delete(list);
        write_usize(this + f::HISTORY_FILE, 0);
    }
    let arrays: [(usize, &[usize]); 3] = [(f::CATEGORY_RECORDS, &[f::CATEGORY_CAPACITY, f::CATEGORY_COUNT]),
        (f::PLAYER_ENTRIES, &[player_stats_save_consts::ENTRY_COUNT]), (f::LANGUAGES, &[f::LANGUAGE_CAPACITY])];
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

/// Comparer for `drop_player_stats`: it frees, so it cannot run twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_player_stats(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_PLAYER_STATS)(this)
}

/// Whether the saved game predates the new player statistics layout: the absolute value of the data version
/// (`G_GAME_DATA_VERSION`, signed) below 0x3e015.
unsafe fn player_stats_old_layout() -> bool {
    read_i32(G_GAME_DATA_VERSION).wrapping_abs() < player_stats_load_consts::NEW_LAYOUT_VERSION
}

/// A new 0x2b-byte history node from an old 0x1b-byte one: the first 0x16 bytes as they are, 0x10 new bytes of zero,
/// then the old bytes 0x16..0x1b.
fn player_stats_convert_node(old: &[u8]) -> [u8; 0x2b] {
    let mut node = [0u8; 0x2b];
    node[..0x16].copy_from_slice(&old[..0x16]);
    node[0x26..0x2b].copy_from_slice(&old[0x16..0x1b]);
    node
}

/// A new FILE_LLIST of `record_size`-byte nodes on `path` (operator new(8), FILE_LLIST::FILE_LLIST), or 0 without
/// memory.
unsafe fn player_stats_new_file_list(path: usize, record_size: u32) -> usize {
    let p = exe::crt_operator_new(8);
    if p == 0 {
        return 0;
    }
    exe::new_file_llist(p, path, record_size)
}

/// Destroys a FILE_LLIST present (FILE_LLIST::~FILE_LLIST, then `operator delete`).
unsafe fn player_stats_drop_file_list(list: usize) {
    if list != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(club_history_consts::FILE_LLIST_DESTRUCTOR);
        destroy(list);
        exe::crt_operator_delete(list);
    }
}

/// Converts the career history of an old saved game: the history file of 0x1b-byte nodes is rewritten as one of
/// 0x2b-byte nodes, player by player.
///
/// The history list replaced by one over the same file ("CM3_TEMP\player stats history.tmp") with the old 0x1b-byte
/// nodes, and a scratch list on "new_history.tmp" with 0x2b-byte nodes. Each per-player entry (count +0x34): its nodes
/// (`exe::file_llist_get_nodes` from `player_stats_entry::HISTORY_START` to `HISTORY_LAST`); none: both offsets −1.
/// Otherwise each node, from the head, converted (`player_stats_convert_node`) and appended to a local list
/// (`exe::llist_add_tail`, 0x2b), both offsets −1, the local list written to the scratch file
/// (`exe::file_llist_add_node_list`, which sets the new offsets), the local list cleared and the node list destroyed.
/// Then both lists destroyed (the history pointer is not zeroed: it is replaced at the end), the history file removed,
/// the scratch file copied over it and removed, and the history list opened again with 0x2b-byte nodes (0 without
/// memory).
unsafe fn player_stats_convert_history(this: usize) {
    use player_stats_fields as f;
    use player_stats_load_consts as c;
    covered!("rx08_3 old player history converted");
    let mut local = [0u8; 0x10];
    let local = exe::new_llist(local.as_mut_ptr() as usize);
    player_stats_drop_file_list(read_usize(this + f::HISTORY_FILE));
    write_usize(this + f::HISTORY_FILE, player_stats_new_file_list(exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP), c::OLD_NODE_SIZE));
    let scratch = player_stats_new_file_list(c::NEW_HISTORY_TMP, c::NODE_SIZE);
    for k in 0..read_i32(this + player_stats_save_consts::ENTRY_COUNT).max(0) as usize {
        let e = read_usize(this + f::PLAYER_ENTRIES) + k * player_stats_save_consts::ENTRY_SIZE as usize;
        let (start, last) = (e + player_stats_entry::HISTORY_START, e + player_stats_entry::HISTORY_LAST);
        let nodes = exe::file_llist_get_nodes(read_usize(this + f::HISTORY_FILE), read_u32(start), read_u32(last));
        if nodes != 0 {
            write_u32(nodes + 0xa, read_u32(nodes + 2)); // the walk starts at the head
            loop {
                let old = exe::llist_get_next(nodes);
                if old == 0 {
                    break;
                }
                let node = player_stats_convert_node(core::slice::from_raw_parts(old as *const u8, c::OLD_NODE_SIZE as usize));
                exe::llist_add_tail(local, node.as_ptr() as usize, c::NODE_SIZE);
            }
        }
        write_u32(start, u32::MAX);
        write_u32(last, u32::MAX);
        if nodes != 0 {
            exe::file_llist_add_node_list(scratch, start, last, local);
            exe::llist_clear(local);
            exe::drop_llist(nodes);
            exe::crt_operator_delete(nodes);
        }
    }
    player_stats_drop_file_list(read_usize(this + f::HISTORY_FILE));
    player_stats_drop_file_list(scratch);
    exe::crt_remove(exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP) as *const u8);
    let copy: unsafe extern "C" fn(usize, usize) -> u32 = core::mem::transmute(FN_UTILS_COPY_FILE);
    copy(c::NEW_HISTORY_TMP, exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP));
    exe::crt_remove(c::NEW_HISTORY_TMP as *const u8);
    write_usize(this + f::HISTORY_FILE, player_stats_new_file_list(exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP), c::NODE_SIZE));
    exe::drop_llist(local);
}

/// Reads the player statistics from the saved game's "player stats.dat" item.
///
/// `PlayerStats::load_stats(save)`: no save: the player_stats.cpp 0xd1a box and 0; the item missing (`zopen` with 0,
/// 0x16, 4): the 0xd22 box and 0. Then, each short read or failed allocation stopping the game: the category capacity
/// and count (0xd29, 0xd31), the category records (`malloc` of capacity × 0x20, 0xd3a): in an old saved game
/// (`player_stats_old_layout`) one 0x10-byte record at a time with the new +0x10..+0x1f zeroed (0xd46), otherwise the
/// count's 0x20-byte records at once (0xd58); the entry count (0xd61), the entries (`malloc` of count × 0x27, 0xd6a;
/// read at once, 0xd72); the four rating doubles (0xd7a, 0xd82, 0xd8a, 0xd92) and the free category count (0xd9a).
/// The languages: the capacity and the count, where a short read only shows the box (0xda2, 0xda8), closes the item
/// and answers 0; the records (`malloc` of capacity × 6 into `LANGUAGES`, but the original tests the capacity, not the
/// block: a zero capacity stops the game, line 0xdaf, and a failed allocation goes on), as many 6-byte records as the
/// capacity (short: the 0xdb3 box, closed, 0). The item closed; an old saved game has its history converted
/// (`player_stats_convert_history`). Returns 1.
/// Original: `PlayerStats::load_stats` (0x7c48b0, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_stats_load(this: usize, save: usize) -> u32 {
    use player_stats_fields as f;
    use player_stats_load_consts as c;
    use player_stats_save_consts as s;
    if save == 0 {
        show_error_at(s::PLAYER_STATS_CPP, 0xd1a);
        return 0;
    }
    let mut z = exe::zopen(save, s::SAVE_ITEM, 0, 0x16, 4);
    if z == 0 {
        show_error_at(s::PLAYER_STATS_CPP, 0xd22);
        return 0;
    }
    covered!("rx08_3 load player stats");
    let read = |data: usize, size: u32, n: u32, row: u32| zread_or_stop(s::PLAYER_STATS_CPP, row, z, data, size, n);
    read(this + f::CATEGORY_CAPACITY, 4, 1, 0xd29);
    read(this + f::CATEGORY_COUNT, 4, 1, 0xd31);
    let records = exe::crt_malloc(read_u32(this + f::CATEGORY_CAPACITY) << 5);
    write_usize(this + f::CATEGORY_RECORDS, records);
    if records == 0 {
        fatal_error_at(s::PLAYER_STATS_CPP, 0xd3a);
    }
    if player_stats_old_layout() {
        for k in 0..read_i32(this + f::CATEGORY_COUNT).max(0) as usize {
            let r = read_usize(this + f::CATEGORY_RECORDS) + k * s::CATEGORY_SIZE as usize;
            read(r, c::OLD_CATEGORY_SIZE, 1, 0xd46);
            core::ptr::write_bytes((r + 0x10) as *mut u8, 0, 0x10); // the fields the old records lack
        }
    } else {
        read(records, s::CATEGORY_SIZE, read_u32(this + f::CATEGORY_COUNT), 0xd58);
    }
    read(this + s::ENTRY_COUNT, 4, 1, 0xd61);
    let entries = exe::crt_malloc(read_u32(this + s::ENTRY_COUNT).wrapping_mul(s::ENTRY_SIZE));
    write_usize(this + f::PLAYER_ENTRIES, entries);
    if entries == 0 {
        fatal_error_at(s::PLAYER_STATS_CPP, 0xd6a);
    }
    read(entries, s::ENTRY_SIZE, read_u32(this + s::ENTRY_COUNT), 0xd72);
    for (field, row) in [(f::RATING_SUM, 0xd7a), (f::RATED_COUNT, 0xd82), (f::FLAGGED_RATING_SUM, 0xd8a), (f::FLAGGED_RATED_COUNT, 0xd92)] {
        read(this + field, 8, 1, row);
    }
    read(this + f::FREE_CATEGORY_COUNT, 4, 1, 0xd9a);
    for (field, row) in [(f::LANGUAGE_CAPACITY, 0xda2), (f::LANGUAGE_COUNT, 0xda8)] {
        if exe::zread(this + field, 4, 1, z) != 1 {
            show_error_at(s::PLAYER_STATS_CPP, row);
            exe::zclose(&mut z);
            return 0;
        }
    }
    let capacity = read_u32(this + f::LANGUAGE_CAPACITY);
    write_usize(this + f::LANGUAGES, exe::crt_malloc(capacity.wrapping_mul(s::LANGUAGE_SIZE)));
    if capacity == 0 {
        fatal_error_at(s::PLAYER_STATS_CPP, 0xdaf);
    }
    if exe::zread(read_usize(this + f::LANGUAGES), s::LANGUAGE_SIZE, capacity, z) != capacity {
        show_error_at(s::PLAYER_STATS_CPP, 0xdb3);
        exe::zclose(&mut z);
        return 0;
    }
    exe::zclose(&mut z);
    if player_stats_old_layout() {
        player_stats_convert_history(this);
    }
    1 // rx08_3: the statistics loaded
}

/// Comparer for `player_stats_load`: it allocates and reads the save item (and may rewrite the history file), so it
/// cannot run twice; only the original runs. The copy is proven by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_player_stats_load(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_STATS_LOAD)(this, save)
}

// ---------- rx08_7: the European World Cup qualifying's own data in the saved game (wc_europe_league.cpp) ----------

/// The European qualifying's error box at `row` (wc_europe_league.cpp); 0 for the caller to return.
unsafe fn wc_europe_league_file_error(row: u32) -> u32 {
    show_error_at(wc_cup_turnover_consts::WC_EUROPE_LEAGUE_CPP, row);
    0
}

/// Rebuilds the pointers of a saved fixture record from its ids: the home and away clubs (`club_at`), the competition
/// record (`club_comp_record`) and the stadium (`G_STADIUM_TABLE` + `stadium::SIZE` × id, or null for −1). A home, away
/// or competition id of −1 gives the box row that rejects it (0x6c4, 0x6cb, 0x6d3).
unsafe fn wc_europe_league_rebuild_fixture(f: usize) -> Result<(), u32> {
    let home = read_i32(f + fixture::HOME_CLUB_ID);
    if home == -1 {
        return Err(0x6c4);
    }
    write_usize(f + fixture::HOME_CLUB, club_at(home as isize).addr());
    let away = read_i32(f + fixture::AWAY_CLUB_ID);
    if away == -1 {
        return Err(0x6cb);
    }
    write_usize(f + fixture::AWAY_CLUB, club_at(away as isize).addr());
    let comp = read_i32(f + fixture::COMP_ID);
    if comp == -1 {
        return Err(0x6d3);
    }
    write_usize(f + fixture::COMPETITION, club_comp_record(comp as usize));
    let stadium = read_i32(f + fixture::STADIUM_ID);
    write_usize(f + fixture::STADIUM, if stadium == -1 { 0 } else { read_usize(G_STADIUM_TABLE).wrapping_add((stadium as usize).wrapping_mul(stadium::SIZE)) });
    Ok(())
}

/// Reads the European qualifying's own data from the saved game (`exe::crt_fread`, cdecl).
///
/// The exempt count (`WC_EUROPE_EXEMPT`, a byte; short: the error box of line 0x693 and 0), which sets the format
/// bytes (`WC_EUROPE_LAST_GROUP` and the next two: 8, 9, 10 with none exempt; 7, 8, 9 with one or two; 6, 7, 8 with
/// more); the count of the stored group results (short: 0x6b4) and each result (a fixture record, `fixture::SIZE` bytes;
/// short: 0x6bc) with its pointers rebuilt (`wc_europe_league_rebuild_fixture`; a missing id: its box and 0) and added
/// to the results list (+0x10, `exe::llist_add_tail`); the done flag (+0xfb, 4 bytes; short: 0x6ed); the pool count
/// (+0xf2, 4 bytes; short: 0x6f5): zero ends here with 1; otherwise the pool (`exe::crt_malloc` of 4 × count into +0xee;
/// none: 0x700), its indices (short: 0x708) turned back into clubs (`club_indices_to_pointers`). Returns 1.
/// Original: `WcEuropeLeague::load_extra_data` (0x91a9f0, wc_europe_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_europe_league_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + WC_EUROPE_EXEMPT, 1, 1, file) != 1 {
        return wc_europe_league_file_error(0x693);
    }
    let format: [u8; 3] = match read_u8(this + WC_EUROPE_EXEMPT) {
        0 => [8, 9, 0xa],
        1 | 2 => [7, 8, 9],
        _ => [6, 7, 8],
    };
    for (k, v) in format.into_iter().enumerate() {
        write_u8(this + WC_EUROPE_LAST_GROUP + k, v);
    }
    let mut count = 0i32;
    if exe::crt_fread(&mut count as *mut i32 as usize, 4, 1, file) != 1 {
        return wc_europe_league_file_error(0x6b4);
    }
    let mut result = [0u8; fixture::SIZE];
    let f = result.as_mut_ptr() as usize;
    for _ in 0..count.max(0) {
        if exe::crt_fread(f, fixture::SIZE as u32, 1, file) != 1 {
            return wc_europe_league_file_error(0x6bc);
        }
        if let Err(row) = wc_europe_league_rebuild_fixture(f) {
            return wc_europe_league_file_error(row);
        }
        covered!("rx08_7 european result loaded");
        exe::llist_add_tail(read_usize(this + 0x10), f, fixture::SIZE as u32); // rx08_7: the stored group results
    }
    if exe::crt_fread(this + 0xfb, 4, 1, file) != 1 {
        return wc_europe_league_file_error(0x6ed);
    }
    if exe::crt_fread(this + 0xf2, 4, 1, file) != 1 {
        return wc_europe_league_file_error(0x6f5);
    }
    covered!("rx08_7 european data loaded");
    let n = read_u32(this + 0xf2);
    if n == 0 {
        return 1;
    }
    let pool = exe::crt_malloc(n.wrapping_mul(4));
    write_usize(this + 0xee, pool);
    if pool == 0 {
        return wc_europe_league_file_error(0x700);
    }
    if exe::crt_fread(pool, 4, n, file) != n {
        return wc_europe_league_file_error(0x708);
    }
    club_indices_to_pointers(pool, n as i32);
    1
}

/// Writes the European qualifying's own data to the saved game, in the order the load reads it: the exempt count
/// (unchecked), a count placeholder (0) whose position is kept (`FN_CRT_FGETPOS`), each stored group result (the results
/// list +0x10 from its head, `list_rewind` and `exe::llist_get_next`; `fixture::SIZE` bytes each, unchecked), then the
/// real count over the placeholder (`FN_CRT_FSETPOS` there and back), the done flag (+0xfb), the pool count (+0xf2,
/// unchecked) and the pool as club indices (`club_pointers_to_indices`, written unchecked, then back,
/// `club_indices_to_pointers`). A failed position or checked write shows the wc_europe_league.cpp box (lines 0x733,
/// 0x73d, 0x74c, 0x753, 0x758, 0x75f, 0x766) and returns 0 (the original leaves the box's eax). Returns the pool count.
/// Original: `WcEuropeLeague::save_extra_data` (0x91ae80, wc_europe_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn wc_europe_league_save_extra_data(this: usize, file: usize) -> u32 {
    let getpos: unsafe extern "C" fn(usize, *mut i64) -> i32 = core::mem::transmute(FN_CRT_FGETPOS);
    let setpos: unsafe extern "C" fn(usize, *const i64) -> i32 = core::mem::transmute(FN_CRT_FSETPOS);
    let mut count = 0i32;
    let (mut count_at, mut end) = (0i64, 0i64);
    exe::crt_fwrite(this + WC_EUROPE_EXEMPT, 1, 1, file);
    if getpos(file, &mut count_at) != 0 {
        return wc_europe_league_file_error(0x733);
    }
    if exe::crt_fwrite(&count as *const i32 as usize, 4, 1, file) != 1 {
        return wc_europe_league_file_error(0x73d);
    }
    let results = read_usize(this + 0x10);
    list_rewind(results);
    loop {
        let item = exe::llist_get_next(results);
        if item == 0 {
            break;
        }
        covered!("rx08_7 european result saved");
        exe::crt_fwrite(item, fixture::SIZE as u32, 1, file);
        count += 1; // rx08_7: one more stored result
    }
    if getpos(file, &mut end) != 0 {
        return wc_europe_league_file_error(0x74c);
    }
    if setpos(file, &count_at) != 0 {
        return wc_europe_league_file_error(0x753);
    }
    if exe::crt_fwrite(&count as *const i32 as usize, 4, 1, file) != 1 {
        return wc_europe_league_file_error(0x758);
    }
    if setpos(file, &end) != 0 {
        return wc_europe_league_file_error(0x75f);
    }
    if exe::crt_fwrite(this + 0xfb, 4, 1, file) != 1 {
        return wc_europe_league_file_error(0x766);
    }
    covered!("rx08_7 european data saved");
    exe::crt_fwrite(this + 0xf2, 4, 1, file);
    let (pool, n) = (read_usize(this + 0xee), read_u32(this + 0xf2));
    club_pointers_to_indices(pool, n as i32);
    exe::crt_fwrite(pool, 4, n, file);
    club_indices_to_pointers(pool, n as i32);
    n
}

/// Comparer for `wc_europe_league_load_extra_data`: the reading adds to the results list and allocates the pool (it
/// cannot run twice), so only the original runs; the plan: on success the stream moved by the exempt byte, the count,
/// the results, the flag, the pool count and the pool, the list grew by the count read and the format bytes follow the
/// exempt count.
pub(crate) unsafe extern "thiscall" fn compare_wc_europe_league_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_EUROPE_LEAGUE_LOAD_EXTRA_DATA);
    let results = read_usize(this + 0x10);
    let at = exe::crt_ftell(file);
    let before = if results != 0 { read_u16(results + llist::COUNT) } else { 0 };
    let r = o(this, file);
    if r != 1 || results == 0 {
        return r;
    }
    let end = exe::crt_ftell(file);
    let mut count = 0i32;
    exe::crt_fseek(file, at + 1, 0);
    exe::crt_fread(&mut count as *mut i32 as usize, 4, 1, file);
    exe::crt_fseek(file, end, 0);
    let added = read_u16(results + llist::COUNT).wrapping_sub(before) as i32;
    let moved = end.wrapping_sub(at);
    let expected = 1 + 4 + count * fixture::SIZE as i32 + 4 + 4 + read_i32(this + 0xf2) * 4;
    let format = match read_u8(this + WC_EUROPE_EXEMPT) { 0 => 8u8, 1 | 2 => 7, _ => 6 };
    let ok = added == count && moved == expected && read_u8(this + WC_EUROPE_LAST_GROUP) == format;
    SCOREBOARD.record(ok, || format!("wc_europe_league_load_extra_data({:#x}): {} results read, {} added, file moved {} (expected {})", this, count, added, moved, expected));
    r
}

/// Comparer for `wc_europe_league_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_wc_europe_league_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_WC_EUROPE_LEAGUE_SAVE_EXTRA_DATA)(this, file)
}

// ---------- rx09_21: the league stage made and read back from the saved game (league_stage.cpp) ----------

/// The source file of the league stages (league_stage.cpp), for the error boxes.
pub(crate) const LEAGUE_STAGE_SOURCE: usize = 0x9f1630;

/// The empty league stage the loader reads into (thiscall(club count, round count), ret 8): League::League
/// (`exe::new_league`), the vtable 0x96d0f0 and the table (`exe::crt_malloc` of 0x3b a club, the word argument; none:
/// the box at line 0xa6 and the end). With rounds, their dates (0x41 each; none: the box at line 0xaf); without, one
/// round dated today ([`G_CURRENT_DATE`] in the day word, [`G_CURRENT_DATE_YEAR`] − the year in the year offset word,
/// 0 in the time slice byte; none: the box at line 0xba). Returns this. (The original's SEH frame has no destructor on
/// the normal path.)
/// Original: `League_Stage::League_Stage` (0x68b4f0, league_stage.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_league_stage_for_load(this: usize, club_count: u32, round_count: u32) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this, 0x96d0f0);
    let t = exe::crt_malloc((club_count as i16 as i32 * league_table_row::SIZE as i32) as u32);
    l.set_table(t);
    if t == 0 {
        show_error_at(LEAGUE_STAGE_SOURCE, 0xa6);
        return this;
    }
    covered!("rx09_21 league stage for loading");
    let rounds = round_count as i16;
    if rounds > 0 {
        let d = exe::crt_malloc((rounds as i32 * 0x41) as u32);
        l.set_round_dates(d);
        if d == 0 {
            show_error_at(LEAGUE_STAGE_SOURCE, 0xaf);
        }
        return this;
    }
    let d = exe::crt_malloc(0x41);
    l.set_round_dates(d);
    if d == 0 {
        show_error_at(LEAGUE_STAGE_SOURCE, 0xba);
        return this;
    }
    write_u16(d, read_u16(G_CURRENT_DATE));
    write_u16(d + 2, read_u16(G_CURRENT_DATE_YEAR).wrapping_sub(l.year() as u16)); // rx09_21: today's round, as an offset from the year
    write_u8(d + 4, 0);
    this
}

/// Comparer for `construct_league_stage_for_load`: only the original runs (it allocates); the vtable, the table and the
/// round dates made, and for a stage without rounds today's date in its single round.
pub(crate) unsafe extern "thiscall" fn compare_construct_league_stage_for_load(this: usize, club_count: u32, round_count: u32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32) -> usize>(IDX_CONSTRUCT_LEAGUE_STAGE_FOR_LOAD)(this, club_count, round_count);
    let l = League(this);
    let d = l.round_dates();
    let today_ok = round_count as i16 > 0 || d == 0
        || (read_u16(d) == read_u16(G_CURRENT_DATE) && read_u16(d + 2) == read_u16(G_CURRENT_DATE_YEAR).wrapping_sub(l.year() as u16) && read_u8(d + 4) == 0);
    SCOREBOARD.record(r == this && read_usize(this) == 0x96d0f0 && l.table() != 0 && d != 0 && today_ok, || format!("construct_league_stage_for_load({:#x}, {}, {}): vtable {:#x} table {:#x} dates {:#x}",
        this, club_count as i16, round_count as i16, read_usize(this), l.table(), d));
    r
}

/// The fields of a league stage in the saved game, in the original's order up to the round draw rules: (offset, size,
/// line of the fatal box when short; 0 for the stage id, whose read is not checked). The competition (an id, −1 for
/// none) comes after the stage id and is read apart.
pub(crate) const LEAGUE_STAGE_SAVED_HEAD: [(usize, u32, u32); 13] = [
    (league::PRIZE_MODE, 1, 0xff), (league::PRIZE_FUND, 4, 0x105), (league::COMPLETE, 4, 0x10b), (league::GAMES_PER_CLUB, 2, 0x111),
    (league::IMPORTANCE, 1, 0x117), (league::SUBSTITUTES_NAMED, 1, 0x11d), (league::SUBSTITUTIONS_ALLOWED, 1, 0x123), (league::LEGS, 2, 0x129),
    (league::CLUB_COUNT, 2, 0x12f), (league::YEAR, 2, 0x135), (league::COMP_TYPE, 1, 0x13c), (league::CLUB_SIDES, 1, 0x143), (league::STAGE_ID, 2, 0),
];

/// The fields after the competition, in the original's order (offset, size, line of the fatal box).
pub(crate) const LEAGUE_STAGE_SAVED_RULES: [(usize, u32, u32); 12] = [
    (league::ROUND_COUNT, 2, 0x160), (league::WIN_POINTS, 1, 0x167), (league::DRAW_POINTS, 1, 0x16e), (league::MATCH_CATEGORY, 1, 0x175),
    (league::TIEBREAKS, 4, 0x17c), (league::PROMOTED_COUNT, 4, 0x183), (league::LEAGUE_FLAGS, 2, 0x18a), (league::ROUND_DRAW_RULES, 2, 0x191),
    (league::MATCH_RULES, 2, 0x198), (league::UPPER_DIVISION_ID, 4, 0x19f), (league::LOWER_DIVISION_ID, 4, 0x1a6), (league::STAGE_INDEX, 1, 0x1ad),
];

/// Reads a league stage from the open temporary file (thiscall(file), ret 4), field by field
/// (`LEAGUE_STAGE_SAVED_HEAD`, the competition id turned into its record in [`G_CLUB_COMP_TABLE`] (−1: none; short:
/// line 0x151), `LEAGUE_STAGE_SAVED_RULES`); a short read of a checked field shows its box and stops the game
/// (`fatal_error_at`). Then the round dates (0x41 bytes a round into the array the constructor made; short: line 0x1b4,
/// fatal); the 0x13-byte records at +0x18 with their count at +0x34 (both unchecked; when both are there, a new array
/// of the count's records, not checked, read unchecked). With no clubs, 1. Otherwise the table rows (short: line 0x1cc,
/// fatal), the head-to-head flag (short: 0x1d4, fatal): for each row, without it the row's
/// `league_table_row::H2H_ENTRIES` cleared, with it a new array of 0xe bytes per opponent (n − 1; none: the box at line
/// 0x1e2 and 0) read (short: the box at 0x1eb and 0). The position history flag (short: the box at 0x1f7 and 0); a
/// `league::GAMES_PER_CLUB` of −1 becomes (n − 1) × `league::LEGS` (16 bits); with the flag each row gets a new array of
/// that many bytes (none: 0x20c and 0) read as one block (short: 0x215 and 0), without it each row's
/// `league_table_row::POSITION_HISTORY` is cleared. Last, each row's club and (when the FIRST row has head-to-head
/// entries) its opponents' clubs are rebuilt from their ids (`league_load_club_from_id`). Returns 1.
/// Original: `League_Stage::load_from_file` (0x68b720, league_stage.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn league_stage_load_from_file(this: usize, file: usize) -> u32 {
    let l = League(this);
    let read = |p: usize, size: u32, n: u32| exe::crt_fread(p, size, n, file);
    let read_or_die = |p: usize, size: u32, line: u32| {
        if read(p, size, 1) != 1 && line != 0 {
            fatal_error_at(LEAGUE_STAGE_SOURCE, line);
        }
    };
    for &(o, size, line) in &LEAGUE_STAGE_SAVED_HEAD {
        read_or_die(this + o, size, line);
    }
    let mut comp_id = 0i32;
    read_or_die(&mut comp_id as *mut i32 as usize, 4, 0x151);
    write_usize(this + league::COMPETITION, if comp_id == -1 { 0 } else { read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp_id as usize).wrapping_mul(0x6b)) }); // rx09_21: the competition record
    for &(o, size, line) in &LEAGUE_STAGE_SAVED_RULES {
        read_or_die(this + o, size, line);
    }
    let rounds = l.round_count() as i32;
    if read(l.round_dates(), 0x41, rounds as u32) as i32 != rounds {
        fatal_error_at(LEAGUE_STAGE_SOURCE, 0x1b4);
    }
    read(this + 0x18, 4, 1); // +0x18: the 0x13-byte records of the competition base
    read(this + 0x34, 2, 1); // +0x34: their count (word)
    if read_usize(this + 0x18) != 0 && read_u16(this + 0x34) != 0 {
        let n = read_i16(this + 0x34) as i32;
        let p = exe::crt_malloc((n * 0x13) as u32);
        write_usize(this + 0x18, p);
        read(p, 0x13, n as u32);
    }
    if l.club_count() == 0 {
        return 1;
    }
    covered!("rx09_21 league stage rows loaded");
    let clubs = || l.club_count() as i32;
    let row = |k: i32| l.table() + league_table_row::SIZE * k as usize;
    if read(l.table(), league_table_row::SIZE as u32, clubs() as u32) as i32 != clubs() {
        fatal_error_at(LEAGUE_STAGE_SOURCE, 0x1cc);
    }
    let mut has_h2h = 0u32;
    read_or_die(&mut has_h2h as *mut u32 as usize, 4, 0x1d4);
    let mut k = 0;
    while k < clubs() {
        if has_h2h == 0 {
            write_usize(row(k) + league_table_row::H2H_ENTRIES, 0);
        } else {
            let a = exe::crt_malloc((clubs() * 0xe - 0xe) as u32);
            write_usize(row(k) + league_table_row::H2H_ENTRIES, a);
            if a == 0 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x1e2);
                return 0;
            }
            if read(a, 0xe, (clubs() - 1) as u32) as i32 != clubs() - 1 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x1eb);
                return 0;
            }
        }
        k += 1;
    }
    let mut has_history = 0u32;
    if read(&mut has_history as *mut u32 as usize, 4, 1) != 1 {
        show_error_at(LEAGUE_STAGE_SOURCE, 0x1f7);
        return 0;
    }
    if l.games_per_club() == -1 {
        l.set_games_per_club(l.club_count().wrapping_sub(1).wrapping_mul(l.legs())); // rx09_21: the games per club worked out
    }
    let mut k = 0;
    while k < clubs() {
        if has_history == 0 {
            write_usize(row(k) + league_table_row::POSITION_HISTORY, 0);
        } else {
            let a = exe::crt_malloc(l.games_per_club() as i32 as u32);
            write_usize(row(k) + league_table_row::POSITION_HISTORY, a);
            if a == 0 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x20c);
                return 0;
            }
            if read(a, l.games_per_club() as i32 as u32, 1) != 1 {
                show_error_at(LEAGUE_STAGE_SOURCE, 0x215);
                return 0;
            }
        }
        k += 1;
    }
    let mut k = 0;
    while k < clubs() {
        league_load_club_from_id(row(k) + league_table_row::CLUB);
        if read_usize(row(0) + league_table_row::H2H_ENTRIES) != 0 {
            let mut j = 0;
            while j < clubs() - 1 {
                league_load_club_from_id(read_usize(row(k) + league_table_row::H2H_ENTRIES) + 0xe * j as usize);
                j += 1;
            }
        }
        k += 1;
    }
    1
}

/// Comparer for `league_stage_load_from_file`: it reads the file and allocates, so only the original runs (the copy is
/// proven by the save proof, loading with and without it); the result must be 1 and the competition one of the
/// database's (or none).
pub(crate) unsafe extern "thiscall" fn compare_league_stage_load_from_file(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_LEAGUE_STAGE_LOAD_FROM_FILE)(this, file);
    let comp = read_usize(this + league::COMPETITION);
    let base = read_usize(G_CLUB_COMP_TABLE);
    let comp_ok = comp == 0 || (comp >= base && (comp - base) % 0x6b == 0);
    SCOREBOARD.record(r == 1 && comp_ok, || format!("league_stage_load_from_file({:#x}) returned {} competition {:#x}", this, r, comp));
    r
}

// ---------- rx09_22: the league stage written to the saved game (league_stage.cpp) ----------

/// Writes a league stage to the open temporary file (thiscall(file), ret 4; every write unchecked). Without round dates
/// or a table: the box at line 0x259 and nothing written. Otherwise the fields in the loader's order
/// (`LEAGUE_STAGE_SAVED_HEAD`), the competition's id (the first dword of its record; none: the box at line 0x276 and −1),
/// `LEAGUE_STAGE_SAVED_RULES`, the round dates (0x41 bytes a round), the dword at +0x18 and the word at +0x34, and the
/// 0x13-byte records at +0x18 (their count, when there are records). With clubs: each row's club pointer becomes the
/// club's id (−1 for none) and, when the FIRST row has head-to-head entries, each row's opponents too; the rows; the
/// head-to-head flag (1 when the first row has entries) and each row's n − 1 entries of 0xe bytes; the position history
/// flag (1 when the first row has a history: a `league::GAMES_PER_CLUB` of −1 becomes (n − 1) × `league::LEGS` first)
/// with each row's history of that many bytes; then the ids back to club pointers (`league_load_club_from_id`) for the
/// rows and (with the first row's entries) the opponents.
/// Original: `League_Stage::save_to_file` (0x68ca40, league_stage.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn league_stage_save_to_file(this: usize, file: usize) {
    let l = League(this);
    if l.round_dates() == 0 || l.table() == 0 {
        return show_error_at(LEAGUE_STAGE_SOURCE, 0x259);
    }
    covered!("rx09_22 league stage saved");
    let write = |p: usize, size: u32, n: u32| {
        exe::crt_fwrite(p, size, n, file);
    };
    for &(o, size, _) in &LEAGUE_STAGE_SAVED_HEAD {
        write(this + o, size, 1);
    }
    let comp = read_usize(this + league::COMPETITION);
    if comp != 0 {
        write(comp, 4, 1);
    } else {
        show_error_at(LEAGUE_STAGE_SOURCE, 0x276);
        let none = -1i32;
        write(&none as *const i32 as usize, 4, 1);
    }
    for &(o, size, _) in &LEAGUE_STAGE_SAVED_RULES {
        write(this + o, size, 1);
    }
    write(l.round_dates(), 0x41, l.round_count() as i32 as u32); // rx09_22: every round's date
    write(this + 0x18, 4, 1); // +0x18: the 0x13-byte records of the competition base
    write(this + 0x34, 2, 1); // +0x34: their count (word)
    let records = read_usize(this + 0x18);
    if records != 0 {
        write(records, 0x13, read_i16(this + 0x34) as i32 as u32);
    }
    let clubs = || l.club_count() as i32;
    if clubs() <= 0 {
        return;
    }
    let row = |k: i32| l.table() + league_table_row::SIZE * k as usize;
    let to_id = |p: usize| {
        let club = read_usize(p);
        write_i32(p, if club != 0 { read_i32(club) } else { -1 });
    };
    let mut has_h2h = 0u32;
    let mut k = 0;
    while k < clubs() {
        to_id(row(k) + league_table_row::CLUB);
        if read_usize(row(0) + league_table_row::H2H_ENTRIES) != 0 {
            has_h2h = 1;
            let mut j = 0;
            while j < clubs() - 1 {
                to_id(read_usize(row(k) + league_table_row::H2H_ENTRIES) + 0xe * j as usize);
                j += 1;
            }
        }
        k += 1;
    }
    write(l.table(), league_table_row::SIZE as u32, clubs() as u32);
    write(&has_h2h as *const u32 as usize, 4, 1);
    if has_h2h != 0 {
        let mut k = 0;
        while k < clubs() {
            write(read_usize(row(k) + league_table_row::H2H_ENTRIES), 0xe, (clubs() - 1) as u32);
            k += 1;
        }
    }
    let mut has_history = 0u32;
    if read_usize(row(0) + league_table_row::POSITION_HISTORY) != 0 {
        if l.games_per_club() == -1 {
            l.set_games_per_club(l.club_count().wrapping_sub(1).wrapping_mul(l.legs()));
        }
        has_history = 1;
        write(&has_history as *const u32 as usize, 4, 1);
        let mut k = 0;
        while k < clubs() {
            write(read_usize(row(k) + league_table_row::POSITION_HISTORY), l.games_per_club() as i32 as u32, 1);
            k += 1;
        }
    } else {
        write(&has_history as *const u32 as usize, 4, 1);
    }
    let mut k = 0;
    while k < clubs() {
        league_load_club_from_id(row(k) + league_table_row::CLUB);
        if read_usize(row(0) + league_table_row::H2H_ENTRIES) != 0 {
            let mut j = 0;
            while j < clubs() - 1 {
                league_load_club_from_id(read_usize(row(k) + league_table_row::H2H_ENTRIES) + 0xe * j as usize);
                j += 1;
            }
        }
        k += 1;
    }
}

/// Comparer for `league_stage_save_to_file`: it writes the saved game (it cannot run twice), so only the original runs;
/// the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_league_stage_save_to_file(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_LEAGUE_STAGE_SAVE_TO_FILE)(this, file)
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\transfer_manager.cpp" (the error boxes).
pub(crate) const TRANSFER_MANAGER_CPP: usize = 0xa8d514;

/// "transfer.dat", the transfer manager's file in the saved game.
pub(crate) const TRANSFER_DAT: usize = 0xa8e0d4;

/// `TRANSFER_OFFER::save_to_disk` (0x8e5b30, thiscall(offer, file) ret 4).
pub(crate) const FN_TRANSFER_OFFER_SAVE_TO_DISK: usize = 0x8e5b30;

/// `SHORTLIST_MANAGER::save_to_disk` (0x83b370, thiscall(manager, file) ret 4).
pub(crate) const FN_SHORTLIST_MANAGER_SAVE_TO_DISK: usize = 0x83b370;

/// `SHORTLIST_MANAGER::~SHORTLIST_MANAGER` (0x839d90, thiscall(manager)).
pub(crate) const FN_SHORTLIST_MANAGER_DESTRUCTOR: usize = 0x839d90;

/// `TRANSFER_RULE::~TRANSFER_RULE` (0x8e8540, thiscall(rule)), the 28 per-nation rule objects.
pub(crate) const FN_TRANSFER_RULE_DESTRUCTOR: usize = 0x8e8540;

/// The day schedule of the transfer manager: 150 inline lists of 14 bytes from +0x18 (50 days × 3 slices) of 4-byte
/// offer slots.
pub(crate) const SCHEDULE_BUCKETS: usize = 0x18;

/// The "Save Game Error" box of transfer_manager.cpp: the line and its text (title 0x9af90c, body 0x9af828).
pub(crate) unsafe fn transfer_save_error_box(line: u32, text: usize) {
    award_load_error_box(TRANSFER_MANAGER_CPP, line, text, (0x9af90c, 0x9af828));
}

/// Writes `n` records of `size` bytes from `data` to the open file `z`; true when all went.
pub(crate) unsafe fn transfer_write(data: usize, size: u32, n: u32, z: usize) -> bool {
    exe::zwrite(data, size, n, z) == n
}

/// Writes the count of an inline list (its word, in 2 bytes) and then each of its nodes' data (`size` bytes, walked from
/// the head); unchecked node writes when `node_error` is `None`.
unsafe fn transfer_write_list(list: usize, size: u32, z: usize, count_error: (u32, usize), node_error: Option<(u32, usize)>) -> Option<(u32, usize)> {
    let count = read_u16(list + llist::COUNT) as u32; // the original's dword holds the word with garbage above; 2 bytes go
    if !transfer_write(&count as *const u32 as usize, 2, 1, z) {
        return Some(count_error);
    }
    write_usize(list + llist::CURSOR, read_usize(list + llist::HEAD));
    let mut e = exe::llist_get_next(list);
    while e != 0 {
        let ok = transfer_write(e, size, 1, z);
        if let (false, Some(error)) = (ok, node_error) {
            return Some(error);
        }
        e = exe::llist_get_next(list);
    }
    None
}

/// Trims an array's capacity to its last used place + 1 (the field `capacity` of the manager; unchanged when no place
/// is used) and returns it.
unsafe fn transfer_trim_capacity(this: usize, array: usize, capacity: usize) -> i32 {
    let places = read_usize(this + array);
    let mut k = read_i32(this + capacity) - 1;
    while k >= 0 {
        if read_usize(places + k as usize * 4) != 0 {
            write_i32(this + capacity, k + 1);
            break;
        }
        k -= 1;
    }
    read_i32(this + capacity)
}

/// The contents of transfer.dat in the order `TRANSFER_MANAGER::load_from_disk` reads them; the first failed write gives
/// its line and text.
pub(crate) unsafe fn transfer_write_file(this: usize, z: usize) -> Option<(u32, usize)> {
    use transfer_manager_fields as f;
    let save_offer: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_TRANSFER_OFFER_SAVE_TO_DISK);
    covered!("rxs1_11 transfer manager saved");
    let n = transfer_trim_capacity(this, 0, f::OFFER_CAPACITY);
    if !transfer_write(this + f::OFFER_CAPACITY, 4, 1, z) {
        return Some((0x35a, 0xa8e8c0)); // "cannot write transfer_offers_sz"
    }
    let offers = read_usize(this);
    let live = (0..n.max(0) as usize).filter(|&k| read_usize(offers + k * 4) != 0).count();
    write_u32(this + f::OFFER_COUNT, live as u32);
    if !transfer_write(this + f::OFFER_COUNT, 4, 1, z) {
        return Some((0x36a, 0xa8e878)); // "cannot write number_transfer_offers"
    }
    for k in 0..read_i32(this + f::OFFER_CAPACITY).max(0) as usize {
        let o = read_usize(read_usize(this) + k * 4);
        if o != 0 {
            save_offer(o, z);
        }
    }
    transfer_trim_capacity(this, f::NEGOTIATIONS, f::NEGOTIATION_CAPACITY);
    if !transfer_write(this + f::NEGOTIATION_CAPACITY, 4, 1, z) {
        return Some((0x38a, 0xa8e82c)); // "cannot write transfer_negotiations_sz"
    }
    if !transfer_write(this + f::NEGOTIATION_COUNT, 4, 1, z) {
        return Some((0x392, 0xa8e7dc)); // "cannot write number_transfer_negotiations"
    }
    for k in 0..read_i32(this + f::NEGOTIATION_CAPACITY).max(0) as usize {
        let o = read_usize(read_usize(this + f::NEGOTIATIONS) + k * 4);
        if o != 0 {
            save_offer(o, z);
        }
    }
    for bucket in 0..0x96 {
        if let Some(error) = transfer_write_list(this + SCHEDULE_BUCKETS + bucket * 0xe, 4, z, (0x3b3, 0xa8e750), None) {
            return Some(error); // "unable to save list count"
        }
    }
    if !transfer_write(this + f::DAY_CURSOR, 1, 1, z) {
        return Some((0x3c4, 0xa8e790)); // "unable to save current decision index"
    }
    if !transfer_write(this + f::CURRENT_DATE, 8, 1, z) {
        return Some((0x3cc, 0xa8e710)); // "unable to save current day"
    }
    if !transfer_write(this + f::CURRENT_SLICE, 1, 1, z) {
        return Some((0x3d4, 0xa8e6d0)); // "unable to save current tod"
    }
    let save_shortlists: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_SHORTLIST_MANAGER_SAVE_TO_DISK);
    save_shortlists(read_usize(this + f::SHORTLIST_MANAGER), z);
    if !transfer_write(this + f::NEXT_SERIAL, 4, 1, z) {
        return Some((0x3df, 0xa8e688)); // "unable to save current transfer id"
    }
    // the counted arrays: (count, array, record size, count error, array error)
    let arrays: [(usize, usize, u32, (u32, usize), (u32, usize)); 2] = [
        (f::PAST_TRANSFER_COUNT, f::PAST_TRANSFERS, 0x25, (0x3e7, 0xa8e63c), (0x3f0, 0xa8e5f8)), // rxs1_11: past transfers
        (f::FUTURE_TRANSFER_COUNT, f::FUTURE_TRANSFERS, 0xc, (0x3f8, 0xa8e5a8), (0x401, 0xa8e564)),
    ];
    for (count, array, size, count_error, array_error) in arrays {
        if !transfer_write(this + count, 4, 1, z) {
            return Some(count_error);
        }
        if !transfer_write(read_usize(this + array), size, read_u32(this + count), z) {
            return Some(array_error);
        }
    }
    if !transfer_write(read_usize(this + f::PERSON_FLAGS), 8, read_u32(G_STAFF_COUNT), z) {
        return Some((0x409, 0xa8e524)); // "unable to save staff info"
    }
    if let Some(error) = transfer_write_list(this + f::INSTALMENTS, 0xd, z, (0x412, 0xa8e4d0), Some((0x41f, 0xa8e434))) {
        return Some(error); // the monthly instalments
    }
    let money: [(usize, usize, (u32, usize), (u32, usize)); 3] = [
        (f::NEXT_SALE_PERCENTAGE_COUNT, f::NEXT_SALE_PERCENTAGES, (0x428, 0xa8e47c), (0x431, 0xa8e3ec)),
        (f::APPEARANCE_MONEY_COUNT, f::APPEARANCE_MONEY, (0x439, 0xa8e3a0), (0x442, 0xa8e35c)),
        (f::INTERNATIONAL_APPEARANCE_MONEY_COUNT, f::INTERNATIONAL_APPEARANCE_MONEY, (0x44a, 0xa8e308), (0x453, 0xa8e2bc)),
    ];
    for (count, array, count_error, array_error) in money {
        if !transfer_write(this + count, 4, 1, z) {
            return Some(count_error);
        }
        if !transfer_write(read_usize(this + array), 0xd, read_u32(this + count), z) {
            return Some(array_error);
        }
    }
    if !transfer_write(read_usize(this + f::SEASON_LOAN_COUNTS), 0x10, read_u32(G_CLUB_COUNT), z) {
        return Some((0x45b, 0xa8e278)); // "unable to write club info list"
    }
    if let Some(error) = transfer_write_list(this + f::FREE_TRANSFER_QUEUE, 9, z, (0x464, 0xa8e230), Some((0x470, 0xa8e198))) {
        return Some(error); // the free transfers
    }
    if !transfer_write(this + f::WORK_PERMIT_COUNT, 4, 1, z) {
        return Some((0x479, 0xa8e1e4)); // "unable to save number of work permits"
    }
    if !transfer_write(read_usize(this + f::WORK_PERMITS), 0xe, read_u32(this + f::WORK_PERMIT_COUNT), z) {
        return Some((0x482, 0xa8e158)); // "unable to save work permits"
    }
    let loans = read_usize(this + f::LOAN_NEGOTIATIONS);
    if loans == 0 {
        let none = 0u32;
        if !transfer_write(&none as *const u32 as usize, 2, 1, z) {
            return Some((0x48b, 0xa8e120)); // "unable to save count"
        }
        return None;
    }
    covered!("rxs1_11 loan negotiations saved");
    transfer_write_list(loans, 0x50, z, (0x48b, 0xa8e120), Some((0x49a, 0xa8e0e4))) // rxs1_11: the loan negotiations
}

/// Writes the transfer manager to transfer.dat in the saved game.
///
/// `TRANSFER_MANAGER::save_to_disk(save)`: opens transfer.dat (`exe::zopen` with 1, 0x16, 4; failing, the "Save Game
/// Error" box of line 0x346 and nothing else) and writes `transfer_write_file`: the offer array's capacity (first
/// trimmed to the last used place + 1), the count of live offers (recounted and stored), each offer
/// (`TRANSFER_OFFER::save_to_disk`), the same for the negotiations (the capacity trimmed, the count as kept), the 150
/// day schedule lists (count in 2 bytes and the 4-byte slots, unchecked), the day cursor, the current date and slice,
/// the shortlists (`SHORTLIST_MANAGER::save_to_disk`), the next serial, the past transfers (0x25 bytes each), the
/// future transfers (12), the per-person records (8 × the staff count), the monthly instalments (a list of 13-byte
/// records), the sell-on percentages, the first team and the international appearance money (13 each), the clubs'
/// season loans (16 × the club count), the free transfer queue (a list of 9-byte records), the work permits (14) and
/// the loan negotiations (a list of 0x50-byte records; count 0 without the list). The first failed write shows the box
/// with its line and closes the file (`exe::zclose`); otherwise the file is closed at the end.
/// Original: `TRANSFER_MANAGER::save_to_disk` (0x8bd4b0, transfer_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn transfer_manager_save_to_disk(this: usize, save: usize) {
    let mut z = exe::zopen(save, TRANSFER_DAT, 1, 0x16, 4);
    if z == 0 {
        transfer_save_error_box(0x346, 0xa8e904); // "unable to open save game"
        return;
    }
    if let Some((line, text)) = transfer_write_file(this, z) {
        transfer_save_error_box(line, text);
    }
    exe::zclose(&mut z);
}

/// Comparer for `transfer_manager_save_to_disk`: the original only (it writes the item to the saved game). The proof
/// is the saved game written with and without the routine.
pub(crate) unsafe extern "thiscall" fn compare_transfer_manager_save_to_disk(this: usize, save: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_TRANSFER_MANAGER_SAVE_TO_DISK)(this, save) // simplification: original only
}

/// Destroys the transfer manager with the game.
///
/// `TRANSFER_MANAGER::~TRANSFER_MANAGER()`: the offers and the negotiations (each `exe::drop_transfer_offer` and
/// `exe::crt_operator_delete`) and their arrays (`exe::crt_free`); the past transfers; the shortlist manager
/// (`SHORTLIST_MANAGER::~SHORTLIST_MANAGER` and delete); the per-person records, the clubs' season loans, the three
/// money arrays and the future transfers; the 28 transfer rules (`TRANSFER_RULE::~TRANSFER_RULE` and delete); the
/// transfer windows and the work permits; the loan negotiations list (`exe::drop_llist` and delete); then the free
/// transfer queue and the instalments lists and the 150 schedule lists (`exe::crt_vector_destructor_iterator` with
/// `LLIST::~LLIST`).
/// Original: `TRANSFER_MANAGER::~TRANSFER_MANAGER` (0x8bbe20, transfer_manager.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn transfer_manager_destructor(this: usize) {
    use transfer_manager_fields as f;
    let drop_object = |p: usize, destructor: usize| {
        if p != 0 {
            let d: unsafe extern "thiscall" fn(usize) = core::mem::transmute(destructor);
            d(p);
            exe::crt_operator_delete(p);
        }
    };
    let free = |field: usize| {
        let p = read_usize(this + field);
        if p != 0 {
            exe::crt_free(p);
        }
    };
    for (array, capacity) in [(0, f::OFFER_CAPACITY), (f::NEGOTIATIONS, f::NEGOTIATION_CAPACITY)] {
        if read_usize(this + array) == 0 {
            continue;
        }
        for k in 0..read_i32(this + capacity).max(0) as usize {
            drop_object(read_usize(read_usize(this + array) + k * 4), FN_TRANSFER_OFFER_DESTRUCTOR_TRANSFER_OFFER);
        }
        exe::crt_free(read_usize(this + array));
    }
    free(f::PAST_TRANSFERS);
    drop_object(read_usize(this + f::SHORTLIST_MANAGER), FN_SHORTLIST_MANAGER_DESTRUCTOR);
    for field in [f::PERSON_FLAGS, f::SEASON_LOAN_COUNTS, f::NEXT_SALE_PERCENTAGES, f::APPEARANCE_MONEY, f::INTERNATIONAL_APPEARANCE_MONEY, f::FUTURE_TRANSFERS] {
        free(field);
    }
    for k in 0..0x1c {
        drop_object(read_usize(this + f::TRANSFER_RULES + k * 4), FN_TRANSFER_RULE_DESTRUCTOR); // rxs1_11: the 28 rules
    }
    free(f::TRANSFER_WINDOWS);
    free(f::WORK_PERMITS);
    drop_object(read_usize(this + f::LOAN_NEGOTIATIONS), FN_LLIST_DESTRUCTOR_LLIST);
    exe::drop_llist(this + f::FREE_TRANSFER_QUEUE);
    exe::drop_llist(this + f::INSTALMENTS);
    covered!("rxs1_11 transfer manager destroyed");
    exe::crt_vector_destructor_iterator(this + SCHEDULE_BUCKETS, 0xe, 0x96, FN_LLIST_DESTRUCTOR_LLIST);
}

/// Comparer for `transfer_manager_destructor`: the original only (it frees).
pub(crate) unsafe extern "thiscall" fn compare_transfer_manager_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_TRANSFER_MANAGER_DESTRUCTOR)(this) // simplification: original only
}

// ---------- batch 366: the award manager: building it, destroying it and loading it (award_manager.cpp) ----------

/// Strings and addresses of the award manager's constructor and load.
pub(crate) mod award_manager_build {
    /// "past_year_awards.tmp" and "past_team_awards.tmp" (in "CM3_TEMP"), the history files of the year awards and of
    /// the team awards, and their record sizes.
    pub(crate) const YEAR_AWARD_TMP: usize = 0x987dac;
    pub(crate) const TEAM_AWARD_TMP: usize = 0x987d88;
    pub(crate) const TEMP_FOLDER: usize = 0x987da0;
    pub(crate) const YEAR_AWARD_RECORD_SIZE: u32 = 0x4a;
    pub(crate) const TEAM_AWARD_RECORD_SIZE: u32 = 0x205;
    /// The save item "awards.dat".
    pub(crate) const AWARDS_DAT: usize = 0x987e18;
    /// The 16 dwords cleared from +0x1c and the dword at +0xdc (not read by the ported code; [inference] per-award
    /// state of the vote).
    pub(crate) const CLEARED: usize = 0x1c;
    pub(crate) const CLEARED_DWORDS: usize = 0x10;
    pub(crate) const LAST_DWORD: usize = 0xdc;
    /// The two bytes a no-CD exe patches in this routine's CD search (as `cm0102-1080`): the drive type's `jne` and the
    /// found test.
    pub(crate) const CD_DRIVE_TYPE_JUMP: usize = 0x4131db;
    pub(crate) const CD_FOUND_TEST: usize = 0x41321d;
    /// The day word of the selected nations' year ratings (+0xc): day 364, the last of the year.
    pub(crate) const SELECTED_RATINGS_DAY: u32 = 0x16c;
}

/// `AWARD_MANAGER::create_nation_awards(file)` (0x4135b0, thiscall, ret 4).
pub(crate) const FN_AWARD_MANAGER_CREATE_NATION_AWARDS: usize = 0x4135b0;

/// `YEAR_RATINGS::YEAR_RATINGS(day, file)` (0x931360, thiscall, ret 8).
pub(crate) const FN_YEAR_RATINGS_CONSTRUCT: usize = 0x931360;

/// `database_free_staff_comp_history_table()` (0x527f20, cdecl).
pub(crate) const FN_DATABASE_FREE_STAFF_COMP_HISTORY_TABLE: usize = 0x527f20;

/// `NationAwards::~NationAwards()` (0x7682b0, thiscall): the base destructor, called directly (not the virtual one).
pub(crate) const FN_NATION_AWARDS_DESTRUCT: usize = 0x7682b0;

/// A year ratings table on the heap: `operator new(0xe)` and `YEAR_RATINGS::YEAR_RATINGS(day, file)` (loaded from the
/// open save item when there is one); a failed allocation gives 0.
pub(crate) unsafe fn award_manager_new_year_ratings(day: u32, file: usize) -> usize {
    let construct: unsafe extern "thiscall" fn(usize, u32, usize) -> usize = core::mem::transmute(FN_YEAR_RATINGS_CONSTRUCT);
    let p = exe::crt_operator_new(0xe);
    if p == 0 {
        return 0;
    }
    construct(p, day, file)
}

/// The day word of the world year ratings (+0x10): the first word of the date 20 May 2001 (`Date::Date(20, 5, 2001,
/// -1)`), the day the world ratings turn over.
pub(crate) unsafe fn award_manager_world_ratings_day() -> u32 {
    let mut date = [0u16; 4];
    read_u16(exe::date_date_549f70(&mut date, 0x14, 5, 0x7d1, u32::MAX)) as u32
}

/// A history file list in the temporary folder: `operator new(8)` and `FILE_LLIST::FILE_LLIST("CM3_TEMP\<name>",
/// record size)`; a failed allocation gives 0.
unsafe fn award_manager_new_file_list(name: usize, record_size: u32) -> usize {
    let list = exe::crt_operator_new(8);
    if list == 0 {
        return 0;
    }
    exe::new_file_llist(list, exe::utils_build_file_path(award_manager_build::TEMP_FOLDER, name), record_size)
}

/// Builds the award manager: the CD check, the history file lists of the past year awards and team awards, then the
/// award objects and the two year ratings tables, from the saved game or new.
///
/// `AWARD_MANAGER::AWARD_MANAGER(save)`: the CD search (`find_game_cd`, honouring a no-CD exe's patch at 0x4131db and
/// 0x41321d). The 16 dwords from +0x1c and the dword at +0xdc cleared. The year award history (`YEAR_AWARD_FILE`,
/// "CM3_TEMP\past_year_awards.tmp", records of 0x4a bytes) and the team award history (`TEAM_AWARD_FILE`,
/// "past_team_awards.tmp", 0x205 bytes); a failed allocation leaves 0, unchecked. The shortlists (`SHORTLISTS`) 0 and
/// their count and capacity 0. With a save, `award_manager_load` and, when it answers, that is all. Otherwise the award
/// objects (`AWARD_MANAGER::create_nation_awards(0)`), the staff competition history table freed
/// (`database_free_staff_comp_history_table`, the new game starts without it), the world year ratings
/// (`AWARD_MANAGER_WORLD_YEAR_RATINGS`, turning over on 20 May) and the selected nations' ones
/// (`AWARD_MANAGER_SELECTED_YEAR_RATINGS`, on day 364), each 0 when its allocation fails. Returns the object.
/// Original: `AWARD_MANAGER::AWARD_MANAGER` (0x413180, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_construct(this: usize, save: usize) -> usize {
    use award_manager_build as b;
    use award_manager_consts as am;
    find_game_cd(b::CD_DRIVE_TYPE_JUMP, b::CD_FOUND_TEST);
    for k in 0..b::CLEARED_DWORDS {
        write_u32(this + b::CLEARED + 4 * k, 0);
    }
    write_u32(this + b::LAST_DWORD, 0);
    write_usize(this + am::YEAR_AWARD_FILE, award_manager_new_file_list(b::YEAR_AWARD_TMP, b::YEAR_AWARD_RECORD_SIZE));
    write_usize(this + am::TEAM_AWARD_FILE, award_manager_new_file_list(b::TEAM_AWARD_TMP, b::TEAM_AWARD_RECORD_SIZE));
    write_usize(this + award_manager_fields::SHORTLISTS, 0);
    write_u16(this + award_manager_fields::SHORTLIST_COUNT, 0);
    write_u16(this + award_manager_fields::SHORTLIST_CAPACITY, 0);
    if save != 0 && award_manager_load(this, save) != 0 {
        covered!("rxf_1 award manager from the save");
        return this;
    }
    covered!("rxf_1 new award manager");
    let create: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_AWARD_MANAGER_CREATE_NATION_AWARDS);
    create(this, 0); // rxf_1: the new game's award objects
    let free_history: unsafe extern "C" fn() = core::mem::transmute(FN_DATABASE_FREE_STAFF_COMP_HISTORY_TABLE);
    free_history();
    write_usize(this + AWARD_MANAGER_WORLD_YEAR_RATINGS, award_manager_new_year_ratings(award_manager_world_ratings_day(), 0));
    write_usize(this + AWARD_MANAGER_SELECTED_YEAR_RATINGS, award_manager_new_year_ratings(b::SELECTED_RATINGS_DAY, 0));
    this
}

/// Comparer for `award_manager_construct`.
///
/// It searches the CD, builds the file lists and allocates (or loads) the awards: it cannot run twice. Only the
/// original runs; the copy is proven by the new career's .qst and by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_construct(this: usize, save: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_AWARD_MANAGER_CONSTRUCT)(this, save)
}

/// Destroys the award manager: the 30 award objects, the two history file lists, the two year ratings tables and the
/// shortlists.
///
/// `AWARD_MANAGER::~AWARD_MANAGER()`: with a table (`NATION_AWARDS`), each of its 30 objects present goes through the
/// base destructor `NationAwards::~NationAwards` (called directly, not the virtual one) and `operator delete`; the table
/// is freed (`free`). Then each present of the year award history, the team award history, the world year ratings and
/// the selected nations' ratings goes through 0x58e330 (`FILE_LLIST::~FILE_LLIST`, the same code serves YEAR_RATINGS:
/// it frees the pointer at +0) and `operator delete`; the shortlists (`SHORTLISTS`) present are freed. No pointer is
/// zeroed.
/// Original: `AWARD_MANAGER::~AWARD_MANAGER` (0x413410, award_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn award_manager_destruct(this: usize) {
    use award_manager_consts as am;
    let table = read_usize(this + am::NATION_AWARDS);
    if table != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_NATION_AWARDS_DESTRUCT);
        for k in 0..am::NATION_AWARD_SLOTS {
            let awards = read_usize(read_usize(this + am::NATION_AWARDS) + 4 * k);
            if awards != 0 {
                destroy(awards);
                exe::crt_operator_delete(awards);
            }
        }
        exe::crt_free(read_usize(this + am::NATION_AWARDS));
    }
    let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FILE_LLIST_DESTRUCT);
    for field in [am::YEAR_AWARD_FILE, am::TEAM_AWARD_FILE, AWARD_MANAGER_WORLD_YEAR_RATINGS, AWARD_MANAGER_SELECTED_YEAR_RATINGS] {
        let p = read_usize(this + field);
        if p != 0 {
            destroy(p);
            exe::crt_operator_delete(p);
        }
    }
    let shortlists = read_usize(this + award_manager_fields::SHORTLISTS);
    if shortlists != 0 {
        exe::crt_free(shortlists);
    }
}

/// Comparer for `award_manager_destruct`.
///
/// It frees the awards and the lists: it cannot run twice. Only the original runs; the copy is proven by loading the
/// holiday save (free_game_data destroys the manager first) and by the careers (the game creation frees it).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_destruct(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_AWARD_MANAGER_DESTRUCT)(this)
}

/// Reads the award manager from the saved game: the award objects, then the world and the selected nations' year
/// ratings.
///
/// `AWARD_MANAGER::load(save)`: no save: the award_manager.cpp "Error" box (line 0x21d) and 0. The "awards.dat" item of
/// the save (`zopen` with 0, 0x16, 4; missing: the box, line 0x225, and 0). The award objects built from the item
/// (`AWARD_MANAGER::create_nation_awards(item)`), the world year ratings (`AWARD_MANAGER_WORLD_YEAR_RATINGS`, turning
/// over on 20 May) and the selected nations' ones (`AWARD_MANAGER_SELECTED_YEAR_RATINGS`, day 364) read from it (0
/// when an allocation fails); the item closed and 1.
/// Original: `AWARD_MANAGER::load` (0x413fe0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_load(this: usize, save: usize) -> u32 {
    use award_manager_build as b;
    if save == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x21d);
        return 0;
    }
    let mut z = exe::zopen(save, b::AWARDS_DAT, 0, 0x16, 4);
    if z == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x225);
        return 0;
    }
    covered!("rxf_1 load awards.dat");
    let create: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_AWARD_MANAGER_CREATE_NATION_AWARDS);
    create(this, z);
    write_usize(this + AWARD_MANAGER_WORLD_YEAR_RATINGS, award_manager_new_year_ratings(award_manager_world_ratings_day(), z));
    write_usize(this + AWARD_MANAGER_SELECTED_YEAR_RATINGS, award_manager_new_year_ratings(b::SELECTED_RATINGS_DAY, z));
    exe::zclose(&mut z);
    1 // rxf_1: the awards came from the save
}

/// Comparer for `award_manager_load`.
///
/// It builds the awards from the save item: it cannot run twice. Only the original runs; the copy is proven by loading
/// the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_load(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_AWARD_MANAGER_LOAD)(this, save)
}

// ---------- batch 366: the award manager: the award objects of each nation and the save (award_manager.cpp) ----------

/// When a slot of the award manager's table gets its award object: always, when a European nation is chosen to be
/// played, or when the nation of a key is.
#[derive(Clone, Copy)]
pub(crate) enum AwardSlotGate {
    Always,
    Europe,
    Nation(usize),
}

/// The 30 slots of the award manager's table, in order: the gate, the class's constructor (`Class::Class(file)` on
/// 0x17 bytes, thiscall, ret 4) and, for the classes with an old variant, the staff competition key that picks the new
/// one (key at -1: the old constructor).
pub(crate) const AWARD_SLOTS: [(AwardSlotGate, usize, Option<(usize, usize)>); 30] = [
    (AwardSlotGate::Always, 0x92fc10, None), // WorldCupAwards
    (AwardSlotGate::Always, 0x632ac0, Some((KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_MONTH, 0x79e580))), // InternationalAwards / OldInternationalAwards
    (AwardSlotGate::Europe, 0x583400, None), // EuropeanAwards
    (AwardSlotGate::Nation(KEY_NATION_ARGENTINA), 0x40a350, None), // ArgentinaAwards
    (AwardSlotGate::Nation(KEY_NATION_BELGIUM), 0x424480, None), // BelgiumAwards
    (AwardSlotGate::Nation(KEY_NATION_BRAZIL), 0x43d2b0, None), // BrazilAwards
    (AwardSlotGate::Nation(KEY_NATION_DENMARK), 0x554dc0, None), // DenmarkAwards
    (AwardSlotGate::Nation(KEY_NATION_ENGLAND), 0x578780, None), // EnglandAwards
    (AwardSlotGate::Nation(KEY_NATION_FINLAND), 0x5a8f70, Some((KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_PLAYER_OF_THE_MON, 0x79d540))), // FinlandAwards / OldFinlandAwards
    (AwardSlotGate::Nation(KEY_NATION_FRANCE), 0x5c0980, Some((KEY_STAFF_COMP_FRENCH_FIRST_DIVISION_TEAM_OF_THE_YEAR, 0x79dcf0))), // FranceAwards / OldFranceAwards
    (AwardSlotGate::Nation(KEY_NATION_GERMANY), 0x5df650, None), // GermanyAwards
    (AwardSlotGate::Nation(KEY_NATION_HOLLAND), 0x5f8fe0, None), // HollandAwards
    (AwardSlotGate::Nation(KEY_NATION_REPUBLIC_OF_IRELAND), 0x63b640, Some((KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_MONTH, 0x79ea00))), // IrelandAwards / OldIrelandAwards
    (AwardSlotGate::Nation(KEY_NATION_ITALY), 0x65fe30, None), // ItalyAwards
    (AwardSlotGate::Nation(KEY_NATION_JAPAN), 0x666690, None), // JapanAwards
    (AwardSlotGate::Nation(KEY_NATION_NORWAY), 0x793940, None), // NorwayAwards
    (AwardSlotGate::Nation(KEY_NATION_PORTUGAL), 0x7d3630, None), // PortugalAwards
    (AwardSlotGate::Nation(KEY_NATION_SCOTLAND), 0x7f5170, None), // ScotlandAwards
    (AwardSlotGate::Nation(KEY_NATION_SPAIN), 0x858ea0, None), // SpainAwards
    (AwardSlotGate::Nation(KEY_NATION_SWEDEN), 0x893720, None), // SwedenAwards
    (AwardSlotGate::Nation(KEY_NATION_UNITED_STATES), 0x906980, None), // UsaAwards
    (AwardSlotGate::Nation(KEY_NATION_POLAND), 0x7cd130, None), // PolandAwards
    (AwardSlotGate::Nation(KEY_NATION_GREECE), 0x5ec850, None), // GreeceAwards
    (AwardSlotGate::Nation(KEY_NATION_CROATIA), 0x517f10, None), // CroatiaAwards
    (AwardSlotGate::Nation(KEY_NATION_AUSTRALIA), 0x412540, None), // AustraliaAwards
    (AwardSlotGate::Nation(KEY_NATION_NORTHERN_IRELAND), 0x792d80, None), // NorthernIrelandAwards
    (AwardSlotGate::Nation(KEY_NATION_TURKEY), 0x901c70, None), // TurkeyAwards
    (AwardSlotGate::Nation(KEY_NATION_RUSSIA), 0x7ec210, None), // RussiaAwards
    (AwardSlotGate::Nation(KEY_NATION_WALES), 0x90ead0, None), // WalesAwards
    (AwardSlotGate::Nation(KEY_NATION_SOUTH_KOREA), 0x66e030, None), // KoreaAwards
];

/// Whether a slot of the award manager's table gets its object: always; Europe when the continent of
/// `KEY_CONTINENT_EUROPE` has a nation chosen to be played (`exe::key_nation_continent_has_selected_nation`); a nation
/// when its record (`G_NATION_TABLE` at the key's index, not checked) is chosen to be played (`.league_selected()`).
pub(crate) unsafe fn award_slot_open(gate: AwardSlotGate) -> bool {
    match gate {
        AwardSlotGate::Always => true,
        AwardSlotGate::Europe => {
            let europe = read_usize(G_CONTINENT_TABLE) + read_u32(KEY_CONTINENT_EUROPE) as usize * CONTINENT_SIZE;
            exe::key_nation_continent_has_selected_nation(europe) != 0
        }
        AwardSlotGate::Nation(key) => Nation(read_usize(G_NATION_TABLE) + read_u32(key) as usize * nation::SIZE).league_selected() != 0,
    }
}

/// Builds the award manager's table of award objects: the World Cup's and the international ones always, the
/// European ones with a European nation chosen, and those of each chosen nation, each built new or from the save.
///
/// `AWARD_MANAGER::create_nation_awards(file)`: the table (`NATION_AWARDS`) is a new zeroed block of 30 pointers
/// (`calloc`, not checked). Each slot of `AWARD_SLOTS` in order whose gate opens (`award_slot_open`) gets its object:
/// `operator new(0x17)` and the class's constructor with `file` (0 on a new game, the open "awards.dat" item on a load;
/// a failed allocation leaves 0). The international, Finnish, French and Irish awards use their old class when the
/// staff competition key of the new one is -1 (a database without those awards). A slot whose gate stays shut keeps
/// 0. Nothing is returned.
/// Original: `AWARD_MANAGER::create_nation_awards` (0x4135b0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_create_nation_awards(this: usize, file: usize) {
    write_usize(this + award_manager_consts::NATION_AWARDS, exe::crt_calloc(award_manager_consts::NATION_AWARD_SLOTS as u32, 4));
    covered!("rxf_2 create the award objects");
    for (k, &(gate, ctor, old)) in AWARD_SLOTS.iter().enumerate() {
        if !award_slot_open(gate) {
            continue;
        }
        let ctor = match old {
            Some((key, old_ctor)) if read_i32(key) == -1 => old_ctor,
            _ => ctor,
        };
        let construct: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(ctor);
        let p = exe::crt_operator_new(0x17);
        let awards = if p != 0 { construct(p, file) } else { 0 };
        write_usize(read_usize(this + award_manager_consts::NATION_AWARDS) + 4 * k, awards);
    }
}

/// Comparer for `award_manager_create_nation_awards`: it allocates the table and every award object (and reads the
/// save item on a load), so it cannot run twice. Only the original runs; the copy is proven by the new career's .qst
/// ("awards.dat") and by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_create_nation_awards(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AWARD_MANAGER_CREATE_NATION_AWARDS)(this, file)
}

/// `NationAwards::save(file)` (0x76a380, thiscall, ret 4) and `YEAR_RATINGS::save_to_disk(file)` (0x9314e0, thiscall,
/// ret 4).
pub(crate) const FN_NATION_AWARDS_SAVE: usize = 0x76a380;
pub(crate) const FN_YEAR_RATINGS_SAVE_TO_DISK: usize = 0x9314e0;

/// Writes the award manager to the save's "awards.dat": each award object, then the world and the selected nations'
/// year ratings.
///
/// `AWARD_MANAGER::save(save)`: no save: the award_manager.cpp "Error" box (line 0x246). The "awards.dat" item (`zopen`
/// with 1, 0x16, 4; missing: the box, line 0x24e). Each of the 30 award objects present (`NATION_AWARDS`) writes itself
/// (`NationAwards::save`), then the world year ratings (`AWARD_MANAGER_WORLD_YEAR_RATINGS`) and the selected nations'
/// ones (`AWARD_MANAGER_SELECTED_YEAR_RATINGS`) when present (`YEAR_RATINGS::save_to_disk`); their answers are not read.
/// The item closed. The original returns no value (eax is what the last call left); the caller (the save, 0x82ee6e)
/// does not read it.
/// Original: `AWARD_MANAGER::save` (0x4141a0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_save(this: usize, save: usize) {
    if save == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x246);
        return;
    }
    let mut z = exe::zopen(save, 0x987e18usize, 1, 0x16, 4); // "awards.dat"
    if z == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x24e);
        return;
    }
    covered!("rxf_2 save awards.dat");
    let save_awards: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_NATION_AWARDS_SAVE);
    for k in 0..award_manager_consts::NATION_AWARD_SLOTS {
        let awards = read_usize(read_usize(this + award_manager_consts::NATION_AWARDS) + 4 * k);
        if awards != 0 {
            save_awards(awards, z);
        }
    }
    let save_ratings: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_YEAR_RATINGS_SAVE_TO_DISK);
    for field in [AWARD_MANAGER_WORLD_YEAR_RATINGS, AWARD_MANAGER_SELECTED_YEAR_RATINGS] {
        let ratings = read_usize(this + field);
        if ratings != 0 {
            save_ratings(ratings, z); // rxf_2: the year ratings
        }
    }
    exe::zclose(&mut z);
}

/// Comparer for `award_manager_save`: it writes into the save container, so it cannot run twice; only the original
/// runs. The copy is proven by the save proof (the .qst written with and without the batch, item by item).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_save(this: usize, save: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AWARD_MANAGER_SAVE)(this, save)
}

// ---------- batch 366: the shortlist manager loaded from the saved game (shortlist_manager.cpp) ----------

/// The save data versions that changed the shortlist manager's block (`G_GAME_DATA_VERSION`, by its absolute value):
/// below `SHORTLIST_OLD_RECORDS_GONE` the save still carries a block of old 21-byte records; up to it the last position
/// list does not exist and the clubs' slots are the old 36-byte ones; below `SHORTLIST_LAST_LIST_SAVED` the last
/// position list of each group is not saved and the position lists are rebuilt after the load.
pub(crate) const SHORTLIST_OLD_RECORDS_GONE: u32 = 0x3e016;
pub(crate) const SHORTLIST_LAST_LIST_SAVED: u32 = 0x3e017;

/// The old shortlist slot (saves up to `SHORTLIST_OLD_RECORDS_GONE`): 25 of them per club, 0x24 bytes each.
pub(crate) const SHORTLIST_OLD_SLOT_SIZE: usize = 0x24;
pub(crate) const SHORTLIST_OLD_SLOTS: usize = 25;

/// The person-keyed pair qsort comparer (cdecl), as used on `shortlist_manager_fields::PAIRS_BY_CLUB`.
pub(crate) const SHORTLIST_PAIR_COMPARE: usize = 0x844740;

/// Reads the shortlist manager from the saved game: the shortlist pairs, the 32 position lists and every club's 40
/// shortlist slots, converting the blocks of older saves.
///
/// `Shortlist_Manager::load(file)`, from the constructor with the open save stream (the TRANSFER_MANAGER's); the
/// version is |`G_GAME_DATA_VERSION`|:
/// - the pair count into both capacities and both counts (+8, `PAIRS_BY_CLUB_CAPACITY`, `PAIRS_BY_PERSON_COUNT`,
///   `PAIRS_BY_CLUB_COUNT`); both arrays (+0 and `PAIRS_BY_CLUB`, 8 bytes a pair, `malloc`); the pairs read into the
///   first, copied into the second and that one sorted by club (`qsort` with 0x844740);
/// - below `SHORTLIST_OLD_RECORDS_GONE`: a count and that many 21-byte old records read and thrown away;
/// - the 16 position list counts (`POSITION_LIST_COUNTS`; up to `SHORTLIST_OLD_RECORDS_GONE` the 16th is 0, not
///   read) and the list capacity (`POSITION_LIST_CAPACITY`);
/// - the two groups of 16 position lists (`POSITION_LISTS_BY_PERSON`, `POSITION_LISTS_BY_KEY`), each a `malloc` of
///   capacity × 12 bytes (none: the box, line 0x337, and the game stops) with its count of 12-byte entries read;
///   below `SHORTLIST_LAST_LIST_SAVED` the 16th list of each group is not read and the first dword of the person
///   group's 16th list becomes -1 (both times: see the defect);
/// - the club entries (`CLUB_SHORTLISTS`, 9 bytes each, `G_CLUB_COUNT` of them); each one whose slot pointer was
///   saved non-null gets its reputation copy raised to the club's reputation (`.reputation()`), a new block of 40
///   slots (`malloc(0x5c8)`) and the slots: read as they are above `SHORTLIST_OLD_RECORDS_GONE`, otherwise the 25 old
///   slots converted (`shortlist_convert_old_slots`) and the other 15 emptied;
/// - below `SHORTLIST_LAST_LIST_SAVED` the position lists are rebuilt (`Shortlist_Manager::build_position_lists(0)`).
/// A short read or a missing block: the shortlist_manager.cpp "Error" box (lines 0x2d3, 0x2e3, 0x2ea, 0x2fc, 0x305,
/// 0x30d, 0x31c, 0x329, 0x345, 0x34f, 0x362, 0x36c, 0x378) and the load stops there (the game goes on).
/// Defects of the original: below `SHORTLIST_LAST_LIST_SAVED` the -1 goes twice into the person group's 16th list and
/// the key group's 16th list keeps what `malloc` left; the old block's buffer is not freed when its read is short; the
/// slots' flag bits 6-7 keep what `malloc` left (as in the constructor).
/// Original: `Shortlist_Manager::load` (0x83a9d0, shortlist_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn shortlist_manager_load(this: usize, file: usize) {
    if let Err(row) = shortlist_manager_read(this, file) {
        show_error_box(SHORTLIST_MANAGER_SOURCE, row);
    }
}

/// The body of `shortlist_manager_load`: the line of the error box when a read is short or a block is missing.
pub(crate) unsafe fn shortlist_manager_read(this: usize, z: usize) -> Result<(), u32> {
    use shortlist_manager_fields as f;
    let version = read_i32(G_GAME_DATA_VERSION).unsigned_abs();
    shortlist_read_pairs(this, z)?;
    if version < SHORTLIST_OLD_RECORDS_GONE {
        covered!("rxf_5 shortlist old records");
        let mut old = 0u32;
        if exe::zread(&mut old as *mut u32 as usize, 4, 1, z) != 1 {
            return Err(0x2fc);
        }
        let buffer = exe::crt_malloc(old.wrapping_mul(21));
        if buffer == 0 && old != 0 {
            return Err(0x305);
        }
        if exe::zread(buffer, 0x15, old, z) != old {
            return Err(0x30d);
        }
        exe::crt_free(buffer);
    }
    for k in 0..16 {
        let count = this + f::POSITION_LIST_COUNTS + 4 * k;
        if version <= SHORTLIST_OLD_RECORDS_GONE && k >= 15 {
            write_u32(count, 0);
        } else if exe::zread(count, 4, 1, z) != 1 {
            return Err(0x31c);
        }
    }
    if exe::zread(this + f::POSITION_LIST_CAPACITY, 4, 1, z) != 1 {
        return Err(0x329);
    }
    for group in [f::POSITION_LISTS_BY_PERSON, f::POSITION_LISTS_BY_KEY] {
        for k in 0..16 {
            let list = exe::crt_malloc(read_u32(this + f::POSITION_LIST_CAPACITY).wrapping_mul(12));
            write_usize(this + group + 4 * k, list);
            if list == 0 {
                fatal_error_at(SHORTLIST_MANAGER_SOURCE, 0x337);
            }
            if version < SHORTLIST_LAST_LIST_SAVED && k == 15 {
                // defect of the original: always the person group's 16th list
                write_u32(read_usize(this + f::POSITION_LISTS_BY_PERSON + 4 * 15), u32::MAX);
                continue;
            }
            let count = read_u32(this + f::POSITION_LIST_COUNTS + 4 * k);
            if exe::zread(list, 0xc, count, z) != count {
                return Err(0x345);
            }
        }
    }
    shortlist_read_clubs(this, z, version)?;
    if version < SHORTLIST_LAST_LIST_SAVED {
        covered!("rxf_5 shortlist position lists rebuilt");
        let build: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(SHORTLIST_BUILD_POSITION_LISTS);
        build(this, 0);
    }
    Ok(())
}

/// The shortlist pairs of the save: the count into +8 (the person array's capacity), `PAIRS_BY_CLUB_CAPACITY` and both
/// counts; the person array (+0) and the club array (`PAIRS_BY_CLUB`) allocated (8 bytes a pair; either missing with a
/// non-zero count: line 0x2e3); the pairs read into the person array (short: 0x2ea), copied into the club array and
/// that one sorted (`qsort`, 0x844740).
pub(crate) unsafe fn shortlist_read_pairs(this: usize, z: usize) -> Result<(), u32> {
    use shortlist_manager_fields as f;
    if exe::zread(this + f::PAIRS_BY_PERSON_CAPACITY, 4, 1, z) != 1 {
        return Err(0x2d3);
    }
    let n = read_u32(this + f::PAIRS_BY_PERSON_CAPACITY);
    write_u32(this + f::PAIRS_BY_PERSON_COUNT, n);
    write_u32(this + f::PAIRS_BY_CLUB_COUNT, n);
    write_u32(this + f::PAIRS_BY_CLUB_CAPACITY, n);
    write_usize(this, exe::crt_malloc(n.wrapping_mul(8))); // +0: the person-keyed pair array
    write_usize(this + f::PAIRS_BY_CLUB, exe::crt_malloc(read_u32(this + f::PAIRS_BY_CLUB_CAPACITY).wrapping_mul(8)));
    if (read_usize(this) == 0 || read_usize(this + f::PAIRS_BY_CLUB) == 0) && read_u32(this + f::PAIRS_BY_PERSON_CAPACITY) != 0 {
        return Err(0x2e3);
    }
    let n = read_u32(this + f::PAIRS_BY_PERSON_COUNT);
    if exe::zread(read_usize(this), 8, n, z) != n {
        return Err(0x2ea);
    }
    covered!("rxf_5 shortlist pairs");
    core::ptr::copy_nonoverlapping(read_usize(this) as *const u8, read_usize(this + f::PAIRS_BY_CLUB) as *mut u8, n as usize * 8);
    exe::crt_qsort(read_usize(this + f::PAIRS_BY_CLUB), read_u32(this + f::PAIRS_BY_CLUB_COUNT), 8, SHORTLIST_PAIR_COMPARE); // rxf_5: the club-keyed pairs
    Ok(())
}

/// The club entries of the save (`CLUB_SHORTLISTS`, 9 bytes each, `G_CLUB_COUNT`; short: line 0x34f) and, for each
/// entry whose saved slot pointer is not null, its reputation copy (+5) raised to the club's `.reputation()`, a new
/// block of 40 slots (none: line 0x362) and the slots: 40 slots of 0x25 bytes read as they are above
/// `SHORTLIST_OLD_RECORDS_GONE` (short: 0x36c), otherwise the old slots converted (short: 0x378).
pub(crate) unsafe fn shortlist_read_clubs(this: usize, z: usize, version: u32) -> Result<(), u32> {
    use shortlist_manager_fields as f;
    let clubs = read_u32(G_CLUB_COUNT);
    if exe::zread(read_usize(this + f::CLUB_SHORTLISTS), SHORTLIST_CLUB_ENTRY_SIZE as u32, clubs, z) != read_u32(G_CLUB_COUNT) {
        return Err(0x34f);
    }
    let mut c = 0i32;
    while c < read_i32(G_CLUB_COUNT) {
        let entry = read_usize(this + f::CLUB_SHORTLISTS) + SHORTLIST_CLUB_ENTRY_SIZE * c as usize;
        if read_u32(entry) != 0 {
            let reputation = club_at(c as isize).reputation();
            if read_i16(entry + 5) < reputation { // +5: the club reputation copy
                write_i16(entry + 5, reputation);
            }
            write_usize(entry, exe::crt_malloc((SHORTLIST_SLOTS * SHORTLIST_SLOT_SIZE) as u32));
            if read_usize(entry) == 0 {
                return Err(0x362);
            }
            if version > SHORTLIST_OLD_RECORDS_GONE {
                if exe::zread(read_usize(entry), SHORTLIST_SLOT_SIZE as u32, SHORTLIST_SLOTS as u32, z) != SHORTLIST_SLOTS as u32 {
                    return Err(0x36c);
                }
            } else if !shortlist_convert_old_slots(read_usize(entry), z) {
                return Err(0x378);
            }
        }
        c += 1;
    }
    Ok(())
}

/// Reads a club's 25 old 36-byte slots (false when short) and fills its 40 new slots: each gets +0 = 0xb; the first 25
/// take the old one's position (+0), valuation (+2), price ceiling (+6), price (+0xa), target (+0xe), replacement
/// (+0x12), offer (+0x16), date (+0x1a, `Date::operator=`), index (byte +0x22) and flag bits 0-5 (byte +0x23); the
/// other 15 are emptied (`shortlist_slot_reset`).
pub(crate) unsafe fn shortlist_convert_old_slots(slots: usize, z: usize) -> bool {
    // ponytail: the original builds the 25 local records (Date::Date() at +0x1a) and destroys them with an empty
    // routine; the read fills them whole, and nothing is read from them when it is short
    let mut old = [0u8; SHORTLIST_OLD_SLOT_SIZE * SHORTLIST_OLD_SLOTS];
    if exe::zread(old.as_mut_ptr() as usize, SHORTLIST_OLD_SLOT_SIZE as u32, SHORTLIST_OLD_SLOTS as u32, z) != SHORTLIST_OLD_SLOTS as u32 {
        return false;
    }
    covered!("rxf_5 shortlist old slots converted");
    for j in 0..SHORTLIST_SLOTS {
        let slot = ShortlistSlot(slots + j * SHORTLIST_SLOT_SIZE);
        write_u8(slot.addr(), 0xb); // the slot's +0 byte
        if j >= SHORTLIST_OLD_SLOTS {
            shortlist_slot_reset(slot);
            continue;
        }
        let o = old.as_ptr() as usize + j * SHORTLIST_OLD_SLOT_SIZE;
        let old_flags = read_u8(o + 0x23);
        slot.set_position(read_i16(o));
        slot.set_valuation(read_i32(o + 2));
        slot.set_max_price(read_i32(o + 6));
        slot.set_price(read_i32(o + 0xa));
        slot.set_target_staff_id(read_usize(o + 0xe));
        slot.set_replacement_staff_id(read_u32(o + 0x12));
        slot.set_flags(slot.flags() & !0x1e | old_flags & 0x1e);
        slot.set_offer_ref(read_i32(o + 0x16));
        slot.set_flags(slot.flags() & !1 | old_flags & 1);
        slot.set_index(read_i8(o + 0x22));
        slot.set_flags(slot.flags() & !0x20 | old_flags & 0x20);
        let mut scratch = [0u8; 8];
        exe::date_operator_3d(slot.date_addr(), scratch.as_mut_ptr() as usize, o + 0x1a);
    }
    true
}

/// Comparer for `shortlist_manager_load`: it allocates and reads the save item, so it cannot run twice. Only the
/// original runs; the copy is proven by loading the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_shortlist_manager_load(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SHORTLIST_MANAGER_LOAD)(this, file)
}

// ---------- rxg_1: the transfer manager loaded from the saved game (transfer_manager.cpp) ----------

/// `TRANSFER_OFFER::load` (0x8e5790, thiscall(offer, stream, offers) ret 8; sx21b_5).
const FN_TRANSFER_OFFER_LOAD: usize = 0x8e5790;

/// How a failed step of `transfer_read_file` ends: the box it shows and the value the load returns.
enum TransferLoadFailure {
    /// "Load Game Error" with "The save game is corrupted...": the load returns 0.
    Corrupted(u32, usize),
    /// "Memory Allocation Error": the load returns 0.
    Memory(u32, usize),
    /// The plain "Error" box (`tel26_error_box`, line only): the load returns 0.
    Plain(u32),
    /// "Load Game Error", but the load still returns 1 (the original's own exit, see the routine's header).
    CorruptedButLoaded(u32, usize),
}

/// Reads one dword field of the manager; false when it did not come.
unsafe fn transfer_read(data: usize, size: u32, n: u32, z: usize) -> bool {
    exe::zread(data, size, n, z) == n
}

/// Reads a capacity field (`capacity`), copies it to the count field (`count`) and, when not 0, allocates the array
/// (`array`, `size` bytes a record, `exe::crt_malloc`) and reads it whole.
unsafe fn transfer_read_array(this: usize, z: usize, (capacity, count, array, size): (usize, usize, usize, u32), errors: [(u32, usize); 3]) -> Result<(), TransferLoadFailure> {
    use TransferLoadFailure::*;
    if !transfer_read(this + capacity, 4, 1, z) {
        return Err(Corrupted(errors[0].0, errors[0].1));
    }
    let n = read_u32(this + capacity);
    write_u32(this + count, n);
    if n == 0 {
        return Ok(());
    }
    let p = exe::crt_malloc(n.wrapping_mul(size));
    write_usize(this + array, p);
    if p == 0 {
        return Err(Memory(errors[1].0, errors[1].1));
    }
    if exe::zread(p, size, read_u32(this + count), z) != read_u32(this + count) {
        return Err(Corrupted(errors[2].0, errors[2].1));
    }
    Ok(())
}

/// Reads the offers or the negotiations: the capacity and the count, the pointer array (`exe::crt_calloc`) and each
/// record (a new `TRANSFER_OFFER` loaded with `TRANSFER_OFFER::load`). An offer goes to its own slot; a negotiation to
/// the slot its offer names (`offer::NEGOTIATION_INDEX`). A failed `new` shows the memory box and stops the records,
/// but the load goes on.
unsafe fn transfer_read_offers(this: usize, z: usize, negotiations: bool) -> Result<(), TransferLoadFailure> {
    use transfer_manager_fields as f;
    use TransferLoadFailure::*;
    let load: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_TRANSFER_OFFER_LOAD);
    let (array, capacity, count) = if negotiations { (f::NEGOTIATIONS, f::NEGOTIATION_CAPACITY, f::NEGOTIATION_COUNT) } else { (0, f::OFFER_CAPACITY, f::OFFER_COUNT) };
    let lines: [(u32, usize); 4] = if negotiations {
        [(0x198, 0xa8df24), (0x1a0, 0xa8ded4), (0x1ac, 0xa8de88), (0x1b9, 0xa8de34)]
    } else {
        [(0x16a, 0xa8e050), (0x172, 0xa8e008), (0x17e, 0xa8dfc4), (0x18b, 0xa8df70)]
    };
    if !transfer_read(this + capacity, 4, 1, z) {
        return Err(Corrupted(lines[0].0, lines[0].1)); // "cannot read transfer_offers_sz"
    }
    if !transfer_read(this + count, 4, 1, z) {
        return Err(Corrupted(lines[1].0, lines[1].1)); // "cannot read number_transfer_offers"
    }
    let n = read_u32(this + capacity);
    if n != 0 {
        let p = exe::crt_calloc(n, 4);
        write_usize(this + array, p);
        if p == 0 {
            return Err(Memory(lines[2].0, lines[2].1)); // "cannot malloc transfer offers"
        }
    }
    let mut k = 0;
    while k < read_i32(this + count) {
        let memory = exe::crt_operator_new(0x41);
        let o = if memory == 0 { 0 } else { exe::new_transfer_offer(memory) };
        if o == 0 {
            award_load_error_box(TRANSFER_MANAGER_CPP, lines[3].0, lines[3].1, MEMORY_ERROR); // and the load goes on
            break;
        }
        let offers = read_usize(this);
        if negotiations {
            load(o, z, 0);
            let slot = read_usize(offers + read_u32(o + offer::SLOT_INDEX) as usize * 4);
            write_usize(read_usize(this + f::NEGOTIATIONS) + read_u32(slot + offer::NEGOTIATION_INDEX) as usize * 4, o);
        } else {
            load(o, z, offers);
            write_usize(read_usize(this) + read_u32(o + offer::SLOT_INDEX) as usize * 4, o); // rxg_1: the offer's slot
        }
        k += 1;
    }
    Ok(())
}

/// Reads a word count into `count` and then that many `size`-byte records into `buffer`, each appended to `list`
/// (`exe::llist_add_tail`); a short record read gives `node_error`.
unsafe fn transfer_read_list(list: usize, z: usize, count: &mut i16, buffer: usize, size: u32, count_error: TransferLoadFailure, node_error: TransferLoadFailure) -> Result<(), TransferLoadFailure> {
    if !transfer_read(count as *mut i16 as usize, 2, 1, z) {
        return Err(count_error);
    }
    for _ in 0..*count as i32 {
        if !transfer_read(buffer, size, 1, z) {
            return Err(node_error);
        }
        exe::llist_add_tail(list, buffer, size);
    }
    Ok(())
}

/// The contents of transfer.dat in the order `TRANSFER_MANAGER::save_to_disk` writes them (`transfer_write_file`,
/// rxs1_11); the first failed step gives its box.
unsafe fn transfer_read_file(this: usize, z: usize) -> Result<(), TransferLoadFailure> {
    use transfer_manager_fields as f;
    use TransferLoadFailure::*;
    covered!("rxg_1 transfer manager loaded");
    transfer_read_offers(this, z, false)?;
    transfer_read_offers(this, z, true)?;
    // the 150 schedule lists (50 days × 3 slices): a word count and the 4-byte slots, the slot reads unchecked
    let mut count = 0i16;
    let mut slot = 0u32; // one local for all, as the original's (a failed read appends the last value again)
    for bucket in 0..0x96 {
        if !transfer_read(&mut count as *mut i16 as usize, 2, 1, z) {
            return Err(Corrupted(0x1d5, 0xa8dda8)); // "unable to load list count"
        }
        for _ in 0..count as i32 {
            exe::zread(&mut slot as *mut u32 as usize, 4, 1, z);
            exe::llist_add_tail(this + SCHEDULE_BUCKETS + bucket * 0xe, &mut slot as *mut u32 as usize, 4);
        }
    }
    if !transfer_read(this + f::DAY_CURSOR, 1, 1, z) {
        return Err(Corrupted(0x1e9, 0xa8dde8)); // "unable to read current decision index"
    }
    if !transfer_read(this + f::CURRENT_DATE, 8, 1, z) {
        return Err(Corrupted(0x1f1, 0xa8dd68)); // "unable to read current day"
    }
    if !transfer_read(this + f::CURRENT_SLICE, 1, 1, z) {
        return Err(Corrupted(0x1f9, 0xa8dd28)); // "unable to read current tod"
    }
    let memory = exe::crt_operator_new(0xe0);
    let shortlists = if memory == 0 {
        0
    } else {
        let construct: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(FN_SHORTLIST_MANAGER_CONSTRUCTOR);
        construct(memory, z) // the loading constructor reads the shortlists from the same stream
    };
    write_usize(this + f::SHORTLIST_MANAGER, shortlists);
    if shortlists == 0 {
        return Err(Corrupted(0x202, 0xa8dce0)); // "cannot create shortlist manager"
    }
    if !transfer_read(this + f::NEXT_SERIAL, 4, 1, z) {
        return Err(Plain(0x20a));
    }
    // (capacity, count, array, record size): the capacities are read and copied to the counts
    transfer_read_array(this, z, (0x866, f::PAST_TRANSFER_COUNT, f::PAST_TRANSFERS, 0x25), [(0x212, 0xa8dc90), (0x21e, 0xa8dc48), (0x227, 0xa8dc04)])?; // 0x866: past transfer capacity
    transfer_read_array(this, z, (0x924, f::FUTURE_TRANSFER_COUNT, f::FUTURE_TRANSFERS, 0xc), [(0x230, 0xa8dbb4), (0x23c, 0xa8db6c), (0x245, 0xa8db24)])?; // 0x924: future transfer capacity
    let staff = read_u32(G_STAFF_COUNT);
    if exe::zread(read_usize(this + f::PERSON_FLAGS), 8, staff, z) != read_u32(G_STAFF_COUNT) {
        return Err(Corrupted(0x24e, 0xa8dae4)); // "unable to read staff info"
    }
    let mut instalment = [0u8; 0xd];
    transfer_read_list(this + f::INSTALMENTS, z, &mut count, instalment.as_mut_ptr() as usize, 0xd, Corrupted(0x256, 0xa8da94), Corrupted(0x261, 0xa8d9f8))?;
    transfer_read_array(this, z, (0x884, f::NEXT_SALE_PERCENTAGE_COUNT, f::NEXT_SALE_PERCENTAGES, 0xd), [(0x26d, 0xa8da40), (0x27a, 0xa8d9ac), (0x283, 0xa8d960)])?; // 0x884: capacity
    transfer_read_array(this, z, (0x890, f::APPEARANCE_MONEY_COUNT, f::APPEARANCE_MONEY, 0xd), [(0x28c, 0xa8d910), (0x299, 0xa8d8c8), (0x2a2, 0xa8d884)])?; // 0x890: capacity
    transfer_read_array(this, z, (0x89c, f::INTERNATIONAL_APPEARANCE_MONEY_COUNT, f::INTERNATIONAL_APPEARANCE_MONEY, 0xd), [(0x2ab, 0xa8d830), (0x2b8, 0xa8d7e0), (0x2c1, 0xa8d794)])?; // 0x89c: capacity
    let clubs = read_u32(G_CLUB_COUNT);
    if exe::zread(read_usize(this + f::SEASON_LOAN_COUNTS), 0x10, clubs, z) != read_u32(G_CLUB_COUNT) {
        return Err(CorruptedButLoaded(0x2ca, 0xa8d750)); // "unable to read club info list"
    }
    transfer_read_free_transfers(this, z, &mut count)?;
    transfer_read_array(this, z, (0x942, f::WORK_PERMIT_COUNT, f::WORK_PERMITS, 0xe), [(0x2f2, 0xa8d6b8), (0x2ff, 0xa8d620), (0x308, 0xa8d5dc)])?; // 0x942: work permit capacity
    if !transfer_read(&mut count as *mut i16 as usize, 2, 1, z) {
        return Err(Corrupted(0x311, 0xa8d588)); // "unable to read negotiated_loan_contracts count"
    }
    if count != 0 {
        covered!("rxg_1 loan negotiations loaded");
        let memory = exe::crt_operator_new(0xe);
        write_usize(this + f::LOAN_NEGOTIATIONS, if memory == 0 { 0 } else { exe::new_llist(memory) });
    }
    // the 0x50-byte records go through the original's local STAFF_CONTRACT (constructed once at the start and
    // overwritten whole by each read: the copy reads into plain bytes)
    let mut contract = [0u8; 0x50];
    for _ in 0..count as i32 {
        if !transfer_read(contract.as_mut_ptr() as usize, 0x50, 1, z) {
            return Err(Corrupted(0x320, 0xa8d548)); // "unable to read contract"
        }
        exe::llist_add_tail(read_usize(this + f::LOAN_NEGOTIATIONS), contract.as_mut_ptr() as usize, 0x50);
    }
    Ok(())
}

/// The free transfer queue: a word count and the 9-byte records (person, reason, compensation). Saves of data version
/// below 0x3e003 (`game_data_version`) kept 5 bytes, read unchecked, and the compensation becomes -1.
unsafe fn transfer_read_free_transfers(this: usize, z: usize, count: &mut i16) -> Result<(), TransferLoadFailure> {
    use TransferLoadFailure::*;
    if !transfer_read(count as *mut i16 as usize, 2, 1, z) {
        return Err(CorruptedButLoaded(0x2d2, 0xa8d704)); // "unable to read free transfers count"
    }
    let mut record = [0u8; 9];
    let r = record.as_mut_ptr() as usize;
    for _ in 0..*count as i32 {
        if game_data_version() < 0x3e003 {
            exe::zread(r, 4, 1, z);
            exe::zread(r + 4, 1, 1, z);
            write_i32(r + 5, -1);
        } else if !transfer_read(r, 9, 1, z) {
            return Err(CorruptedButLoaded(0x2e6, 0xa8d664)); // "unable to read free transfer staff structure"
        }
        exe::llist_add_tail(this + transfer_manager_fields::FREE_TRANSFER_QUEUE, r, 9);
    }
    Ok(())
}

/// Loads the transfer manager from transfer.dat in the saved game.
///
/// `TRANSFER_MANAGER::load_from_disk(save)`: with no save, 0. Opens transfer.dat (`exe::zopen` with 0, 0x16, 4;
/// failing, the "Load Game Error" box of line 0x163 and 0) and reads `transfer_read_file`, in the order the save writes
/// it: the offers (capacity, count, the pointer array by calloc and each `TRANSFER_OFFER` loaded into its slot) and
/// the negotiations (each into the slot its offer names); the 150 day schedule lists (a word count and the 4-byte
/// slots, the slot reads unchecked); the day cursor, the current date and slice; a new `Shortlist_Manager` built from
/// the same stream; the next serial; the past transfers (0x25 bytes each) and the future transfers (12), the capacity
/// read and copied to the count and the array allocated by malloc; the per-person records (8 × the staff count) into
/// the array already there; the monthly instalments (a list of 13-byte records); the sell-on percentages, the first
/// team and the international appearance money (13 each); the clubs' season loans (16 × the club count); the free
/// transfer queue (9-byte records; 5 bytes and compensation -1 below data version 0x3e003); the work permits (14);
/// and the loan negotiations (a new list when the count is not 0, of 0x50-byte records). Then the file is closed and
/// the load returns 1.
///
/// A failed step shows its box ("Load Game Error" with "The save game is corrupted...", or "Memory Allocation Error"
/// for a failed malloc or calloc), closes the file and returns 0; a failed read of the next serial shows the plain
/// "Error" box instead. Defects of the original: a failed `new` of an offer or a negotiation shows the memory box and
/// skips the rest of those records, but the load goes on and can return 1; the failed reads of the club season loans,
/// the free transfer count or a free transfer record show the box and close the file but return 1, leaving the work
/// permits and the loan negotiations unread; the schedule slot reads and the old 5-byte free transfer reads are not
/// checked. The copy does the same.
/// Original: `TRANSFER_MANAGER::load_from_disk` (0x8bc020, transfer_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn transfer_manager_load_from_disk(this: usize, save: usize) -> u32 {
    use TransferLoadFailure::*;
    if save == 0 {
        return 0;
    }
    let mut z = exe::zopen(save, TRANSFER_DAT, 0, 0x16, 4);
    if z == 0 {
        award_load_error_box(TRANSFER_MANAGER_CPP, 0x163, 0xa8e094, LOAD_ERROR); // "unable to open save game"
        return 0;
    }
    let loaded = match transfer_read_file(this, z) {
        Ok(()) => 1,
        Err(Corrupted(line, text)) => {
            award_load_error_box(TRANSFER_MANAGER_CPP, line, text, LOAD_ERROR);
            0
        }
        Err(Memory(line, text)) => {
            award_load_error_box(TRANSFER_MANAGER_CPP, line, text, MEMORY_ERROR);
            0
        }
        Err(Plain(line)) => {
            tel26_error_box(TRANSFER_MANAGER_CPP, line);
            0
        }
        Err(CorruptedButLoaded(line, text)) => {
            award_load_error_box(TRANSFER_MANAGER_CPP, line, text, LOAD_ERROR);
            1
        }
    };
    exe::zclose(&mut z);
    loaded
}

/// Comparer for `transfer_manager_load_from_disk`: the original only (it allocates and reads the stream). The proof is
/// the load of the saved game with and without the routine.
pub(crate) unsafe extern "thiscall" fn compare_transfer_manager_load_from_disk(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_TRANSFER_MANAGER_LOAD_FROM_DISK)(this, save)
}

// ---------- rxg_2: the tactics store loaded from the saved game (tactics.cpp) ----------

/// Data version from which the saved tactics blocks, rows and extra rows are in today's format.
const TACTICS_CURRENT_VERSION: i32 = 0x3e021;

/// The 0x89-byte tactics row of saves below `TACTICS_CURRENT_VERSION` (no playmaker slots).
const OLD_TACTICS_ROW_SIZE: u32 = 0x89;

/// The extra rows read after the statistics (one per human manager slot).
const TACTICS_EXTRA_ROWS: u32 = 0x10;

/// Reads `size` × `n` bytes; false when fewer came.
unsafe fn tactics_read(data: usize, size: u32, n: u32, z: usize) -> bool {
    exe::zread(data, size, n, z) == n
}

/// A tactic block's team instruction 0x20000 when its flags are below 0x8000 (signed), as each loaded block gets.
unsafe fn tactics_mark_loaded_block(block: usize) {
    if read_i32(block + formation_fields::FLAGS) < 0x8000 {
        exe::formation_set_team_instruction(block, 0x20000);
    }
}

/// Reads a tactic block array: the count (`count`), a new array of that many formations (`new_formation_array`) at
/// `blocks`, then the blocks. Below `TACTICS_CURRENT_VERSION` each block is 0x188b bytes and is converted: its 11 old
/// 4-byte position marks (+0x588) become the 8-byte `tactics_fields::POSITION_MARKS` (high half 0) and every position
/// gets the player instructions 8 << 32 and 2 << 32 (`exe::formation_set_player_instruction`). Each block then gets
/// `tactics_mark_loaded_block`. The error lines: (count, memory, old block, blocks).
unsafe fn tactics_read_blocks(this: usize, z: usize, blocks: usize, count: usize, lines: [u32; 4]) -> Result<(), u32> {
    if !tactics_read(this + count, 4, 1, z) {
        return Err(lines[0]);
    }
    let array = new_formation_array(read_u32(this + count));
    write_usize(this + blocks, array);
    if array == 0 {
        return Err(lines[1]);
    }
    if game_data_version() < TACTICS_CURRENT_VERSION {
        covered!("rxg_2 old tactic blocks converted");
        let mut k = 0;
        while k < read_i32(this + count) {
            let block = read_usize(this + blocks) + k as usize * formation_fields::SIZE;
            if !tactics_read(block, 0x188b, 1, z) {
                return Err(lines[2]);
            }
            for position in 0..11u8 {
                let mark = block + tactics_fields::POSITION_MARKS + position as usize * 8;
                write_u32(mark, read_u32(block + 0x588 + position as usize * 4)); // +0x588: the old 4-byte marks
                write_u32(mark + 4, 0);
                exe::formation_set_player_instruction(block, position as i8, 8 << 32);
                exe::formation_set_player_instruction(block, position as i8, 2 << 32);
            }
            tactics_mark_loaded_block(block);
            k += 1;
        }
        return Ok(());
    }
    let n = read_u32(this + count);
    if !tactics_read(array, formation_fields::SIZE as u32, n, z) {
        return Err(lines[3]);
    }
    let mut k = 0;
    while k < read_i32(this + count) {
        tactics_mark_loaded_block(read_usize(this + blocks) + k as usize * formation_fields::SIZE);
        k += 1;
    }
    Ok(())
}

/// An empty tactics row, as the store builds it: the tactic index 0, the captain 0 and every other slot -1.
unsafe fn tactics_reset_row(row: usize) {
    for b in 0..TACTICS_ROW_SIZE as usize {
        write_u8(row + b, 0);
    }
    for b in (2..tactics_row::CAPTAIN).chain(tactics_row::PLAYMAKER..TACTICS_ROW_SIZE as usize) {
        write_u8(row + b, 0xff);
    }
}

/// Converts an old 0x89-byte row to today's 0x91-byte one: the tactic index, the 20 selection slots and the captain as
/// they are, the two playmaker slots -1, and the set piece and shoot-out takers moved up by 8.
unsafe fn tactics_convert_old_row(old: usize, row: usize) {
    for b in 0..tactics_row::PLAYMAKER {
        write_u8(row + b, read_u8(old + b));
    }
    write_i32(row + tactics_row::PLAYMAKER, -1);
    write_i32(row + tactics_row::SECOND_PLAYMAKER, -1);
    for b in tactics_row::PLAYMAKER..OLD_TACTICS_ROW_SIZE as usize {
        write_u8(row + b + 8, read_u8(old + b));
    }
}

/// Reads the club rows: the count, then `count + 16` rows of 0x91 bytes allocated and `count` read; below
/// `TACTICS_CURRENT_VERSION` they come as 0x89-byte rows into a scratch array and are converted
/// (`tactics_convert_old_row`; the scratch array is freed, but not when the second malloc fails).
unsafe fn tactics_read_rows(this: usize, z: usize) -> Result<(), u32> {
    use tactics_fields as f;
    if !tactics_read(this + f::ROW_COUNT, 4, 1, z) {
        return Err(0x853);
    }
    let n = read_u32(this + f::ROW_COUNT);
    if game_data_version() >= TACTICS_CURRENT_VERSION {
        let rows = exe::crt_malloc(n.wrapping_add(TACTICS_EXTRA_ROWS).wrapping_mul(TACTICS_ROW_SIZE));
        write_usize(this + f::ROWS, rows);
        if rows == 0 {
            return Err(0x88c);
        }
        if !tactics_read(rows, TACTICS_ROW_SIZE, read_u32(this + f::ROW_COUNT), z) {
            return Err(0x894);
        }
        return Ok(());
    }
    let old = exe::crt_malloc(n.wrapping_add(TACTICS_EXTRA_ROWS).wrapping_mul(OLD_TACTICS_ROW_SIZE));
    if old == 0 {
        return Err(0x85f);
    }
    let n = read_u32(this + f::ROW_COUNT);
    if !tactics_read(old, OLD_TACTICS_ROW_SIZE, n, z) {
        return Err(0x867);
    }
    let rows = exe::crt_malloc(n.wrapping_add(TACTICS_EXTRA_ROWS).wrapping_mul(TACTICS_ROW_SIZE));
    write_usize(this + f::ROWS, rows);
    if rows == 0 {
        return Err(0x870);
    }
    covered!("rxg_2 old tactics rows converted");
    let mut k = 0;
    while k < read_i32(this + f::ROW_COUNT) {
        tactics_convert_old_row(old + k as usize * OLD_TACTICS_ROW_SIZE as usize, rows + k as usize * TACTICS_ROW_SIZE as usize);
        k += 1;
    }
    exe::crt_free(old);
    Ok(())
}

/// The 16 extra rows after the ten defaults, read after the `count` rows already there (0x89-byte ones into a scratch
/// array below `TACTICS_CURRENT_VERSION`, freed after). A short read adds 16 to the count and makes those rows empty
/// (`tactics_reset_row`; the original first copies the old rows over them and then resets them whole); a full read
/// leaves the count as it was.
unsafe fn tactics_read_extra_rows(this: usize, z: usize) -> Result<(), u32> {
    use tactics_fields as f;
    let count = read_u32(this + f::ROW_COUNT);
    let full = if game_data_version() >= TACTICS_CURRENT_VERSION {
        tactics_read(read_usize(this + f::ROWS) + count as usize * TACTICS_ROW_SIZE as usize, TACTICS_ROW_SIZE, TACTICS_EXTRA_ROWS, z)
    } else {
        let old = exe::crt_malloc(count.wrapping_add(TACTICS_EXTRA_ROWS).wrapping_mul(OLD_TACTICS_ROW_SIZE));
        if old == 0 {
            return Err(0x8c2);
        }
        let full = tactics_read(old + count as usize * OLD_TACTICS_ROW_SIZE as usize, OLD_TACTICS_ROW_SIZE, TACTICS_EXTRA_ROWS, z);
        exe::crt_free(old);
        full
    };
    if !full {
        covered!("rxg_2 extra tactics rows reset");
        let first = read_i32(this + f::ROW_COUNT);
        write_i32(this + f::ROW_COUNT, first.wrapping_add(TACTICS_EXTRA_ROWS as i32));
        for k in first..read_i32(this + f::ROW_COUNT) {
            tactics_reset_row(read_usize(this + f::ROWS) + k as usize * TACTICS_ROW_SIZE as usize); // rxg_2: an extra row
        }
    }
    Ok(())
}

/// Every staff id kept in the rows (the 20 selection slots, the two playmakers and the 10 set piece takers) that is
/// not below the staff count (signed) becomes -1.
unsafe fn tactics_drop_unknown_staff(this: usize) {
    use tactics_fields as f;
    let staff = read_i32(G_STAFF_COUNT);
    let mut k = 0;
    while k < read_i32(this + f::ROW_COUNT) {
        let row = read_usize(this + f::ROWS) + k as usize * TACTICS_ROW_SIZE as usize;
        let slots = (0..20).map(|s| tactics_row::SELECTION + 4 * s)
            .chain([tactics_row::PLAYMAKER, tactics_row::SECOND_PLAYMAKER])
            .chain((0..10).map(|s| tactics_row::SET_PIECE_TAKERS + 4 * s));
        for slot in slots {
            if read_i32(row + slot) >= staff {
                write_i32(row + slot, -1);
            }
        }
        k += 1;
    }
}

/// The contents of tactics.dat in the order `Tactics::write_to_save` writes them; the first failed step gives its line.
unsafe fn tactics_read_file(this: usize, z: usize) -> Result<(), u32> {
    use tactics_fields as f;
    covered!("rxg_2 tactics loaded");
    tactics_read_blocks(this, z, f::CUSTOM_TACTICS, f::CUSTOM_TACTIC_COUNT, [0x7d7, 0x7e0, 0x7ed, 0x803])?;
    tactics_read_blocks(this, z, f::PRESET_TACTICS, f::PRESET_TACTIC_COUNT, [0x815, 0x81e, 0x82b, 0x841])?;
    tactics_read_rows(this, z)?;
    if !tactics_read(this + 4, 4, 1, z) {
        return Err(0x89d); // the statistics count
    }
    let stats = exe::crt_operator_new(read_u32(this + 4).wrapping_mul(TACTIC_STATS_SIZE));
    write_usize(this + f::TACTIC_STATS, stats);
    if stats == 0 {
        return Err(0x8a6);
    }
    if !tactics_read(stats, TACTIC_STATS_SIZE, read_u32(this + 4), z) {
        return Err(0x8ae);
    }
    if !tactics_read(this + 8, 4, 10, z) {
        return Err(0x8b6); // the ten default values
    }
    tactics_read_extra_rows(this, z)?;
    tactics_drop_unknown_staff(this);
    Ok(())
}

/// Loads the tactics store from tactics.dat in the saved game.
///
/// `Tactics::read_from_save(save)`: no save, the "Error" box of line 0x7c8 and 0; opens tactics.dat (`exe::zopen` with
/// 0, 0x16, 4; failing, the box of line 0x7d0 and 0). Then `tactics_read_file`: the clubs' own tactic blocks and the
/// presets (`tactics_read_blocks`: count, a new formation array and the blocks; old saves' blocks converted), the club
/// rows (`tactics_read_rows`: count + 16 allocated, count read; old 0x89-byte rows converted), the statistics count
/// (+4) and records (0x28 bytes, `exe::crt_operator_new`), the ten default values (+8), the 16 extra rows
/// (`tactics_read_extra_rows`) and, last, every staff id in the rows at or above the staff count cleared to -1. Closes
/// the file and returns 1. A failed step shows the "Error" box with its line (`tel26_error_box`, which also clears the
/// left mouse button flag), closes the file and returns 0.
///
/// Defects of the original: the extra rows are read after the ten defaults, where today's save has nothing, so every
/// load adds 16 empty rows to the count, and the next save writes them all (the row count grows by 16 at each save and
/// load) [inference: from `Tactics::write_to_save`, sx20_9]; a full read of them leaves the count as it was; in old
/// saves the extra rows are converted and then reset whole; the old rows' scratch array leaks when the second malloc
/// fails; a failure leaves the arrays allocated so far. The copy does the same, without the dead conversion.
/// Original: `Tactics::read_from_save` (0x8985c0, tactics.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn tactics_read_from_save(this: usize, save: usize) -> u32 {
    if save == 0 {
        tel26_error_box(TACTICS_SOURCE, 0x7c8);
        return 0;
    }
    let mut z = exe::zopen(save, 0xa8b940usize, 0, 0x16, 4); // "tactics.dat"
    if z == 0 {
        tel26_error_box(TACTICS_SOURCE, 0x7d0);
        return 0;
    }
    let loaded = match tactics_read_file(this, z) {
        Ok(()) => 1,
        Err(line) => {
            tel26_error_box(TACTICS_SOURCE, line);
            0
        }
    };
    exe::zclose(&mut z);
    loaded
}

/// Comparer for `tactics_read_from_save`: the original only (it allocates and reads the stream). The proof is the load
/// of the saved game with and without the routine.
pub(crate) unsafe extern "thiscall" fn compare_tactics_read_from_save(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_TACTICS_READ_FROM_SAVE)(this, save)
}

// ---------- rxdb_1: the whole database written into the saved game (Database.cpp) ----------

/// `g_index_dat_entries`: the 22 index.dat entries as the database loaded them (67 bytes each).
const DATABASE_SAVE_INDEX_ENTRIES: usize = 0xae1a80;
/// Number of index.dat entries (one per table file).
const DATABASE_SAVE_INDEX_SLOTS: usize = 22;
/// Size of an index.dat entry: the file name (51 bytes), the table id, the count, the offset and the version.
const DATABASE_SAVE_ENTRY_SIZE: usize = 0x43;
/// index.dat entry: the table id (4 bytes).
const DATABASE_SAVE_ENTRY_TABLE_ID: usize = 0x33;
/// index.dat entry: where the table starts in its file (4 bytes).
const DATABASE_SAVE_ENTRY_OFFSET: usize = 0x3b;
/// The bytes after the entries in index.dat (the original writes 460 bytes of its own stack there, never set).
const DATABASE_SAVE_INDEX_TAIL: usize = 0x1cc;
/// `g_reserve_comp_row_count`: the reserve competition rows at the end of the club competition table.
const DATABASE_SAVE_RESERVE_COMP_COUNT: usize = 0xae2344;
/// `g_reserve_manager_row_count`, written into the index.dat header.
const DATABASE_SAVE_RESERVE_MANAGER_COUNT: usize = 0xae2348;
/// `g_nat_club_count`: the national teams at the end of the club table.
const DATABASE_SAVE_NAT_CLUB_COUNT: usize = 0xae2360;
/// `g_preferences_count`.
const DATABASE_SAVE_PREFERENCES_COUNT: usize = 0xae2370;
/// `g_nation_comp_count`.
const DATABASE_SAVE_NATION_COMP_COUNT: usize = 0xae2380;
/// `g_staff_comp_count`.
const DATABASE_SAVE_STAFF_COMP_COUNT: usize = 0xae2388;
/// `g_colour_count`.
const DATABASE_SAVE_COLOUR_COUNT: usize = 0xae2394;
/// `g_first_name_count`.
const DATABASE_SAVE_FIRST_NAME_COUNT: usize = 0xae2398;
/// `g_second_name_count`.
const DATABASE_SAVE_SECOND_NAME_COUNT: usize = 0xae239c;
/// `g_nation_comp_table` (inside the club competition table).
const DATABASE_SAVE_NATION_COMP_TABLE: usize = 0xae23d8;
/// "index.dat".
const DATABASE_SAVE_INDEX_DAT: usize = 0x9b5c48;
/// "Saving database" (the progress text, through the language library).
const DATABASE_SAVE_PROGRESS_TEXT: usize = 0x9b604c;
/// The progress steps: 0 at the start, one per table (1..22) and index.dat (23).
const DATABASE_SAVE_STEPS: u32 = 0x18;
/// "CM3_TEMP" and "": the temporary folder where the language files are.
const DATABASE_SAVE_TEMP_KEY: usize = 0x987da0;
const DATABASE_SAVE_EMPTY_TEXT: usize = 0xad9c64;
/// "*.lng": the language files packed into the saved game.
const DATABASE_SAVE_LNG_PATTERN: usize = 0x9b5b38;
/// The size of a club competition record.
const DATABASE_SAVE_COMP_SIZE: usize = 0x6b;
/// `zipdir_ztell` (0x933170, cdecl(z)): the position in the container item (`position_in_container`).
const FN_DATABASE_SAVE_ZTELL: usize = 0x933170;

/// A pointer field of a database record turned back into the target's id: (offset, consecutive slots, where the id
/// is in the target record).
type DatabaseSaveIdField = (usize, usize, usize);

const DATABASE_SAVE_COMP_FIELDS: [DatabaseSaveIdField; 4] = [
    (competition::NATION, 1, 0), (competition::CONTINENT, 1, 0), (competition::FOREGROUND_COLOUR, 1, 0),
    (competition::BACKGROUND_COLOUR, 1, 0),
];

const DATABASE_SAVE_CLUB_FIELDS: [DatabaseSaveIdField; 26] = [
    (club::NATION, 1, 0), (club::DIVISION, 1, 0), (club::LAST_DIVISION, 1, 0), (club::RESERVE_DIVISION, 1, 0),
    (club::STADIUM, 1, 0), (0x6e, 1, 0), // +0x6e: a second stadium (a stadium pointer for resolve_database_indexes)
    (club::FORE_COLOUR1, 1, 0), (club::FORE_COLOUR2, 1, 0), (club::FORE_COLOUR3, 1, 0),
    (club::BACK_COLOUR1, 1, 0), (club::BACK_COLOUR2, 1, 0), (club::BACK_COLOUR3, 1, 0),
    (club::FAV_STAFF1, 3, 0), (club::DIS_STAFF1, 3, 0), (club::RIVAL1, 1, 0), (club::RIVAL2, 1, 0), (club::RIVAL3, 1, 0),
    (club::SQUAD, 50, 0), (club::SCOUTS, 7, 0), (club::COACHES, 5, 0), (club::PHYSIOS, 3, 0), (club::DIRECTORS, 3, 0),
    (club::MANAGER, 1, 0), (club::CHAIRMAN, 1, 0), (club::ASSISTANT_MANAGER, 1, 0), (club::TEAM_SELECTED, 20, 0),
];

const DATABASE_SAVE_NATION_FIELDS: [DatabaseSaveIdField; 10] = [
    (nation::CONTINENT, 1, 0), (nation::CAPITAL_CITY, 1, 0), (nation::NATIONAL_STADIUM, 1, 0),
    (nation::FOREGROUND_COLOUR1, 1, 0), (nation::FOREGROUND_COLOUR1 + 8, 1, 0), (nation::FOREGROUND_COLOUR1 + 0x10, 1, 0),
    (nation::BACKGROUND_COLOUR1, 1, 0), (nation::BACKGROUND_COLOUR1 + 8, 1, 0), (nation::BACKGROUND_COLOUR1 + 0x10, 1, 0),
    (0x110, 3, 0), // +0x110..+0x118: three nation pointers (resolve_database_indexes)
];

const DATABASE_SAVE_OFFICIAL_FIELDS: [DatabaseSaveIdField; 4] = [
    (official::FIRST_NAME, 1, names::ID), (official::SECOND_NAME, 1, names::ID), (official::NATION, 1, 0), (official::CITY, 1, 0),
];

const DATABASE_SAVE_STADIUM_FIELDS: [DatabaseSaveIdField; 2] = [(stadium::CITY, 1, 0), (stadium::NEARBY_STADIUM, 1, 0)];

/// The six liked and disliked clubs and the six liked and disliked people.
const DATABASE_SAVE_PREFERENCES_FIELDS: [DatabaseSaveIdField; 1] = [(preferences::STAFF_FAVOURITE_CLUBS1, 12, 0)];

/// The eight people of the non-player sheet.
const DATABASE_SAVE_NON_PLAYER_FIELDS: [DatabaseSaveIdField; 1] = [(non_player::GOALKEEPER, 8, 0)];

const DATABASE_SAVE_STAFF_FIELDS: [DatabaseSaveIdField; 10] = [
    (staff::FIRST_NAME, 1, names::ID), (staff::SECOND_NAME, 1, names::ID), (staff::COMMON_NAME, 1, names::ID),
    (staff::NATION, 1, 0), (staff::SECOND_NATION, 1, 0), (staff::NATIONAL_JOB, 1, 0), (staff::CLUB_JOB, 1, 0),
    (staff::PLAYER, 1, 0), (staff::STAFF_PREFERENCES, 1, 0), (staff::NON_PLAYER, 1, 0),
];

/// +0x53 continent, +0x57 nation, +0x5b and +0x5f colours (as resolve_database_indexes reads them).
const DATABASE_SAVE_STAFF_COMP_FIELDS: [DatabaseSaveIdField; 1] = [(0x53, 4, 0)];

const DATABASE_SAVE_STAFF_HISTORY_FIELDS: [DatabaseSaveIdField; 2] = [(staff_history::STAFF_ID, 1, 0), (staff_history::CLUB, 1, 0)];

const DATABASE_SAVE_CITY_FIELDS: [DatabaseSaveIdField; 1] = [(city::NATION, 1, 0)];

const DATABASE_SAVE_COMP_HISTORY_FIELDS: [DatabaseSaveIdField; 5] = [
    (4, 1, 0), // +4: the competition
    (comp_history_row::CHAMPION, 1, 0), (comp_history_row::RUNNER_UP, 1, 0), (comp_history_row::THIRD_PLACE, 1, 0),
    (comp_history_row::HOST, 1, 0),
];

/// The tables whose pointers go back to ids, in the original's order: (table, count, record size, fields).
const DATABASE_SAVE_LINKED_TABLES: [(usize, usize, usize, &[DatabaseSaveIdField]); 12] = [
    (G_CLUB_COMP_TABLE, G_CLUB_COMP_COUNT, DATABASE_SAVE_COMP_SIZE, &DATABASE_SAVE_COMP_FIELDS),
    (G_CLUB_TABLE, G_CLUB_COUNT, club::SIZE, &DATABASE_SAVE_CLUB_FIELDS),
    (G_NATION_TABLE, G_NATION_COUNT, nation::SIZE, &DATABASE_SAVE_NATION_FIELDS),
    (G_OFFICIAL_TABLE, G_OFFICIAL_COUNT, 0x2b, &DATABASE_SAVE_OFFICIAL_FIELDS),
    (G_STADIUM_TABLE, G_STADIUM_COUNT, stadium::SIZE, &DATABASE_SAVE_STADIUM_FIELDS),
    (G_PREFERENCES_TABLE, DATABASE_SAVE_PREFERENCES_COUNT, 0x34, &DATABASE_SAVE_PREFERENCES_FIELDS),
    (G_NON_PLAYER_TABLE, G_NON_PLAYER_COUNT, 0x44, &DATABASE_SAVE_NON_PLAYER_FIELDS),
    (G_STAFF_TABLE, G_STAFF_COUNT, staff::SIZE, &DATABASE_SAVE_STAFF_FIELDS),
    (G_STAFF_COMP_TABLE, DATABASE_SAVE_STAFF_COMP_COUNT, 0x65, &DATABASE_SAVE_STAFF_COMP_FIELDS),
    (G_STAFF_HISTORY_TABLE, G_STAFF_HISTORY_COUNT, 0x11, &DATABASE_SAVE_STAFF_HISTORY_FIELDS),
    (G_CITY_TABLE, G_CITY_COUNT, 0x38, &DATABASE_SAVE_CITY_FIELDS),
    (G_CLUB_COMP_HISTORY_TABLE, G_CLUB_COMP_HISTORY_COUNT, 0x1a, &DATABASE_SAVE_COMP_HISTORY_FIELDS),
];

/// Turns every pointer field of the database back into the id of the record it points to (the id at +0, or at
/// `names::ID` for the name records; a null pointer becomes −1): the inverse of `resolve_database_indexes`.
unsafe fn database_save_pointers_to_ids() {
    covered!("rxdb_1 database pointers to ids");
    for &(table, count, size, fields) in DATABASE_SAVE_LINKED_TABLES.iter() {
        for i in 0..read_i32(count).max(0) as usize {
            let record = read_usize(table) + i * size;
            for &(offset, slots, id_at) in fields {
                for k in 0..slots {
                    let field = record + offset + 4 * k;
                    let target = read_usize(field);
                    write_i32(field, if target == 0 { -1 } else { read_i32(target + id_at) });
                }
            }
        }
    }
}

/// How a table goes out besides the plain write.
#[derive(Clone, Copy, PartialEq)]
enum DatabaseSaveKind {
    Plain,
    /// The staff: its entry is the one the three tables below compare their file name with.
    Staff,
    /// A table that the database keeps inside the staff file: when its entry names the staff's file, it gets its own
    /// file (the name), the table id (when given) and the position where it starts.
    OwnFile(usize, Option<i32>),
    /// The nation competitions, followed in the same file by the reserve competition rows.
    NationComps,
}

/// The writer of a table: `db_files_write_*(stream, use_zip, records, count)`, 1 when everything went out.
type DatabaseSaveWriter = unsafe extern "C" fn(usize, i32, usize, u32) -> i32;

/// One table of the save: the ids its index.dat entry may have, the global holding it, the box text and line when the
/// entry is missing, the entry's version, the record count, the writer and the kind.
struct DatabaseSaveTable {
    ids: &'static [i32],
    table: usize,
    no_entry_text: usize,
    line: u32,
    version: i32,
    count: unsafe fn() -> i32,
    writer: DatabaseSaveWriter,
    kind: DatabaseSaveKind,
}

unsafe fn database_save_count_continents() -> i32 { read_i32(G_CONTINENT_COUNT) }
unsafe fn database_save_count_officials() -> i32 { read_i32(G_OFFICIAL_COUNT) }
unsafe fn database_save_count_first_names() -> i32 { read_i32(DATABASE_SAVE_FIRST_NAME_COUNT) }
unsafe fn database_save_count_second_names() -> i32 { read_i32(DATABASE_SAVE_SECOND_NAME_COUNT) }
unsafe fn database_save_count_common_names() -> i32 { read_i32(G_COMMON_NAME_COUNT) }
unsafe fn database_save_count_cities() -> i32 { read_i32(G_CITY_COUNT) }
/// The clubs without the national teams at the end of the table.
unsafe fn database_save_count_clubs() -> i32 { read_i32(G_CLUB_COUNT).wrapping_sub(read_i32(DATABASE_SAVE_NAT_CLUB_COUNT)) }
unsafe fn database_save_count_national_teams() -> i32 { read_i32(DATABASE_SAVE_NAT_CLUB_COUNT) }
unsafe fn database_save_count_staff_comps() -> i32 { read_i32(DATABASE_SAVE_STAFF_COMP_COUNT) }
/// The club competitions without the reserve rows and the nation competitions.
unsafe fn database_save_count_club_comps() -> i32 {
    read_i32(G_CLUB_COMP_COUNT).wrapping_sub(read_i32(DATABASE_SAVE_RESERVE_COMP_COUNT)).wrapping_sub(read_i32(DATABASE_SAVE_NATION_COMP_COUNT))
}
unsafe fn database_save_count_nation_comps() -> i32 { read_i32(DATABASE_SAVE_NATION_COMP_COUNT) }
unsafe fn database_save_count_staff_comp_history() -> i32 { read_i32(G_STAFF_COMP_HISTORY_COUNT) }
/// The club competition history without the nation competitions' rows at the end.
unsafe fn database_save_count_club_comp_history() -> i32 {
    read_i32(G_CLUB_COMP_HISTORY_COUNT).wrapping_sub(read_i32(G_NATION_COMP_HISTORY_COUNT))
}
unsafe fn database_save_count_nation_comp_history() -> i32 { read_i32(G_NATION_COMP_HISTORY_COUNT) }
unsafe fn database_save_count_colours() -> i32 { read_i32(DATABASE_SAVE_COLOUR_COUNT) }
unsafe fn database_save_count_nations() -> i32 { read_i32(G_NATION_COUNT) }
unsafe fn database_save_count_stadiums() -> i32 { read_i32(G_STADIUM_COUNT) }
unsafe fn database_save_count_staff() -> i32 { read_i32(G_STAFF_COUNT) }
unsafe fn database_save_count_preferences() -> i32 { read_i32(DATABASE_SAVE_PREFERENCES_COUNT) }
unsafe fn database_save_count_non_players() -> i32 { read_i32(G_NON_PLAYER_COUNT) }
unsafe fn database_save_count_players() -> i32 { read_i32(G_PLAYER_DATA_COUNT) }
unsafe fn database_save_count_staff_history() -> i32 { read_i32(G_STAFF_HISTORY_COUNT) }

/// The 22 tables in the original's order (progress steps 1..22). The stadiums' box reuses the continents' text, as in
/// the original.
const DATABASE_SAVE_TABLES: [DatabaseSaveTable; 22] = {
    use DatabaseSaveKind::*;
    const fn t(ids: &'static [i32], table: usize, no_entry_text: usize, line: u32, version: i32, count: unsafe fn() -> i32,
               writer: DatabaseSaveWriter, kind: DatabaseSaveKind) -> DatabaseSaveTable {
        DatabaseSaveTable { ids, table, no_entry_text, line, version, count, writer, kind }
    }
    [
        t(&[3], G_CONTINENT_TABLE, 0x9b6020, 0x103b, 1, database_save_count_continents, db_files_write_continents, Plain),
        t(&[7], G_OFFICIAL_TABLE, 0x9b5ff4, 0x106c, 1, database_save_count_officials, db_files_write_officials, Plain),
        t(&[0xd], G_FIRST_NAME_TABLE, 0x9b5fc8, 0x109e, 1, database_save_count_first_names, db_files_write_or_read_records_0x3c, Plain),
        t(&[0xe], G_SECOND_NAME_TABLE, 0x9b5f98, 0x10d0, 1, database_save_count_second_names, db_files_write_or_read_records_0x3c, Plain),
        t(&[0xf], G_COMMON_NAME_TABLE, 0x9b5f68, 0x1102, 1, database_save_count_common_names, db_files_write_or_read_records_0x3c, Plain),
        t(&[0x15], G_CITY_TABLE, 0x9b5f40, 0x1134, 2, database_save_count_cities, db_files_write_cities, Plain),
        t(&[0], G_CLUB_TABLE, 0x9b5f18, 0x1166, 2, database_save_count_clubs, db_files_write_clubs, Plain),
        t(&[1], G_NAT_CLUB_TABLE, 0x9b5ee8, 0x1198, 2, database_save_count_national_teams, db_files_write_clubs, Plain),
        t(&[0xb], G_STAFF_COMP_TABLE, 0x9b5ebc, 0x11ca, 2, database_save_count_staff_comps, db_files_write_staff_comps, Plain),
        t(&[0xc], G_CLUB_COMP_TABLE, 0x9b5e90, 0x11fc, 2, database_save_count_club_comps, db_files_write_comps, Plain),
        t(&[0x10], DATABASE_SAVE_NATION_COMP_TABLE, 0x9b5e60, 0x122e, 2, database_save_count_nation_comps, db_files_write_comps, NationComps),
        t(&[0x12], G_STAFF_COMP_HISTORY_TABLE, 0x9b5e2c, 0x1268, 1, database_save_count_staff_comp_history, db_files_write_records_0x3a, Plain),
        t(&[0x13], G_CLUB_COMP_HISTORY_TABLE, 0x9b5df8, 0x129a, 1, database_save_count_club_comp_history, db_files_write_comp_history, Plain),
        t(&[0x14], G_NATION_COMP_HISTORY_TABLE, 0x9b5dc4, 0x12cc, 1, database_save_count_nation_comp_history, db_files_write_comp_history, Plain),
        t(&[2], G_COLOUR_TABLE, 0x9b5d9c, 0x12fe, 1, database_save_count_colours, db_files_write_records_0x3a, Plain),
        t(&[4], G_NATION_TABLE, 0x9b5d74, 0x1330, 2, database_save_count_nations, db_files_write_nations, Plain),
        t(&[5], G_STADIUM_TABLE, 0x9b6020, 0x1362, 1, database_save_count_stadiums, db_files_write_stadiums, Plain),
        t(&[6], G_STAFF_TABLE, 0x9b5d4c, 0x1394, 2, database_save_count_staff, db_files_write_staff, Staff),
        t(&[8, 0x16], G_PREFERENCES_TABLE, 0x9b5d18, 0x13c6, 1, database_save_count_preferences, db_files_write_staff_extra,
          OwnFile(0x9b5d08, Some(0x16))), // "Preferences.dat"
        t(&[9], G_NON_PLAYER_TABLE, 0x9b5cdc, 0x13ff, 2, database_save_count_non_players, db_files_write_players,
          OwnFile(0x9b5ccc, None)), // "nonplayer.dat"
        t(&[10], G_PLAYER_DATA_TABLE, 0x9b5ca4, 0x1437, 2, database_save_count_players, db_files_write_non_players,
          OwnFile(0x9b5c98, None)), // "player.dat"
        t(&[0x11], G_STAFF_HISTORY_TABLE, 0x9b5c68, 0x1470, 1, database_save_count_staff_history, db_files_write_staff_history, Plain),
    ]
};

/// Where the save goes and the index.dat entries built on the way.
struct DatabaseSaveOutput {
    folder: usize,
    use_zip: i32,
    zip_a: u32,
    zip_b: u32,
    entries: [u8; DATABASE_SAVE_INDEX_SLOTS * DATABASE_SAVE_ENTRY_SIZE],
    used: usize,
    staff_slot: Option<usize>,
}

impl DatabaseSaveOutput {
    fn entry(&mut self, slot: usize) -> usize {
        self.entries.as_mut_ptr() as usize + slot * DATABASE_SAVE_ENTRY_SIZE
    }

    /// Opens (creates) a file of the save: an item of the container or a file in the folder; 0 when it failed.
    unsafe fn open(&self, name: usize) -> usize {
        if self.use_zip != 0 {
            exe::zopen(self.folder, name, 1, self.zip_a, self.zip_b)
        } else {
            db_files_open_for_write(self.folder, name)
        }
    }

    unsafe fn write(&self, data: usize, size: u32, n: u32, f: usize) -> u32 {
        if self.use_zip != 0 {
            exe::zwrite(data, size, n, f)
        } else {
            exe::crt_fwrite(data, size, n, f)
        }
    }

    unsafe fn close(&self, f: usize) {
        if self.use_zip != 0 {
            let mut z = f;
            exe::zclose(&mut z);
        } else {
            exe::crt_fclose(f);
        }
    }
}

/// The slot of the first index.dat entry of the database with one of `ids`.
unsafe fn database_save_find_entry(ids: &[i32]) -> Option<usize> {
    (0..DATABASE_SAVE_INDEX_SLOTS)
        .find(|&k| ids.contains(&read_i32(DATABASE_SAVE_INDEX_ENTRIES + k * DATABASE_SAVE_ENTRY_SIZE + DATABASE_SAVE_ENTRY_TABLE_ID)))
}

/// True when the C strings at `a` and `b` are equal.
unsafe fn database_save_same_name(a: usize, b: usize) -> bool {
    let n = c_string_len(a);
    n == c_string_len(b) && (0..n).all(|k| read_u8(a + k) == read_u8(b + k))
}

/// Opens the file of a table (its own one when it shares the staff's), fills its entry (count, start, version) and
/// writes the records. Err when the file did not open or the writer failed (the file closed).
unsafe fn database_save_table_file(t: &DatabaseSaveTable, out: &mut DatabaseSaveOutput, slot: usize) -> Result<(), ()> {
    let entry = out.entry(slot);
    if let DatabaseSaveKind::OwnFile(name, _) = t.kind {
        if let Some(staff) = out.staff_slot {
            let staff_entry = out.entry(staff);
            if database_save_same_name(entry, staff_entry) {
                copy_c_string(entry, name);
            }
        }
    }
    let f = out.open(entry);
    if f == 0 {
        return Err(());
    }
    let start = match t.kind {
        DatabaseSaveKind::OwnFile(_, id) => {
            if let Some(id) = id {
                write_i32(entry + DATABASE_SAVE_ENTRY_TABLE_ID, id);
            }
            if out.use_zip != 0 {
                let ztell: unsafe extern "C" fn(usize) -> i32 = core::mem::transmute(FN_DATABASE_SAVE_ZTELL);
                ztell(f)
            } else {
                exe::crt_ftell(f)
            }
        }
        _ => 0,
    };
    let n = (t.count)();
    write_i32(entry + DATABASE_SAVE_ENTRY_OFFSET, start);
    write_i32(entry + db_index_entry::VERSION, t.version);
    write_i32(entry + db_index_entry::RECORD_COUNT, n);
    let mut written = (t.writer)(f, out.use_zip, read_usize(t.table), n as u32) != 0;
    let reserve = read_i32(DATABASE_SAVE_RESERVE_COMP_COUNT);
    if written && t.kind == DatabaseSaveKind::NationComps && reserve >= 1 {
        // the reserve competition rows, at the end of the club competition table
        let first = read_i32(G_CLUB_COMP_COUNT).wrapping_sub(reserve) as usize;
        written = db_files_write_comps(f, out.use_zip, read_usize(G_CLUB_COMP_TABLE).wrapping_add(first.wrapping_mul(DATABASE_SAVE_COMP_SIZE)), reserve as u32) != 0;
    }
    out.close(f);
    if written { Ok(()) } else { Err(()) }
}

/// One table: its index.dat entry (when the database has one) goes to the next slot; a loaded table without an entry
/// shows the box; a loaded table with one is written to its file.
unsafe fn database_save_table(t: &DatabaseSaveTable, out: &mut DatabaseSaveOutput) -> Result<(), ()> {
    let found = database_save_find_entry(t.ids);
    let slot = out.used;
    if let Some(k) = found {
        core::ptr::copy((DATABASE_SAVE_INDEX_ENTRIES + k * DATABASE_SAVE_ENTRY_SIZE) as *const u8, out.entry(slot) as *mut u8, DATABASE_SAVE_ENTRY_SIZE);
        if t.kind == DatabaseSaveKind::Staff {
            out.staff_slot = Some(slot);
        }
    }
    if read_usize(t.table) != 0 {
        match found {
            None => {
                let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
                format(0xde1f64, t.no_entry_text, DATABASE_SAVE_INDEX_DAT);
                database_error_box(t.line);
            }
            Some(_) => database_save_table_file(t, out, slot)?,
        }
    }
    if found.is_some() {
        out.used += 1;
    }
    Ok(())
}

/// Writes index.dat: the reserve counts, the 22 entries, a 1 byte, 460 empty bytes, the clubs' English name index
/// (its length and the ids, or −1 without it) and the database language. Err when it did not open or the entries did
/// not go out.
unsafe fn database_save_index(out: &mut DatabaseSaveOutput) -> Result<(), ()> {
    covered!("rxdb_1 database index.dat");
    let f = out.open(DATABASE_SAVE_INDEX_DAT);
    if f == 0 {
        return Err(());
    }
    out.write(DATABASE_SAVE_RESERVE_COMP_COUNT, 4, 1, f);
    out.write(DATABASE_SAVE_RESERVE_MANAGER_COUNT, 4, 1, f);
    let entries = out.entry(0);
    if out.write(entries, DATABASE_SAVE_ENTRY_SIZE as u32, DATABASE_SAVE_INDEX_SLOTS as u32, f) != DATABASE_SAVE_INDEX_SLOTS as u32 {
        out.close(f); // the original closes the file twice here (see the routine's header)
        return Err(());
    }
    let one = 1u8;
    out.write(&one as *const u8 as usize, 1, 1, f);
    let tail = [0u8; DATABASE_SAVE_INDEX_TAIL];
    out.write(tail.as_ptr() as usize, DATABASE_SAVE_INDEX_TAIL as u32, 1, f);
    let english = read_usize(G_CLUB_ENGLISH_NAME_INDEX_TABLE);
    if english == 0 {
        let none = -1i32;
        out.write(&none as *const i32 as usize, 4, 1, f);
    } else {
        out.write(G_CLUB_COUNT, 4, 1, f);
        out.write(english, (read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4), 1, f);
    }
    out.write(G_DATABASE_NAMES_LANGUAGE, 4, 1, f);
    out.close(f);
    Ok(())
}

/// Packs the language files of the temporary folder (`CM3_TEMP`) into the saved game.
unsafe fn database_save_language_files(out: &DatabaseSaveOutput) {
    let path = exe::utils_build_file_path(DATABASE_SAVE_TEMP_KEY, DATABASE_SAVE_EMPTY_TEXT);
    let mut folder = [0u8; 0x104];
    let n = c_string_len(path).min(folder.len() - 1);
    core::ptr::copy(path as *const u8, folder.as_mut_ptr(), n);
    exe::zadd_matching_files(out.folder as *const u8, folder.as_ptr(), DATABASE_SAVE_LNG_PATTERN, out.zip_a, out.zip_b);
}

/// Writes the whole database: into the saved game's container (`use_zip` ≠ 0; `zip_a`, `zip_b` go to `zopen`) or as
/// .dat files into the folder `folder`. Returns 1, or 0 when a file did not open or a write failed.
///
/// With the database in its linked form (`G_DATABASE_SHARED_ALLOC_MODE` ≠ 0), every pointer field of the club
/// competitions, clubs, nations, officials, stadiums, preferences, non-player sheets, people, staff competitions,
/// people history, cities and competition history first becomes the id of the record it points to (−1 when null; the
/// names give the id at `names::ID`). Then, with a progress step each, the 22 tables in a fixed order: the entry of
/// the table in the loaded index.dat (`g_index_dat_entries`, looked up by table id) is copied to the next slot of the
/// new index; a loaded table without an entry shows the "<table> table valid, but no entry in index.dat" box and is
/// not written; a loaded table with one is written to the file its entry names, with the entry's count, start (0)
/// and version (1 or 2) set. The clubs exclude the national teams (written as their own table), the club
/// competitions exclude the nation competitions and the reserve rows, which follow the nation competitions in their
/// file; the club competition history excludes the nations' rows. Preferences, non-player sheets and player sheets,
/// kept inside the staff file in the database, get their own file ("Preferences.dat", "nonplayer.dat", "player.dat")
/// when their entry names the staff's file, with the start at the position in it, and the preferences take table id
/// 22. Then index.dat (the reserve competition and manager counts, the 22 entries, a 1 byte, 460 bytes, the clubs'
/// English name index or −1, the database language), the pointers back (`resolve_database_indexes(1)`) and, into the
/// container, the `*.lng` files of the temporary folder. A failure stops the save, resolving the pointers back with
/// `resolve_database_indexes(0)`.
///
/// Defects of the original: the 460 bytes after the index.dat entries are its own stack, never set (the copy writes
/// zeros), and so are the entries of tables the loaded index lacks; the stadiums' box says "Continents"; when the
/// staff entry is missing, the preferences, non-players and players compare their file name with a slot picked by
/// an unset local (the copy then keeps the name); a failed write of the index.dat entries closes the file twice (the
/// copy closes it once); the temporary folder is copied into a 260-byte local without a bound (the copy cuts it).
/// Original: `save_database` (0x52dad0, Database.cpp, cdecl).
pub(crate) unsafe extern "C" fn save_database(folder: usize, use_zip: i32, zip_a: u32, zip_b: u32) -> u32 {
    covered!("rxdb_1 save database");
    let langlib: unsafe extern "C" fn(usize, usize, ...) -> usize = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut text = [0u8; 0x68];
    let text = text.as_mut_ptr() as usize;
    langlib(text, DATABASE_SAVE_PROGRESS_TEXT);
    let progress = |step: i32| exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, text, step, DATABASE_SAVE_STEPS, -1);
    progress(0);
    if read_u32(G_DATABASE_SHARED_ALLOC_MODE) != 0 {
        database_save_pointers_to_ids();
    }
    let mut out = DatabaseSaveOutput {
        folder, use_zip, zip_a, zip_b,
        entries: [0; DATABASE_SAVE_INDEX_SLOTS * DATABASE_SAVE_ENTRY_SIZE],
        used: 0,
        staff_slot: None,
    };
    let mut saved = Ok(());
    for (k, t) in DATABASE_SAVE_TABLES.iter().enumerate() {
        progress(k as i32 + 1);
        saved = database_save_table(t, &mut out);
        if saved.is_err() {
            break;
        }
    }
    if saved.is_ok() {
        progress(DATABASE_SAVE_TABLES.len() as i32 + 1);
        saved = database_save_index(&mut out);
    }
    if saved.is_err() {
        if read_u32(G_DATABASE_SHARED_ALLOC_MODE) != 0 {
            resolve_database_indexes(0);
        }
        return 0;
    }
    if read_u32(G_DATABASE_SHARED_ALLOC_MODE) != 0 {
        resolve_database_indexes(1);
    }
    if use_zip != 0 {
        database_save_language_files(&out);
    }
    1
}

/// Comparer: writing the database twice would put every table twice into the container.
pub(crate) unsafe extern "C" fn compare_save_database(folder: usize, use_zip: i32, zip_a: u32, zip_b: u32) -> u32 {
    original_fn::<unsafe extern "C" fn(usize, i32, u32, u32) -> u32>(IDX_SAVE_DATABASE)(folder, use_zip, zip_a, zip_b) // simplification: original only
}
