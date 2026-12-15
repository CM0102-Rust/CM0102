use super::*;

/// Constructs the find screen search engine, allocating a result array of one pointer per staff record and setting the
/// count to zero.
///
/// `SearchEngine::SearchEngine()` (thiscall), from the find screen (0x5a3173, 0x5a362f, 0x5a3b79, 0x5a40e9): the error
/// text buffer (`0xae24d0`) emptied, the kind byte (+0x33) 2, the result array (+0x34) a new block of `G_STAFF_COUNT`
/// pointers (`exe::crt_malloc`; failing: the search_eng.cpp "Error" box, line 0x33, and the array stays null), no
/// results (+0x38). Returns this.
/// Original: `SearchEngine::SearchEngine` (0x804f00, search_eng.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn new_search_engine(this: usize) -> usize {
    write_u8(0xae24d0, 0); // the error text buffer
    write_u8(this + SEARCH_ENG_KIND, 2);
    let results = exe::crt_malloc(read_u32(G_STAFF_COUNT).wrapping_mul(4));
    write_usize(this + SEARCH_ENG_RESULTS, results);
    if results == 0 {
        show_error_at(SEARCH_ENG_CPP, 0x33);
    }
    write_u32(this + SEARCH_ENG_COUNT, 0);
    this
}

/// Comparer for `new_search_engine`: it allocates, so only the original runs; checked afterwards: kind 2, an array and
/// no results.
pub(crate) unsafe extern "thiscall" fn compare_new_search_engine(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_SEARCH_ENGINE)(this);
    let ok = r == this && read_u8(this + SEARCH_ENG_KIND) == 2 && read_usize(this + SEARCH_ENG_RESULTS) != 0 && read_u32(this + SEARCH_ENG_COUNT) == 0;
    SCOREBOARD.record(ok, || format!("SearchEngine::SearchEngine (find screen): kind {} array {:#x}", read_u8(this + SEARCH_ENG_KIND), read_usize(this + SEARCH_ENG_RESULTS)));
    r
}

/// Destroys the search engine by freeing its result array when one is allocated (the pointer keeps its value).
/// Original: `SearchEngine::~SearchEngine` (0x804fd0, search_eng.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn search_engine_destructor(this: usize) {
    let results = read_usize(this + SEARCH_ENG_RESULTS);
    if results != 0 {
        exe::crt_free(results);
    }
}

/// Comparer for `search_engine_destructor`: it frees memory, so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_search_engine_destructor(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SEARCH_ENGINE_DESTRUCTOR)(this);
}

/// Reports whether the text occurs anywhere in a field, or with `split` whether any space-separated word of it occurs
/// there.
///
/// `search_text_contains(field, text, split)` (cdecl), from every matcher of the find screen and the news search
/// (0x7887f6...). Without `split`, the text is compared (`utils_string_compare` with 0 and its length, 0 = equal) at
/// each position of the field where it fits: 1 at the first match. With `split`, each word of the text (ended by a
/// space, temporarily replaced by a terminator, or by the text's end) that fits in the field is looked for the same
/// way: 1 at the first word found. A text longer than the field (or an empty text with `split`): 0. A null field or
/// text: the error box (`search_eng.cpp 881`) and 0.
/// Original: `search_text_contains` (0x806260, search_eng.cpp, cdecl).
pub(crate) unsafe extern "C" fn search_text_contains(field: usize, text: usize, split: u32) -> u32 {
    if field == 0 || text == 0 {
        show_error_at(SEARCH_ENG_CPP, 0x371);
        return 0;
    }
    let field_len = c_string_len(field);
    let text_len = c_string_len(text);
    let found_at = |word: usize, len: usize| -> bool {
        (0..=field_len - len).any(|i| exe::utils_string_compare((field + i) as *const u8, word as *const u8, 0, len as u32) == 0)
    };
    if text_len > field_len {
        return 0;
    }
    if split == 0 {
        return found_at(text, text_len) as u32; // sx19b_10: the whole text
    }
    let mut word = text;
    for i in 0..text_len {
        if read_u8(text + i) != b' ' && i != text_len - 1 {
            continue;
        }
        let inside = i < text_len - 1;
        if inside {
            write_u8(text + i, 0);
        }
        let len = c_string_len(word);
        let found = len != 0 && len <= field_len && found_at(word, len);
        if inside {
            write_u8(text + i, b' ');
        }
        if found {
            covered!("sx19b_10 word found");
            return 1;
        }
        word = text + i + 1;
    }
    0
}

/// Comparer for `search_text_contains`: side by side (the split search restores the text it cuts).
pub(crate) unsafe extern "C" fn compare_search_text_contains(field: usize, text: usize, split: u32) -> u32 {
    let ro = original_fn::<unsafe extern "C" fn(usize, usize, u32) -> u32>(IDX_SEARCH_TEXT_CONTAINS)(field, text, split);
    if field != 0 && text != 0 {
        let rr = search_text_contains(field, text, split);
        SCOREBOARD.record(ro == rr, || format!("search_text_contains (find screen, split {}): {:?} in {:?}: original {} rust {}", split,
            String::from_utf8_lossy(&c_string_bytes(text)), String::from_utf8_lossy(&c_string_bytes(field)), ro, rr));
    }
    ro
}

/// Reports whether the search text occurs in any of the five name fields of a continent record.
/// Original: `search_text_matches_continent` (0x805f10, search_eng.cpp, cdecl).
pub(crate) unsafe extern "C" fn search_text_matches_continent(continent: usize, text: usize) -> u32 {
    record_names_contain(continent, text, &CONTINENT_NAMES)
}

/// Reports whether the search text occurs in any of the four name fields of a nation record.
/// Original: `search_text_matches_nation` (0x805fb0, search_eng.cpp, cdecl).
pub(crate) unsafe extern "C" fn search_text_matches_nation(nation: usize, text: usize) -> u32 {
    record_names_contain(nation, text, &NATION_NAMES)
}

/// Reports whether the search text occurs in the long or short name of a club record.
/// Original: `search_text_matches_club` (0x806030, search_eng.cpp, cdecl).
pub(crate) unsafe extern "C" fn search_text_matches_club(club: usize, text: usize) -> u32 {
    record_names_contain(club, text, &CLUB_NAMES) // sx19b_10: the club's names
}

/// Reports whether the search text occurs in any of the three name fields of a club competition record.
/// Original: `search_text_matches_division` (0x8061f0, search_eng.cpp, cdecl).
pub(crate) unsafe extern "C" fn search_text_matches_division(division: usize, text: usize) -> u32 {
    record_names_contain(division, text, &DIVISION_NAMES)
}

/// Comparer for `search_text_matches_continent`.
pub(crate) unsafe extern "C" fn compare_search_text_matches_continent(continent: usize, text: usize) -> u32 {
    let ro = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_SEARCH_TEXT_MATCHES_CONTINENT)(continent, text);
    compare_name_matcher("search_text_matches_continent", continent, text, ro, search_text_matches_continent(continent, text))
}

/// Comparer for `search_text_matches_nation`.
pub(crate) unsafe extern "C" fn compare_search_text_matches_nation(nation: usize, text: usize) -> u32 {
    let ro = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_SEARCH_TEXT_MATCHES_NATION)(nation, text);
    compare_name_matcher("search_text_matches_nation", nation, text, ro, search_text_matches_nation(nation, text))
}

/// Comparer for `search_text_matches_club`.
pub(crate) unsafe extern "C" fn compare_search_text_matches_club(club: usize, text: usize) -> u32 {
    let ro = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_SEARCH_TEXT_MATCHES_CLUB)(club, text);
    compare_name_matcher("search_text_matches_club", club, text, ro, search_text_matches_club(club, text))
}

/// Comparer for `search_text_matches_division`.
pub(crate) unsafe extern "C" fn compare_search_text_matches_division(division: usize, text: usize) -> u32 {
    let ro = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_SEARCH_TEXT_MATCHES_DIVISION)(division, text);
    compare_name_matcher("search_text_matches_division", division, text, ro, search_text_matches_division(division, text))
}

/// Fills the result array with clubs or national teams whose names, nation, division or continent text match the
/// search text, then sorts them.
///
/// `SearchEngine::find_clubs(text, national)` (thiscall, ret 8), from the find screen (0x5a3280, 0x5a3736): no
/// results; each of the first `G_CLUB_COUNT` − `G_NATION_COUNT` clubs of `G_CLUB_TABLE` whose national flag
/// (`database_is_national_team`) equals `national`, with a nation (+0x53) that has a continent (+0x71), goes into the
/// array when the text is empty or occurs in its names, its division's (+0x57), its nation's or its continent's
/// (`search_text_matches_*`). The array is sorted by short name (`exe::crt_qsort` with
/// `database_compare_clubs_by_short_name`). No club table (line 0x5b), no array (0x65) or no text (0x6f): the error box
/// of that line and nothing else.
/// Original: `SearchEngine::find_clubs` (0x804fe0, search_eng.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn find_clubs(this: usize, text: usize, national: u32) {
    let mut out = read_usize(this + SEARCH_ENG_RESULTS);
    if read_usize(G_CLUB_TABLE) == 0 {
        return show_error_at(SEARCH_ENG_CPP, 0x5b);
    }
    if out == 0 {
        return show_error_at(SEARCH_ENG_CPP, 0x65);
    }
    if text == 0 {
        return show_error_at(SEARCH_ENG_CPP, 0x6f);
    }
    write_u32(this + SEARCH_ENG_COUNT, 0);
    let count = read_i32(G_CLUB_COUNT).wrapping_sub(read_i32(G_NATION_COUNT));
    for i in 0..count.max(0) {
        let club = Club(club_at(i as isize).addr());
        let nation = club.nation(); // the club's nation
        if exe::database_is_national_team(club) != national || nation.is_null() || nation.continent() == 0 {
            continue;
        }
        let matches = read_u8(text) == 0
            || search_text_matches_club(club.addr(), text) != 0
            || search_text_matches_division(club.division().addr(), text) != 0 // the club's division
            || search_text_matches_nation(nation.addr(), text) != 0
            || search_text_matches_continent(nation.continent(), text) != 0; // the nation's continent
        if matches {
            write_usize(out, club.addr());
            out += 4;
            write_u32(this + SEARCH_ENG_COUNT, read_u32(this + SEARCH_ENG_COUNT) + 1);
        }
    }
    exe::crt_qsort(read_usize(this + SEARCH_ENG_RESULTS), read_u32(this + SEARCH_ENG_COUNT), 4, CLUB_SHORT_NAME_ORDER);
}

/// Comparer for `find_clubs`: the original fills the array, its results are kept, the copy fills it again and the two
/// lists are compared; the original's list is put back.
pub(crate) unsafe extern "thiscall" fn compare_find_clubs(this: usize, text: usize, national: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_FIND_CLUBS)(this, text, national);
    let a = read_usize(this + SEARCH_ENG_RESULTS);
    if read_usize(G_CLUB_TABLE) == 0 || a == 0 || text == 0 {
        return;
    }
    let ro = search_engine_results(this);
    find_clubs(this, text, national);
    let rr = search_engine_results(this);
    for (k, &c) in ro.iter().enumerate() {
        write_usize(a + k * 4, c);
    }
    write_u32(this + SEARCH_ENG_COUNT, ro.len() as u32);
    SCOREBOARD.record(ro == rr, || format!("SearchEngine::find_clubs (find screen, national {}): original {} clubs, rust {}", national, ro.len(), rr.len()));
}

/// Formats the staff member's name in each of seven styles and reports whether the search text occurs in any of them.
///
/// `search_text_matches_staff_name(person, text)` (cdecl), from the find screen's people search (0x805b8c) and the
/// news search (0x807ef8): each style 1..7 of `database_format_staff_name` into `STAFF_NAME_TEXT` (200 bytes), looked
/// up with `search_text_contains`: 1 at the first; none, or a null person or text: 0.
/// Original: `search_text_matches_staff_name` (0x806080, search_eng.cpp, cdecl).
pub(crate) unsafe extern "C" fn search_text_matches_staff_name(person: usize, text: usize) -> u32 {
    if person == 0 || text == 0 {
        return 0;
    }
    for style in 1..=7u32 { // sx19b_11: the seven name styles
        exe::database_format_staff_name(person, STAFF_NAME_TEXT, 200, style);
        if search_text_contains(STAFF_NAME_TEXT, text, 0) != 0 {
            return 1;
        }
    }
    0
}

/// Comparer for `search_text_matches_staff_name`: side by side (both format into the same global text, one after the
/// other).
pub(crate) unsafe extern "C" fn compare_search_text_matches_staff_name(person: usize, text: usize) -> u32 {
    let ro = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_SEARCH_TEXT_MATCHES_STAFF_NAME)(person, text);
    let rr = search_text_matches_staff_name(person, text);
    SCOREBOARD.record(ro == rr, || format!("search_text_matches_staff_name (find screen, person {}): original {} rust {}",
        if person != 0 { read_i32(person) } else { -1 }, ro, rr));
    ro
}

/// Fills the result array with players or non-players that match the search text, or a special keyword such as No
/// Club, Retired or awol.
///
/// `SearchEngine::find_staff(text, players)` (thiscall, ret 8), from the find screen (0x5a3c8c, 0x5a41fc). No results;
/// with a non-empty text, a special word (compared whole) gives its own pass over the people (`staff_kind_fits` with
/// `players` where noted):
/// - "No Club": fitting people without a club job; "School": fitting people under 18; "Retired" / "Retiring": fitting
///   people whose state byte (`G_STAFF_STATE_TABLE`, 0x4f bytes each, +0xb) has bits 0x30 = 0x20 / 0x10;
/// - "Recurring": players (`staff::PLAYER`) with a recurring injury (`Injury::get_recurring_injury_level` of
///   `G_INJURY`); "awol": people away without leave (`AWOL::is_player_awol` with 0); "skive": people who missed training
///   (`AWOL::has_missed_training`);
/// - "Sedgeford": people of classification 3 (or 2 when not looking for players) with a player record whose +7 is over
///   160 and +5 over 140, and no club;
/// - "big club", "contract", "dislikes", "homesick": people whose contract with their club
///   (`get_contract_for_club`) has the word's flag (+0x45; `staff_contract_pass`).
/// Otherwise every fitting person whose texts match (`staff_matches_text`). No staff table (line 0xac), no array (0xb6)
/// or no text (0xc0): the error box of that line and nothing else.
/// Original: `SearchEngine::find_staff` (0x805310, search_eng.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn find_staff(this: usize, text: usize, players: u32) {
    if read_usize(G_STAFF_TABLE) == 0 {
        return show_error_at(SEARCH_ENG_CPP, 0xac);
    }
    if read_usize(this + SEARCH_ENG_RESULTS) == 0 {
        return show_error_at(SEARCH_ENG_CPP, 0xb6);
    }
    if text == 0 {
        return show_error_at(SEARCH_ENG_CPP, 0xc0);
    }
    write_u32(this + SEARCH_ENG_COUNT, 0);
    let word = c_string_bytes(text);
    let state = |i: usize| read_u8(read_usize(G_STAFF_STATE_TABLE) + i * 0x4f + staff_state::STATUS_FLAGS) & 0x30;
    if !word.is_empty() {
        let w = word.as_slice();
        if w == KEYWORD_NO_CLUB {
            return staff_pass(this, |p, _| staff_kind_fits(p, players) && read_usize(p + staff::CLUB_JOB) == 0);
        }
        if w == KEYWORD_RECURRING {
            return staff_pass(this, |p, _| read_usize(p + staff::PLAYER) != 0 && exe::injury_get_recurring_injury_level(read_usize(G_INJURY), p) != 0);
        }
        if w == KEYWORD_SCHOOL {
            return staff_pass(this, |p, _| staff_kind_fits(p, players) && read_i8(p + staff::AGE) < 18); // sx19b_11: school age
        }
        if w == KEYWORD_RETIRED {
            return staff_pass(this, |p, i| staff_kind_fits(p, players) && state(i) == 0x20);
        }
        if w == KEYWORD_RETIRING {
            return staff_pass(this, |p, i| staff_kind_fits(p, players) && state(i) == 0x10);
        }
        if w == KEYWORD_SEDGEFORD {
            return staff_pass(this, |p, _| {
                let k = read_u8(p + staff::CLASSIFICATION);
                let player = read_usize(p + staff::PLAYER);
                (k == 3 || (players == 0 && k == 2)) && player != 0 && read_i16(player + 7) > 0xa0 && read_i16(player + 5) > 0x8c
                    && read_usize(p + staff::CLUB_JOB) == 0
            });
        }
        if w == KEYWORD_AWOL {
            return staff_pass(this, |p, _| exe::awol_is_player_awol(read_usize(G_AWOL), p, 0) != 0);
        }
        if w == KEYWORD_SKIVE {
            return staff_pass(this, |p, _| exe::awol_has_missed_training(read_usize(G_AWOL), p) != 0);
        }
        if let Some(&(_, bits)) = CONTRACT_KEYWORDS.iter().find(|(k, _)| w == *k) {
            covered!("sx19b_11 contract keyword");
            return staff_contract_pass(this, bits);
        }
    }
    staff_pass(this, |p, _| staff_kind_fits(p, players) && staff_matches_text(p, text));
}

/// Comparer for `find_staff`: the original fills the array, its results are kept, the copy fills it again and the two
/// lists are compared; the original's list is put back.
pub(crate) unsafe extern "thiscall" fn compare_find_staff(this: usize, text: usize, players: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_FIND_STAFF)(this, text, players);
    let a = read_usize(this + SEARCH_ENG_RESULTS);
    if read_usize(G_STAFF_TABLE) == 0 || a == 0 || text == 0 {
        return;
    }
    let ro: Vec<usize> = (0..read_u32(this + SEARCH_ENG_COUNT) as usize).map(|k| read_usize(a + k * 4)).collect();
    find_staff(this, text, players);
    let rr: Vec<usize> = (0..read_u32(this + SEARCH_ENG_COUNT) as usize).map(|k| read_usize(a + k * 4)).collect();
    for (k, &p) in ro.iter().enumerate() {
        write_usize(a + k * 4, p);
    }
    write_u32(this + SEARCH_ENG_COUNT, ro.len() as u32);
    SCOREBOARD.record(ro == rr, || format!("SearchEngine::find_staff (find screen, {:?}, players {}): original {} people, rust {}",
        String::from_utf8_lossy(&c_string_bytes(text)), players, ro.len(), rr.len()));
}

/// Whether the text occurs in any of the given name fields of a record (none when the record or the text is null).
/// ponytail: the original also tests each field's address for null, which an offset from a live record never is.
pub(crate) unsafe fn record_names_contain(record: usize, text: usize, fields: &[usize]) -> u32 {
    if record == 0 || text == 0 {
        return 0;
    }
    fields.iter().any(|&f| search_text_contains(record + f, text, 0) != 0) as u32
}

/// Comparer of a name matcher: side by side.
pub(crate) unsafe fn compare_name_matcher(name: &str, record: usize, text: usize, ro: u32, rr: u32) -> u32 {
    SCOREBOARD.record(ro == rr, || format!("{} (find screen, record {:#x}, text {:?}): original {} rust {}", name, record,
        if text != 0 { String::from_utf8_lossy(&c_string_bytes(text)).into_owned() } else { String::new() }, ro, rr));
    ro
}

/// The results of the engine (count and pointers), for the comparers.
pub(crate) unsafe fn search_engine_results(this: usize) -> Vec<usize> {
    let a = read_usize(this + SEARCH_ENG_RESULTS);
    (0..read_u32(this + SEARCH_ENG_COUNT) as usize).map(|k| read_usize(a + k * 4)).collect()
}

/// Whether a person's classification (`staff::CLASSIFICATION`) fits the search: 3 always; otherwise 1 when looking for
/// players, 2 when looking for non-players.
pub(crate) unsafe fn staff_kind_fits(p: usize, players: u32) -> bool {
    let p = Staff(p);
    let k = p.classification();
    k == 3 || if players != 0 { k == 1 } else { k == 2 }
}

/// The text matchers of a person for the plain search: an empty text, his names, his nation and its continent, his
/// second nation, his club, its division, its nation and that nation's continent.
pub(crate) unsafe fn staff_matches_text(p: usize, text: usize) -> bool {
    let p = Staff(p);
    let nation = p.nation();
    let club = p.club_job();
    let club_nation = Nation(if !club.is_null() { club.nation().addr() } else { 0 }); // the club's nation
    read_u8(text) == 0
        || search_text_matches_staff_name(p.addr(), text) != 0
        || search_text_matches_nation(nation.addr(), text) != 0
        || (!nation.is_null() && search_text_matches_continent(nation.continent(), text) != 0) // the nation's continent
        || search_text_matches_nation(p.second_nation().addr(), text) != 0
        || search_text_matches_club(club.addr(), text) != 0
        || (!club.is_null() && search_text_matches_division(club.division().addr(), text) != 0) // the club's division
        || search_text_matches_nation(club_nation.addr(), text) != 0
        || (!club_nation.is_null() && search_text_matches_continent(club_nation.continent(), text) != 0)
}

/// One pass over the people for a special word: each person that `keep` accepts goes into the results.
pub(crate) unsafe fn staff_pass(this: usize, keep: impl Fn(usize, usize) -> bool) {
    let mut out = read_usize(this + SEARCH_ENG_RESULTS);
    for i in 0..read_i32(G_STAFF_COUNT).max(0) as usize {
        let p = staff_at(i as isize).addr();
        if keep(p, i) {
            write_usize(out, p);
            out += 4;
            write_u32(this + SEARCH_ENG_COUNT, read_u32(this + SEARCH_ENG_COUNT) + 1);
        }
    }
}

/// The pass of a contract word, as the original walks it: the person pointer only moves on past a person with a club,
/// so from the first person without a club to the end of the count the same person is looked at again (a defect of
/// the original: those words only list people up to the first one without a club).
pub(crate) unsafe fn staff_contract_pass(this: usize, bits: u32) {
    let mut out = read_usize(this + SEARCH_ENG_RESULTS);
    let mut p = read_usize(G_STAFF_TABLE);
    for _ in 0..read_i32(G_STAFF_COUNT).max(0) {
        let club = read_usize(p + staff::CLUB_JOB);
        if club == 0 {
            continue; // sx19b_11: the pointer stays (the original's defect)
        }
        let c = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), p, club));
        if !c.is_null() && c.grievances() & bits != 0 { // the contract's flags
            write_usize(out, p);
            out += 4;
            write_u32(this + SEARCH_ENG_COUNT, read_u32(this + SEARCH_ENG_COUNT) + 1);
        }
        p += staff::SIZE;
    }
}

/// "E:\dev\CM3\cm3 00-01\cm3\code\search_eng.cpp" (the error box).
pub(crate) const SEARCH_ENG_CPP: usize = 0xa7de94;

/// The search engine object: the kind byte (+0x33), the result array (+0x34, one pointer per person) and its count
/// (+0x38).
pub(crate) const SEARCH_ENG_KIND: usize = 0x33;

pub(crate) const SEARCH_ENG_RESULTS: usize = 0x34;

pub(crate) const SEARCH_ENG_COUNT: usize = 0x38;

/// `database_compare_clubs_by_short_name` (0x540080), the qsort order of the club results.
pub(crate) const CLUB_SHORT_NAME_ORDER: usize = 0x540080;

/// The name fields of a continent (5), a nation (4), a club (2) and a club competition (3).
pub(crate) const CONTINENT_NAMES: [usize; 5] = [4, 0x1f, 0x23, 0x3d, 0xa3];

pub(crate) const NATION_NAMES: [usize; 4] = [4, 0x38, 0x53, 0x57];

pub(crate) const CLUB_NAMES: [usize; 2] = [4, 0x38];

pub(crate) const DIVISION_NAMES: [usize; 3] = [4, 0x38, 0x53];

/// The global text the staff name matcher formats each name style into (200 bytes).
pub(crate) const STAFF_NAME_TEXT: usize = 0xdd6bfc;

/// The special words of the people search, compared whole (case-sensitive).
pub(crate) const KEYWORD_NO_CLUB: &[u8] = b"No Club";

pub(crate) const KEYWORD_RECURRING: &[u8] = b"Recurring";

pub(crate) const KEYWORD_SCHOOL: &[u8] = b"School";

pub(crate) const KEYWORD_RETIRED: &[u8] = b"Retired";

pub(crate) const KEYWORD_RETIRING: &[u8] = b"Retiring";

pub(crate) const KEYWORD_SEDGEFORD: &[u8] = b"Sedgeford";

pub(crate) const KEYWORD_AWOL: &[u8] = b"awol";

pub(crate) const KEYWORD_SKIVE: &[u8] = b"skive";

/// The words that look at the person's contract with his club, and the flag bits (contract +0x45) each wants.
pub(crate) const CONTRACT_KEYWORDS: [(&[u8], u32); 4] = [(b"big club", 1), (b"contract", 2), (b"dislikes", 0x3800), (b"homesick", 0x20000)];
